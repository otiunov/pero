//! Cases 26 to 43: the time rules, the sweep, and what is never removed (specification, OA1
//! to OA13, OW1, OW2, ON1 to ON8, section 7).

use pero_contracts::state::RunStatus;
use pero_ops::{DaemonLog, KeptCounts, KeptRun, Swept};
use pero_state::{BlockReason, ForeignEntries, RunStanding};

use crate::support::{
    DAY, SWEPT0, Tmp, after, assert_above_one_byte, assert_weight, at, base, before, by_age_line,
    by_size_line, count_lines, folder, full, head_and, is_empty_folder, is_file, is_folder,
    json, kept, kept_line, line_at, made, millis_after, now, r, rn, rr, state, sum, t0, weight,
    weight_below, write,
};

#[test]
fn case_26_the_time_rules_remove_an_old_run_and_the_logs_of_a_younger_one() {
    let tmp = Tmp::new();
    base(&tmp.store());
    // What lies at the top of the data root beside `runs` and `active` is not the cleanup's.
    write(&format!("{}/pero.sock", tmp.root()), b"abc");
    write(&format!("{}/notes/note.txt", tmp.root()), b"a note");
    write(
        &format!("{}/workflows/team/portal-export/record.json", tmp.root()),
        b"{\"some\": \"bytes\"}",
    );
    let w0 = weight(&tmp.dir(&r(0)));
    let lg = weight(&tmp.log_of(&r(20)));
    assert_eq!(w0.entries, 8);
    let seen = tmp.seen();

    let (report, lines) = tmp.clean(&tmp.age(), &tmp.ctx()).ok();

    tmp.assert_gone(
        &seen,
        &[&tmp.dir(&r(0)), &tmp.log_of(&r(20))],
        "the cleanup",
    );
    let by_age = report.by_age.unwrap();
    assert_eq!((by_age.visited, by_age.runs, by_age.logs), (3, 1, 1));
    assert_weight(by_age.freed_runs, w0, "the run folder that was removed");
    assert_weight(by_age.freed_logs, lg, "the log that was removed");
    assert_eq!(by_age.kept, KeptCounts::default());
    assert_eq!(report.by_size, None);
    assert_eq!(report.swept, Swept::default());
    assert_eq!(report.daemon_log, DaemonLog::NotKept);
    assert_eq!(report.foreign, ForeignEntries::default());
    assert!(report.noted.is_empty(), "{:?}", report.noted);
    assert!(report.failures.is_empty(), "{:?}", report.failures);
    assert_eq!(report.failed, 0);
    assert!(report.is_complete());
    assert_weight(report.freed(), sum(w0, lg), "everything that was freed");

    let freed = by_age.freed_runs.on_disk + by_age.freed_logs.on_disk;
    assert_eq!(freed, report.freed_bytes());
    assert_eq!(
        lines,
        vec![
            format!("cleanup of {} at 2027-03-20T03:00:00.000Z", tmp.root()),
            "rules: keep_logs=30d keep_runs=90d max_size_bytes=none".to_owned(),
            SWEPT0.to_owned(),
            format!(
                "by age: visited=3 runs=1 logs=1 freed={freed} active=0 unfinished=0 blocked=0 \
                 unusable=0"
            ),
            format!("freed: {freed} bytes"),
        ]
    );
}

#[test]
fn case_27_a_run_falls_under_a_rule_when_its_end_is_exactly_the_rule_before_now() {
    let tmp = Tmp::new();
    let (a, b, c, d) = (rn(0, 0), rn(0, 1), rn(0, 2), rn(0, 3));
    tmp.hand_state(&a, t0(), before(now(), 90 * DAY));
    tmp.hand_state(&b, t0(), millis_after(before(now(), 90 * DAY), 1));
    tmp.hand_state(&c, t0(), before(now(), 30 * DAY));
    tmp.hand_log(&c);
    tmp.hand_state(&d, t0(), millis_after(before(now(), 30 * DAY), 1));
    tmp.hand_log(&d);

    let seen = tmp.seen();
    let settings = tmp.rules(Some("30d"), None, None);
    let (report, _) = tmp.clean(&settings, &tmp.ctx()).ok();
    tmp.assert_gone(&seen, &[&tmp.log_of(&c)], "the cleanup by keep_logs");
    let by_age = report.by_age.unwrap();
    assert_eq!((by_age.runs, by_age.logs), (0, 1));

    let seen = tmp.seen();
    let settings = tmp.rules(None, Some("90d"), None);
    let (report, _) = tmp.clean(&settings, &tmp.ctx()).ok();
    tmp.assert_gone(&seen, &[&tmp.dir(&a)], "the cleanup by keep_runs");
    let by_age = report.by_age.unwrap();
    assert_eq!((by_age.runs, by_age.logs), (1, 0));
}

#[test]
fn case_28_the_walk_ends_at_the_first_run_whose_id_is_too_young() {
    let tmp = Tmp::new();
    let store = tmp.store();
    for day in [69, 70, 71, 72] {
        full(&store, &r(day), RunStatus::Success);
    }
    let seen = tmp.seen();

    let settings = tmp.rules(Some("30d"), None, None);
    let (report, _) = tmp.clean(&settings, &tmp.ctx()).ok();

    tmp.assert_gone(&seen, &[&tmp.log_of(&r(69))], "the cleanup");
    // `r(70)` was examined and left: its end is not past the rule. The walk ended at `r(71)`.
    let by_age = report.by_age.unwrap();
    assert_eq!((by_age.visited, by_age.runs, by_age.logs), (2, 0, 1));
}

#[test]
fn case_29_a_rule_counts_from_the_end_of_a_run_and_not_from_its_start() {
    let tmp = Tmp::new();
    // Ended 5 days ago, and 50 days ago; both began 100 days ago.
    tmp.hand_state(&rn(0, 0), t0(), after(t0(), 95 * DAY));
    tmp.hand_log(&rn(0, 0));
    tmp.hand_state(&rn(0, 1), t0(), after(t0(), 50 * DAY));
    tmp.hand_log(&rn(0, 1));
    let seen = tmp.seen();

    let (report, _) = tmp.clean(&tmp.age(), &tmp.ctx()).ok();

    tmp.assert_gone(&seen, &[&tmp.log_of(&rn(0, 1))], "the cleanup");
    let by_age = report.by_age.unwrap();
    assert_eq!((by_age.visited, by_age.runs, by_age.logs), (2, 0, 1));
}

#[test]
fn case_30_the_start_time_stands_for_the_end_of_a_finished_run_that_has_none() {
    let tmp = Tmp::new();
    tmp.hand_without_end(&r(0), RunStatus::Failed);
    tmp.hand_without_end(&r(20), RunStatus::Failed);
    tmp.hand_log(&r(20));
    tmp.hand_without_end(&r(70), RunStatus::Failed);
    tmp.hand_log(&r(70));
    let seen = tmp.seen();

    let (report, _) = tmp.clean(&tmp.age(), &tmp.ctx()).ok();

    tmp.assert_gone(
        &seen,
        &[&tmp.dir(&r(0)), &tmp.log_of(&r(20)), &tmp.log_of(&r(70))],
        "the cleanup",
    );
    let by_age = report.by_age.unwrap();
    assert_eq!((by_age.visited, by_age.runs, by_age.logs), (3, 1, 2));
}

#[test]
fn case_31_a_run_state_with_an_old_time_never_makes_a_run_go_earlier_than_its_id_allows() {
    let tmp = Tmp::new();
    let long_ago = before(t0(), 200 * DAY);
    let (x, y) = (r(60), r(80));
    tmp.hand_state(&x, long_ago, long_ago);
    tmp.hand_log(&x);
    tmp.hand_state(&y, long_ago, long_ago);
    tmp.hand_log(&y);
    let seen = tmp.seen();

    let (report, _) = tmp.clean(&tmp.age(), &tmp.ctx()).ok();

    // The run id of `x` is past 30 days and not past 90: its log goes and its folder stays.
    tmp.assert_gone(&seen, &[&tmp.log_of(&x)], "the cleanup");
    assert!(is_folder(&tmp.dir(&x)));
    // `y` is not examined: its run id is too young for both rules.
    let by_age = report.by_age.unwrap();
    assert_eq!((by_age.visited, by_age.runs, by_age.logs), (1, 0, 1));
}

/// The start of the cases 32 and 33.
fn two_runs_and_two_folders_without_a_run_state(tmp: &Tmp) {
    let store = tmp.store();
    full(&store, &r(0), RunStatus::Success);
    full(&store, &r(20), RunStatus::Failed);
    tmp.empty(&r(1));
    tmp.damaged(&r(2));
}

#[test]
fn case_32_keep_logs_never_touches_a_run_folder_without_a_usable_run_state() {
    let tmp = Tmp::new();
    two_runs_and_two_folders_without_a_run_state(&tmp);
    let seen = tmp.seen();

    let settings = tmp.rules(Some("30d"), None, None);
    let (report, lines) = tmp.clean(&settings, &tmp.ctx()).ok();

    tmp.assert_gone(
        &seen,
        &[&tmp.log_of(&r(0)), &tmp.log_of(&r(20))],
        "the cleanup",
    );
    let by_age = report.by_age.unwrap();
    assert_eq!((by_age.visited, by_age.runs, by_age.logs), (4, 0, 2));
    assert_eq!(by_age.kept, kept(0, 0, 0, 2));
    assert_eq!(
        report.noted,
        vec![
            KeptRun {
                run: r(1),
                standing: RunStanding::Leftover
            },
            KeptRun {
                run: r(2),
                standing: RunStanding::Damaged {
                    path: tmp.run(&r(2))
                }
            },
        ]
    );
    let leftover = "kept: team/portal-export/2026-12-11T03-00-00Z_0000: no run state";
    let damaged =
        "kept: team/portal-export/2026-12-12T03-00-00Z_0000: a run state that cannot be read";
    assert_eq!(kept_line(&r(1), "no run state"), leftover);
    let by_age_at = line_at(&lines, "by age:");
    assert!(line_at(&lines, leftover) < by_age_at, "{lines:#?}");
    assert!(line_at(&lines, damaged) < by_age_at, "{lines:#?}");
    assert!(
        line_at(&lines, leftover) < line_at(&lines, damaged),
        "{lines:#?}"
    );
    assert_eq!(count_lines(&lines, "kept: "), 2, "{lines:#?}");
    assert!(lines.contains(&leftover.to_owned()), "{lines:#?}");
    assert!(lines.contains(&damaged.to_owned()), "{lines:#?}");
}

#[test]
fn case_33_keep_runs_removes_a_run_folder_without_a_usable_run_state() {
    let tmp = Tmp::new();
    two_runs_and_two_folders_without_a_run_state(&tmp);
    let seen = tmp.seen();

    let settings = tmp.rules(None, Some("90d"), None);
    let (report, lines) = tmp.clean(&settings, &tmp.ctx()).ok();

    // `r(20)` keeps its log: the walk ended at it.
    tmp.assert_gone(
        &seen,
        &[&tmp.dir(&r(0)), &tmp.dir(&r(1)), &tmp.dir(&r(2))],
        "the cleanup",
    );
    assert!(is_file(&tmp.log_of(&r(20))));
    let by_age = report.by_age.unwrap();
    assert_eq!((by_age.visited, by_age.runs, by_age.logs), (3, 3, 0));
    assert!(report.noted.is_empty(), "{:?}", report.noted);
    assert_eq!(count_lines(&lines, "kept: "), 0, "{lines:#?}");
}

#[test]
fn case_34_keep_logs_that_is_longer_than_keep_runs_is_no_error_and_never_acts() {
    let tmp = Tmp::new();
    let store = tmp.store();
    for day in [0, 20, 80] {
        full(&store, &r(day), RunStatus::Success);
    }
    let seen = tmp.seen();

    let settings = tmp.rules(Some("90d"), Some("30d"), None);
    let (report, lines) = tmp.clean(&settings, &tmp.ctx()).ok();

    tmp.assert_gone(
        &seen,
        &[&tmp.dir(&r(0)), &tmp.dir(&r(20))],
        "the cleanup",
    );
    let by_age = report.by_age.unwrap();
    assert_eq!((by_age.visited, by_age.runs, by_age.logs), (2, 2, 0));
    assert_eq!(
        lines.get(1).map(String::as_str),
        Some("rules: keep_logs=90d keep_runs=30d max_size_bytes=none")
    );
}

#[test]
fn case_35_every_standing_is_met_by_the_time_rules_as_the_specification_says() {
    let tmp = Tmp::new();
    let store = tmp.store();
    full(&store, &rn(0, 0), RunStatus::Success);
    made(&store, &rn(0, 1), RunStatus::Running);
    tmp.hand(&rn(0, 2), RunStatus::Running);
    tmp.empty(&rn(0, 3));
    tmp.damaged(&rn(0, 4));
    tmp.newer(&rn(0, 5));
    write(
        &tmp.run(&rn(0, 6)),
        &json(&state(&rn(0, 7), RunStatus::Success)),
    );
    folder(&tmp.run(&rn(0, 8)));
    assert!(is_file(&tmp.marker(&rn(0, 1))));
    let seen = tmp.seen();

    let (report, lines) = tmp.clean(&tmp.age(), &tmp.ctx()).ok();

    tmp.assert_gone(
        &seen,
        &[
            &tmp.dir(&rn(0, 0)),
            &tmp.dir(&rn(0, 3)),
            &tmp.dir(&rn(0, 4)),
        ],
        "the cleanup",
    );
    let by_age = report.by_age.unwrap();
    assert_eq!((by_age.visited, by_age.runs), (8, 3));
    assert_eq!(by_age.kept, kept(1, 1, 3, 0));
    let blocked = |minute: u64, reason: BlockReason| KeptRun {
        run: rn(0, minute),
        standing: RunStanding::Blocked {
            path: tmp.run(&rn(0, minute)),
            reason,
        },
    };
    assert_eq!(
        report.noted,
        vec![
            KeptRun {
                run: rn(0, 2),
                standing: RunStanding::Unfinished {
                    status: RunStatus::Running
                }
            },
            blocked(5, BlockReason::NewerFormat),
            blocked(6, BlockReason::Misplaced),
            blocked(8, BlockReason::NotAFile),
        ]
    );
    assert!(report.is_complete());
    assert_eq!(report.failed, 0);

    // Four `kept:` lines, in the order of the walk, before the line `by age:`.
    let expected = [
        kept_line(
            &rn(0, 2),
            "not finished (running) and without a marker",
        ),
        kept_line(
            &rn(0, 5),
            &format!(
                "blocked by {}: a format that this version of Pero does not read",
                tmp.run(&rn(0, 5))
            ),
        ),
        kept_line(
            &rn(0, 6),
            &format!(
                "blocked by {}: the run state of another run",
                tmp.run(&rn(0, 6))
            ),
        ),
        kept_line(
            &rn(0, 8),
            &format!("blocked by {}: not a regular file", tmp.run(&rn(0, 8))),
        ),
    ];
    let found: Vec<&String> = lines
        .iter()
        .filter(|line| line.starts_with("kept: "))
        .collect();
    assert_eq!(found, expected.iter().collect::<Vec<_>>(), "{lines:#?}");
    let by_age_at = line_at(&lines, "by age:");
    for line in &expected {
        assert!(line_at(&lines, line) < by_age_at, "{lines:#?}");
    }
    assert_eq!(lines.get(by_age_at), Some(&by_age_line(&by_age)));
}

#[test]
fn case_36_nothing_of_a_run_with_a_marker_is_removed_by_any_rule() {
    let tmp = Tmp::new();
    let store = tmp.store();
    // A run of the built-in workflow, as it stands while its step works.
    let own = rr("system", "prune", 0);
    full(&store, &own, RunStatus::Running);
    // A finished run state and an empty run folder, each with a marker.
    full(&store, &rn(0, 1), RunStatus::Success);
    tmp.hand_marker(&rn(0, 1));
    tmp.empty(&rn(0, 2));
    tmp.hand_marker(&rn(0, 2));
    assert!(is_file(&tmp.marker(&own)));
    let seen = tmp.seen();

    let (report, lines) = tmp.clean(&tmp.age(), &tmp.ctx()).ok();
    tmp.assert_unchanged(&seen, "the cleanup by the time rules");
    let by_age = report.by_age.unwrap();
    assert_eq!((by_age.visited, by_age.runs, by_age.logs), (3, 0, 0));
    assert_eq!(by_age.kept, kept(3, 0, 0, 0));
    assert!(report.noted.is_empty(), "{:?}", report.noted);
    assert_eq!(count_lines(&lines, "kept: "), 0, "{lines:#?}");

    // The size rule of 1 byte can never be met here; the case needs a size above 1 byte.
    assert_above_one_byte(tmp.size().on_disk);
    let settings = tmp.rules(Some("30d"), Some("90d"), Some(1));
    let (report, _, _) = tmp.clean(&settings, &tmp.ctx()).incomplete();
    tmp.assert_unchanged(&seen, "the cleanup by the size rule");
    let by_size = report.by_size.unwrap();
    assert_eq!((by_size.visited, by_size.runs), (3, 0));
    assert!(!by_size.met);
    assert!(!by_size.yielded);
    assert_eq!(by_size.kept, kept(3, 0, 0, 0));
    assert_eq!(report.failed, 0);
}

#[test]
fn case_37_a_young_folder_without_a_run_state_stays_whatever_the_rule() {
    let tmp = Tmp::new();
    let old_folder = at(before(now(), 61 * 60), 0);
    let young_folder = at(before(now(), 30 * 60), 0);
    let f = at(before(now(), 2 * 60), 0);
    let g = at(before(now(), 2 * 60), 1);
    tmp.empty(&old_folder);
    tmp.empty(&young_folder);
    tmp.hand_state(&f, before(now(), 2 * 60), before(now(), 61));
    tmp.hand_state(&g, before(now(), 2 * 60), before(now(), 59));
    let seen = tmp.seen();

    let settings = tmp.rules(None, Some("60s"), None);
    let (report, lines) = tmp.clean(&settings, &tmp.ctx()).ok();

    tmp.assert_gone(
        &seen,
        &[&tmp.dir(&old_folder), &tmp.dir(&f)],
        "the cleanup",
    );
    // The empty folder of 30 minutes stays, though its run id is past the rule: the store
    // leaves a folder without a run state alone for an hour. `g` ended 59 seconds ago.
    assert!(is_empty_folder(&tmp.dir(&young_folder)));
    assert!(is_folder(&tmp.dir(&g)));
    let by_age = report.by_age.unwrap();
    assert_eq!((by_age.visited, by_age.runs), (4, 2));
    assert_eq!(by_age.kept, kept(0, 0, 0, 1));
    assert_eq!(
        report.noted,
        vec![KeptRun {
            run: young_folder.clone(),
            standing: RunStanding::Leftover
        }]
    );
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.starts_with("kept: "))
            .collect::<Vec<_>>(),
        vec![&kept_line(&young_folder, "no run state")]
    );
}

#[test]
fn case_38_the_walk_asks_for_the_next_page_after_a_thousand_runs() {
    let tmp = Tmp::new();
    let folders: Vec<String> = (0..=1000)
        .map(|minute| {
            tmp.empty(&rn(0, minute));
            tmp.dir(&rn(0, minute))
        })
        .collect();
    full(&tmp.store(), &r(80), RunStatus::Success);
    let seen = tmp.seen();

    let settings = tmp.rules(None, Some("90d"), None);
    let (report, _) = tmp.clean(&settings, &tmp.ctx()).ok();

    // The 1 001 folders are gone; `WF` and `DIR(r(80))` are as before.
    let gone: Vec<&str> = folders.iter().map(String::as_str).collect();
    tmp.assert_gone(&seen, &gone, "the cleanup");
    assert!(is_folder(&tmp.wf()));
    let by_age = report.by_age.unwrap();
    assert_eq!((by_age.visited, by_age.runs), (1001, 1001));
    assert_eq!(by_age.freed_runs.entries, 1001);
}

#[test]
fn case_39_the_walk_goes_over_every_workflow_and_leaves_their_folders() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let old = [
        rr("team", "portal-export", 0),
        rr("team", "billing", 1),
        rr("sandbox", "nightly", 2),
    ];
    for run in &old {
        full(&store, run, RunStatus::Success);
    }
    full(&store, &rr("sandbox", "nightly", 80), RunStatus::Success);
    let seen = tmp.seen();

    let (report, _) = tmp.clean(&tmp.age(), &tmp.ctx()).ok();

    let gone: Vec<String> = old.iter().map(|run| tmp.dir(run)).collect();
    let gone: Vec<&str> = gone.iter().map(String::as_str).collect();
    tmp.assert_gone(&seen, &gone, "the cleanup");
    assert!(is_empty_folder(&format!("{}/team/portal-export", tmp.runs())));
    assert!(is_empty_folder(&format!("{}/team/billing", tmp.runs())));
    assert_eq!(report.by_age.unwrap().runs, 3);
}

#[test]
fn case_40_a_second_cleanup_finds_nothing_to_do_and_no_trace_of_the_first() {
    let tmp = Tmp::new();
    base(&tmp.store());
    let seen = tmp.seen();

    tmp.clean(&tmp.age(), &tmp.ctx()).ok();
    // Nothing below `ROOT` says that a cleanup ran.
    tmp.assert_gone(
        &seen,
        &[&tmp.dir(&r(0)), &tmp.log_of(&r(20))],
        "the first cleanup",
    );
    let seen = tmp.seen();

    let (report, lines) = tmp.clean(&tmp.age(), &tmp.ctx()).ok();
    tmp.assert_unchanged(&seen, "the second cleanup");
    // `r(20)` has no log left, which changes no count.
    let by_age = report.by_age.unwrap();
    assert_eq!((by_age.visited, by_age.runs, by_age.logs), (2, 0, 0));
    assert_eq!(lines.last().map(String::as_str), Some("freed: 0 bytes"));
}

#[test]
fn case_41_with_no_rule_set_no_run_folder_and_no_log_is_removed() {
    let tmp = Tmp::new();
    base(&tmp.store());
    let seen = tmp.seen();

    let settings = tmp.rules(None, None, None);
    let (report, lines) = tmp.clean(&settings, &tmp.ctx()).ok();

    tmp.assert_unchanged(&seen, "a cleanup without a rule");
    assert_eq!(report.by_age, None);
    assert_eq!(report.by_size, None);
    assert_eq!(
        lines,
        vec![
            format!("cleanup of {} at 2027-03-20T03:00:00.000Z", tmp.root()),
            "rules: keep_logs=none keep_runs=none max_size_bytes=none".to_owned(),
            SWEPT0.to_owned(),
            "freed: 0 bytes".to_owned(),
        ]
    );
}

#[test]
fn case_42_every_cleanup_begins_with_the_sweep_whatever_the_rules() {
    let tmp = Tmp::new();
    made(&tmp.store(), &r(80), RunStatus::Success);
    let parked = tmp.parked(&r(0));
    write(&format!("{parked}/file.txt"), b"12345");
    let old_temporary = tmp.temporary_marker(&r(0));
    write(&old_temporary, b"");
    let young_temporary = tmp.temporary_marker(&at(before(now(), 10 * 60), 0));
    write(&young_temporary, b"");
    let p = sum(weight(&parked), weight(&old_temporary));
    let seen = tmp.seen();

    let settings = tmp.rules(None, None, None);
    let (report, lines) = tmp.clean(&settings, &tmp.ctx()).ok();

    tmp.assert_gone(&seen, &[&parked, &old_temporary], "the sweep");
    assert!(is_file(&young_temporary));
    assert_eq!(
        (
            report.swept.parked,
            report.swept.temporary,
            report.swept.failed
        ),
        (1, 1, 0)
    );
    assert_weight(report.swept.freed, p, "what the sweep freed");
    let freed = report.swept.freed.on_disk;
    assert_eq!(report.freed_bytes(), freed);
    assert_eq!(
        lines,
        head_and(
            &settings,
            &[
                format!("swept: parked=1 temporary=1 freed={freed} failed=0"),
                format!("freed: {freed} bytes"),
            ]
        )
    );
}

#[test]
fn case_43_a_run_that_is_created_while_the_cleanup_works_is_reached_by_no_rule() {
    let tmp = Tmp::new();
    let q = at(now(), 0);
    let e = at(now(), 1);
    let f = at(before(now(), 1), 0);
    let g = at(before(now(), 1), 1);
    made(&tmp.store(), &q, RunStatus::Queued);
    tmp.empty(&e);
    tmp.hand_state(&f, before(now(), 1), before(now(), 1));
    tmp.hand_state(&g, before(now(), 1), millis_after(now(), -999));
    tmp.sync_run(&g);
    assert!(is_file(&tmp.marker(&q)));
    let seen = tmp.seen();

    // A time rule of one second: `f` ended a second ago, `g` 999 milliseconds ago, and the
    // walk ends at the runs of `NOW`.
    let settings = tmp.rules(None, Some("1s"), None);
    let (report, _) = tmp.clean(&settings, &tmp.ctx()).ok();
    tmp.assert_gone(&seen, &[&tmp.dir(&f)], "the cleanup by keep_runs");
    let by_age = report.by_age.unwrap();
    assert_eq!((by_age.visited, by_age.runs), (2, 1));
    let seen = tmp.seen();

    // The size rule meets the run that is being created with its marker, and the folder that
    // has no run state yet as a young leftover, and keeps both. The case needs a size that
    // stays above 1 byte when `g` is gone.
    assert_above_one_byte(
        weight_below(&tmp.runs())
            .on_disk
            .saturating_sub(weight(&tmp.dir(&g)).on_disk),
    );
    let settings = tmp.rules(None, None, Some(1));
    let (report, _, lines) = tmp.clean(&settings, &tmp.ctx()).incomplete();
    tmp.assert_gone(&seen, &[&tmp.dir(&g)], "the cleanup by the size rule");
    assert!(is_folder(&tmp.dir(&q)));
    assert!(is_empty_folder(&tmp.dir(&e)));
    let by_size = report.by_size.unwrap();
    assert_eq!((by_size.visited, by_size.runs), (3, 1));
    assert!(!by_size.met);
    assert_eq!(by_size.kept, kept(1, 0, 0, 1));
    assert_eq!(
        lines.get(line_at(&lines, "by size:")),
        Some(&by_size_line(&by_size))
    );
}
