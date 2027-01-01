//! When a notification fires: the cases 18 to 20 and 24 (specification, 5.5 and 5.7).

use pero_contracts::Duration;
use pero_contracts::state::{FailureReason, RunStatus, StepStatus};

use crate::kit::{
    ALL, Bench, NOTE, SPACE_N, assert_look_back, is_entry, later_run, one_attempt, sequence,
    started,
};
use crate::support::{assert_status, at, ended, exited, rid, rid_ref, start};

#[tokio::test(flavor = "local")]
async fn case_18_the_first_failure_notifies_after_the_hooks() {
    let b = Bench::new(ALL).await;

    let run = started(&b.engine(), start()).await;
    b.launched_now("a").await;
    b.end("a", 5, exited(1));
    b.launched_now("on_failure.0").await;
    b.end("on_failure.0", 6, exited(0));
    b.launched_now("always.0").await;
    b.end("always.0", 7, exited(0));
    b.launched_now("notify_failed.0").await;
    b.end("notify_failed.0", 8, exited(0));
    let answer = ended(run).await;

    assert_status(answer, RunStatus::Failed);
    assert_eq!(
        b.after("a failed"),
        sequence(&[
            "*on_failure.0",
            "on_failure.0 success",
            "*always.0",
            "always.0 success",
            "*notify_failed.0",
            "notify_failed.0 success",
            "run failed",
        ])
    );
    let launch = b.launch("notify_failed.0");
    assert_eq!(launch.command, "echo nf");
    assert_eq!(launch.timeout, Some(Duration::from_secs(60)));
    assert_eq!(launch.env, b.henv("notify_failed.0", "failed", "a"));
    assert_eq!(
        one_attempt(&b.stored("notify_failed.0").await).started_at,
        at(7)
    );
    b.assert_never_started("notify_recovered.0").await;
    b.assert_never_started("on_success.0").await;
    assert_eq!(b.fx.stored_run(&rid_ref()).await.ended_at, Some(at(8)));
}

/// A row of case 19: ALL, the recording history, these earlier runs; `a` ends with this
/// code at T0 + 5 s and every entry that is launched ends with code 0. The hook of the
/// verdict and `always.0` are launched in that order whatever the history says, then the
/// notification entries of the row. `queries` is the number of queries, where the row
/// compares it.
async fn a_change_of_state(
    earlier: &[(u64, RunStatus)],
    code: i32,
    notifications: &[&str],
    queries: Option<usize>,
) {
    let b = Bench::new(ALL).await;
    for (s, status) in earlier {
        b.earlier(*s, *status).await;
    }

    let run = started(&b.engine_recording(), start()).await;
    b.launched_now("a").await;
    b.end("a", 5, exited(code));
    let answer = b.run_out(run, &[]).await;
    b.fx.settle().await;

    let (status, hook) = if code == 0 {
        (RunStatus::Success, "on_success.0")
    } else {
        (RunStatus::Failed, "on_failure.0")
    };
    assert_status(answer, status);
    let mut expected = vec![hook, "always.0"];
    expected.extend(notifications);
    assert_eq!(b.launched_entries(), expected);
    let asked = assert_look_back(&b.history, &rid_ref());
    assert!(asked >= 1, "the history was not read");
    if let Some(queries) = queries {
        assert_eq!(asked, queries, "the number of queries");
    }
}

use RunStatus::{Cancelled, Failed, NeedsAttention, Queued, Running, Success};

#[tokio::test(flavor = "local")]
async fn case_19_row_01_the_first_run_fails() {
    a_change_of_state(&[], 1, &["notify_failed.0"], Some(1)).await;
}

#[tokio::test(flavor = "local")]
async fn case_19_row_02_a_failure_after_a_success() {
    a_change_of_state(&[(3600, Success)], 1, &["notify_failed.0"], Some(1)).await;
}

#[tokio::test(flavor = "local")]
async fn case_19_row_03_a_failure_after_a_failure() {
    a_change_of_state(&[(3600, Failed)], 1, &[], Some(1)).await;
}

#[tokio::test(flavor = "local")]
async fn case_19_row_04_a_failure_after_needs_attention() {
    a_change_of_state(&[(3600, NeedsAttention)], 1, &[], Some(1)).await;
}

#[tokio::test(flavor = "local")]
async fn case_19_row_05_a_success_after_a_failure() {
    a_change_of_state(&[(3600, Failed)], 0, &["notify_recovered.0"], Some(1)).await;
}

#[tokio::test(flavor = "local")]
async fn case_19_row_06_a_success_after_needs_attention() {
    a_change_of_state(
        &[(3600, NeedsAttention)],
        0,
        &["notify_recovered.0"],
        Some(1),
    )
    .await;
}

#[tokio::test(flavor = "local")]
async fn case_19_row_07_a_success_after_a_success() {
    a_change_of_state(&[(3600, Success)], 0, &[], Some(1)).await;
}

#[tokio::test(flavor = "local")]
async fn case_19_row_08_the_first_run_succeeds() {
    a_change_of_state(&[], 0, &[], Some(1)).await;
}

#[tokio::test(flavor = "local")]
async fn case_19_row_09_a_failure_after_a_cancelled_run_after_a_failure() {
    a_change_of_state(&[(3600, Cancelled), (7200, Failed)], 1, &[], Some(2)).await;
}

#[tokio::test(flavor = "local")]
async fn case_19_row_10_a_success_after_a_cancelled_run_after_a_failure() {
    a_change_of_state(
        &[(3600, Cancelled), (7200, Failed)],
        0,
        &["notify_recovered.0"],
        Some(2),
    )
    .await;
}

#[tokio::test(flavor = "local")]
async fn case_19_row_11_a_failure_after_a_cancelled_run_after_a_success() {
    a_change_of_state(
        &[(3600, Cancelled), (7200, Success)],
        1,
        &["notify_failed.0"],
        Some(2),
    )
    .await;
}

#[tokio::test(flavor = "local")]
async fn case_19_row_12_a_success_after_a_running_run_after_a_failure() {
    a_change_of_state(
        &[(3600, Running), (7200, Failed)],
        0,
        &["notify_recovered.0"],
        Some(2),
    )
    .await;
}

#[tokio::test(flavor = "local")]
async fn case_19_row_13_a_success_after_a_queued_run_after_a_success() {
    a_change_of_state(&[(3600, Queued), (7200, Success)], 0, &[], Some(2)).await;
}

#[tokio::test(flavor = "local")]
async fn case_19_row_14_a_failure_after_nothing_but_a_cancelled_run() {
    a_change_of_state(&[(3600, Cancelled)], 1, &["notify_failed.0"], None).await;
}

#[tokio::test(flavor = "local")]
async fn case_19_row_15_a_success_after_nothing_but_a_cancelled_run() {
    a_change_of_state(&[(3600, Cancelled)], 0, &[], None).await;
}

#[tokio::test(flavor = "local")]
async fn case_20_fail_fail_succeed_succeed_through_the_engine_alone() {
    let b = Bench::new(NOTE).await;
    let engine = b.engine();
    let mut answers = Vec::new();

    // Four runs, each started when the one before has ended, with the entropy 7.
    for (secs, code) in [(0, 1), (3600, 1), (7200, 0), (10800, 0)] {
        b.fx.clock.set(at(secs));
        let run = started(&engine, start()).await;
        assert_eq!(run.run_ref(), later_run(secs));
        answers.push(b.run_out(run, &[("a", code)]).await);
        b.fx.settle().await;
    }
    assert_eq!(later_run(0), rid_ref());

    let mut answers = answers.into_iter();
    for expected in [Failed, Failed, Success, Success] {
        assert_status(answers.next().expect("four answers"), expected);
    }

    // The launcher was called for exactly two entries.
    let entries: Vec<_> =
        b.fx.launches()
            .into_iter()
            .filter(|launch| is_entry(&launch.step.to_string()))
            .collect();
    let [failed, recovered] = entries.as_slice() else {
        panic!("not two launches of an entry: {:?}", b.launched());
    };
    assert_eq!(failed.run_id, rid());
    assert_eq!(failed.step.to_string(), "notify_failed.0");
    assert_eq!(failed.command, "echo nf");
    assert_eq!(recovered.run_id, later_run(7200).run_id);
    assert_eq!(recovered.step.to_string(), "notify_recovered.0");
    assert_eq!(recovered.command, "echo nr");
    assert_eq!(
        recovered.env.get("PERO_RUN_STATUS").map(String::as_str),
        Some("success")
    );

    assert_eq!(b.stored_entries(&rid_ref()).await, ["notify_failed.0"]);
    assert_eq!(
        b.stored_entries(&later_run(3600)).await,
        Vec::<String>::new()
    );
    assert_eq!(
        b.stored_entries(&later_run(7200)).await,
        ["notify_recovered.0"]
    );
    assert_eq!(
        b.stored_entries(&later_run(10800)).await,
        Vec::<String>::new()
    );
    assert_eq!(b.fx.active().await, vec![]);
}

#[tokio::test(flavor = "local")]
async fn case_24_a_notification_command_that_fails() {
    let b = Bench::with_space_file(SPACE_N, NOTE).await;
    let engine = b.engine();

    let run = started(&engine, start()).await;
    let first = b.run_out(run, &[("a", 1), ("notify_failed.0", 7)]).await;

    assert_status(first, Failed);
    assert_eq!(b.launched_entries(), ["notify_failed.0", "notify_failed.1"]);
    let failed = b.stored("notify_failed.0").await;
    assert_eq!(failed.status, StepStatus::Failed);
    assert_eq!(one_attempt(&failed).exit_code, Some(7));
    assert_eq!(one_attempt(&failed).reason, Some(FailureReason::ExitCode));
    let next = b.stored("notify_failed.1").await;
    assert_eq!(next.status, StepStatus::Success);
    assert!(
        b.fx.index("notify_failed.0 failed") < b.fx.index("notify_failed.1 waiting"),
        "{:?}",
        b.fx.names()
    );

    // The next failure is silenced, although the command of the run before failed.
    b.fx.clock.set(at(3600));
    let run = started(&engine, start()).await;
    assert_eq!(run.run_ref(), later_run(3600));
    let second = b.run_out(run, &[("a", 1)]).await;
    b.fx.settle().await;

    assert_status(second, Failed);
    assert_eq!(
        b.launched(),
        ["a", "notify_failed.0", "notify_failed.1", "a"]
    );
    assert_eq!(
        b.stored_entries(&later_run(3600)).await,
        Vec::<String>::new()
    );
}
