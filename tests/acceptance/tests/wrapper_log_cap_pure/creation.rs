//! Cases 1 to 4: the constants and the creation of a log with a cap (specification, CK1, CF1,
//! CF2, CE7, CV8; 121 G3; 112 N13).

use std::fs;
use std::io::ErrorKind;

use pero_wrapper::{DEFAULT_LOG_CAP, LogFile, LogFileError, MAX_LOG_CAP, MIN_LOG_CAP};

use crate::support::{HEADER, SMALL, assert_bytes, folder, names_in};

/// `a <= b`, for two constants: compared when the test runs, so that a wrong constant fails
/// the test and not the build of the target.
fn is_at_most(a: u64, b: u64) -> bool {
    a <= b
}

#[test]
fn case_01_the_constants_of_the_cap() {
    assert_eq!(DEFAULT_LOG_CAP, 52_428_800);
    assert_eq!(MIN_LOG_CAP, 65_536);
    assert_eq!(MAX_LOG_CAP, 67_108_864);
    // No read of a log of this writer is cut by the bound of the store.
    assert!(
        is_at_most(MAX_LOG_CAP, pero_state::LOG_SCAN_LIMIT),
        "MAX_LOG_CAP is {MAX_LOG_CAP}, above LOG_SCAN_LIMIT, {}",
        pero_state::LOG_SCAN_LIMIT
    );
    // `SMALL` of the test cases is the smallest cap.
    assert_eq!(SMALL, MIN_LOG_CAP);
}

#[test]
fn case_02_a_log_is_created_with_its_header_and_its_cap() {
    assert_eq!(HEADER.len(), 11);

    let (dir, path, _) = folder();
    let first = LogFile::with_cap(&path, 100_000);
    assert!(first.is_ok(), "{first:?}");
    let first = first.unwrap();
    assert_bytes(&fs::read(&path).unwrap(), HEADER);
    assert_eq!(names_in(dir.path()), ["attempt-1.log"]);
    assert_eq!(first.cap(), 100_000);

    // A second log, in a folder of its own, without a cap: the default.
    let (dir2, path2, _) = folder();
    let second = LogFile::create(&path2);
    assert!(second.is_ok(), "{second:?}");
    let second = second.unwrap();
    assert_bytes(&fs::read(&path2).unwrap(), HEADER);
    assert_eq!(names_in(dir2.path()), ["attempt-1.log"]);
    assert_eq!(second.cap(), 52_428_800);
}

#[test]
fn case_03_a_cap_outside_the_bounds_is_taken_as_the_nearest_bound() {
    let caps_and_bounded: [(u64, u64); 5] = [
        (0, 65_536),
        (65_535, 65_536),
        (65_536, 65_536),
        (67_108_865, 67_108_864),
        (u64::MAX, 67_108_864),
    ];
    for (cap, bounded) in caps_and_bounded {
        // A folder for each.
        let (dir, path, _) = folder();
        let log = LogFile::with_cap(&path, cap);
        assert!(log.is_ok(), "the cap {cap}: {log:?}");
        assert_bytes(&fs::read(&path).unwrap(), HEADER);
        assert_eq!(names_in(dir.path()), ["attempt-1.log"], "the cap {cap}");
        assert_eq!(log.unwrap().cap(), bounded, "the cap {cap}");
    }
}

#[test]
fn case_04_a_folder_that_does_not_exist_gives_the_create_error() {
    let (dir, _, _) = folder();
    let path2 = dir.path().join("missing").join("attempt-1.log");

    let error = match LogFile::with_cap(&path2, SMALL) {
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
    // `dir` is still empty.
    assert_eq!(names_in(dir.path()), [""; 0]);
}
