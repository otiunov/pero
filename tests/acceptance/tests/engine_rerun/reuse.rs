//! The cases 26 to 35: which steps are reused (specification, 5.3).

use pero_contracts::state::{RunStatus, StepStatus, Trigger};
use pero_state::RunStore;

use crate::kit::Kit;
use crate::rig::{
    Base, assert_link, assert_steps, base, base_id, base_of_case_4, make_link, not_run, nothing_at,
    out, rerun, reused,
};
use crate::support::{CHAIN, DIAMOND, FORK, JOIN, step_id, step_state};

#[tokio::test(flavor = "local")]
async fn case_26_a_failed_step_beside_the_chosen_one_runs_again() {
    let kit = Kit::accepted(JOIN).await;
    let base = Base::new(60, JOIN, RunStatus::Failed)
        .states(vec![
            kit.failed("a", 1),
            kit.failed("b", 1),
            not_run("c", "a"),
        ])
        .seed(&kit)
        .await;
    let engine = kit.engine();

    rerun(&engine, &base, "a").await;

    // `b` runs again although it is neither the chosen step nor behind it.
    assert_steps(&kit, &[("a", None), ("b", None), ("c", None)]).await;
}

#[tokio::test(flavor = "local")]
async fn case_27_a_step_beside_the_chosen_one_is_reused() {
    let kit = Kit::accepted(FORK).await;
    let base = Base::new(60, FORK, RunStatus::Failed)
        .states(vec![
            kit.success("a", 1),
            kit.failed("b", 1),
            not_run("c", "b"),
        ])
        .seed(&kit)
        .await;
    let engine = kit.engine();

    rerun(&engine, &base, "b").await;

    assert_steps(&kit, &[("a", Some(60)), ("b", None), ("c", None)]).await;
}

#[tokio::test(flavor = "local")]
async fn case_28_a_diamond_from_its_failed_side() {
    let kit = Kit::accepted(DIAMOND).await;
    let base = Base::new(60, DIAMOND, RunStatus::Failed)
        .states(vec![
            kit.success("a", 1),
            kit.success("b", 1),
            kit.failed("c", 1),
            not_run("d", "c"),
        ])
        .seed(&kit)
        .await;
    let engine = kit.engine();

    rerun(&engine, &base, "c").await;

    assert_steps(
        &kit,
        &[("a", Some(60)), ("b", Some(60)), ("c", None), ("d", None)],
    )
    .await;
}

#[tokio::test(flavor = "local")]
async fn case_29_a_failed_step_before_the_chosen_one_runs_again() {
    let kit = Kit::accepted(CHAIN).await;
    let base = Base::new(60, CHAIN, RunStatus::Failed)
        .states(vec![
            kit.failed("a", 1),
            not_run("b", "a"),
            not_run("c", "a"),
        ])
        .seed(&kit)
        .await;
    let engine = kit.engine();

    let run = rerun(&engine, &base, "c").await;

    assert_steps(&kit, &[("a", None), ("b", None), ("c", None)]).await;
    // NR3: the trigger names the step of the call, which here is not the first step that
    // runs again.
    assert_eq!(
        kit.fx.stored_context(&run.run_ref()).await.trigger,
        Trigger::Rerun {
            based_on: base_id(60),
            from_step: step_id("c"),
        }
    );
}

#[tokio::test(flavor = "local")]
async fn case_30_a_lost_step_and_a_reused_state_without_an_origin_run_again() {
    let kit = Kit::accepted(FORK).await;
    let base = Base::new(60, FORK, RunStatus::Failed)
        .states(vec![
            kit.lost("a", 1),
            // The status `reused` and no `reused_from`.
            step_state("b", StepStatus::Reused),
        ])
        .seed(&kit)
        .await;
    let engine = kit.engine();

    rerun(&engine, &base, "c").await;

    assert_steps(&kit, &[("a", None), ("b", None), ("c", None)]).await;
}

#[tokio::test(flavor = "local")]
async fn case_31_an_output_folder_that_is_gone_is_no_result() {
    let kit = Kit::accepted(CHAIN).await;
    // The folder `OUT(B, a)` is not created.
    let base = base_of_case_4(&kit).without_output("a").seed(&kit).await;
    let engine = kit.engine();

    rerun(&engine, &base, "c").await;

    // `a` runs again, and `b`, which needs it, with it.
    assert_steps(&kit, &[("a", None), ("b", None), ("c", None)]).await;
}

#[tokio::test(flavor = "local")]
async fn case_31_a_symbolic_link_at_the_place_of_the_output_is_no_result() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_of_case_4(&kit).without_output("a").seed(&kit).await;
    // A symbolic link to an existing folder stands at `OUT(B, a)`.
    let elsewhere = kit.fx.folder("elsewhere");
    make_link(&elsewhere, &out(&kit, &base, "a"));
    let engine = kit.engine();

    rerun(&engine, &base, "c").await;

    assert_steps(&kit, &[("a", None), ("b", None), ("c", None)]).await;
}

/// `B(60)` of the cases 32 and 33: `CHAIN`, `failed`, with `a: reused(B(120))`,
/// `b: success` and `c: failed`, and the run attempt 2.
fn a_rerun_as_the_base(kit: &Kit) -> Base {
    Base::new(60, CHAIN, RunStatus::Failed)
        .states(vec![
            reused("a", &base_id(120)),
            kit.success("b", 1),
            kit.failed("c", 1),
        ])
        .context(|context| context.run_attempt = 2)
}

#[tokio::test(flavor = "local")]
async fn case_32_a_rerun_of_a_rerun_names_the_run_that_holds_the_output() {
    let kit = Kit::accepted(CHAIN).await;
    let first = Base::new(120, CHAIN, RunStatus::Failed)
        .states(vec![
            kit.success("a", 1),
            kit.failed("b", 1),
            not_run("c", "b"),
        ])
        .seed(&kit)
        .await;
    let second = a_rerun_as_the_base(&kit).seed(&kit).await;
    let engine = kit.engine();

    let run = rerun(&engine, &second, "c").await;

    assert_steps(&kit, &[("a", Some(120)), ("b", Some(60)), ("c", None)]).await;
    assert_eq!(kit.fx.stored_context(&run.run_ref()).await.run_attempt, 3);

    kit.launched("c").await;
    assert_link(&kit, "a", &first);
    assert_link(&kit, "b", &second);
}

#[tokio::test(flavor = "local")]
async fn case_33_an_origin_that_is_gone_makes_the_step_run_again() {
    let kit = Kit::accepted(CHAIN).await;
    // Nothing is seeded as `B(120)`.
    assert!(nothing_at(&kit.fx.store.run_files(&base(120)).dir));
    let second = a_rerun_as_the_base(&kit).seed(&kit).await;
    let engine = kit.engine();

    rerun(&engine, &second, "c").await;

    // `a` has no usable result, and `b` needs `a`.
    assert_steps(&kit, &[("a", None), ("b", None), ("c", None)]).await;
}

#[tokio::test(flavor = "local")]
async fn case_34_the_steps_and_the_needs_are_those_of_the_current_version() {
    let kit = Kit::accepted(CHAIN).await;
    // The base has the version 1 in its context.
    let base = base_of_case_4(&kit).seed(&kit).await;
    kit.fx.accept(DIAMOND, None).await;
    let engine = kit.engine();

    let run = rerun(&engine, &base, "b").await;

    // `c` has no needs in version 2, and the base has no state of `d`.
    assert_steps(
        &kit,
        &[("a", Some(60)), ("b", None), ("c", Some(60)), ("d", None)],
    )
    .await;
    assert_eq!(
        kit.fx.stored_context(&run.run_ref()).await.workflow_version,
        2
    );
}

#[tokio::test(flavor = "local")]
async fn case_35_a_state_of_a_step_that_the_current_version_dropped() {
    let kit = Kit::accepted(DIAMOND).await;
    let base = Base::new(60, DIAMOND, RunStatus::Success)
        .states(vec![
            kit.success("a", 1),
            kit.success("b", 1),
            kit.success("c", 1),
            kit.success("d", 1),
        ])
        .seed(&kit)
        .await;
    kit.fx.accept(CHAIN, None).await;
    let engine = kit.engine();

    rerun(&engine, &base, "c").await;

    // The new run has no state of `d`.
    assert_steps(&kit, &[("a", Some(60)), ("b", Some(60)), ("c", None)]).await;
    assert_eq!(kit.stored_opt("d").await, None);
}
