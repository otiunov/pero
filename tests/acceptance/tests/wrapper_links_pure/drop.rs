//! Cases 9 to 17: what a drop meets at its temporary name and at the name of the log
//! (specification, NF3, NF4, NF6, NG2 to NG4, NK2 to NK9; 123 CR7, CE5, CE6).
//!
//! The entries and the numbers are those of the example X1 of 123: 65 entries of 1 000 bytes
//! fill a log with the cap 65 536 to 65 011 bytes, and the entry 65 causes its first drop.
//! The test puts an entry at the temporary name after the log was created and before that
//! drop is due. No case here stages a named pipe: a drop at fault would write a whole version
//! of the log into it (XN7).

use std::fs;
use std::io::ErrorKind;

use pero_wrapper::LogFileError;

use crate::support::{
    Case, Link, after, append_thousands, assert_bytes, before, entry, header, is_a_symbolic_link,
    is_an_empty_folder, is_plain_file_with, is_the_staged_folder, note, nothing_has_the_name,
    read_through, thousands,
};

/// The error of a drop that must be `LogFileError::Replace` with the path of the log and a
/// source of the kind `IsADirectory`.
#[track_caller]
fn is_the_replace_error_for_a_folder(dropped: Result<(), LogFileError>, case: &Case) {
    match dropped {
        Err(LogFileError::Replace { path, source }) => {
            assert_eq!(path, case.path);
            assert_eq!(source.kind(), ErrorKind::IsADirectory, "{source:?}");
        }
        other => panic!("not the replace error: {other:?}"),
    }
}

#[test]
fn case_09_a_leftover_at_the_temporary_name_is_removed_by_a_drop_and_never_opened() {
    let case = Case::new();
    let mut log = case.log();
    append_thousands(&mut log, 0..=64);
    let mut old = case.stage_leftover(&case.tmp);

    append_thousands(&mut log, 65..=65);

    is_plain_file_with(&case.path, &after());
    case.attempt_holds_exactly(&["attempt-1.log"]);
    // Through `old`: exactly the 100 bytes of `z`, so the leftover was neither emptied nor
    // written.
    assert_bytes(&read_through(&mut old), &[b'z'; 100]);
}

/// Cases 10 to 13: one of the links at `tmp` when the first drop is due.
fn a_link_at_the_temporary_name_is_removed_by_a_drop_and_the_log_goes_on(link: Link) {
    let case = Case::new();
    let mut log = case.log();
    append_thousands(&mut log, 0..=64);
    case.stage(link, &case.tmp);

    append_thousands(&mut log, 65..=65);

    // The first look: the new version has the name of the log, as a file of its own.
    is_plain_file_with(&case.path, &after());

    append_thousands(&mut log, 66..=70);

    // The second look: the later entries went into that file.
    let with_later_entries = [after(), thousands(66..=70)].concat();
    assert_eq!(with_later_entries.len(), 37_071);
    is_plain_file_with(&case.path, &with_later_entries);
    nothing_has_the_name(&case.tmp);
    case.attempt_holds_exactly(&["attempt-1.log"]);
    // Nothing of the new version and no later entry went where the link led.
    case.picture_is_unchanged();
}

#[test]
fn case_10_a_symbolic_link_to_a_file_at_the_temporary_name_is_removed_by_a_drop() {
    a_link_at_the_temporary_name_is_removed_by_a_drop_and_the_log_goes_on(Link::S);
}

#[test]
fn case_11_a_dangling_symbolic_link_at_the_temporary_name_is_removed_by_a_drop() {
    a_link_at_the_temporary_name_is_removed_by_a_drop_and_the_log_goes_on(Link::D);
}

#[test]
fn case_12_a_symbolic_link_to_a_folder_at_the_temporary_name_is_removed_by_a_drop() {
    a_link_at_the_temporary_name_is_removed_by_a_drop_and_the_log_goes_on(Link::F);
}

#[test]
fn case_13_a_hard_link_at_the_temporary_name_is_removed_by_a_drop() {
    a_link_at_the_temporary_name_is_removed_by_a_drop_and_the_log_goes_on(Link::H);
}

#[test]
fn case_14_a_folder_with_a_file_at_the_temporary_name_fails_the_drop_and_stays() {
    let case = Case::new();
    let mut log = case.log();
    append_thousands(&mut log, 0..=64);
    case.stage_folder_with_a_file(&case.tmp);

    let dropped = log.append(&entry(65, 1_000));
    let later = log.append(&entry(66, 30));

    match &dropped {
        Err(error) => assert_eq!(
            error.to_string(),
            format!(
                "cannot drop the middle of the log file {}",
                case.path.display()
            )
        ),
        Ok(()) => panic!("the entry 65 was appended in spite of the folder at the temporary name"),
    }
    is_the_replace_error_for_a_folder(dropped, &case);
    // After an error the value writes nothing more.
    assert!(
        matches!(later, Err(LogFileError::Append { .. })),
        "{later:?}"
    );
    // The file that has the name of the log is untouched.
    is_plain_file_with(&case.path, &before());
    // The folder stays, with what is in it.
    is_the_staged_folder(&case.tmp);
    case.attempt_holds_exactly(&[".attempt-1.log.tmp", "attempt-1.log"]);
}

#[test]
fn case_15_a_drop_whose_rename_fails_removes_its_file_and_has_written_through_no_link() {
    let case = Case::new();
    let mut log = case.log();
    append_thousands(&mut log, 0..=64);
    // The test moves the log file away and puts a folder at its place, so that the rename of
    // the drop fails. The value goes on reading and writing its file through its handle.
    let moved = case.attempt.join("moved.log");
    fs::rename(&case.path, &moved).unwrap();
    fs::create_dir(&case.path).unwrap();
    case.stage(Link::S, &case.tmp);

    let dropped = log.append(&entry(65, 1_000));

    is_the_replace_error_for_a_folder(dropped, &case);
    // The link is gone, and so is the file of the call.
    nothing_has_the_name(&case.tmp);
    is_an_empty_folder(&case.path);
    is_plain_file_with(&moved, &before());
    case.attempt_holds_exactly(&["attempt-1.log", "moved.log"]);
    // The new version was not written into the file behind the link before the rename
    // failed.
    case.picture_is_unchanged();
}

#[test]
fn case_16_entries_go_through_the_handle_and_a_drop_replaces_a_link_at_the_name_of_the_log() {
    let case = Case::new();
    let mut log = case.log();
    append_thousands(&mut log, 0..=9);
    // The test moves the log file away and gives the name of the log to a link.
    let own = case.attempt.join("own.log");
    fs::rename(&case.path, &own).unwrap();
    case.stage(Link::S, &case.path);

    append_thousands(&mut log, 10..=64);

    // The first look: the entries went into the file of the value, and none through the
    // link.
    is_plain_file_with(&own, &before());
    is_a_symbolic_link(&case.path);
    case.picture_is_unchanged();

    append_thousands(&mut log, 65..=65);

    // The second look: the drop replaced the link by its new file.
    is_plain_file_with(&case.path, &after());
    is_plain_file_with(&own, &before());
    nothing_has_the_name(&case.tmp);
    case.attempt_holds_exactly(&["attempt-1.log", "own.log"]);
    case.picture_is_unchanged();
}

#[test]
fn case_17_every_drop_removes_what_has_the_temporary_name() {
    let case = Case::new();
    let mut log = case.log();
    append_thousands(&mut log, 0..=64);
    case.stage(Link::S, &case.tmp);

    // The first drop meets the symbolic link.
    append_thousands(&mut log, 65..=65);
    append_thousands(&mut log, 66..=98);
    // The second drop meets a hard link.
    case.stage(Link::H, &case.tmp);
    append_thousands(&mut log, 99..=99);

    // The file of case 7 of 123.
    let expected = [
        header(16_000),
        thousands(0..=15),
        note(99, 68_000, 68),
        thousands(84..=98),
        entry(99, 1_000),
    ]
    .concat();
    assert_eq!(expected.len(), 32_071);
    is_plain_file_with(&case.path, &expected);
    nothing_has_the_name(&case.tmp);
    case.attempt_holds_exactly(&["attempt-1.log"]);
    case.picture_is_unchanged();
}
