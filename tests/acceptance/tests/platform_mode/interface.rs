//! Cases 1 and 2: the interface (specification, section 4, and E4). Nothing is called and no
//! entry is made.

use std::error::Error;
use std::fmt::Debug;
use std::io;
use std::path::{Path, PathBuf};

// Both names of the task come from the root of the crate.
use pero_platform::{EntryKind, SocketModeError, set_socket_mode};

/// The bounds that section 4 names, through a generic function.
fn an_error_that_crosses_threads<T: Error + Send + Sync + 'static + Debug>() {}

/// The fields of one value of the error, each with the type that section 4 gives it.
struct Parts {
    variant: &'static str,
    path: PathBuf,
    mode: Option<u32>,
    kind: Option<EntryKind>,
    source: Option<io::Error>,
}

/// Takes a value apart by one `match` without a wildcard arm: a seventh value of the error,
/// or a field with another name or another type, does not compile.
fn take_apart(error: SocketModeError) -> Parts {
    match error {
        SocketModeError::Mode { path, mode } => Parts {
            variant: "Mode",
            path,
            mode: Some(mode),
            kind: None,
            source: None,
        },
        SocketModeError::RegularFile { path } => Parts {
            variant: "RegularFile",
            path,
            mode: None,
            kind: None,
            source: None,
        },
        SocketModeError::NotASocket { path, kind } => Parts {
            variant: "NotASocket",
            path,
            mode: None,
            kind: Some(kind),
            source: None,
        },
        SocketModeError::NoProc { path, source } => Parts {
            variant: "NoProc",
            path,
            mode: None,
            kind: None,
            source: Some(source),
        },
        SocketModeError::NoVol { path, source } => Parts {
            variant: "NoVol",
            path,
            mode: None,
            kind: None,
            source: Some(source),
        },
        SocketModeError::Io { path, source } => Parts {
            variant: "Io",
            path,
            mode: None,
            kind: None,
            source: Some(source),
        },
    }
}

/// A source for a built value: an error of the kind `NotFound`.
fn not_found() -> io::Error {
    io::Error::from(io::ErrorKind::NotFound)
}

/// Case 1: both names are reached from the crate root, the function has the signature of
/// section 4, the error has its bounds, and each of its six values is built from its fields
/// and taken apart again. Most of the case is that this compiles.
#[test]
fn case_01_the_interface_is_reached_from_the_crate_root_with_its_signature_and_its_six_values() {
    let function: fn(&Path, u32) -> Result<(), SocketModeError> = set_socket_mode;
    // Nothing is called here: the calls are in the other modules.
    let _ = function;

    an_error_that_crosses_threads::<SocketModeError>();

    let path: PathBuf = PathBuf::from("/a/b");
    let mode: u32 = 0o1232;
    let kind: EntryKind = EntryKind::Link;
    let built = [
        SocketModeError::Mode {
            path: path.clone(),
            mode,
        },
        SocketModeError::RegularFile { path: path.clone() },
        SocketModeError::NotASocket {
            path: path.clone(),
            kind,
        },
        SocketModeError::NoProc {
            path: path.clone(),
            source: not_found(),
        },
        SocketModeError::NoVol {
            path: path.clone(),
            source: not_found(),
        },
        SocketModeError::Io {
            path: path.clone(),
            source: not_found(),
        },
    ];
    let expected: [(&str, Option<u32>, Option<EntryKind>, bool); 6] = [
        ("Mode", Some(mode), None, false),
        ("RegularFile", None, None, false),
        ("NotASocket", None, Some(kind), false),
        ("NoProc", None, None, true),
        ("NoVol", None, None, true),
        ("Io", None, None, true),
    ];

    for (error, (variant, mode, kind, has_source)) in built.into_iter().zip(expected) {
        let parts = take_apart(error);
        assert_eq!(parts.variant, variant, "case 1: the value that was built");
        assert_eq!(parts.path, path, "case 1: the path of {variant}");
        assert_eq!(parts.mode, mode, "case 1: the mode of {variant}");
        assert_eq!(parts.kind, kind, "case 1: the kind of {variant}");
        assert_eq!(
            parts
                .source
                .as_ref()
                .map(|source: &io::Error| source.kind()),
            has_source.then_some(io::ErrorKind::NotFound),
            "case 1: the source of {variant}"
        );
    }
}

/// The source of an error must be a `std::io::Error` of the kind `NotFound`.
fn expect_the_source(error: &SocketModeError) {
    let source: &(dyn Error + 'static) = match error.source() {
        Some(source) => source,
        None => panic!("case 2: {error:?} has no source, expected the error that it holds"),
    };
    match source.downcast_ref::<io::Error>() {
        Some(source) => assert_eq!(
            source.kind(),
            io::ErrorKind::NotFound,
            "case 2: the kind of the source of {error:?}"
        ),
        None => panic!("case 2: the source of {error:?} is no std::io::Error: {source:?}"),
    }
}

/// An error that must have no source.
fn expect_no_source(error: &SocketModeError) {
    if let Some(source) = error.source() {
        panic!("case 2: {error:?} has the source {source:?}, expected none");
    }
}

/// Case 2: the texts of the six values, with the path `/a/b`. The first seven texts have no
/// source; `NoProc`, `NoVol` and `Io` have theirs as the next link of the chain.
#[test]
fn case_02_the_texts_and_the_sources_of_the_six_values() {
    let path = || PathBuf::from("/a/b");

    let error = SocketModeError::Mode {
        path: path(),
        mode: 0o1232,
    };
    assert_eq!(
        error.to_string(),
        "cannot set the mode 0o1232 on the socket /a/b: a mode holds only the nine permission \
         bits"
    );
    expect_no_source(&error);

    let error = SocketModeError::RegularFile { path: path() };
    assert_eq!(error.to_string(), "/a/b is a regular file, not a socket");
    expect_no_source(&error);

    let kinds = [
        (EntryKind::Folder, "/a/b is a folder, not a socket"),
        (EntryKind::NamedPipe, "/a/b is a named pipe, not a socket"),
        (EntryKind::Device, "/a/b is a device, not a socket"),
        (EntryKind::Link, "/a/b is a symbolic link, not a socket"),
        (
            EntryKind::Other,
            "/a/b is an entry of another kind, not a socket",
        ),
    ];
    for (kind, text) in kinds {
        let error = SocketModeError::NotASocket { path: path(), kind };
        assert_eq!(error.to_string(), text, "case 2: the text of {error:?}");
        expect_no_source(&error);
    }

    let error = SocketModeError::NoProc {
        path: path(),
        source: not_found(),
    };
    assert_eq!(
        error.to_string(),
        "cannot change the mode of the socket /a/b: /proc is not available"
    );
    expect_the_source(&error);

    let error = SocketModeError::NoVol {
        path: path(),
        source: not_found(),
    };
    assert_eq!(
        error.to_string(),
        "cannot change the mode of the socket /a/b: /.vol is not available for its volume"
    );
    expect_the_source(&error);

    let error = SocketModeError::Io {
        path: path(),
        source: not_found(),
    };
    assert_eq!(
        error.to_string(),
        "cannot change the mode of the socket /a/b"
    );
    expect_the_source(&error);
}
