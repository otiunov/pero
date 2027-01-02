//! The cases 40 to 46 and 88: the notification of a resumed run.

use std::rc::Rc;

use pero_contracts::api::RunRef;
use pero_contracts::state::RunStatus;
use pero_engine::{Gate, NOTIFY_LOOK_BACK, NoHistory, Unlimited};
use pero_state::RunQuery;

use crate::adopt_kit::{NOTE, RecHistory, p1, write_file};
use crate::cancel_kit::{Cancelling, Rig, Wait, assert_ended, ended};
use crate::kit::{
    events_since, later, later_ref, launched_again, look, mark, rests_after_loss, resume_at,
    resumed, run_ends, run_ends_beside,
};
use crate::support::{RecGate, names};

/// The start of the cases 40 to 44 and 88, on a rig with NOTE accepted and with this engine,
/// which has the recording history: an earlier run `P(3600, success)`; the run rests after
/// the loss of `a` at T0 + 5 s; `notify_failed.0` was launched and ended with code 0 at
/// T0 + 6 s. The answer is how many queries the recording history got until then.
async fn notified_and_at_rest<G: Gate + 'static>(
    rig: &Rig,
    engine: &Cancelling<G, RecHistory>,
) -> usize {
    rig.earlier(NOTE, 3600, RunStatus::Success).await;
    rests_after_loss(rig, engine, "a", 5, &["notify_failed.0"]).await;
    rig.history.asked()
}

/// The engine of the cases 40 to 44 and 88: the gate `Unlimited` and the recording history.
fn recording(rig: &Rig) -> Cancelling<Unlimited, RecHistory> {
    rig.engine().with_history(Rc::clone(&rig.history))
}

/// "The queries of the resumed run": the queries that the recording history got after the
/// first `before` ones.
fn queries_since(rig: &Rig, before: usize) -> Vec<RunQuery> {
    rig.history.queries().split_off(before)
}

// ------------------------------------------------------------------ case 40

#[tokio::test(flavor = "local")]
async fn case_40_a_resumed_run_that_succeeds_sends_recovered() {
    let rig = Rig::accepted(NOTE).await;
    let engine = recording(&rig);
    let asked = notified_and_at_rest(&rig, &engine).await;

    let run = resumed(resume_at(&rig, &engine, 10).await);
    launched_again(&rig, "a", 2).await;
    rig.ends("a", 20, 0);
    rig.launched("notify_recovered.0").await;
    assert_eq!(rig.told("notify_recovered.0").as_deref(), Some("success"));
    rig.ends("notify_recovered.0", 21, 0);

    run_ends(&rig, run, RunStatus::Success, None, None).await;
    assert_eq!(queries_since(&rig, asked), vec![look(None)]);
    assert_eq!(rig.launches("notify_failed.0").len(), 1);
}

// ------------------------------------------------------------------ case 41

#[tokio::test(flavor = "local")]
async fn case_41_a_a_resumed_run_that_fails_says_nothing() {
    let rig = Rig::accepted(NOTE).await;
    let engine = recording(&rig);
    let asked = notified_and_at_rest(&rig, &engine).await;

    let run = resumed(resume_at(&rig, &engine, 10).await);
    launched_again(&rig, "a", 2).await;
    rig.ends("a", 20, 1);

    run_ends(&rig, run, RunStatus::Failed, None, None).await;
    assert_eq!(queries_since(&rig, asked), Vec::<RunQuery>::new());
    assert_eq!(rig.entries().await, names(&["notify_failed.0"]));
    assert_eq!(rig.launches("notify_failed.0").len(), 1);
    assert_eq!(rig.stored("notify_failed.0").await.attempts.len(), 1);
}

#[tokio::test(flavor = "local")]
async fn case_41_b_a_resumed_run_that_needs_attention_again_says_nothing() {
    let rig = Rig::accepted(NOTE).await;
    let engine: Cancelling<RecGate, RecHistory> = rig
        .engine()
        .with_gate(rig.gate_at_once())
        .with_history(Rc::clone(&rig.history));
    let asked = notified_and_at_rest(&rig, &engine).await;

    let run = resumed(resume_at(&rig, &engine, 10).await);
    launched_again(&rig, "a", 2).await;
    rig.fx.settle().await;
    let launched = mark(&rig);
    rig.ends_without("a", 20, Wait::Exit0);
    assert_ended(ended(run).await, RunStatus::NeedsAttention);
    rig.fx.settle().await;

    // No `drop run`: the run rests again with its permit.
    assert_eq!(
        events_since(&rig, launched),
        names(&["a lost", "drop a", "run needs_attention"])
    );
    assert_eq!(rig.fx.count("drop run"), 0);
    assert_eq!(queries_since(&rig, asked), Vec::<RunQuery>::new());
    assert_eq!(rig.launches("notify_failed.0").len(), 1);
}

// ------------------------------------------------------------------ case 42

/// Case 42 with a later run `N(100, X)`.
async fn a_later_run_that_has_spoken(status: RunStatus) {
    let rig = Rig::accepted(NOTE).await;
    let engine = recording(&rig);
    let asked = notified_and_at_rest(&rig, &engine).await;
    let later_run = later(&rig, NOTE, 100, status).await;
    let active: Vec<RunRef> = match status {
        RunStatus::NeedsAttention => vec![later_run],
        _ => Vec::new(),
    };

    let run = resumed(resume_at(&rig, &engine, 110).await);
    launched_again(&rig, "a", 2).await;
    rig.ends("a", 120, 0);

    run_ends_beside(&rig, run, RunStatus::Success, None, None, &active).await;
    assert_eq!(rig.stored_opt("notify_recovered.0").await, None);
    assert_eq!(queries_since(&rig, asked), vec![look(None)]);
}

#[tokio::test(flavor = "local")]
async fn case_42_a_later_run_that_succeeded_keeps_recovered_back() {
    a_later_run_that_has_spoken(RunStatus::Success).await;
}

#[tokio::test(flavor = "local")]
async fn case_42_a_later_run_that_failed_keeps_recovered_back() {
    a_later_run_that_has_spoken(RunStatus::Failed).await;
}

#[tokio::test(flavor = "local")]
async fn case_42_a_later_run_that_needs_attention_keeps_recovered_back() {
    a_later_run_that_has_spoken(RunStatus::NeedsAttention).await;
}

// ------------------------------------------------------------------ case 43

/// Case 43 with a later run `N(100, X)`.
async fn a_later_run_that_says_nothing(status: RunStatus) {
    let rig = Rig::accepted(NOTE).await;
    let engine = recording(&rig);
    let asked = notified_and_at_rest(&rig, &engine).await;
    let later_run = later(&rig, NOTE, 100, status).await;
    let active: Vec<RunRef> = match status {
        RunStatus::Cancelled => Vec::new(),
        _ => vec![later_run.clone()],
    };

    let run = resumed(resume_at(&rig, &engine, 110).await);
    launched_again(&rig, "a", 2).await;
    rig.ends("a", 120, 0);
    rig.launched("notify_recovered.0").await;
    rig.ends("notify_recovered.0", 121, 0);

    run_ends_beside(&rig, run, RunStatus::Success, None, None, &active).await;
    assert_eq!(
        queries_since(&rig, asked),
        vec![look(None), look(Some(later_run))]
    );
}

#[tokio::test(flavor = "local")]
async fn case_43_a_later_run_that_was_cancelled_is_passed_over() {
    a_later_run_that_says_nothing(RunStatus::Cancelled).await;
}

#[tokio::test(flavor = "local")]
async fn case_43_a_later_run_that_is_queued_is_passed_over() {
    a_later_run_that_says_nothing(RunStatus::Queued).await;
}

#[tokio::test(flavor = "local")]
async fn case_43_a_later_run_that_runs_is_passed_over() {
    a_later_run_that_says_nothing(RunStatus::Running).await;
}

// ------------------------------------------------------------------ case 44

/// The start of case 44 with `count` later runs `N(100, cancelled)`, `N(101, cancelled)` and
/// so on; then `resume` at T0 + 200 s; `a` is launched again and ends with code 0 at
/// T0 + 210 s. The answer is the rig, the resumed run and the number of queries before the
/// resume.
async fn many_later_runs(count: u32) -> (Rig, pero_engine::StartedRun, usize) {
    let rig = Rig::accepted(NOTE).await;
    let engine = recording(&rig);
    let asked = notified_and_at_rest(&rig, &engine).await;
    for number in 0..u64::from(count) {
        later(&rig, NOTE, 100 + number, RunStatus::Cancelled).await;
    }

    let run = resumed(resume_at(&rig, &engine, 200).await);
    launched_again(&rig, "a", 2).await;
    rig.ends("a", 210, 0);
    (rig, run, asked)
}

#[tokio::test(flavor = "local")]
async fn case_44_a_the_look_ahead_reaches_the_run_with_its_last_query() {
    let count = NOTIFY_LOOK_BACK - 1;
    let (rig, run, asked) = many_later_runs(count).await;

    // The look ahead takes more turns than a settle gives: the launch is awaited.
    rig.launched("notify_recovered.0").await;
    rig.ends("notify_recovered.0", 211, 0);

    run_ends(&rig, run, RunStatus::Success, None, None).await;
    // The first is `LOOK(None)`, and each next one has the address of the run that the query
    // before found: the newest later run first.
    let mut expected = vec![look(None)];
    for number in (0..u64::from(count)).rev() {
        expected.push(look(Some(later_ref(100 + number))));
    }
    assert_eq!(expected.len(), 16);
    assert_eq!(queries_since(&rig, asked), expected);
}

#[tokio::test(flavor = "local")]
async fn case_44_b_nothing_fires_at_the_bound_of_the_look_ahead() {
    let (rig, run, asked) = many_later_runs(NOTIFY_LOOK_BACK).await;

    run_ends(&rig, run, RunStatus::Success, None, None).await;
    assert_eq!(rig.stored_opt("notify_recovered.0").await, None);
    assert_eq!(queries_since(&rig, asked).len(), 16);
}

// ------------------------------------------------------------------ case 45

#[tokio::test(flavor = "local")]
async fn case_45_without_a_history() {
    let rig = Rig::accepted(NOTE).await;
    let engine: Cancelling<Unlimited, NoHistory> = rig.engine();
    // 202 HS6: without a history `notify_failed.0` is launched.
    rests_after_loss(&rig, &engine, "a", 5, &["notify_failed.0"]).await;

    let run = resumed(resume_at(&rig, &engine, 10).await);
    launched_again(&rig, "a", 2).await;
    rig.ends("a", 20, 0);
    rig.launched("notify_recovered.0").await;
    rig.ends("notify_recovered.0", 21, 0);

    run_ends(&rig, run, RunStatus::Success, None, None).await;
}

// ------------------------------------------------------------------ case 46

/// The start of case 46: seeded NOTE; an earlier run `P(3600, success)`; the run
/// `needs_attention`; `a: lost(5, P1)`; the recording history; `P1` is gone. `adopt` at
/// T0 + 90 s answers `Driven`, and its `end()` answers `Ok(NeedsAttention)`: no event, no
/// query, no entry with a state. Then `resume` at T0 + 100 s; `a` is launched again.
async fn a_run_that_never_notified() -> (Rig, pero_engine::StartedRun) {
    let rig = Rig::bare();
    rig.earlier(NOTE, 3600, RunStatus::Success).await;
    rig.seed(
        NOTE,
        RunStatus::NeedsAttention,
        &[rig.lost_with("a", 5, &p1())],
    )
    .await;
    let engine = recording(&rig);

    let found = rig.driven_at(&engine, 90).await;
    assert_ended(ended(found).await, RunStatus::NeedsAttention);
    rig.fx.settle().await;
    assert_eq!(rig.fx.names(), names(&[]));
    assert_eq!(rig.history.asked(), 0);
    assert_eq!(rig.entries().await, names(&[]));

    let run = resumed(resume_at(&rig, &engine, 100).await);
    launched_again(&rig, "a", 1).await;
    (rig, run)
}

#[tokio::test(flavor = "local")]
async fn case_46_a_a_run_that_never_notified_and_fails() {
    let (rig, run) = a_run_that_never_notified().await;

    rig.ends("a", 110, 1);

    run_ends(&rig, run, RunStatus::Failed, None, None).await;
    assert_eq!(rig.history.asked(), 0);
    assert_eq!(rig.entries().await, names(&[]));
}

#[tokio::test(flavor = "local")]
async fn case_46_b_a_run_that_never_notified_and_succeeds() {
    let (rig, run) = a_run_that_never_notified().await;

    rig.ends("a", 110, 0);
    rig.launched("notify_recovered.0").await;
    rig.ends("notify_recovered.0", 111, 0);

    run_ends(&rig, run, RunStatus::Success, None, None).await;
    assert_eq!(rig.history.asked(), 1);
}

// ------------------------------------------------------------------ case 88

#[tokio::test(flavor = "local")]
async fn case_88_a_later_run_that_cannot_be_listed_is_passed_over() {
    let rig = Rig::accepted(NOTE).await;
    let engine = recording(&rig);
    let asked = notified_and_at_rest(&rig, &engine).await;
    // The run list names the later run as not listed.
    let later_run = later(&rig, NOTE, 100, RunStatus::Queued).await;
    write_file(&rig.run_json(&later_run), b"");

    let run = resumed(resume_at(&rig, &engine, 110).await);
    launched_again(&rig, "a", 2).await;
    rig.ends("a", 120, 0);
    rig.launched("notify_recovered.0").await;
    rig.ends("notify_recovered.0", 121, 0);

    run_ends_beside(
        &rig,
        run,
        RunStatus::Success,
        None,
        None,
        std::slice::from_ref(&later_run),
    )
    .await;
    assert_eq!(queries_since(&rig, asked), vec![look(None)]);
}
