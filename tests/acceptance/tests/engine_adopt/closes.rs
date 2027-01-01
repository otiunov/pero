//! The cases 26 to 36: closes that are taken up.

use pero_contracts::state::{NotRunReason, RunStatus, StepState, StepStatus};
use pero_engine::AdoptError;

use crate::kit::{
    CHAINH, HOOKS, Kit, Liveness, NOTE, NOTE_PAR, NOTE2, PAIR, adopt_of, again, entry_waiting,
    n_waits, one_attempt, p1, sequence,
};
use crate::support::{
    ONE, assert_status, at, ended, names, rid_ref, run_state, step_id, step_state,
};

/// `b` with the status `not_run` and `{kind: step_failed, step: a}`.
fn b_not_run() -> StepState {
    StepState {
        not_run: Some(NotRunReason::StepFailed { step: step_id("a") }),
        ..step_state("b", StepStatus::NotRun)
    }
}

// ------------------------------------------------------------------ case 26

#[tokio::test(flavor = "local")]
async fn case_26_an_entry_that_did_not_start() {
    let kit = Kit::bare();
    kit.seed(
        HOOKS,
        RunStatus::Running,
        &[kit.success("a", 5), entry_waiting("on_success.0")],
    )
    .await;
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    kit.ends("on_success.0", 101, 0).await;
    kit.ends("always.0", 102, 0).await;
    assert_status(ended(run).await, RunStatus::Success);

    kit.fx.settle().await;
    assert_eq!(
        kit.fx.names(),
        sequence(&[
            "on_success.0 running",
            "start on_success.0",
            "on_success.0 running",
            "on_success.0 success",
            "*always.0",
            "always.0 success",
            "run success",
        ])
    );
    assert_eq!(kit.fx.count("on_success.0 waiting"), 0);
    let launch = kit.launch("on_success.0");
    assert_eq!(launch.attempt, 1);
    assert_eq!(launch.env, kit.henv("on_success.0", "success", ""));
    let state = kit.stored("on_success.0").await;
    let attempt = one_attempt(&state);
    assert_eq!(attempt.number, 1);
    assert_eq!(attempt.started_at, at(100));
}

// ------------------------------------------------------------------ case 27

#[tokio::test(flavor = "local")]
async fn case_27_a_finish_close_that_had_not_begun() {
    let kit = Kit::bare();
    kit.seed(HOOKS, RunStatus::Running, &[kit.success("a", 5)])
        .await;
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    kit.ends("on_success.0", 101, 0).await;
    kit.ends("always.0", 102, 0).await;
    assert_status(ended(run).await, RunStatus::Success);

    kit.fx.settle().await;
    assert_eq!(
        kit.fx.names(),
        sequence(&[
            "*on_success.0",
            "on_success.0 success",
            "*always.0",
            "always.0 success",
            "run success",
        ])
    );
    assert_eq!(
        kit.fx.run_writes(),
        vec![run_state(RunStatus::Success, Some(at(102)))]
    );
    assert_eq!(kit.stored_opt("on_failure.0").await, None);
}

// ------------------------------------------------------------------ case 28

#[tokio::test(flavor = "local")]
async fn case_28_a_finish_close_between_two_entries() {
    let kit = Kit::bare();
    let hook = kit.success("on_failure.0", 6);
    kit.seed(
        CHAINH,
        RunStatus::Running,
        &[kit.failed("a", 5), b_not_run(), hook.clone()],
    )
    .await;
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    kit.ends("always.0", 101, 0).await;
    assert_status(ended(run).await, RunStatus::Failed);

    kit.fx.settle().await;
    assert_eq!(
        kit.fx.names(),
        sequence(&["*always.0", "always.0 success", "run failed"])
    );
    assert_eq!(kit.fx.launches().len(), 1);
    assert_eq!(
        kit.launch("always.0").env,
        kit.henv("always.0", "failed", "a")
    );
    assert_eq!(kit.stored("on_failure.0").await, hook);
}

// ------------------------------------------------------------------ case 29

#[tokio::test(flavor = "local")]
async fn case_29_an_open_attempt_of_an_entry_whose_result_is_there() {
    let kit = Kit::bare();
    kit.seed(
        CHAINH,
        RunStatus::Running,
        &[
            kit.failed("a", 5),
            b_not_run(),
            kit.success("on_failure.0", 6),
            kit.open_with("always.0", &p1()),
        ],
    )
    .await;
    kit.res("always.0", 1, 7, 0);
    let gate = kit.gate_at_once();
    let engine = kit.engine_gated(&gate);

    let run = kit.driven_at(&engine, 100).await;
    assert_status(ended(run).await, RunStatus::Failed);

    kit.fx.settle().await;
    assert_eq!(
        kit.fx.names(),
        names(&[
            "ask run",
            "grant",
            "ask always.0",
            "grant",
            "always.0 success",
            "drop always.0",
            "run failed",
            "drop run",
        ])
    );
    assert_eq!(
        gate.again(),
        again(&[("again run", None), ("again always.0", None)])
    );
    assert_eq!(
        one_attempt(&kit.stored("always.0").await).ended_at,
        Some(at(7))
    );
}

#[tokio::test(flavor = "local")]
async fn case_29_an_open_attempt_of_an_entry_whose_wrapper_is_gone() {
    let kit = Kit::bare();
    kit.seed(
        HOOKS,
        RunStatus::Running,
        &[kit.success("a", 5), kit.open_with("on_success.0", &p1())],
    )
    .await;
    kit.launcher.script(&p1(), Liveness::Gone);
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    kit.ends("always.0", 101, 0).await;
    assert_status(ended(run).await, RunStatus::Success);

    kit.fx.settle().await;
    assert_eq!(
        kit.fx.names(),
        sequence(&[
            "on_success.0 lost",
            "*always.0",
            "always.0 success",
            "run success",
        ])
    );
    let entry = kit.stored("on_success.0").await;
    assert_eq!(entry.status, StepStatus::Lost);
    assert_eq!(entry.retry_at, None);
    assert_eq!(kit.fx.count("run needs_attention"), 0);
}

// ------------------------------------------------------------------ case 30

/// A row of case 30: the recording history; the earlier run `P(3600, earlier)`; Seeded:
/// NOTE; run `running`; this state of `a`; `adopt` at T0 + 100 s; the entry that starts,
/// if the row names one, ends with code 0 at T0 + 101 s; `end()`, which is `Ok(status)`.
async fn a_finish_close_decides(
    a_failed: bool,
    earlier: RunStatus,
    entry: Option<&str>,
    status: RunStatus,
    expected: &[&str],
) {
    let kit = Kit::bare();
    kit.earlier(NOTE, 3600, earlier).await;
    let a = if a_failed {
        kit.failed("a", 5)
    } else {
        kit.success("a", 5)
    };
    kit.seed(NOTE, RunStatus::Running, &[a]).await;
    let engine = kit.engine_recording();

    let run = kit.driven_at(&engine, 100).await;
    if let Some(entry) = entry {
        kit.ends(entry, 101, 0).await;
    }
    assert_status(ended(run).await, status);

    kit.fx.settle().await;
    assert_eq!(kit.fx.names(), sequence(expected));
    // The history was asked exactly once, with `after` equal to the address of the run.
    let queries = kit.history.queries();
    let [query] = queries.as_slice() else {
        panic!("the history was not asked once: {queries:?}");
    };
    assert_eq!(query.after, Some(rid_ref()));
}

#[tokio::test(flavor = "local")]
async fn case_30_a_failure_after_a_success_is_reported() {
    a_finish_close_decides(
        true,
        RunStatus::Success,
        Some("notify_failed.0"),
        RunStatus::Failed,
        &["*notify_failed.0", "notify_failed.0 success", "run failed"],
    )
    .await;
}

#[tokio::test(flavor = "local")]
async fn case_30_a_failure_after_a_failure_is_not_reported() {
    a_finish_close_decides(
        true,
        RunStatus::Failed,
        None,
        RunStatus::Failed,
        &["run failed"],
    )
    .await;
}

#[tokio::test(flavor = "local")]
async fn case_30_a_success_after_a_failure_is_reported() {
    a_finish_close_decides(
        false,
        RunStatus::Failed,
        Some("notify_recovered.0"),
        RunStatus::Success,
        &[
            "*notify_recovered.0",
            "notify_recovered.0 success",
            "run success",
        ],
    )
    .await;
}

// ------------------------------------------------------------------ case 31

#[tokio::test(flavor = "local")]
async fn case_31_a_notification_that_had_its_first_state() {
    let kit = Kit::bare();
    kit.earlier(NOTE, 3600, RunStatus::Failed).await;
    kit.seed(
        NOTE,
        RunStatus::Running,
        &[kit.failed("a", 5), entry_waiting("notify_failed.0")],
    )
    .await;
    let engine = kit.engine_recording();

    let run = kit.driven_at(&engine, 100).await;
    kit.ends("notify_failed.0", 101, 0).await;
    assert_status(ended(run).await, RunStatus::Failed);

    kit.fx.settle().await;
    assert_eq!(
        kit.fx.names(),
        names(&[
            "notify_failed.0 running",
            "start notify_failed.0",
            "notify_failed.0 running",
            "notify_failed.0 success",
            "run failed",
        ])
    );
    assert_eq!(kit.fx.count("notify_failed.0 waiting"), 0);
    assert_eq!(one_attempt(&kit.stored("notify_failed.0").await).number, 1);
    assert_eq!(
        kit.launch("notify_failed.0").env,
        kit.henv("notify_failed.0", "failed", "a")
    );
    assert_eq!(kit.history.asked(), 0);
}

#[tokio::test(flavor = "local")]
async fn case_31_a_list_whose_first_command_has_run() {
    let kit = Kit::bare();
    kit.earlier(NOTE2, 3600, RunStatus::Failed).await;
    kit.seed(
        NOTE2,
        RunStatus::Running,
        &[kit.failed("a", 5), kit.success("notify_failed.0", 6)],
    )
    .await;
    let engine = kit.engine_recording();

    let run = kit.driven_at(&engine, 100).await;
    kit.ends("notify_failed.1", 101, 0).await;
    assert_status(ended(run).await, RunStatus::Failed);

    kit.fx.settle().await;
    assert_eq!(
        kit.fx.names(),
        sequence(&["*notify_failed.1", "notify_failed.1 success", "run failed"])
    );
    assert_eq!(kit.launch("notify_failed.1").command, "echo nf1");
    assert_eq!(kit.history.asked(), 0);
}

#[tokio::test(flavor = "local")]
async fn case_31_a_notification_of_an_attention_close_that_had_its_first_state() {
    let kit = Kit::bare();
    kit.earlier(PAIR, 3600, RunStatus::Failed).await;
    kit.seed(
        PAIR,
        RunStatus::NeedsAttention,
        &[
            kit.lost("a", 5),
            kit.success("b", 6),
            kit.success("on_failure.0", 7),
            entry_waiting("notify_failed.0"),
        ],
    )
    .await;
    let engine = kit.engine_recording();

    let run = kit.driven_at(&engine, 100).await;
    kit.ends("notify_failed.0", 101, 0).await;
    assert_status(ended(run).await, RunStatus::NeedsAttention);

    kit.fx.settle().await;
    assert_eq!(
        kit.fx.names(),
        names(&[
            "notify_failed.0 running",
            "start notify_failed.0",
            "notify_failed.0 running",
            "notify_failed.0 success",
        ])
    );
    assert_eq!(
        kit.launch("notify_failed.0").env,
        kit.henv("notify_failed.0", "needs_attention", "a")
    );
    assert_eq!(kit.history.asked(), 0);
}

// ------------------------------------------------------------------ case 32

#[tokio::test(flavor = "local")]
async fn case_32_a_run_that_is_found_at_rest_in_needs_attention() {
    let kit = Kit::bare();
    kit.earlier(PAIR, 3600, RunStatus::Success).await;
    kit.seed(
        PAIR,
        RunStatus::NeedsAttention,
        &[
            kit.lost_with("a", 5, &p1()),
            kit.success("b", 6),
            kit.success("on_failure.0", 7),
        ],
    )
    .await;
    kit.launcher.script(&p1(), Liveness::Gone);
    let gate = kit.gate_at_once();
    let engine = kit.engine_gated_recording(&gate);
    let before = kit.fx.data_tree();

    let run = kit.driven_at(&engine, 100).await;
    assert_status(ended(run).await, RunStatus::NeedsAttention);
    kit.fx.settle().await;

    assert_eq!(kit.fx.names(), names(&["ask run", "grant"]));
    assert_eq!(gate.again(), again(&[("again run", None)]));
    assert_eq!(kit.fx.data_tree(), before);
    assert_eq!(kit.history.asked(), 0);
    assert_eq!(kit.launcher.questions(&p1()), 0);
    assert_eq!(kit.fx.clock.pending_sleeps(), 0);
    assert_eq!(kit.fx.count("drop run"), 0);

    let second = adopt_of(&engine, &rid_ref()).await;
    assert!(matches!(second, Err(AdoptError::Held { .. })), "{second:?}");
    assert_eq!(kit.fx.active().await, vec![rid_ref()]);
}

#[tokio::test(flavor = "local")]
async fn case_32_a_run_at_rest_is_not_decided_again() {
    let kit = Kit::bare();
    kit.earlier(NOTE, 3600, RunStatus::Success).await;
    kit.seed(NOTE, RunStatus::NeedsAttention, &[kit.lost("a", 5)])
        .await;
    let engine = kit.engine_recording();

    let run = kit.driven_at(&engine, 100).await;
    assert_status(ended(run).await, RunStatus::NeedsAttention);

    kit.fx.settle().await;
    assert_eq!(kit.fx.names(), names(&[]));
    assert_eq!(kit.history.asked(), 0);
}

// ------------------------------------------------------------------ case 33

/// A row of case 33: the recording history; the earlier run `P(3600, earlier)`; Seeded:
/// PAIR; run `needs_attention`; `a: lost(5)`; `b: success(6)`, and `on_failure.0: waiting`
/// where the row says so; `adopt` at T0 + 100 s; the entries that start end with code 0, at
/// T0 + 101 s and T0 + 102 s; `end()`.
async fn an_attention_close_runs_its_hook(
    earlier: RunStatus,
    hook_has_a_state: bool,
    notifies: bool,
    expected: &[&str],
) {
    let kit = Kit::bare();
    kit.earlier(PAIR, 3600, earlier).await;
    let mut states = vec![kit.lost("a", 5), kit.success("b", 6)];
    if hook_has_a_state {
        states.push(entry_waiting("on_failure.0"));
    }
    kit.seed(PAIR, RunStatus::NeedsAttention, &states).await;
    let engine = kit.engine_recording();

    let run = kit.driven_at(&engine, 100).await;
    kit.ends("on_failure.0", 101, 0).await;
    if notifies {
        kit.ends("notify_failed.0", 102, 0).await;
    }
    assert_status(ended(run).await, RunStatus::NeedsAttention);

    kit.fx.settle().await;
    assert_eq!(kit.fx.names(), sequence(expected));
    assert_eq!(kit.fx.count("run needs_attention"), 0);
    assert_eq!(kit.stored_opt("always.0").await, None);
    // The history was asked exactly once, after `on_failure.0 success`.
    assert_eq!(kit.history.asked(), 1);
    assert_eq!(
        kit.history
            .events_at_first_query()
            .last()
            .map(String::as_str),
        Some("on_failure.0 success")
    );
}

#[tokio::test(flavor = "local")]
async fn case_33_the_hook_and_the_notification_of_an_attention_close() {
    an_attention_close_runs_its_hook(
        RunStatus::Success,
        false,
        true,
        &[
            "*on_failure.0",
            "on_failure.0 success",
            "*notify_failed.0",
            "notify_failed.0 success",
        ],
    )
    .await;
}

#[tokio::test(flavor = "local")]
async fn case_33_the_hook_of_an_attention_close_after_a_failure() {
    an_attention_close_runs_its_hook(
        RunStatus::Failed,
        false,
        false,
        &["*on_failure.0", "on_failure.0 success"],
    )
    .await;
}

#[tokio::test(flavor = "local")]
async fn case_33_the_hook_of_an_attention_close_that_had_its_first_state() {
    an_attention_close_runs_its_hook(
        RunStatus::Success,
        true,
        true,
        &[
            "on_failure.0 running",
            "start on_failure.0",
            "on_failure.0 running",
            "on_failure.0 success",
            "*notify_failed.0",
            "notify_failed.0 success",
        ],
    )
    .await;
}

// ------------------------------------------------------------------ case 34

/// The two forms of case 34: the recording history; the earlier run `P(3600, earlier)`;
/// Seeded: NOTE_PAR; run `needs_attention`; `a: lost(5)`; `b: open(P1)`; P1 is alive.
async fn an_attention_close_after_a_watch(earlier: RunStatus, notifies: bool, expected: &[&str]) {
    let kit = Kit::bare();
    kit.earlier(NOTE_PAR, 3600, earlier).await;
    kit.seed(
        NOTE_PAR,
        RunStatus::NeedsAttention,
        &[kit.lost("a", 5), kit.open_with("b", &p1())],
    )
    .await;
    kit.launcher.script(&p1(), Liveness::Alive);
    let engine = kit.engine_recording();

    let run = kit.driven_at(&engine, 100).await;
    kit.looked_and_settled().await;
    assert_eq!(kit.fx.names(), names(&[]));
    assert_eq!(kit.history.asked(), 0);

    kit.res("b", 1, 101, 0);
    kit.waits_pass(1).await;
    if notifies {
        kit.ends("notify_failed.0", 103, 0).await;
    }
    assert_status(ended(run).await, RunStatus::NeedsAttention);

    kit.fx.settle().await;
    assert_eq!(kit.fx.names(), sequence(expected));
    assert_eq!(kit.history.asked(), 1);
}

#[tokio::test(flavor = "local")]
async fn case_34_an_attention_close_after_an_attempt_that_this_daemon_saw_end() {
    an_attention_close_after_a_watch(
        RunStatus::Success,
        true,
        &["b success", "*notify_failed.0", "notify_failed.0 success"],
    )
    .await;
}

#[tokio::test(flavor = "local")]
async fn case_34_an_attention_close_after_a_watch_and_an_earlier_failure() {
    an_attention_close_after_a_watch(RunStatus::Failed, false, &["b success"]).await;
}

// ------------------------------------------------------------------ case 35

/// The start of a row of case 35: Seeded: HOOKS; run `running`; `a: success(5)`; this state
/// of `on_success.0`; `RES(on_success.0, 1, 6, 0)` on disk, a result that came late.
async fn a_lost_entry(kit: &Kit, entry: &StepState) {
    kit.seed(
        HOOKS,
        RunStatus::Running,
        &[kit.success("a", 5), entry.clone()],
    )
    .await;
    kit.res("on_success.0", 1, 6, 0);
}

/// "Nothing is written" while a lost entry is settled: after the look of this moment and 32
/// turns the list of events is empty.
async fn nothing_yet(kit: &Kit) {
    kit.looked_and_settled().await;
    assert_eq!(kit.fx.names(), names(&[]));
}

/// The end of a row of case 35: when `always.0` starts it ends with code 0 one second later;
/// `end()` is `Ok(Success)`; no event names `on_success.0`, and its state is the seeded one.
async fn the_close_goes_on(kit: &Kit, run: pero_engine::StartedRun, entry: &StepState) {
    kit.ends_after("always.0", 1, 0).await;
    assert_status(ended(run).await, RunStatus::Success);

    kit.fx.settle().await;
    assert_eq!(
        kit.fx.names(),
        sequence(&["*always.0", "always.0 success", "run success"])
    );
    let stored = kit.stored("on_success.0").await;
    assert_eq!(stored, *entry);
    assert_eq!(stored.status, StepStatus::Lost);
    assert_eq!(one_attempt(&stored).log_stop, None);
}

#[tokio::test(flavor = "local")]
async fn case_35_a_lost_entry_whose_wrapper_is_seen_to_end() {
    let kit = Kit::bare();
    let entry = kit.lost_with("on_success.0", 6, &p1());
    a_lost_entry(&kit, &entry).await;
    kit.launcher.script(&p1(), Liveness::Alive);
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    kit.waits_pass(3).await;
    nothing_yet(&kit).await;
    kit.launcher.script(&p1(), Liveness::Gone);
    kit.waits_pass(1).await;
    the_close_goes_on(&kit, run, &entry).await;

    // The looks 0 to 3 got "alive", and look 4 got "gone".
    assert_eq!(kit.launcher.questions(&p1()), 5);
}

#[tokio::test(flavor = "local")]
async fn case_35_a_lost_entry_whose_wrapper_is_gone() {
    let kit = Kit::bare();
    let entry = kit.lost_with("on_success.0", 6, &p1());
    a_lost_entry(&kit, &entry).await;
    kit.launcher.script(&p1(), Liveness::Gone);
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    assert_eq!(kit.fx.clock.pending_sleeps(), 0);
    kit.launched("always.0").await;
    assert_eq!(kit.fx.clock.pending_sleeps(), 0);
    the_close_goes_on(&kit, run, &entry).await;

    assert_eq!(kit.fx.clock.pending_sleeps(), 0);
    assert_eq!(kit.launcher.questions(&p1()), 1);
}

#[tokio::test(flavor = "local")]
async fn case_35_a_lost_entry_without_a_process() {
    let kit = Kit::bare();
    let entry = kit.lost("on_success.0", 6);
    a_lost_entry(&kit, &entry).await;
    let engine = kit.engine();
    let n = n_waits();

    let run = kit.driven_at(&engine, 100).await;
    kit.waits_pass(n - 1).await;
    nothing_yet(&kit).await;
    kit.waits_pass(1).await;
    the_close_goes_on(&kit, run, &entry).await;

    assert_eq!(kit.launcher.all_questions(), 0);
}

#[tokio::test(flavor = "local")]
async fn case_35_a_lost_entry_whose_process_cannot_be_asked() {
    let kit = Kit::bare();
    let entry = kit.lost_with("on_success.0", 6, &p1());
    a_lost_entry(&kit, &entry).await;
    kit.launcher.script(&p1(), Liveness::Unknown);
    let engine = kit.engine();
    let n = n_waits();

    let run = kit.driven_at(&engine, 100).await;
    kit.waits_pass(n - 1).await;
    nothing_yet(&kit).await;
    kit.waits_pass(1).await;
    the_close_goes_on(&kit, run, &entry).await;

    assert_eq!(u64::try_from(kit.launcher.questions(&p1())), Ok(n + 1));
}

#[tokio::test(flavor = "local")]
async fn case_35_a_lost_entry_of_a_run_that_needs_attention_is_not_settled() {
    let kit = Kit::bare();
    kit.seed(
        PAIR,
        RunStatus::NeedsAttention,
        &[
            kit.lost("a", 5),
            kit.success("b", 6),
            kit.lost_with("on_failure.0", 7, &p1()),
        ],
    )
    .await;
    kit.launcher.script(&p1(), Liveness::Alive);
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    assert_status(ended(run).await, RunStatus::NeedsAttention);

    kit.fx.settle().await;
    assert_eq!(kit.fx.names(), names(&[]));
    assert_eq!(kit.launcher.questions(&p1()), 0);
    assert_eq!(kit.fx.clock.pending_sleeps(), 0);
}

// ------------------------------------------------------------------ case 36

#[tokio::test(flavor = "local")]
async fn case_36_an_open_attempt_of_a_default_command_without_a_process() {
    let kit = Kit::bare();
    kit.seed(
        ONE,
        RunStatus::Running,
        &[kit.failed("a", 5), kit.open("notify_failed.0")],
    )
    .await;
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    assert_eq!(kit.fx.clock.pending_sleeps(), 0);
    assert_status(ended(run).await, RunStatus::Failed);
    assert_eq!(kit.fx.clock.pending_sleeps(), 0);

    kit.fx.settle().await;
    assert_eq!(
        kit.fx.names(),
        names(&["notify_failed.0 lost", "run failed"])
    );
    assert_eq!(
        one_attempt(&kit.stored("notify_failed.0").await).ended_at,
        Some(at(100))
    );
    assert_eq!(kit.fx.launched_steps(), Vec::<String>::new());
}

#[tokio::test(flavor = "local")]
async fn case_36_an_open_attempt_of_a_default_command_with_a_process() {
    let kit = Kit::bare();
    kit.seed(
        ONE,
        RunStatus::Running,
        &[kit.failed("a", 5), kit.open_with("notify_failed.0", &p1())],
    )
    .await;
    kit.launcher.script(&p1(), Liveness::Alive);
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    kit.waits_pass(3).await;
    kit.looked_and_settled().await;
    assert_eq!(kit.fx.names(), names(&[]));
    kit.launcher.script(&p1(), Liveness::Gone);
    kit.waits_pass(1).await;
    assert_status(ended(run).await, RunStatus::Failed);

    kit.fx.settle().await;
    assert_eq!(
        kit.fx.names(),
        names(&["notify_failed.0 lost", "run failed"])
    );
    assert_eq!(
        one_attempt(&kit.stored("notify_failed.0").await).ended_at,
        Some(at(108))
    );
    assert_eq!(kit.launcher.questions(&p1()), 5);
    assert_eq!(kit.fx.launched_steps(), Vec::<String>::new());
}

#[tokio::test(flavor = "local")]
async fn case_36_a_default_command_that_has_run() {
    let kit = Kit::bare();
    let entry = kit.success("notify_failed.0", 6);
    kit.seed(
        ONE,
        RunStatus::Running,
        &[kit.failed("a", 5), entry.clone()],
    )
    .await;
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    assert_status(ended(run).await, RunStatus::Failed);

    kit.fx.settle().await;
    assert_eq!(kit.fx.names(), names(&["run failed"]));
    assert_eq!(kit.stored("notify_failed.0").await, entry);
    assert_eq!(kit.fx.launched_steps(), Vec::<String>::new());
}
