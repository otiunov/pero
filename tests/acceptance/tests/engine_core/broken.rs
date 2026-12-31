//! A store that refuses a write: the cases 59 to 62 (specification, 5.13). In each case the
//! store fails the write named with `WriteStateError::NotOwned`.

use pero_contracts::state::{RunStatus, StepStatus};
use pero_engine::RunError;
use pero_state::WriteStateError;

use crate::support::{
    CHAIN, DIAMOND, Event, Fixture, ONE, ended, ending, exited, joined, key, names, one_step_run,
    rid_ref, start, started, statuses,
};

/// Fails unless the answer is `RunError::WriteStepState` for the step `a` with the cause
/// `NotOwned`.
fn assert_step_write_failed(answer: Result<RunStatus, RunError>) {
    match answer {
        Err(RunError::WriteStepState { run, step, source }) => {
            assert_eq!(run, rid_ref());
            assert_eq!(step, key("a"));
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

#[tokio::test(flavor = "local")]
async fn case_59_the_first_state_of_an_attempt() {
    let fx = Fixture::new(CHAIN).await;
    fx.store.fail_write("a running");

    let run = started(&fx.engine(), start()).await;
    let answer = ended(run).await;

    assert_step_write_failed(answer);
    // No event follows the failed write, and so no launch.
    fx.settle().await;
    assert_eq!(fx.names(), names(&["create", "run running", "a running"]));
    assert!(fx.events().last().is_some_and(Event::failed));
    assert_eq!(fx.stored_run(&rid_ref()).await.status, RunStatus::Running);
    assert_eq!(
        fx.stored_statuses().await,
        statuses(&[
            ("a", StepStatus::Waiting),
            ("b", StepStatus::Waiting),
            ("c", StepStatus::Waiting),
        ])
    );
    assert_eq!(fx.active().await, vec![rid_ref()]);
}

#[tokio::test(flavor = "local")]
async fn case_60_the_end_of_an_attempt_while_another_runs() {
    let fx = Fixture::new(DIAMOND).await;
    fx.store.fail_write("a success");
    let gate = fx.gate_at_once();

    let run = started(&fx.gated(&gate), start()).await;
    fx.launched("c").await;
    let end = ending(run);
    fx.end("a", 5, exited(0));
    fx.seen("a success").await;

    // `end()` answers only after `c success`.
    fx.settle().await;
    assert!(
        !end.is_finished(),
        "end() answered while the attempt of c still ran"
    );
    fx.end("c", 6, exited(0));
    assert_step_write_failed(joined(end).await);
    fx.settle().await;

    let events = fx.events();
    let failed = events
        .iter()
        .position(Event::failed)
        .expect("a write of the list failed");
    assert_eq!(events[failed].name(), "a success");
    // Before the failed write the gate was asked for the run, for `a` and for `c`.
    let requests: Vec<String> = events[..failed]
        .iter()
        .filter(|event| event.is_request())
        .map(Event::name)
        .collect();
    assert_eq!(requests, names(&["ask run", "ask a", "ask c"]));
    // After it, the writes, launches and requests are `c success` and nothing more. The
    // drops of permits are not compared.
    let after: Vec<String> = events[failed + 1..]
        .iter()
        .filter(|event| event.is_write() || event.is_launch() || event.is_request())
        .map(Event::name)
        .collect();
    assert_eq!(after, names(&["c success"]));

    assert_eq!(
        fx.stored_statuses().await,
        statuses(&[
            ("a", StepStatus::Running),
            ("b", StepStatus::Waiting),
            ("c", StepStatus::Success),
            ("d", StepStatus::Waiting),
        ])
    );
    assert_eq!(fx.stored_run(&rid_ref()).await.status, RunStatus::Running);
}

#[tokio::test(flavor = "local")]
async fn case_61_the_run_state_running() {
    let fx = Fixture::new(ONE).await;
    fx.store.fail_write("run running");
    let gate = fx.gate_at_once();

    let run = started(&fx.gated(&gate), start()).await;
    let answer = ended(run).await;

    assert_run_write_failed(answer);
    fx.settle().await;
    let requests: Vec<String> = fx
        .events()
        .iter()
        .filter(|event| event.is_request())
        .map(Event::name)
        .collect();
    assert_eq!(requests, names(&["ask run"]));
    assert_eq!(fx.launched_steps(), names(&[]));
    assert_eq!(fx.stored_run(&rid_ref()).await.status, RunStatus::Queued);
}

#[tokio::test(flavor = "local")]
async fn case_62_the_finished_run_state() {
    let fx = Fixture::new(ONE).await;
    fx.store.fail_write("run success");

    let answer = one_step_run(&fx, &fx.engine()).await;

    assert_run_write_failed(answer);
    fx.settle().await;
    assert_eq!(fx.stored_step("a").await.status, StepStatus::Success);
    assert_eq!(fx.stored_run(&rid_ref()).await.status, RunStatus::Running);
    // That write was tried once (Z2).
    assert_eq!(fx.count("run success"), 1);
}
