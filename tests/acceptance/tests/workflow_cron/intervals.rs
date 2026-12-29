//! Test cases, “Intervals and order” (cases 175 and 176): the intervals of consecutive fire
//! times lie end to start, and several named times in one gap give one fire time.

use pero_contracts::Interval;

use crate::support::{rows_of, ts, tt, window};

/// The length of an hour in milliseconds.
const HOUR: i64 = 3_600_000;

/// `last_interval` of every row of a window from the second, on the timetable of the window.
fn intervals_of(label: &str) -> Vec<Interval> {
    let window = window(label);
    let timetable = tt(window.cron, window.zone);
    rows_of(window)
        .iter()
        .enumerate()
        .skip(1)
        .map(|(index, row)| match timetable.last_interval(*row) {
            Some(interval) => interval,
            None => panic!(
                "case 175, window {label}: last_interval({row}), which is row {}, is None",
                index + 1
            ),
        })
        .collect()
}

/// Case 175: the start of the interval of a row is the end of the interval of the row before
/// (T4), across a gap, across an overlap and where a time fires in both passes; the lengths
/// around the two changes of the example of the concept are those of the rows of WAW-1 and
/// WAW-2.
#[test]
fn case_175_the_intervals_of_consecutive_fire_times_lie_end_to_start() {
    for label in ["WAW-1", "WAW-2", "NY-9", "LHI-5"] {
        let intervals = intervals_of(label);
        assert!(
            intervals.len() >= 2,
            "case 175, window {label}: fewer than three rows"
        );
        for (index, pair) in intervals.windows(2).enumerate() {
            assert_eq!(
                pair[1].start(),
                pair[0].end(),
                "case 175, window {label}: the interval of row {} starts where the interval \
                 of row {} ends",
                index + 3,
                index + 2
            );
        }
    }

    let lengths = |label: &str| -> Vec<i64> {
        intervals_of(label)
            .iter()
            .map(|interval| interval.end().millis_since(interval.start()))
            .collect()
    };
    assert_eq!(
        lengths("WAW-1"),
        [23 * HOUR, 24 * HOUR],
        "case 175: the lengths in WAW-1 are 23 and 24 hours"
    );
    assert_eq!(
        lengths("WAW-2"),
        [25 * HOUR, 24 * HOUR],
        "case 175: the lengths in WAW-2 are 25 and 24 hours"
    );
}

/// Case 176: the three named times in the hour that does not exist give one fire time, not
/// three (F5, F6): KYIV-15.
#[test]
fn case_176_three_named_times_in_one_gap_give_one_fire_time() {
    let timetable = tt("*/20 3 * * *", "Europe/Kyiv");
    let first = timetable.next_after(ts("2024-03-30T12:00:00.000Z"));
    assert_eq!(
        first,
        Some(ts("2024-03-31T01:00:00.000Z")),
        "case 176: next_after(2024-03-30T12:00:00.000Z)"
    );
    assert_eq!(
        timetable.next_after(ts("2024-03-31T01:00:00.000Z")),
        Some(ts("2024-04-01T00:00:00.000Z")),
        "case 176: next_after(2024-03-31T01:00:00.000Z)"
    );
}
