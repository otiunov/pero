//! Cases 1 to 8: what the creation of a log meets at its temporary name and at the name of
//! the log (specification, NF2 to NF4, NG1, NG3, NG4, NK2 to NK9).
//!
//! `tmp` is the temporary name of the log, `attempt/.attempt-1.log.tmp`. In the cases 1 to 7
//! the test puts an entry there before the log is created; in case 8 it puts a link at the
//! name of the log itself.

use std::io::ErrorKind;
use std::path::Path;

use pero_wrapper::{LogFile, LogFileError};

use crate::support::{
    Case, HEADER, Link, SMALL, assert_bytes, entry, is_plain_file_with, is_the_staged_folder,
    nothing_has_the_name, read_through,
};

/// `HEADER` and `entry(0, 1000)`: 1 011 bytes.
fn header_and_one_entry() -> Vec<u8> {
    let bytes = [HEADER, &entry(0, 1_000)].concat();
    assert_eq!(bytes.len(), 1_011);
    bytes
}

/// `LogFile::create(path)`, which must be `Ok`, and then `append(entry(0, 1000))`, which
/// must be `Ok`. Returns the log, so that it lives until the test has looked.
#[track_caller]
fn create_and_append_one_entry(case: &Case) -> LogFile {
    let mut log = match LogFile::create(&case.path) {
        Ok(log) => log,
        Err(error) => panic!("the log file was not created: {error:?}"),
    };
    if let Err(error) = log.append(&entry(0, 1_000)) {
        panic!("the entry 0 was not appended: {error:?}");
    }
    log
}

/// What the cases 1 to 5 and 8 expect after the two calls: `path` is a plain file with
/// `HEADER` and the entry, nothing has the name `tmp`, and `attempt` holds exactly the log.
#[track_caller]
fn the_log_is_a_new_file_of_its_own(case: &Case) {
    is_plain_file_with(&case.path, &header_and_one_entry());
    nothing_has_the_name(&case.tmp);
    case.attempt_holds_exactly(&["attempt-1.log"]);
}

/// Case 1: Z at `tmp` with a handle held on it; for (b) the leftover may not be written.
fn a_leftover_at_the_temporary_name_is_removed_and_never_opened(read_only: bool) {
    let case = Case::new();
    let mut old = case.stage_leftover(&case.tmp);
    if read_only {
        // After the test has opened `old`.
        case.make_read_only(&case.tmp);
    }

    let _log = create_and_append_one_entry(&case);

    the_log_is_a_new_file_of_its_own(&case);
    // Through `old`: exactly the 100 bytes of `z`, so the leftover was neither emptied nor
    // written.
    assert_bytes(&read_through(&mut old), &[b'z'; 100]);
    case.picture_is_unchanged();
}

#[test]
fn case_01a_a_leftover_at_the_temporary_name_is_removed_and_never_opened() {
    a_leftover_at_the_temporary_name_is_removed_and_never_opened(false);
}

#[test]
fn case_01b_a_leftover_that_may_not_be_written_is_removed_and_never_opened() {
    a_leftover_at_the_temporary_name_is_removed_and_never_opened(true);
}

/// Cases 2 to 5: one of the links at `tmp`.
fn a_link_at_the_temporary_name_is_removed_and_nothing_goes_through_it(link: Link) {
    let case = Case::new();
    case.stage(link, &case.tmp);

    let _log = create_and_append_one_entry(&case);

    the_log_is_a_new_file_of_its_own(&case);
    // What the link led to is as it was: the victim has its bytes and one name, nothing was
    // created where a dangling link led, and the vault holds its one file.
    case.picture_is_unchanged();
}

#[test]
fn case_02_a_symbolic_link_to_a_file_at_the_temporary_name_is_removed() {
    a_link_at_the_temporary_name_is_removed_and_nothing_goes_through_it(Link::S);
}

#[test]
fn case_03_a_dangling_symbolic_link_at_the_temporary_name_creates_nothing_where_it_leads() {
    a_link_at_the_temporary_name_is_removed_and_nothing_goes_through_it(Link::D);
}

#[test]
fn case_04_a_symbolic_link_to_a_folder_at_the_temporary_name_is_removed() {
    a_link_at_the_temporary_name_is_removed_and_nothing_goes_through_it(Link::F);
}

#[test]
fn case_05_a_hard_link_at_the_temporary_name_is_removed_and_the_file_keeps_its_bytes() {
    a_link_at_the_temporary_name_is_removed_and_nothing_goes_through_it(Link::H);
}

#[test]
fn case_06_a_named_pipe_at_the_temporary_name_is_removed_without_an_open() {
    let case = Case::new();
    // The test holds the pipe open for reading and writing from here to its end, so no open
    // of the pipe can wait, whatever the product does (XN7).
    let held = case.stage_pipe(&case.tmp);

    let created = LogFile::create(&case.path);

    let log = match created {
        Ok(log) => log,
        Err(error) => panic!("the log file was not created: {error:?}"),
    };
    is_plain_file_with(&case.path, HEADER);
    nothing_has_the_name(&case.tmp);
    case.attempt_holds_exactly(&["attempt-1.log"]);
    // The test reads nothing from its handle.
    drop(log);
    drop(held);
}

/// Case 7: DIR at `tmp`, and one of the two functions that create a log.
fn a_folder_at_the_temporary_name_fails_the_creation_and_stays(
    create: impl FnOnce(&Path) -> Result<LogFile, LogFileError>,
) {
    let case = Case::new();
    case.stage_folder_with_a_file(&case.tmp);

    let error = match create(&case.path) {
        Err(error) => error,
        Ok(log) => {
            panic!("the log file was created in spite of the folder at the temporary name: {log:?}")
        }
    };

    assert_eq!(
        error.to_string(),
        format!("cannot create the log file {}", case.path.display())
    );
    match error {
        LogFileError::Create { path, source } => {
            assert_eq!(path, case.path);
            assert_eq!(source.kind(), ErrorKind::IsADirectory, "{source:?}");
        }
        other => panic!("not the create error: {other:?}"),
    }
    nothing_has_the_name(&case.path);
    // The folder stays, with what is in it.
    is_the_staged_folder(&case.tmp);
    case.attempt_holds_exactly(&[".attempt-1.log.tmp"]);
    case.picture_is_unchanged();
}

#[test]
fn case_07a_a_folder_at_the_temporary_name_fails_create_and_stays() {
    a_folder_at_the_temporary_name_fails_the_creation_and_stays(LogFile::create);
}

#[test]
fn case_07b_a_folder_at_the_temporary_name_fails_with_cap_and_stays() {
    a_folder_at_the_temporary_name_fails_the_creation_and_stays(|path| {
        LogFile::with_cap(path, SMALL)
    });
}

/// Case 8: one of the links at `path`, the name of the log.
fn a_link_at_the_name_of_the_log_is_replaced_and_never_followed(link: Link) {
    let case = Case::new();
    case.stage(link, &case.path);

    let _log = create_and_append_one_entry(&case);

    // The rename replaced the link by the new file, and the entry went into that file
    // through the handle.
    the_log_is_a_new_file_of_its_own(&case);
    case.picture_is_unchanged();
}

#[test]
fn case_08_s_a_symbolic_link_to_a_file_at_the_name_of_the_log_is_replaced() {
    a_link_at_the_name_of_the_log_is_replaced_and_never_followed(Link::S);
}

#[test]
fn case_08_d_a_dangling_symbolic_link_at_the_name_of_the_log_is_replaced() {
    a_link_at_the_name_of_the_log_is_replaced_and_never_followed(Link::D);
}

#[test]
fn case_08_f_a_symbolic_link_to_a_folder_at_the_name_of_the_log_is_replaced() {
    a_link_at_the_name_of_the_log_is_replaced_and_never_followed(Link::F);
}

#[test]
fn case_08_h_a_hard_link_at_the_name_of_the_log_is_replaced() {
    a_link_at_the_name_of_the_log_is_replaced_and_never_followed(Link::H);
}
