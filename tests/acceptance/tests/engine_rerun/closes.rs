//! The cases 52 to 55: the close of a rerun, its hooks and its notifications (specification,
//! 5.7).
//!
//! The engine has the `FileStore` of the fixture as its history. "The entry of `recovered`"
//! and "of `failed`" are the entries of the notification lists of `NOTE`, with the keys that
//! task 202 gives them: `notify_recovered.0` and `notify_failed.0`.

use pero_contracts::state::RunStatus;

use crate::kit::{CHAINH, Kit, NOTE};
use crate::rig::{Base, rerun};
use crate::support::{assert_status, ended};

/// The entry of `recovered`.
const RECOVERED: &str = "notify_recovered.0";
/// The entry of `failed`.
const FAILED: &str = "notify_failed.0";

#[tokio::test(flavor = "local")]
async fn case_52_a_rerun_that_succeeds_right_after_the_failure_reports_the_recovery() {
    let kit = Kit::accepted(NOTE).await;
    let base = Base::new(60, NOTE, RunStatus::Failed)
        .states(vec![kit.failed("a", 1)])
        .seed(&kit)
        .await;
    let engine = kit.engine();

    let run = rerun(&engine, &base, "a").await;
    kit.ends("a", 1, 0).await;
    kit.ends(RECOVERED, 2, 0).await;
    assert_status(ended(run).await, RunStatus::Success);

    kit.fx.settle().await;
    assert_eq!(kit.launches(RECOVERED).len(), 1);
    assert_eq!(kit.launches(FAILED).len(), 0);
}

#[tokio::test(flavor = "local")]
async fn case_53_a_success_of_a_later_run_in_between_and_nothing_is_reported() {
    let kit = Kit::accepted(NOTE).await;
    let base = Base::new(120, NOTE, RunStatus::Failed)
        .states(vec![kit.failed("a", 1)])
        .seed(&kit)
        .await;
    // The earlier run `P(60, success)` of the frozen kit: it was created after the base.
    kit.earlier(NOTE, 60, RunStatus::Success).await;
    let engine = kit.engine();

    let run = rerun(&engine, &base, "a").await;
    kit.ends("a", 1, 0).await;
    assert_status(ended(run).await, RunStatus::Success);

    kit.fx.settle().await;
    // No entry of a notification has a state.
    assert_eq!(kit.stored_opt(RECOVERED).await, None);
    assert_eq!(kit.stored_opt(FAILED).await, None);
}

#[tokio::test(flavor = "local")]
async fn case_54_a_rerun_that_fails_after_a_success_reports_the_failure() {
    let kit = Kit::accepted(NOTE).await;
    let base = Base::new(60, NOTE, RunStatus::Success)
        .states(vec![kit.success("a", 1)])
        .seed(&kit)
        .await;
    let engine = kit.engine();

    let run = rerun(&engine, &base, "a").await;
    kit.ends("a", 1, 1).await;
    kit.ends(FAILED, 2, 0).await;
    assert_status(ended(run).await, RunStatus::Failed);

    kit.fx.settle().await;
    assert_eq!(kit.launches(FAILED).len(), 1);
}

#[tokio::test(flavor = "local")]
async fn case_55_the_hooks_of_a_rerun_get_the_environment_of_the_new_run() {
    let kit = Kit::accepted(CHAINH).await;
    let base = Base::new(60, CHAINH, RunStatus::Failed)
        .states(vec![kit.success("a", 1), kit.failed("b", 1)])
        .seed(&kit)
        .await;
    let engine = kit.engine();

    let run = rerun(&engine, &base, "b").await;
    kit.ends("b", 1, 0).await;
    kit.ends("always.0", 2, 0).await;
    assert_status(ended(run).await, RunStatus::Success);

    let env = kit.launch("always.0").env;
    assert_eq!(
        env.get("PERO_RUN_STATUS").map(String::as_str),
        Some("success")
    );
    assert_eq!(
        env.get("PERO_INPUTS_DIR"),
        Some(&kit.fx.run_files().steps_dir)
    );
    // No entry of `on_failure` has a state.
    assert_eq!(kit.stored_opt("on_failure.0").await, None);
}
