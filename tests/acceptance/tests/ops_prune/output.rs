//! Cases 52 to 60: failures, stops and the output (specification, OA12, OE2, OE3, OW2, OW3,
//! OP1 to OP3, ON2, ON7, OS6, section 5.8).

use std::fs;
use std::io::{self, Write};

use pero_contracts::state::RunStatus;
use pero_ops::{CleanupError, DaemonLog, FailureError, KeptRun, StopError};
use pero_state::{BlockReason, PruneError, RunStanding};

use crate::support::{
    LOG, ModeGuard, Out, Proof, SWEPT0, Tmp, assert_stopped_at_no_folder, base, by_age_line,
    context, count_lines, exists, folder, full, head, head_and, is_file, is_folder, is_link, json,
    kept, kept_line, line_at, lines, link, made, mode, r, read, rn, set_mode, state, write,
};

#[test]
fn case_52_a_run_that_cannot_be_removed_is_one_failure_and_the_walk_goes_on() {
    let tmp = Tmp::new();
    // The case needs a file system that honours the permission bits of a folder for the user
    // of the test, and fails at its start for the user 0.
    tmp.fail_for_user_0();
    let store = tmp.store();
    full(&store, &rn(0, 0), RunStatus::Success);
    full(&store, &rn(0, 1), RunStatus::Success);
    let inside = "steps/fetch/output/locked";
    let below_dir = format!("{}/{inside}", tmp.dir(&rn(0, 0)));
    let below_parked = format!("{}/{inside}", tmp.parked(&rn(0, 0)));
    write(&format!("{below_dir}/kept.txt"), b"kept");
    // Declared after `tmp`, so it is dropped, and the mode set back, before the temporary
    // folder removes itself (OT6). A removal moves the folder to its parked name, and a
    // failing product may move it elsewhere in the data root of the test.
    set_mode(&below_dir, 0o755);
    let guard = ModeGuard::set(
        &below_dir,
        &[below_parked.as_str()],
        0o555,
        Some(tmp.root()),
    );
    assert_eq!(mode(&below_dir), 0o555);
    if fs::write(format!("{below_dir}/probe"), b"").is_ok() {
        panic!(
            "a file was written into a folder of the mode 555: the write bit of a folder is not \
             honoured for the user of this test, so case 52 cannot run here and fails"
        );
    }

    let (report, text, lines) = tmp.clean(&tmp.age(), &tmp.ctx()).incomplete();

    assert_eq!(text, "the cleanup is not complete: 1 of its steps failed");
    assert_eq!(report.failed, 1);
    match report.failures.as_slice() {
        [
            FailureError::Run {
                run,
                source: PruneError::RemoveFolder { path, source: _ },
            },
        ] => {
            assert_eq!(run, &rn(0, 0));
            assert_eq!(path, &tmp.parked(&rn(0, 0)));
        }
        other => panic!("the failures are {other:?}"),
    }
    // The walk went on: the second run is gone. The first is gone for every reader, and its
    // parked folder still holds `locked` with its file.
    assert!(!exists(&tmp.dir(&rn(0, 1))));
    assert!(!exists(&tmp.dir(&rn(0, 0))));
    assert!(is_folder(&below_parked));
    assert_eq!(read(&format!("{below_parked}/kept.txt")), b"kept");
    assert_eq!(report.by_age.unwrap().runs, 1);

    let failure = format!(
        "failure: cannot remove the run team/portal-export/{}: cannot remove the folder {}",
        rn(0, 0).run_id,
        tmp.parked(&rn(0, 0))
    );
    let failure_at = line_at(&lines, &failure);
    assert_eq!(count_lines(&lines, "failure: "), 1, "{lines:#?}");
    assert!(failure_at < line_at(&lines, "by age:"), "{lines:#?}");
    // `failures: 1` stands directly before the last line.
    let last = lines.len() - 1;
    assert_eq!(lines.get(last - 1).map(String::as_str), Some("failures: 1"));
    assert!(
        lines
            .get(last)
            .is_some_and(|line| line.starts_with("freed: ")),
        "{lines:#?}"
    );

    // With the mode set back, the sweep of the next cleanup removes what is left.
    assert_eq!(guard.restore(), Some(below_parked.as_str()));
    assert_eq!(mode(&below_parked), 0o755);
    let (report, _) = tmp.clean(&tmp.age(), &tmp.ctx()).ok();
    assert_eq!(report.swept.parked, 1);
    assert_eq!(report.swept.failed, 0);
    assert!(!exists(&tmp.parked(&rn(0, 0))));
}

#[test]
fn case_53_a_regular_file_at_runs_stops_the_cleanup_at_the_sweep() {
    let tmp = Tmp::new();
    write(&tmp.runs(), b"a plain file");
    let seen = tmp.seen();

    let settings = tmp.age();
    let (source, report, lines) = tmp.clean(&settings, &tmp.ctx()).stopped();

    assert_stopped_at_no_folder(&source, &tmp.runs());
    assert_eq!(report.by_age, None);
    assert_eq!(report.by_size, None);
    tmp.assert_unchanged(&seen, "a cleanup that stopped");
    assert_eq!(
        lines,
        head_and(
            &settings,
            &[
                format!("stopped: the entry {} is not a folder", tmp.runs()),
                "freed: 0 bytes".to_owned(),
            ]
        )
    );
}

#[test]
fn case_54_a_link_at_runs_stops_the_cleanup_and_is_not_gone_through() {
    let tmp = Tmp::new();
    let out = Out::new();
    let outside_runs = out.below("runs");
    let outside_run = format!("{outside_runs}/team/portal-export/{}", r(0).run_id);
    write(
        &format!("{outside_run}/run.json"),
        &json(&state(&r(0), RunStatus::Success)),
    );
    write(
        &format!("{outside_run}/context.json"),
        &json(&context(&r(0))),
    );
    folder(tmp.root());
    link(&outside_runs, &tmp.runs());
    let outside = out.picture();
    let seen = tmp.seen();

    let (source, _, _) = tmp.clean(&tmp.age(), &tmp.ctx()).stopped();

    assert_stopped_at_no_folder(&source, &tmp.runs());
    tmp.assert_unchanged(&seen, "a cleanup that stopped");
    out.assert_unchanged(&outside);
}

#[test]
fn case_55_a_regular_file_at_active_stops_the_cleanup() {
    let tmp = Tmp::new();
    tmp.hand(&r(0), RunStatus::Success);
    write(&tmp.active(), b"a plain file");
    let seen = tmp.seen();

    let (source, report, _) = tmp.clean(&tmp.age(), &tmp.ctx()).stopped();

    assert_stopped_at_no_folder(&source, &tmp.active());
    assert_eq!(report.by_age, None);
    tmp.assert_unchanged(&seen, "a cleanup that stopped");
}

#[test]
fn case_56_what_is_not_of_the_layout_is_counted_named_and_left() {
    let tmp = Tmp::new();
    let out = Out::new();
    made(&tmp.store(), &r(0), RunStatus::Success);
    // `OUT/wf` holds a run folder of a finished run, and `OUT/run` is such a folder.
    let outside_wf = out.below("wf");
    let inside_wf = format!("{outside_wf}/{}", rn(0, 1).run_id);
    write(
        &format!("{inside_wf}/run.json"),
        &json(&state(&rn(0, 1), RunStatus::Success)),
    );
    write(
        &format!("{inside_wf}/context.json"),
        &json(&context(&rn(0, 1))),
    );
    let outside_run = out.below("run");
    write(
        &format!("{outside_run}/run.json"),
        &json(&state(&rn(0, 2), RunStatus::Success)),
    );
    write(
        &format!("{outside_run}/context.json"),
        &json(&context(&rn(0, 2))),
    );
    let linked_workflow = format!("{}/team/linked", tmp.runs());
    link(&outside_wf, &linked_workflow);
    let linked_run = tmp.dir(&rn(0, 2));
    link(&outside_run, &linked_run);
    let readme = format!("{}/readme.txt", tmp.runs());
    write(&readme, b"7 bytes");
    let outside = out.picture();
    let seen = tmp.seen();

    let (report, lines) = tmp.clean(&tmp.age(), &tmp.ctx()).ok();

    // The two links and the file are as before, and so is everything they lead to.
    tmp.assert_gone(&seen, &[&tmp.dir(&r(0))], "the cleanup");
    assert!(is_link(&linked_workflow) && is_link(&linked_run) && is_file(&readme));
    out.assert_unchanged(&outside);
    assert_eq!(report.foreign.count, 3);
    assert_eq!(report.foreign.first.as_deref(), Some(readme.as_str()));

    let foreign_at = line_at(&lines, "foreign: ");
    assert_eq!(
        lines.get(foreign_at),
        Some(&format!(
            "foreign: entries=3 first={}/readme.txt",
            tmp.runs()
        ))
    );
    assert!(line_at(&lines, "by age:") < foreign_at, "{lines:#?}");
    assert!(foreign_at < lines.len() - 1, "{lines:#?}");
    assert!(
        lines.last().is_some_and(|line| line.starts_with("freed: ")),
        "{lines:#?}"
    );
}

/// A writer whose `write` always answers an error.
struct Refusing;

impl Write for Refusing {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::other("the writer of the test refuses"))
    }

    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::other("the writer of the test refuses"))
    }
}

#[test]
fn case_57_the_first_line_is_written_before_anything_is_touched() {
    // (a) On Linux, (b) on macOS with a log of the daemon above its bound.
    for on_macos in [false, true] {
        let tmp = Tmp::new();
        base(&tmp.store());
        write(&tmp.log_file(), &lines(50));
        let context = if on_macos {
            tmp.mac(1000, 300)
        } else {
            tmp.ctx()
        };
        let seen = tmp.seen();

        let result = tmp.prune_into(Proof::Inside, &tmp.age(), &context, &mut Refusing);

        let report = match result {
            Err(CleanupError::Stopped {
                source: StopError::Output(_),
                report,
            }) => report,
            other => panic!("the cleanup did not stop at its output: {other:?}"),
        };
        // Unchanged, the log of the daemon included.
        tmp.assert_unchanged(&seen, "a cleanup that could not write its first line");
        let expected = if on_macos {
            DaemonLog::NotReached
        } else {
            DaemonLog::NotKept
        };
        assert_eq!(report.daemon_log, expected);
        assert_eq!(report.by_age, None);
        assert_eq!(report.by_size, None);
    }
}

#[test]
fn case_58_a_control_character_in_a_path_is_written_as_the_replacement_character() {
    let tmp = Tmp::new();
    made(&tmp.store(), &r(0), RunStatus::Success);
    folder(&format!("{}/bad\nname", tmp.runs()));

    let settings = tmp.age();
    let (report, lines) = tmp.clean(&settings, &tmp.ctx()).ok();

    // `HEAD`, the sweep, the time rules, the foreign entry and the last line: a line feed in
    // the output would make a seventh.
    assert_eq!(lines.len(), 6, "{lines:#?}");
    assert_eq!(lines.get(..2), Some(head(&settings).as_slice()));
    assert_eq!(lines.get(2).map(String::as_str), Some(SWEPT0));
    assert_eq!(lines.get(3), Some(&by_age_line(&report.by_age.unwrap())));
    assert_eq!(
        lines.get(4),
        Some(&format!(
            "foreign: entries=1 first={}/bad\u{FFFD}name",
            tmp.runs()
        ))
    );
    assert!(
        lines.get(5).is_some_and(|line| line.starts_with("freed: ")),
        "{lines:#?}"
    );
    assert_eq!(report.foreign.count, 1);
}

#[test]
fn case_59_the_report_names_twenty_runs_and_counts_all() {
    let tmp = Tmp::new();
    for minute in 0..=24 {
        tmp.hand(&rn(0, minute), RunStatus::Running);
    }
    let seen = tmp.seen();

    let (report, lines) = tmp.clean(&tmp.age(), &tmp.ctx()).ok();

    tmp.assert_unchanged(&seen, "the cleanup");
    let by_age = report.by_age.unwrap();
    assert_eq!(by_age.kept, kept(0, 25, 0, 0));
    let expected: Vec<KeptRun> = (0..20)
        .map(|minute| KeptRun {
            run: rn(0, minute),
            standing: RunStanding::Unfinished {
                status: RunStatus::Running,
            },
        })
        .collect();
    assert_eq!(report.noted, expected);
    assert_eq!(count_lines(&lines, "kept: "), 20, "{lines:#?}");
    let expected_lines: Vec<String> = (0..20)
        .map(|minute| {
            kept_line(
                &rn(0, minute),
                "not finished (running) and without a marker",
            )
        })
        .collect();
    let found: Vec<String> = lines
        .iter()
        .filter(|line| line.starts_with("kept: "))
        .cloned()
        .collect();
    assert_eq!(found, expected_lines);
}

#[test]
fn case_60_a_link_at_the_steps_of_a_run_blocks_its_logs_and_is_not_gone_through() {
    let tmp = Tmp::new();
    let out = Out::new();
    tmp.hand(&r(20), RunStatus::Success);
    let outside_steps = out.below("steps");
    write(&format!("{outside_steps}/fetch/attempt-1.log"), LOG);
    link(&outside_steps, &tmp.steps(&r(20)));
    let outside = out.picture();
    let seen = tmp.seen();

    let (report, lines) = tmp.clean(&tmp.age(), &tmp.ctx()).ok();

    tmp.assert_unchanged(&seen, "the cleanup");
    out.assert_unchanged(&outside);
    let by_age = report.by_age.unwrap();
    assert_eq!(by_age.kept, kept(0, 0, 1, 0));
    assert_eq!(by_age.logs, 0);
    assert_eq!(
        report.noted,
        vec![KeptRun {
            run: r(20),
            standing: RunStanding::Blocked {
                path: tmp.steps(&r(20)),
                reason: BlockReason::NotAFolder,
            },
        }]
    );
    let line = format!(
        "kept: team/portal-export/{}: blocked by {}: not a folder",
        r(20).run_id,
        tmp.steps(&r(20))
    );
    assert!(lines.contains(&line), "{lines:#?}");
    assert_eq!(count_lines(&lines, "kept: "), 1, "{lines:#?}");
}
