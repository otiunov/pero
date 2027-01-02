//! Section 4 of the test cases, finished, still alive, lost: the cases 14 to 17.
//!
//! R is the run `RID` of the fixture, found `running` with an open attempt of `a` whose
//! process is `P1`.

use pero_contracts::state::{RunStatus, StepStatus};

use crate::adopt_kit::{SAFE, p1};
use crate::cancel_kit::Rig;
use crate::own::{assert_busy, found_ends, launched, launches, load, run_written, status_of};
use crate::stage::{self, entries, report};
use crate::support::{ONE, rid_ref};

/// `body` accepted, and R found running with an open attempt of `a` whose process is `P1`.
async fn found_running(body: &str) -> Rig {
    let rig = Rig::accepted(body).await;
    rig.seed(body, RunStatus::Running, &[rig.open_with("a", &p1())])
        .await;
    rig
}

/// Case 14: finished. The result of the open attempt is there: its end is recorded, nothing
/// is launched, and the run ends.
#[tokio::test(flavor = "local")]
async fn case_14_finished_the_result_is_there() {
    let r = rid_ref();
    let rig = found_running(ONE).await;
    rig.res("a", 1, 5, 0);
    let stage = stage::on_rig(&rig, 8).await;

    let recovery = stage.recover().await;
    run_written(&rig.fx, "success", 1).await;

    assert_eq!(
        report(&recovery),
        entries(&[(&r, "Driven as running")]),
        "{recovery:?}"
    );
    assert_eq!(rig.stored("a").await.status, StepStatus::Success);
    assert_eq!(launches(&rig.fx), launched(&[]), "nothing was launched");
    assert_eq!(stage::active(&rig.fx).await, stage::runs(&[]));
    assert!(stage.is_open(), "is_open()");
    assert_eq!(rig.launcher.all_questions(), 0);
}

/// Case 15: still alive. The attempt holds its place under the global limit until its result
/// is there.
#[tokio::test(flavor = "local")]
async fn case_15_still_alive_the_attempt_holds_its_place() {
    let r = rid_ref();
    let rig = found_running(ONE).await;
    rig.launcher.alive(&p1());
    let stage = stage::on_rig(&rig, 8).await;

    stage.recover().await;
    rig.fx.settle().await;

    assert!(stage.is_open(), "is_open() after the settling");
    assert_eq!(stage.limits.steps(), load(8, 1, 0));
    assert_eq!(launches(&rig.fx), launched(&[]), "nothing is launched");
    assert_eq!(rig.stored("a").await.status, StepStatus::Running);
    assert_eq!(status_of(&rig.fx, &r).await, RunStatus::Running);
    assert_eq!(stage::active(&rig.fx).await, stage::runs(&[&r]));

    found_ends(&rig).await;
    run_written(&rig.fx, "success", 1).await;

    assert_eq!(stage::active(&rig.fx).await, stage::runs(&[]));
    assert_eq!(stage.limits.steps(), load(8, 0, 0));
}

/// Case 16: lost, not safe to restart. The run comes to rest in needs attention and keeps
/// the place of its workflow.
#[tokio::test(flavor = "local")]
async fn case_16_lost_the_run_rests_in_needs_attention() {
    let r = rid_ref();
    let rig = found_running(ONE).await;
    rig.launcher.gone(&p1());
    let stage = stage::on_rig(&rig, 8).await;

    stage.recover().await;
    run_written(&rig.fx, "needs_attention", 1).await;

    assert_eq!(status_of(&rig.fx, &r).await, RunStatus::NeedsAttention);
    assert_eq!(rig.stored("a").await.status, StepStatus::Lost);
    assert_eq!(launches(&rig.fx), launched(&[]), "nothing is launched");
    assert!(stage.is_open(), "is_open()");
    assert_busy(
        "reserve beside the run that rests in needs attention",
        &stage.limits,
        1,
    );
    assert_eq!(stage::active(&rig.fx).await, stage::runs(&[&r]));
}

/// Case 17: lost, safe to restart. The step is started again, with a second attempt.
#[tokio::test(flavor = "local")]
async fn case_17_lost_and_safe_to_restart_the_step_is_started_again() {
    let r = rid_ref();
    let rig = found_running(SAFE).await;
    rig.launcher.gone(&p1());
    let stage = stage::on_rig(&rig, 8).await;

    stage.recover().await;
    rig.launched("a").await;

    assert_eq!(status_of(&rig.fx, &r).await, RunStatus::Running);
    assert_eq!(launches(&rig.fx), launched(&[(&r, "a")]));
    let a = rig.stored("a").await;
    assert_eq!(a.attempts.len(), 2, "{a:?}");
}
