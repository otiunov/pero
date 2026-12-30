//! Cases 1 and 2: the interface (specification, section 4, and E3). Nothing is opened.

use std::error::Error;
use std::fmt::{Debug, Display};
use std::io;
use std::path::{Path, PathBuf};

use pero_platform::{EntryKind, LastLink, OpenError, OpenedFile, open_regular};

use crate::support::KINDS;

/// The bounds that section 4 names, each through a generic function.
fn copy_eq_debug<T: Copy + Eq + Debug>() {}
fn copy_eq_debug_display<T: Copy + Eq + Debug + Display>() {}
fn debug_send<T: Debug + Send>() {}
fn an_error_that_crosses_threads<T: Error + Send + Sync + 'static>() {}

/// Case 1: the five names are reached from the crate root, the function and the four methods
/// have the signatures of section 4, and the types have their bounds. Most of the case is
/// that this compiles.
#[test]
fn case_01_the_interface_is_reached_from_the_crate_root_with_its_signatures_and_bounds() {
    let function: fn(&Path, LastLink) -> Result<OpenedFile, OpenError> = open_regular;
    let mode: fn(&OpenedFile) -> u32 = OpenedFile::mode;
    let owner: fn(&OpenedFile) -> u32 = OpenedFile::owner;
    let size: fn(&OpenedFile) -> u64 = OpenedFile::size;
    let into_file: fn(OpenedFile) -> std::fs::File = OpenedFile::into_file;
    // Nothing is called here: the calls are in the other modules.
    let _ = (function, mode, owner, size, into_file);

    copy_eq_debug::<LastLink>();
    copy_eq_debug_display::<EntryKind>();
    debug_send::<OpenedFile>();
    an_error_that_crosses_threads::<OpenError>();

    assert_ne!(LastLink::Follow, LastLink::Refuse);
    let kinds = [
        EntryKind::Folder,
        EntryKind::NamedPipe,
        EntryKind::Socket,
        EntryKind::Device,
        EntryKind::Link,
        EntryKind::Other,
    ];
    for (index, left) in kinds.iter().enumerate() {
        for right in &kinds[index + 1..] {
            assert_ne!(left, right, "two values of EntryKind are equal");
        }
    }
}

/// Case 2: the texts of the six kinds and of the two errors, with the path `/a/b`. `Io` has
/// its source as the next link of the chain, and `NotRegular` has none.
#[test]
fn case_02_the_texts_of_the_kinds_and_of_the_two_errors() {
    for (kind, text) in KINDS {
        assert_eq!(kind.to_string(), text, "the text of {kind:?}");
    }

    let error = OpenError::Io {
        path: PathBuf::from("/a/b"),
        source: io::Error::from(io::ErrorKind::NotFound),
    };
    assert_eq!(error.to_string(), "cannot open /a/b for reading");
    let source: &(dyn Error + 'static) = match error.source() {
        Some(source) => source,
        None => panic!("{error:?} has no source, expected the error of the system"),
    };
    match source.downcast_ref::<io::Error>() {
        Some(source) => assert_eq!(
            source.kind(),
            io::ErrorKind::NotFound,
            "the kind of the source of {error:?}"
        ),
        None => panic!("the source of {error:?} is no std::io::Error: {source:?}"),
    }

    for (kind, text) in KINDS {
        let error = OpenError::NotRegular {
            path: PathBuf::from("/a/b"),
            kind,
        };
        assert_eq!(
            error.to_string(),
            format!("/a/b is {text}, not a regular file"),
            "the text of {error:?}"
        );
        if let Some(source) = error.source() {
            panic!("{error:?} has the source {source:?}, expected none");
        }
    }
}
