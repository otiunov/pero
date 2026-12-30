//! Helpers shared by the test modules of this task: the moments and the zones of a test, “the
//! check of an error”, “the recipe of a window”, the single calls of section 6.5 and “the check
//! of both functions” of the test cases.

use std::error::Error;

use pero_contracts::api::CheckLayer;
use pero_contracts::workflow::{Schedule, Workflow};
use pero_contracts::{ContentHash, Timestamp};
use pero_workflow::{
    CronError, CronExpr, FileError, ScheduleError, Timetable, ValidationError, Zone, ZoneError,
    check_bytes, parse, validate,
};

use crate::table_6_4::{Row, WINDOWS, Window};
use crate::table_6_5::{Call, Outcome, POINTS, Point};
use crate::table_6_6::{DOCS, Doc};

// ------------------------------------------------------------------------------------------
// Moments, zones and timetables

/// A moment, written in the text form of `Timestamp`.
pub fn ts(text: &str) -> Timestamp {
    match text.parse() {
        Ok(moment) => moment,
        Err(error) => panic!("{text:?} is not a moment in the form of Timestamp: {error:?}"),
    }
}

/// The moment `millis` milliseconds after `moment`, or before it when `millis` is negative.
pub fn shifted(moment: Timestamp, millis: i64) -> Timestamp {
    match Timestamp::from_unix_millis(moment.as_unix_millis() + millis) {
        Ok(shifted) => shifted,
        Err(error) => panic!("{moment} shifted by {millis} ms is no Timestamp: {error:?}"),
    }
}

/// What the machine of a test must have, for the text of a failure. Nothing of this task had
/// run on Linux when the tests were written, so this text is what explains a red run there.
pub const DATABASE_NEEDED: &str = "The tests of 102-workflow-cron need the IANA time zone \
    database of the system, release 2022b or newer, with the zones Europe/Warsaw, Europe/Kyiv, \
    Europe/London, America/New_York, Australia/Lord_Howe, America/Sao_Paulo, Asia/Kolkata, \
    Pacific/Apia, Africa/Monrovia and Etc/UTC: on Linux install the package tzdata, which fills \
    /usr/share/zoneinfo";

/// The one helper that makes a zone of a test: `Zone::named(name)`. A name that is refused
/// fails the test, and the text names the zone and says what the machine lacks.
pub fn zone(name: &str) -> Zone {
    match Zone::named(name) {
        Ok(zone) => zone,
        Err(error) => panic!(
            "Zone::named refused the time zone {name:?}: {error} ({error:?}). {DATABASE_NEEDED}"
        ),
    }
}

/// Fails the test when the error says that the system has no time zone database at all: no
/// case can be judged on such a machine, and the text says what it lacks.
pub fn database_is_there(error: &ZoneError, at: &str) {
    if let ZoneError::NoDatabase { zone } = error {
        panic!(
            "{at}: the lookup of the time zone {zone:?} says that the system has no time zone \
             database: {error}. {DATABASE_NEEDED}"
        );
    }
}

/// The expression of a text that must be one.
pub fn cron(text: &str) -> CronExpr {
    match CronExpr::parse(text) {
        Ok(expression) => expression,
        Err(error) => panic!("{text:?} is refused as a cron expression: {error} ({error:?})"),
    }
}

/// `tt(expression, zone)` of the test cases.
pub fn tt(expression: &str, zone_name: &str) -> Timetable {
    Timetable::new(cron(expression), zone(zone_name))
}

// ------------------------------------------------------------------------------------------
// The check of an error

/// What M4 asks of every `Display` text, and the bound of M3 that the caller names.
fn check_text(text: &str, limit: usize, what: &str) {
    let length = text.chars().count();
    assert!(
        length <= limit,
        "{what}: {length} characters, more than {limit}: {text}"
    );
    assert!(
        !text
            .chars()
            .any(|character| character.is_control()
                || matches!(character, '\u{2028}' | '\u{2029}')),
        "{what}: a control character or a line separator in {text:?}"
    );
    assert!(
        text.chars()
            .next()
            .is_some_and(|first| first.is_ascii_lowercase()),
        "{what}: the text does not start with a lower-case letter: {text:?}"
    );
    assert!(
        !text.ends_with('.'),
        "{what}: a full stop at the end of {text:?}"
    );
}

/// The check of an error, for a `CronError`: at most 320 characters (M3), M4 and G6.
pub fn check_cron_error(error: &CronError) {
    check_text(&error.to_string(), 320, "a CronError");
    assert!(error.source().is_none(), "source() of {error:?}");
}

/// The check of an error, for a `ZoneError`: at most 168 characters (M3), M4 and G6.
pub fn check_zone_error(error: &ZoneError) {
    check_text(&error.to_string(), 168, "a ZoneError");
    assert!(error.source().is_none(), "source() of {error:?}");
}

/// The check of an error, for a `ScheduleError`: its text is the text of the error inside
/// (M1), which is checked too, and it has no source (G6).
pub fn check_schedule_error(error: &ScheduleError) {
    match error {
        ScheduleError::Cron(inside) => {
            check_cron_error(inside);
            assert_eq!(error.to_string(), inside.to_string(), "{error:?}");
            check_text(&error.to_string(), 320, "a ScheduleError::Cron");
        }
        ScheduleError::Zone(inside) => {
            check_zone_error(inside);
            assert_eq!(error.to_string(), inside.to_string(), "{error:?}");
            check_text(&error.to_string(), 168, "a ScheduleError::Zone");
        }
    }
    assert!(error.source().is_none(), "source() of {error:?}");
}

/// Whether the fault is one of the two that this task adds.
pub fn is_schedule_fault(fault: &ValidationError) -> bool {
    matches!(
        fault,
        ValidationError::InvalidCron { .. } | ValidationError::InvalidTimeZone { .. }
    )
}

/// The check of an error, for a `ValidationError`. For the two faults of this task: at most
/// 348 and 200 characters (M3), M4, no source (V8), no step, and the message and the finding
/// of V4 and V7. Every other fault of a file is held against the rules that 101 gives its own
/// faults (101, M4 to M6 and G4).
pub fn check_fault(fault: &ValidationError) {
    let text = fault.to_string();
    match fault {
        ValidationError::InvalidCron { error } => {
            check_text(&text, 348, "InvalidCron");
            check_cron_error(error);
            assert_eq!(text, format!("schedule.cron is not valid: {error}"));
        }
        ValidationError::InvalidTimeZone { error } => {
            check_text(&text, 200, "InvalidTimeZone");
            check_zone_error(error);
            assert_eq!(text, format!("schedule.timezone is not valid: {error}"));
        }
        _ => {
            let length = text.chars().count();
            assert!(length <= 400, "{length} characters: {text}");
            assert!(
                !text.chars().any(|character| character.is_control()
                    || matches!(character, '\u{2028}' | '\u{2029}')),
                "a control character or a line separator in {text:?}"
            );
            assert!(
                text.chars()
                    .next()
                    .is_some_and(|first| first.is_ascii_lowercase() || first.is_ascii_digit()),
                "the start of {text:?}"
            );
            assert!(!text.ends_with('.'), "a full stop at the end of {text:?}");
        }
    }
    assert!(fault.source().is_none(), "source() of {fault:?}");

    let finding = fault.finding();
    assert_eq!(finding.layer, CheckLayer::File, "finding() of {fault:?}");
    assert_eq!(finding.to_string(), text, "finding() of {fault:?}");
    if is_schedule_fault(fault) {
        assert_eq!(fault.step(), None, "step() of {fault:?}");
        assert_eq!(fault.message(), text, "message() of {fault:?}");
        assert_eq!(finding.step, None, "finding() of {fault:?}");
        assert_eq!(finding.message, text, "finding() of {fault:?}");
    }
}

// ------------------------------------------------------------------------------------------
// The windows of section 6.4

/// The window with this label.
pub fn window(label: &str) -> &'static Window {
    let mut found = WINDOWS.iter().filter(|window| window.label == label);
    match (found.next(), found.next()) {
        (Some(window), None) => window,
        (None, _) => panic!("the table of section 6.4 has no window {label}"),
        (Some(_), Some(_)) => panic!("the table of section 6.4 has the window {label} twice"),
    }
}

/// The length of time that the column “After the one before” writes, in milliseconds:
/// `24 h`, `15 min`, `90 min`, `23 h 30 min`.
fn distance_millis(text: &str, label: &str) -> i64 {
    let words: Vec<&str> = text.split(' ').collect();
    let mut millis = 0;
    for pair in words.chunks(2) {
        let number: i64 = match pair.first().map(|digits| digits.parse()) {
            Some(Ok(number)) => number,
            _ => panic!("{label}: the distance {text:?} of the table is not understood"),
        };
        millis += match pair.get(1) {
            Some(&"h") => number * 3_600_000,
            Some(&"min") => number * 60_000,
            _ => panic!("{label}: the distance {text:?} of the table is not understood"),
        };
    }
    millis
}

/// The rows of a window as moments, r1 to rn. A row “a to b: each m minutes after the one
/// before” is built from the row before it and that distance, as the specification says. What
/// the table says about its own rows is checked on the way: the numbers of the rows, and the
/// column “After the one before” of every written row.
pub fn rows_of(window: &Window) -> Vec<Timestamp> {
    let label = window.label;
    let mut rows: Vec<Timestamp> = Vec::new();
    for row in window.rows {
        match *row {
            Row::At(number, moment, distance) => {
                assert_eq!(number, rows.len() + 1, "{label}: the number of a row");
                let moment = ts(moment);
                match rows.last() {
                    None => assert_eq!(distance, "", "{label}: row 1 has no row before it"),
                    Some(before) => assert_eq!(
                        moment.millis_since(*before),
                        distance_millis(distance, label),
                        "{label}: row {number} is {distance} after the row before it"
                    ),
                }
                rows.push(moment);
            }
            Row::Each(first, last, minutes) => {
                assert_eq!(first, rows.len() + 1, "{label}: the number of a row");
                assert!(first <= last, "{label}: the rows {first} to {last}");
                for number in first..=last {
                    let Some(before) = rows.last() else {
                        panic!("{label}: row {number} has no row before it");
                    };
                    rows.push(shifted(*before, minutes * 60_000));
                }
            }
        }
    }
    rows
}

/// “The recipe of a window” of the test cases, steps 1 to 6, on a timetable that must have
/// the fire times of the window. `case` is the number of the test case.
pub fn check_window(case: u32, window: &Window, timetable: &Timetable) {
    let label = window.label;
    let at = format!("case {case}, window {label}");
    let after = ts(window.after);
    let up_to = ts(window.up_to);
    let rows = rows_of(window);

    // Step 6: the rows are strictly ascending, each has the milliseconds 000, and their
    // number is the number in the heading. They lie after S and up to U.
    assert_eq!(rows.len(), window.fire_times, "{at}: the number of rows");
    let (Some(first), Some(last)) = (rows.first().copied(), rows.last().copied()) else {
        panic!("{at}: the window has no row");
    };
    for (index, row) in rows.iter().enumerate() {
        let number = index + 1;
        assert_eq!(
            row.as_unix_millis() % 1000,
            0,
            "{at}: row {number}, {row}, has milliseconds"
        );
        if let Some(before) = index.checked_sub(1).and_then(|before| rows.get(before)) {
            assert!(
                before < row,
                "{at}: row {number}, {row}, is not after {before}"
            );
        }
    }
    assert!(after < first, "{at}: row 1 is not after S");
    assert!(last <= up_to, "{at}: the last row is after U");

    // Step 1: next_after(S) is r1, and next_after(ri) is the next row.
    assert_eq!(
        timetable.next_after(after),
        Some(first),
        "{at}: next_after({after}), which is S, is row 1"
    );
    for (index, pair) in rows.windows(2).enumerate() {
        let (row, next) = (pair[0], pair[1]);
        assert_eq!(
            timetable.next_after(row),
            Some(next),
            "{at}: next_after({row}), which is row {}, is row {}",
            index + 1,
            index + 2
        );
    }

    // Step 2: next_after(rn) is None or later than U.
    let beyond = timetable.next_after(last);
    assert!(
        beyond.is_none_or(|moment| moment > up_to),
        "{at}: next_after({last}), which is the last row, is {beyond:?}: a fire time up to \
         {up_to} that the table does not have"
    );

    // Step 3: last_at_or_before(ri) is ri, and last_at_or_before(U) is rn.
    for (index, row) in rows.iter().enumerate() {
        assert_eq!(
            timetable.last_at_or_before(*row),
            Some(*row),
            "{at}: last_at_or_before({row}), which is row {}, is that row",
            index + 1
        );
    }
    assert_eq!(
        timetable.last_at_or_before(up_to),
        Some(last),
        "{at}: last_at_or_before({up_to}), which is U, is the last row"
    );

    // Step 4: last_at_or_before(ri − 1 ms) is the row before, from the second row.
    for (index, pair) in rows.windows(2).enumerate() {
        let (before, row) = (pair[0], pair[1]);
        let moment = shifted(row, -1);
        assert_eq!(
            timetable.last_at_or_before(moment),
            Some(before),
            "{at}: last_at_or_before({moment}), one millisecond before row {}, is row {}",
            index + 2,
            index + 1
        );
    }

    // Step 5: last_interval(ri) starts at the row before and ends at ri, from the second row.
    for (index, pair) in rows.windows(2).enumerate() {
        let (before, row) = (pair[0], pair[1]);
        let interval = timetable.last_interval(row);
        assert_eq!(
            interval.map(|interval| (interval.start(), interval.end())),
            Some((before, row)),
            "{at}: last_interval({row}), which is row {}, starts at row {} and ends at the \
             row itself",
            index + 2,
            index + 1
        );
    }
}

/// One of the cases 21 to 99: the recipe on the window with this label. The expression, the
/// zone and the number of fire times are those of the table of the test cases, which must
/// name what the heading of the window in the specification names.
pub fn check_window_case(case: u32, label: &str, expression: &str, zone_name: &str, count: usize) {
    let window = window(label);
    assert_eq!(
        (window.cron, window.zone, window.fire_times),
        (expression, zone_name, count),
        "case {case}: the test cases and section 6.4 name the window {label} differently"
    );
    check_window(case, window, &tt(window.cron, window.zone));
}

// ------------------------------------------------------------------------------------------
// The single calls of section 6.5

/// The row with this label.
pub fn point(label: &str) -> &'static Point {
    let mut found = POINTS.iter().filter(|point| point.label == label);
    match (found.next(), found.next()) {
        (Some(point), None) => point,
        (None, _) => panic!("the table of section 6.5 has no row {label}"),
        (Some(_), Some(_)) => panic!("the table of section 6.5 has the row {label} twice"),
    }
}

/// What a call of section 6.5 gives: a moment, or an interval by its `start()` and `end()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Moment(Option<Timestamp>),
    Span(Option<(Timestamp, Timestamp)>),
}

/// The call of a row, made on a timetable.
pub fn answer(timetable: &Timetable, call: &Call) -> Answer {
    match *call {
        Call::NextAfter(after) => Answer::Moment(timetable.next_after(ts(after))),
        Call::LastAtOrBefore(at) => Answer::Moment(timetable.last_at_or_before(ts(at))),
        Call::LastInterval(at) => Answer::Span(
            timetable
                .last_interval(ts(at))
                .map(|interval| (interval.start(), interval.end())),
        ),
    }
}

/// The result that a row prints for its call.
pub fn printed(point: &Point) -> Answer {
    let label = point.label;
    match (&point.call, &point.result) {
        (Call::NextAfter(_) | Call::LastAtOrBefore(_), Outcome::At(moment)) => {
            Answer::Moment(Some(ts(moment)))
        }
        (Call::NextAfter(_) | Call::LastAtOrBefore(_), Outcome::Nothing) => Answer::Moment(None),
        (Call::LastInterval(_), Outcome::FromTo(start, end)) => {
            Answer::Span(Some((ts(start), ts(end))))
        }
        (Call::LastInterval(_), Outcome::Nothing) => Answer::Span(None),
        (Call::NextAfter(_) | Call::LastAtOrBefore(_), Outcome::FromTo(..)) => {
            panic!("{label}: the table gives an interval for a call that returns a moment")
        }
        (Call::LastInterval(_), Outcome::At(_)) => {
            panic!("{label}: the table gives a moment for a call that returns an interval")
        }
    }
}

/// The call of a row as the table writes it, for the text of a failed assertion.
pub fn call_text(call: &Call) -> String {
    match call {
        Call::NextAfter(after) => format!("next_after({after})"),
        Call::LastAtOrBefore(at) => format!("last_at_or_before({at})"),
        Call::LastInterval(at) => format!("last_interval({at})"),
    }
}

/// One of the cases 100 to 174: the call of the row with this label, on `tt(expression,
/// zone)` of the row, gives the result of the row.
pub fn check_point_case(case: u32, label: &str) {
    let point = point(label);
    let timetable = tt(point.cron, point.zone);
    assert_eq!(
        answer(&timetable, &point.call),
        printed(point),
        "case {case}, row {label}: {} of {:?} in {}",
        call_text(&point.call),
        point.cron,
        point.zone
    );
}

// ------------------------------------------------------------------------------------------
// Workflow files

/// `F(top, extra)` of 101, section 6.1: `top` holds whole lines of the workflow, `extra` whole
/// lines of the step `a` and after them whole lines of the workflow.
pub fn f(top: &str, extra: &str) -> String {
    format!("format: 1\nname: w\n{top}steps:\n  - id: a\n    run: echo\n    timeout: 1m\n{extra}")
}

/// The row of section 6.6 with this label.
pub fn doc(label: &str) -> &'static Doc {
    let mut found = DOCS.iter().filter(|doc| doc.label == label);
    match (found.next(), found.next()) {
        (Some(doc), None) => doc,
        (None, _) => panic!("the table of section 6.6 has no file {label}"),
        (Some(_), Some(_)) => panic!("the table of section 6.6 has the file {label} twice"),
    }
}

/// The file of the row of section 6.6 with this label: `F(top, "")`.
pub fn doc_file(label: &str) -> String {
    f(doc(label).top, "")
}

/// A short form of a file for the message of a failed assertion.
pub fn shown(file: &str) -> String {
    if file.chars().count() <= 600 {
        format!("{file:?}")
    } else {
        let start: String = file.chars().take(600).collect();
        format!("{start:?}... ({} bytes)", file.len())
    }
}

/// The workflow of a file that must read.
pub fn workflow_of(file: &str) -> Workflow {
    match parse(file) {
        Ok(workflow) => workflow,
        Err(error) => panic!("the file did not read: {error:?}\n{error}\n{}", shown(file)),
    }
}

/// The `schedule` block of a file that must read and must have one. A `Schedule` of a test
/// comes from here and never from a struct literal.
pub fn schedule_of(file: &str) -> Schedule {
    match workflow_of(file).schedule {
        Some(schedule) => schedule,
        None => panic!("the file has no schedule: {}", shown(file)),
    }
}

/// “The check of both functions” of the test cases: what `check_bytes` says about a file
/// whose workflow and faults are known (V7; 101, F1 to F3).
fn check_both(file: &str, workflow: &Workflow, faults: &[ValidationError]) {
    let bytes = file.as_bytes();
    let check = check_bytes(bytes);
    assert_eq!(check_bytes(bytes), check, "{}", shown(file));
    assert_eq!(check.hash, ContentHash::of(bytes), "{}", shown(file));
    if faults.is_empty() {
        assert_eq!(check.result.as_ref(), Ok(workflow), "{}", shown(file));
    } else {
        assert_eq!(
            check.result,
            Err(FileError::Invalid(faults.to_vec())),
            "{}",
            shown(file)
        );
    }
    let findings: Vec<_> = faults.iter().map(ValidationError::finding).collect();
    assert_eq!(check.findings(), findings, "{}", shown(file));
    for (finding, fault) in check.findings().iter().zip(faults) {
        assert_eq!(finding.layer, CheckLayer::File, "{}", shown(file));
        if is_schedule_fault(fault) {
            assert_eq!(finding.step, None, "{}", shown(file));
            assert_eq!(finding.message, fault.to_string(), "{}", shown(file));
        }
    }
}

/// The faults of a file that must read: `validate` of the workflow that `parse` gives. Every
/// file of the cases 177 to 194 goes through here, so every one of them is validated twice
/// (101, G1 as X1 words it), goes through the check of both functions, and every fault
/// through the check of an error.
pub fn faults_of(file: &str) -> Vec<ValidationError> {
    let workflow = workflow_of(file);
    let faults = validate(&workflow);
    assert_eq!(validate(&workflow), faults, "{}", shown(file));
    for fault in &faults {
        if let ValidationError::InvalidTimeZone { error } = fault {
            database_is_there(error, "validate");
        }
        check_fault(fault);
    }
    check_both(file, &workflow, &faults);
    faults
}

/// Checks that the file has exactly these faults, by their `Display` texts, in this order.
/// Gives the faults, for a case that also compares their values.
pub fn assert_faults<T: AsRef<str>>(file: &str, expected: &[T]) -> Vec<ValidationError> {
    let faults = faults_of(file);
    let texts: Vec<String> = faults.iter().map(ToString::to_string).collect();
    let expected: Vec<&str> = expected.iter().map(AsRef::as_ref).collect();
    assert_eq!(texts, expected, "{}", shown(file));
    faults
}
