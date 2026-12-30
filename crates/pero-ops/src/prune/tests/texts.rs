//! Case 88: the private texts of the report and of the errors.

use std::io;

use pero_contracts::Duration;
use pero_contracts::state::RunStatus;
use pero_state::{BlockReason, ForeignEntries, PruneError, RunStanding, TreeSize};

use super::script::{run, text_of};
use crate::prune::error::shortfall;
use crate::prune::report::{
    address, chain, daemon_log_line, failure_line, foreign_line, kept_line, line, rules_line,
    stopped_line, yielded_line,
};
use crate::{
    BySize, CleanupError, DaemonLog, FailureError, KeptCounts, PruneReport, StopError, Swept,
};

fn report(failed: u64, by_size: Option<(bool, bool)>) -> PruneReport {
    PruneReport {
        daemon_log: DaemonLog::NotKept,
        swept: Swept::default(),
        by_age: None,
        by_size: by_size.map(|(met, yielded)| BySize {
            limit: 1,
            before: TreeSize::default(),
            visited: 0,
            runs: 0,
            freed: TreeSize::default(),
            after: 2,
            met,
            yielded,
            kept: KeptCounts::default(),
        }),
        foreign: ForeignEntries::default(),
        noted: Vec::new(),
        failures: Vec::new(),
        failed,
    }
}

#[test]
fn case_88_the_four_texts_of_a_cleanup_that_is_not_complete() {
    let text = |failed, by_size| {
        let report = report(failed, by_size);
        assert!(!report.is_complete());
        CleanupError::Incomplete {
            report: Box::new(report),
        }
        .to_string()
    };
    assert_eq!(
        text(3, None),
        "the cleanup is not complete: 3 of its steps failed"
    );
    assert_eq!(
        text(1, Some((true, false))),
        "the cleanup is not complete: 1 of its steps failed"
    );
    assert_eq!(
        text(0, Some((false, false))),
        "the cleanup is not complete: the size rule is not met"
    );
    assert_eq!(
        text(3, Some((false, false))),
        "the cleanup is not complete: 3 of its steps failed, and the size rule is not met"
    );
    assert_eq!(
        text(0, Some((false, true))),
        "the cleanup is not complete: the size rule was left to another cleanup"
    );
    assert_eq!(
        text(2, Some((false, true))),
        "the cleanup is not complete: 2 of its steps failed, and the size rule was left to \
         another cleanup"
    );
    assert_eq!(shortfall(&report(0, Some((true, false)))), "");
    assert!(report(0, Some((true, false))).is_complete());
    assert!(report(0, None).is_complete());
}

#[test]
fn case_88_the_address_of_a_run_and_the_line_of_a_pass_that_yielded() {
    let run = run(100, 7);
    assert_eq!(address(&run), "team/export/2026-12-10T03-00-00Z_0007");
    assert_eq!(address(&run), text_of(&run));
    assert_eq!(
        yielded_line(&run),
        "yielded: team/export/2026-12-10T03-00-00Z_0007: gone since it was listed; the size rule \
         is left to the cleanup that removes at the same time"
    );
}

#[test]
fn case_88_the_causes_of_an_error_are_joined_and_a_control_character_is_replaced() {
    let failure = FailureError::Run {
        run: run(100, 0),
        source: PruneError::RemoveFolder {
            path: "/d/runs/bad\nname".to_owned(),
            source: io::Error::other("the first cause\tof all"),
        },
    };
    // A chain of two causes.
    assert_eq!(
        chain(&failure),
        "cannot remove the run team/export/2026-12-10T03-00-00Z_0000: cannot remove the folder \
         /d/runs/bad\nname: the first cause\tof all"
    );
    assert_eq!(
        failure_line(&failure),
        format!("failure: {}", chain(&failure))
    );
    // The line as it is written: one line feed, at its end.
    assert_eq!(
        line(&failure_line(&failure)),
        "failure: cannot remove the run team/export/2026-12-10T03-00-00Z_0000: cannot remove the \
         folder /d/runs/bad\u{fffd}name: the first cause\u{fffd}of all\n"
    );
    assert_eq!(
        line("a\r\n\u{85}\u{7f}b\u{0}"),
        "a\u{fffd}\u{fffd}\u{fffd}\u{fffd}b\u{fffd}\n"
    );
    assert_eq!(line("ä ö/ü"), "ä ö/ü\n");

    // A stop: the message of the cause of the stop and of its causes.
    let stop = StopError::Output(io::Error::other("the pipe is closed"));
    assert_eq!(
        stopped_line(&stop),
        "stopped: cannot write the report: the pipe is closed"
    );
    let stop = StopError::Store(PruneError::NotAFolder {
        path: "/d/runs".to_owned(),
    });
    assert_eq!(
        stopped_line(&stop),
        "stopped: the entry /d/runs is not a folder"
    );
}

#[test]
fn case_88_the_reason_of_a_run_that_was_kept() {
    let run = run(100, 0);
    let reason = |standing: RunStanding| {
        let text = kept_line(&run, &standing).unwrap();
        text.strip_prefix("kept: team/export/2026-12-10T03-00-00Z_0000: ")
            .unwrap()
            .to_owned()
    };
    for (status, text) in [
        (RunStatus::Queued, "queued"),
        (RunStatus::Running, "running"),
        (RunStatus::NeedsAttention, "needs_attention"),
    ] {
        assert_eq!(
            reason(RunStanding::Unfinished { status }),
            format!("not finished ({text}) and without a marker")
        );
    }
    for (block, text) in [
        (BlockReason::NotAFolder, "not a folder"),
        (BlockReason::NotAFile, "not a regular file"),
        (
            BlockReason::NewerFormat,
            "a format that this version of Pero does not read",
        ),
        (BlockReason::Misplaced, "the run state of another run"),
    ] {
        assert_eq!(
            reason(RunStanding::Blocked {
                path: "/d/runs/x".to_owned(),
                reason: block
            }),
            format!("blocked by /d/runs/x: {text}")
        );
    }
    assert_eq!(reason(RunStanding::Leftover), "no run state");
    assert_eq!(
        reason(RunStanding::Damaged {
            path: "/d/run.json".to_owned()
        }),
        "a run state that cannot be read"
    );
    // A run that is never noted has no line.
    assert_eq!(kept_line(&run, &RunStanding::Marked), None);
    assert_eq!(kept_line(&run, &RunStanding::Absent), None);
}

#[test]
fn the_lines_of_the_rules_of_the_log_and_of_what_is_foreign() {
    assert_eq!(
        rules_line(None, None, None),
        "rules: keep_logs=none keep_runs=none max_size_bytes=none"
    );
    assert_eq!(
        rules_line(
            Some(Duration::from_secs(45)),
            Some(Duration::from_secs(129_600)),
            Some(104_857_600)
        ),
        "rules: keep_logs=45s keep_runs=36h max_size_bytes=104857600"
    );
    assert_eq!(daemon_log_line(DaemonLog::NotKept), None);
    assert_eq!(daemon_log_line(DaemonLog::NotReached), None);
    assert_eq!(
        daemon_log_line(DaemonLog::Absent).as_deref(),
        Some("daemon log: none")
    );
    assert_eq!(
        daemon_log_line(DaemonLog::Within { bytes: 12 }).as_deref(),
        Some("daemon log: 12 bytes, not trimmed")
    );
    assert_eq!(
        daemon_log_line(DaemonLog::Trimmed {
            before: 2_000,
            after: 280
        })
        .as_deref(),
        Some("daemon log: trimmed from 2000 to 280 bytes")
    );
    assert_eq!(
        daemon_log_line(DaemonLog::Refused).as_deref(),
        Some("daemon log: not trimmed")
    );
    assert_eq!(foreign_line(&ForeignEntries::default()), None);
    assert_eq!(
        foreign_line(&ForeignEntries {
            count: 3,
            first: Some("/d/runs/readme.txt".to_owned())
        })
        .as_deref(),
        Some("foreign: entries=3 first=/d/runs/readme.txt")
    );
}
