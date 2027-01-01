//! The cases 10 to 21: the take-up of steps.

use pero_contracts::state::{
    Attempt, LogStopCause, NotRunReason, RunStatus, StepResult, StepState, StepStatus,
};
use pero_engine::{AdoptError, DETAIL_BAD_RESULT, Gate};
use pero_state::FileStore;

use crate::kit::{
    Adopting, Kit, Liveness, PAIR, RETRY_PAIR, RETRY1, SAFE, adopt_of, again, exit_attempt, json,
    lost_attempt, new_run, one_attempt, open_attempt, p1, p2, result_of, sequence, with_process,
    write_renamed,
};
use crate::support::{
    CHAIN, DIAMOND, JOIN, ONE, PAR, POOL, assert_status, at, ended, names, rid_ref, run_id,
    run_state, step_id, step_state, waiting,
};

// ------------------------------------------------------------------ cases 10 and 11

/// The events of one step that runs under a gate, from its request to the drop of its permit.
fn gated_step(x: &str) -> Vec<String> {
    names(&[
        &format!("ask {x}"),
        "grant",
        &format!("{x} running"),
        &format!("start {x}"),
        &format!("{x} running"),
        &format!("{x} success"),
        &format!("drop {x}"),
    ])
}

/// The events of case 10, with or without `run running`.
fn chain_under_a_gate(with_running: bool) -> Vec<String> {
    let mut all = names(&["ask run", "grant"]);
    if with_running {
        all.push("run running".to_owned());
    }
    for x in ["a", "b", "c"] {
        all.extend(gated_step(x));
    }
    all.extend(names(&["run success", "drop run"]));
    all
}

/// The action of case 10: `adopt` at T0 + 100 s; `a`, `b` and `c` end with code 0 at
/// T0 + 101 s, T0 + 102 s and T0 + 103 s; `end()`, which is `Ok(Success)`; 32 turns.
async fn the_chain_runs<G: Gate + 'static>(kit: &Kit, engine: &Adopting<G, FileStore>) {
    let run = kit.driven_at(engine, 100).await;
    kit.ends("a", 101, 0).await;
    kit.ends("b", 102, 0).await;
    kit.ends("c", 103, 0).await;
    assert_status(ended(run).await, RunStatus::Success);
    kit.fx.settle().await;
}

#[tokio::test(flavor = "local")]
async fn case_10_a_run_that_was_created_and_not_admitted() {
    let kit = Kit::bare();
    kit.seed(CHAIN, RunStatus::Queued, &[]).await;
    let gate = kit.gate_at_once();
    let engine = kit.engine_gated(&gate);

    the_chain_runs(&kit, &engine).await;

    assert_eq!(kit.fx.names(), chain_under_a_gate(true));
    assert_eq!(gate.again(), again(&[]));
    assert_eq!(
        kit.fx.run_writes().first(),
        Some(&run_state(RunStatus::Running, None))
    );
    let a = kit.stored("a").await;
    assert_eq!(one_attempt(&a).started_at, at(100));
}

#[tokio::test(flavor = "local")]
async fn case_11_a_run_that_was_admitted_under_a_gate_without_the_new_methods() {
    let kit = Kit::bare();
    kit.seed(CHAIN, RunStatus::Running, &[]).await;
    // The recording gate of the fixture overrides neither `run_again` nor `step_again`.
    let gate = kit.fx.gate_at_once();
    let engine = kit.engine_gated(&gate);

    the_chain_runs(&kit, &engine).await;

    assert_eq!(kit.fx.names(), chain_under_a_gate(false));
    let run_writes: Vec<RunStatus> = kit
        .fx
        .run_writes()
        .iter()
        .map(|state| state.status)
        .collect();
    assert_eq!(run_writes, vec![RunStatus::Success]);
}

#[tokio::test(flavor = "local")]
async fn case_11_a_run_that_was_admitted_under_the_gate_of_the_kit() {
    let kit = Kit::bare();
    kit.seed(CHAIN, RunStatus::Running, &[]).await;
    let gate = kit.gate_at_once();
    let engine = kit.engine_gated(&gate);

    the_chain_runs(&kit, &engine).await;

    assert_eq!(kit.fx.names(), chain_under_a_gate(false));
    assert_eq!(gate.again(), again(&[("again run", None)]));
}

// ------------------------------------------------------------------ case 12

#[tokio::test(flavor = "local")]
async fn case_12_an_open_attempt_whose_result_is_there() {
    let kit = Kit::bare();
    kit.seed(ONE, RunStatus::Running, &[kit.open_with("a", &p1())])
        .await;
    let result = StepResult {
        log_stop: Some(LogStopCause::WriteFailed),
        ..result_of("a", 1, 5, 0)
    };
    kit.write_result("a", 1, &json(&result));
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(kit.fx.names(), names(&["a success", "run success"]));
    let attempt = Attempt {
        ended_at: Some(at(5)),
        exit_code: Some(0),
        process: Some(p1()),
        log_stop: Some(LogStopCause::WriteFailed),
        ..open_attempt(1, 0)
    };
    assert_eq!(
        kit.stored("a").await,
        kit.state("a", StepStatus::Success, vec![attempt])
    );
    assert_eq!(
        kit.fx.run_writes(),
        vec![run_state(RunStatus::Success, Some(at(100)))]
    );
    assert_eq!(kit.launcher.questions(&p1()), 0);
    assert_eq!(kit.fx.clock.pending_sleeps(), 0);
}

#[tokio::test(flavor = "local")]
async fn case_12_a_result_that_failed_is_retried() {
    let kit = Kit::bare();
    kit.seed(RETRY1, RunStatus::Running, &[kit.open_with("a", &p1())])
        .await;
    kit.res("a", 1, 5, 1);
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    kit.ends("a", 105, 0).await;
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(
        kit.fx.names(),
        names(&[
            "a waiting_for_retry",
            "a running",
            "start a",
            "a running",
            "a success",
            "run success",
        ])
    );
    let first = with_process(exit_attempt(1, 0, 5, 1), &p1());
    let waits = kit.one_written("a waiting_for_retry");
    assert_eq!(waits.retry_at, Some(at(35)));
    assert_eq!(waits.attempts, vec![first]);
    let launch = kit.launch("a");
    assert_eq!(launch.attempt, 2);
    assert_eq!(launch.result_file, kit.att("a", 2).result_file);
    assert_eq!(launch.log_file, kit.att("a", 2).log_file);
    let a = kit.stored("a").await;
    let [_, second] = a.attempts.as_slice() else {
        panic!("a has not two attempts: {a:?}");
    };
    assert_eq!(second.number, 2);
    assert_eq!(second.started_at, at(100));
    assert_eq!(kit.launcher.questions(&p1()), 0);
    assert_eq!(kit.fx.clock.pending_sleeps(), 0);
}

#[tokio::test(flavor = "local")]
async fn case_12_a_result_that_failed_fails_the_run() {
    let kit = Kit::bare();
    kit.seed(CHAIN, RunStatus::Running, &[kit.open_with("a", &p1())])
        .await;
    kit.res("a", 1, 5, 1);
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    assert_status(ended(run).await, RunStatus::Failed);

    assert_eq!(
        kit.fx.names(),
        names(&["a failed", "b not_run", "c not_run", "run failed"])
    );
    assert_eq!(kit.launcher.questions(&p1()), 0);
    assert_eq!(kit.fx.clock.pending_sleeps(), 0);
}

#[tokio::test(flavor = "local")]
async fn case_12_a_result_that_does_not_read() {
    let kit = Kit::bare();
    kit.seed(ONE, RunStatus::Running, &[kit.open_with("a", &p1())])
        .await;
    kit.write_result("a", 1, b"{");
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    assert_status(ended(run).await, RunStatus::NeedsAttention);

    assert_eq!(kit.fx.names(), names(&["a lost", "run needs_attention"]));
    let a = kit.stored("a").await;
    let attempt = one_attempt(&a);
    assert!(
        attempt
            .detail
            .as_deref()
            .is_some_and(|detail| detail.starts_with(DETAIL_BAD_RESULT)),
        "{attempt:?}"
    );
    assert_eq!(attempt.ended_at, Some(at(100)));
    assert_eq!(kit.launcher.questions(&p1()), 0);
    assert_eq!(kit.fx.clock.pending_sleeps(), 0);
}

// ------------------------------------------------------------------ case 13

#[tokio::test(flavor = "local")]
async fn case_13_a_wrapper_that_still_runs_is_waited_for() {
    let kit = Kit::bare();
    let seeded = kit.open_with("a", &p1());
    kit.seed(ONE, RunStatus::Running, std::slice::from_ref(&seeded))
        .await;
    kit.launcher.script(&p1(), Liveness::Alive);
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    kit.looked().await;
    assert_eq!(kit.fx.clock.pending_sleeps(), 1);
    assert_eq!(kit.fx.clock.next_deadline(), Some(at(102)));

    kit.waits_pass(70).await;
    kit.looked_and_settled().await;
    assert_eq!(kit.fx.names(), names(&[]));
    assert_eq!(kit.stored("a").await, seeded);
    assert_eq!(kit.run_status().await, RunStatus::Running);

    kit.res("a", 1, 239, 0);
    kit.waits_pass(1).await;
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(kit.fx.names(), names(&["a success", "run success"]));
    assert_eq!(one_attempt(&kit.stored("a").await).ended_at, Some(at(239)));
    assert_eq!(
        kit.fx.run_writes(),
        vec![run_state(RunStatus::Success, Some(at(242)))]
    );
    // One question at each of the looks 0 to 70, and none at look 71, which found the result.
    assert_eq!(kit.launcher.questions(&p1()), 71);
}

// ------------------------------------------------------------------ case 14

#[tokio::test(flavor = "local")]
async fn case_14_a_wrapper_that_is_gone() {
    let kit = Kit::bare();
    kit.seed(ONE, RunStatus::Running, &[kit.open_with("a", &p1())])
        .await;
    kit.launcher.script(&p1(), Liveness::Gone);
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    assert_eq!(kit.fx.clock.pending_sleeps(), 0);
    assert_status(ended(run).await, RunStatus::NeedsAttention);
    assert_eq!(kit.fx.clock.pending_sleeps(), 0);

    assert_eq!(kit.fx.names(), names(&["a lost", "run needs_attention"]));
    let lost = with_process(lost_attempt(1, 0, 100), &p1());
    assert_eq!(
        kit.stored("a").await,
        kit.state("a", StepStatus::Lost, vec![lost])
    );
    assert_eq!(kit.fx.stored_run(&rid_ref()).await.ended_at, None);
    assert_eq!(kit.launcher.questions(&p1()), 1);
    assert_eq!(kit.fx.active().await, vec![rid_ref()]);

    let second = adopt_of(&engine, &rid_ref()).await;
    assert!(matches!(second, Err(AdoptError::Held { .. })), "{second:?}");
}

// ------------------------------------------------------------------ case 15

#[tokio::test(flavor = "local")]
async fn case_15_a_wrapper_that_is_gone_and_a_step_that_is_safe_to_restart() {
    let kit = Kit::bare();
    kit.seed(SAFE, RunStatus::Running, &[kit.open_with("a", &p1())])
        .await;
    kit.launcher.script(&p1(), Liveness::Gone);
    let gate = kit.gate_at_once();
    let engine = kit.engine_gated(&gate);

    let run = kit.driven_at(&engine, 100).await;
    kit.ends("a", 105, 0).await;
    kit.ends("b", 106, 0).await;
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(
        kit.writes_and_launches(),
        names(&[
            "a waiting_for_retry",
            "a running",
            "start a",
            "a running",
            "a success",
            "b running",
            "start b",
            "b running",
            "b success",
            "run success",
        ])
    );
    assert_eq!(kit.fx.count("run needs_attention"), 0);

    let lost = with_process(lost_attempt(1, 0, 100), &p1());
    let waits = StepState {
        retry_at: Some(at(100)),
        ..kit.state("a", StepStatus::WaitingForRetry, vec![lost.clone()])
    };
    assert_eq!(kit.one_written("a waiting_for_retry"), waits);
    let running = kit.written("a running");
    let Some(first) = running.first() else {
        panic!("no write a running: {:?}", kit.fx.names());
    };
    assert_eq!(first.retry_at, None);
    assert_eq!(first.attempts, vec![lost, open_attempt(2, 100)]);
    let launch = kit.launch("a");
    assert_eq!(launch.attempt, 2);
    assert_eq!(launch.result_file, kit.att("a", 2).result_file);
    assert_eq!(launch.log_file, kit.att("a", 2).log_file);

    assert_eq!(
        gate.again(),
        again(&[("again run", None), ("again a", None)])
    );
    assert_eq!(kit.fx.count("ask a"), 2);
    assert_eq!(kit.fx.count("drop a"), 2);
    // The first `drop a` lies between `a waiting_for_retry` and the second `ask a`.
    let after = kit.fx.names_after("a waiting_for_retry");
    let drop = after.iter().position(|name| name == "drop a");
    let ask = after.iter().position(|name| name == "ask a");
    assert!(
        matches!((drop, ask), (Some(drop), Some(ask)) if drop < ask),
        "{:?}",
        kit.fx.names()
    );
    assert_eq!(kit.launcher.questions(&p1()), 1);
}

// ------------------------------------------------------------------ case 16

#[tokio::test(flavor = "local")]
async fn case_16_a_result_that_arrives_while_the_wrapper_is_asked_about() {
    let kit = Kit::bare();
    kit.seed(ONE, RunStatus::Running, &[kit.open_with("a", &p1())])
        .await;
    let file = kit.att("a", 1).result_file;
    let bytes = json(&result_of("a", 1, 99, 0));
    kit.launcher
        .at_next_question(&p1(), move || write_renamed(&file, &bytes));
    kit.launcher.script(&p1(), Liveness::Gone);
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(kit.fx.names(), names(&["a success", "run success"]));
    let a = kit.stored("a").await;
    let attempt = one_attempt(&a);
    assert_eq!(attempt.ended_at, Some(at(99)));
    assert_eq!(attempt.reason, None);
}

// ------------------------------------------------------------------ case 17

/// `{kind: step_failed, step: a}`.
fn because_of_a() -> Option<NotRunReason> {
    Some(NotRunReason::StepFailed { step: step_id("a") })
}

/// `x` with the status `not_run` and `{kind: step_failed, step: a}`.
fn not_run_for_a(x: &str) -> StepState {
    StepState {
        not_run: because_of_a(),
        ..step_state(x, StepStatus::NotRun)
    }
}

#[tokio::test(flavor = "local")]
async fn case_17_a_chain_behind_a_failed_step() {
    let kit = Kit::bare();
    kit.seed(CHAIN, RunStatus::Running, &[kit.failed("a", 5)])
        .await;
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    assert_status(ended(run).await, RunStatus::Failed);

    kit.fx.settle().await;
    assert_eq!(
        kit.fx.names(),
        names(&["b not_run", "c not_run", "run failed"])
    );
    assert_eq!(kit.one_written("b not_run").not_run, because_of_a());
    assert_eq!(kit.one_written("c not_run").not_run, because_of_a());
}

#[tokio::test(flavor = "local")]
async fn case_17_a_step_that_needs_two_failed_steps() {
    let kit = Kit::bare();
    kit.seed(
        JOIN,
        RunStatus::Running,
        &[kit.failed("a", 5), kit.failed("b", 4)],
    )
    .await;
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    assert_status(ended(run).await, RunStatus::Failed);

    kit.fx.settle().await;
    assert_eq!(kit.fx.names(), names(&["c not_run", "run failed"]));
    // `a` is the first of the two in the order of the file.
    assert_eq!(kit.one_written("c not_run").not_run, because_of_a());
}

#[tokio::test(flavor = "local")]
async fn case_17_a_step_that_is_already_not_run() {
    let kit = Kit::bare();
    kit.seed(
        CHAIN,
        RunStatus::Running,
        &[kit.failed("a", 5), not_run_for_a("b")],
    )
    .await;
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    assert_status(ended(run).await, RunStatus::Failed);

    kit.fx.settle().await;
    assert_eq!(kit.fx.names(), names(&["c not_run", "run failed"]));
}

#[tokio::test(flavor = "local")]
async fn case_17_a_failed_step_beside_an_open_attempt() {
    let kit = Kit::bare();
    kit.seed(
        DIAMOND,
        RunStatus::Running,
        &[kit.failed("a", 5), kit.open_with("c", &p1())],
    )
    .await;
    kit.launcher.script(&p1(), Liveness::Alive);
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    kit.looked().await;
    kit.res("c", 1, 101, 0);
    kit.waits_pass(1).await;
    assert_status(ended(run).await, RunStatus::Failed);

    kit.fx.settle().await;
    assert_eq!(
        kit.fx.names(),
        names(&["b not_run", "d not_run", "c success", "run failed"])
    );
}

// ------------------------------------------------------------------ case 18

#[tokio::test(flavor = "local")]
async fn case_18_a_lost_step_that_a_daemon_did_not_get_to_answer() {
    let kit = Kit::bare();
    kit.seed(
        PAIR,
        RunStatus::Running,
        &[kit.lost_with("a", 5, &p1()), kit.success("b", 6)],
    )
    .await;
    let engine = kit.engine_recording();

    let run = kit.driven_at(&engine, 100).await;
    kit.ends("on_failure.0", 101, 0).await;
    kit.ends("notify_failed.0", 102, 0).await;
    assert_status(ended(run).await, RunStatus::NeedsAttention);

    kit.fx.settle().await;
    assert_eq!(
        kit.fx.names(),
        sequence(&[
            "run needs_attention",
            "*on_failure.0",
            "on_failure.0 success",
            "*notify_failed.0",
            "notify_failed.0 success",
        ])
    );
    assert_eq!(kit.fx.stored_run(&rid_ref()).await.ended_at, None);
    assert_eq!(
        kit.launch("on_failure.0").env,
        kit.henv("on_failure.0", "needs_attention", "a")
    );
    assert_eq!(kit.history.asked(), 1);
    assert_eq!(kit.stored_opt("always.0").await, None);
    assert_eq!(kit.launcher.questions(&p1()), 0);
}

#[tokio::test(flavor = "local")]
async fn case_18_a_safe_step_that_was_recorded_as_lost_stays_lost() {
    let kit = Kit::bare();
    let seeded = kit.lost_with("a", 5, &p1());
    kit.seed(SAFE, RunStatus::Running, std::slice::from_ref(&seeded))
        .await;
    kit.launcher.script(&p1(), Liveness::Gone);
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    assert_status(ended(run).await, RunStatus::NeedsAttention);

    kit.fx.settle().await;
    assert_eq!(kit.fx.names(), names(&["run needs_attention"]));
    assert_eq!(kit.stored("a").await, seeded);
    assert_eq!(kit.fx.launched_steps(), Vec::<String>::new());
}

#[tokio::test(flavor = "local")]
async fn case_18_needs_attention_is_written_before_the_watch() {
    let kit = Kit::bare();
    kit.seed(
        PAR,
        RunStatus::Running,
        &[
            kit.lost("a", 5),
            kit.open_with("b", &p1()),
            kit.success("c", 4),
        ],
    )
    .await;
    kit.launcher.script(&p1(), Liveness::Alive);
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    kit.looked().await;
    kit.res("b", 1, 101, 0);
    kit.waits_pass(1).await;
    assert_status(ended(run).await, RunStatus::NeedsAttention);

    kit.fx.settle().await;
    assert_eq!(kit.fx.names(), names(&["run needs_attention", "b success"]));
}

// ------------------------------------------------------------------ case 19

/// `a` with the status `waiting_for_retry`, this `retry_at`, the invocation `SEEDED` and the
/// attempt 1 that ended at T0 + 5 s with the exit code 1.
fn waits_for_its_retry(kit: &Kit, retry_at: Option<u64>) -> StepState {
    StepState {
        retry_at: retry_at.map(at),
        ..kit.state(
            "a",
            StepStatus::WaitingForRetry,
            vec![exit_attempt(1, 0, 5, 1)],
        )
    }
}

#[tokio::test(flavor = "local")]
async fn case_19_a_retry_that_is_not_due_yet() {
    let kit = Kit::bare();
    kit.seed(
        RETRY1,
        RunStatus::Running,
        &[waits_for_its_retry(&kit, Some(35))],
    )
    .await;
    let gate = kit.gate_at_once();
    let engine = kit.engine_gated(&gate);

    let run = kit.driven_at(&engine, 20).await;
    kit.looked_and_settled().await;
    assert_eq!(kit.fx.names(), names(&["ask run", "grant"]));
    assert_eq!(kit.fx.clock.pending_sleeps(), 1);
    assert_eq!(kit.fx.clock.next_deadline(), Some(at(35)));

    kit.fx.clock.set(at(35));
    kit.ends("a", 40, 0).await;
    assert_status(ended(run).await, RunStatus::Success);

    kit.fx.settle().await;
    assert_eq!(
        kit.fx.names(),
        names(&[
            "ask run",
            "grant",
            "ask a",
            "grant",
            "a running",
            "start a",
            "a running",
            "a success",
            "drop a",
            "run success",
            "drop run",
        ])
    );
    let a = kit.stored("a").await;
    let [_, second] = a.attempts.as_slice() else {
        panic!("a has not two attempts: {a:?}");
    };
    assert_eq!(second.started_at, at(35));
    assert_eq!(gate.again(), again(&[("again run", None)]));
}

/// The second and the third row of case 19: the retry is due at the adoption.
async fn a_retry_that_is_due(retry_at: Option<u64>) {
    let kit = Kit::bare();
    kit.seed(
        RETRY1,
        RunStatus::Running,
        &[waits_for_its_retry(&kit, retry_at)],
    )
    .await;
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    assert_eq!(kit.fx.clock.pending_sleeps(), 0);
    kit.launched("a").await;
    assert_eq!(kit.fx.clock.pending_sleeps(), 0);
    kit.ends("a", 105, 0).await;
    assert_status(ended(run).await, RunStatus::Success);
    assert_eq!(kit.fx.clock.pending_sleeps(), 0);

    let a = kit.stored("a").await;
    let [_, second] = a.attempts.as_slice() else {
        panic!("a has not two attempts: {a:?}");
    };
    assert_eq!(second.started_at, at(100));
}

#[tokio::test(flavor = "local")]
async fn case_19_a_retry_whose_time_has_passed() {
    a_retry_that_is_due(Some(35)).await;
}

#[tokio::test(flavor = "local")]
async fn case_19_a_retry_without_a_time() {
    a_retry_that_is_due(None).await;
}

#[tokio::test(flavor = "local")]
async fn case_19_a_retry_in_a_run_that_needs_attention() {
    let kit = Kit::bare();
    let seeded = waits_for_its_retry(&kit, Some(35));
    kit.seed(
        RETRY_PAIR,
        RunStatus::NeedsAttention,
        &[seeded.clone(), kit.lost("b", 6)],
    )
    .await;
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    assert_status(ended(run).await, RunStatus::NeedsAttention);

    kit.fx.settle().await;
    assert_eq!(kit.fx.names(), names(&[]));
    assert_eq!(kit.fx.clock.pending_sleeps(), 0);
    assert_eq!(kit.stored("a").await, seeded);
}

// ------------------------------------------------------------------ case 20

/// Seeded: POOL; run `running`; `a: open(P1)`; `b: open(P2)`; `c: success(3)`;
/// `RES(a, 1, 5, 0)`; `RES(b, 1, 6, 0)`.
async fn two_open_attempts() -> Kit {
    let kit = Kit::bare();
    kit.seed(
        POOL,
        RunStatus::Running,
        &[
            kit.open_with("a", &p1()),
            kit.open_with("b", &p2()),
            kit.success("c", 3),
        ],
    )
    .await;
    kit.res("a", 1, 5, 0);
    kit.res("b", 1, 6, 0);
    kit
}

/// The names of the events that are a write.
fn write_names(kit: &Kit) -> Vec<String> {
    kit.fx
        .events()
        .iter()
        .filter(|event| event.is_write())
        .map(|event| event.name())
        .collect()
}

#[tokio::test(flavor = "local")]
async fn case_20_two_open_attempts_under_a_gate_at_once() {
    let kit = two_open_attempts().await;
    let gate = kit.gate_at_once();
    let engine = kit.engine_gated(&gate);

    let run = kit.driven_at(&engine, 100).await;
    assert_status(ended(run).await, RunStatus::Success);

    kit.fx.settle().await;
    assert_eq!(
        write_names(&kit),
        names(&["a success", "b success", "run success"])
    );
    assert_eq!(
        gate.again(),
        again(&[
            ("again run", None),
            ("again a", Some("db")),
            ("again b", None),
        ])
    );
    assert!(kit.fx.index("drop a") > kit.fx.index("a success"));
    assert!(kit.fx.index("drop b") > kit.fx.index("b success"));
    assert_eq!(kit.fx.count("drop run"), 1);
    assert_eq!(kit.fx.names().last().map(String::as_str), Some("drop run"));
}

#[tokio::test(flavor = "local")]
async fn case_20_two_open_attempts_under_a_gate_by_hand() {
    let kit = two_open_attempts().await;
    let gate = kit.gate_by_hand();
    let engine = kit.engine_gated(&gate);

    let run = kit.driven_at(&engine, 100).await;
    kit.fx.seen("ask run").await;
    gate.grant("run");
    kit.fx.seen("ask b").await;
    kit.fx.settle().await;
    // Both requests are there before any grant of a step, in the order of the file.
    assert_eq!(
        kit.fx.names(),
        names(&["ask run", "grant", "ask a", "ask b"])
    );
    gate.grant("b");
    kit.fx.seen("b success").await;
    gate.grant("a");
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(
        write_names(&kit),
        names(&["b success", "a success", "run success"])
    );
}

// ------------------------------------------------------------------ case 21

#[tokio::test(flavor = "local")]
async fn case_21_a_reused_step_and_a_state_that_the_workflow_does_not_know() {
    let kit = Kit::bare();
    let mut new = new_run(CHAIN);
    new.steps.push(waiting("zz"));
    let reused = StepState {
        reused_from: Some(run_id("2026-12-24T03-00-00Z_0007")),
        ..step_state("a", StepStatus::Reused)
    };
    kit.seed_with(
        &new,
        std::slice::from_ref(&reused),
        &[run_state(RunStatus::Running, None)],
    )
    .await;
    // 207 LK3: the run that `reused_from` names holds the output folder of `a`.
    let origin = crate::support::run_of("2026-12-24T03-00-00Z_0007");
    let output =
        pero_state::RunStore::step_files(&*kit.fx.store, &origin, &crate::support::key("a"))
            .output_dir;
    if let Err(error) = std::fs::create_dir_all(&output) {
        panic!("cannot create the folder {output}: {error}");
    }
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    kit.ends("b", 101, 0).await;
    kit.ends("c", 102, 0).await;
    assert_status(ended(run).await, RunStatus::Success);

    kit.fx.settle().await;
    assert_eq!(
        kit.fx.names(),
        names(&[
            "b running",
            "start b",
            "b running",
            "b success",
            "c running",
            "start c",
            "c running",
            "c success",
            "run success",
        ])
    );
    assert_eq!(kit.stored("a").await, reused);
    assert_eq!(kit.stored("zz").await, waiting("zz"));
}
