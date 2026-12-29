//! The log file: no process, a temporary folder.

use std::error::Error;

use crate::{LogFile, LogFileError};

const HEADER: &[u8] = b"pero-log 1\n";

/// G1, G4, G5.
#[test]
fn create_writes_the_header_and_append_writes_behind_it() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("attempt-1.log");
    std::fs::write(folder.path().join(".attempt-1.log.tmp"), b"left behind").unwrap();

    let mut log = LogFile::create(&path).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), HEADER);
    assert!(!folder.path().join(".attempt-1.log.tmp").exists());

    log.append(b"one\n").unwrap();
    log.append(b"").unwrap();
    log.append(b"two\n").unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"pero-log 1\none\ntwo\n");
}

/// G3, 4.5.
#[test]
fn a_log_that_cannot_be_created_names_its_path_and_leaves_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("missing").join("attempt-1.log");
    let error = LogFile::create(&path).unwrap_err();
    assert_eq!(
        error.to_string(),
        format!("cannot create the log file {}", path.display())
    );
    assert_eq!(
        error
            .source()
            .unwrap()
            .downcast_ref::<std::io::Error>()
            .unwrap()
            .kind(),
        std::io::ErrorKind::NotFound
    );
    assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 0);

    // A folder at the path of the log: the rename fails, and the temporary file is removed.
    let taken = folder.path().join("attempt-2.log");
    std::fs::create_dir(&taken).unwrap();
    assert!(matches!(
        LogFile::create(&taken),
        Err(LogFileError::Create { .. })
    ));
    assert!(!folder.path().join(".attempt-2.log.tmp").exists());
    assert!(taken.is_dir());

    for path in ["/", ""] {
        match LogFile::create(std::path::Path::new(path)) {
            Err(LogFileError::Create { source, .. }) => {
                assert_eq!(source.kind(), std::io::ErrorKind::InvalidInput);
            }
            other => panic!("expected Create, found {other:?}"),
        }
    }
}
