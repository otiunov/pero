//! The cases 22 to 25: the time rule.

use pero_contracts::Duration;
use pero_contracts::state::{FailureReason, RunStatus, StepState, StepStatus};
use pero_engine::{DETAIL_NO_RESULT, StartedRun, Unlimited, waits_until_lost};
use pero_state::FileStore;

use crate::kit::{
    Adopting, HOOKS, Kit, Liveness, SAFE, SET1, SPACE_N, TIMES, n_waits, one_attempt, p1,
};

/// The engine of the cases of this file.
type Plain = Adopting<Unlimited, FileStore>;
use crate::support::{ONE, assert_status, at, ended, names, run_state, waiting};

/// "Nothing was written": after the look of this moment and 32 turns, the list of events is
/// empty, the state of `a` is the seeded one, and the run is `running`.
async fn nothing_yet(kit: &Kit, seeded: &StepState) {
    kit.looked_and_settled().await;
    assert_eq!(kit.fx.names(), names(&[]));
    assert_eq!(kit.stored("a").await, *seeded);
    assert_eq!(kit.run_status().await, RunStatus::Running);
}

// ------------------------------------------------------------------ case 22

#[tokio::test(flavor = "local")]
async fn case_22_an_attempt_without_a_process_is_lost_after_its_time_and_not_before() {
    let kit = Kit::bare();
    let seeded = kit.open("a");
    kit.seed(ONE, RunStatus::Running, std::slice::from_ref(&seeded))
        .await;
    let engine = kit.engine();
    let n = n_waits();

    let run = kit.driven_at(&engine, 100).await;
    kit.waits_pass(n - 1).await;
    nothing_yet(&kit, &seeded).await;

    kit.waits_pass(1).await;
    assert_status(ended(run).await, RunStatus::NeedsAttention);

    assert_eq!(kit.fx.names(), names(&["a lost", "run needs_attention"]));
    let a = kit.stored("a").await;
    let attempt = one_attempt(&a);
    assert_eq!(attempt.ended_at, Some(at(226)));
    assert_eq!(attempt.reason, Some(FailureReason::Lost));
    assert_eq!(attempt.detail.as_deref(), Some(DETAIL_NO_RESULT));
    assert_eq!(attempt.process, None);
    assert_eq!(kit.launcher.all_questions(), 0);
}

#[tokio::test(flavor = "local")]
async fn case_22_a_result_that_arrives_within_the_time() {
    let kit = Kit::bare();
    kit.seed(ONE, RunStatus::Running, &[kit.open("a")]).await;
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    kit.waits_pass(10).await;
    kit.looked().await;
    kit.res("a", 1, 119, 0);
    kit.waits_pass(1).await;
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(kit.fx.names(), names(&["a success", "run success"]));
    assert_eq!(one_attempt(&kit.stored("a").await).ended_at, Some(at(119)));
    // The result was found at look 11.
    assert_eq!(
        kit.fx.run_writes(),
        vec![run_state(RunStatus::Success, Some(at(122)))]
    );
}

#[tokio::test(flavor = "local")]
async fn case_22_a_safe_step_is_not_restarted_on_the_time_alone() {
    let kit = Kit::bare();
    let seeded = kit.open("a");
    kit.seed(SAFE, RunStatus::Running, std::slice::from_ref(&seeded))
        .await;
    let engine = kit.engine();
    let n = n_waits();

    let run = kit.driven_at(&engine, 100).await;
    kit.waits_pass(n - 1).await;
    nothing_yet(&kit, &seeded).await;

    kit.waits_pass(1).await;
    assert_status(ended(run).await, RunStatus::NeedsAttention);

    kit.fx.settle().await;
    assert_eq!(kit.fx.names(), names(&["a lost", "run needs_attention"]));
    let a = kit.stored("a").await;
    assert_eq!(a.status, StepStatus::Lost);
    assert_eq!(a.retry_at, None);
    let attempt = one_attempt(&a);
    assert_eq!(attempt.ended_at, Some(at(226)));
    assert_eq!(attempt.reason, Some(FailureReason::Lost));
    assert_eq!(kit.stored("b").await, waiting("b"));
    assert_eq!(kit.fx.launched_steps(), Vec::<String>::new());
    assert_eq!(kit.fx.count("a waiting_for_retry"), 0);
}

// ------------------------------------------------------------------ case 23

/// The waits of the rule for these times, in seconds, compared with the number of the table.
fn waits_of(timeout: u64, grace: u64, table: u64) -> u64 {
    let n = waits_until_lost(Duration::from_secs(timeout), Duration::from_secs(grace));
    assert_eq!(n, table, "the waits for the timeout {timeout} s");
    n
}

/// The action of a row of case 23 up to the loss: `adopt` at T0 + 100 s; n − 1 waits pass;
/// the engine has looked, and no state of `k` was written; one more wait passes. The answer
/// is the run, whose loss is not awaited yet.
async fn until_the_last_wait(kit: &Kit, engine: &Plain, k: &str, n: u64) -> StartedRun {
    let run = kit.driven_at(engine, 100).await;
    kit.waits_pass(n - 1).await;
    kit.looked_and_settled().await;
    assert_eq!(kit.writes(k), Vec::<StepState>::new());
    kit.waits_pass(1).await;
    run
}

/// The write `k lost` of a row of case 23: its attempt ended at T0 + 100 s + 2 n s.
fn lost_at_its_time(kit: &Kit, k: &str, n: u64) {
    let lost = kit.one_written(&format!("{k} lost"));
    assert_eq!(one_attempt(&lost).ended_at, Some(at(100 + 2 * n)));
}

#[tokio::test(flavor = "local")]
async fn case_23_the_time_of_a_step_with_the_default_times() {
    let kit = Kit::bare();
    kit.seed(ONE, RunStatus::Running, &[kit.open("a")]).await;
    let n = waits_of(60, 60, 63);

    let engine = kit.engine();
    let run = until_the_last_wait(&kit, &engine, "a", n).await;
    assert_status(ended(run).await, RunStatus::NeedsAttention);
    lost_at_its_time(&kit, "a", n);
}

#[tokio::test(flavor = "local")]
async fn case_23_the_time_of_a_step_with_its_own_times() {
    let kit = Kit::bare();
    kit.seed(TIMES, RunStatus::Running, &[kit.open("a")]).await;
    let n = waits_of(10, 4, 10);

    let engine = kit.engine();
    let run = until_the_last_wait(&kit, &engine, "a", n).await;
    assert_status(ended(run).await, RunStatus::NeedsAttention);
    lost_at_its_time(&kit, "a", n);
}

#[tokio::test(flavor = "local")]
async fn case_23_the_time_of_an_entry_with_its_own_timeout() {
    let kit = Kit::bare();
    kit.seed(
        SET1,
        RunStatus::Running,
        &[kit.success("a", 5), kit.open("on_success.0")],
    )
    .await;
    let n = waits_of(90, 60, 78);

    let engine = kit.engine();
    let run = until_the_last_wait(&kit, &engine, "on_success.0", n).await;
    let answer = ended(run).await;
    assert!(answer.is_ok(), "{answer:?}");

    kit.fx.settle().await;
    lost_at_its_time(&kit, "on_success.0", n);
    assert_eq!(kit.fx.count("run needs_attention"), 0);
    assert_eq!(
        kit.fx.names().last().map(String::as_str),
        Some("run success")
    );
}

#[tokio::test(flavor = "local")]
async fn case_23_the_time_of_an_entry_with_the_timeout_of_the_defaults() {
    let kit = Kit::bare();
    kit.seed(
        HOOKS,
        RunStatus::Running,
        &[kit.success("a", 5), kit.open("on_success.0")],
    )
    .await;
    let n = waits_of(60, 60, 63);

    let engine = kit.engine();
    let run = until_the_last_wait(&kit, &engine, "on_success.0", n).await;
    // The close goes on: `always.0` starts.
    kit.ends_after("always.0", 1, 0).await;
    let answer = ended(run).await;
    assert!(answer.is_ok(), "{answer:?}");

    kit.fx.settle().await;
    lost_at_its_time(&kit, "on_success.0", n);
    assert_eq!(kit.fx.count("run needs_attention"), 0);
    assert_eq!(
        kit.fx.names().last().map(String::as_str),
        Some("run success")
    );
}

#[tokio::test(flavor = "local")]
async fn case_23_the_time_of_a_default_command_of_the_space() {
    let kit = Kit::with_space_file(SPACE_N);
    kit.seed(
        ONE,
        RunStatus::Running,
        &[kit.failed("a", 5), kit.open("notify_failed.0")],
    )
    .await;
    let n = waits_of(30, 60, 48);

    let engine = kit.engine();
    let run = until_the_last_wait(&kit, &engine, "notify_failed.0", n).await;
    let answer = ended(run).await;
    assert!(answer.is_ok(), "{answer:?}");

    kit.fx.settle().await;
    lost_at_its_time(&kit, "notify_failed.0", n);
    assert_eq!(kit.fx.count("run needs_attention"), 0);
    assert_eq!(
        kit.fx.names().last().map(String::as_str),
        Some("run failed")
    );
}

// ------------------------------------------------------------------ case 24

#[tokio::test(flavor = "local")]
async fn case_24_a_clock_that_jumps_does_not_shorten_the_time() {
    let kit = Kit::bare();
    let seeded = kit.open("a");
    kit.seed(ONE, RunStatus::Running, std::slice::from_ref(&seeded))
        .await;
    let engine = kit.engine();
    let n = n_waits();

    let run = kit.driven_at(&engine, 100).await;
    // The first wait: the jump completes it, and no more.
    kit.looked().await;
    kit.fx.clock.advance(Duration::from_secs(3600));
    kit.waits_pass(n - 2).await;
    nothing_yet(&kit, &seeded).await;

    kit.waits_pass(1).await;
    assert_status(ended(run).await, RunStatus::NeedsAttention);

    assert_eq!(kit.fx.names(), names(&["a lost", "run needs_attention"]));
    // Look N came after N waits: 100 + 3600 + 2 (N − 1).
    assert_eq!(one_attempt(&kit.stored("a").await).ended_at, Some(at(3824)));
}

// ------------------------------------------------------------------ case 25

/// Seeded: the workflow; run `running`; `a: open(P1)`. The answer holds the seeded state.
async fn one_open_attempt(body: &str, liveness: Liveness) -> (Kit, StepState) {
    let kit = Kit::bare();
    let seeded = kit.open_with("a", &p1());
    kit.seed(body, RunStatus::Running, std::slice::from_ref(&seeded))
        .await;
    kit.launcher.script(&p1(), liveness);
    (kit, seeded)
}

#[tokio::test(flavor = "local")]
async fn case_25_a_process_that_can_never_be_asked() {
    let (kit, seeded) = one_open_attempt(ONE, Liveness::Unknown).await;
    let engine = kit.engine();
    let n = n_waits();

    let run = kit.driven_at(&engine, 100).await;
    kit.waits_pass(n - 1).await;
    nothing_yet(&kit, &seeded).await;

    kit.waits_pass(1).await;
    assert_status(ended(run).await, RunStatus::NeedsAttention);

    assert_eq!(kit.fx.names(), names(&["a lost", "run needs_attention"]));
    assert_eq!(one_attempt(&kit.stored("a").await).ended_at, Some(at(226)));
    // One question at each of the looks 0 to N.
    assert_eq!(u64::try_from(kit.launcher.questions(&p1())), Ok(n + 1));
}

#[tokio::test(flavor = "local")]
async fn case_25_a_process_that_is_gone_when_it_can_be_asked() {
    let (kit, seeded) = one_open_attempt(ONE, Liveness::Unknown).await;
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    kit.waits_pass(5).await;
    nothing_yet(&kit, &seeded).await;

    // Look 5, at T0 + 110 s, still got "unknown"; look 6 gets "gone".
    kit.launcher.script(&p1(), Liveness::Gone);
    kit.waits_pass(1).await;
    assert_status(ended(run).await, RunStatus::NeedsAttention);

    assert_eq!(
        one_attempt(&kit.one_written("a lost")).ended_at,
        Some(at(112))
    );
}

/// The third row of case 25 and its form with SAFE: unknown at look 0, alive at the looks
/// 1 to 70, unknown at look 71, which ends the watch.
async fn alive_between_two_blind_looks(body: &str) -> Kit {
    let (kit, seeded) = one_open_attempt(body, Liveness::Unknown).await;
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    kit.looked().await;
    kit.launcher.script(&p1(), Liveness::Alive);
    kit.waits_pass(70).await;
    nothing_yet(&kit, &seeded).await;

    kit.launcher.script(&p1(), Liveness::Unknown);
    kit.waits_pass(1).await;
    assert_status(ended(run).await, RunStatus::NeedsAttention);

    kit.fx.settle().await;
    // The count began at look 0, was not set back, and stood at 71 at look 71.
    assert_eq!(
        one_attempt(&kit.one_written("a lost")).ended_at,
        Some(at(242))
    );
    kit
}

#[tokio::test(flavor = "local")]
async fn case_25_a_look_that_finds_the_process_alive_does_not_set_the_count_back() {
    alive_between_two_blind_looks(ONE).await;
}

#[tokio::test(flavor = "local")]
async fn case_25_the_count_begins_at_the_first_look_that_cannot_ask() {
    let (kit, seeded) = one_open_attempt(ONE, Liveness::Alive).await;
    let engine = kit.engine();
    let n = n_waits();

    let run = kit.driven_at(&engine, 100).await;
    kit.waits_pass(70).await;
    kit.looked().await;
    kit.launcher.script(&p1(), Liveness::Unknown);
    kit.waits_pass(n).await;
    nothing_yet(&kit, &seeded).await;

    kit.waits_pass(1).await;
    assert_status(ended(run).await, RunStatus::NeedsAttention);

    // The first look that could not ask was look 71, so look 71 + N ended the watch.
    assert_eq!(
        one_attempt(&kit.one_written("a lost")).ended_at,
        Some(at(368))
    );
}

#[tokio::test(flavor = "local")]
async fn case_25_a_safe_step_is_not_restarted_after_its_wrapper_was_seen_alive() {
    let kit = alive_between_two_blind_looks(SAFE).await;

    assert_eq!(kit.fx.names(), names(&["a lost", "run needs_attention"]));
    assert_eq!(kit.fx.launched_steps(), Vec::<String>::new());
    assert_eq!(kit.stored("b").await, waiting("b"));
    assert_eq!(kit.fx.count("a waiting_for_retry"), 0);
}
