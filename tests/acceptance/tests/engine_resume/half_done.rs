//! The cases 81 to 87, which design 2 added: a cancel after a resume and after a resume that
//! was left half done, the order of the refusals, the open attempt of an entry, a step that
//! is safe to restart, a run state that is gone, and a close in a half-done state.

use pero_contracts::state::{FailureReason, RunState, RunStatus, StepStatus};
use pero_engine::{AdoptError, ResumeError};

use crate::adopt_kit::{
    HOOKS, SAFE, exit_attempt, lost_attempt, new_run, open_attempt, p1, p2, q, remove_file,
    with_process, write_file,
};
use crate::cancel::{
    cancelled_before_its_step_starts, rests_with_the_gate_by_hand, resumed_before_its_step_starts,
};
use crate::cancel_kit::{
    Rig, Wait, adopt_of, assert_ended, driven, ended, reqs, requested, start_run, the_attempt,
};
use crate::kit::{
    back, events_since, last_launch, launched_again, mark, merged_since, read_file,
    rests_after_loss, resume_at, resume_of, resumed, rsm, run_ends, with_requests,
};
use crate::refused::{a_run_of_another_space, other_ref};
use crate::support::{CHAIN, PAR, at, names, rid_ref, run_state, space};

// ------------------------------------------------------------------ case 81

#[tokio::test(flavor = "local")]
async fn case_81_a_a_cancel_after_a_resume_of_an_attempt_without_a_process() {
    let rig = Rig::accepted(CHAIN).await;
    rig.launcher.without_process();
    let engine = rests_with_the_gate_by_hand(&rig).await;
    let lost = rig.stored("a").await;
    assert_eq!(lost.status, StepStatus::Lost);
    assert_eq!(the_attempt(&lost).process, None);

    let (run, before) = resumed_before_its_step_starts(&rig, &engine).await;
    assert_eq!(rig.launcher.all_questions(), 0);
    let sleeps = rig.sleeps();

    // The test lets no wait of the watch pass for the end of the run.
    cancelled_before_its_step_starts(&rig, &engine, run, before).await;

    assert_eq!(rig.launcher.all_questions(), 0);
    assert_eq!(rig.sleeps(), sleeps);
    assert_eq!(the_attempt(&rig.stored("a").await).process, None);
}

#[tokio::test(flavor = "local")]
async fn case_81_b_a_cancel_after_a_resume_while_the_old_wrapper_lives_after_all() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = rests_with_the_gate_by_hand(&rig).await;

    let (run, before) = resumed_before_its_step_starts(&rig, &engine).await;
    assert_eq!(rig.launcher.questions(&q()), 1);
    let sleeps = rig.sleeps();
    rig.launcher.alive(&q());

    cancelled_before_its_step_starts(&rig, &engine, run, before).await;

    assert_eq!(rig.launcher.questions(&q()), 1);
    assert_eq!(rig.sleeps(), sleeps);
}

// ------------------------------------------------------------------ case 82

#[tokio::test(flavor = "local")]
async fn case_82_a_a_cancel_of_a_step_that_was_written_back_found_on_disk() {
    let rig = Rig::bare();
    rig.seed(
        CHAIN,
        RunStatus::NeedsAttention,
        &[back(&rig, "a", 5, &p1())],
    )
    .await;
    rig.launcher.alive(&p1());
    let engine = rig.engine();

    let again = driven(rig.cancel_at(&engine, 100).await);
    // No wait of the watch passes.
    rig.ends_cancelled(again, &[100]).await;
    rig.fx.settle().await;

    assert_eq!(
        rig.merged(),
        names(&[
            "run needs_attention",
            "a failed",
            "b not_run",
            "c not_run",
            "run cancelled",
        ])
    );
    assert_eq!(rig.launcher.questions(&p1()), 0);
    assert_eq!(rig.stop_requests(), names(&[]));
    assert_eq!(rig.stops(), names(&[]));
    assert_eq!(rig.sleeps(), 0);
    let a = rig.stored("a").await;
    assert_eq!(a.status, StepStatus::Failed);
    assert_eq!(a.retry_at, None);
    let attempt = the_attempt(&a);
    assert_eq!(attempt.reason, Some(FailureReason::Lost));
    assert_eq!(attempt.process, Some(p1()));
}

#[tokio::test(flavor = "local")]
async fn case_82_b_a_cancel_of_a_run_at_rest_after_a_refused_write() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = rig.engine().with_gate(rig.gate_at_once());
    rests_after_loss(&rig, &engine, "a", 5, &[]).await;
    rig.fx.store.fail_write("run running");
    let answer = resume_at(&rig, &engine, 10).await;
    assert!(
        matches!(answer, Err(ResumeError::Write { .. })),
        "{answer:?}"
    );
    rig.fx.settle().await;
    assert_eq!(rig.launcher.questions(&q()), 1);
    rig.launcher.alive(&q());
    let sleeps = rig.sleeps();
    let before = mark(&rig);

    let again = driven(rig.cancel_at(&engine, 20).await);
    // No wait of the watch passes. The stored requests are `[REQ(20)]`: the run names nobody
    // who resumed it.
    rig.ends_cancelled(again, &[20]).await;
    rig.fx.settle().await;

    assert_eq!(
        events_since(&rig, before),
        names(&[
            "run needs_attention",
            "a failed",
            "b not_run",
            "c not_run",
            "run cancelled",
            "drop run",
        ])
    );
    assert_eq!(rig.launcher.questions(&q()), 1);
    assert_eq!(rig.stop_requests(), names(&[]));
    assert_eq!(rig.stops(), names(&[]));
    assert_eq!(rig.sleeps(), sleeps);
}

#[tokio::test(flavor = "local")]
async fn case_82_c_a_cancel_between_two_step_writes_of_a_resume() {
    let rig = Rig::bare();
    rig.seed(
        PAR,
        RunStatus::NeedsAttention,
        &[
            back(&rig, "a", 5, &p1()),
            rig.lost_with("b", 6, &p2()),
            rig.success("c", 4),
        ],
    )
    .await;
    rig.launcher.alive(&p1());
    rig.launcher.alive(&p2());
    let engine = rig.engine();

    let again = driven(rig.cancel_at(&engine, 100).await);
    rig.looked_and_settled().await;

    assert_eq!(
        rig.merged(),
        names(&["run needs_attention", "request_stop P2", "a failed"])
    );
    assert_eq!(rig.stop_requests(), names(&["request_stop P2"]));
    assert_eq!(rig.launcher.questions(&p1()), 0);
    assert_eq!(rig.launcher.questions(&p2()), 1);
    assert_eq!(rig.fx.clock.pending_sleeps(), 1);
    let stored = rig.fx.stored_run(&rid_ref()).await;
    assert_eq!(stored.status, RunStatus::NeedsAttention);
    assert_eq!(stored.requests, reqs(&[100]));

    rig.launcher.gone(&p2());
    rig.waits_pass(1).await;

    assert_ended(ended(again).await, RunStatus::Cancelled);
    rig.fx.settle().await;
    let merged = rig.merged();
    assert_eq!(
        merged.last().map(String::as_str),
        Some("run cancelled"),
        "{merged:?}"
    );
    assert_eq!(rig.stop_requests(), names(&["request_stop P2"]));
    assert_eq!(rig.stored("a").await.status, StepStatus::Failed);
    assert_eq!(rig.stored("b").await.status, StepStatus::Lost);
    assert_eq!(rig.launcher.questions(&p1()), 0);
}

// ------------------------------------------------------------------ case 83

#[tokio::test(flavor = "local")]
async fn case_83_a_the_status_comes_before_the_space() {
    let rig = Rig::bare();
    a_run_of_another_space(&rig, run_state(RunStatus::Running, None)).await;
    // The marker is there, and the run state says `failed`.
    rig.replace_run_json(&RunState {
        space: space("other"),
        ..run_state(RunStatus::Failed, Some(at(9)))
    });
    let engine = rig.engine();

    rig.fx.clock.set(at(100));
    let answer = resume_of(&engine, &other_ref()).await;
    rig.fx.settle().await;

    // Not `UnknownSpace`.
    assert!(
        matches!(
            answer,
            Err(ResumeError::NotWaiting {
                status: RunStatus::Failed,
                ..
            })
        ),
        "{answer:?}"
    );
    assert_eq!(rig.fx.names(), names(&[]));
    assert_eq!(rig.fx.active().await, vec![other_ref()]);
}

#[tokio::test(flavor = "local")]
async fn case_83_b_the_cancel_request_comes_before_the_space() {
    let rig = Rig::bare();
    let state = requested(run_state(RunStatus::NeedsAttention, None), &[7]);
    a_run_of_another_space(&rig, state).await;
    rig.launcher.alive(&p1());
    let engine = rig.engine();

    rig.fx.clock.set(at(100));
    let answer = resume_of(&engine, &other_ref()).await;
    rig.fx.settle().await;

    // Not `UnknownSpace` and not `StepAlive`.
    assert!(
        matches!(answer, Err(ResumeError::CancelRequested { .. })),
        "{answer:?}"
    );
    assert_eq!(rig.launcher.all_questions(), 0);
    assert_eq!(rig.fx.names(), names(&[]));
    assert_eq!(rig.fx.active().await, vec![other_ref()]);
}

// ------------------------------------------------------------------ case 84

#[tokio::test(flavor = "local")]
async fn case_84_an_open_attempt_of_on_failure_is_watched_to_its_end_and_counts() {
    let rig = Rig::bare();
    let a = rig.state(
        "a",
        StepStatus::Failed,
        vec![lost_attempt(1, 0, 5), exit_attempt(2, 10, 20, 1)],
    );
    let entry = rig.state(
        "on_failure.0",
        StepStatus::Running,
        vec![
            exit_attempt(1, 5, 6, 0),
            with_process(open_attempt(2, 20), &p2()),
        ],
    );
    rig.seed_with(
        &new_run(HOOKS),
        &[a, entry],
        &[with_requests(
            run_state(RunStatus::Running, None),
            &[rsm(10)],
        )],
    )
    .await;
    rig.launcher.alive(&p2());
    let engine = rig.engine();

    let run = rig.driven_at(&engine, 100).await;
    rig.looked_and_settled().await;
    assert_eq!(rig.merged(), names(&[]));
    assert_eq!(rig.fx.launched_steps(), names(&[]));

    // The result of the attempt that this engine did not start.
    rig.res("on_failure.0", 2, 105, 0);
    rig.launcher.gone(&p2());
    rig.waits_pass(1).await;
    rig.launched("always.0").await;
    assert_eq!(rig.told("always.0").as_deref(), Some("failed"));
    rig.ends("always.0", 110, 0);

    run_ends(&rig, run, RunStatus::Failed, None, None).await;
    assert_eq!(
        rig.merged(),
        names(&[
            "on_failure.0 success",
            "always.0 waiting",
            "always.0 running",
            "start always.0",
            "always.0 running",
            "always.0 success",
            "run failed",
        ])
    );
    assert_eq!(rig.launches("on_failure.0").len(), 0);
    let entry = rig.stored("on_failure.0").await;
    assert_eq!(entry.status, StepStatus::Success);
    assert_eq!(entry.attempts.len(), 2);
}

// ------------------------------------------------------------------ case 85

#[tokio::test(flavor = "local")]
async fn case_85_a_step_that_is_safe_to_restart_is_not_restarted_after_a_resume() {
    let rig = Rig::accepted(SAFE).await;
    let engine = rig.engine().with_gate(rig.gate_at_once());
    let run = start_run(&engine).await;
    rig.launched("a").await;
    rig.ends_without("a", 5, Wait::Exit0);
    // The daemon restarts the step by itself (203 LS2, LS3).
    launched_again(&rig, "a", 2).await;
    rig.ends_without("a", 10, Wait::Exit0);
    assert_ended(ended(run).await, RunStatus::NeedsAttention);
    rig.fx.settle().await;
    let a = rig.stored("a").await;
    assert_eq!(a.status, StepStatus::Lost);
    assert_eq!(a.attempts.len(), 2);
    assert_eq!(rig.launcher.questions(&q()), 0);
    let before = mark(&rig);

    let run = resumed(resume_at(&rig, &engine, 20).await);
    launched_again(&rig, "a", 3).await;
    rig.fx.settle().await;
    assert_eq!(last_launch(&rig, "a").attempt, 3);
    rig.ends_without("a", 30, Wait::Exit0);
    assert_ended(ended(run).await, RunStatus::NeedsAttention);
    rig.fx.settle().await;

    // After the loss of the new attempt nothing was started, although `a` is safe to
    // restart: the attempt before the lost one was lost.
    assert_eq!(
        events_since(&rig, before),
        names(&[
            "a waiting_for_retry",
            "run running",
            "ask a",
            "grant",
            "a running",
            "start a",
            "a running",
            "a lost",
            "drop a",
            "run needs_attention",
        ])
    );
    let a = rig.stored("a").await;
    assert_eq!(a.status, StepStatus::Lost);
    assert_eq!(a.attempts.len(), 3);
    assert_eq!(rig.launches("a").len(), 3);
    assert_eq!(rig.launcher.questions(&q()), 1);
    let held = adopt_of(&engine, &rid_ref()).await;
    assert!(matches!(held, Err(AdoptError::Held { .. })), "{held:?}");
    let before = mark(&rig);

    let run = resumed(resume_at(&rig, &engine, 40).await);
    // WD5: every resume asks about the attempt that was lost last.
    assert_eq!(rig.launcher.questions(&q()), 2);
    launched_again(&rig, "a", 4).await;
    rig.ends("a", 50, 0);
    rig.launched("b").await;
    rig.ends("b", 51, 0);

    run_ends(
        &rig,
        run,
        RunStatus::Success,
        None,
        Some(&[rsm(20), rsm(40)]),
    )
    .await;
    assert_eq!(
        events_since(&rig, before),
        names(&[
            "a waiting_for_retry",
            "run running",
            "ask a",
            "grant",
            "a running",
            "start a",
            "a running",
            "a success",
            "drop a",
            "ask b",
            "grant",
            "b running",
            "start b",
            "b running",
            "b success",
            "drop b",
            "run success",
            "drop run",
        ])
    );
}

// ------------------------------------------------------------------ case 86

#[tokio::test(flavor = "local")]
async fn case_86_a_run_that_rests_and_whose_run_state_is_gone() {
    let rig = Rig::accepted(CHAIN).await;
    let engine = rig.engine().with_gate(rig.gate_at_once());
    rests_after_loss(&rig, &engine, "a", 5, &[]).await;
    let run_json = rig.run_json(&rid_ref());
    let bytes = read_file(&run_json);
    remove_file(&run_json);
    let events = rig.fx.names();

    let answer = resume_at(&rig, &engine, 10).await;
    rig.fx.settle().await;

    // Not `NotFound`.
    assert!(
        matches!(answer, Err(ResumeError::NoRunState { .. })),
        "{answer:?}"
    );
    assert_eq!(rig.fx.names(), events);
    assert_eq!(rig.fx.count("drop run"), 0);
    assert_eq!(rig.fx.active().await, vec![rid_ref()]);
    // The run rests again with its permit.
    let held = adopt_of(&engine, &rid_ref()).await;
    assert!(matches!(held, Err(AdoptError::Held { .. })), "{held:?}");

    write_file(&run_json, &bytes);
    let before = mark(&rig);
    let run = resumed(resume_at(&rig, &engine, 20).await);
    launched_again(&rig, "a", 2).await;
    rig.ends("a", 30, 0);
    rig.launched("b").await;
    rig.ends("b", 31, 0);
    rig.launched("c").await;
    rig.ends("c", 32, 0);

    run_ends(&rig, run, RunStatus::Success, None, Some(&[rsm(20)])).await;
    assert_eq!(
        events_since(&rig, before),
        names(&[
            "a waiting_for_retry",
            "run running",
            "ask a",
            "grant",
            "a running",
            "start a",
            "a running",
            "a success",
            "drop a",
            "ask b",
            "grant",
            "b running",
            "start b",
            "b running",
            "b success",
            "drop b",
            "ask c",
            "grant",
            "c running",
            "start c",
            "c running",
            "c success",
            "drop c",
            "run success",
            "drop run",
        ])
    );
    assert_eq!(rig.fx.count("ask run"), 1);
    assert_eq!(rig.fx.count("drop run"), 1);
}

// ------------------------------------------------------------------ case 87

#[tokio::test(flavor = "local")]
async fn case_87_a_close_in_the_state_that_a_half_done_resume_left() {
    let rig = Rig::bare();
    let written_back = back(&rig, "a", 5, &p1());
    rig.seed(
        HOOKS,
        RunStatus::NeedsAttention,
        std::slice::from_ref(&written_back),
    )
    .await;
    let engine = rig.engine();

    let found = rig.driven_at(&engine, 100).await;
    rig.launched("on_failure.0").await;
    // The failed step is the empty text: no step of the run reads `lost` or `failed`.
    assert_eq!(
        last_launch(&rig, "on_failure.0").env,
        rig.henv("on_failure.0", "needs_attention", "")
    );
    rig.ends("on_failure.0", 105, 0);
    assert_ended(ended(found).await, RunStatus::NeedsAttention);
    rig.fx.settle().await;

    assert_eq!(
        rig.merged(),
        names(&[
            "on_failure.0 waiting",
            "on_failure.0 running",
            "start on_failure.0",
            "on_failure.0 running",
            "on_failure.0 success",
        ])
    );
    assert_eq!(rig.launches("a").len(), 0);
    assert_eq!(rig.stored("a").await, written_back);
    assert_eq!(rig.launcher.questions(&p1()), 0);
    let before = mark(&rig);

    let run = resumed(resume_at(&rig, &engine, 110).await);
    launched_again(&rig, "a", 1).await;
    assert_eq!(last_launch(&rig, "a").attempt, 2);
    rig.ends("a", 120, 1);
    launched_again(&rig, "on_failure.0", 2).await;
    let second = last_launch(&rig, "on_failure.0");
    assert_eq!(second.attempt, 2);
    assert_eq!(second.env, rig.henv("on_failure.0", "failed", "a"));
    rig.ends("on_failure.0", 121, 0);
    rig.launched("always.0").await;
    rig.ends("always.0", 122, 0);

    run_ends(&rig, run, RunStatus::Failed, None, None).await;
    assert_eq!(
        merged_since(&rig, before),
        names(&[
            "run running",
            "a running",
            "start a",
            "a running",
            "a failed",
            "on_failure.0 running",
            "start on_failure.0",
            "on_failure.0 running",
            "on_failure.0 success",
            "always.0 waiting",
            "always.0 running",
            "start always.0",
            "always.0 running",
            "always.0 success",
            "run failed",
        ])
    );
    assert_eq!(rig.launcher.questions(&p1()), 0);
}
