//! Case 80: the messages and the sources of the errors (specification, section 5.3).

use std::error::Error;
use std::io;

use pero_state::{ListRunsError, StorageError, UnlistedRunError};

/// A cause of the test's own, with the text `boom`.
fn boom() -> io::Error {
    io::Error::other("boom")
}

/// The message of the source of an error.
fn source_text(error: &dyn Error) -> Option<String> {
    error.source().map(ToString::to_string)
}

#[test]
fn case_80_the_errors_have_the_messages_and_the_sources_of_section_5_3() {
    let x = || "/d/x".to_owned();

    let plain = [
        (
            UnlistedRunError::NoRunState { path: x() },
            "the run has no run state: nothing is at /d/x",
        ),
        (
            UnlistedRunError::NotAFolder { path: x() },
            "the entry /d/x is not a folder",
        ),
        (
            UnlistedRunError::NotAFile { path: x() },
            "the entry /d/x is not a regular file",
        ),
    ];
    for (error, message) in plain {
        assert_eq!(error.to_string(), message);
        assert!(error.source().is_none(), "{error:?}");
    }

    let error = UnlistedRunError::Storage(StorageError::Read {
        path: x(),
        source: boom(),
    });
    assert_eq!(error.to_string(), "cannot read the file /d/x");
    assert_eq!(source_text(&error).as_deref(), Some("boom"));

    let error = ListRunsError::Storage(StorageError::ListFolder {
        path: "/d/runs".to_owned(),
        source: boom(),
    });
    assert_eq!(error.to_string(), "cannot list the folder /d/runs");
    assert_eq!(source_text(&error).as_deref(), Some("boom"));

    let error = UnlistedRunError::from(StorageError::Read {
        path: x(),
        source: boom(),
    });
    assert!(
        matches!(&error, UnlistedRunError::Storage(StorageError::Read { path, .. }) if path == "/d/x"),
        "{error:?}"
    );

    let error = ListRunsError::from(StorageError::ListFolder {
        path: "/d/runs".to_owned(),
        source: boom(),
    });
    assert!(
        matches!(
            &error,
            ListRunsError::Storage(StorageError::ListFolder { path, .. }) if path == "/d/runs"
        ),
        "{error:?}"
    );
}
