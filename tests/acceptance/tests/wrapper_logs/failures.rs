//! Cases 70 to 74: failures of the start and of the log, a log file that is in the way, a
//! step without a log file, and the order at the end (specification, G2, G6 to G8, J1, J5,
//! B2, B3, D1, H5; 120 E3).
//!
//! Nothing is stopped here, and every command ends at once.

use std::fs::File;
use std::io::Read;

use pero_acceptance::{t0, wait_for};
use pero_contracts::state::Exit;

use crate::support::{
    BOTH, COUNT, Case, ERR, HEADER, OUT, RAN, line, names_in, read_bytes, read_log, text_of,
    wrapper_ends_with_0,
};

#[tokio::test(flavor = "local")]
async fn case_070_a_command_that_cannot_be_started_leaves_a_log_of_the_header() {
    let case = Case::new();

    // The working directory does not exist.
    let missing = case.work.join("missing");
    let started = case.start(case.step_in(RAN, &missing)).await;
    let result = case.result();
    wrapper_ends_with_0(started).await;

    match &result.exit {
        Exit::NotStarted { error } => {
            assert!(!error.is_empty());
            assert!(!error.contains('\n'), "{error:?}");
        }
        other => panic!("the exit is {other:?}, not NotStarted"),
    }
    // `started_at == T0` is checked by `result`.
    assert_eq!(result.ended_at, t0());
    assert_eq!(result.stop, None);
    assert!(case.final_log().is_empty());
    assert_eq!(case.log_bytes(), HEADER);
}

#[tokio::test(flavor = "local")]
async fn case_071_a_log_that_cannot_be_created_stops_the_step_before_it_starts() {
    let case = Case::new();

    // The folder of the log file does not exist.
    let log_file = case.attempt.join("missing").join("attempt-1.log");
    let step = case.step_without_log(RAN).log_file(text_of(&log_file));
    let started = case.start(step).await;
    let result = case.result();
    wrapper_ends_with_0(started).await;

    match &result.exit {
        Exit::NotStarted { error } => {
            let start = format!("cannot create the log file {}: ", text_of(&log_file));
            match error.strip_prefix(&start) {
                // The text of the error of the system follows.
                Some(rest) => assert!(!rest.is_empty(), "{error:?}"),
                None => panic!("the error {error:?} does not begin with {start:?}"),
            }
            assert!(!error.contains('\n'), "{error:?}");
        }
        other => panic!("the exit is {other:?}, not NotStarted"),
    }
    // `started_at == T0` is checked by `result`.
    assert_eq!(result.ended_at, t0());
    assert_eq!(result.stop, None);
    assert!(!case.work.join("ran.txt").exists());
    assert!(!log_file.exists());
}

#[tokio::test(flavor = "local")]
async fn case_072_a_file_at_the_path_of_the_log_is_replaced_and_never_changed() {
    let case = Case::new();
    std::fs::write(&case.log_file, b"stale\n").unwrap();
    let mut old = File::open(&case.log_file).unwrap();

    let started = case.start(case.step(BOTH)).await;
    // The checks that every result gets.
    case.result();
    wrapper_ends_with_0(started).await;
    let log = case.final_log();

    // The two lines of case 51, in either order.
    let hello = line(t0(), OUT, false, "hello");
    let oops = line(t0(), ERR, false, "oops");
    assert!(
        log == [hello.clone(), oops.clone()] || log == [oops, hello],
        "{log:?}"
    );
    // The handle that was opened before still reads the old bytes.
    let mut through_old = Vec::new();
    old.read_to_end(&mut through_old).unwrap();
    assert_eq!(through_old, b"stale\n");
}

#[tokio::test(flavor = "local")]
async fn case_073_a_step_without_a_log_file_has_no_log_and_its_mask_has_no_effect() {
    let case = Case::new();

    let step = case.step_without_log(BOTH).mask(["hello"]);
    let started = case.start(step).await;
    let result = case.result();
    wrapper_ends_with_0(started).await;

    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(names_in(&case.attempt), ["attempt-1.result.json"]);
}

#[tokio::test(flavor = "local")]
async fn case_074_once_the_result_exists_the_log_never_changes_again() {
    let case = Case::new();

    let started = case.start(case.step(COUNT)).await;
    // The bytes of the log file at the very look that finds the result file.
    let what = format!("the result file {}", case.result_file.display());
    let at_the_result = wait_for(&what, || {
        case.result_file
            .exists()
            .then(|| read_bytes(&case.log_file))
    });
    // The checks that every result gets.
    case.result();
    wrapper_ends_with_0(started).await;
    let after_the_end = case.log_bytes();

    assert!(
        at_the_result == after_the_end,
        "the log file changed after the result file was there: {} bytes then, {} bytes after the end of the wrapper",
        at_the_result.len(),
        after_the_end.len()
    );
    assert_eq!(at_the_result.last(), Some(&b'\n'));
    let read = read_log(&at_the_result);
    assert_eq!(read.unfinished, 0);
    assert_eq!(read.lines.len(), 400);
}
