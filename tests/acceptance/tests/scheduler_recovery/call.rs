//! Section 2 of the test cases, the call and its answers: the cases 1 to 5 and 46.
//!
//! R is the run `RID` of the fixture and N the newer run with the id `SECOND`. The cases 3, 4
//! and 46 stand on the bench of `scheduler_schedule`, whose store counts its calls, can fail a
//! call and can add an address to the list of the active runs.

use pero_contracts::Timestamp;
use pero_contracts::state::RunStatus;
use pero_scheduler::RecoverError;

use crate::adopt_kit::p1;
use crate::bench::{Bench, H, ts};
use crate::cancel_kit::Rig;
use crate::own::{found_ends, new_run_as, run, run_written, second, status_of};
use crate::stage::{self, entries, report};
use crate::support::{ONE, at, names, rid_ref, run_state};

/// Case 1: a recovery without a marker releases the gate and the schedule.
#[tokio::test(flavor = "local")]
async fn case_01_no_marker_the_gate_and_the_schedule_are_released() {
    let rig = Rig::accepted(ONE).await;
    let stage = stage::on_rig(&rig, 8).await;
    assert!(!stage.is_open(), "is_open() before the recovery");
    assert!(!stage.is_released(), "is_released() before the recovery");

    let recovery = stage.recover().await;

    assert!(stage.is_open(), "is_open() at the return");
    assert!(stage.is_released(), "is_released() at the return");
    assert_eq!(report(&recovery), entries(&[]), "{recovery:?}");
    assert_eq!(
        stage.events_since(&rig.fx),
        names(&[]),
        "the recovery recorded no event"
    );
}

/// Case 2: a finished run with its marker and a marker without a run, the older id first.
#[tokio::test(flavor = "local")]
async fn case_02_a_finished_run_and_a_marker_without_a_run() {
    let (r, n) = (rid_ref(), second());
    let rig = Rig::accepted(ONE).await;
    rig.seed(ONE, RunStatus::Running, &[rig.success("a", 5)])
        .await;
    rig.replace_run_json(&run_state(RunStatus::Success, Some(at(9))));
    stage::seed_marker(&rig, &new_run_as(ONE, &n)).await;
    let stage = stage::on_rig(&rig, 8).await;

    let recovery = stage.recover().await;

    assert!(stage.is_open(), "is_open() at the return");
    assert_eq!(
        report(&recovery),
        entries(&[(&r, "Finished(success)"), (&n, "Leftover")]),
        "{recovery:?}"
    );
    assert_eq!(stage::active(&rig.fx).await, stage::runs(&[]));
    assert_eq!(stage.events_since(&rig.fx), names(&["run success"]));
}

/// The clock of the cases on the bench: half an hour before T0.
fn half_past_two() -> Timestamp {
    ts("2026-12-25T02:30:00.000Z")
}

/// The bench of case 3: the clock at 02:30, and the hourly workflow `h` of `team` accepted.
async fn bench_with_h() -> Bench {
    let bench = Bench::new(half_past_two());
    bench.accept("team", "h", H).await;
    bench
}

/// Case 3: the recovery lists the active runs once, and an address without a marker is
/// reported as not active.
#[tokio::test(flavor = "local")]
async fn case_03_the_list_is_read_once_and_an_address_without_a_marker_is_not_active() {
    let bench = bench_with_h().await;
    let address = run("team", "h", 5);
    bench.fs.add_active(address.clone());
    let stage = stage::on_bench(&bench, 8).await;
    assert_eq!(
        bench.fs.count_of("active_runs"),
        1,
        "active_runs before the recovery"
    );

    let recovery = stage.recover().await;

    assert_eq!(
        bench.fs.count_of("active_runs"),
        2,
        "the recovery listed once"
    );
    assert_eq!(bench.fs.count_of("take_run"), 1);
    assert_eq!(
        report(&recovery),
        entries(&[(&address, "NotActive")]),
        "{recovery:?}"
    );
    assert!(stage.is_open(), "is_open()");
    assert!(stage.is_released(), "is_released()");
}

/// Case 4: a list that cannot be read releases nothing, and a later call starts from the
/// beginning.
#[tokio::test(flavor = "local")]
async fn case_04_a_list_that_cannot_be_read_releases_nothing() {
    let bench = bench_with_h().await;
    let stage = stage::on_bench(&bench, 8).await;
    bench.fs.fail("active_runs");

    let first = stage.try_recover().await;

    assert!(
        matches!(first, Err(RecoverError::ActiveRuns(_))),
        "{first:?}"
    );
    assert!(!stage.is_open(), "is_open() after the error");
    assert!(!stage.is_released(), "is_released() after the error");
    assert_eq!(bench.fs.count_of("take_run"), 0);

    bench.fs.lift("active_runs");
    let second = stage.recover().await;

    assert_eq!(report(&second), entries(&[]), "{second:?}");
    assert!(stage.is_open(), "is_open() after the second call");
    assert!(stage.is_released(), "is_released() after the second call");
}

/// Case 5: a second call reports a run that the engine holds as `Held` and does not disturb
/// it.
#[tokio::test(flavor = "local")]
async fn case_05_a_second_call_reports_a_held_run_and_does_not_disturb_it() {
    let r = rid_ref();
    let rig = Rig::accepted(ONE).await;
    rig.launcher.alive(&p1());
    rig.seed(ONE, RunStatus::Running, &[rig.open_with("a", &p1())])
        .await;
    let stage = stage::on_rig(&rig, 8).await;
    stage.recover().await;
    rig.fx.settle().await;

    let second = stage.recover().await;

    assert_eq!(
        report(&second),
        entries(&[(&r, "Failed(AdoptError::Held)")]),
        "{second:?}"
    );
    assert!(stage.is_open(), "is_open() after the second call");

    found_ends(&rig).await;
    run_written(&rig.fx, "success", 1).await;
    assert_eq!(status_of(&rig.fx, &r).await, RunStatus::Success);
}

/// Case 46: for one run id the addresses are adopted by the space and then by the workflow.
#[tokio::test(flavor = "local")]
async fn case_46_one_run_id_is_ordered_by_the_space_and_then_the_workflow() {
    let bench = bench_with_h().await;
    let (team_h, alpha_z, team_b) = (
        run("team", "h", 5),
        run("alpha", "z", 5),
        run("team", "b", 5),
    );
    for address in [&team_h, &alpha_z, &team_b] {
        bench.fs.add_active(address.clone());
    }
    let stage = stage::on_bench(&bench, 8).await;

    let recovery = stage.recover().await;

    assert_eq!(
        report(&recovery),
        entries(&[
            (&alpha_z, "NotActive"),
            (&team_b, "NotActive"),
            (&team_h, "NotActive"),
        ]),
        "{recovery:?}"
    );
    assert_eq!(bench.fs.count_of("take_run"), 3);
    assert!(stage.is_open(), "is_open()");
    assert!(stage.is_released(), "is_released()");
}
