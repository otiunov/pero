//! Cases 36 to 44: the log file (specification, G1 to G5, G8, V11, section 4.5; 015 F1, F2,
//! F7.1, F7.2).
//!
//! `dir` is a temporary folder and `path` is `dir/attempt-1.log`. The folder is removed when
//! the test ends.

use std::fs::{self, File};
use std::io::{ErrorKind, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use pero_contracts::step_log::{LogEntry, LogLine, LogPosition};
use pero_wrapper::{LogEncoder, LogFile, LogFileError, Mask};
use tempfile::TempDir;

use crate::support::{ERR, OUT, assert_bytes, read_after, t0, t0_plus};

/// The header of a log file: 11 bytes.
const HEADER: &[u8] = b"pero-log 1\n";

/// `e1`: the 35 bytes of case 14.
const E1: &[u8] = b"2026-12-25T03:00:00.000Z out hello\n";

/// `e2`.
const E2: &[u8] = b"2026-12-25T03:00:01.000Z err oops\n";

/// `dir` and `path`.
fn dir_and_path() -> (TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("attempt-1.log");
    (dir, path)
}

/// The path of the temporary file of `create` for `dir/attempt-1.log`.
fn temporary(dir: &TempDir) -> PathBuf {
    dir.path().join(".attempt-1.log.tmp")
}

/// The names of the entries of a folder, sorted.
fn names_in(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// All the bytes that this handle gives from its start.
fn read_from_start(handle: &mut File) -> Vec<u8> {
    handle.seek(SeekFrom::Start(0)).unwrap();
    let mut bytes = Vec::new();
    handle.read_to_end(&mut bytes).unwrap();
    bytes
}

#[test]
fn case_036_create_leaves_a_file_of_exactly_the_header() {
    let (dir, path) = dir_and_path();
    assert_eq!(HEADER.len(), 11);

    let log = LogFile::create(&path);

    assert!(log.is_ok(), "{log:?}");
    assert_bytes(&fs::read(&path).unwrap(), HEADER);
    assert_eq!(names_in(dir.path()), ["attempt-1.log"]);
    assert!(!temporary(&dir).exists());
}

#[test]
fn case_037_append_writes_behind_what_the_file_holds() {
    let (_dir, path) = dir_and_path();
    let mut log = LogFile::create(&path).unwrap();
    assert_eq!(E1.len(), 35);

    log.append(E1).unwrap();
    assert_bytes(&fs::read(&path).unwrap(), &[HEADER, E1].concat());

    log.append(b"").unwrap();
    log.append(E2).unwrap();
    assert_bytes(&fs::read(&path).unwrap(), &[HEADER, E1, E2].concat());
}

#[test]
fn case_038_a_reader_with_an_open_handle_sees_the_file_grow() {
    let (_dir, path) = dir_and_path();
    let mut log = LogFile::create(&path).unwrap();
    let mut h = File::open(&path).unwrap();
    let mut before = read_from_start(&mut h);
    assert_bytes(&before, HEADER);

    for number in 0..4 {
        let line = format!("2026-12-25T03:00:0{number}.000Z out line {number}\n");
        log.append(line.as_bytes()).unwrap();

        let through_the_handle = read_from_start(&mut h);
        let anew = fs::read(&path).unwrap();
        assert_bytes(&through_the_handle, &anew);
        assert!(
            anew.starts_with(&before),
            "after the append {number} the file does not begin with what it held before"
        );
        assert_bytes(&anew, &[&before[..], line.as_bytes()].concat());
        before = anew;
    }
}

#[test]
fn case_039_create_replaces_a_file_and_never_changes_it() {
    let (_dir, path) = dir_and_path();
    fs::write(&path, b"stale\n").unwrap();
    let mut old = File::open(&path).unwrap();

    let mut log = LogFile::create(&path).unwrap();
    log.append(E1).unwrap();

    assert_bytes(&fs::read(&path).unwrap(), &[HEADER, E1].concat());
    // The handle still reads the old bytes: the old file was replaced, not cut short.
    assert_bytes(&read_from_start(&mut old), b"stale\n");
}

#[test]
fn case_040_a_temporary_file_that_was_left_behind_is_taken_over() {
    let (dir, path) = dir_and_path();
    fs::write(temporary(&dir), [b'z'; 100]).unwrap();

    let log = LogFile::create(&path);

    assert!(log.is_ok(), "{log:?}");
    assert_bytes(&fs::read(&path).unwrap(), HEADER);
    assert!(!temporary(&dir).exists());
}

#[test]
fn case_041_a_folder_that_does_not_exist_gives_the_create_error() {
    let (dir, _) = dir_and_path();
    let path2 = dir.path().join("missing").join("attempt-1.log");

    let error = match LogFile::create(&path2) {
        Err(error) => error,
        Ok(log) => panic!("the log file was created: {log:?}"),
    };

    assert_eq!(
        error.to_string(),
        format!("cannot create the log file {}", path2.display())
    );
    match error {
        LogFileError::Create { path, source } => {
            assert_eq!(path, path2);
            assert_eq!(source.kind(), ErrorKind::NotFound, "{source:?}");
        }
        other => panic!("not the create error: {other:?}"),
    }
    assert_eq!(names_in(dir.path()), [""; 0]);
}

#[test]
fn case_042_a_path_without_a_file_name_is_an_invalid_input() {
    for path in [Path::new("/"), Path::new("")] {
        match LogFile::create(path) {
            Err(LogFileError::Create { source, .. }) => {
                assert_eq!(
                    source.kind(),
                    ErrorKind::InvalidInput,
                    "{path:?}: {source:?}"
                );
            }
            other => panic!("{path:?}: not the create error: {other:?}"),
        }
    }
}

#[test]
fn case_043_a_folder_at_the_path_of_the_log_is_left_as_it_was() {
    let (dir, path) = dir_and_path();
    fs::create_dir(&path).unwrap();
    fs::write(path.join("keep.txt"), b"keep\n").unwrap();

    let created = LogFile::create(&path);

    assert!(
        matches!(created, Err(LogFileError::Create { .. })),
        "{created:?}"
    );
    assert!(path.is_dir());
    assert_eq!(names_in(&path), ["keep.txt"]);
    assert_bytes(&fs::read(path.join("keep.txt")).unwrap(), b"keep\n");
    assert!(!temporary(&dir).exists());
    assert_eq!(names_in(dir.path()), ["attempt-1.log"]);
}

#[test]
fn case_044_what_the_encoder_and_the_file_write_is_read_back_as_a_log() {
    let (_dir, path) = dir_and_path();
    let mut log = LogFile::create(&path).unwrap();
    let mut enc = LogEncoder::new(&Mask::new(["tok-121-not-real"]));
    let mut out = Vec::new();

    enc.push(t0(), OUT, b"a tok-121-not-real\n", &mut out);
    enc.push(t0_plus(1), ERR, b"b\n", &mut out);
    enc.end(t0_plus(1), OUT, &mut out);
    enc.end(t0_plus(1), ERR, &mut out);
    log.append(&out).unwrap();

    // Read as section 5.9 of the 015 specification says, from the position 0.
    let file = fs::read(&path).unwrap();
    let (header, header_len, entries, continue_from) = read_after(&file, LogPosition::START);

    assert_eq!(header.gap_at, None);
    assert_eq!(header_len, 11);
    assert_eq!(
        entries,
        [
            (
                LogPosition::new(0),
                LogEntry::Line(LogLine {
                    at: t0(),
                    stream: OUT,
                    continued: false,
                    text: "a ***".to_owned(),
                })
            ),
            (
                LogPosition::new(35),
                LogEntry::Line(LogLine {
                    at: t0_plus(1),
                    stream: ERR,
                    continued: false,
                    text: "b".to_owned(),
                })
            ),
        ]
    );
    assert_eq!(continue_from, LogPosition::new(66));
}
