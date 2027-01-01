//! Helpers shared by the modules of the target: the conventions of `test-cases.md`.
//!
//! Nothing here starts a process or a thread, sleeps, reads the time, connects to a socket or
//! changes the current folder.

use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};

use pero_platform::{EntryKind, SocketModeError};
use tempfile::TempDir;

/// The rounds of a staging in the cases 1 and 5, on both systems (Q8). Nothing changes it.
pub const ROUNDS: u64 = 200;

/// The four bytes of a file “with `body`”.
pub const BODY: &[u8] = b"body";

/// “The text of G8”: the text of the source that the function makes itself.
pub const NOT_A_FOLDER: &str = "the path asks for a folder and the entry is not a folder";

/// The five tails.
pub const TAILS: [&str; 5] = ["/", "//", "/.", "/./", "/.."];

/// The mode that `sock` gives a socket file.
pub const MODE_OF_A_SOCKET: u32 = 0o755;

/// The longest path of a temporary folder, in bytes (Q2): the path of a socket is limited to
/// about 104 bytes on macOS and 108 on Linux, and the longest path of a bind in the cases is
/// the folder and 7 bytes, `/x/dd/s`.
pub const LONGEST_FOLDER: usize = 80;

/// The folder that `temp` takes when the temporary folder of the system has a long path.
const SHORT_PLACE: &str = "/tmp";

/// What one call of `pero_platform::set_socket_mode` gives.
pub type Answer = Result<(), SocketModeError>;

// ---------------------------------------------------------------------------------------------
// Paths
// ---------------------------------------------------------------------------------------------

/// `t` of the test cases: a new temporary folder with a short path (Q2). It is
/// `tempfile::tempdir()`; when its path has more than 80 bytes, that folder is dropped and
/// `tempfile::tempdir_in("/tmp")` is taken; when that path has more than 80 bytes too, the
/// case fails with a message that names the length. The path is used as it is and is not made
/// canonical. The folder is removed when the value is dropped.
pub fn temp(what: &str) -> TempDir {
    let first = match tempfile::tempdir() {
        Ok(folder) => folder,
        Err(error) => panic!("{what}: cannot create a temporary folder: {error}"),
    };
    let first_length = first.path().as_os_str().as_bytes().len();
    if first_length <= LONGEST_FOLDER {
        return first;
    }
    drop(first);

    let second = match tempfile::tempdir_in(SHORT_PLACE) {
        Ok(folder) => folder,
        Err(error) => panic!(
            "{what}: the path of the temporary folder of the system has {first_length} bytes, \
             more than {LONGEST_FOLDER}, and a temporary folder in {SHORT_PLACE} cannot be \
             created: {error}"
        ),
    };
    let second_length = second.path().as_os_str().as_bytes().len();
    assert!(
        second_length <= LONGEST_FOLDER,
        "{what}: the path of a temporary folder has {first_length} bytes in the temporary \
         folder of the system and {second_length} bytes in {SHORT_PLACE}: both are more than \
         {LONGEST_FOLDER} bytes, and a socket cannot be bound below a path that long (Q2)"
    );
    second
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

/// `mode(p)` of the test cases: the twelve permission bits of the entry itself, asked with
/// `std::fs::symlink_metadata`.
pub fn mode_of(what: &str, path: &Path) -> u32 {
    match fs::symlink_metadata(path) {
        Ok(about) => about.mode() & 0o7777,
        Err(error) => panic!("{what}: cannot ask for the mode of {path:?}: {error}"),
    }
}

/// Sets the mode of an entry that is no link, and asks nothing about it.
pub fn set_mode(what: &str, path: &Path, mode: u32) {
    if let Err(error) = fs::set_permissions(path, fs::Permissions::from_mode(mode)) {
        panic!("{what}: cannot set the mode of {path:?} to {mode:04o}: {error}");
    }
}

/// Sets the mode of an entry, reads it back and fails when it is not the one that was set:
/// then the volume of the temporary folder does not keep modes, and no case that rests on a
/// mode may pass (Q5).
pub fn set_mode_and_read_it_back(what: &str, path: &Path, mode: u32) {
    set_mode(what, path, mode);
    let kept = mode_of(what, path);
    assert!(
        kept == mode,
        "{what}: the mode of {path:?} was set to {mode:04o} and reads back as {kept:04o}: the \
         volume of the temporary folder does not keep modes"
    );
}

/// `sock(p)` of the test cases: `std::os::unix::net::UnixListener::bind(p)`, the listener
/// dropped at once, which leaves the socket file; then the mode of `p` is set to `0o755` and
/// read back. Nothing ever connects to the socket.
pub fn sock(what: &str, path: &Path) {
    match UnixListener::bind(path) {
        Ok(listener) => drop(listener),
        Err(error) => {
            panic!("{what}: cannot bind the Unix socket {path:?}, which the case needs: {error}")
        }
    }
    set_mode_and_read_it_back(what, path, MODE_OF_A_SOCKET);
}

/// A regular file with these bytes.
pub fn file(what: &str, path: &Path, bytes: &[u8]) {
    if let Err(error) = fs::write(path, bytes) {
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
/// absolute path of `x`, as the temporary folder is named.
pub fn link(what: &str, path: &Path, text: &Path) {
    if let Err(error) = std::os::unix::fs::symlink(text, path) {
        panic!("{what}: cannot make the symbolic link {path:?} with the text {text:?}: {error}");
    }
}

// ---------------------------------------------------------------------------------------------
// What a case expects of `set_socket_mode`
// ---------------------------------------------------------------------------------------------

/// Who refused a path that asks for a folder (Q4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusedBy {
    /// The source has a number of the system: an error of the system.
    TheSystem,
    /// The source has no number: the error of G8, which the function makes.
    TheFunction,
}

/// Fails when the entry does not have this mode after a call, with the mode and the answer of
/// the call: `the socket has the mode <mode> after <answer>` (Q10).
pub fn expect_the_mode_after(what: &str, entry: &str, path: &Path, mode: u32, answer: &Answer) {
    let has = mode_of(what, path);
    assert!(
        has == mode,
        "{what}: {entry} has the mode {has:04o} after {answer:?}, and it had the mode {mode:04o} \
         before the call"
    );
}

/// “`Io(NotADirectory)` for `p`”: the answer is `Err(SocketModeError::Io { path, source })`,
/// the bytes of `path` are those of the path that was given, `source.kind()` is
/// `NotADirectory`, and, when the source has no number of the system, its text is exactly the
/// text of G8. The text of the system and the value of its number are never compared (Q4).
pub fn expect_not_a_directory(what: &str, answer: &Answer, given: &Path) -> RefusedBy {
    let (path, source) = match answer {
        Err(SocketModeError::Io { path, source }) => (path, source),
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

/// “`Io(NotFound)` for `p`”: the answer is `Err(SocketModeError::Io { path, source })` with
/// the bytes of the path that was given and `source.kind()` `NotFound`. Nothing is asked of
/// the text or of a number (Q4).
pub fn expect_not_found(what: &str, answer: &Answer, given: &Path) {
    let (path, source) = match answer {
        Err(SocketModeError::Io { path, source }) => (path, source),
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

/// “`Folder` for `p`” and “`Link` for `p`”: the answer is
/// `Err(SocketModeError::NotASocket { path, kind })` with the bytes of the path that was given
/// and this kind.
pub fn expect_not_a_socket(what: &str, answer: &Answer, given: &Path, expected: EntryKind) {
    let (path, kind) = match answer {
        Err(SocketModeError::NotASocket { path, kind }) => (path, *kind),
        _ => panic!("{what}: expected NotASocket with the kind {expected:?}, got {answer:?}"),
    };
    assert!(
        kind == expected,
        "{what}: expected NotASocket with the kind {expected:?}, got {answer:?}"
    );
    assert!(
        same_bytes(path, given),
        "{what}: expected the path as it was given, {given:?}, got {answer:?}"
    );
}

/// “`Mode(m)` for `p`”: the answer is `Err(SocketModeError::Mode { path, mode })` with the
/// bytes of the path that was given and the mode that was given.
pub fn expect_mode(what: &str, answer: &Answer, given: &Path, expected: u32) {
    let (path, mode) = match answer {
        Err(SocketModeError::Mode { path, mode }) => (path, *mode),
        _ => panic!("{what}: expected Mode with the mode {expected:#o}, got {answer:?}"),
    };
    assert!(
        mode == expected,
        "{what}: expected Mode with the mode {expected:#o}, got {answer:?}"
    );
    assert!(
        same_bytes(path, given),
        "{what}: expected the path as it was given, {given:?}, got {answer:?}"
    );
}

/// The answer is `Ok(())`.
pub fn expect_ok(what: &str, answer: &Answer) {
    assert!(answer.is_ok(), "{what}: expected Ok(()), got {answer:?}");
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
