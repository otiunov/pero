//! The look-back: a history that fails, no history, the bound, and the moment of the read.
//! The cases 25 to 27 (specification, 5.7 and NF5).

use std::rc::Rc;

use pero_contracts::state::RunStatus;

use crate::kit::{ALL, Bench, NOTE, assert_look_back, started};
use crate::support::{assert_status, ended, exited, rid_ref, start};

/// The status that `end()` answers when `a` ended with this code.
fn verdict(code: i32) -> RunStatus {
    if code == 0 {
        RunStatus::Success
    } else {
        RunStatus::Failed
    }
}

/// The first two forms of case 25: ALL, the recording history told to fail its next call,
/// `P(3600, failed)`; `a` ends with this code.
async fn a_history_that_fails(code: i32, notifications: &[&str]) {
    let b = Bench::new(ALL).await;
    b.earlier(3600, RunStatus::Failed).await;
    b.history.fail_next();

    let run = started(&b.engine_recording(), start()).await;
    b.launched_now("a").await;
    b.end("a", 5, exited(code));
    let answer = b.run_out(run, &[]).await;
    b.fx.settle().await;

    assert_status(answer, verdict(code));
    assert_eq!(b.launched_notifications(), notifications);
    // The error ends the look-back: the run before is not asked for again.
    assert_eq!(assert_look_back(&b.history, &rid_ref()), 1);
}

#[tokio::test(flavor = "local")]
async fn case_25_a_history_that_fails_reads_as_no_run_before_a_failure() {
    a_history_that_fails(1, &["notify_failed.0"]).await;
}

#[tokio::test(flavor = "local")]
async fn case_25_second_form_a_history_that_fails_reports_no_recovery() {
    a_history_that_fails(0, &[]).await;
}

/// The last two forms of case 25: ALL, an engine without a history, `P(3600, failed)`; `a`
/// ends with this code.
async fn no_history(code: i32, notifications: &[&str]) {
    let b = Bench::new(ALL).await;
    b.earlier(3600, RunStatus::Failed).await;

    let run = started(&b.engine_without_history(), start()).await;
    b.launched_now("a").await;
    b.end("a", 5, exited(code));
    let answer = b.run_out(run, &[]).await;
    b.fx.settle().await;

    assert_status(answer, verdict(code));
    assert_eq!(b.launched_notifications(), notifications);
}

#[tokio::test(flavor = "local")]
async fn case_25_third_form_without_a_history_every_failure_notifies() {
    no_history(1, &["notify_failed.0"]).await;
}

#[tokio::test(flavor = "local")]
async fn case_25_fourth_form_without_a_history_no_recovery_is_reported() {
    no_history(0, &[]).await;
}

/// Case 26: NOTE, the recording history, `cancelled` earlier runs `P(60 × k, cancelled)`
/// for k from 1 to `cancelled`, and `P(3600, failed)`; `a` ends with code 1.
async fn a_row_of_cancelled_runs(cancelled: u64, notifications: &[&str]) {
    let b = Bench::new(NOTE).await;
    for k in 1..=cancelled {
        b.earlier(60 * k, RunStatus::Cancelled).await;
    }
    b.earlier(3600, RunStatus::Failed).await;

    let run = started(&b.engine_recording(), start()).await;
    b.launched_now("a").await;
    b.end("a", 5, exited(1));
    let answer = b.run_out(run, &[]).await;
    b.fx.settle().await;

    assert_status(answer, RunStatus::Failed);
    assert_eq!(b.launched_entries(), notifications);
    assert_eq!(
        assert_look_back(&b.history, &rid_ref()),
        16,
        "the number of queries"
    );
}

#[tokio::test(flavor = "local")]
async fn case_26_the_look_back_has_a_bound() {
    // Sixteen calls pass over sixteen cancelled runs and find nothing: the failure
    // notifies, although the run before them failed.
    a_row_of_cancelled_runs(16, &["notify_failed.0"]).await;
}

#[tokio::test(flavor = "local")]
async fn case_26_second_form_the_sixteenth_call_still_counts() {
    a_row_of_cancelled_runs(15, &[]).await;
}

#[tokio::test(flavor = "local")]
async fn case_27_the_history_is_read_after_the_hooks() {
    let b = Bench::new(ALL).await;
    let gate = b.fx.gate_by_hand();
    let engine = b.engine_recording().with_gate(Rc::clone(&gate));

    let run = started(&engine, start()).await;
    gate.grant("run");
    gate.grant("a");
    b.launched_now("a").await;
    b.end("a", 5, exited(1));
    gate.grant("on_failure.0");
    b.launched_now("on_failure.0").await;
    b.end("on_failure.0", 6, exited(0));
    b.fx.seen("ask always.0").await;

    // The first reading: the hooks have not ended, and the history was not read.
    b.fx.settle().await;
    assert_eq!(b.history.queries().len(), 0);

    gate.grant("always.0");
    b.launched_now("always.0").await;
    b.end("always.0", 7, exited(0));
    b.fx.seen("ask notify_failed.0").await;

    // The second reading: one look-back, before the first notification entry.
    assert_eq!(b.history.queries().len(), 1);

    gate.grant("notify_failed.0");
    b.launched_now("notify_failed.0").await;
    b.end("notify_failed.0", 8, exited(0));
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Failed);
    assert_eq!(assert_look_back(&b.history, &rid_ref()), 1);
    assert_eq!(
        b.launched_entries(),
        ["on_failure.0", "always.0", "notify_failed.0"]
    );
}
