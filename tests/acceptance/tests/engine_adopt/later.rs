//! The cases 69 to 75, which iteration 2 of the design added.
//!
//! The cases 69 to 72 and 75 seed a run and adopt it. The cases 73 and 74 are of the kind of
//! the cases 37 to 43: the workflow is accepted, the run is started with `start_run`, and the
//! launcher of the kit gives every attempt the process Q.

use pero_contracts::state::{FailureReason, RunStatus, StepState, StepStatus};
use pero_engine::DETAIL_BAD_RESULT;

use crate::kit::{
    API_KEY_203, Kit, Liveness, PAIR_SAFE, SAFE, TOKEN_203, json, lost_attempt, n_waits,
    one_attempt, open_attempt, p1, q, result_of, start_run, with_process, write_renamed,
};
use crate::support::{ONE, SECRET, assert_status, at, ended, holds, names, waiting};

/// Whether the detail of the attempt starts with `DETAIL_BAD_RESULT`.
fn bad_result(attempt: &pero_contracts::state::Attempt) -> bool {
    attempt
        .detail
        .as_deref()
        .is_some_and(|detail| detail.starts_with(DETAIL_BAD_RESULT))
}

// ------------------------------------------------------------------ case 69

#[tokio::test(flavor = "local")]
async fn case_69_a_refused_read_beside_a_wrapper_that_lives() {
    let kit = Kit::bare();
    let seeded = kit.open_with("a", &p1());
    kit.seed(SAFE, RunStatus::Running, std::slice::from_ref(&seeded))
        .await;
    kit.launcher.script(&p1(), Liveness::Alive);
    kit.refuse_result("a", 1);
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    kit.waits_pass(5).await;
    kit.looked_and_settled().await;
    assert_eq!(kit.fx.names(), names(&[]));
    assert_eq!(kit.stored("a").await, seeded);
    assert_eq!(kit.run_status().await, RunStatus::Running);
    // One question at each of the looks 0 to 5.
    assert_eq!(kit.launcher.questions(&p1()), 6);

    kit.allow_result("a", 1);
    kit.res("a", 1, 109, 0);
    kit.waits_pass(1).await;
    kit.ends("b", 113, 0).await;
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(
        kit.fx.names(),
        names(&[
            "a success",
            "b running",
            "start b",
            "b running",
            "b success",
            "run success",
        ])
    );
    let a = kit.stored("a").await;
    let attempt = one_attempt(&a);
    assert_eq!(attempt.ended_at, Some(at(109)));
    assert_eq!(attempt.exit_code, Some(0));
    assert_eq!(attempt.reason, None);
    assert_eq!(kit.fx.launched_steps(), names(&["b"]));
    for absent in ["a lost", "a waiting_for_retry", "run needs_attention"] {
        assert_eq!(kit.fx.count(absent), 0, "{absent}");
    }
}

#[tokio::test(flavor = "local")]
async fn case_69_a_refused_read_and_an_attempt_without_a_process() {
    let kit = Kit::bare();
    kit.seed(ONE, RunStatus::Running, &[kit.open("a")]).await;
    kit.refuse_result("a", 1);
    let engine = kit.engine();
    let n = n_waits();

    let run = kit.driven_at(&engine, 100).await;
    kit.waits_pass(n - 1).await;
    kit.looked_and_settled().await;
    assert_eq!(kit.fx.names(), names(&[]));

    kit.waits_pass(1).await;
    let answer = ended(run).await;
    assert!(answer.is_ok(), "{answer:?}");

    assert_eq!(kit.fx.names(), names(&["a lost", "run needs_attention"]));
    let a = kit.stored("a").await;
    let attempt = one_attempt(&a);
    assert_eq!(attempt.ended_at, Some(at(226)));
    assert_eq!(attempt.reason, Some(FailureReason::Lost));
    // The read after the watch is refused as well.
    assert!(bad_result(attempt), "{attempt:?}");
    assert_eq!(kit.launcher.all_questions(), 0);
}

#[tokio::test(flavor = "local")]
async fn case_69_a_refused_read_and_a_wrapper_that_is_gone() {
    let kit = Kit::bare();
    kit.seed(ONE, RunStatus::Running, &[kit.open_with("a", &p1())])
        .await;
    kit.launcher.script(&p1(), Liveness::Gone);
    kit.refuse_result("a", 1);
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    assert_eq!(kit.fx.clock.pending_sleeps(), 0);
    let answer = ended(run).await;
    assert!(answer.is_ok(), "{answer:?}");
    assert_eq!(kit.fx.clock.pending_sleeps(), 0);

    assert_eq!(kit.fx.names(), names(&["a lost", "run needs_attention"]));
    let a = kit.stored("a").await;
    let attempt = one_attempt(&a);
    assert_eq!(attempt.ended_at, Some(at(100)));
    assert!(bad_result(attempt), "{attempt:?}");
    assert_eq!(kit.launcher.questions(&p1()), 1);
}

// ------------------------------------------------------------------ case 70

#[tokio::test(flavor = "local")]
async fn case_70_a_second_loss_in_a_row_found_after_a_restart() {
    let kit = Kit::bare();
    let seeded = kit.state(
        "a",
        StepStatus::Running,
        vec![
            lost_attempt(1, 0, 5),
            with_process(open_attempt(2, 5), &p1()),
        ],
    );
    kit.seed(SAFE, RunStatus::Running, &[seeded]).await;
    kit.launcher.script(&p1(), Liveness::Gone);
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    assert_status(ended(run).await, RunStatus::NeedsAttention);

    kit.fx.settle().await;
    assert_eq!(kit.fx.names(), names(&["a lost", "run needs_attention"]));
    let expected = kit.state(
        "a",
        StepStatus::Lost,
        vec![
            lost_attempt(1, 0, 5),
            with_process(lost_attempt(2, 5, 100), &p1()),
        ],
    );
    assert_eq!(kit.stored("a").await, expected);
    assert_eq!(kit.fx.launched_steps(), Vec::<String>::new());
    assert_eq!(kit.stored("b").await, waiting("b"));
    assert_eq!(kit.launcher.questions(&p1()), 1);
}

// ------------------------------------------------------------------ case 71

/// Seeded: SAFE; run `running`; `a` with the status `waiting_for_retry`, `retry_at`
/// T0 + 5 s, the invocation `SEEDED` and the one attempt that was lost at T0 + 5 s: what LS3
/// writes, found by the next daemon.
async fn waits_for_its_restart() -> Kit {
    let kit = Kit::bare();
    let seeded = StepState {
        retry_at: Some(at(5)),
        ..kit.state(
            "a",
            StepStatus::WaitingForRetry,
            vec![lost_attempt(1, 0, 5)],
        )
    };
    kit.seed(SAFE, RunStatus::Running, &[seeded]).await;
    kit
}

#[tokio::test(flavor = "local")]
async fn case_71_a_step_that_waits_for_its_restart_is_started() {
    let kit = waits_for_its_restart().await;
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    assert_eq!(kit.fx.clock.pending_sleeps(), 0);
    kit.launched("a").await;
    assert_eq!(kit.fx.clock.pending_sleeps(), 0);
    kit.ends("a", 105, 0).await;
    kit.ends("b", 106, 0).await;
    assert_status(ended(run).await, RunStatus::Success);
    assert_eq!(kit.fx.clock.pending_sleeps(), 0);

    assert_eq!(
        kit.fx.names(),
        names(&[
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
    let running = kit.written("a running");
    let Some(first) = running.first() else {
        panic!("no write a running: {:?}", kit.fx.names());
    };
    assert_eq!(first.retry_at, None);
    assert_eq!(
        first.attempts,
        vec![lost_attempt(1, 0, 5), open_attempt(2, 100)]
    );
    let launch = kit.launch("a");
    assert_eq!(launch.attempt, 2);
    assert_eq!(launch.result_file, kit.att("a", 2).result_file);
    assert_eq!(launch.log_file, kit.att("a", 2).log_file);
}

#[tokio::test(flavor = "local")]
async fn case_71_a_restart_that_is_lost_as_well_needs_attention() {
    let kit = waits_for_its_restart().await;
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    kit.ends_without("a", 105).await;
    assert_status(ended(run).await, RunStatus::NeedsAttention);

    kit.fx.settle().await;
    assert_eq!(
        kit.names_after("start a", 1),
        names(&["a running", "a lost", "run needs_attention"])
    );
    let a = kit.stored("a").await;
    assert_eq!(a.status, StepStatus::Lost);
    let reasons: Vec<_> = a.attempts.iter().map(|attempt| attempt.reason).collect();
    assert_eq!(
        reasons,
        vec![Some(FailureReason::Lost), Some(FailureReason::Lost)]
    );
    assert_eq!(kit.fx.launches().len(), 1);
    assert_eq!(kit.launcher.all_questions(), 0);
}

// ------------------------------------------------------------------ case 72

#[tokio::test(flavor = "local")]
async fn case_72_a_result_that_does_not_read_for_a_step_that_is_safe_to_restart() {
    let kit = Kit::bare();
    kit.seed(SAFE, RunStatus::Running, &[kit.open_with("a", &p1())])
        .await;
    kit.write_result("a", 1, b"{");
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    kit.ends("a", 105, 0).await;
    kit.ends("b", 106, 0).await;
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(
        kit.fx.names(),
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
    let waits = kit.one_written("a waiting_for_retry");
    assert_eq!(waits.retry_at, Some(at(100)));
    let attempt = one_attempt(&waits);
    assert_eq!(attempt.ended_at, Some(at(100)));
    assert_eq!(attempt.reason, Some(FailureReason::Lost));
    assert!(bad_result(attempt), "{attempt:?}");
    assert_eq!(attempt.process, Some(p1()));
    assert_eq!(kit.launch("a").attempt, 2);
    // A result that is there ends the watch, and the wrapper wrote it as its last act.
    assert_eq!(kit.launcher.questions(&p1()), 0);
}

// ------------------------------------------------------------------ case 73

#[tokio::test(flavor = "local")]
async fn case_73_a_safe_step_that_is_lost_in_a_run_that_broke() {
    let kit = Kit::accepted(PAIR_SAFE).await;
    kit.launcher.give_q();
    kit.fx.store.fail_write("a lost");
    let engine = kit.engine();

    let run = start_run(&engine).await;
    kit.launched("a").await;
    kit.launched("b").await;
    kit.ends_without("a", 5).await;
    kit.fx.seen("a lost").await;
    kit.ends_without("b", 6).await;
    let answer = ended(run).await;
    assert!(answer.is_err(), "end() answered {answer:?}");

    kit.fx.settle().await;
    // No run state is written after `run running`.
    assert_eq!(
        kit.write_names_after("b running", 2),
        names(&["a lost", "b waiting_for_retry"])
    );
    let failed: Vec<String> = kit
        .fx
        .events()
        .iter()
        .filter(|event| event.failed())
        .map(|event| event.name())
        .collect();
    assert_eq!(failed, names(&["a lost"]));
    let b = kit.one_written("b waiting_for_retry");
    assert_eq!(b.retry_at, Some(at(6)));
    assert_eq!(one_attempt(&b).reason, Some(FailureReason::Lost));
    assert_eq!(kit.fx.launches().len(), 2);
    assert_eq!(kit.fx.clock.pending_sleeps(), 0);
}

// ------------------------------------------------------------------ case 74

#[tokio::test(flavor = "local")]
async fn case_74_a_result_that_arrives_after_a_wait_that_failed() {
    let kit = Kit::accepted(SAFE).await;
    kit.launcher.give_q();
    let engine = kit.engine();

    let run = start_run(&engine).await;
    kit.launched("a").await;
    // At the first question about Q the result of the attempt is written, and Q is gone.
    let file = kit.launch("a").result_file;
    let bytes = json(&result_of("a", 1, 4, 0));
    kit.launcher
        .at_next_question(&q(), move || write_renamed(&file, &bytes));
    kit.launcher.script(&q(), Liveness::Gone);
    kit.ends_with_error("a", 5).await;
    kit.ends("b", 6, 0).await;
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(
        kit.names_after("start a", 1),
        names(&[
            "a running",
            "a success",
            "b running",
            "start b",
            "b running",
            "b success",
            "run success",
        ])
    );
    let a = kit.stored("a").await;
    let attempt = one_attempt(&a);
    assert_eq!(attempt.ended_at, Some(at(4)));
    assert_eq!(attempt.exit_code, Some(0));
    assert_eq!(attempt.reason, None);
    assert_eq!(kit.launches("a").len(), 1);
    assert_eq!(kit.launcher.questions(&q()), 1);
    assert_eq!(kit.fx.count("a waiting_for_retry"), 0);
    assert_eq!(kit.fx.count("a lost"), 0);
}

// ------------------------------------------------------------------ case 75

#[tokio::test(flavor = "local")]
async fn case_75_an_adopted_run_takes_its_secrets_from_the_daemon_that_adopts() {
    let kit = Kit::bare();
    kit.seed(SECRET, RunStatus::Running, &[]).await;
    kit.fx
        .provider
        .set(&[("TOKEN", TOKEN_203), ("API_KEY", API_KEY_203)]);
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    kit.launched("a").await;
    kit.launched("b").await;
    kit.ends("a", 101, 0).await;
    kit.ends("b", 102, 0).await;
    assert_status(ended(run).await, RunStatus::Success);

    let a = kit.launch("a");
    assert_eq!(a.env.get("TOKEN").map(String::as_str), Some(TOKEN_203));
    assert_eq!(a.env.get("API_KEY").map(String::as_str), Some(API_KEY_203));
    let mut mask = a.mask.clone();
    mask.sort();
    assert_eq!(mask, names(&[API_KEY_203, TOKEN_203]));
    let b = kit.launch("b");
    assert_eq!(b.env.get("TOKEN"), None);
    assert_eq!(b.env.get("API_KEY"), None);
    assert_eq!(b.mask, Vec::<String>::new());
    assert_eq!(kit.fx.count("fetch"), 1);

    // No file under the data root holds either value.
    for (path, bytes) in kit.fx.data_tree() {
        let Some(bytes) = bytes else { continue };
        for value in [TOKEN_203, API_KEY_203] {
            assert!(
                !holds(&bytes, value.as_bytes()),
                "{path} holds a secret value"
            );
        }
    }
}
