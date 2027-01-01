//! Helpers shared by the modules of the target: the conventions of `test-cases.md`.
//!
//! Nothing here starts a process or a thread, sleeps, reads the time or reads the environment.

use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use pero_platform::{EntryKind, LastLink, OpenError, OpenedFile};
use tempfile::TempDir;

/// The rounds of a staging in the cases 1 and 6, on both systems (Q8). Nothing changes it.
pub const ROUNDS: u64 = 200;

/// The four bytes of a file “with `body`”.
pub const BODY: &[u8] = b"body";

/// “The text of F5”: the text of the source that the function makes itself.
pub const NOT_A_FOLDER: &str = "the path asks for a folder and the entry is not a folder";

/// The five tails.
pub const TAILS: [&str; 5] = ["/", "//", "/.", "/./", "/.."];

/// “Both modes”: one call with `F` and one with `R`, with the letter of each.
pub const BOTH_MODES: [(&str, LastLink); 2] = [("F", LastLink::Follow), ("R", LastLink::Refuse)];

/// What one call of the function under test gives.
pub type Answer = Result<OpenedFile, OpenError>;

// ---------------------------------------------------------------------------------------------
// Paths
// ---------------------------------------------------------------------------------------------

/// `t` of the test cases: a new `tempfile::tempdir()`. Its path is used as it is and is not
/// made canonical. The folder is removed when the value is dropped.
pub fn temp(what: &str) -> TempDir {
    match tempfile::tempdir() {
        Ok(folder) => folder,
        Err(error) => panic!("{what}: cannot create a temporary folder: {error}"),
    }
}

/// The bytes of `base` and then the bytes of `more`, joined as bytes (Q3). Nothing is removed
/// from the text and nothing is added: a `/` or a `.` at the end reaches the function under
/// test as the case writes it.
pub fn joined(base: &Path, more: &str) -> PathBuf {
    let mut text: OsString = base.as_os_str().to_owned();
    text.push(more);
    PathBuf::from(text)
}

/// `t/<rest>` of the test cases: the path of the temporary folder, a `/` and `rest`.
pub fn at(t: &Path, rest: &str) -> PathBuf {
    joined(&joined(t, "/"), rest)
}

/// “The bytes of `path` are the bytes of `p`”. Two values of `Path` that differ only in a `/`
/// at the end or in a `.` are equal for `==`, so `==` is never used for a path (Q3).
pub fn same_bytes(left: &Path, right: &Path) -> bool {
    left.as_os_str().as_bytes() == right.as_os_str().as_bytes()
}

// ---------------------------------------------------------------------------------------------
// Entries
// ---------------------------------------------------------------------------------------------

/// A file “with `body`”.
pub fn file(what: &str, path: &Path) {
    if let Err(error) = fs::write(path, BODY) {
        panic!("{what}: cannot write the file {path:?}: {error}");
    }
}

/// A folder.
pub fn folder(what: &str, path: &Path) {
    if let Err(error) = fs::create_dir(path) {
        panic!("{what}: cannot create the folder {path:?}: {error}");
    }
}

/// A symbolic link at `path` with exactly the text `text`. A link “to `x`” is given the
/// absolute path of `x`, as `tempfile::tempdir()` names the folder.
pub fn link(what: &str, path: &Path, text: &Path) {
    if let Err(error) = std::os::unix::fs::symlink(text, path) {
        panic!("{what}: cannot make the symbolic link {path:?} with the text {text:?}: {error}");
    }
}

/// Sets the mode of an entry and asks nothing about it.
pub fn set_mode(what: &str, path: &Path, mode: u32) {
    if let Err(error) = fs::set_permissions(path, fs::Permissions::from_mode(mode)) {
        panic!("{what}: cannot set the mode of {path:?} to {mode:04o}: {error}");
    }
}

/// The twelve permission bits of what the path names.
pub fn mode_of(what: &str, path: &Path) -> u32 {
    match fs::metadata(path) {
        Ok(about) => about.permissions().mode() & 0o7777,
        Err(error) => panic!("{what}: cannot ask for the mode of {path:?}: {error}"),
    }
}

/// Sets the mode of an entry, reads it back and fails when it is not the one that was set:
/// then the volume of the temporary folder does not keep modes (Q5).
pub fn set_mode_and_read_it_back(what: &str, path: &Path, mode: u32) {
    set_mode(what, path, mode);
    let kept = mode_of(what, path);
    assert!(
        kept == mode,
        "{what}: the mode of {path:?} was set to {mode:04o} and reads back as {kept:04o}: the \
         volume of the temporary folder does not keep modes"
    );
}

// ---------------------------------------------------------------------------------------------
// What a case expects
// ---------------------------------------------------------------------------------------------

/// Who refused a path that asks for a folder (Q4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusedBy {
    /// The source has a number of the system: an error of the system.
    TheSystem,
    /// The source has no number: the error of F5, which the function makes.
    TheFunction,
}

/// “`Io(NotADirectory)` for `p`”: the answer is `Err(OpenError::Io { path, source })`, the
/// bytes of `path` are those of the path that was given, `source.kind()` is `NotADirectory`,
/// and, when the source has no number of the system, its text is exactly the text of F5. The
/// text of the system and the value of its number are never compared (Q4).
pub fn expect_not_a_directory(what: &str, answer: Answer, given: &Path) -> RefusedBy {
    let (path, source) = match &answer {
        Err(OpenError::Io { path, source }) => (path, source),
        _ => panic!("{what}: expected Io with the kind NotADirectory, got {answer:?}"),
    };
    assert!(
        source.kind() == io::ErrorKind::NotADirectory,
        "{what}: expected Io with the kind NotADirectory, got {answer:?}"
    );
    assert!(
        same_bytes(path, given),
        "{what}: expected the path as it was given, {given:?}, got {answer:?}"
    );
    if source.raw_os_error().is_some() {
        return RefusedBy::TheSystem;
    }
    let text = source.to_string();
    assert!(
        text == NOT_A_FOLDER,
        "{what}: the source has no number of the system, so it is the error that the function \
         makes, and its text must be exactly {NOT_A_FOLDER:?}; it is {text:?}, got {answer:?}"
    );
    RefusedBy::TheFunction
}

/// “`Folder` for `p`”: the answer is `Err(OpenError::NotRegular { path, kind })`, the bytes of
/// `path` are those of the path that was given, and `kind` is `EntryKind::Folder`.
pub fn expect_folder(what: &str, answer: Answer, given: &Path) {
    expect_not_regular(what, answer, given, EntryKind::Folder);
}

/// The answer is `Err(OpenError::NotRegular { path, kind })` with the bytes of the path that
/// was given and this kind.
pub fn expect_not_regular(what: &str, answer: Answer, given: &Path, expected: EntryKind) {
    let (path, kind) = match &answer {
        Err(OpenError::NotRegular { path, kind }) => (path, *kind),
        _ => panic!("{what}: expected NotRegular with the kind {expected:?}, got {answer:?}"),
    };
    assert!(
        kind == expected,
        "{what}: expected NotRegular with the kind {expected:?}, got {answer:?}"
    );
    assert!(
        same_bytes(path, given),
        "{what}: expected the path as it was given, {given:?}, got {answer:?}"
    );
}

/// The answer is `Err(OpenError::Io { path, source })` with the bytes of the path that was
/// given and `source.kind()` `NotFound`. Nothing else of the source is compared (Q4).
pub fn expect_not_found(what: &str, answer: Answer, given: &Path) {
    let (path, source) = match &answer {
        Err(OpenError::Io { path, source }) => (path, source),
        _ => panic!("{what}: expected Io with the kind NotFound, got {answer:?}"),
    };
    assert!(
        source.kind() == io::ErrorKind::NotFound,
        "{what}: expected Io with the kind NotFound, got {answer:?}"
    );
    assert!(
        same_bytes(path, given),
        "{what}: expected the path as it was given, {given:?}, got {answer:?}"
    );
}

/// The answer is `Ok`, and `size()` of the opened file is 4.
pub fn expect_a_file_of_four_bytes(what: &str, answer: Answer) {
    match &answer {
        Ok(opened) if opened.size() == 4 => {}
        _ => panic!("{what}: expected Ok with the size 4, got {answer:?}"),
    }
}

// ---------------------------------------------------------------------------------------------
// The lines
// ---------------------------------------------------------------------------------------------

/// Writes one line of Q11 directly to `std::io::stderr()`, which the test runner does not hold
/// back for a passing test as it does with `eprintln!`. The line is one write, so that no
/// other output lands inside it.
pub fn write_the_line(line: &str) {
    let mut whole = String::with_capacity(line.len() + 1);
    whole.push_str(line);
    whole.push('\n');
    let _ = io::stderr().write_all(whole.as_bytes());
}
