//! The cases 49 to 51, 63 and 64: a rerun that is taken up after a restart (specification,
//! 5.6, and LK1 and LK2 for a run task that did not create its run).
//!
//! The run `RID` is seeded as an earlier daemon left it, through `Kit::seed_with`: the
//! documents that `create_run` was given for the rerun of `B(60)`, with the `reused` states
//! among them, and then the run state of the case.

use pero_contracts::state::{RunStatus, StepState};

use crate::kit::Kit;
use crate::rig::{
    Base, assert_link, base_id, base_of_case_1, link_text, make_link, nothing_at, out, out_new,
    rerun_on_disk, reused,
};
use crate::support::{CHAIN, assert_status, ended, run_state, waiting};

/// The step states of case 1 as `create_run` was given them: `a` reused from `B(60)`, `b`
/// and `c` waiting.
fn steps_of_case_1() -> Vec<StepState> {
    vec![reused("a", &base_id(60)), waiting("b"), waiting("c")]
}

/// The base of the cases 63 and 64: `B(60)` of `CHAIN`, `failed`, with `a: success`,
/// `b: success` and `c: failed`.
fn base_with_two_results(kit: &Kit) -> Base {
    Base::new(60, CHAIN, RunStatus::Failed).states(vec![
        kit.success("a", 1),
        kit.success("b", 1),
        kit.failed("c", 1),
    ])
}

/// The step states of the rerun of that base from `c`: `a` and `b` reused from `B(60)`, `c`
/// waiting.
fn steps_with_two_reused() -> Vec<StepState> {
    vec![
        reused("a", &base_id(60)),
        reused("b", &base_id(60)),
        waiting("c"),
    ]
}

#[tokio::test(flavor = "local")]
async fn case_49_a_queued_rerun_without_a_link_is_adopted_and_gets_it() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_of_case_1(&kit).seed(&kit).await;
    // The run `RID` as case 1 left it on disk: `queued`, without a link.
    kit.seed_with(&rerun_on_disk(CHAIN, "b", steps_of_case_1()), &[], &[])
        .await;
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    // RS1: `adopt` makes no link.
    assert!(nothing_at(&out_new(&kit, "a")));

    kit.launched("b").await;
    assert_eq!(kit.fx.count("run running"), 1);
    assert_link(&kit, "a", &base);

    kit.ends("b", 101, 0).await;
    kit.ends("c", 102, 0).await;
    assert_status(ended(run).await, RunStatus::Success);
}

#[tokio::test(flavor = "local")]
async fn case_50_a_link_of_an_earlier_take_up_stays() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_of_case_1(&kit).seed(&kit).await;
    kit.seed_with(
        &rerun_on_disk(CHAIN, "b", steps_of_case_1()),
        &[],
        &[run_state(RunStatus::Running, None)],
    )
    .await;
    // The test has made the link of case 40 itself.
    let target = out(&kit, &base, "a");
    make_link(&target, &out_new(&kit, "a"));
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    kit.launched("b").await;
    assert_eq!(link_text(&out_new(&kit, "a")), target);

    kit.ends("b", 101, 0).await;
    kit.ends("c", 102, 0).await;
    assert_status(ended(run).await, RunStatus::Success);

    assert_eq!(kit.launches("b").len(), 1);
    assert_eq!(link_text(&out_new(&kit, "a")), target);
    kit.fx.settle().await;
    assert_eq!(kit.fx.count("run running"), 0);
}

#[tokio::test(flavor = "local")]
async fn case_51_a_rerun_that_needs_attention_gets_its_link_at_the_take_up() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_of_case_1(&kit).seed(&kit).await;
    // `a: reused(B(60))`, `b: lost`, `c: waiting`, without a link.
    kit.seed_with(
        &rerun_on_disk(CHAIN, "b", steps_of_case_1()),
        &[kit.lost("b", 5)],
        &[run_state(RunStatus::NeedsAttention, None)],
    )
    .await;
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    assert_status(ended(run).await, RunStatus::NeedsAttention);

    kit.fx.settle().await;
    assert_eq!(kit.fx.launched_steps(), Vec::<String>::new());
    assert_link(&kit, "a", &base);
}

#[tokio::test(flavor = "local")]
async fn case_63_one_link_of_two_was_made_before_the_daemon_died() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_with_two_results(&kit).seed(&kit).await;
    kit.seed_with(
        &rerun_on_disk(CHAIN, "c", steps_with_two_reused()),
        &[],
        &[run_state(RunStatus::Running, None)],
    )
    .await;
    // The link of `a` is there, and none for `b`.
    let target = out(&kit, &base, "a");
    make_link(&target, &out_new(&kit, "a"));
    assert!(nothing_at(&out_new(&kit, "b")));
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    kit.launched("c").await;
    // The link of `a` is the one that the test made, and the missing one was made.
    assert_eq!(link_text(&out_new(&kit, "a")), target);
    assert_link(&kit, "b", &base);

    kit.ends("c", 101, 0).await;
    assert_status(ended(run).await, RunStatus::Success);
}

#[tokio::test(flavor = "local")]
async fn case_64_a_reused_state_that_is_no_step_of_the_workflow_gets_no_link() {
    let kit = Kit::accepted(CHAIN).await;
    let base = base_with_two_results(&kit).seed(&kit).await;
    // One more step state: the key `zz`, the status `reused`, `reused_from` `B(60)`.
    let zz = reused("zz", &base_id(60));
    let mut steps = steps_with_two_reused();
    steps.push(zz.clone());
    kit.seed_with(
        &rerun_on_disk(CHAIN, "c", steps),
        &[],
        &[run_state(RunStatus::Running, None)],
    )
    .await;
    let engine = kit.engine();

    let run = kit.driven_at(&engine, 100).await;
    kit.ends("c", 101, 0).await;
    assert_status(ended(run).await, RunStatus::Success);

    kit.fx.settle().await;
    assert_link(&kit, "a", &base);
    assert_link(&kit, "b", &base);
    // A state whose key is no step of the workflow gets no link and is not written.
    assert!(nothing_at(&out_new(&kit, "zz")));
    assert_eq!(kit.stored("zz").await, zz);
    assert_eq!(kit.writes("zz"), Vec::<StepState>::new());
}
