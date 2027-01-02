//! Section 3 of the test cases, a run whose adoption failed: the cases 6 to 13.
//!
//! R is the run `RID` of the fixture, R′ the run with that id in the space `other`, which is
//! not configured, N the newer run with the id `SECOND` and O the older run `run_w(6)`.

use pero_contracts::ContentHash;
use pero_contracts::api::RunRef;
use pero_contracts::state::{RunRequest, RunStatus};
use pero_contracts::workflow::OnOverlap;

use crate::adopt_kit::{new_run, p1, remove_file, write_file};
use crate::cancel_kit::{FAILB, Rig, cancel_of, given_up};
use crate::own::{allowed, reserve_w, run_w, second, seed_queued};
use crate::stage::{self, RigStage, entries, other_ref, report};
use crate::support::{HEAD, ONE, at, names, rid_ref, run_state};

/// The start of the cases 6 and 7: `ONE` accepted; R′ in the space `other`, found running,
/// its step `success`; this run found queued; gate(8).
async fn an_unknown_space_beside(queued: &RunRef) -> (Rig, RigStage) {
    let rig = Rig::accepted(ONE).await;
    stage::seed_other(&rig, ONE, &[rig.success("a", 5)], &[]).await;
    seed_queued(&rig, ONE, queued).await;
    let stage = stage::on_rig(&rig, 8).await;
    (rig, stage)
}

/// Case 6: a failed adoption stops nothing: the newer run is adopted and runs, and the run
/// that failed keeps its marker.
#[tokio::test(flavor = "local")]
async fn case_06_a_failed_adoption_stops_nothing_and_keeps_its_marker() {
    let (other, n) = (other_ref(), second());
    let (rig, stage) = an_unknown_space_beside(&n).await;

    let recovery = stage.recover().await;

    assert!(stage.is_open(), "is_open() at the return");
    assert!(stage.is_released(), "is_released() at the return");
    assert_eq!(
        report(&recovery),
        entries(&[
            (&other, "Failed(AdoptError::UnknownSpace)"),
            (&n, "Driven as queued"),
        ]),
        "{recovery:?}"
    );

    rig.launched_in(&n.run_id, "a").await;
    assert_eq!(stage::active(&rig.fx).await, stage::runs(&[&other, &n]));
}

/// Case 7: the same with the good run as the older one.
#[tokio::test(flavor = "local")]
async fn case_07_the_same_with_the_good_run_as_the_older_one() {
    let (other, o) = (other_ref(), run_w(6));
    let (rig, stage) = an_unknown_space_beside(&o).await;

    let recovery = stage.recover().await;

    assert!(stage.is_open(), "is_open() at the return");
    assert_eq!(
        report(&recovery),
        entries(&[
            (&o, "Driven as queued"),
            (&other, "Failed(AdoptError::UnknownSpace)"),
        ]),
        "{recovery:?}"
    );

    rig.launched_in(&o.run_id, "a").await;
    assert_eq!(stage::active(&rig.fx).await, stage::runs(&[&o, &other]));
}

/// The start of the cases 8 and 9 before the file is damaged: `ONE` accepted; R found running
/// with an open attempt that is alive.
async fn found_running_and_alive() -> Rig {
    let rig = Rig::accepted(ONE).await;
    rig.launcher.alive(&p1());
    rig.seed(ONE, RunStatus::Running, &[rig.open_with("a", &p1())])
        .await;
    rig
}

/// Case 8: a run state that does not read: nothing asks about its process, and no limit
/// counts the run.
#[tokio::test(flavor = "local")]
async fn case_08_a_run_state_that_does_not_read() {
    let r = rid_ref();
    let rig = found_running_and_alive().await;
    write_file(&rig.run_json(&r), b"");
    let stage = stage::on_rig(&rig, 8).await;

    let recovery = stage.recover().await;

    assert!(stage.is_open(), "is_open() at the return");
    assert!(stage.is_released(), "is_released() at the return");
    assert_eq!(
        report(&recovery),
        entries(&[(&r, "Failed(AdoptError::Read)")]),
        "{recovery:?}"
    );
    assert_eq!(stage::active(&rig.fx).await, stage::runs(&[&r]));
    assert_eq!(rig.launcher.all_questions(), 0);
    let _free = allowed(
        "reserve with max_runs 1 and Skip beside the run that was not adopted",
        reserve_w(&stage.limits, 1, OnOverlap::Skip),
    );
}

/// Case 9: a run without its context.
#[tokio::test(flavor = "local")]
async fn case_09_a_run_without_its_context() {
    let r = rid_ref();
    let rig = found_running_and_alive().await;
    remove_file(&rig.fx.run_files().context_file);
    let stage = stage::on_rig(&rig, 8).await;

    let recovery = stage.recover().await;

    assert!(stage.is_open(), "is_open() at the return");
    assert_eq!(
        report(&recovery),
        entries(&[(&r, "Failed(AdoptError::NoContext)")]),
        "{recovery:?}"
    );
    assert_eq!(stage::active(&rig.fx).await, stage::runs(&[&r]));
}

/// Case 10: a workflow copy that does not pass the check.
#[tokio::test(flavor = "local")]
async fn case_10_a_workflow_copy_that_does_not_pass_the_check() {
    let r = rid_ref();
    let rig = Rig::accepted(ONE).await;
    let bytes = format!("{HEAD}steps: 7\n").into_bytes();
    let mut new = new_run(ONE);
    new.context.workflow_hash = ContentHash::of(&bytes);
    new.workflow = bytes;
    new.steps = Vec::new();
    rig.seed_with(&new, &[], &[run_state(RunStatus::Running, None)])
        .await;
    let stage = stage::on_rig(&rig, 8).await;

    let recovery = stage.recover().await;

    assert!(stage.is_open(), "is_open() at the return");
    assert_eq!(
        report(&recovery),
        entries(&[(&r, "Failed(AdoptError::Workflow)")]),
        "{recovery:?}"
    );
    assert_eq!(stage::active(&rig.fx).await, stage::runs(&[&r]));
}

/// The start of the cases 11 and 13: `FAILB` accepted; R seeded `running` with the step
/// states of `Rig::unusable()`; gate(8).
async fn step_states_that_cannot_be_taken_up() -> (Rig, RigStage) {
    let rig = Rig::accepted(FAILB).await;
    rig.seed(FAILB, RunStatus::Running, &rig.unusable()).await;
    let stage = stage::on_rig(&rig, 8).await;
    (rig, stage)
}

/// Case 11: step states that cannot be taken up: no process of the run is asked to stop or
/// asked about.
#[tokio::test(flavor = "local")]
async fn case_11_step_states_that_cannot_be_taken_up() {
    let r = rid_ref();
    let (rig, stage) = step_states_that_cannot_be_taken_up().await;

    let recovery = stage.recover().await;

    assert!(stage.is_open(), "is_open() at the return");
    assert_eq!(
        report(&recovery),
        entries(&[(&r, "Failed(AdoptError::StepState)")]),
        "{recovery:?}"
    );
    assert_eq!(stage::active(&rig.fx).await, stage::runs(&[&r]));
    assert_eq!(rig.stop_requests(), names(&[]));
    assert_eq!(rig.launcher.all_questions(), 0);
}

/// Case 12: the state of a finished run that the store refuses to write.
#[tokio::test(flavor = "local")]
async fn case_12_a_finished_run_whose_write_is_refused() {
    let r = rid_ref();
    let rig = Rig::accepted(ONE).await;
    rig.seed(ONE, RunStatus::Running, &[rig.success("a", 5)])
        .await;
    rig.replace_run_json(&run_state(RunStatus::Success, Some(at(9))));
    let stage = stage::on_rig(&rig, 8).await;
    rig.fx.store.fail_write("run success");

    let recovery = stage.recover().await;

    assert!(stage.is_open(), "is_open() at the return");
    assert_eq!(
        report(&recovery),
        entries(&[(&r, "Failed(AdoptError::Write)")]),
        "{recovery:?}"
    );
    assert_eq!(stage::active(&rig.fx).await, stage::runs(&[&r]));
}

/// Case 13: the daemon does nothing about a run whose adoption failed, and a cancel by a
/// user then gives the run up.
#[tokio::test(flavor = "local")]
async fn case_13_the_daemon_does_not_cancel_and_a_cancel_gives_the_run_up() {
    let r = rid_ref();
    let (rig, stage) = step_states_that_cannot_be_taken_up().await;

    stage.recover().await;
    rig.fx.settle().await;

    assert_eq!(rig.fx.count("run cancelled"), 0, "{:?}", rig.fx.names());
    assert_eq!(stage::active(&rig.fx).await, stage::runs(&[&r]));
    assert_eq!(
        rig.fx.stored_run(&r).await.requests,
        Vec::<RunRequest>::new()
    );

    let answer = cancel_of(stage.starter.engine(), &r).await;

    let summary = given_up(answer);
    assert_eq!(summary.status, RunStatus::Cancelled, "{summary:?}");
    assert_eq!(stage::active(&rig.fx).await, stage::runs(&[]));
    assert!(stage.is_open(), "is_open() after the cancel");
}
