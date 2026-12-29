//! Test cases, “Types and timetables” (cases 13 to 20): what the types implement, the end of
//! the range, how a timetable is made, and what its three functions give together.

use std::error::Error;
use std::fmt::{Debug, Display};
use std::hash::Hash;

use pero_workflow::{CronError, CronExpr, CronField, ScheduleError, Timetable, Zone, ZoneError};

use crate::support::{
    DATABASE_NEEDED, answer, check_schedule_error, check_window, cron, database_is_there, doc_file,
    f, point, printed, schedule_of, shifted, ts, tt, window, zone,
};

/// The file of case 16 (b) and (c): a schedule that names no zone.
const NO_ZONE: &str = "schedule: {cron: \"0 3 * * *\"}\n";

/// The file of case 16 (f): a schedule that is switched off.
const SWITCHED_OFF: &str = "schedule: {cron: \"0 3 * * *\", enabled: false}\n";

/// `Timetable::of` for the schedule of a file, where it must give a timetable. When the zone
/// is refused, the text says what the machine lacks.
fn timetable_of(file: &str, default_zone: &str, at: &str) -> Timetable {
    match Timetable::of(&schedule_of(file), default_zone) {
        Ok(timetable) => timetable,
        Err(error @ ScheduleError::Zone(_)) => panic!(
            "{at}: Timetable::of with the default zone {default_zone:?} refused the zone: \
             {error} ({error:?}). {DATABASE_NEEDED}"
        ),
        Err(error) => panic!(
            "{at}: Timetable::of with the default zone {default_zone:?} gave {error:?}: {error}"
        ),
    }
}

/// The error of `Timetable::of` for the schedule of a file, where it must give none. A
/// machine without a time zone database fails here, with a text that says so.
fn refusal_of(file: &str, default_zone: &str, at: &str) -> ScheduleError {
    match Timetable::of(&schedule_of(file), default_zone) {
        Err(error) => {
            if let ScheduleError::Zone(inside) = &error {
                database_is_there(inside, at);
            }
            error
        }
        Ok(timetable) => {
            panic!("{at}: Timetable::of with the default zone {default_zone:?} gave {timetable:?}")
        }
    }
}

fn is_field<T>()
where
    T: Debug + Clone + Copy + PartialEq + Eq + Hash + Display + Send + Sync + 'static,
{
}

fn is_expression<T>()
where
    T: Debug + Clone + PartialEq + Eq + Send + Sync + 'static,
{
}

fn is_value<T>()
where
    T: Debug + Clone + Send + Sync + 'static,
{
}

fn is_error<T>()
where
    T: Error + Debug + Clone + PartialEq + Eq + Send + Sync + 'static,
{
}

/// Case 13: what the types of section 4 implement (G6). The compiler checks it.
#[test]
fn case_013_the_types_implement_what_the_specification_names() {
    is_field::<CronField>();
    is_expression::<CronExpr>();
    is_value::<Zone>();
    is_value::<Timetable>();
    is_error::<CronError>();
    is_error::<ZoneError>();
    is_error::<ScheduleError>();
}

/// Case 14: the last moment that can be a fire time (T9).
#[test]
fn case_014_the_end_of_the_range_is_the_start_of_the_year_4000() {
    assert_eq!(Timetable::end(), ts("4000-01-01T00:00:00.000Z"), "case 14");
    assert_eq!(Timetable::end(), Timetable::end(), "case 14");
}

/// Case 15: `Timetable::new` keeps the expression and the zone (T7).
#[test]
fn case_015_a_new_timetable_keeps_its_expression_and_its_zone() {
    let expression = cron("0 3 * * *");
    let timetable = Timetable::new(expression.clone(), zone("Europe/Kyiv"));
    assert_eq!(timetable.cron(), &expression, "case 15: cron()");
    assert_eq!(timetable.zone().name(), "Europe/Kyiv", "case 15: zone()");
}

/// Case 16: `Timetable::of` takes the zone of the schedule, and the default zone only when
/// the schedule names none; `enabled` plays no part (T8, V6). In (e) the default zone names
/// nothing and is never looked up, because the schedule names its own.
#[test]
fn case_016_the_timetable_of_a_schedule_is_in_its_zone_or_in_the_default_zone() {
    let doc_1 = doc_file("DOC-1");
    let doc_4 = doc_file("DOC-4");
    let no_zone = f(NO_ZONE, "");
    let switched_off = f(SWITCHED_OFF, "");

    // The letter of the case, the file, the default zone, the name of the zone of the
    // timetable, and whether the fire time is the one of WAW-1 or the one of UTC-1.
    let rows: [(&str, &str, &str, &str, bool); 7] = [
        ("a", &doc_1, "UTC", "Europe/Warsaw", true),
        ("b", &no_zone, "Europe/Warsaw", "Europe/Warsaw", true),
        ("c", &no_zone, "UTC", "UTC", false),
        ("d", &doc_1, "America/New_York", "Europe/Warsaw", true),
        ("e", &doc_1, "Mars/Olympus", "Europe/Warsaw", true),
        ("f", &switched_off, "UTC", "UTC", false),
        ("g", &doc_4, "UTC", "Europe/Warsaw", true),
    ];
    for (letter, file, default_zone, name, in_warsaw) in rows {
        let at = format!("case 16 ({letter})");
        let timetable = timetable_of(file, default_zone, &at);
        assert_eq!(timetable.zone().name(), name, "{at}: the name of the zone");
        assert_eq!(timetable.cron(), &cron("0 3 * * *"), "{at}: the expression");
        if in_warsaw {
            // The first row of WAW-1.
            assert_eq!(
                timetable.next_after(ts("2024-03-29T12:00:00.000Z")),
                Some(ts("2024-03-30T02:00:00.000Z")),
                "{at}: next_after(2024-03-29T12:00:00.000Z)"
            );
        } else {
            // The first row of UTC-1.
            assert_eq!(
                timetable.next_after(ts("2026-12-23T03:00:00.000Z")),
                Some(ts("2026-12-24T03:00:00.000Z")),
                "{at}: next_after(2026-12-23T03:00:00.000Z)"
            );
        }
    }
}

/// Case 17: `Timetable::of` returns the fault of the expression first, then the fault of the
/// zone it looks up, each as a `ScheduleError` with the text of the error inside (T8, M1, G6).
#[test]
fn case_017_the_timetable_of_a_broken_schedule_is_its_first_fault() {
    let rows: [(&str, &str, &str, ScheduleError); 4] = [
        (
            "a",
            "DOC-6",
            "UTC",
            ScheduleError::Cron(CronError::FieldCount {
                cron: "not a cron".to_owned(),
                found: 3,
            }),
        ),
        (
            "b",
            "DOC-8",
            "UTC",
            ScheduleError::Zone(ZoneError::Unknown {
                zone: "+02:00".to_owned(),
            }),
        ),
        (
            "c",
            "DOC-2",
            "Mars/Olympus",
            ScheduleError::Zone(ZoneError::Unknown {
                zone: "Mars/Olympus".to_owned(),
            }),
        ),
        (
            "d",
            "DOC-7",
            "UTC",
            ScheduleError::Cron(CronError::OutOfRange {
                cron: "0 3 * * 7".to_owned(),
                field: CronField::DayOfWeek,
                value: "7".to_owned(),
            }),
        ),
    ];
    for (letter, label, default_zone, expected) in rows {
        let at = format!("case 17 ({letter}), {label}");
        let error = refusal_of(&doc_file(label), default_zone, &at);
        assert_eq!(error, expected, "{at}");
        let inside = match &error {
            ScheduleError::Cron(inside) => inside.to_string(),
            ScheduleError::Zone(inside) => inside.to_string(),
        };
        assert_eq!(error.to_string(), inside, "{at}: the text");
        check_schedule_error(&error);
    }
}

/// Case 18: a call gives an equal result every time, on the timetable and on a clone of it
/// (G1): the rows PT28 to PT32.
#[test]
fn case_018_a_call_gives_the_same_result_every_time_and_on_a_clone() {
    let timetable = tt("30 1 * * *", "America/New_York");
    let clone = timetable.clone();
    for label in ["PT28", "PT29", "PT30", "PT31", "PT32"] {
        let point = point(label);
        assert_eq!(
            (point.cron, point.zone),
            ("30 1 * * *", "America/New_York"),
            "case 18: the timetable of {label}"
        );
        let expected = printed(point);
        let first = answer(&timetable, &point.call);
        let second = answer(&timetable, &point.call);
        let third = answer(&clone, &point.call);
        assert_eq!(first, expected, "case 18, {label}: the first call");
        assert_eq!(second, expected, "case 18, {label}: the second call");
        assert_eq!(third, expected, "case 18, {label}: the call on the clone");
    }
}

/// Case 19: expressions that name the same values have the same fire times, whatever their
/// spelling (C7, C8, C10): the recipe of a window on another text of the same expression.
#[test]
fn case_019_equal_expressions_have_equal_fire_times() {
    // (a) The Mondays, written without the full range of UTC-5.
    check_window(19, window("UTC-5"), &tt("0 0 * * 1", "UTC"));
    // (b) Round the clock, written with the range of KYIV-18 and with a star.
    check_window(19, window("KYIV-18"), &tt("0 0-23 * * *", "Europe/Kyiv"));
    check_window(19, window("KYIV-18"), &tt("0 * * * *", "Europe/Kyiv"));
}

/// Case 20: between two fire times f and g the three functions agree (T4, T5): around the
/// repeated hour of KYIV-4.
#[test]
fn case_020_the_three_functions_agree_between_two_fire_times() {
    let timetable = tt("0 3 * * *", "Europe/Kyiv");
    let e = ts("2024-10-26T00:00:00.000Z");
    let f = ts("2024-10-27T00:00:00.000Z");
    let g = ts("2024-10-28T01:00:00.000Z");
    let moments = [
        f,
        shifted(f, 1),
        ts("2024-10-27T01:00:00.000Z"),
        shifted(g, -1),
    ];
    for t in moments {
        assert_eq!(timetable.next_after(t), Some(g), "case 20: next_after({t})");
        assert_eq!(
            timetable.last_at_or_before(t),
            Some(f),
            "case 20: last_at_or_before({t})"
        );
        assert_eq!(
            timetable
                .last_interval(t)
                .map(|interval| (interval.start(), interval.end())),
            Some((e, f)),
            "case 20: last_interval({t})"
        );
    }
    assert_eq!(
        timetable.last_at_or_before(g),
        Some(g),
        "case 20: last_at_or_before({g})"
    );
    assert_eq!(
        timetable
            .last_interval(g)
            .map(|interval| (interval.start(), interval.end())),
        Some((f, g)),
        "case 20: last_interval({g})"
    );
}
