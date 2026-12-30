//! Cases 61 to 72, 112 and 113: the log of the daemon on macOS (specification, OL1 to OL16,
//! D21, section 5.1).
//!
//! The system is a value of the context, so these cases run the trim on Linux and on macOS
//! alike. Every log file lies at `ROOT/daemon.log` of the temporary folder of the test; the
//! one link at that path leads into `OUT`, whose picture is compared (OT5). Every case but 61
//! and 69 uses `mac(1000, 300)` and no retention rule, unless it says otherwise.

use std::fs;

use pero_ops::{DaemonLog, DaemonLogError, FailureError, PruneContext, PruneReport};
use pero_platform::Platform;

use crate::support::{
    ModeGuard, Out, SWEPT0, Tmp, base, by_age_line, exists, file_number, folder, head_and,
    is_empty_folder, line_at, lines, lines_of_width, link, mode, r, read, set_mode, write,
};

/// `clean` with `mac(1000, 300)` and no rule.
fn trim(tmp: &Tmp) -> (PruneReport, Vec<String>) {
    let settings = tmp.rules(None, None, None);
    tmp.clean(&settings, &tmp.mac(1000, 300)).ok()
}

/// The lines of a cleanup without a rule that wrote this line about the log of the daemon and
/// freed this many bytes.
fn lines_with(tmp: &Tmp, daemon_log: &str, freed: u64) -> Vec<String> {
    head_and(
        &tmp.rules(None, None, None),
        &[
            daemon_log.to_owned(),
            SWEPT0.to_owned(),
            format!("freed: {freed} bytes"),
        ],
    )
}

#[test]
fn case_61_on_linux_nothing_at_the_path_of_the_log_is_looked_at() {
    let tmp = Tmp::new();
    write(&tmp.log_file(), &lines(125));
    let seen = tmp.seen();

    // `ctx()` changed only in the bounds: the platform is `Linux`.
    let context = PruneContext {
        daemon_log: tmp.mac(1000, 300).daemon_log,
        ..tmp.ctx()
    };
    assert_eq!(context.platform, Platform::Linux);
    let settings = tmp.rules(None, None, None);
    let (report, written) = tmp.clean(&settings, &context).ok();

    tmp.assert_unchanged(&seen, "a cleanup on Linux");
    assert_eq!(report.daemon_log, DaemonLog::NotKept);
    assert!(
        written.iter().all(|line| !line.starts_with("daemon log")),
        "{written:#?}"
    );
}

#[test]
fn case_62_nothing_at_the_path_of_the_log_is_absent_and_nothing_is_created() {
    let tmp = Tmp::new();
    folder(tmp.root());

    let (report, written) = trim(&tmp);

    assert_eq!(report.daemon_log, DaemonLog::Absent);
    assert!(is_empty_folder(tmp.root()));
    assert_eq!(written, lines_with(&tmp, "daemon log: none", 0));
}

#[test]
fn case_63_a_a_log_of_exactly_the_bound_is_not_trimmed() {
    let tmp = Tmp::new();
    write(&tmp.log_file(), &lines(25));
    let seen = tmp.seen();

    let (report, written) = trim(&tmp);

    tmp.assert_unchanged(&seen, "a cleanup with a log within its bound");
    assert_eq!(report.daemon_log, DaemonLog::Within { bytes: 1000 });
    assert_eq!(
        written.get(2).map(String::as_str),
        Some("daemon log: 1000 bytes, not trimmed")
    );
    assert_eq!(
        written,
        lines_with(&tmp, "daemon log: 1000 bytes, not trimmed", 0)
    );
}

#[test]
fn case_63_b_an_empty_log_is_not_trimmed() {
    let tmp = Tmp::new();
    write(&tmp.log_file(), b"");
    let seen = tmp.seen();

    let (report, written) = trim(&tmp);

    tmp.assert_unchanged(&seen, "a cleanup with an empty log");
    assert_eq!(report.daemon_log, DaemonLog::Within { bytes: 0 });
    assert_eq!(
        written.get(2).map(String::as_str),
        Some("daemon log: 0 bytes, not trimmed")
    );
}

#[test]
fn case_64_a_log_above_its_bound_is_cut_to_its_last_whole_lines_in_place() {
    let tmp = Tmp::new();
    let log = tmp.log_file();
    let all = lines(50);
    write(&log, &all);
    set_mode(&log, 0o640);
    let ino = file_number(&log);
    let seen = tmp.seen();

    let (report, written) = trim(&tmp);

    assert_eq!(
        report.daemon_log,
        DaemonLog::Trimmed {
            before: 2000,
            after: 280
        }
    );
    // Exactly the last 7 lines: the bytes from 1 720 on.
    let tail = all.get(1720..).unwrap();
    assert_eq!(read(&log), tail);
    assert_eq!(tail.len(), 7 * 40);
    // The same file, with its mode; no other entry of `ROOT` appeared.
    assert_eq!(file_number(&log), ino);
    assert_eq!(mode(&log), 0o640);
    tmp.assert_after(&seen, &[], &[(&log, tail)], "the trim");
    assert_eq!(report.freed_bytes(), 1720);
    assert_eq!(
        written,
        lines_with(&tmp, "daemon log: trimmed from 2000 to 280 bytes", 1720)
    );
}

#[test]
fn case_65_a_log_without_a_line_feed_is_cut_at_the_bound() {
    let tmp = Tmp::new();
    write(&tmp.log_file(), &[b'x'; 2000]);

    let (report, _) = trim(&tmp);

    assert_eq!(
        report.daemon_log,
        DaemonLog::Trimmed {
            before: 2000,
            after: 300
        }
    );
    assert_eq!(read(&tmp.log_file()), [b'x'; 300]);
}

#[test]
fn case_66_a_line_feed_that_is_the_last_byte_begins_no_kept_part() {
    let tmp = Tmp::new();
    let mut all = vec![b'x'; 1999];
    all.push(b'\n');
    write(&tmp.log_file(), &all);

    let (report, _) = trim(&tmp);

    assert_eq!(
        report.daemon_log,
        DaemonLog::Trimmed {
            before: 2000,
            after: 300
        }
    );
    let mut tail = vec![b'x'; 299];
    tail.push(b'\n');
    assert_eq!(read(&tmp.log_file()), tail);
}

#[test]
fn case_67_keep_bytes_above_max_bytes_is_taken_as_max_bytes() {
    let tmp = Tmp::new();
    let all = lines(50);
    write(&tmp.log_file(), &all);

    let settings = tmp.rules(None, None, None);
    let (report, _) = tmp.clean(&settings, &tmp.mac(1000, 5000)).ok();

    // `keep_bytes` is taken as 1 000, and the kept part begins behind the line feed at 1 039.
    assert_eq!(
        report.daemon_log,
        DaemonLog::Trimmed {
            before: 2000,
            after: 960
        }
    );
    assert_eq!(read(&tmp.log_file()), all.get(1040..).unwrap());
}

/// What the three tests of case 68 expect of a log that is refused: the cleanup is not
/// complete, the one failure is the refusal, and the lines say so.
fn assert_refused(tmp: &Tmp, text_of_failure: &str) -> DaemonLogError {
    let settings = tmp.rules(None, None, None);
    let (mut report, _, written) = tmp.clean(&settings, &tmp.mac(1000, 300)).incomplete();
    assert_eq!(report.daemon_log, DaemonLog::Refused);
    assert_eq!(report.failed, 1);
    assert_eq!(
        written,
        head_and(
            &settings,
            &[
                format!("failure: {text_of_failure}"),
                "daemon log: not trimmed".to_owned(),
                SWEPT0.to_owned(),
                "failures: 1".to_owned(),
                "freed: 0 bytes".to_owned(),
            ]
        )
    );
    match (report.failures.pop(), report.failures.is_empty()) {
        (Some(FailureError::DaemonLog(error)), true) => error,
        (other, _) => panic!("the failures are not one refusal of the log: {other:?}"),
    }
}

#[test]
fn case_68_a_a_link_at_the_path_of_the_log_is_never_opened() {
    let tmp = Tmp::new();
    let out = Out::new();
    let outside_log = out.below("big.log");
    write(&outside_log, &lines(125));
    link(&outside_log, &tmp.log_file());
    let outside = out.picture();
    let seen = tmp.seen();

    let error = assert_refused(
        &tmp,
        &format!(
            "the log of the daemon {} is not a regular file",
            tmp.log_file()
        ),
    );

    match error {
        DaemonLogError::NotAFile { path } => assert_eq!(path, tmp.log_file()),
        other => panic!("the log was refused as {other:?}"),
    }
    tmp.assert_unchanged(&seen, "a cleanup with a link at the path of the log");
    out.assert_unchanged(&outside);
}

#[test]
fn case_68_b_a_folder_at_the_path_of_the_log_is_refused() {
    let tmp = Tmp::new();
    write(&format!("{}/file.txt", tmp.log_file()), b"a file");
    let seen = tmp.seen();

    let error = assert_refused(
        &tmp,
        &format!(
            "the log of the daemon {} is not a regular file",
            tmp.log_file()
        ),
    );

    match error {
        DaemonLogError::NotAFile { path } => assert_eq!(path, tmp.log_file()),
        other => panic!("the log was refused as {other:?}"),
    }
    tmp.assert_unchanged(&seen, "a cleanup with a folder at the path of the log");
}

#[test]
fn case_68_c_a_log_with_a_second_name_is_refused() {
    let tmp = Tmp::new();
    write(&tmp.log_file(), &lines(125));
    let other_name = tmp.below("other.log");
    if let Err(error) = fs::hard_link(tmp.log_file(), &other_name) {
        panic!("cannot give the log of the daemon a second name: {error}");
    }
    let seen = tmp.seen();

    let error = assert_refused(
        &tmp,
        &format!("the log of the daemon {} has 2 names", tmp.log_file()),
    );

    match error {
        DaemonLogError::SeveralNames { path, names } => {
            assert_eq!((path, names), (tmp.log_file(), 2));
        }
        other => panic!("the log was refused as {other:?}"),
    }
    // Unchanged, both names included.
    tmp.assert_unchanged(&seen, "a cleanup with a log that has two names");
    assert_eq!(read(&other_name), lines(125));
    assert_eq!(file_number(&other_name), file_number(&tmp.log_file()));
}

/// `ctx()` changed only in the platform: the bounds are those of the crate, 16 MiB and 4 MiB.
fn mac_with_the_default_bounds(tmp: &Tmp) -> PruneContext {
    PruneContext {
        platform: Platform::Macos,
        ..tmp.ctx()
    }
}

#[test]
fn case_69_a_a_log_of_exactly_16_mib_is_within_the_default_bound() {
    let tmp = Tmp::new();
    let log = tmp.log_file();
    let all = lines_of_width(262_144, 64);
    assert_eq!(all.len(), 16_777_216);
    write(&log, &all);
    let ino = file_number(&log);

    let settings = tmp.rules(None, None, None);
    let (report, _) = tmp
        .clean(&settings, &mac_with_the_default_bounds(&tmp))
        .ok();

    assert_eq!(report.daemon_log, DaemonLog::Within { bytes: 16_777_216 });
    // Unchanged.
    assert!(read(&log) == all, "the log of the daemon changed");
    assert_eq!(file_number(&log), ino);
}

#[test]
fn case_69_b_a_log_one_line_above_16_mib_is_cut_to_its_last_4_mib_of_whole_lines() {
    let tmp = Tmp::new();
    let log = tmp.log_file();
    let all = lines_of_width(262_145, 64);
    assert_eq!(all.len(), 16_777_280);
    write(&log, &all);
    let ino = file_number(&log);

    let settings = tmp.rules(None, None, None);
    let (report, _) = tmp
        .clean(&settings, &mac_with_the_default_bounds(&tmp))
        .ok();

    assert_eq!(
        report.daemon_log,
        DaemonLog::Trimmed {
            before: 16_777_280,
            after: 4_194_240
        }
    );
    assert!(
        read(&log) == all.get(12_583_040..).unwrap(),
        "the log of the daemon does not hold its former bytes from 12 583 040 on"
    );
    assert_eq!(file_number(&log), ino);
    assert_eq!(report.freed_bytes(), 12_583_040);
}

#[test]
fn case_70_the_trim_comes_before_the_sweep_and_the_rules_and_counts_as_freed() {
    let tmp = Tmp::new();
    base(&tmp.store());
    let all = lines(50);
    write(&tmp.log_file(), &all);
    let seen = tmp.seen();

    let settings = tmp.age();
    let (report, written) = tmp.clean(&settings, &tmp.mac(1000, 300)).ok();

    let tail = all.get(1720..).unwrap();
    tmp.assert_after(
        &seen,
        &[&tmp.dir(&r(0)), &tmp.log_of(&r(20))],
        &[(&tmp.log_file(), tail)],
        "the cleanup",
    );
    assert_eq!(read(&tmp.log_file()).len(), 280);
    let by_age = report.by_age.unwrap();
    assert_eq!((by_age.visited, by_age.runs, by_age.logs), (3, 1, 1));
    let freed = report.freed().on_disk + 1720;
    assert_eq!(freed, report.freed_bytes());
    assert_eq!(
        written,
        head_and(
            &settings,
            &[
                "daemon log: trimmed from 2000 to 280 bytes".to_owned(),
                SWEPT0.to_owned(),
                format!(
                    "by age: visited=3 runs=1 logs=1 freed={} active=0 unfinished=0 blocked=0 \
                     unusable=0",
                    report.freed().on_disk
                ),
                format!("freed: {freed} bytes"),
            ]
        )
    );
    assert_eq!(written.get(4), Some(&by_age_line(&by_age)));
}

#[test]
fn case_71_only_the_file_with_the_name_of_the_log_at_the_top_of_the_data_root_is_the_log() {
    let tmp = Tmp::new();
    let root = tmp.root();
    write(&format!("{root}/daemon.log.1"), &lines(125));
    write(&format!("{root}/daemon.log.old"), &lines(125));
    write(&format!("{root}/pero.sock"), b"abc");
    write(&format!("{root}/logs/daemon.log"), &lines(125));
    assert!(!exists(&tmp.log_file()));
    let seen = tmp.seen();

    let (report, _) = trim(&tmp);

    assert_eq!(report.daemon_log, DaemonLog::Absent);
    tmp.assert_unchanged(&seen, "a cleanup beside files with other names");
}

#[test]
fn case_72_a_trim_that_keeps_nothing_leaves_the_file_with_no_bytes() {
    let tmp = Tmp::new();
    let log = tmp.log_file();
    write(&log, b"aaaaaaaaaa\n");
    let ino = file_number(&log);

    let settings = tmp.rules(None, None, None);
    let (report, _) = tmp.clean(&settings, &tmp.mac(10, 0)).ok();

    assert_eq!(
        report.daemon_log,
        DaemonLog::Trimmed {
            before: 11,
            after: 0
        }
    );
    assert_eq!(read(&log), b"");
    assert_eq!(file_number(&log), ino);
}

#[test]
fn case_112_a_kept_part_that_overlaps_the_place_it_is_copied_to_is_copied_whole() {
    let tmp = Tmp::new();
    let log = tmp.log_file();
    let all = lines(7500);
    assert_eq!(all.len(), 300_000);
    write(&log, &all);

    let settings = tmp.rules(None, None, None);
    let (report, _) = tmp.clean(&settings, &tmp.mac(250_000, 200_000)).ok();

    assert_eq!(
        report.daemon_log,
        DaemonLog::Trimmed {
            before: 300_000,
            after: 199_960
        }
    );
    // The last 4 999 lines: the kept part is three times the buffer of the trim and overlaps
    // the place it is copied to.
    let tail = all.get(100_040..).unwrap();
    assert_eq!(tail.len(), 4999 * 40);
    assert!(
        read(&log) == tail,
        "the log of the daemon does not hold its former bytes from 100 040 on"
    );
}

#[test]
fn case_113_a_log_that_cannot_be_opened_is_one_failure_and_the_cleanup_goes_on() {
    let tmp = Tmp::new();
    // The case needs a file system that honours the permission bits of a file for the user
    // of the test, and fails at its start for the user 0.
    tmp.fail_for_user_0();
    base(&tmp.store());
    let log = tmp.log_file();
    let all = lines(125);
    write(&log, &all);
    // Declared after `tmp`, so it is dropped, and the mode set back, before the temporary
    // folder removes itself (OT6).
    let guard = ModeGuard::set(&log, &[], 0o400, None);
    if fs::OpenOptions::new().write(true).open(&log).is_ok() {
        panic!(
            "a file of the mode 400 was opened for writing: the permission bits of a file are \
             not honoured for the user of this test, so case 113 cannot run here and fails"
        );
    }
    let seen = tmp.seen();

    let settings = tmp.age();
    let (mut report, _, written) = tmp.clean(&settings, &tmp.mac(1000, 300)).incomplete();

    assert_eq!(report.daemon_log, DaemonLog::Refused);
    assert_eq!(report.failed, 1);
    match (report.failures.pop(), report.failures.is_empty()) {
        (Some(FailureError::DaemonLog(DaemonLogError::Io { path, source: _ })), true) => {
            assert_eq!(path, log);
        }
        (other, _) => panic!("the failures are not one refusal of the log: {other:?}"),
    }
    // The file has its 5 000 bytes and its mode, and the cleanup went on.
    assert_eq!(read(&log).len(), 5000);
    tmp.assert_gone(
        &seen,
        &[&tmp.dir(&r(0)), &tmp.log_of(&r(20))],
        "the cleanup",
    );
    assert_eq!(report.by_age.unwrap().runs, 1);

    let failure_at = line_at(
        &written,
        &format!("failure: cannot trim the log of the daemon {log}"),
    );
    assert_eq!(
        written.get(failure_at + 1).map(String::as_str),
        Some("daemon log: not trimmed")
    );
    assert_eq!(guard.restore(), Some(log.as_str()));
}
