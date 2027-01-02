//! The unit tests of the recovery: the lines of the log and the text of the error, which no
//! acceptance test reads (test cases U1 to U5), and the order of the adoptions by its three
//! keys. The answers of the engine are made by hand.

use std::error::Error;
use std::io;

use pero_contracts::api::{RunRef, RunSummary};
use pero_contracts::state::{Actor, RunStatus, Trigger};
use pero_contracts::{Interval, RunId, SpaceName, Timestamp, WorkflowName};
use pero_engine::AdoptError;
use pero_state::StorageError;

use super::{RecoveredRun, RecoveryOutcome, log_end, log_outcome, ordered};
use crate::error::RecoverError;
use crate::tests::{capture, records, records_at};

/// The start time of the run ids of these tests.
fn start() -> Timestamp {
    "2026-12-25T03:00:00.000Z".parse().unwrap()
}

/// The run `2026-12-25T03-00-00Z_<entropy>` of this workflow in this space.
fn run_of(space: &str, workflow: &str, entropy: u32) -> RunRef {
    RunRef {
        space: SpaceName::new(space).unwrap(),
        workflow: WorkflowName::new(workflow).unwrap(),
        run_id: RunId::new(start(), entropy),
    }
}

/// A run of `team/daily`.
fn run(entropy: u32) -> RunRef {
    run_of("team", "daily", entropy)
}

/// What a failing listing of the store answers.
fn disk_on_fire() -> StorageError {
    StorageError::ListFolder {
        path: "/data/active".to_owned(),
        source: io::Error::other("the disk is on fire"),
    }
}

/// The summary of a run that was found `running`.
fn summary(run: &RunRef) -> RunSummary {
    RunSummary {
        space: run.space.clone(),
        workflow: run.workflow.clone(),
        run_id: run.run_id.clone(),
        status: RunStatus::Running,
        started_at: start(),
        ended_at: None,
        cancel_requested: false,
        trigger: Trigger::Schedule {
            scheduled_for: start(),
        },
        started_by: Actor::Daemon,
        interval: Interval::new(start(), start()).unwrap(),
        workflow_version: 1,
    }
}

fn entry(run: RunRef, outcome: RecoveryOutcome) -> RecoveredRun {
    RecoveredRun { run, outcome }
}

/// Asserts that the line names the run id, the workflow and the space of the run.
fn assert_names(line: &str, run: &RunRef) {
    for part in [
        run.run_id.to_string(),
        format!("workflow {}", run.workflow),
        format!("space {}", run.space),
    ] {
        assert!(line.contains(&part), "{part:?} is not in {line:?}");
    }
}

/// U1 (R44): `Finished`, `Leftover` and `NotActive` are one `info` line each, with the run
/// id, the workflow and the space, and for `Finished` the status.
#[test]
fn u1_finished_leftover_and_not_active_are_one_info_line_each() {
    let outcomes = [
        (
            RecoveryOutcome::Finished(RunStatus::Success),
            "finished as success",
        ),
        (RecoveryOutcome::Leftover, "did not complete"),
        (RecoveryOutcome::NotActive, "was gone"),
    ];
    for (number, (outcome, words)) in (7..).zip(outcomes) {
        let run = run(number);
        capture();
        log_outcome(&run, &outcome);

        let all = records();
        assert_eq!(all.len(), 1, "{all:?}");
        let (level, line) = &all[0];
        assert_eq!(*level, log::Level::Info, "{line}");
        assert_names(line, &run);
        assert!(line.contains(words), "{words:?} is not in {line:?}");
    }
}

/// U1 (R44), the other half: a run that is driven gets no line of the recovery.
#[test]
fn u1_a_driven_run_is_not_logged() {
    let run = run(7);
    capture();
    log_outcome(&run, &RecoveryOutcome::Driven(summary(&run)));
    assert!(records().is_empty(), "{:?}", records());
}

/// U2 (R45): a failed adoption other than `Held` is one `error` line with the run id, the
/// workflow, the space, the text of the error and of its sources, and the words that the run
/// keeps its marker and is tried again at the next start.
#[test]
fn u2_a_failed_adoption_is_one_error_line_with_every_source() {
    let run = run(7);
    let error = AdoptError::Take {
        run: run.clone(),
        source: Box::new(disk_on_fire()),
    };
    capture();
    log_outcome(&run, &RecoveryOutcome::Failed(error));

    let all = records();
    assert_eq!(all.len(), 1, "{all:?}");
    let (level, line) = &all[0];
    assert_eq!(*level, log::Level::Error, "{line}");
    assert_names(line, &run);
    for part in [
        "cannot take the run 2026-12-25T03-00-00Z_",
        ": cannot list the folder /data/active: the disk is on fire",
        "keeps its marker",
        "tried again at the next start of the daemon",
    ] {
        assert!(line.contains(part), "{part:?} is not in {line:?}");
    }
}

/// U2 (R45): the same line for an error that has no source.
#[test]
fn u2_a_failed_adoption_without_a_source_is_one_error_line() {
    let run = run_of("other", "daily", 7);
    let error = AdoptError::UnknownSpace { run: run.clone() };
    let text = error.to_string();
    capture();
    log_outcome(&run, &RecoveryOutcome::Failed(error));

    let errors = records_at(log::Level::Error);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(records().len(), 1);
    assert_names(&errors[0], &run);
    assert!(errors[0].ends_with(&text), "{errors:?}");
    assert!(errors[0].contains("keeps its marker"), "{errors:?}");
    assert!(errors[0].contains("tried again at the next start"));
}

/// U3 (R46): the line at the end is one `info` line with the number of markers and of each
/// outcome.
#[test]
fn u3_the_line_at_the_end_counts_the_markers_and_each_outcome() {
    let mut runs = Vec::new();
    for number in 0..5 {
        let run = run(number);
        let outcome = RecoveryOutcome::Driven(summary(&run));
        runs.push(entry(run, outcome));
    }
    for number in 5..9 {
        runs.push(entry(
            run(number),
            RecoveryOutcome::Finished(RunStatus::Failed),
        ));
    }
    for number in 9..12 {
        runs.push(entry(run(number), RecoveryOutcome::Leftover));
    }
    for number in 12..14 {
        runs.push(entry(run(number), RecoveryOutcome::NotActive));
    }
    let held = run(14);
    let error = AdoptError::Held { run: held.clone() };
    runs.push(entry(held, RecoveryOutcome::Failed(error)));

    capture();
    log_end(&runs);

    let all = records();
    assert_eq!(all.len(), 1, "{all:?}");
    let (level, line) = &all[0];
    assert_eq!(*level, log::Level::Info, "{line}");
    for part in [
        "15 markers",
        "5 driven",
        "4 finished",
        "3 leftover",
        "2 not active",
        "1 failed",
    ] {
        assert!(line.contains(part), "{part:?} is not in {line:?}");
    }
}

/// U3 (R46): a recovery without a marker logs the line with zeros.
#[test]
fn u3_a_recovery_without_a_marker_logs_the_line_with_zeros() {
    capture();
    log_end(&[]);

    let all = records();
    assert_eq!(all.len(), 1, "{all:?}");
    let (level, line) = &all[0];
    assert_eq!(*level, log::Level::Info, "{line}");
    for part in [
        "0 markers",
        "0 driven",
        "0 finished",
        "0 leftover",
        "0 not active",
        "0 failed",
    ] {
        assert!(line.contains(part), "{part:?} is not in {line:?}");
    }
}

/// U4 (R2, R47): the text of `RecoverError::ActiveRuns` starts in lower case and has no full
/// stop, its source is the error of the store, and nothing is logged for it.
#[test]
fn u4_a_list_that_cannot_be_read_is_the_error_and_is_not_logged() {
    capture();
    let error = ordered(Err(disk_on_fire())).unwrap_err();

    assert!(records().is_empty(), "{:?}", records());
    assert_eq!(error.to_string(), "cannot list the active runs");
    let RecoverError::ActiveRuns(storage) = &error;
    assert!(matches!(storage, StorageError::ListFolder { .. }));
    let source = error.source().unwrap();
    assert_eq!(source.to_string(), "cannot list the folder /data/active");
    assert_eq!(source.source().unwrap().to_string(), "the disk is on fire");
}

/// U5 (R45, R12): `Failed(AdoptError::Held)` is one `warn` line with the run id, the
/// workflow and the space and the words that the engine of this daemon already holds the
/// run. No `error` line, and no promise of a second try.
#[test]
fn u5_a_held_run_is_one_warn_line_that_promises_no_second_try() {
    let run = run(7);
    let error = AdoptError::Held { run: run.clone() };
    capture();
    log_outcome(&run, &RecoveryOutcome::Failed(error));

    let all = records();
    assert_eq!(all.len(), 1, "{all:?}");
    let (level, line) = &all[0];
    assert_eq!(*level, log::Level::Warn, "{line}");
    assert!(records_at(log::Level::Error).is_empty());
    assert_names(line, &run);
    assert!(
        line.contains("the engine of this daemon already holds the run"),
        "{line}"
    );
    for part in ["marker", "tried again", "next start"] {
        assert!(!line.contains(part), "{part:?} is in {line:?}");
    }
}

/// R3: the addresses are ordered by the run id, then the space, then the workflow, whatever
/// order the list came in: not as it came, not turned round, and not with the two later keys
/// exchanged.
#[test]
fn the_addresses_are_ordered_by_the_run_id_then_the_space_then_the_workflow() {
    let expected = [
        run_of("zeta", "z", 5),
        run_of("alpha", "z", 6),
        run_of("team", "b", 6),
        run_of("team", "h", 6),
        run_of("alpha", "a", 7),
    ];
    // The order of the store: the newest run id first, then the space and the workflow.
    let listed = [4, 1, 2, 3, 0].map(|at| expected[at].clone());
    assert_eq!(ordered(Ok(listed.to_vec())).unwrap(), expected);

    let mut turned = listed.to_vec();
    turned.reverse();
    assert_eq!(ordered(Ok(turned)).unwrap(), expected);

    assert!(ordered(Ok(Vec::new())).unwrap().is_empty());
}
