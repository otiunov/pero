//! Cases 33 to 35: steps whose log never reaches its cap, a step without a log and a log
//! that cannot be created: none of them has `log_stop` (specification, CK4 to CK6, CF1, CS2;
//! 121 J1).
//!
//! Nothing is stopped here, no step has a timeout, and every command ends at once.

use pero_acceptance::t0;
use pero_contracts::state::Exit;
use pero_contracts::step_log::LogStream;

use crate::support::{
    BOTH, Case, HEADER, HELLO, RAN, entry, names_in, shown, text_of, wrapper_ends_with_0,
};

/// The step of BOTH, with this cap when one is given.
async fn both_streams_are_in_the_log(cap: Option<u64>) {
    let case = Case::new();
    let step = match cap {
        None => case.step(BOTH),
        Some(cap) => case.step(BOTH).log_cap(cap),
    };

    let started = case.start(step).await;
    let result = case.result();
    wrapper_ends_with_0(started).await;
    let log = case.final_log();

    assert_eq!(result.exit, Exit::Exited { code: 0 }, "the cap {cap:?}");
    assert_eq!(result.stop, None, "the cap {cap:?}");
    assert_eq!(result.log_stop, None, "the cap {cap:?}");
    let text = case.result_text();
    assert!(!text.contains("log_stop"), "the cap {cap:?}: {text}");

    // The header and the two lines, in either order.
    let hello = entry(t0(), LogStream::Out, "hello");
    let oops = entry(t0(), LogStream::Err, "oops");
    assert!(
        log == [HEADER, &hello[..], &oops[..]].concat()
            || log == [HEADER, &oops[..], &hello[..]].concat(),
        "the cap {cap:?}: {}",
        shown(&log)
    );
    assert_eq!(log.len(), 80);
}

#[tokio::test(flavor = "local")]
async fn case_33_a_step_without_a_cap_and_one_with_the_largest_have_no_log_stop() {
    // (a) Without a cap: the document of 121, and the default cap.
    both_streams_are_in_the_log(None).await;
    // (b) In folders of its own: a cap above the largest is the largest.
    both_streams_are_in_the_log(Some(u64::MAX)).await;
}

#[tokio::test(flavor = "local")]
async fn case_34_a_cap_without_a_log_file_has_no_effect() {
    let case = Case::new();

    let step = case.step_without_log(HELLO).log_cap(65_536);
    let started = case.start(step).await;
    let result = case.result();
    wrapper_ends_with_0(started).await;

    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.log_stop, None);
    assert_eq!(names_in(&case.attempt), ["attempt-1.result.json"]);
}

#[tokio::test(flavor = "local")]
async fn case_35_a_log_that_cannot_be_created_is_not_a_log_that_was_given_up() {
    let case = Case::new();

    // The folder of the log file does not exist.
    let log_file = case.attempt.join("missing").join("attempt-1.log");
    let step = case
        .step_without_log(RAN)
        .log_file(text_of(&log_file))
        .log_cap(65_536);
    let started = case.start(step).await;
    let result = case.result();
    wrapper_ends_with_0(started).await;

    match &result.exit {
        Exit::NotStarted { error } => assert!(
            error.starts_with("cannot create the log file "),
            "{error:?}"
        ),
        other => panic!("the exit is {other:?}, not NotStarted"),
    }
    // `started_at == T0` is checked by `result`.
    assert_eq!(result.ended_at, t0());
    assert_eq!(result.stop, None);
    assert_eq!(result.log_stop, None);
    assert!(!case.work.join("ran.txt").exists());
}
