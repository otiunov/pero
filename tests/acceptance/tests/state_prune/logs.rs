//! Cases 40 to 45: removing the logs of a run (specification, PL1 to PL5, PK2, PK4, PN7,
//! section 9).

use pero_contracts::state::RunStatus;
use pero_state::{
    BlockReason, HistoryStore, LogStore, LogsRemoval, ReadLogError, RunStanding, RunStore, TreeSize,
};

use crate::scenes::{many_logs, standings};
use crate::support::{
    LOG, Out, Tmp, assert_listed, assert_weight, attempted, blocked, entries_and_bytes, finished,
    folder, full, link, log_request, logs_removed, r, ready, state, step, wf_query, write,
};

/// The length of `LOG`.
fn log_len() -> u64 {
    LOG.len() as u64
}

#[test]
fn case_40_the_logs_and_the_temporary_logs_of_every_step_folder_are_removed_and_nothing_else() {
    let tmp = Tmp::new();
    let (_store, logs) = many_logs(&tmp);
    let before = tmp.seen();

    let freed = logs_removed(tmp.remove_logs(&r(0)));
    assert_weight(
        freed,
        entries_and_bytes(5, 4 * log_len() + 5),
        "what the removal of the logs freed",
    );
    let gone: Vec<&str> = logs.iter().map(String::as_str).collect();
    tmp.assert_gone(&before, &gone, "remove_run_logs");

    // Again: there is no log any more.
    let before = tmp.seen();
    assert_eq!(
        tmp.remove_logs(&r(0)),
        LogsRemoval::Removed {
            freed: TreeSize::default(),
        }
    );
    tmp.assert_unchanged(&before, "the second remove_run_logs");
}

#[test]
fn case_41_a_run_without_its_logs_is_read_as_before_and_its_log_is_missing() {
    let tmp = Tmp::new();
    let (store, _logs) = many_logs(&tmp);
    let log_path = store.attempt_files(&r(0), &step(), 1).log_file;
    logs_removed(tmp.remove_logs(&r(0)));

    match ready(store.read_log(&log_request(&r(0), Some(1)))) {
        Err(ReadLogError::NoLog { path }) => assert_eq!(path, log_path),
        other => panic!("read_log gave {other:?}"),
    }
    assert_eq!(
        ready(store.run_state(&r(0))).unwrap(),
        Some(state(&r(0), RunStatus::Success))
    );
    assert_eq!(
        ready(store.step_states(&r(0))).unwrap(),
        vec![attempted(&r(0))]
    );
    let page = ready(store.list_runs(&wf_query(false))).unwrap();
    assert_listed(&page, &[r(0)]);
    assert_eq!(tmp.standing(&r(0)), finished(0, RunStatus::Success));
}

#[test]
fn case_42_the_logs_of_a_run_that_is_not_finished_are_kept() {
    let tmp = Tmp::new();
    standings(&tmp);
    for n in 1..=4 {
        write(&format!("{}/attempt-1.log", tmp.fetch(&r(n))), LOG);
    }
    let before = tmp.seen();

    let expected = [
        (1, RunStanding::Marked),
        (
            2,
            RunStanding::Unfinished {
                status: RunStatus::Running,
            },
        ),
        (3, RunStanding::Leftover),
        (
            4,
            RunStanding::Damaged {
                path: tmp.run(&r(4)),
            },
        ),
        (9, RunStanding::Absent),
    ];
    for (n, standing) in expected {
        assert_eq!(
            tmp.remove_logs(&r(n)),
            LogsRemoval::Kept(standing),
            "r({n})"
        );
    }

    tmp.assert_unchanged(&before, "remove_run_logs");
}

#[test]
fn case_43_only_a_regular_file_with_a_log_name_is_removed() {
    let tmp = Tmp::new();
    let out = Out::new();
    let store = tmp.store();
    full(&store, &r(0), RunStatus::Success);
    out.big();
    let fetch = tmp.fetch(&r(0));
    for name in [
        "attempt-0.log",
        "attempt-01.log",
        "attempt-.log",
        "attempt-3.LOG",
        "attempt-1.log.bak",
        "xattempt-1.log",
        "attempt-4294967296.log",
        ".attempt-1.log",
        "attempt-2.log.tmp",
    ] {
        write(&format!("{fetch}/{name}"), LOG);
    }
    write(&format!("{fetch}/attempt-5.log/file.txt"), b"x");
    link(&out.big_file(), &format!("{fetch}/attempt-6.log"));
    link(&out.big_file(), &format!("{fetch}/.attempt-7.log.tmp"));
    let outside = out.picture();
    let before = tmp.seen();

    let freed = logs_removed(tmp.remove_logs(&r(0)));
    assert_weight(
        freed,
        entries_and_bytes(1, log_len()),
        "what the removal of the logs freed",
    );

    tmp.assert_gone(
        &before,
        &[&format!("{fetch}/attempt-1.log")],
        "remove_run_logs",
    );
    out.assert_unchanged(&outside);
}

#[test]
fn case_44_a_a_link_at_steps_blocks_the_removal_and_is_not_gone_through() {
    let tmp = Tmp::new();
    let out = Out::new();
    tmp.hand(&r(0), RunStatus::Success);
    let steps_outside = format!("{}/steps", out.path());
    write(&format!("{steps_outside}/fetch/attempt-1.log"), LOG);
    link(&steps_outside, &tmp.steps(&r(0)));
    let outside = out.picture();
    let before = tmp.seen();

    assert_eq!(
        tmp.remove_logs(&r(0)),
        LogsRemoval::Kept(blocked(tmp.steps(&r(0)), BlockReason::NotAFolder))
    );

    tmp.assert_unchanged(&before, "remove_run_logs");
    out.assert_unchanged(&outside);
}

#[test]
fn case_44_b_a_regular_file_at_steps_blocks_the_removal() {
    let tmp = Tmp::new();
    tmp.hand(&r(0), RunStatus::Success);
    write(&tmp.steps(&r(0)), b"a plain file");
    let before = tmp.seen();

    assert_eq!(
        tmp.remove_logs(&r(0)),
        LogsRemoval::Kept(blocked(tmp.steps(&r(0)), BlockReason::NotAFolder))
    );

    tmp.assert_unchanged(&before, "remove_run_logs");
}

#[test]
fn case_44_c_a_run_without_steps_has_no_logs() {
    let tmp = Tmp::new();
    tmp.hand(&r(0), RunStatus::Success);
    let before = tmp.seen();

    assert_eq!(
        tmp.remove_logs(&r(0)),
        LogsRemoval::Removed {
            freed: TreeSize::default(),
        }
    );

    tmp.assert_unchanged(&before, "remove_run_logs");
}

#[test]
fn case_45_an_entry_of_steps_that_is_no_step_folder_is_passed_over_with_everything_in_it() {
    let tmp = Tmp::new();
    let out = Out::new();
    let store = tmp.store();
    full(&store, &r(0), RunStatus::Success);
    let steps = tmp.steps(&r(0));
    let step_outside = format!("{}/step", out.path());
    write(&format!("{step_outside}/attempt-1.log"), LOG);
    link(&step_outside, &format!("{steps}/on_failure.0"));
    write(&format!("{steps}/Bad/attempt-1.log"), LOG);
    write(&format!("{steps}/publish"), b"a plain file");
    folder(&format!("{steps}/.hidden"));
    write(&format!("{steps}/.hidden/attempt-1.log"), LOG);
    let outside = out.picture();
    let before = tmp.seen();

    let freed = logs_removed(tmp.remove_logs(&r(0)));
    assert_weight(
        freed,
        entries_and_bytes(1, log_len()),
        "what the removal of the logs freed",
    );

    tmp.assert_gone(
        &before,
        &[&format!("{}/attempt-1.log", tmp.fetch(&r(0)))],
        "remove_run_logs",
    );
    out.assert_unchanged(&outside);
}
