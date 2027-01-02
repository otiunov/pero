//! The cases 50 to 61: hooks and notifications.

use std::rc::Rc;

use pero_contracts::state::{FailureReason, RunStatus, StepStatus};
use pero_engine::{RunError, StartedRun, Unlimited};

use crate::adopt_kit::{RecHistory, p2, q, quartet, sequence};
use crate::hooks_kit::{HOOKS, NOTE, PAIR, SET, TWO};
use crate::kit::{
    Cancelling, ENDSEC, OK2, Rig, TOKEN_204, Wait, asked, assert_early, assert_ended,
    assert_entry_waiting, driven, ended, start_run, the_attempt,
};
use crate::queued::a_run_that_waits_for_its_place;
use crate::support::{at, names, rid_ref};

/// The start of the cases 50, 52 and 60: HOOKS; `a` is launched; `cancel` at T0 + 10 s; `a`
/// is stopped at T0 + 20 s; `always.0` is launched.
async fn a_cancel_close_at_its_entry() -> (Rig, Cancelling, StartedRun) {
    let rig = Rig::accepted(HOOKS).await;
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;
    asked(rig.cancel_at(&engine, 10).await);
    rig.stopped("a", 20).await;
    rig.launched("always.0").await;
    (rig, engine, run)
}

// ------------------------------------------------------------------ case 50

#[tokio::test(flavor = "local")]
async fn case_50_always_runs_and_the_other_hooks_do_not() {
    let (rig, _engine, run) = a_cancel_close_at_its_entry().await;
    rig.fx.settle().await;

    assert_eq!(rig.fx.names_after("a failed"), quartet("always.0"));
    assert_eq!(
        rig.launch("always.0").env,
        rig.henv("always.0", "cancelled", "a")
    );

    rig.ends("always.0", 30, 0);

    rig.ends_cancelled_at(run, 30, &[10]).await;
    assert_eq!(
        rig.fx.names_after("a failed"),
        sequence(&["*always.0", "always.0 success", "run cancelled"])
    );
    assert_eq!(rig.stored_opt("on_success.0").await, None);
    assert_eq!(rig.stored_opt("on_failure.0").await, None);
}

// ------------------------------------------------------------------ case 51

#[tokio::test(flavor = "local")]
async fn case_51_no_notification() {
    let rig = Rig::accepted(NOTE).await;
    rig.earlier(NOTE, 3600, RunStatus::Success).await;
    let engine = rig.engine().with_history(Rc::clone(&rig.history));
    let run = start_run(&engine).await;
    rig.launched("a").await;

    asked(rig.cancel_at(&engine, 10).await);
    rig.stopped("a", 20).await;

    rig.ends_cancelled(run, &[10]).await;
    rig.fx.settle().await;
    assert_eq!(rig.entries().await, names(&[]));
    assert_eq!(rig.history.asked(), 0);
}

// ------------------------------------------------------------------ case 52

#[tokio::test(flavor = "local")]
async fn case_52_a_second_cancel_during_the_cancel_close() {
    let (rig, engine, run) = a_cancel_close_at_its_entry().await;
    rig.fx.settle().await;
    let (events, records) = (rig.fx.names(), rig.records());

    asked(rig.cancel_at(&engine, 25).await);
    rig.fx.settle().await;

    // No `stop always.0`, and no event was added.
    assert_eq!(rig.records(), records);
    assert_eq!(rig.fx.names(), events);

    rig.ends("always.0", 30, 0);
    rig.ends_cancelled(run, &[10]).await;
}

// ------------------------------------------------------------------ case 53

#[tokio::test(flavor = "local")]
async fn case_53_a_cancel_during_a_finish_close() {
    let rig = Rig::accepted(OK2).await;
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;
    rig.ends("a", 5, 0);
    rig.launched("on_success.0").await;

    asked(rig.cancel_at(&engine, 10).await);
    rig.stopped("on_success.0", 20).await;
    rig.launched("always.0").await;

    let entry = rig.stored("on_success.0").await;
    assert_eq!(entry.status, StepStatus::Failed);
    assert_eq!(the_attempt(&entry).reason, Some(FailureReason::Stopped));
    assert_eq!(rig.stored_opt("on_success.1").await, None);
    assert_eq!(
        rig.fx.names_after("on_success.0 failed"),
        quartet("always.0")
    );
    // The failed step is empty.
    assert_eq!(
        rig.launch("always.0").env,
        rig.henv("always.0", "cancelled", "")
    );

    rig.ends("always.0", 30, 0);

    rig.ends_cancelled_at(run, 30, &[10]).await;
    assert!(
        !rig.run_statuses_written().contains(&RunStatus::Success),
        "{:?}",
        rig.fx.names()
    );
}

// ------------------------------------------------------------------ case 54

#[tokio::test(flavor = "local")]
async fn case_54_a_cancel_while_an_always_entry_of_the_finish_close_runs() {
    let rig = Rig::accepted(TWO).await;
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;
    rig.ends("a", 5, 1);
    rig.launched("on_failure.0").await;
    rig.ends("on_failure.0", 6, 0);
    rig.launched("on_failure.1").await;
    rig.ends("on_failure.1", 7, 0);
    rig.launched("always.0").await;
    assert_eq!(rig.told("always.0").as_deref(), Some("failed"));

    asked(rig.cancel_at(&engine, 10).await);
    rig.stopped("always.0", 20).await;
    rig.launched("always.1").await;

    assert_eq!(
        rig.launch("always.1").env,
        rig.henv("always.1", "cancelled", "a")
    );
    rig.ends("always.1", 30, 0);

    rig.ends_cancelled(run, &[10]).await;
    assert_eq!(rig.recorded("stop always.0"), 1);
    let entry = rig.stored("always.0").await;
    assert_eq!(entry.status, StepStatus::Failed);
    assert_eq!(the_attempt(&entry).reason, Some(FailureReason::Stopped));
    // It is not launched again.
    assert_eq!(rig.launches("always.0").len(), 1);
    assert!(
        !rig.run_statuses_written().contains(&RunStatus::Failed),
        "{:?}",
        rig.fx.names()
    );
}

// ------------------------------------------------------------------ case 55

/// The start of case 55: PAIR with an earlier run `P(3600, success)` and the recording
/// history; `b` ends with code 0; the wait of `a` ends with the exit status 0 and no result
/// at T0 + 5 s; `on_failure.0` is launched.
async fn an_attention_close_at_its_entry() -> (Rig, Cancelling<Unlimited, RecHistory>, StartedRun) {
    let rig = Rig::accepted(PAIR).await;
    rig.earlier(PAIR, 3600, RunStatus::Success).await;
    let engine = rig.engine().with_history(Rc::clone(&rig.history));
    let run = start_run(&engine).await;
    rig.launched("a").await;
    rig.launched("b").await;
    rig.ends("b", 4, 0);
    rig.fx.seen("b success").await;
    rig.ends_without("a", 5, Wait::Exit0);
    rig.launched("on_failure.0").await;
    (rig, engine, run)
}

#[tokio::test(flavor = "local")]
async fn case_55_a_cancel_during_the_attention_close() {
    let (rig, engine, run) = an_attention_close_at_its_entry().await;
    let lost = rig.stored("a").await;
    assert_eq!(lost.status, StepStatus::Lost);

    asked(rig.cancel_at(&engine, 10).await);
    rig.stopped("on_failure.0", 20).await;
    rig.launched("always.0").await;

    assert_eq!(
        rig.launch("always.0").env,
        rig.henv("always.0", "cancelled", "a")
    );
    rig.ends("always.0", 30, 0);

    // `end()` answers `Ok(Cancelled)`, and not `Ok(NeedsAttention)`.
    rig.ends_cancelled(run, &[10]).await;
    assert_eq!(rig.recorded("stop on_failure.0"), 1);
    // The run task knows that the wrapper of `a` has ended: its process is not asked to stop.
    assert_eq!(rig.stop_requests(), names(&[]));
    assert_eq!(rig.stored_opt("notify_failed.0").await, None);
    assert_eq!(rig.history.asked(), 0);
    // No sleep was made, and `is_alive` was not asked for `a`, whose process is `Q`.
    assert_eq!(rig.sleeps(), 0);
    assert_eq!(rig.launcher.questions(&q()), 0);
    assert_eq!(rig.stored("a").await, lost);
}

/// The second form of case 55, which design review 2 added (N3, for HK9).
#[tokio::test(flavor = "local")]
async fn case_55_an_entry_of_the_attention_close_whose_wait_answers_an_error() {
    let (rig, engine, run) = an_attention_close_at_its_entry().await;

    asked(rig.cancel_at(&engine, 10).await);
    rig.record_seen("stop on_failure.0").await;
    rig.ends_without("on_failure.0", 20, Wait::Error);

    let answer = ended(run).await;
    assert!(
        matches!(answer, Err(RunError::Unsettled { .. })),
        "{answer:?}"
    );
    rig.fx.settle().await;
    assert_eq!(rig.fx.count("on_failure.0 lost"), 1, "{:?}", rig.fx.names());
    assert_eq!(rig.stored_opt("always.0").await, None);
    assert_eq!(rig.fx.count("run cancelled"), 0);
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);
}

// ------------------------------------------------------------------ case 56

#[tokio::test(flavor = "local")]
async fn case_56_an_entry_that_waits_for_its_permit() {
    let rig = Rig::accepted(OK2).await;
    let gate = rig.gate_by_hand();
    let engine = rig.engine().with_gate(gate.clone());
    let run = start_run(&engine).await;
    gate.grant("run");
    gate.grant("a");
    rig.launched("a").await;
    rig.ends("a", 5, 0);
    rig.fx.seen("ask on_success.0").await;

    asked(rig.cancel_at(&engine, 10).await);
    gate.grant("always.0");
    rig.launched("always.0").await;
    rig.ends("always.0", 20, 0);

    rig.ends_cancelled(run, &[10]).await;
    assert_eq!(rig.fx.count("drop ask on_success.0"), 1);
    assert_eq!(rig.stored_opt("on_success.0").await, None);
    assert_eq!(rig.stored_opt("on_success.1").await, None);
    assert_eq!(rig.told("always.0").as_deref(), Some("cancelled"));
}

// ------------------------------------------------------------------ case 57

/// Case 57 (a): an entry in its start sequence, before its open attempt.
async fn an_entry_before_its_open_attempt(refusing: bool) {
    let rig = Rig::accepted(SET).await;
    rig.fx.folder("apps/jobs");
    if refusing {
        rig.fx.provider.refuse();
    } else {
        rig.fx.provider.set(&[("TOKEN", TOKEN_204)]);
    }
    rig.provider.hold_next_fetch();
    let engine = rig.engine().with_gate(rig.gate_at_once());
    let run = start_run(&engine).await;
    rig.launched("a").await;
    rig.ends("a", 5, 0);
    rig.fx.seen("on_success.0 waiting").await;
    rig.fx.seen("fetch").await;

    asked(rig.cancel_at(&engine, 10).await);
    rig.fx.settle().await;
    // While the fetch is held nothing follows `run running`.
    assert_eq!(rig.merged_after("fetch", 1), names(&["run running"]));

    rig.provider.release_fetch();

    rig.ends_cancelled_at(run, 10, &[10]).await;
    rig.fx.settle().await;
    assert_eq!(
        rig.merged_after("fetch", 1),
        names(&[
            "run running",
            "drop on_success.0",
            "run cancelled",
            "drop run",
        ])
    );
    assert_eq!(rig.fx.count("start on_success.0"), 0);
    assert_eq!(rig.fx.count("on_success.0 running"), 0);
    // `WAITING`: no attempt, and so none with the reason `start_failed`.
    assert_entry_waiting(&rig.stored("on_success.0").await);
    assert_eq!(rig.stored_opt("on_success.1").await, None);
    assert!(
        !rig.run_statuses_written().contains(&RunStatus::Success),
        "{:?}",
        rig.fx.names()
    );
}

#[tokio::test(flavor = "local")]
async fn case_57_an_entry_before_its_open_attempt() {
    an_entry_before_its_open_attempt(false).await;
}

#[tokio::test(flavor = "local")]
async fn case_57_an_entry_whose_lookup_fails() {
    an_entry_before_its_open_attempt(true).await;
}

#[tokio::test(flavor = "local")]
async fn case_57_an_entry_after_its_open_attempt() {
    let rig = Rig::accepted(OK2).await;
    rig.launcher.hold_start("on_success.0");
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;
    rig.ends("a", 5, 0);
    rig.fx.seen("start on_success.0").await;

    asked(rig.cancel_at(&engine, 10).await);
    rig.fx.settle().await;
    // While the start is held nothing follows `run running`.
    assert_eq!(
        rig.merged_after("start on_success.0", 1),
        names(&["run running"])
    );

    rig.launcher.release_start("on_success.0");
    rig.record_seen("stop on_success.0").await;
    rig.ends_without("on_success.0", 20, Wait::Signal(15));
    rig.launched("always.0").await;

    // The second `running` write of the entry, with the process `Q`, and after it the stop.
    let after = rig.merged_after("start on_success.0", 1);
    assert_eq!(
        after.iter().take(3).cloned().collect::<Vec<_>>(),
        names(&["run running", "on_success.0 running", "stop on_success.0"]),
        "{after:?}"
    );
    let running = rig.written("on_success.0 running");
    let Some(second) = running.get(1) else {
        panic!("the entry was not written twice as running: {running:?}");
    };
    assert_eq!(the_attempt(second).process, Some(q()));
    // `failed` with `EARLY(20)`, and not `lost`.
    let entry = rig.stored("on_success.0").await;
    assert_eq!(entry.status, StepStatus::Failed);
    assert_early(&entry, 20);
    assert_eq!(rig.stored_opt("on_success.1").await, None);
    assert_eq!(
        rig.launch("always.0").env,
        rig.henv("always.0", "cancelled", "")
    );

    rig.ends("always.0", 30, 0);

    rig.ends_cancelled(run, &[10]).await;
    assert_eq!(rig.recorded("stop on_success.0"), 1);
}

/// The third form of case 57, which design review 2 added (N3, for HK2): the start of an
/// `always` entry ends before its open attempt, in the run task that then runs the entry.
#[tokio::test(flavor = "local")]
async fn case_57_an_always_entry_before_its_open_attempt() {
    let rig = Rig::accepted(ENDSEC).await;
    rig.fx.provider.set(&[("TOKEN", TOKEN_204)]);
    rig.provider.hold_next_fetch();
    let engine = rig.engine();
    let run = start_run(&engine).await;
    rig.launched("a").await;
    rig.ends("a", 5, 0);
    rig.fx.seen("always.0 waiting").await;
    rig.fx.seen("fetch").await;

    asked(rig.cancel_at(&engine, 10).await);
    rig.provider.release_fetch();
    rig.launched("always.0").await;

    assert_eq!(rig.told("always.0").as_deref(), Some("cancelled"));
    assert_eq!(rig.launch("always.0").attempt, 1);
    rig.ends("always.0", 20, 0);

    rig.ends_cancelled(run, &[10]).await;
    // One `always.0 waiting` in the whole list.
    assert_eq!(rig.fx.count("always.0 waiting"), 1, "{:?}", rig.fx.names());
}

// ------------------------------------------------------------------ case 58

#[tokio::test(flavor = "local")]
async fn case_58_a_run_that_notified_failed_and_is_then_cancelled() {
    let rig = Rig::accepted(NOTE).await;
    rig.earlier(NOTE, 3600, RunStatus::Success).await;
    let engine = rig.engine().with_history(Rc::clone(&rig.history));
    let run = start_run(&engine).await;
    rig.launched("a").await;
    rig.ends_without("a", 5, Wait::Exit0);
    rig.launched("notify_failed.0").await;
    rig.ends("notify_failed.0", 6, 0);
    assert_ended(ended(run).await, RunStatus::NeedsAttention);
    rig.fx.settle().await;
    // `Q` is gone.
    let notified = rig.stored("notify_failed.0").await;
    let (queries, launches) = (rig.history.asked(), rig.fx.launches().len());

    let again = driven(rig.cancel_at(&engine, 10).await);
    assert_ended(ended(again).await, RunStatus::Cancelled);
    rig.fx.settle().await;

    // The cancel starts no entry and makes no query.
    assert_eq!(rig.fx.launches().len(), launches);
    assert_eq!(rig.history.asked(), queries);
    assert_eq!(rig.run_status().await, RunStatus::Cancelled);
    assert_eq!(rig.stored("notify_failed.0").await, notified);

    // A second run of `w` is started at T0 + 100 s, and its `a` ends with code 0.
    rig.fx.clock.set(at(100));
    let next = start_run(&engine).await;
    let second = next.run_ref();
    rig.launched_in(&second.run_id, "a").await;
    rig.ends_in(&second.run_id, "a", 105, 0);
    assert_ended(ended(next).await, RunStatus::Success);
    rig.fx.settle().await;

    // Its look-back passed over the cancelled run and found `P`.
    let entries = rig.entries_of(&second).await;
    assert!(
        !entries.contains(&"notify_recovered.0".to_owned()),
        "{entries:?}"
    );
}

// ------------------------------------------------------------------ case 59

#[tokio::test(flavor = "local")]
async fn case_59_a_queued_run_with_hooks() {
    let rig = a_run_that_waits_for_its_place(HOOKS, &["a"], None).await;
    assert_eq!(rig.entries().await, names(&[]));
}

// ------------------------------------------------------------------ case 60

#[tokio::test(flavor = "local")]
async fn case_60_an_entry_of_the_cancel_close_whose_wait_answers_an_error() {
    let (rig, _engine, run) = a_cancel_close_at_its_entry().await;

    rig.ends_without("always.0", 30, Wait::Error);

    let answer = ended(run).await;
    assert!(
        matches!(answer, Err(RunError::Unsettled { .. })),
        "{answer:?}"
    );
    rig.fx.settle().await;
    assert_eq!(rig.fx.count("always.0 lost"), 1, "{:?}", rig.fx.names());
    assert_eq!(rig.fx.count("run cancelled"), 0);
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);
}

#[tokio::test(flavor = "local")]
async fn case_60_an_entry_of_the_cancel_close_that_ended_without_a_result() {
    let (rig, _engine, run) = a_cancel_close_at_its_entry().await;

    rig.ends_without("always.0", 30, Wait::Exit0);

    rig.ends_cancelled(run, &[10]).await;
    assert_eq!(rig.fx.count("always.0 lost"), 1, "{:?}", rig.fx.names());
}

// ------------------------------------------------------------------ case 61

#[tokio::test(flavor = "local")]
async fn case_61_a_watched_entry() {
    let rig = Rig::bare();
    rig.seed(
        OK2,
        RunStatus::Running,
        &[rig.success("a", 5), rig.open_with("on_success.0", &p2())],
    )
    .await;
    rig.launcher.alive(&p2());
    let engine = rig.engine();
    let run = rig.driven_at(&engine, 100).await;
    rig.looked().await;

    asked(rig.cancel_at(&engine, 110).await);
    rig.record_seen("request_stop P2").await;
    rig.looked_and_settled().await;
    assert_eq!(rig.recorded("request_stop P2"), 1);

    rig.stop_result("on_success.0", 111);
    rig.waits_pass(1).await;
    rig.launched("always.0").await;

    assert_eq!(rig.fx.count("on_success.0 failed"), 1);
    assert_eq!(rig.stored_opt("on_success.1").await, None);
    assert_eq!(rig.told("always.0").as_deref(), Some("cancelled"));
    rig.ends("always.0", 120, 0);

    rig.ends_cancelled(run, &[110]).await;
    assert_eq!(rig.recorded("request_stop P2"), 1);
}
