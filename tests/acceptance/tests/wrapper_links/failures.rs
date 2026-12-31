//! Cases 25 to 28: a result and a log that cannot be written (specification, NF3 to NF6,
//! NG1, NG5, NS1 to NS3, NK8, NK9; 121 J1).
//!
//! A folder at a temporary name fails the call and stays, with what is in it; a rename that
//! fails removes the file of the call; a folder that does not exist is the error of the
//! system. A result that cannot be written ends the wrapper with the code 1 and without a
//! result file, after the command has run to its end and the log is complete. Every command
//! ends at once, and the test waits for the end of the wrapper before it looks at any name.

use pero_acceptance::t0;
use pero_contracts::state::Exit;

use crate::support::{
    Case, HELLO, Link, RAN, create_folder, hello_log, is_an_empty_folder, is_plain_file_with,
    is_the_staged_folder, nothing_has_the_name, text_of,
};

#[tokio::test(flavor = "local")]
async fn case_25_a_folder_at_the_temporary_name_of_the_result_fails_the_result_and_stays() {
    let case = Case::new();
    case.stage_folder_with_a_file(&case.tmp_result);

    let started = case.start(case.step(RAN)).await;
    case.ends_with(started, 1).await;

    nothing_has_the_name(&case.result);
    // The command ran, and the log is complete.
    is_plain_file_with(&case.work.join("ran.txt"), b"ran\n");
    is_plain_file_with(&case.log, &hello_log());
    // The folder stays, with what is in it.
    is_the_staged_folder(&case.tmp_result);
    case.attempt_holds_exactly(&[".attempt-1.result.json.tmp", "attempt-1.log"]);
    case.picture_is_unchanged();
}

#[tokio::test(flavor = "local")]
async fn case_26_a_result_whose_rename_fails_removes_its_file_and_has_written_through_no_link() {
    let case = Case::new();
    // An empty folder at the name of the result, so that the rename fails, and a link at
    // the temporary name of the result.
    create_folder(&case.result);
    case.stage(Link::S, &case.tmp_result);

    let started = case.start(case.step(HELLO)).await;
    case.ends_with(started, 1).await;

    is_an_empty_folder(&case.result);
    // The link is gone, and so is the file of the call.
    nothing_has_the_name(&case.tmp_result);
    is_plain_file_with(&case.log, &hello_log());
    case.attempt_holds_exactly(&["attempt-1.log", "attempt-1.result.json"]);
    // The result was not written into the file behind the link before the rename failed.
    case.picture_is_unchanged();
}

#[tokio::test(flavor = "local")]
async fn case_27_a_result_in_a_folder_that_does_not_exist_is_not_written_and_creates_no_folder() {
    let case = Case::new();
    let missing = case.attempt.join("missing");
    let result_file = missing.join("attempt-1.result.json");

    let step = case.step_with_result_file(HELLO, &result_file);
    let started = case.start(step).await;
    case.ends_with(started, 1).await;

    nothing_has_the_name(&missing);
    is_plain_file_with(&case.log, &hello_log());
    case.attempt_holds_exactly(&["attempt-1.log"]);
}

#[tokio::test(flavor = "local")]
async fn case_28_a_folder_at_the_temporary_name_of_the_log_stops_the_step_before_it_starts() {
    let case = Case::new();
    case.stage_folder_with_a_file(&case.tmp_log);

    let started = case.start(case.step(RAN)).await;
    case.ends_with(started, 0).await;

    // `started_at == T0` is checked by `result`.
    let result = case.result();
    match &result.exit {
        Exit::NotStarted { error } => {
            let start = format!("cannot create the log file {}: ", text_of(&case.log));
            assert!(
                error.starts_with(&start),
                "the error {error:?} does not begin with {start:?}"
            );
        }
        other => panic!("the exit is {other:?}, not NotStarted"),
    }
    assert_eq!(result.ended_at, t0(), "{result:?}");
    assert_eq!(result.stop, None, "{result:?}");
    assert_eq!(result.log_stop, None, "{result:?}");
    // The command did not run, and no log was created.
    nothing_has_the_name(&case.work.join("ran.txt"));
    nothing_has_the_name(&case.log);
    // The folder stays, with what is in it.
    is_the_staged_folder(&case.tmp_log);
    case.attempt_holds_exactly(&[".attempt-1.log.tmp", "attempt-1.result.json"]);
}
