//! The fire times of a cron expression in a time zone, and the interval that a run covers.
//!
//! The cron library searches the calendar on local date-times, which have no zone. The zone
//! arithmetic is done here: a schedule whose hour field names all 24 hours fires by elapsed
//! time, at every moment whose local time is named, and every other schedule fires each
//! named local time once, at the first moment at which the clock of the zone shows that time
//! or has passed it.
//!
//! The only loops are over the changes of offset of the zone and over the named times of a
//! repeated stretch of local time. Nothing steps through minutes, hours or days, nothing
//! reads a clock, and no function calls itself.

use jiff::civil::DateTime;
use jiff::tz::AmbiguousOffset;
use jiff::{SignedDuration, Timestamp as Moment};
use pero_contracts::workflow::Schedule;
use pero_contracts::{Interval, Timestamp};

use crate::cron::{CronError, CronExpr};
use crate::zone::{Zone, ZoneError};

/// `4000-01-01T00:00:00.000Z` in milliseconds since 1970: 741,442 days.
const END_MILLIS: i64 = 741_442 * 86_400_000;

/// One second: every fire time is a whole second.
const SECOND: SignedDuration = SignedDuration::from_secs(1);

/// Why a `schedule` block gives no timetable.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ScheduleError {
    /// `cron` is no cron expression of the dialect.
    #[error(transparent)]
    Cron(#[from] CronError),
    /// The zone is not known.
    #[error(transparent)]
    Zone(#[from] ZoneError),
}

/// The fire times of one expression in one zone.
///
/// A fire time is a whole second from `1970-01-01T00:00:00.000Z` to [`Timetable::end`], both
/// included.
#[derive(Debug, Clone)]
pub struct Timetable {
    cron: CronExpr,
    zone: Zone,
}

impl Timetable {
    /// The last moment that can be a fire time: `4000-01-01T00:00:00.000Z`.
    pub fn end() -> Timestamp {
        // The number is a moment of `Timestamp`, whose range ends in the year 9998.
        Timestamp::from_unix_millis(END_MILLIS).unwrap_or(Timestamp::MAX)
    }

    /// The timetable of an expression in a zone.
    pub fn new(cron: CronExpr, zone: Zone) -> Timetable {
        Timetable { cron, zone }
    }

    /// The timetable of a `schedule` block: its `cron`, in its `timezone` or, when it names
    /// none, in `default_zone`. The expression is judged first. `enabled` plays no part.
    pub fn of(schedule: &Schedule, default_zone: &str) -> Result<Timetable, ScheduleError> {
        let cron = CronExpr::parse(&schedule.cron)?;
        let zone = Zone::named(schedule.timezone.as_deref().unwrap_or(default_zone))?;
        Ok(Timetable { cron, zone })
    }

    /// The expression.
    pub fn cron(&self) -> &CronExpr {
        &self.cron
    }

    /// The zone.
    pub fn zone(&self) -> &Zone {
        &self.zone
    }

    /// The earliest fire time later than `after`, or `None` when there is none up to
    /// [`Timetable::end`].
    pub fn next_after(&self, after: Timestamp) -> Option<Timestamp> {
        if after >= Timetable::end() {
            return None;
        }
        // A fire time is a whole second, so it is later than `after` exactly when it is
        // later than the whole second of `after`.
        in_range(self.next(Moment::from(after.truncated_to_seconds()))?)
    }

    /// The latest fire time that is not later than `at`, or `None` when `at` is earlier than
    /// the first fire time.
    pub fn last_at_or_before(&self, at: Timestamp) -> Option<Timestamp> {
        in_range(self.last(clipped(at))?)
    }

    /// The interval that ends at the latest fire time not later than `at` and starts at the
    /// fire time before that one. `None` when one of the two does not exist.
    pub fn last_interval(&self, at: Timestamp) -> Option<Interval> {
        let end = self.last(clipped(at))?;
        let start = self.last(end.checked_sub(SECOND).ok()?)?;
        Interval::new(in_range(start)?, in_range(end)?).ok()
    }

    /// The earliest fire time later than `after`, a whole second. The range is not applied.
    fn next(&self, after: Moment) -> Option<Moment> {
        if self.cron.is_round_the_clock() {
            self.next_by_elapsed_time(after)
        } else {
            self.next_time_of_day(after)
        }
    }

    /// The latest fire time not later than `at`, a whole second. The range is not applied.
    fn last(&self, at: Moment) -> Option<Moment> {
        if self.cron.is_round_the_clock() {
            self.last_by_elapsed_time(at)
        } else {
            self.last_time_of_day(at)
        }
    }

    /// The next named local date-time after `from`, or at it when `inclusive`. The search
    /// runs on a date-time without a zone, where every time exists exactly once.
    fn calendar_next(&self, from: DateTime, inclusive: bool) -> Option<DateTime> {
        self.cron
            .calendar()
            .find_next_occurrence(&from, inclusive)
            .ok()
    }

    /// The previous named local date-time before `from`, or at it when `inclusive`.
    fn calendar_previous(&self, from: DateTime, inclusive: bool) -> Option<DateTime> {
        self.cron
            .calendar()
            .find_previous_occurrence(&from, inclusive)
            .ok()
    }

    /// A schedule of times of day: the moment of the named local date-time `local`, which is
    /// the earliest moment at which the clock of the zone shows `local` or has passed it.
    fn moment(&self, local: DateTime) -> Option<Moment> {
        let rules = self.zone.rules();
        match rules.to_ambiguous_timestamp(local).offset() {
            AmbiguousOffset::Unambiguous { offset } => offset.to_timestamp(local).ok(),
            // The time happens twice: the first of the two moments.
            AmbiguousOffset::Fold { before, after } => {
                let (first, second) = (before.to_timestamp(local), after.to_timestamp(local));
                Some(first.ok()?.min(second.ok()?))
            }
            // The time does not exist: the change of offset that jumps over it. Read with
            // either offset of the gap, the time gives a moment on one side of that change;
            // the earlier of the two lies before it.
            AmbiguousOffset::Gap { before, after } => {
                let (first, second) = (before.to_timestamp(local), after.to_timestamp(local));
                let earlier = first.ok()?.min(second.ok()?);
                rules
                    .following(earlier)
                    .map(|change| (change.timestamp(), change.offset()))
                    .find(|&(moment, offset)| offset.to_datetime(moment) >= local)
                    .map(|(moment, _)| moment)
            }
        }
    }

    fn next_time_of_day(&self, after: Moment) -> Option<Moment> {
        let mut local = self.zone.rules().to_datetime(after);
        loop {
            local = self.calendar_next(local, false)?;
            let moment = self.moment(local)?;
            if moment > after {
                return Some(moment);
            }
            // In the second pass of a repeated stretch the named times of the first pass
            // come again on the clock. They have fired: pass them.
        }
    }

    fn last_time_of_day(&self, at: Moment) -> Option<Moment> {
        let local = self.calendar_previous(self.zone.rules().to_datetime(at), true)?;
        let mut found = self.moment(local)?;
        // In the second pass of a repeated stretch a later local time may already have fired
        // in the first pass.
        while let Some(next) = self.next_time_of_day(found) {
            if next > at {
                break;
            }
            found = next;
        }
        Some(found)
    }

    /// A schedule round the clock: between two changes of offset the local time is UTC plus
    /// one offset, so the search in the calendar runs on one such stretch at a time.
    fn next_by_elapsed_time(&self, after: Moment) -> Option<Moment> {
        let rules = self.zone.rules();
        let (mut from, mut inclusive) = (after, false);
        loop {
            let offset = rules.to_offset(from);
            // The stretch of `from` ends at the first change after it.
            let end = rules
                .following(from)
                .next()
                .map(|change| change.timestamp());
            let local = self.calendar_next(offset.to_datetime(from), inclusive)?;
            let candidate = offset.to_timestamp(local).ok()?;
            match end {
                Some(end) if candidate >= end => (from, inclusive) = (end, true),
                _ => return Some(candidate),
            }
        }
    }

    fn last_by_elapsed_time(&self, at: Moment) -> Option<Moment> {
        let rules = self.zone.rules();
        let mut from = at;
        loop {
            let offset = rules.to_offset(from);
            // The stretch of `from` starts at the last change at or before it. `preceding`
            // leaves out a change at its argument itself, and a change is a whole second.
            let probe = from.checked_add(SECOND).unwrap_or(from);
            let start = rules
                .preceding(probe)
                .next()
                .map(|change| change.timestamp());
            let local = self.calendar_previous(offset.to_datetime(from), true)?;
            let candidate = offset.to_timestamp(local).ok()?;
            match start {
                // The latest whole second of the stretch before.
                Some(start) if candidate < start => from = start.checked_sub(SECOND).ok()?,
                _ => return Some(candidate),
            }
        }
    }
}

/// The argument of a search backwards: the whole second of `at`, and not later than the end
/// of the range.
fn clipped(at: Timestamp) -> Moment {
    Moment::from(at.min(Timetable::end()).truncated_to_seconds())
}

/// A moment as a fire time, when it lies in the range.
fn in_range(moment: Moment) -> Option<Timestamp> {
    // A moment before 1970 is no `Timestamp`.
    let moment = Timestamp::try_from(moment).ok()?;
    (moment <= Timetable::end()).then_some(moment)
}

#[cfg(test)]
mod tests {
    use jiff::civil::Weekday;

    use super::*;
    use crate::cron::CronField;

    /// The zones of section 7 of the specification.
    const ZONES: [&str; 10] = [
        "UTC",
        "Europe/Warsaw",
        "Europe/Kyiv",
        "Europe/London",
        "America/New_York",
        "Australia/Lord_Howe",
        "America/Sao_Paulo",
        "Asia/Kolkata",
        "Pacific/Apia",
        "Africa/Monrovia",
    ];

    /// The expressions of case 200.
    const EXPRESSIONS: [&str; 10] = [
        "0 3 * * *",
        "30 2 * * *",
        "0 */2 * * *",
        "*/20 1-3 * * *",
        "* 0-22 * * *",
        "0 * * * *",
        "*/15 * * * *",
        "30 * * * *",
        "0 12 30 * *",
        "0 0 * * 5",
    ];

    const MINUTE: SignedDuration = SignedDuration::from_mins(1);
    const DAY: SignedDuration = SignedDuration::from_hours(24);

    fn zone(name: &str) -> Zone {
        match Zone::named(name) {
            Ok(zone) => zone,
            Err(error) => panic!(
                "{error}: the tests need the IANA time zone database of the system, 2022b or newer (the package tzdata on Linux)"
            ),
        }
    }

    fn tt(expression: &str, zone_name: &str) -> Timetable {
        Timetable::new(CronExpr::parse(expression).unwrap(), zone(zone_name))
    }

    fn ts(text: &str) -> Timestamp {
        text.parse().unwrap()
    }

    fn moment(text: &str) -> Moment {
        Moment::from(ts(text))
    }

    fn stamp(moment: Moment) -> Timestamp {
        Timestamp::try_from(moment).unwrap()
    }

    /// F2 and C8, written from the five sets alone, without the cron library.
    fn named(cron: &CronExpr, local: DateTime) -> bool {
        let has = |field: CronField, value: i8| cron.values(field).contains(&(value as u8));
        let open = |field: CronField| {
            cron.values(field).len() == usize::from(field.max() - field.min()) + 1
        };
        let day = has(CronField::DayOfMonth, local.day());
        let weekday = has(
            CronField::DayOfWeek,
            match local.weekday() {
                Weekday::Sunday => 0,
                Weekday::Monday => 1,
                Weekday::Tuesday => 2,
                Weekday::Wednesday => 3,
                Weekday::Thursday => 4,
                Weekday::Friday => 5,
                Weekday::Saturday => 6,
            },
        );
        let date = match (open(CronField::DayOfMonth), open(CronField::DayOfWeek)) {
            (true, true) => true,
            (false, true) => day,
            (true, false) => weekday,
            (false, false) => day || weekday,
        };
        local.second() == 0
            && local.subsec_nanosecond() == 0
            && has(CronField::Minute, local.minute())
            && has(CronField::Hour, local.hour())
            && has(CronField::Month, local.month())
            && date
    }

    /// The brute force walk of section 9: every minute of UTC after `from` up to `to`, with
    /// nothing of the zone but the local time of each minute.
    fn walk(table: &Timetable, from: Moment, to: Moment) -> Vec<Moment> {
        let rules = table.zone().rules();
        let cron = table.cron();
        let mut fired = Vec::new();
        // The latest local time that the clock has shown so far.
        let mut latest = rules.to_datetime(from);
        let mut at = from + MINUTE;
        while at <= to {
            let local = rules.to_datetime(at);
            if cron.is_round_the_clock() {
                if named(cron, local) {
                    fired.push(at);
                }
            } else if local > latest {
                // A named local time after the latest seen and at or before the new one.
                let mut passed = latest + MINUTE;
                let mut fires = false;
                while passed <= local {
                    fires |= named(cron, passed);
                    passed += MINUTE;
                }
                if fires {
                    fired.push(at);
                }
                latest = local;
            }
            at += MINUTE;
        }
        fired
    }

    /// The moments around which case 200 looks: the changes of offset of 2024 in every zone,
    /// the day that Apia skipped, the last two changes of Sao Paulo, and a day without a
    /// change in every zone.
    fn windows() -> Vec<(&'static str, Moment)> {
        let mut windows = Vec::new();
        let (from, to) = (
            moment("2024-01-01T00:00:00.000Z"),
            moment("2025-01-01T00:00:00.000Z"),
        );
        for name in ZONES {
            let zone = zone(name);
            let changes: Vec<Moment> = zone
                .rules()
                .following(from)
                .map(|change| change.timestamp())
                .take_while(|&change| change < to)
                .collect();
            let expected = match name {
                "Europe/Warsaw"
                | "Europe/Kyiv"
                | "Europe/London"
                | "America/New_York"
                | "Australia/Lord_Howe" => 2,
                _ => 0,
            };
            assert_eq!(changes.len(), expected, "the changes of {name} in 2024");
            windows.extend(changes.into_iter().map(|change| (name, change)));
            windows.push((name, moment("2024-06-15T12:00:00.000Z")));
        }
        windows.push(("Pacific/Apia", moment("2011-12-30T10:00:00.000Z")));
        windows.push(("America/Sao_Paulo", moment("2018-11-04T03:00:00.000Z")));
        windows.push(("America/Sao_Paulo", moment("2019-02-17T02:00:00.000Z")));
        windows
    }

    /// Case 200 (F3 to F6, T1, T2): the construction against the brute force walk.
    #[test]
    fn the_fire_times_are_those_of_the_walk_over_every_minute() {
        let windows = windows();
        assert_eq!(windows.len(), 23);
        let mut fire_times = 0;
        for &(name, change) in &windows {
            for expression in EXPRESSIONS {
                let table = tt(expression, name);
                let at = format!("{expression:?} in {name} around {change}");
                let (start, end) = (change - DAY, change + DAY);
                // The walk starts a day earlier, so that it knows the local times that the
                // clock has shown and the fire times before the window.
                let lead = start - DAY;
                let walked = walk(&table, lead, end);
                let expected: Vec<Moment> = walked
                    .iter()
                    .copied()
                    .filter(|&moment| moment > start)
                    .collect();

                let mut chain = Vec::new();
                let mut from = stamp(start);
                while let Some(next) = table.next_after(from) {
                    if next > stamp(end) {
                        break;
                    }
                    assert!(next > from, "{at}: next_after({from}) is {next}");
                    chain.push(Moment::from(next));
                    from = next;
                }
                assert_eq!(chain, expected, "{at}");
                fire_times += chain.len();

                let mut probe = start;
                while probe <= end {
                    let last = table.last_at_or_before(stamp(probe));
                    match walked.iter().rev().find(|&&moment| moment <= probe) {
                        Some(&expected) => {
                            assert_eq!(last, Some(stamp(expected)), "{at}: at {probe}");
                        }
                        // The walk saw no fire time: the last one is before its start.
                        None => assert!(
                            last.is_none_or(|last| Moment::from(last) <= lead),
                            "{at}: at {probe} the last fire time is {last:?}"
                        ),
                    }
                    probe += MINUTE * 7;
                }
            }
        }
        // The walk is not empty-handed: `*/15 * * * *` alone fires 192 times in two days.
        assert!(fire_times > 23 * 192 * 2, "{fire_times}");
    }

    #[test]
    fn the_end_is_the_first_moment_of_the_year_4000() {
        assert_eq!(Timetable::end(), ts("4000-01-01T00:00:00.000Z"));
        assert_eq!(
            jiff::tz::Offset::UTC
                .to_timestamp(jiff::civil::date(4000, 1, 1).at(0, 0, 0, 0))
                .unwrap()
                .as_millisecond(),
            END_MILLIS
        );
    }

    /// Gap of the acceptance tests, F3 and F7: a schedule round the clock in a zone whose
    /// offset has seconds fires when the local clock shows the named minute, which is no
    /// whole minute of UTC. `Africa/Monrovia` was 44 minutes and 30 seconds behind UTC until
    /// 1972.
    #[test]
    fn round_the_clock_fires_on_the_local_minute_where_the_offset_has_seconds() {
        let hourly = tt("0 * * * *", "Africa/Monrovia");
        let first = ts("1971-06-01T00:44:30.000Z");
        let second = ts("1971-06-01T01:44:30.000Z");
        assert_eq!(
            hourly.next_after(ts("1971-06-01T00:00:00.000Z")),
            Some(first)
        );
        assert_eq!(
            hourly.next_after(ts("1971-06-01T00:44:29.999Z")),
            Some(first)
        );
        assert_eq!(hourly.next_after(first), Some(second));
        assert_eq!(
            hourly.last_at_or_before(ts("1971-06-01T01:44:29.999Z")),
            Some(first)
        );
        assert_eq!(hourly.last_at_or_before(second), Some(second));
        assert_eq!(
            hourly.last_at_or_before(ts("1971-06-01T01:45:00.000Z")),
            Some(second)
        );
        let interval = hourly.last_interval(second).unwrap();
        assert_eq!((interval.start(), interval.end()), (first, second));

        let quarters = tt("*/15 * * * *", "Africa/Monrovia");
        assert_eq!(
            quarters.next_after(ts("1971-06-01T00:00:00.000Z")),
            Some(ts("1971-06-01T00:14:30.000Z"))
        );
        assert_eq!(
            quarters.last_at_or_before(ts("1971-06-01T00:14:00.000Z")),
            Some(ts("1971-05-31T23:59:30.000Z"))
        );
    }

    /// Gap of the acceptance tests, C10 and F3: a schedule whose hour field names all 24
    /// hours fires by elapsed time also when a day field is restricted, so a repeated local
    /// time fires in both passes; with one hour less in the hour field it fires once.
    #[test]
    fn a_restricted_day_field_does_not_change_the_kind_of_a_schedule() {
        // 3 November 2024 in New York: 01:30 comes at 05:30 UTC and again at 06:30 UTC.
        let first = ts("2024-11-03T05:30:00.000Z");
        let second = ts("2024-11-03T06:30:00.000Z");
        let third = ts("2024-11-03T07:30:00.000Z");
        for expression in ["30 * 3 11 *", "30 * * 11 0", "30 0-23 3 * 0"] {
            let table = tt(expression, "America/New_York");
            assert!(table.cron().is_round_the_clock());
            assert_eq!(table.next_after(first), Some(second), "{expression:?}");
            assert_eq!(table.next_after(second), Some(third), "{expression:?}");
            assert_eq!(
                table.last_at_or_before(second),
                Some(second),
                "{expression:?}"
            );
        }
        let table = tt("30 0-22 3 11 *", "America/New_York");
        assert!(!table.cron().is_round_the_clock());
        assert_eq!(table.next_after(first), Some(third));
        assert_eq!(table.last_at_or_before(second), Some(first));

        // 10 March 2024: 02:30 does not exist. Round the clock it is left out.
        let table = tt("30 * 10 3 *", "America/New_York");
        assert_eq!(
            table.next_after(ts("2024-03-10T06:30:00.000Z")),
            Some(ts("2024-03-10T07:30:00.000Z"))
        );
    }

    /// Design review 1, finding 8: the search backwards at the moment of a change itself.
    #[test]
    fn the_search_backwards_at_the_moment_of_a_change_is_in_the_new_stretch() {
        let hourly = tt("0 * * * *", "America/New_York");
        for change in ["2024-03-10T07:00:00.000Z", "2024-11-03T06:00:00.000Z"] {
            let change = ts(change);
            assert_eq!(hourly.last_at_or_before(change), Some(change));
            let before = Timestamp::from_unix_millis(change.as_unix_millis() - 1).unwrap();
            assert_eq!(
                hourly.last_at_or_before(before),
                Some(Timestamp::from_unix_millis(change.as_unix_millis() - 3_600_000).unwrap())
            );
        }
        // Lord Howe changes by half an hour at 15:30 UTC: local 02:00 becomes 02:30.
        let half = tt("30 * * * *", "Australia/Lord_Howe");
        let change = ts("2024-10-05T15:30:00.000Z");
        assert_eq!(half.last_at_or_before(change), Some(change));
        assert_eq!(
            half.next_after(ts("2024-10-05T15:00:00.000Z")),
            Some(change)
        );
    }

    /// Code review 1, finding 1 (F1, F3, T1, T2): a change of offset whose moment is itself
    /// no fire time. At the change the clock already shows the new local time, so the
    /// stretch of that moment starts there, and a local time that only the old offset would
    /// put at or after the change does not fire.
    #[test]
    fn a_change_that_is_no_fire_time_bounds_the_search_on_both_sides() {
        // Lord Howe, 2024-10-05 15:30 UTC: local 02:00 becomes 02:30. Before it the offset
        // is 10:30, so 01:00 is 14:30 UTC; after it 11:00, so 03:00 is 16:00 UTC. 02:00 does
        // not exist, and 15:00 UTC, which the new offset would call 02:00, was 01:30.
        let hourly = tt("0 * * * *", "Australia/Lord_Howe");
        let change = ts("2024-10-05T15:30:00.000Z");
        let before = ts("2024-10-05T14:30:00.000Z");
        let after = ts("2024-10-05T16:00:00.000Z");
        for at in [
            change,
            ts("2024-10-05T15:30:00.999Z"),
            ts("2024-10-05T15:45:00.000Z"),
            ts("2024-10-05T15:59:59.999Z"),
        ] {
            assert_eq!(hourly.last_at_or_before(at), Some(before), "at {at}");
            assert_eq!(hourly.next_after(at), Some(after), "after {at}");
            let interval = hourly.last_interval(at).unwrap();
            assert_eq!(
                (interval.start(), interval.end()),
                (ts("2024-10-05T13:30:00.000Z"), before),
                "at {at}"
            );
        }
        // From the old stretch: 15:30 UTC would be 02:00 by the old offset, and is 02:30.
        for at in [
            before,
            ts("2024-10-05T15:00:00.000Z"),
            ts("2024-10-05T15:29:59.999Z"),
        ] {
            assert_eq!(hourly.next_after(at), Some(after), "after {at}");
            assert_eq!(hourly.last_at_or_before(at), Some(before), "at {at}");
        }

        // Sao Paulo, 2018-11-04 03:00 UTC: local midnight becomes 01:00, so 00:30 of the 4th
        // does not exist, and 02:30 UTC, which the new offset would call 00:30 of the 4th,
        // was 23:30 of the 3rd. The first fire time of that 4th is 01:30, 03:30 UTC; the
        // last one before it is 23:30 of 4 November 2017, in summer time: 01:30 UTC.
        let fourth = tt("30 * 4 11 *", "America/Sao_Paulo");
        let change = ts("2018-11-04T03:00:00.000Z");
        let last_year = ts("2017-11-05T01:30:00.000Z");
        let first = ts("2018-11-04T03:30:00.000Z");
        for at in [change, ts("2018-11-04T03:29:59.999Z")] {
            assert_eq!(fourth.last_at_or_before(at), Some(last_year), "at {at}");
            assert_eq!(fourth.next_after(at), Some(first), "after {at}");
        }
        assert_eq!(
            fourth.next_after(ts("2018-11-04T02:45:00.000Z")),
            Some(first)
        );
        assert_eq!(fourth.last_at_or_before(first), Some(first));
    }

    #[test]
    fn no_moment_makes_a_search_fail_or_leave_the_range() {
        let moments = [
            Timestamp::UNIX_EPOCH,
            ts("1970-01-01T00:00:00.001Z"),
            ts("1970-01-01T00:00:01.000Z"),
            ts("3999-12-31T23:59:59.999Z"),
            Timetable::end(),
            ts("4000-01-01T00:00:00.001Z"),
            Timestamp::MAX,
        ];
        for name in ZONES {
            for expression in EXPRESSIONS.into_iter().chain(["0 0 29 2 *", "* * 29 2 *"]) {
                let table = tt(expression, name);
                for at in moments {
                    for found in [table.next_after(at), table.last_at_or_before(at)]
                        .into_iter()
                        .flatten()
                    {
                        assert!(
                            found <= Timetable::end(),
                            "{expression:?} in {name} at {at}"
                        );
                        assert_eq!(found.as_unix_millis() % 1_000, 0);
                    }
                    if let Some(next) = table.next_after(at) {
                        assert!(next > at);
                    }
                    if let Some(last) = table.last_at_or_before(at) {
                        assert!(last <= at);
                    }
                    if let Some(interval) = table.last_interval(at) {
                        assert!(interval.start() < interval.end());
                        assert_eq!(Some(interval.end()), table.last_at_or_before(at));
                    }
                }
                assert_eq!(table.next_after(Timetable::end()), None);
                assert_eq!(table.next_after(Timestamp::MAX), None);
                assert_eq!(
                    table.last_at_or_before(Timestamp::MAX),
                    table.last_at_or_before(Timetable::end())
                );
            }
        }
    }

    #[test]
    fn a_timetable_of_a_schedule_judges_the_expression_first() {
        let schedule = |cron: &str, timezone: Option<&str>| Schedule {
            cron: cron.to_owned(),
            timezone: timezone.map(str::to_owned),
            enabled: Some(false),
        };
        assert_eq!(
            Timetable::of(&schedule("x", Some("Mars/Olympus")), "UTC").unwrap_err(),
            ScheduleError::Cron(CronError::FieldCount {
                cron: "x".to_owned(),
                found: 1
            })
        );
        assert_eq!(
            Timetable::of(&schedule("0 3 * * *", None), "Mars/Olympus").unwrap_err(),
            ScheduleError::Zone(ZoneError::Unknown {
                zone: "Mars/Olympus".to_owned()
            })
        );
        let table = Timetable::of(&schedule("0 3 * * *", Some("UTC")), "Mars/Olympus").unwrap();
        assert_eq!(table.zone().name(), "UTC");
        assert_eq!(table.cron(), &CronExpr::parse("00 03 * * *").unwrap());
    }
}
