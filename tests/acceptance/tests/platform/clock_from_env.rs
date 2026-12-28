//! Cases 28 to 30: the clock of a process (specification, CE2 and CE3).
//!
//! A test cannot set a variable of its own process without `unsafe`. So each case starts a
//! child, the test executable itself, that runs the one helper test of this module with
//! `PERO_TEST_CLOCK` set or removed, and reads the line that the helper prints.

use std::ffi::OsStr;
use std::fs;

use pero_contracts::{Clock, Timestamp};
use pero_platform::{SystemClock, TEST_CLOCK_ENV, clock_from_env};

use crate::support::helper_child;

/// The helper prints only when this variable is set.
const MARKER: &str = "PERO_ACCEPTANCE_014_PRINT_CLOCK";

/// The name of the helper test, as `--exact` wants it.
const HELPER: &str = "clock_from_env::helper_print_the_clock_of_this_process";

/// Not a test case: the child of cases 28 to 30. It calls `clock_from_env()` once and prints a
/// line feed and one line: `CHILD now=` and the time, or `CHILD error=` and the error. The line
/// feed comes first because the test harness may have written the name of the test on the same
/// line.
#[test]
fn helper_print_the_clock_of_this_process() {
    if std::env::var_os(MARKER).is_none() {
        return;
    }
    match clock_from_env() {
        Ok(clock) => println!("\nCHILD now={}", clock.now()),
        Err(error) => println!("\nCHILD error={error}"),
    }
}

/// What the child prints, without `CHILD `. `variable` is the value of `PERO_TEST_CLOCK` in
/// the child; without one the variable is removed from its environment.
fn child_prints(variable: Option<&OsStr>) -> String {
    let mut command = helper_child(HELPER, MARKER, "1");
    match variable {
        Some(value) => command.env(TEST_CLOCK_ENV, value),
        None => command.env_remove(TEST_CLOCK_ENV),
    };
    let output = command.output().unwrap();
    let printed = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(
        output.status.success(),
        "the child ended with {}: {printed}",
        output.status
    );

    let mut lines = printed
        .lines()
        .filter_map(|line| line.strip_prefix("CHILD "));
    let line = match lines.next() {
        Some(line) => line.to_owned(),
        None => panic!("the child printed no line that starts with `CHILD `: {printed}"),
    };
    assert_eq!(lines.next(), None, "the child printed two lines: {printed}");
    line
}

#[test]
fn case_28_with_the_variable_set_the_clock_reads_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("clock");
    fs::write(&path, "2031-01-02T03:04:05.678Z\n").unwrap();

    assert_eq!(
        child_prints(Some(path.as_os_str())),
        "now=2031-01-02T03:04:05.678Z"
    );
}

#[test]
fn case_29_with_the_variable_set_a_bad_file_is_an_error_and_never_the_system_clock() {
    let dir = tempfile::tempdir().unwrap();

    // (a) A path that does not exist.
    let missing = dir.path().join("missing");
    assert_eq!(
        child_prints(Some(missing.as_os_str())),
        format!(
            "error=cannot read the test clock file {}",
            missing.display()
        )
    );

    // (b) The empty value: the text ends with the space.
    assert_eq!(
        child_prints(Some(OsStr::new(""))),
        "error=cannot read the test clock file "
    );

    // (c) A file that holds no timestamp.
    let tomorrow = dir.path().join("tomorrow");
    fs::write(&tomorrow, "tomorrow").unwrap();
    assert_eq!(
        child_prints(Some(tomorrow.as_os_str())),
        format!(
            "error=the test clock file {} does not hold a timestamp",
            tomorrow.display()
        )
    );
}

#[test]
fn case_30_without_the_variable_the_clock_is_the_system_clock() {
    let before = SystemClock::new().now();
    let printed = child_prints(None);
    let after = SystemClock::new().now();

    let text = match printed.strip_prefix("now=") {
        Some(text) => text,
        None => panic!("the child printed {printed:?}, expected a time"),
    };
    let t = match text.parse::<Timestamp>() {
        Ok(t) => t,
        Err(error) => panic!("the child printed a time that is no timestamp: {error}"),
    };
    assert!(
        before.as_unix_millis() - 2000 <= t.as_unix_millis(),
        "the child read {t}, the test read {before} before it"
    );
    assert!(
        t.as_unix_millis() <= after.as_unix_millis() + 2000,
        "the child read {t}, the test read {after} after it"
    );
}
