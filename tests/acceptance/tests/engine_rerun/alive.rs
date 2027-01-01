//! The cases 21 to 25, 60 and 61: a wrapper of the base that still runs (specification, BA6,
//! and the steps 9 and 10 of RR1).
//!
//! The launcher of the frozen kit answers `is_alive` from the script of the case and counts
//! the questions by process. A call that is refused is made on an engine with the recording
//! gate in the mode *at once*, so "nothing was written" also shows that no gate was asked.

use pero_contracts::state::{RunStatus, StepStatus};
use pero_engine::RerunError;

use crate::kit::{Kit, Liveness, exit_attempt, lost_attempt, p1, p2, with_process};
use crate::rig::{
    Base, ONLY_AB, PARAMS3, assert_steps, not_run_cancelled, refused_and_nothing_written,
    region_us, rerun,
};
use crate::support::{CHAIN, PAR, PARAMS, step_id};

/// The base of the cases 21 to 23: `B(60)` of `CHAIN`, `cancelled`, with `a: success`,
/// `b: open(P1)` and `c: waiting`.
fn base_with_an_open_attempt(kit: &Kit) -> Base {
    Base::new(60, CHAIN, RunStatus::Cancelled)
        .states(vec![kit.success("a", 1), kit.open_with("b", &p1())])
}

#[tokio::test(flavor = "local")]
async fn case_21_a_wrapper_that_lives_refuses_the_rerun() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_with_an_open_attempt(&kit).seed(&kit).await;
    kit.launcher.script(&p1(), Liveness::Alive);
    let engine = kit.engine_gated(&kit.gate_at_once());

    let error = refused_and_nothing_written(&kit, &engine, &base, "c").await;

    assert!(
        matches!(
            &error,
            RerunError::StepAlive { run, step } if *run == base && *step == step_id("b")
        ),
        "{error:?}"
    );
    assert_eq!(kit.launcher.questions(&p1()), 1);
}

#[tokio::test(flavor = "local")]
async fn case_22_a_wrapper_that_is_gone_does_not_refuse() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_with_an_open_attempt(&kit).seed(&kit).await;
    kit.launcher.script(&p1(), Liveness::Gone);
    let engine = kit.engine();

    rerun(&engine, &base, "c").await;

    assert_steps(&kit, &[("a", Some(60)), ("b", None), ("c", None)]).await;
    assert_eq!(kit.launcher.questions(&p1()), 1);
}

#[tokio::test(flavor = "local")]
async fn case_23_a_wrapper_that_is_unknown_does_not_refuse() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_with_an_open_attempt(&kit).seed(&kit).await;
    kit.launcher.script(&p1(), Liveness::Unknown);
    let engine = kit.engine();

    rerun(&engine, &base, "c").await;

    assert_steps(&kit, &[("a", Some(60)), ("b", None), ("c", None)]).await;
    assert_eq!(kit.launcher.questions(&p1()), 1);
}

#[tokio::test(flavor = "local")]
async fn case_24_a_lost_attempt_whose_wrapper_lives_refuses_the_rerun() {
    let kit = Kit::accepted(CHAIN).await;
    let base = Base::new(60, CHAIN, RunStatus::Cancelled)
        .states(vec![
            kit.success("a", 1),
            kit.lost_with("b", 1, &p1()),
            not_run_cancelled("c"),
        ])
        .seed(&kit)
        .await;
    kit.launcher.script(&p1(), Liveness::Alive);
    let engine = kit.engine_gated(&kit.gate_at_once());

    let error = refused_and_nothing_written(&kit, &engine, &base, "b").await;

    assert!(
        matches!(
            &error,
            RerunError::StepAlive { run, step } if *run == base && *step == step_id("b")
        ),
        "{error:?}"
    );
}

#[tokio::test(flavor = "local")]
async fn case_25_a_state_that_is_no_step_of_the_current_version_is_not_asked_about() {
    let kit = Kit::accepted(ONLY_AB).await;
    let base = Base::new(60, CHAIN, RunStatus::Cancelled)
        .states(vec![
            kit.success("a", 1),
            kit.success("b", 1),
            kit.open_with("c", &p1()),
        ])
        .seed(&kit)
        .await;
    kit.launcher.script(&p1(), Liveness::Alive);
    let engine = kit.engine();

    rerun(&engine, &base, "b").await;

    assert_eq!(kit.launcher.questions(&p1()), 0);
}

#[tokio::test(flavor = "local")]
async fn case_25_an_attempt_that_ended_with_an_exit_code_is_not_asked_about() {
    let kit = Kit::accepted(CHAIN).await;
    // `b: failed` with an ended attempt that has the process P1 and the exit code 1.
    let b = kit.state(
        "b",
        StepStatus::Failed,
        vec![with_process(exit_attempt(1, 0, 1, 1), &p1())],
    );
    let base = Base::new(60, CHAIN, RunStatus::Failed)
        .states(vec![kit.success("a", 1), b])
        .seed(&kit)
        .await;
    kit.launcher.script(&p1(), Liveness::Alive);
    let engine = kit.engine();

    rerun(&engine, &base, "b").await;

    assert_eq!(kit.launcher.questions(&p1()), 0);
}

/// Form (c) of case 25. Its text is part B of the ruling on the acceptance tests in
/// `tasks/207-engine-rerun-reuse/design-review-2.md`, not `test-cases.md`.
#[tokio::test(flavor = "local")]
async fn case_25_an_earlier_attempt_that_was_lost_is_not_asked_about() {
    let kit = Kit::accepted(CHAIN).await;
    // `b: failed` with two attempts: the first ended with the reason `lost` and has the
    // process P1, the last ended with the exit code 1 and has the process P2.
    let b = kit.state(
        "b",
        StepStatus::Failed,
        vec![
            with_process(lost_attempt(1, 0, 1), &p1()),
            with_process(exit_attempt(2, 1, 2, 1), &p2()),
        ],
    );
    let base = Base::new(60, CHAIN, RunStatus::Failed)
        .states(vec![kit.success("a", 1), b])
        .seed(&kit)
        .await;
    kit.launcher.script(&p1(), Liveness::Alive);
    kit.launcher.script(&p2(), Liveness::Alive);
    let engine = kit.engine();

    rerun(&engine, &base, "b").await;

    // BA6: the last attempt of the state decides, and it ended with an exit code.
    assert_eq!(kit.launcher.all_questions(), 0);
}

#[tokio::test(flavor = "local")]
async fn case_60_of_two_living_wrappers_the_first_in_the_file_is_named() {
    let kit = Kit::accepted(PAR).await;
    let base = Base::new(60, PAR, RunStatus::Cancelled)
        .states(vec![
            kit.open_with("a", &p1()),
            kit.open_with("b", &p2()),
            kit.success("c", 1),
        ])
        .seed(&kit)
        .await;
    kit.launcher.script(&p1(), Liveness::Alive);
    kit.launcher.script(&p2(), Liveness::Alive);
    let engine = kit.engine_gated(&kit.gate_at_once());

    let error = refused_and_nothing_written(&kit, &engine, &base, "a").await;

    assert!(
        matches!(
            &error,
            RerunError::StepAlive { run, step } if *run == base && *step == step_id("a")
        ),
        "{error:?}"
    );
    assert_eq!(kit.launcher.questions(&p1()), 1);
    assert_eq!(kit.launcher.questions(&p2()), 0);
}

#[tokio::test(flavor = "local")]
async fn case_61_a_living_wrapper_is_answered_before_a_refused_value() {
    let kit = Kit::accepted(PARAMS).await;
    let base = Base::new(60, PARAMS, RunStatus::Cancelled)
        .states(vec![kit.open_with("a", &p1())])
        .context(region_us)
        .seed(&kit)
        .await;
    // Version 2 is `PARAMS3`, which does not take the value `us`.
    kit.fx.accept(PARAMS3, None).await;
    let engine = kit.engine_gated(&kit.gate_at_once());

    // (a) P1 is alive: the wrapper is asked about before the parameters are judged.
    kit.launcher.script(&p1(), Liveness::Alive);
    let error = refused_and_nothing_written(&kit, &engine, &base, "a").await;
    assert!(
        matches!(
            &error,
            RerunError::StepAlive { run, step } if *run == base && *step == step_id("a")
        ),
        "{error:?}"
    );
    assert_eq!(kit.launcher.questions(&p1()), 1);

    // (b) With the same engine, P1 is gone: the value is refused.
    kit.launcher.script(&p1(), Liveness::Gone);
    let error = refused_and_nothing_written(&kit, &engine, &base, "a").await;
    assert!(
        matches!(
            &error,
            RerunError::Param { run, name, .. } if *run == base && name.to_string() == "region"
        ),
        "{error:?}"
    );
    assert_eq!(kit.launcher.questions(&p1()), 2);
}
