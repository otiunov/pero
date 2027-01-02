//! The cases 47 to 49: the permit of the new attempt, and a rerun with a reused step.

use pero_contracts::api::RunRef;
use pero_contracts::state::{FailureReason, RunStatus, StepState, StepStatus};

use crate::adopt_kit::p1;
use crate::cancel_kit::{Rig, Wait, assert_ended, ended, start_run};
use crate::kit::{
    documents_since, end_answers, events_since, launched_again, link_text, mark, out, resume_at,
    resumed, run_ends,
};
use crate::support::{CHAIN, Event, POOL, key, names, rid_ref, run_id, run_of, step_state};

// ------------------------------------------------------------------ case 47

#[tokio::test(flavor = "local")]
async fn case_47_the_new_attempt_asks_with_the_pool_of_its_step() {
    let rig = Rig::accepted(POOL).await;
    let engine = rig.engine().with_gate(rig.gate_at_once());
    let run = start_run(&engine).await;
    rig.launched("a").await;
    rig.launched("b").await;
    rig.launched("c").await;
    rig.ends("b", 3, 0);
    rig.fx.seen("b success").await;
    rig.ends("c", 4, 0);
    rig.fx.seen("c success").await;
    rig.ends_without("a", 5, Wait::Exit0);
    assert_ended(ended(run).await, RunStatus::NeedsAttention);
    rig.fx.settle().await;
    let before = mark(&rig);

    let run = resumed(resume_at(&rig, &engine, 10).await);
    launched_again(&rig, "a", 2).await;

    let of_the_resume = documents_since(&rig, before);
    let mut step_requests = Vec::new();
    for event in &of_the_resume {
        match event {
            Event::AskStep { step, pool, .. } => {
                step_requests.push((step.clone(), pool.as_ref().map(ToString::to_string)));
            }
            Event::AskRun { .. } => panic!(
                "the resume asked for a run permit: {:?}",
                events_since(&rig, before)
            ),
            _ => {}
        }
    }
    assert_eq!(step_requests, vec![(key("a"), Some("db".to_owned()))]);

    rig.ends("a", 20, 0);

    run_ends(&rig, run, RunStatus::Success, None, None).await;
    assert_eq!(rig.fx.count("ask run"), 1);
    // Once at the loss (200 A8) and once at the end.
    assert_eq!(rig.fx.count("drop a"), 2);
}

// ------------------------------------------------------------------ case 48

/// The run that `reused_from` of the cases 48 and 49 names.
fn origin() -> RunRef {
    run_of("2026-12-24T03-00-00Z_0007")
}

/// Seeded as case 48: CHAIN; the run `needs_attention`; `a` with the status `reused`,
/// `reused_from` the run id of `origin()`, no attempt and no `invocation`; `b: lost(5, P1)`.
/// `P1` is gone. The answer is the seeded states of `a` and of `b`.
async fn a_rerun_that_rests(rig: &Rig) -> (StepState, StepState) {
    let reused = StepState {
        reused_from: Some(run_id("2026-12-24T03-00-00Z_0007")),
        ..step_state("a", StepStatus::Reused)
    };
    let lost = rig.lost_with("b", 5, &p1());
    rig.seed(
        CHAIN,
        RunStatus::NeedsAttention,
        &[reused.clone(), lost.clone()],
    )
    .await;
    (reused, lost)
}

/// Creates the folder `OUT(origin, a)`, as the frozen case 21 of `engine_adopt` does.
fn create_the_origin_folder(rig: &Rig) {
    let output = out(rig, &origin(), "a");
    if let Err(error) = std::fs::create_dir_all(&output) {
        panic!("cannot create the folder {output}: {error}");
    }
}

#[tokio::test(flavor = "local")]
async fn case_48_a_reused_step_is_left_alone() {
    let rig = Rig::bare();
    let (reused, _lost) = a_rerun_that_rests(&rig).await;
    create_the_origin_folder(&rig);
    let engine = rig.engine();
    let before = mark(&rig);

    let run = resumed(resume_at(&rig, &engine, 100).await);
    launched_again(&rig, "b", 1).await;
    rig.fx.settle().await;

    assert_eq!(
        events_since(&rig, before),
        names(&[
            "b waiting_for_retry",
            "run running",
            "b running",
            "start b",
            "b running",
        ])
    );
    assert_eq!(rig.stored("a").await, reused);
    assert_eq!(rig.launches("a").len(), 0);

    rig.ends("b", 110, 0);
    rig.launched("c").await;
    rig.ends("c", 111, 0);

    run_ends(&rig, run, RunStatus::Success, None, None).await;
}

// ------------------------------------------------------------------ case 49

#[tokio::test(flavor = "local")]
async fn case_49_a_the_link_of_a_reused_step_is_made_by_the_run_task() {
    let rig = Rig::bare();
    a_rerun_that_rests(&rig).await;
    create_the_origin_folder(&rig);
    let engine = rig.engine();

    // The run is resumed from disk, without an adoption.
    let _run = resumed(resume_at(&rig, &engine, 100).await);
    launched_again(&rig, "b", 1).await;

    assert_eq!(
        link_text(&out(&rig, &rid_ref(), "a")),
        out(&rig, &origin(), "a")
    );
}

#[tokio::test(flavor = "local")]
async fn case_49_b_a_link_to_a_folder_that_is_not_there() {
    let rig = Rig::bare();
    let (reused, lost) = a_rerun_that_rests(&rig).await;
    let engine = rig.engine();

    let run = resumed(resume_at(&rig, &engine, 100).await);
    end_answers(&rig, run, RunStatus::Failed).await;

    assert_eq!(
        rig.merged(),
        names(&[
            "b waiting_for_retry",
            "run running",
            "b failed",
            "c not_run",
            "run failed",
        ])
    );
    assert_eq!(rig.launches("b").len(), 0);
    let b = rig.stored("b").await;
    assert_eq!(b.status, StepStatus::Failed);
    let [first, second] = b.attempts.as_slice() else {
        panic!("b has not two attempts: {b:?}");
    };
    assert_eq!(Some(first), lost.attempts.first());
    assert_eq!(second.reason, Some(FailureReason::StartFailed));
    assert_eq!(rig.stored("a").await, reused);
    // A link to a folder that is not there.
    assert_eq!(
        link_text(&out(&rig, &rid_ref(), "a")),
        out(&rig, &origin(), "a")
    );
}
