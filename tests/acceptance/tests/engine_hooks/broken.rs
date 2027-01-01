//! A write that the store refuses: the cases 9 and 14 (specification, CL7).

use pero_contracts::state::RunStatus;
use pero_engine::RunError;
use pero_state::WriteStateError;

use crate::kit::{Bench, HOOKS, PAIR, key_of, started};
use crate::support::{ended, exited, names, rid_ref, start};

/// Fails unless the answer is `RunError::WriteStepState` for `on_success.0` with the cause
/// `NotOwned`.
fn assert_step_write_failed(answer: Result<RunStatus, RunError>) {
    match answer {
        Err(RunError::WriteStepState { run, step, source }) => {
            assert_eq!(run, rid_ref());
            assert_eq!(step, key_of("on_success.0"));
            assert!(
                matches!(*source, WriteStateError::NotOwned { .. }),
                "{source:?}"
            );
        }
        other => panic!("not RunError::WriteStepState: {other:?}"),
    }
}

/// Fails unless the answer is `RunError::WriteRunState` with the cause `NotOwned`.
fn assert_run_write_failed(answer: Result<RunStatus, RunError>) {
    match answer {
        Err(RunError::WriteRunState { run, source }) => {
            assert_eq!(run, rid_ref());
            assert!(
                matches!(*source, WriteStateError::NotOwned { .. }),
                "{source:?}"
            );
        }
        other => panic!("not RunError::WriteRunState: {other:?}"),
    }
}

/// A row of case 9: HOOKS, the store fails the write of this name once, `a` ends with code
/// 0 at T0 + 5 s, and every entry that is launched ends with code 0. What every row
/// expects is compared here: the refused write is the last event, the run is still active,
/// and its state in the store is `running`.
async fn a_refused_write(name: &str) -> (Bench, Result<RunStatus, RunError>) {
    let b = Bench::new(HOOKS).await;
    b.fx.store.fail_write(name);

    let run = started(&b.engine(), start()).await;
    b.launched_now("a").await;
    b.end("a", 5, exited(0));
    let answer = b.run_out(run, &[]).await;
    b.fx.settle().await;

    let events = b.fx.events();
    let last = events.last().expect("the list of events is not empty");
    assert_eq!(last.name(), name, "the last event: {:?}", b.fx.names());
    assert!(last.failed(), "the last event is not the refused write");
    assert_eq!(b.fx.count(name), 1, "the refused write was tried again");
    assert_eq!(b.fx.active().await, vec![rid_ref()]);
    assert_eq!(b.fx.stored_run(&rid_ref()).await.status, RunStatus::Running);
    assert_eq!(b.launcher.open_attempts(), 0);
    (b, answer)
}

#[tokio::test(flavor = "local")]
async fn case_09_row_1_the_first_state_of_an_entry_is_refused() {
    let (b, answer) = a_refused_write("on_success.0 waiting").await;

    assert_step_write_failed(answer);
    assert_eq!(b.launched_entries(), Vec::<String>::new());
    assert_eq!(b.entry_events(), names(&["on_success.0 waiting"]));
}

#[tokio::test(flavor = "local")]
async fn case_09_row_2_the_running_state_of_an_entry_is_refused() {
    let (b, answer) = a_refused_write("on_success.0 running").await;

    assert_step_write_failed(answer);
    assert_eq!(b.launched_entries(), Vec::<String>::new());
    assert_eq!(
        b.entry_events(),
        names(&["on_success.0 waiting", "on_success.0 running"])
    );
}

#[tokio::test(flavor = "local")]
async fn case_09_row_3_the_end_of_an_entry_is_refused() {
    let (b, answer) = a_refused_write("on_success.0 success").await;

    assert_step_write_failed(answer);
    assert_eq!(b.launched_entries(), ["on_success.0"]);
    assert!(
        b.entry_events()
            .iter()
            .all(|name| !name.contains("always.0")),
        "an event of always.0 follows the refused write: {:?}",
        b.fx.names()
    );
}

#[tokio::test(flavor = "local")]
async fn case_09_row_4_the_finished_state_is_refused() {
    let (b, answer) = a_refused_write("run success").await;

    assert_run_write_failed(answer);
    assert_eq!(b.launched_entries(), ["on_success.0", "always.0"]);
}

#[tokio::test(flavor = "local")]
async fn case_14_a_run_that_needs_attention_and_is_broken_has_no_close() {
    let b = Bench::new(PAIR).await;
    b.fx.store.fail_write("run needs_attention");

    let run = started(&b.engine(), start()).await;
    b.launched_now("a").await;
    b.launched_now("b").await;
    b.end_without("a", 5);
    b.fx.seen("run needs_attention").await;
    b.end("b", 9, exited(0));
    let answer = ended(run).await;
    b.fx.settle().await;

    assert_run_write_failed(answer);
    assert_eq!(b.fx.names().last().map(String::as_str), Some("b success"));
    assert_eq!(b.entry_events(), Vec::<String>::new());
    assert_eq!(b.launched(), ["a", "b"]);
}
