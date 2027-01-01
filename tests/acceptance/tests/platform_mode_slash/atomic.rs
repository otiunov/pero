//! Case 6 (specification, N1 to N3): `pero_platform::write_atomic` refuses a path that asks
//! for a folder before anything is made, and writes names with dots.
//!
//! (a) Six bases, each with the five tails: a regular file, a link to one, a folder, a link to
//! one, a link that leads nowhere and a name that is missing. Every call is `NoFileName` with
//! the path as it was given, and afterwards the temporary folder holds what it held before:
//! no temporary file was left, nothing was written or replaced, and the link is a link.
//!
//! (b) A file whose name begins or ends with dots and asks for no folder is written as any
//! other.
//!
//! Against a `write_atomic` without the rule this case fails on every machine, also where the
//! system refuses such a path itself: there the rename is refused, and the answer is `Rename`
//! and not `NoFileName` (specification, section 9).

use std::ffi::OsString;
use std::fs;
use std::path::Path;

use pero_platform::{AtomicWriteError, write_atomic};

use crate::support::{TAILS, at, file, folder, joined, link, same_bytes, temp};

/// The names in a folder, sorted.
fn names_in(what: &str, path: &Path) -> Vec<OsString> {
    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(error) => panic!("{what}: cannot list the folder {path:?}: {error}"),
    };
    let mut names = Vec::new();
    for entry in entries {
        match entry {
            Ok(entry) => names.push(entry.file_name()),
            Err(error) => panic!("{what}: cannot list the folder {path:?}: {error}"),
        }
    }
    names.sort();
    names
}

/// The bytes of a file.
fn bytes_of(what: &str, path: &Path) -> Vec<u8> {
    match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => panic!("{what}: cannot read the file {path:?}: {error}"),
    }
}

/// The case.
pub fn case() {
    let case = "platform_mode_slash: case 6";
    let t = temp(case);
    let t = t.path();
    file(case, &at(t, "f"), b"old");
    file(case, &at(t, "real"), b"behind");
    link(case, &at(t, "lf"), &at(t, "real"));
    folder(case, &at(t, "d"));
    link(case, &at(t, "ld"), &at(t, "d"));
    link(case, &at(t, "ln"), Path::new("nowhere"));

    // (a) 30 calls.
    for name in ["f", "lf", "d", "ld", "ln", "new"] {
        for tail in TAILS {
            let path = joined(&at(t, name), tail);
            let answer = write_atomic(&path, b"new");
            let what = format!("{case} (a): write_atomic(t/{name}{tail}, b\"new\")");
            let (error, named) = match &answer {
                Err(error @ AtomicWriteError::NoFileName { path }) => (error, path),
                _ => panic!("{what}: expected NoFileName, got {answer:?}"),
            };
            assert!(
                same_bytes(named, &path),
                "{what}: expected the path as it was given, {path:?}, got {answer:?}"
            );
            if name == "f" && tail == "/" {
                let printed = error.to_string();
                let expected = format!(
                    "cannot write to {}: the path has no file name",
                    path.display()
                );
                assert!(
                    printed == expected,
                    "{what}: the error must print {expected:?}, and it prints {printed:?}"
                );
            }
        }
    }

    let what = format!("{case} (a), after the 30 calls");
    let names = names_in(&what, t);
    let expected: Vec<OsString> = ["d", "f", "ld", "lf", "ln", "real"]
        .into_iter()
        .map(OsString::from)
        .collect();
    assert!(
        names == expected,
        "{what}: the names in t must be exactly {expected:?}, and they are {names:?}"
    );
    let inside = names_in(&what, &at(t, "d"));
    assert!(
        inside.is_empty(),
        "{what}: the folder t/d must be empty, and it holds {inside:?}"
    );
    let f = bytes_of(&what, &at(t, "f"));
    assert!(
        f == b"old",
        "{what}: the file t/f must hold the bytes of old, and it holds {f:?}"
    );
    let real = bytes_of(&what, &at(t, "real"));
    assert!(
        real == b"behind",
        "{what}: the file t/real must hold the bytes of behind, and it holds {real:?}"
    );
    let lf = fs::symlink_metadata(at(t, "lf"));
    match &lf {
        Ok(about) if about.file_type().is_symlink() => {}
        _ => panic!("{what}: t/lf must be a symbolic link, got {lf:?}"),
    }

    // (b) 5 calls.
    for name in ["...", "a.", ".b", "..c", "d.."] {
        let path = joined(&at(t, "d/"), name);
        let answer = write_atomic(&path, b"x");
        let what = format!("{case} (b): write_atomic(t/d/{name}, b\"x\")");
        assert!(answer.is_ok(), "{what}: expected Ok(()), got {answer:?}");
        let written = bytes_of(&what, &path);
        assert!(
            written == b"x",
            "{what}: the file must hold the byte of x, and it holds {written:?}"
        );
    }
}
