//! A run that needs attention or is broken, and a step that waits for its retry: the cases
//! 20 to 24 (specification, 5.4).

use pero_contracts::state::{RunStatus, StepStatus};
use pero_engine::RunError;
use pero_state::WriteStateError;

use crate::kit::{
    SIDE, THREE, WAIT2, after_first_launches, end_attempt, failed_with, launches_of, pending, waits,
};
use crate::support::{
    Event, Fixture, assert_status, at, ended, ending, exited, joined, key, names, rid_ref,
    run_state, start, started, statuses, waiting,
};

/// Fails unless `answer` is `RunError::WriteStepState` for the step `x`, from a write that
/// the store refused with `NotOwned`.
fn assert_refused_write(answer: Result<RunStatus, RunError>, x: &str) {
    match answer {
        Err(RunError::WriteStepState { run, step, source }) => {
            assert_eq!(run, rid_ref());
            assert_eq!(step, key(x));
            assert!(
                matches!(*source, WriteStateError::NotOwned { .. }),
                "{source:?}"
            );
        }
        other => panic!("not RunError::WriteStepState: {other:?}"),
    }
}

#[tokio::test(flavor = "local")]
async fn case_20_a_wait_is_dropped_when_the_run_needs_attention() {
    let fx = Fixture::new(THREE).await;

    let run = started(&fx.engine(), start()).await;
    let end = ending(run);
    fx.launched("a").await;
    fx.launched("b").await;
    fx.launched("c").await;
    end_attempt(&fx, "a", 1, 5, exited(1));
    pending(&fx, 1).await;
    fx.end_without("b", 6);
    fx.seen("run needs_attention").await;

    // The wait of `a` is dropped while `c` still runs.
    fx.settle().await;
    let reading = fx.clock.pending_sleeps();
    assert_eq!(reading, 0, "the pending sleeps after `run needs_attention`");

    // The moment of the retry passes, and nothing follows.
    fx.clock.set(at(35));
    fx.settle().await;
    let mut expected = names(&["a waiting_for_retry", "b lost", "run needs_attention"]);
    assert_eq!(after_first_launches(&fx, &["a", "b", "c"]), expected);
    assert!(
        !end.is_finished(),
        "end() answered while the attempt of c runs"
    );

    fx.end("c", 40, exited(0));
    assert_status(joined(end).await, RunStatus::NeedsAttention);
    fx.settle().await;
    expected.push("c success".to_owned());
    assert_eq!(after_first_launches(&fx, &["a", "b", "c"]), expected);
    assert_eq!(
        fx.stored_step("a").await,
        waits(&fx, "a", 35, vec![failed_with(1, 0, 5, 1)])
    );
    assert_eq!(
        fx.stored_run(&rid_ref()).await,
        run_state(RunStatus::NeedsAttention, None)
    );
    assert_eq!(fx.launched_steps(), names(&["a", "b", "c"]));
}

#[tokio::test(flavor = "local")]
async fn case_21_an_attempt_that_fails_after_the_run_needs_attention() {
    let fx = Fixture::new(SIDE).await;

    let run = started(&fx.engine(), start()).await;
    fx.launched("a").await;
    fx.launched("b").await;
    fx.end_without("b", 5);
    // "Then" between two ends: the test awaits what the first end brings.
    fx.seen("run needs_attention").await;
    end_attempt(&fx, "a", 1, 9, exited(1));
    let answer = ended(run).await;

    assert_status(answer, RunStatus::NeedsAttention);
    fx.settle().await;
    assert_eq!(
        after_first_launches(&fx, &["a", "b"]),
        names(&["b lost", "run needs_attention", "a waiting_for_retry"])
    );
    // The document is that of any run: the step waits, with its `retry_at`. No wait is
    // started for it.
    assert_eq!(
        fx.stored_step("a").await,
        waits(&fx, "a", 39, vec![failed_with(1, 0, 9, 1)])
    );
    assert_eq!(fx.clock.pending_sleeps(), 0);
    assert_eq!(launches_of(&fx, "a").len(), 1);
}

#[tokio::test(flavor = "local")]
async fn case_22_the_store_refuses_the_write_of_the_decision() {
    let fx = Fixture::new(WAIT2).await;
    fx.store.fail_write("a waiting_for_retry");

    let run = started(&fx.engine(), start()).await;
    fx.launched("a").await;
    end_attempt(&fx, "a", 1, 5, exited(1));
    let answer = ended(run).await;

    assert_refused_write(answer, "a");
    fx.settle().await;
    // No event follows the failed write.
    let events = fx.events();
    let failed = events
        .iter()
        .position(Event::failed)
        .expect("a write of the list failed");
    assert_eq!(events[failed].name(), "a waiting_for_retry");
    assert_eq!(failed + 1, events.len(), "{:?}", fx.names());
    assert_eq!(
        fx.stored_statuses().await,
        statuses(&[("a", StepStatus::Running), ("b", StepStatus::Waiting)])
    );
    assert_eq!(
        fx.stored_run(&rid_ref()).await,
        run_state(RunStatus::Running, None)
    );
    assert_eq!(fx.active().await, vec![rid_ref()]);
    assert_eq!(fx.launched_steps(), names(&["a"]));
    assert_eq!(fx.clock.pending_sleeps(), 0);
}

#[tokio::test(flavor = "local")]
async fn case_23_the_store_refuses_the_first_state_of_the_next_attempt() {
    let fx = Fixture::new(WAIT2).await;

    let run = started(&fx.engine(), start()).await;
    fx.launched("a").await;
    end_attempt(&fx, "a", 1, 5, exited(1));
    // The store fails the next write of the name, so the order is given only now.
    fx.seen("a waiting_for_retry").await;
    fx.store.fail_write("a running");
    fx.clock.set(at(35));
    let answer = ended(run).await;

    assert_refused_write(answer, "a");
    fx.settle().await;
    assert_eq!(fx.count("start a"), 1);
    assert_eq!(
        fx.stored_step("a").await,
        waits(&fx, "a", 35, vec![failed_with(1, 0, 5, 1)])
    );
    assert_eq!(fx.stored_step("b").await, waiting("b"));
    assert_eq!(
        fx.stored_run(&rid_ref()).await,
        run_state(RunStatus::Running, None)
    );
}

#[tokio::test(flavor = "local")]
async fn case_24_an_attempt_that_fails_in_a_broken_run() {
    let fx = Fixture::new(SIDE).await;
    fx.store.fail_write("b success");

    let run = started(&fx.engine(), start()).await;
    let end = ending(run);
    fx.launched("a").await;
    fx.launched("b").await;
    fx.end("b", 5, exited(0));
    // "Then" between two ends: the store lists the write that it fails.
    fx.seen("b success").await;
    fx.settle().await;
    assert!(
        !end.is_finished(),
        "end() answered while the attempt of a runs"
    );
    end_attempt(&fx, "a", 1, 9, exited(1));
    let answer = joined(end).await;

    assert_refused_write(answer, "b");
    fx.settle().await;
    // The write of `a` is the one that a broken run still tries, and it passed.
    let events = fx.events();
    let written: Vec<&Event> = events
        .iter()
        .filter(|event| event.name() == "a waiting_for_retry")
        .collect();
    assert_eq!(written.len(), 1, "{:?}", fx.names());
    assert!(!written[0].failed());
    assert!(fx.index("b success") < fx.index("a waiting_for_retry"));
    assert_eq!(
        fx.stored_step("a").await,
        waits(&fx, "a", 39, vec![failed_with(1, 0, 9, 1)])
    );
    assert_eq!(fx.stored_step("b").await.status, StepStatus::Running);
    assert_eq!(
        fx.stored_run(&rid_ref()).await,
        run_state(RunStatus::Running, None)
    );
    assert_eq!(fx.clock.pending_sleeps(), 0);
    assert_eq!(fx.count("start a"), 1);
}
