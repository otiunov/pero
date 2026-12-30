//! Cases 25 to 39: removing a run (specification, PR1 to PR8, PZ4, PK2, PK3, PN1 to PN6,
//! section 9).

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use pero_contracts::Timestamp;
use pero_contracts::state::RunStatus;
use pero_state::{
    BlockReason, HistoryStore, LogStore, LogsRemoval, PruneStore, ReadLogError, ReadStateError,
    RunRemoval, RunStanding, RunStore, Take,
};

use crate::scenes::{InTheWay, blocked_three, blocked_three_standings, five, in_the_way};
use crate::support::{
    LOG, MIB, Out, Refused, Tmp, assert_listed, assert_removed, assert_swept, assert_weight,
    blocked, context, entries_and_bytes, exists, finished, folder, full, full_bytes,
    is_empty_folder, is_file, is_folder, is_link, json, later, link, log_request, logs_removed,
    made, mode, old, r, read, ready, refused, removed, rr, space_query, start, step, weight,
    weight_below, wf_query, write, young,
};

#[test]
fn case_25_a_finished_run_is_removed_with_its_weight_whatever_the_time_is() {
    let tmp = Tmp::new();
    let store = tmp.store();
    full(&store, &r(0), RunStatus::Success);
    full(&store, &r(1), RunStatus::Failed);
    let dir = tmp.dir(&r(0));
    let w = weight(&dir);
    assert_weight(
        w,
        entries_and_bytes(8, full_bytes(&r(0), RunStatus::Success)),
        "the run folder of `full`",
    );
    let before = tmp.seen();

    let removal = tmp.remove(&r(0), start(0));
    assert_removed(removal, &finished(0, RunStatus::Success), w);

    tmp.assert_gone(&before, &[&dir], "remove_run");
    assert!(!exists(&dir));
    assert!(!exists(&tmp.parked(&r(0))));
    assert!(is_folder(&tmp.wf()));
    assert!(is_folder(&tmp.dir(&r(1))));
}

#[test]
fn case_26_every_reader_answers_that_nothing_is_there_for_a_removed_run() {
    let tmp = Tmp::new();
    let store = tmp.store();
    full(&store, &r(0), RunStatus::Success);
    full(&store, &r(1), RunStatus::Failed);
    let copy_path = format!("{}/workflow.yaml", tmp.dir(&r(0)));
    let state_path = format!("{}/state.json", store.step_files(&r(0), &step()).dir);
    let removal = ready(store.remove_run(&r(0), start(0))).unwrap();
    assert!(matches!(removal, RunRemoval::Removed { .. }), "{removal:?}");

    assert_eq!(ready(store.run_state(&r(0))).unwrap(), None);
    assert_eq!(ready(store.run_context(&r(0))).unwrap(), None);
    assert_eq!(ready(store.step_state(&r(0), &step())).unwrap(), None);
    assert_eq!(ready(store.step_result(&r(0), &step(), 1)).unwrap(), None);
    assert_eq!(ready(store.step_states(&r(0))).unwrap(), Vec::new());
    match ready(store.workflow_copy(&context(&r(0)))) {
        Err(ReadStateError::CopyMissing { path }) => assert_eq!(path, copy_path),
        other => panic!("workflow_copy gave {other:?}"),
    }
    match ready(store.read_log(&log_request(&r(0), None))) {
        Err(ReadLogError::NoStepState { path }) => assert_eq!(path, state_path),
        other => panic!("read_log gave {other:?}"),
    }
    assert_eq!(ready(store.take_run(&r(0))).unwrap(), Take::NotActive);
    assert_eq!(ready(store.active_runs()).unwrap(), Vec::new());

    let page = ready(store.list_runs(&wf_query(false))).unwrap();
    assert_listed(&page, &[r(1)]);
    let page = ready(store.list_runs(&space_query(false))).unwrap();
    assert_listed(&page, &[r(1)]);
    let page = ready(store.list_runs(&wf_query(true))).unwrap();
    assert_listed(&page, &[]);
    let page = ready(store.list_runs(&space_query(true))).unwrap();
    assert_listed(&page, &[]);

    // The workflow folder is there for a new run, and the id of the removed run is free.
    made(&store, &r(2), RunStatus::Success);
    made(&store, &r(0), RunStatus::Success);
}

#[test]
fn case_27_a_run_with_a_marker_is_kept_whatever_its_run_state_says() {
    let tmp = Tmp::new();
    let store = tmp.store();
    full(&store, &r(0), RunStatus::Running);
    full(&store, &r(1), RunStatus::Success);
    tmp.hand_marker(&r(1));
    tmp.empty(&r(2));
    tmp.hand_marker(&r(2));
    let before = tmp.seen();

    for n in 0..=2 {
        assert_eq!(
            tmp.remove(&r(n), later()),
            RunRemoval::Kept(RunStanding::Marked),
            "r({n})"
        );
        assert_eq!(
            tmp.remove_logs(&r(n)),
            LogsRemoval::Kept(RunStanding::Marked),
            "r({n})"
        );
    }

    tmp.assert_unchanged(&before, "the calls of case 27");
}

#[test]
fn case_28_a_run_that_is_not_finished_is_kept_however_old_it_is() {
    let tmp = Tmp::new();
    let statuses = [
        RunStatus::Queued,
        RunStatus::Running,
        RunStatus::NeedsAttention,
    ];
    for (n, status) in (0..).zip(statuses) {
        tmp.hand(&r(n), status);
    }
    folder(&tmp.active());
    let before = tmp.seen();

    for (n, status) in (0..).zip(statuses) {
        for now in [later(), Timestamp::MAX] {
            assert_eq!(
                tmp.remove(&r(n), now),
                RunRemoval::Kept(RunStanding::Unfinished { status }),
                "r({n}) at {now}"
            );
        }
    }

    tmp.assert_unchanged(&before, "remove_run");
}

#[test]
fn case_29_a_leftover_is_removed_only_when_its_run_id_is_old() {
    let tmp = Tmp::new();
    tmp.empty(&r(7));
    write(&tmp.context(&r(8)), &json(&context(&r(8))));
    write(&format!("{}/note.txt", tmp.fetch(&r(8))), b"left behind");
    let before = tmp.seen();

    assert_eq!(
        tmp.remove(&r(7), young(7)),
        RunRemoval::Kept(RunStanding::Leftover)
    );
    assert_eq!(
        tmp.remove(&r(7), Timestamp::UNIX_EPOCH),
        RunRemoval::Kept(RunStanding::Leftover)
    );
    tmp.assert_unchanged(&before, "remove_run of a young leftover");

    let removal = tmp.remove(&r(7), old(7));
    assert_removed(removal, &RunStanding::Leftover, entries_and_bytes(1, 0));
    tmp.assert_gone(&before, &[&tmp.dir(&r(7))], "remove_run of r(7)");

    let before = tmp.seen();
    assert_eq!(
        tmp.remove(&r(8), young(8)),
        RunRemoval::Kept(RunStanding::Leftover)
    );
    tmp.assert_unchanged(&before, "remove_run of a young leftover");

    let w = weight(&tmp.dir(&r(8)));
    assert_eq!(w.entries, 5);
    let removal = tmp.remove(&r(8), old(8));
    assert_removed(removal, &RunStanding::Leftover, w);
    tmp.assert_gone(&before, &[&tmp.dir(&r(8))], "remove_run of r(8)");

    assert!(is_empty_folder(&tmp.wf()));
}

#[test]
fn case_30_a_damaged_run_is_removed_only_when_its_run_id_is_old() {
    let tmp = Tmp::new();
    write(&tmp.run(&r(4)), b"{");
    write(&tmp.context(&r(4)), &json(&context(&r(4))));
    let damaged = RunStanding::Damaged {
        path: tmp.run(&r(4)),
    };
    let before = tmp.seen();

    assert_eq!(
        tmp.remove(&r(4), young(4)),
        RunRemoval::Kept(damaged.clone())
    );
    tmp.assert_unchanged(&before, "remove_run of a young damaged run");

    let w = weight(&tmp.dir(&r(4)));
    assert_eq!(w.entries, 3);
    let removal = tmp.remove(&r(4), old(4));
    assert_removed(removal, &damaged, w);
    tmp.assert_gone(&before, &[&tmp.dir(&r(4))], "remove_run");
}

#[test]
fn case_31_a_blocked_run_is_kept_however_old_it_is() {
    let tmp = Tmp::new();
    blocked_three(&tmp);
    let before = tmp.seen();

    for (run, standing) in blocked_three_standings(&tmp) {
        for now in [later(), Timestamp::MAX] {
            assert_eq!(
                tmp.remove(&run, now),
                RunRemoval::Kept(standing.clone()),
                "{run:?} at {now}"
            );
        }
        assert_eq!(
            tmp.remove_logs(&run),
            LogsRemoval::Kept(standing),
            "{run:?}"
        );
    }

    tmp.assert_unchanged(&before, "the calls of case 31");
}

/// One of the five tests of case 32.
fn case_32(way: InTheWay) {
    let scene = in_the_way(way);
    let outside = scene.out.picture();
    let before = scene.tmp.seen();
    let expected = blocked(scene.path.clone(), BlockReason::NotAFolder);

    assert_eq!(
        scene.tmp.remove(&r(0), later()),
        RunRemoval::Kept(expected.clone())
    );
    assert_eq!(scene.tmp.remove_logs(&r(0)), LogsRemoval::Kept(expected));

    scene.tmp.assert_unchanged(&before, "the calls of case 32");
    if scene.is_link {
        assert!(is_link(&scene.path), "the link is no link any more");
    } else {
        assert!(is_file(&scene.path));
    }
    scene.out.assert_unchanged(&outside);
}

#[test]
fn case_32_a_nothing_is_removed_through_a_link_at_runs() {
    case_32(InTheWay::RunsLink);
}

#[test]
fn case_32_b_nothing_is_removed_through_a_link_at_the_space_folder() {
    case_32(InTheWay::SpaceLink);
}

#[test]
fn case_32_c_nothing_is_removed_through_a_link_at_the_workflow_folder() {
    case_32(InTheWay::WorkflowLink);
}

#[test]
fn case_32_d_nothing_is_removed_through_a_link_at_the_run_folder() {
    case_32(InTheWay::RunLink);
}

#[test]
fn case_32_e_a_regular_file_at_the_run_folder_is_not_removed() {
    case_32(InTheWay::RunFile);
}

#[test]
fn case_33_a_link_inside_a_removed_run_folder_is_removed_as_a_link() {
    let tmp = Tmp::new();
    let out = Out::new();
    let store = tmp.store();
    full(&store, &r(0), RunStatus::Success);
    let big = out.big();
    let output = store.step_files(&r(0), &step()).output_dir;
    link(&big, &format!("{output}/dir-link"));
    link(&out.big_file(), &format!("{output}/file-link"));
    link(
        &format!("{}/nothing-is-here", out.path()),
        &format!("{output}/dangling"),
    );
    write(&format!("{output}/data.bin"), &[7; 10]);
    let outside = out.picture();
    let dir = tmp.dir(&r(0));

    let w = weight(&dir);
    assert_eq!(w.entries, 13);
    assert_eq!(w.bytes, full_bytes(&r(0), RunStatus::Success) + 10);
    assert!(w.bytes < MIB, "the bytes of `OUT/big` were weighed");
    let before = tmp.seen();

    let removal = tmp.remove(&r(0), later());
    assert_removed(removal, &finished(0, RunStatus::Success), w);

    tmp.assert_gone(&before, &[&dir], "remove_run");
    out.assert_unchanged(&outside);
}

#[test]
fn case_34_a_run_without_a_folder_is_kept_as_absent_and_no_folder_is_made() {
    let tmp = Tmp::new();
    five(&tmp);
    let before = tmp.seen();

    assert_eq!(
        tmp.remove(&r(9), later()),
        RunRemoval::Kept(RunStanding::Absent)
    );
    let elsewhere = rr("other", "x", 0);
    assert_eq!(
        tmp.remove(&elsewhere, later()),
        RunRemoval::Kept(RunStanding::Absent)
    );

    tmp.assert_unchanged(&before, "remove_run");
    assert!(!exists(&tmp.space_of(&elsewhere)));
}

#[test]
fn case_35_what_lies_at_the_parked_name_is_left_to_the_rename() {
    let tmp = Tmp::new();
    let store = tmp.store();
    for n in 0..=2 {
        full(&store, &r(n), RunStatus::Success);
    }
    folder(&tmp.parked(&r(0)));
    write(&format!("{}/old.txt", tmp.parked(&r(1))), b"old");
    write(&tmp.parked(&r(2)), b"a file");

    // An empty folder at the parked name is replaced.
    let w = weight(&tmp.dir(&r(0)));
    let removal = tmp.remove(&r(0), later());
    assert_removed(removal, &finished(0, RunStatus::Success), w);
    assert!(!exists(&tmp.dir(&r(0))));
    assert!(!exists(&tmp.parked(&r(0))));

    // A folder with content and a file refuse the rename.
    let before = tmp.seen();
    for n in 1..=2 {
        let error = tmp.remove_refused(&r(n), later());
        assert_eq!(
            refused(&error),
            Refused::Park {
                from: tmp.dir(&r(n)),
                to: tmp.parked(&r(n)),
            },
            "r({n})"
        );
    }
    tmp.assert_unchanged(&before, "a removal that the rename refused");

    // The sweep removes the parked folder, and only it.
    let parked = weight(&tmp.parked(&r(1)));
    assert_weight(parked, entries_and_bytes(2, 3), "the parked folder");
    let sweep = tmp.sweep(later());
    assert_swept(&sweep, 1, 0, parked);
    tmp.assert_gone(&before, &[&tmp.parked(&r(1))], "the sweep");

    // Then the run can go; the file at the other parked name still refuses the rename.
    let before = tmp.seen();
    let w = weight(&tmp.dir(&r(1)));
    let removal = tmp.remove(&r(1), later());
    assert_removed(removal, &finished(1, RunStatus::Success), w);
    tmp.assert_gone(&before, &[&tmp.dir(&r(1))], "remove_run of r(1)");

    let before = tmp.seen();
    let error = tmp.remove_refused(&r(2), later());
    assert_eq!(
        refused(&error),
        Refused::Park {
            from: tmp.dir(&r(2)),
            to: tmp.parked(&r(2)),
        }
    );
    tmp.assert_unchanged(&before, "a removal that the rename refused");
    assert_eq!(read(&tmp.parked(&r(2))), b"a file");
}

/// The guard of T5 for case 36: the folder `locked` has the mode 555 while this value lives.
/// When it is dropped, also by a test that fails, it sets the mode 755 on `locked` at the path
/// that the folder has then, so that the temporary folder of the test can remove itself.
struct Locked {
    /// The path of `locked` below `PARKED(r(0))`.
    below_parked: String,
    /// The path of `locked` below `DIR(r(0))`.
    below_dir: String,
    /// `ROOT` of the test, which lies in its own temporary folder.
    root: String,
}

impl Locked {
    /// Gives the folder `locked` below `DIR(r(0))` the mode 555.
    fn lock(below_dir: String, below_parked: String, root: String) -> Locked {
        assert!(is_folder(&below_dir));
        let guard = Locked {
            below_parked,
            below_dir,
            root,
        };
        if let Err(error) = fs::set_permissions(&guard.below_dir, fs::Permissions::from_mode(0o555))
        {
            panic!("cannot set the mode of {}: {error}", guard.below_dir);
        }
        guard
    }

    /// Sets the mode 755 on `locked` below `PARKED(r(0))` when the folder is there, and else
    /// below `DIR(r(0))`. Returns the path it was set on, when the folder was at one of them.
    fn unlock(&self) -> Option<&str> {
        [&self.below_parked, &self.below_dir]
            .into_iter()
            .find(|path| is_folder(path))
            .filter(|path| fs::set_permissions(path, fs::Permissions::from_mode(0o755)).is_ok())
            .map(String::as_str)
    }

    /// For a store that moved `locked` to a path that is neither of the two: sets the mode 755
    /// on every real folder with that name and the mode 555 below the path, which lies in the
    /// data root of the test. No link is followed.
    fn unlock_below(path: &Path) {
        if !fs::symlink_metadata(path).is_ok_and(|entry| entry.is_dir()) {
            return;
        }
        if path.file_name().is_some_and(|name| name == "locked")
            && fs::symlink_metadata(path)
                .is_ok_and(|entry| entry.permissions().mode() & 0o7777 == 0o555)
        {
            // As in `drop`: nothing can be done about a refusal.
            let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o755));
        }
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                Locked::unlock_below(&entry.path());
            }
        }
    }
}

impl Drop for Locked {
    fn drop(&mut self) {
        // Nothing can be done here about a refusal, and a panic in a drop would hide the
        // failure of the test. When the folder is at neither of its two paths, a failing store
        // may have moved it: it is looked for in the data root of the test, so that the
        // temporary folder can remove itself then too (T5).
        if self.unlock().is_none() {
            Locked::unlock_below(Path::new(&self.root));
        }
    }
}

#[test]
fn case_36_a_folder_that_cannot_be_written_leaves_the_parked_folder_for_a_later_sweep() {
    let tmp = Tmp::new();
    let store = tmp.store();
    full(&store, &r(0), RunStatus::Success);
    let inside = "steps/fetch/output/locked";
    let below_dir = format!("{}/{inside}", tmp.dir(&r(0)));
    let below_parked = format!("{}/{inside}", tmp.parked(&r(0)));
    write(&format!("{below_dir}/kept.txt"), b"kept");
    // Declared after `tmp`, so it is dropped before the temporary folder removes itself.
    let guard = Locked::lock(
        below_dir.clone(),
        below_parked.clone(),
        tmp.root().to_owned(),
    );
    assert_eq!(mode(&below_dir), 0o555);

    // The case needs a file system that honours the write bit of a folder for the user of
    // the test. Where it does not, as for the user root, the case cannot run and fails.
    if fs::write(format!("{below_dir}/probe"), b"").is_ok() {
        panic!(
            "a file was written into a folder of the mode 555: the write bit of a folder is not \
             honoured for the user of this test, so case 36 cannot run here and fails"
        );
    }

    let error = tmp.remove_refused(&r(0), later());
    assert_eq!(refused(&error), Refused::RemoveFolder(tmp.parked(&r(0))));

    // The run is gone for every reader, and the parked folder still holds `locked`.
    assert!(!exists(&tmp.dir(&r(0))));
    assert!(is_folder(&tmp.parked(&r(0))));
    assert!(is_folder(&below_parked));
    assert_eq!(read(&format!("{below_parked}/kept.txt")), b"kept");
    assert_eq!(mode(&below_parked), 0o555, "the store changed a mode");
    assert_eq!(ready(store.run_state(&r(0))).unwrap(), None);
    let page = ready(store.list_runs(&wf_query(false))).unwrap();
    assert_listed(&page, &[]);

    // With the mode set back, the next sweep removes what is left.
    assert_eq!(guard.unlock(), Some(below_parked.as_str()));
    assert_eq!(mode(&below_parked), 0o755);
    let left = weight(&tmp.parked(&r(0)));
    let sweep = tmp.sweep(later());
    assert_swept(&sweep, 1, 0, left);
    assert!(!exists(&tmp.parked(&r(0))));
}

#[test]
fn case_37_the_folders_above_a_removed_run_stay_also_when_they_are_empty() {
    let tmp = Tmp::new();
    let store = tmp.store();
    full(&store, &r(0), RunStatus::Success);
    let dir = tmp.dir(&r(0));
    let before = tmp.seen();
    assert!(is_empty_folder(&tmp.active()));

    let removal = tmp.remove(&r(0), later());
    assert!(matches!(removal, RunRemoval::Removed { .. }), "{removal:?}");

    tmp.assert_gone(&before, &[&dir], "remove_run");
    assert!(is_empty_folder(&tmp.wf()));
    // `RUNS/team` holds the workflow folder and nothing else: it is empty but for the folder
    // that stays.
    let space = tmp.space_of(&r(0));
    assert!(is_folder(&space));
    let below: Vec<String> = match fs::read_dir(&space) {
        Ok(entries) => entries
            .map(|entry| match entry {
                Ok(entry) => entry.file_name().to_string_lossy().into_owned(),
                Err(error) => panic!("cannot list {space}: {error}"),
            })
            .collect(),
        Err(error) => panic!("cannot list {space}: {error}"),
    };
    assert_eq!(below, [r(0).workflow.to_string()]);
    assert!(is_empty_folder(&tmp.active()));
}

#[test]
fn case_38_everything_in_the_run_folder_goes_with_it_whatever_its_name_is() {
    let tmp = Tmp::new();
    let store = tmp.store();
    full(&store, &r(0), RunStatus::Cancelled);
    let dir = tmp.dir(&r(0));
    for level in ["a", "a/b", "a/b/c", "a/b/c/d", "a/b/c/d/e"] {
        write(&format!("{dir}/{level}/file.txt"), b"x");
    }
    write(&format!("{dir}/.run.json.tmp"), b"half");
    write(&format!("{dir}/steps/Bad/file.txt"), b"x");

    let w = weight(&dir);
    assert_weight(
        w,
        entries_and_bytes(21, full_bytes(&r(0), RunStatus::Cancelled) + 5 + 4 + 1),
        "the run folder",
    );
    let before = tmp.seen();

    let removal = tmp.remove(&r(0), later());
    assert_removed(removal, &finished(0, RunStatus::Cancelled), w);

    tmp.assert_gone(&before, &[&dir], "remove_run");
}

#[test]
fn case_39_the_size_after_a_removal_is_the_size_before_minus_what_was_freed() {
    let tmp = Tmp::new();
    let store = tmp.store();
    full(&store, &r(0), RunStatus::Success);
    full(&store, &r(1), RunStatus::Success);
    write(&format!("{}/readme.txt", tmp.runs()), b"7 bytes");

    let first = tmp.size();
    assert_weight(first, weight_below(&tmp.runs()), "the first size");
    assert_weight(
        first,
        entries_and_bytes(
            19,
            full_bytes(&r(0), RunStatus::Success) + full_bytes(&r(1), RunStatus::Success) + 7,
        ),
        "the first size",
    );

    let (_, freed) = removed(tmp.remove(&r(0), later()));
    assert_weight(
        freed,
        entries_and_bytes(8, full_bytes(&r(0), RunStatus::Success)),
        "what the removal of the run freed",
    );
    let second = tmp.size();
    assert_weight(
        second,
        entries_and_bytes(first.entries - freed.entries, first.bytes - freed.bytes),
        "the second size",
    );

    let freed = logs_removed(tmp.remove_logs(&r(1)));
    assert_weight(
        freed,
        entries_and_bytes(1, LOG.len() as u64),
        "what the removal of the logs freed",
    );
    let third = tmp.size();
    assert_weight(
        third,
        entries_and_bytes(second.entries - freed.entries, second.bytes - freed.bytes),
        "the third size",
    );
    assert_weight(third, weight_below(&tmp.runs()), "the third size");
}
