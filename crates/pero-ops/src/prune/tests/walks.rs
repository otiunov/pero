//! The walks over a scripted store: cases 73 to 82, 86, 87, 89 and 115.

use std::cell::RefCell;
use std::io::{self, Write};
use std::rc::Rc;

use pero_contracts::api::RunRef;
use pero_contracts::state::RunStatus;
use pero_contracts::{Duration, Timestamp};
use pero_platform::Platform;
use pero_state::{
    ForeignEntries, ListRunsError, LogsRemoval, OLD_RUNS_MAX, OldRuns, PruneError, RunRemoval,
    RunStanding, StorageError, Sweep, TreeSize,
};

use super::script::{
    Call, DAY, Script, clean, clean_with, context, finished, lines_of, logs_removed, now, page,
    ready, refused, removed, rules, run, text_of, weight,
};
use crate::prune::cleanup::cleanup;
use crate::{CleanupError, DaemonLog, FailureError, KeptCounts, PruneSettings, StopError};

/// The first listing of a walk: from the oldest, with the largest limit.
fn first_listing() -> Call {
    Call::OldRuns {
        after: None,
        limit: OLD_RUNS_MAX,
    }
}

fn inspect() -> StorageError {
    StorageError::Inspect {
        path: "/script/run.json".to_owned(),
        source: refused(),
    }
}

fn remove_folder() -> PruneError {
    PruneError::RemoveFolder {
        path: "/script/parked".to_owned(),
        source: refused(),
    }
}

fn not_a_folder() -> PruneError {
    PruneError::NotAFolder {
        path: "/script/runs".to_owned(),
    }
}

/// Fails the test unless the cleanup stopped; gives the cause.
fn stopped(result: &Result<crate::PruneReport, CleanupError>) -> &StopError {
    match result {
        Err(CleanupError::Stopped { source, .. }) => source,
        other => panic!("the cleanup did not stop: {other:?}"),
    }
}

/// Fails the test unless the last two lines are `stopped: …` and `freed: … bytes`.
fn assert_stop_lines(lines: &[String]) {
    let count = lines.len();
    assert!(count >= 2, "{lines:#?}");
    assert!(lines[count - 2].starts_with("stopped: "), "{lines:#?}");
    assert!(
        lines[count - 1].starts_with("freed: ") && lines[count - 1].ends_with(" bytes"),
        "{lines:#?}"
    );
}

// Case 73: the order of the calls, for every combination of the rules.
#[test]
fn case_73_the_calls_of_a_cleanup_in_their_order() {
    // Two runs under `keep_runs`, the third under `keep_logs` alone.
    let (a, b, c) = (run(100, 0), run(95, 0), run(40, 0));
    let all = [a.clone(), b.clone(), c.clone()];
    let time_pass = [
        Call::Sweep(now()),
        first_listing(),
        Call::Standing(a.clone()),
        Call::RemoveRun(a.clone(), now()),
        Call::Standing(b.clone()),
        Call::RemoveRun(b.clone(), now()),
        Call::Standing(c.clone()),
        Call::RemoveLogs(c.clone()),
    ];

    // All three rules.
    let script = Script::new()
        .page(page(&all, false))
        .standing(finished(&a))
        .removal(removed(3_000))
        .standing(finished(&b))
        .removal(removed(3_000))
        .standing(finished(&c))
        .logs(logs_removed(500))
        .page(page(std::slice::from_ref(&c), false))
        .size(Ok(weight(10_000)))
        .removal(removed(3_000));
    let outcome = clean(&script, &rules(Some(30), Some(90), Some(1)));
    let mut expected = time_pass.to_vec();
    expected.extend([
        first_listing(),
        Call::Size,
        Call::RemoveRun(c.clone(), now()),
    ]);
    assert_eq!(outcome.calls, expected);
    script.assert_used_up();
    let report = outcome.report();
    let by_age = report.by_age.unwrap();
    assert_eq!((by_age.visited, by_age.runs, by_age.logs), (3, 2, 1));
    assert_eq!(by_age.freed_runs.on_disk, 6_000);
    assert_eq!(by_age.freed_logs.on_disk, 500);
    let by_size = report.by_size.unwrap();
    assert_eq!(
        (by_size.visited, by_size.runs, by_size.after),
        (1, 1, 7_000)
    );
    assert!(!by_size.met && !by_size.yielded);
    assert_eq!(report.freed().on_disk, 9_500);
    assert_eq!(report.freed().entries, 4);
    assert_eq!(report.freed_bytes(), 9_500);
    assert_eq!(
        outcome.lines,
        [
            format!(
                "cleanup of {} at 2027-03-20T03:00:00.000Z",
                rules(None, None, None).data_root
            ),
            "rules: keep_logs=30d keep_runs=90d max_size_bytes=1".to_owned(),
            "swept: parked=0 temporary=0 freed=0 failed=0".to_owned(),
            "by age: visited=3 runs=2 logs=1 freed=6500 active=0 unfinished=0 blocked=0 unusable=0"
                .to_owned(),
            "by size: limit=1 before=10000 visited=1 runs=1 freed=3000 after=7000 met=no active=0 \
             unfinished=0 blocked=0 unusable=0"
                .to_owned(),
            "freed: 9500 bytes".to_owned(),
        ]
    );
    assert!(matches!(
        &outcome.result,
        Err(error @ CleanupError::Incomplete { .. })
            if error.to_string() == "the cleanup is not complete: the size rule is not met"
    ));

    // The time rules alone: no measurement.
    let script = Script::new()
        .page(page(&all, false))
        .standing(finished(&a))
        .removal(removed(3_000))
        .standing(finished(&b))
        .removal(removed(3_000))
        .standing(finished(&c))
        .logs(logs_removed(500));
    let outcome = clean(&script, &rules(Some(30), Some(90), None));
    assert_eq!(outcome.calls, time_pass);
    assert!(outcome.result.is_ok());
    assert!(outcome.report().by_size.is_none());

    // The size rule alone: no run is examined.
    let script = Script::new()
        .page(page(&all, false))
        .size(Ok(weight(10_000)))
        .removal(removed(3_000))
        .removal(removed(3_000))
        .removal(removed(3_000));
    let outcome = clean(&script, &rules(None, None, Some(1)));
    assert_eq!(
        outcome.calls,
        [
            Call::Sweep(now()),
            first_listing(),
            Call::Size,
            Call::RemoveRun(a.clone(), now()),
            Call::RemoveRun(b.clone(), now()),
            Call::RemoveRun(c.clone(), now()),
        ]
    );
    assert!(outcome.report().by_age.is_none());

    // No rule: the sweep is the only call.
    let script = Script::new();
    let outcome = clean(&script, &rules(None, None, None));
    assert_eq!(outcome.calls, [Call::Sweep(now())]);
    let report = outcome.result.unwrap();
    assert!(report.by_age.is_none() && report.by_size.is_none());
    assert_eq!(report.daemon_log, DaemonLog::NotKept);
}

// Case 74 (a): the sweep fails.
#[test]
fn case_74_a_a_sweep_that_fails_stops_the_cleanup() {
    let script = Script::new().sweep(Err(PruneError::Storage(inspect())));
    let outcome = clean(&script, &rules(Some(30), Some(90), Some(1)));
    assert!(matches!(
        stopped(&outcome.result),
        StopError::Store(PruneError::Storage(StorageError::Inspect { .. }))
    ));
    assert_eq!(outcome.calls, [Call::Sweep(now())]);
    let report = outcome.report();
    assert!(report.by_age.is_none() && report.by_size.is_none());
    assert_eq!(outcome.lines.len(), 4, "{:#?}", outcome.lines);
    assert_stop_lines(&outcome.lines);
    assert!(outcome.lines[2].starts_with("stopped: cannot look at the file /script/run.json: "));
    assert_eq!(outcome.count("swept:"), 0);
}

// Case 74 (b): the second listing of the time rules fails.
#[test]
fn case_74_b_a_listing_of_the_time_rules_that_fails_stops_the_cleanup() {
    let (a, b) = (run(100, 0), run(95, 0));
    let script = Script::new()
        .page(page(&[a.clone(), b.clone()], true))
        .standing(finished(&a))
        .removal(removed(3_000))
        .standing(finished(&b))
        .removal(removed(3_000))
        .page(Err(ListRunsError::NotAFolder {
            path: "/script/runs".to_owned(),
        }));
    let outcome = clean(&script, &rules(Some(30), Some(90), Some(1)));
    assert!(matches!(
        stopped(&outcome.result),
        StopError::List(ListRunsError::NotAFolder { .. })
    ));
    assert_eq!(
        outcome.calls.last(),
        Some(&Call::OldRuns {
            after: Some(b.clone()),
            limit: OLD_RUNS_MAX
        })
    );
    let report = outcome.report();
    let by_age = report.by_age.unwrap();
    assert_eq!((by_age.visited, by_age.runs), (2, 2));
    assert_eq!(by_age.freed_runs.on_disk, 6_000);
    assert!(report.by_size.is_none());
    assert_stop_lines(&outcome.lines);
    assert_eq!(outcome.count("by age:"), 0);
    assert_eq!(outcome.lines.last().unwrap(), "freed: 6000 bytes");
    assert_eq!(
        outcome.lines[outcome.lines.len() - 2],
        "stopped: the entry /script/runs is not a folder"
    );
}

// Case 74 (c): the measurement fails.
#[test]
fn case_74_c_a_measurement_that_fails_stops_the_cleanup() {
    let a = run(100, 0);
    let script = Script::new()
        .page(page(std::slice::from_ref(&a), false))
        .standing(finished(&a))
        .removal(removed(3_000))
        .page(page(&[], false))
        .size(Err(not_a_folder()));
    let outcome = clean(&script, &rules(Some(30), Some(90), Some(1)));
    assert!(matches!(
        stopped(&outcome.result),
        StopError::Store(PruneError::NotAFolder { .. })
    ));
    assert_eq!(outcome.calls.last(), Some(&Call::Size));
    let report = outcome.report();
    assert_eq!(report.by_age.unwrap().runs, 1);
    assert!(report.by_size.is_none());
    assert_stop_lines(&outcome.lines);
    assert_eq!(outcome.count("by age:"), 1);
    assert_eq!(outcome.count("by size:"), 0);
}

// Case 74 (d): the store refuses the user at a removal.
#[test]
fn case_74_d_a_removal_that_refuses_the_user_stops_the_cleanup() {
    let (a, b, c) = (run(100, 0), run(95, 0), run(94, 0));
    let script = Script::new()
        .page(page(&[a.clone(), b.clone(), c], false))
        .standing(finished(&a))
        .removal(removed(3_000))
        .standing(finished(&b))
        .removal(Err(PruneError::NotOwner {
            path: "/script".to_owned(),
            owner: 0,
            user: 501,
        }));
    let outcome = clean(&script, &rules(None, Some(90), Some(1)));
    assert!(matches!(
        stopped(&outcome.result),
        StopError::Store(PruneError::NotOwner { .. })
    ));
    assert_eq!(outcome.calls.last(), Some(&Call::RemoveRun(b, now())));
    let report = outcome.report();
    assert_eq!(report.failed, 0);
    assert!(report.failures.is_empty());
    assert_eq!(report.by_age.unwrap().runs, 1);
    assert_stop_lines(&outcome.lines);
    assert_eq!(outcome.count("by age:"), 0);
    assert_eq!(outcome.count("failure:"), 0);

    // The same answer in the size pass.
    let script = Script::new()
        .page(page(std::slice::from_ref(&a), true))
        .size(Ok(weight(10_000)))
        .removal(Err(PruneError::NotOwner {
            path: "/script".to_owned(),
            owner: 0,
            user: 501,
        }));
    let outcome = clean(&script, &rules(None, None, Some(1)));
    assert!(matches!(
        stopped(&outcome.result),
        StopError::Store(PruneError::NotOwner { .. })
    ));
    assert_eq!(outcome.calls.last(), Some(&Call::RemoveRun(a, now())));
    let by_size = outcome.report().by_size.unwrap();
    assert_eq!(
        (by_size.visited, by_size.runs, by_size.after),
        (1, 0, 10_000)
    );
    assert!(!by_size.met);
    assert_eq!(outcome.count("by size:"), 0);
}

// Case 74 (e): the store lost its thread at a removal of logs.
#[tokio::test(flavor = "local")]
async fn case_74_e_a_removal_of_logs_that_lost_its_thread_stops_the_cleanup() {
    // The error of a task that was cancelled before it ran: what the runtime says of it.
    let task = tokio::task::spawn_local(async {});
    task.abort();
    let source = task.await.unwrap_err();

    let (a, b) = (run(40, 0), run(39, 0));
    let script = Script::new()
        .page(page(&[a.clone(), b], false))
        .standing(finished(&a))
        .logs(Err(PruneError::Worker { source }));
    let mut out = Vec::new();
    let result = cleanup(&script, &rules(Some(30), None, None), &context(), &mut out).await;
    assert!(matches!(
        stopped(&result),
        StopError::Store(PruneError::Worker { .. })
    ));
    assert_eq!(script.calls().last(), Some(&Call::RemoveLogs(a)));
    let Err(CleanupError::Stopped { report, .. }) = &result else {
        panic!("{result:?}");
    };
    assert_eq!(report.failed, 0);
    assert!(report.failures.is_empty());
    let lines = lines_of(&out);
    assert_stop_lines(&lines);
    assert!(!lines.iter().any(|line| line.starts_with("by age:")));
}

// Case 74 (f): a later listing of the size rule fails.
#[test]
fn case_74_f_a_later_listing_of_the_size_rule_that_fails_stops_the_cleanup() {
    let a = run(100, 0);
    let script = Script::new()
        .page(page(std::slice::from_ref(&a), true))
        .size(Ok(weight(10_000)))
        .removal(removed(3_000))
        .page(Err(ListRunsError::Storage(inspect())));
    let outcome = clean(&script, &rules(None, None, Some(1)));
    assert!(matches!(
        stopped(&outcome.result),
        StopError::List(ListRunsError::Storage(_))
    ));
    assert_eq!(
        outcome.calls.last(),
        Some(&Call::OldRuns {
            after: Some(a),
            limit: OLD_RUNS_MAX
        })
    );
    // The pass is in the report with the counts it had: the estimate at the stop, and
    // `met` by it. A pass asks for a further page only while its rule is not met.
    let by_size = outcome.report().by_size.unwrap();
    assert_eq!(
        (by_size.visited, by_size.runs, by_size.after),
        (1, 1, 7_000)
    );
    assert_eq!(by_size.freed.on_disk, 3_000);
    assert!(!by_size.met && !by_size.yielded);
    assert_stop_lines(&outcome.lines);
    assert_eq!(outcome.count("by size:"), 0);
    assert_eq!(outcome.lines.last().unwrap(), "freed: 3000 bytes");
}

// Case 74 (g): the first listing of the size rule fails.
#[test]
fn case_74_g_the_first_listing_of_the_size_rule_that_fails_stops_the_cleanup() {
    let a = run(100, 0);
    let script = Script::new()
        .page(page(std::slice::from_ref(&a), false))
        .standing(finished(&a))
        .removal(removed(3_000))
        .page(Err(ListRunsError::Storage(inspect())));
    let outcome = clean(&script, &rules(None, Some(90), Some(1)));
    assert!(matches!(stopped(&outcome.result), StopError::List(_)));
    assert_eq!(outcome.calls.last(), Some(&first_listing()));
    assert!(!outcome.calls.contains(&Call::Size));
    let report = outcome.report();
    assert_eq!(report.by_age.unwrap().runs, 1);
    assert!(report.by_size.is_none());
    assert_stop_lines(&outcome.lines);
    assert_eq!(outcome.count("by age:"), 1);
    assert_eq!(outcome.count("by size:"), 0);
}

// Case 75: a failure at one run is counted and the walk goes on.
#[test]
fn case_75_a_failure_at_one_run_is_counted_and_the_walk_goes_on() {
    // Under `keep_runs`.
    let (a, b, c) = (run(100, 0), run(95, 0), run(94, 0));
    let all = [a.clone(), b.clone(), c.clone()];
    let script = Script::new()
        .page(page(&all, false))
        .standing(Err(inspect()))
        .standing(finished(&b))
        .removal(Err(PruneError::Park {
            from: "/script/from".to_owned(),
            to: "/script/to".to_owned(),
            source: refused(),
        }))
        .standing(finished(&c))
        .removal(removed(3_000));
    let outcome = clean(&script, &rules(None, Some(90), None));
    assert!(matches!(
        &outcome.result,
        Err(error @ CleanupError::Incomplete { .. })
            if error.to_string() == "the cleanup is not complete: 2 of its steps failed"
    ));
    script.assert_used_up();
    assert_eq!(
        outcome.calls.last(),
        Some(&Call::RemoveRun(c.clone(), now()))
    );
    let report = outcome.report();
    assert_eq!(report.failed, 2);
    assert!(matches!(
        report.failures.as_slice(),
        [
            FailureError::Standing { run: first, .. },
            FailureError::Run { run: second, source: PruneError::Park { .. } }
        ] if *first == a && *second == b
    ));
    let by_age = report.by_age.unwrap();
    assert_eq!((by_age.visited, by_age.runs), (3, 1));
    assert_eq!(outcome.count("failure: "), 2);
    assert!(outcome.lines[3].starts_with(&format!(
        "failure: cannot examine the run {}: cannot look at the file /script/run.json: ",
        text_of(&a)
    )));
    assert!(outcome.lines[4].starts_with(&format!(
        "failure: cannot remove the run {}: cannot move the folder /script/from to /script/to: ",
        text_of(&b)
    )));
    assert!(outcome.place("failure: cannot remove") < outcome.place("by age:"));
    assert_eq!(outcome.lines[outcome.lines.len() - 2], "failures: 2");

    // Under `keep_logs` alone.
    let (a, b, c) = (run(40, 0), run(39, 0), run(38, 0));
    let script = Script::new()
        .page(page(&[a.clone(), b.clone(), c.clone()], false))
        .standing(Err(inspect()))
        .standing(finished(&b))
        .logs(Err(PruneError::Storage(StorageError::Remove {
            path: "/script/attempt-1.log".to_owned(),
            source: refused(),
        })))
        .standing(finished(&c))
        .logs(logs_removed(500));
    let outcome = clean(&script, &rules(Some(30), Some(90), None));
    assert!(matches!(
        &outcome.result,
        Err(CleanupError::Incomplete { .. })
    ));
    script.assert_used_up();
    assert_eq!(outcome.calls.last(), Some(&Call::RemoveLogs(c)));
    let report = outcome.report();
    assert_eq!(report.failed, 2);
    assert!(matches!(
        report.failures.as_slice(),
        [
            FailureError::Standing { run: first, .. },
            FailureError::Logs { run: second, .. }
        ] if *first == a && *second == b
    ));
    assert_eq!(report.by_age.unwrap().logs, 1);
    assert!(outcome.lines.iter().any(|line| line.starts_with(&format!(
        "failure: cannot remove the logs of the run {}: cannot remove the file \
         /script/attempt-1.log: ",
        text_of(&b)
    ))));

    // The size rule.
    let (a, b) = (run(100, 0), run(95, 0));
    let script = Script::new()
        .page(page(&[a.clone(), b.clone()], false))
        .size(Ok(weight(10_000)))
        .removal(Err(remove_folder()))
        .removal(removed(3_000));
    let outcome = clean(&script, &rules(None, None, Some(1)));
    assert!(matches!(
        &outcome.result,
        Err(error @ CleanupError::Incomplete { .. })
            if error.to_string()
                == "the cleanup is not complete: 1 of its steps failed, and the size rule is not met"
    ));
    let report = outcome.report();
    assert_eq!(report.failed, 1);
    assert!(matches!(
        report.failures.as_slice(),
        [FailureError::Run { run, source: PruneError::RemoveFolder { .. } }] if *run == a
    ));
    let by_size = report.by_size.unwrap();
    // The estimate did not fall for the run that was not removed.
    assert_eq!(
        (by_size.visited, by_size.runs, by_size.after),
        (2, 1, 7_000)
    );
    assert_eq!(outcome.calls.last(), Some(&Call::RemoveRun(b, now())));
    assert!(outcome.place("failure: ") < outcome.place("by size:"));
}

// Case 76: a run that is gone is passed over by the time rules.
#[test]
fn case_76_a_run_that_is_gone_is_counted_nowhere_by_the_time_rules() {
    let (a, b, c) = (run(100, 0), run(95, 0), run(40, 0));
    let script = Script::new()
        .page(page(&[a.clone(), b.clone(), c.clone()], false))
        .standing(Ok(RunStanding::Absent))
        .standing(finished(&b))
        .removal(Ok(RunRemoval::Kept(RunStanding::Absent)))
        .standing(finished(&c))
        .logs(Ok(LogsRemoval::Kept(RunStanding::Absent)));
    let outcome = clean(&script, &rules(Some(30), Some(90), None));
    let report = outcome.result.as_ref().unwrap();
    assert_eq!(
        outcome.calls[2..],
        [
            Call::Standing(a),
            Call::Standing(b.clone()),
            Call::RemoveRun(b, now()),
            Call::Standing(c.clone()),
            Call::RemoveLogs(c),
        ]
    );
    let by_age = report.by_age.unwrap();
    assert_eq!((by_age.visited, by_age.runs, by_age.logs), (3, 0, 0));
    assert_eq!(by_age.kept, KeptCounts::default());
    assert_eq!(by_age.freed_runs, TreeSize::default());
    assert!(report.noted.is_empty());
    assert_eq!(report.failed, 0);
    assert_eq!(outcome.count("kept:"), 0);
}

// Case 77: a standing that changed between the examination and the removal.
#[test]
fn case_77_a_removal_that_keeps_a_run_counts_it_by_its_new_standing() {
    let (a, b, c) = (run(100, 0), run(40, 0), run(99, 0));
    let script = Script::new()
        .page(page(&[a.clone(), c.clone(), b.clone()], false))
        .standing(finished(&a))
        .removal(Ok(RunRemoval::Kept(RunStanding::Marked)))
        .standing(Ok(RunStanding::Leftover))
        .removal(Ok(RunRemoval::Kept(RunStanding::Leftover)))
        .standing(finished(&b))
        .logs(Ok(LogsRemoval::Kept(RunStanding::Unfinished {
            status: RunStatus::Running,
        })));
    let outcome = clean(&script, &rules(Some(30), Some(90), None));
    let report = outcome.result.as_ref().unwrap();
    script.assert_used_up();
    assert_eq!(
        report.by_age.unwrap().kept,
        KeptCounts {
            active: 1,
            unfinished: 1,
            blocked: 0,
            unusable: 1
        }
    );
    assert_eq!(report.noted.len(), 2);
    assert_eq!(report.noted[0].run, c);
    assert_eq!(report.noted[0].standing, RunStanding::Leftover);
    assert_eq!(report.noted[1].run, b);
    assert!(matches!(
        report.noted[1].standing,
        RunStanding::Unfinished {
            status: RunStatus::Running
        }
    ));
    assert_eq!(
        outcome.lines[3..5],
        [
            format!("kept: {}: no run state", text_of(&c)),
            format!(
                "kept: {}: not finished (running) and without a marker",
                text_of(&b)
            ),
        ]
    );
}

// Case 78: the failures of the sweep.
#[test]
fn case_78_the_failures_of_the_sweep_are_counted_and_the_first_is_named() {
    let script = Script::new().sweep(Ok(Sweep {
        parked: 1,
        temporary: 0,
        freed: weight(4_096),
        failed: 2,
        first_failure: Some(remove_folder()),
    }));
    let outcome = clean(&script, &rules(None, None, None));
    assert!(matches!(
        &outcome.result,
        Err(error @ CleanupError::Incomplete { .. })
            if error.to_string() == "the cleanup is not complete: 2 of its steps failed"
    ));
    let report = outcome.report();
    assert_eq!(
        (
            report.swept.parked,
            report.swept.temporary,
            report.swept.failed
        ),
        (1, 0, 2)
    );
    assert_eq!(report.swept.freed, weight(4_096));
    assert_eq!(report.failed, 2);
    assert!(matches!(
        report.failures.as_slice(),
        [FailureError::Sweep {
            failed: 2,
            source: PruneError::RemoveFolder { .. }
        }]
    ));
    assert_eq!(outcome.lines.len(), 6, "{:#?}", outcome.lines);
    assert!(outcome.lines[2].starts_with(
        "failure: the sweep went past 2 entries that it could not remove: cannot remove the \
         folder /script/parked: "
    ));
    assert_eq!(
        outcome.lines[3..],
        [
            "swept: parked=1 temporary=0 freed=4096 failed=2",
            "failures: 2",
            "freed: 4096 bytes"
        ]
    );

    // A sweep that names no first failure.
    let script = Script::new().sweep(Ok(Sweep {
        parked: 0,
        temporary: 0,
        freed: TreeSize::default(),
        failed: 1,
        first_failure: None,
    }));
    let outcome = clean(&script, &rules(None, None, None));
    assert!(matches!(
        &outcome.result,
        Err(CleanupError::Incomplete { .. })
    ));
    let report = outcome.report();
    assert_eq!(report.failed, 1);
    assert!(report.failures.is_empty());
    assert_eq!(outcome.count("failure: "), 0);
    assert_eq!(outcome.lines[outcome.lines.len() - 2], "failures: 1");
}

// Case 79: the estimate of the size rule.
#[test]
fn case_79_the_size_rule_removes_until_its_estimate_is_within_the_rule() {
    let runs = [run(100, 0), run(99, 0), run(98, 0), run(97, 0)];
    let listing_before_size = |calls: &[Call]| {
        assert_eq!(calls[1], first_listing());
        assert_eq!(calls[2], Call::Size);
    };

    // The limit 4 000: two removals of 3 000 each.
    let script = Script::new()
        .page(page(&runs, true))
        .size(Ok(weight(10_000)))
        .removal(removed(3_000))
        .removal(removed(3_000));
    let outcome = clean(&script, &rules(None, None, Some(4_000)));
    listing_before_size(&outcome.calls);
    assert_eq!(
        outcome.calls[3..],
        [
            Call::RemoveRun(runs[0].clone(), now()),
            Call::RemoveRun(runs[1].clone(), now())
        ]
    );
    let by_size = outcome.result.as_ref().unwrap().by_size.unwrap();
    assert_eq!(
        (by_size.visited, by_size.runs, by_size.after),
        (2, 2, 4_000)
    );
    assert_eq!(by_size.before, weight(10_000));
    assert_eq!(by_size.freed.on_disk, 6_000);
    assert!(by_size.met && !by_size.yielded);
    assert!(
        outcome.lines.contains(
            &"by size: limit=4000 before=10000 visited=2 runs=2 freed=6000 after=4000 met=yes \
          active=0 unfinished=0 blocked=0 unusable=0"
                .to_owned()
        )
    );

    // The limit 10 000: nothing is asked to go.
    let script = Script::new()
        .page(page(&runs, true))
        .size(Ok(weight(10_000)));
    let outcome = clean(&script, &rules(None, None, Some(10_000)));
    assert_eq!(outcome.calls.len(), 3);
    listing_before_size(&outcome.calls);
    let by_size = outcome.result.as_ref().unwrap().by_size.unwrap();
    assert_eq!(
        (by_size.visited, by_size.runs, by_size.after),
        (0, 0, 10_000)
    );
    assert!(by_size.met);

    // The limit 1 and two runs in all: both go, and the rule is not met.
    let script = Script::new()
        .page(page(&runs[..2], false))
        .size(Ok(weight(10_000)))
        .removal(removed(3_000))
        .removal(removed(3_000));
    let outcome = clean(&script, &rules(None, None, Some(1)));
    listing_before_size(&outcome.calls);
    assert!(matches!(
        &outcome.result,
        Err(CleanupError::Incomplete { .. })
    ));
    let by_size = outcome.report().by_size.unwrap();
    assert_eq!(
        (by_size.visited, by_size.runs, by_size.after),
        (2, 2, 4_000)
    );
    assert!(!by_size.met && !by_size.yielded);
    assert_eq!(outcome.calls.len(), 5);

    // A first run that frees more than was measured: the estimate does not fall below 0.
    let script = Script::new()
        .page(page(&runs, true))
        .size(Ok(weight(10_000)))
        .removal(removed(50_000));
    let outcome = clean(&script, &rules(None, None, Some(1)));
    listing_before_size(&outcome.calls);
    let by_size = outcome.result.as_ref().unwrap().by_size.unwrap();
    assert_eq!((by_size.visited, by_size.runs, by_size.after), (1, 1, 0));
    assert!(by_size.met);
    assert_eq!(outcome.calls.len(), 4);

    // A rule that is met at the end of a page asks for no further page; one that is not,
    // asks with the `next` of the answer before.
    let script = Script::new()
        .page(page(&runs[..2], true))
        .size(Ok(weight(10_000)))
        .removal(removed(3_000))
        .removal(removed(3_000))
        .page(page(&runs[2..], false))
        .removal(removed(3_000));
    let outcome = clean(&script, &rules(None, None, Some(3_000)));
    assert_eq!(
        outcome.calls[5..],
        [
            Call::OldRuns {
                after: Some(runs[1].clone()),
                limit: OLD_RUNS_MAX
            },
            Call::RemoveRun(runs[2].clone(), now())
        ]
    );
    assert!(outcome.result.is_ok());
    let script = Script::new()
        .page(page(&runs[..2], true))
        .size(Ok(weight(10_000)))
        .removal(removed(3_000))
        .removal(removed(3_000));
    let outcome = clean(&script, &rules(None, None, Some(4_000)));
    assert_eq!(outcome.calls.len(), 5);
    assert!(outcome.result.is_ok());
}

// Case 80: the report holds twenty failures and counts all.
#[test]
fn case_80_the_report_holds_twenty_failures_and_counts_all() {
    let runs: Vec<_> = (0..21).map(|suffix| run(100, suffix)).collect();
    let mut script = Script::new().page(page(&runs, false));
    for _ in &runs {
        script = script.standing(Err(inspect()));
    }
    let outcome = clean(&script, &rules(None, Some(90), None));
    assert!(matches!(
        &outcome.result,
        Err(error @ CleanupError::Incomplete { .. })
            if error.to_string() == "the cleanup is not complete: 21 of its steps failed"
    ));
    script.assert_used_up();
    let report = outcome.report();
    assert_eq!(report.failed, 21);
    assert_eq!(report.failures.len(), 20);
    assert!(matches!(
        report.failures.last(),
        Some(FailureError::Standing { run, .. }) if *run == runs[19]
    ));
    assert_eq!(outcome.count("failure: "), 20);
    assert_eq!(outcome.count("failures: 21"), 1);
    assert_eq!(report.by_age.unwrap().visited, 21);
}

/// A writer that keeps the lines, notes how many calls of the store were made before each
/// write, and refuses its `fail_at`-th write (counted from 1) or its flush.
struct FailingWriter {
    kept: Vec<u8>,
    writes: usize,
    fail_at: Option<usize>,
    fail_flush: bool,
    calls: Rc<RefCell<Vec<Call>>>,
    calls_before: Vec<usize>,
    flushes: usize,
}

impl FailingWriter {
    fn new(calls: Rc<RefCell<Vec<Call>>>, fail_at: Option<usize>, fail_flush: bool) -> Self {
        FailingWriter {
            kept: Vec::new(),
            writes: 0,
            fail_at,
            fail_flush,
            calls,
            calls_before: Vec::new(),
            flushes: 0,
        }
    }
}

impl Write for FailingWriter {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.writes += 1;
        self.calls_before.push(self.calls.borrow().len());
        if self.fail_at == Some(self.writes) {
            return Err(io::Error::other("the writer of the test refuses"));
        }
        // Every line is handed over whole, with one call.
        assert!(buffer.ends_with(b"\n"), "{buffer:?}");
        assert_eq!(buffer.iter().filter(|byte| **byte == b'\n').count(), 1);
        self.kept.extend_from_slice(buffer);
        Ok(buffer.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.flushes += 1;
        if self.fail_flush {
            return Err(io::Error::other("the writer of the test refuses to flush"));
        }
        Ok(())
    }
}

// Case 81: a writer that fails stops the cleanup where it failed.
#[test]
fn case_81_a_writer_that_fails_stops_the_cleanup_where_it_failed() {
    // The data root is a folder of the test's own `TempDir`, with no log of the daemon: on
    // the platform `Macos` the trim looks there, finds nothing, and changes nothing.
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap().join("data");
    std::fs::create_dir(&root).unwrap();
    let settings = PruneSettings {
        data_root: root.to_str().unwrap().to_owned(),
        ..rules(Some(30), Some(90), Some(1))
    };
    let mut context = context();
    context.platform = Platform::Macos;

    let (a, b) = (run(100, 0), run(40, 0));
    let script = || {
        Script::new()
            .page(page(&[a.clone(), b.clone()], false))
            .standing(finished(&a))
            .removal(removed(3_000))
            .standing(Ok(RunStanding::Unfinished {
                status: RunStatus::Queued,
            }))
            .page(page(std::slice::from_ref(&b), false))
            .size(Ok(weight(10_000)))
            .removal(Ok(RunRemoval::Kept(RunStanding::Unfinished {
                status: RunStatus::Queued,
            })))
    };

    // The cleanup with nothing that fails: its lines, and the calls before each of them.
    let whole = script();
    let mut writer = FailingWriter::new(whole.shared_calls(), None, false);
    let result = ready(cleanup(&whole, &settings, &context, &mut writer));
    assert!(
        matches!(&result, Err(CleanupError::Incomplete { .. })),
        "{result:?}"
    );
    let lines = lines_of(&writer.kept);
    let count = lines.len();
    assert_eq!(count, 8, "{lines:#?}");
    assert_eq!(lines[2], "daemon log: none");
    assert!(lines[4].starts_with("kept: "));
    assert_eq!(writer.calls_before, [0, 0, 0, 1, 5, 5, 8, 8]);
    assert_eq!(writer.flushes, 1);
    let all_calls = whole.calls();
    let calls_before = writer.calls_before.clone();

    for fail_at in 1..=count {
        let script = script();
        let mut writer = FailingWriter::new(script.shared_calls(), Some(fail_at), false);
        let result = ready(cleanup(&script, &settings, &context, &mut writer));
        let Err(CleanupError::Stopped { source, report }) = &result else {
            panic!("write {fail_at}: {result:?}");
        };
        assert!(matches!(source, StopError::Output(_)), "write {fail_at}");
        // The calls of the store end where the write failed, and nothing more is written.
        assert_eq!(
            script.calls(),
            all_calls[..calls_before[fail_at - 1]],
            "write {fail_at}"
        );
        assert_eq!(writer.writes, fail_at);
        assert_eq!(
            lines_of(&writer.kept),
            lines[..fail_at - 1],
            "write {fail_at}"
        );
        assert_eq!(writer.flushes, 0);
        if fail_at <= 2 {
            assert_eq!(report.daemon_log, DaemonLog::NotReached, "write {fail_at}");
        } else {
            assert_eq!(report.daemon_log, DaemonLog::Absent, "write {fail_at}");
        }
        assert_eq!(report.by_age.is_some(), fail_at >= 5, "write {fail_at}");
        assert_eq!(report.by_size.is_some(), fail_at >= 7, "write {fail_at}");
    }
    // With the first write refused, no method of the store was called.
    assert_eq!(calls_before[0], 0);

    // A writer that fails only at its flush.
    let script = script();
    let mut writer = FailingWriter::new(script.shared_calls(), None, true);
    let result = ready(cleanup(&script, &settings, &context, &mut writer));
    assert!(matches!(
        &result,
        Err(CleanupError::Stopped {
            source: StopError::Output(_),
            ..
        })
    ));
    assert_eq!(script.calls(), all_calls);
    assert_eq!(lines_of(&writer.kept), lines);
    assert_eq!(writer.flushes, 1);

    // Nothing was created in the data root.
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 0);
}

// Case 81, the other platform: a writer that fails at once on Linux.
#[test]
fn case_81_on_linux_the_log_of_the_daemon_is_not_kept_also_when_the_first_write_fails() {
    let script = Script::new();
    let mut writer = FailingWriter::new(script.shared_calls(), Some(1), false);
    let result = ready(cleanup(
        &script,
        &rules(None, None, None),
        &context(),
        &mut writer,
    ));
    let Err(CleanupError::Stopped { source, report }) = &result else {
        panic!("{result:?}");
    };
    assert!(matches!(source, StopError::Output(_)));
    assert_eq!(report.daemon_log, DaemonLog::NotKept);
    assert!(script.calls().is_empty());
}

// A store that stops the cleanup and a writer that then fails: the cause of the stop stays.
#[test]
fn a_writer_that_fails_at_the_line_of_a_stop_leaves_the_cause_of_the_stop() {
    let script = Script::new().sweep(Err(not_a_folder()));
    let mut writer = FailingWriter::new(script.shared_calls(), Some(3), false);
    let result = ready(cleanup(
        &script,
        &rules(None, None, None),
        &context(),
        &mut writer,
    ));
    assert!(matches!(
        stopped(&result),
        StopError::Store(PruneError::NotAFolder { .. })
    ));
    assert_eq!(writer.writes, 3);
}

// Case 82: a run is noted once, and the report names twenty runs.
#[test]
fn case_82_a_run_is_noted_once_and_the_report_names_twenty_runs() {
    let unfinished = || RunStanding::Unfinished {
        status: RunStatus::NeedsAttention,
    };

    // One run that both passes keep.
    let a = run(100, 0);
    let script = Script::new()
        .page(page(std::slice::from_ref(&a), false))
        .standing(Ok(unfinished()))
        .page(page(std::slice::from_ref(&a), false))
        .size(Ok(weight(10_000)))
        .removal(Ok(RunRemoval::Kept(unfinished())));
    let outcome = clean(&script, &rules(None, Some(90), Some(1)));
    let report = outcome.report();
    assert_eq!(report.noted.len(), 1);
    assert_eq!(report.noted[0].run, a);
    assert_eq!(report.by_age.unwrap().kept.unfinished, 1);
    assert_eq!(report.by_size.unwrap().kept.unfinished, 1);
    assert_eq!(outcome.count("kept: "), 1);
    assert_eq!(
        outcome.lines[3],
        format!(
            "kept: {}: not finished (needs_attention) and without a marker",
            text_of(&a)
        )
    );
    assert!(outcome.place("kept: ") < outcome.place("by age:"));

    // Twenty runs noted by the time rules, and a 21st that the size rule alone meets.
    let old: Vec<_> = (0..20).map(|suffix| run(100, suffix)).collect();
    let young = run(1, 0);
    let mut script = Script::new().page(page(&old, false));
    for _ in &old {
        script = script.standing(Ok(unfinished()));
    }
    let script = script
        .page(page(std::slice::from_ref(&young), false))
        .size(Ok(weight(10_000)))
        .removal(Ok(RunRemoval::Kept(unfinished())));
    let outcome = clean(&script, &rules(None, Some(90), Some(1)));
    script.assert_used_up();
    let report = outcome.report();
    assert_eq!(report.noted.len(), 20);
    assert!(!report.noted.iter().any(|noted| noted.run == young));
    assert_eq!(report.by_age.unwrap().kept.unfinished, 20);
    assert_eq!(report.by_size.unwrap().kept.unfinished, 1);
    assert_eq!(outcome.count("kept: "), 20);
    assert!(
        !outcome
            .lines
            .iter()
            .any(|line| line.contains(&text_of(&young)))
    );
}

// Case 86: what is foreign is what the first listing saw.
#[test]
fn case_86_what_is_foreign_is_what_the_first_listing_of_the_cleanup_saw() {
    let foreign = |count: u32| ForeignEntries {
        count,
        first: Some(format!("/script/runs/foreign-{count}")),
    };
    let with = |runs: &[RunRef], more: bool, count: u32| -> Result<OldRuns, ListRunsError> {
        let mut answer = page(runs, more)?;
        answer.foreign = foreign(count);
        Ok(answer)
    };
    let (a, b) = (run(100, 0), run(99, 0));
    let script = Script::new()
        .page(with(std::slice::from_ref(&a), true, 2))
        .standing(Ok(RunStanding::Marked))
        .page(with(std::slice::from_ref(&b), false, 5))
        .standing(Ok(RunStanding::Marked))
        .page(with(&[], false, 7))
        .size(Ok(weight(10)));
    let outcome = clean(&script, &rules(Some(30), Some(90), Some(100)));
    let report = outcome.result.as_ref().unwrap();
    script.assert_used_up();
    assert_eq!(report.foreign, foreign(2));
    assert_eq!(
        outcome.lines[outcome.lines.len() - 2],
        "foreign: entries=2 first=/script/runs/foreign-2"
    );
    assert_eq!(report.by_age.unwrap().kept.active, 2);
    assert!(report.noted.is_empty());

    // The size rule alone: its first listing is the first of the cleanup.
    let script = Script::new().page(with(&[], false, 3)).size(Ok(weight(10)));
    let outcome = clean(&script, &rules(None, None, Some(100)));
    assert_eq!(outcome.result.as_ref().unwrap().foreign, foreign(3));

    // No rule: no listing.
    let script = Script::new();
    let outcome = clean(&script, &rules(None, None, None));
    assert_eq!(
        outcome.result.as_ref().unwrap().foreign,
        ForeignEntries::default()
    );
    assert_eq!(outcome.count("foreign:"), 0);
}

// Case 87: the pages of the time rules, and where the walk ends.
#[test]
fn case_87_the_walk_of_the_time_rules_asks_page_after_page_and_ends_at_a_young_run() {
    let (a, b, c) = (run(100, 0), run(99, 0), run(98, 0));
    let (young, behind) = (run(10, 0), run(9, 0));
    let script = Script::new()
        .page(page(&[a.clone(), b.clone()], true))
        .standing(Ok(RunStanding::Marked))
        .standing(Ok(RunStanding::Marked))
        .page(page(&[c.clone(), young.clone(), behind.clone()], true))
        .standing(Ok(RunStanding::Marked));
    let outcome = clean(&script, &rules(Some(30), Some(90), None));
    assert!(outcome.result.is_ok());
    assert_eq!(
        outcome.calls,
        [
            Call::Sweep(now()),
            first_listing(),
            Call::Standing(a.clone()),
            Call::Standing(b.clone()),
            Call::OldRuns {
                after: Some(b.clone()),
                limit: OLD_RUNS_MAX
            },
            Call::Standing(c),
        ]
    );
    assert_eq!(outcome.report().by_age.unwrap().visited, 3);

    // A first page whose second run is young.
    let script = Script::new()
        .page(page(&[a.clone(), young, b], true))
        .standing(Ok(RunStanding::Marked));
    let outcome = clean(&script, &rules(Some(30), Some(90), None));
    assert_eq!(
        outcome.calls,
        [Call::Sweep(now()), first_listing(), Call::Standing(a)]
    );
    assert_eq!(outcome.report().by_age.unwrap().visited, 1);
}

// The shortest rule ends the walk, whichever of the two it is.
#[test]
fn the_walk_ends_by_the_shorter_of_the_two_time_rules() {
    for (logs, runs) in [
        (Some(30), Some(90)),
        (Some(90), Some(30)),
        (Some(30), None),
        (None, Some(30)),
    ] {
        let (old, edge, young) = (run(31, 0), run(30, 0), run(29, 0));
        let script = Script::new()
            .page(page(&[old, edge, young], false))
            .standing(Ok(RunStanding::Marked))
            .standing(Ok(RunStanding::Marked));
        let outcome = clean(&script, &rules(logs, runs, None));
        // A run id that is exactly the rule before `now` is past it.
        assert_eq!(
            outcome.report().by_age.unwrap().visited,
            2,
            "{logs:?} {runs:?}"
        );
    }
}

// What each standing gets from the time rules, by the calls alone.
#[test]
fn the_time_rules_hand_a_run_to_the_removal_that_its_standing_and_its_age_ask_for() {
    let started = |days: u64| now().checked_sub(Duration::from_secs(days * DAY)).unwrap();
    let ended = |run: &RunRef, days: Option<u64>| {
        Ok(RunStanding::Finished {
            status: RunStatus::Failed,
            started_at: run.run_id.start(),
            ended_at: days.map(started),
        })
    };
    let runs: Vec<_> = (0..8).map(|suffix| run(100, suffix)).collect();
    let script = Script::new()
        .page(page(&runs, false))
        // Ended 90 days ago: under `keep_runs`.
        .standing(ended(&runs[0], Some(90)))
        .removal(removed(1))
        // Ended 89 days ago: under `keep_logs` alone.
        .standing(ended(&runs[1], Some(89)))
        .logs(logs_removed(1))
        // Ended 29 days ago: under no rule.
        .standing(ended(&runs[2], Some(29)))
        // No end time: the start time stands for it.
        .standing(ended(&runs[3], None))
        .removal(removed(1))
        // A removal of logs that found none changes no count.
        .standing(ended(&runs[4], Some(30)))
        .logs(Ok(LogsRemoval::Removed {
            freed: TreeSize::default(),
        }))
        // Without a usable run state: by `keep_runs`, never by `keep_logs`.
        .standing(Ok(RunStanding::Leftover))
        .removal(removed(1))
        .standing(Ok(RunStanding::Damaged {
            path: "/script/run.json".to_owned(),
        }))
        .removal(Ok(RunRemoval::Kept(RunStanding::Damaged {
            path: "/script/run.json".to_owned(),
        })))
        .standing(Ok(RunStanding::Blocked {
            path: "/script/steps".to_owned(),
            reason: pero_state::BlockReason::NotAFolder,
        }));
    let outcome = clean(&script, &rules(Some(30), Some(90), None));
    script.assert_used_up();
    let report = outcome.result.as_ref().unwrap();
    let by_age = report.by_age.unwrap();
    assert_eq!((by_age.visited, by_age.runs, by_age.logs), (8, 3, 1));
    assert_eq!(
        by_age.kept,
        KeptCounts {
            active: 0,
            unfinished: 0,
            blocked: 1,
            unusable: 1
        }
    );
    assert_eq!(report.noted.len(), 2);

    // With `keep_logs` alone a run folder without a usable run state is kept and noted.
    let script = Script::new()
        .page(page(&runs[..1], false))
        .standing(Ok(RunStanding::Leftover));
    let outcome = clean(&script, &rules(Some(30), None, None));
    script.assert_used_up();
    assert_eq!(outcome.report().by_age.unwrap().kept.unusable, 1);
    assert_eq!(outcome.calls.len(), 3);
}

// Case 89: a moment whose end cannot be told is not past a rule.
#[test]
fn case_89_a_rule_that_passes_the_largest_time_reaches_no_run() {
    // A rule of the most seconds, at the largest time.
    let a = run(100, 0);
    let script = Script::new().page(page(std::slice::from_ref(&a), false));
    let settings = PruneSettings {
        keep_runs: Some(Duration::from_secs(u64::MAX)),
        ..rules(None, None, None)
    };
    let mut context = context();
    context.now = Timestamp::MAX;
    let outcome = clean_with(&script, &settings, &context);
    assert!(outcome.result.is_ok());
    assert_eq!(
        outcome.calls,
        [Call::Sweep(Timestamp::MAX), first_listing()]
    );
    assert_eq!(outcome.report().by_age.unwrap().visited, 0);

    // A finished run whose end is the largest time, under a rule of one day.
    let script = Script::new()
        .page(page(std::slice::from_ref(&a), false))
        .standing(Ok(RunStanding::Finished {
            status: RunStatus::Success,
            started_at: a.run_id.start(),
            ended_at: Some(Timestamp::MAX),
        }));
    let outcome = clean(&script, &rules(Some(1), Some(1), None));
    assert!(outcome.result.is_ok());
    assert_eq!(outcome.calls.last(), Some(&Call::Standing(a)));
    let by_age = outcome.report().by_age.unwrap();
    assert_eq!((by_age.visited, by_age.runs, by_age.logs), (1, 0, 0));
    assert_eq!(by_age.kept, KeptCounts::default());
}

// Case 115 (a) and (b): a size pass that meets a run that is gone leaves the rule.
#[test]
fn case_115_a_b_a_size_pass_that_meets_a_run_that_is_gone_calls_the_store_no_more() {
    let runs = [run(100, 0), run(99, 0), run(98, 0), run(97, 0)];

    // (a) The second run is gone.
    let script = Script::new()
        .page(page(&runs, true))
        .size(Ok(weight(10_000)))
        .removal(removed(3_000))
        .removal(Ok(RunRemoval::Kept(RunStanding::Absent)));
    let outcome = clean(&script, &rules(None, None, Some(1)));
    assert!(matches!(
        &outcome.result,
        Err(error @ CleanupError::Incomplete { .. })
            if error.to_string()
                == "the cleanup is not complete: the size rule was left to another cleanup"
    ));
    assert_eq!(
        outcome.calls,
        [
            Call::Sweep(now()),
            first_listing(),
            Call::Size,
            Call::RemoveRun(runs[0].clone(), now()),
            Call::RemoveRun(runs[1].clone(), now()),
        ]
    );
    let report = outcome.report();
    let by_size = report.by_size.unwrap();
    assert_eq!(
        (by_size.visited, by_size.runs, by_size.after),
        (2, 1, 7_000)
    );
    assert!(by_size.yielded && !by_size.met);
    assert_eq!(by_size.kept, KeptCounts::default());
    assert_eq!(report.failed, 0);
    assert!(report.noted.is_empty());
    let yielded = format!(
        "yielded: {}: gone since it was listed; the size rule is left to the cleanup that \
         removes at the same time",
        text_of(&runs[1])
    );
    assert_eq!(outcome.lines[3], yielded);
    assert_eq!(outcome.count("yielded: "), 1);
    assert!(outcome.place("yielded: ") < outcome.place("by size:"));
    assert!(outcome.lines[4].contains(" met=no "));

    // (b) The first run is gone.
    let script = Script::new()
        .page(page(&runs, true))
        .size(Ok(weight(10_000)))
        .removal(Ok(RunRemoval::Kept(RunStanding::Absent)));
    let outcome = clean(&script, &rules(None, None, Some(1)));
    assert_eq!(outcome.calls.len(), 4);
    let by_size = outcome.report().by_size.unwrap();
    assert_eq!(
        (by_size.visited, by_size.runs, by_size.after),
        (1, 0, 10_000)
    );
    assert!(by_size.yielded && !by_size.met);
    assert!(matches!(
        &outcome.result,
        Err(CleanupError::Incomplete { .. })
    ));
}

// Case 115 (c): a run that is gone in the time pass does not end anything.
#[test]
fn case_115_c_a_run_that_is_gone_in_the_time_pass_leaves_the_size_rule_at_work() {
    let runs = [run(100, 0), run(99, 0), run(98, 0), run(97, 0)];
    let script = Script::new()
        .page(page(&runs, false))
        .standing(Ok(RunStanding::Absent))
        .standing(finished(&runs[1]))
        .removal(Ok(RunRemoval::Kept(RunStanding::Absent)))
        .standing(finished(&runs[2]))
        .removal(removed(1_000))
        .standing(Ok(RunStanding::Marked))
        .page(page(&[run(50, 0), run(49, 0), run(48, 0)], true))
        .size(Ok(weight(10_000)))
        .removal(removed(3_000))
        .removal(removed(3_000));
    let outcome = clean(&script, &rules(None, Some(90), Some(4_000)));
    script.assert_used_up();
    let report = outcome.result.as_ref().unwrap();
    let by_age = report.by_age.unwrap();
    assert_eq!((by_age.visited, by_age.runs), (4, 1));
    assert_eq!(by_age.kept.active, 1);
    let by_size = report.by_size.unwrap();
    assert_eq!(
        (by_size.visited, by_size.runs, by_size.after),
        (2, 2, 4_000)
    );
    assert!(by_size.met && !by_size.yielded);
    assert_eq!(outcome.count("yielded: "), 0);
    assert_eq!(report.freed().on_disk, 7_000);
}

// OP4: the sums stop at the largest number, and a trimmed log counts as freed.
#[test]
fn the_sums_of_what_was_freed_stop_at_the_largest_number() {
    let script = Script::new()
        .sweep(Ok(Sweep {
            parked: 1,
            temporary: 1,
            freed: weight(u64::MAX - 5),
            failed: 0,
            first_failure: None,
        }))
        .page(page(&[run(100, 0)], false))
        .size(Ok(weight(u64::MAX)))
        .removal(removed(100));
    let outcome = clean(&script, &rules(None, None, Some(u64::MAX - 100)));
    let mut report = outcome.result.unwrap();
    assert_eq!(report.freed().on_disk, u64::MAX);
    assert_eq!(report.freed().entries, 2);
    assert_eq!(report.freed_bytes(), u64::MAX);
    assert_eq!(
        outcome.lines.last().unwrap(),
        &format!("freed: {} bytes", u64::MAX)
    );

    report.swept.freed = weight(10);
    report.daemon_log = DaemonLog::Trimmed {
        before: 2_000,
        after: 280,
    };
    assert_eq!(report.freed().on_disk, 110);
    assert_eq!(report.freed_bytes(), 1_830);
}
