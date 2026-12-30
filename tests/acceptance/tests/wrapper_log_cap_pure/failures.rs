//! Cases 13 to 16: a replacement that fails, and what `append` checks (specification, CE1,
//! CE2, CE5 to CE7, CS6, CR1, section 9.2).
//!
//! Cases 13 and 14 provoke the two failures of a replacement that a test can stage on both
//! systems and for every user: a folder at the temporary name, which the system refuses to
//! open for writing, and a folder at the name of the log, which the rename refuses. Both
//! folders are made by the test in its own temporary folder.

use std::fs;
use std::io::ErrorKind;

use pero_wrapper::LogFileError;

use crate::support::{HEADER, Log, assert_bytes, entry, len_of, names_in, note, thousands};

/// The file of a log with the entries 0 to 64: 65 011 bytes.
fn header_and_65_entries() -> Vec<u8> {
    [HEADER, &thousands(0..=64)].concat()
}

/// Whether the error is `LogFileError::Append`.
fn is_append(result: &Result<(), LogFileError>) -> bool {
    matches!(result, Err(LogFileError::Append { .. }))
}

/// The error of a call that must be `LogFileError::Append` with this path and a source of
/// the kind `InvalidInput`.
#[track_caller]
fn assert_invalid_input(result: Result<(), LogFileError>, log: &Log) {
    match result {
        Err(LogFileError::Append { path, source }) => {
            assert_eq!(path, log.path);
            assert_eq!(source.kind(), ErrorKind::InvalidInput, "{source:?}");
        }
        other => panic!("not the append error: {other:?}"),
    }
}

#[test]
fn case_13_a_folder_at_the_temporary_name_fails_the_drop_and_ends_the_log() {
    // (a) Every entry with a call of its own.
    let mut log = Log::small();
    fs::create_dir(&log.tmp).unwrap();

    // The first 65 calls are `Ok`.
    log.append_thousands(0..=64);

    let dropped = log.file.append(&entry(65, 1_000));
    match dropped {
        Err(error) => {
            assert_eq!(
                error.to_string(),
                format!(
                    "cannot drop the middle of the log file {}",
                    log.path.display()
                )
            );
            match error {
                LogFileError::Replace { path, source } => {
                    assert_eq!(path, log.path);
                    assert_eq!(source.kind(), ErrorKind::IsADirectory, "{source:?}");
                }
                other => panic!("not the replace error: {other:?}"),
            }
        }
        Ok(()) => panic!("the entry 65 was appended in spite of the folder at the temporary name"),
    }
    // The file that has the name of the log is untouched, and so is the folder.
    assert_bytes(&log.read(), &header_and_65_entries());
    assert_eq!(len_of(&log.path), 65_011);
    assert!(log.tmp.is_dir());
    assert_eq!(names_in(&log.tmp), [""; 0]);

    // After an error the value writes nothing more, whatever it is given.
    let later = log.file.append(&entry(66, 30));
    assert!(is_append(&later), "{later:?}");
    let later = log.file.append(b"");
    assert!(is_append(&later), "{later:?}");
    assert_bytes(&log.read(), &header_and_65_entries());
    assert!(log.tmp.is_dir());
    assert_eq!(names_in(&log.tmp), [""; 0]);
    assert_eq!(names_in(log.dir()), [".attempt-1.log.tmp", "attempt-1.log"]);

    // (b) The entry that does not fit is the third of four in one call.
    let mut second = Log::small();
    fs::create_dir(&second.tmp).unwrap();
    second.append_thousands(0..=62);

    let dropped = second.file.append(&thousands(63..=66));

    assert!(
        matches!(dropped, Err(LogFileError::Replace { .. })),
        "{dropped:?}"
    );
    // The entries of the call that fitted are in the file.
    assert_bytes(&second.read(), &header_and_65_entries());
    assert!(second.tmp.is_dir());
    assert_eq!(names_in(&second.tmp), [""; 0]);
}

#[test]
fn case_14_a_folder_at_the_name_of_the_log_fails_the_rename_and_the_new_file_is_removed() {
    let mut log = Log::small();
    log.append_thousands(0..=64);

    // The test moves the log file away and puts a folder at its place. The value goes on
    // reading and writing its file through its handle.
    let moved = log.dir().join("moved.log");
    fs::rename(&log.path, &moved).unwrap();
    fs::create_dir(&log.path).unwrap();

    let dropped = log.file.append(&entry(65, 1_000));

    match dropped {
        Err(LogFileError::Replace { path, source }) => {
            assert_eq!(path, log.path);
            assert_eq!(source.kind(), ErrorKind::IsADirectory, "{source:?}");
        }
        other => panic!("not the replace error: {other:?}"),
    }
    // The new file, which this call created under the temporary name, is removed.
    assert!(
        fs::symlink_metadata(&log.tmp).is_err(),
        "the temporary name still exists"
    );
    // The folder is as it was.
    assert!(log.path.is_dir());
    assert_eq!(names_in(&log.path), [""; 0]);
    // The file that was moved is untouched.
    assert_bytes(&fs::read(&moved).unwrap(), &header_and_65_entries());
    assert_eq!(len_of(&moved), 65_011);
    assert_eq!(names_in(log.dir()), ["attempt-1.log", "moved.log"]);
}

#[test]
fn case_15_bytes_that_are_no_whole_entries_are_refused_before_anything_is_written() {
    // First: no bytes are nothing, and the longest entry is an entry.
    let mut first = Log::small();
    first.file.append(b"").unwrap();
    assert_bytes(&first.read(), HEADER);
    first.file.append(&entry(0, 16_414)).unwrap();
    let file = first.read();
    assert_bytes(&file, &[HEADER, &entry(0, 16_414)].concat());
    assert_eq!(file.len(), 16_425);

    // Second: bytes that do not end with a line feed.
    let mut second = Log::small();
    let refused = second.file.append(&entry(0, 100)[..99]);
    assert_invalid_input(refused, &second);
    assert_bytes(&second.read(), HEADER);
    // After the error the value writes nothing more, not a whole entry either.
    let later = second.file.append(&entry(1, 100));
    assert!(is_append(&later), "{later:?}");
    assert_bytes(&second.read(), HEADER);

    // Third: an entry of 16 415 bytes with its line feed, behind one that is right.
    let mut third = Log::small();
    let too_long = [entry(0, 100), vec![b'x'; 16_414], b"\n".to_vec()].concat();
    let refused = third.file.append(&too_long);
    assert_invalid_input(refused, &third);
    assert_bytes(&third.read(), HEADER);

    // Fourth: three bytes without a line feed behind an entry.
    let mut fourth = Log::small();
    let unfinished = [entry(0, 100), b"abc".to_vec()].concat();
    let refused = fourth.file.append(&unfinished);
    assert_invalid_input(refused, &fourth);
    assert_bytes(&fourth.read(), HEADER);

    for log in [&first, &second, &third, &fourth] {
        log.holds_only_the_log();
    }
}

#[test]
fn case_16_the_entry_that_causes_a_drop_must_be_a_line_of_output() {
    // First: one call with an entry that fits and 200 bytes that do not fit and are no line
    // of output.
    let mut first = Log::small();
    first.append_thousands(0..=64);
    let no_line = [entry(65, 400), vec![b'x'; 199], b"\n".to_vec()].concat();

    let refused = first.file.append(&no_line);

    assert_invalid_input(refused, &first);
    // The entry of the call in front of it is in the file, and nothing was replaced.
    let file = first.read();
    assert_bytes(&file, &[header_and_65_entries(), entry(65, 400)].concat());
    assert_eq!(file.len(), 65_411);
    first.holds_only_the_log();

    // Second: the entry that does not fit is a note.
    let mut second = Log::small();
    second.append_thousands(0..=64);
    second.file.append(&entry(65, 500)).unwrap();
    assert_eq!(note(0, 1, 1).len(), 45);

    let refused = second.file.append(&note(0, 1, 1));

    assert_invalid_input(refused, &second);
    let file = second.read();
    assert_bytes(&file, &[header_and_65_entries(), entry(65, 500)].concat());
    assert_eq!(file.len(), 65_511);
    second.holds_only_the_log();
}
