//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.
//!
//! Nothing here sleeps or reads the time, sends a signal, connects to a socket or opens a
//! named pipe. The one process that a helper starts is the command `mkfifo`, which ends at
//! once (T8). No helper changes the working directory.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::os::unix::net::UnixListener;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{TryRecvError, channel};

use pero_acceptance::wait_for;
use pero_platform::{EntryKind, SocketModeError, set_socket_mode};
use tempfile::TempDir;

pub mod swap;

/// What one call of the function under test gives.
pub type Answer = Result<(), SocketModeError>;

/// The longest path of a temporary folder, in bytes (T3): the path of a socket is limited to
/// about 104 bytes on macOS and 108 on Linux, and the longest path of a bind in the cases is
/// the folder and 4 bytes.
pub const LONGEST_FOLDER: usize = 80;

/// The folder that `temp` takes when the temporary folder of the system has a long path.
const SHORT_PLACE: &str = "/tmp";

// ---------------------------------------------------------------------------------------------
// Paths
// ---------------------------------------------------------------------------------------------

/// `t` of the test cases: a new temporary folder with a short path (T3). It is
/// `tempfile::tempdir()`; when its path has more than 80 bytes, that folder is dropped and
/// `tempfile::tempdir_in("/tmp")` is taken; when that path has more than 80 bytes too, the
/// case fails with a message that names the length. The path is used as it is and is not made
/// canonical. The folder is removed when the value is dropped.
pub fn temp() -> TempDir {
    let first = match tempfile::tempdir() {
        Ok(folder) => folder,
        Err(error) => panic!("cannot create a temporary folder: {error}"),
    };
    let first_length = first.path().as_os_str().as_bytes().len();
    if first_length <= LONGEST_FOLDER {
        return first;
    }
    drop(first);

    let second = match tempfile::tempdir_in(SHORT_PLACE) {
        Ok(folder) => folder,
        Err(error) => panic!(
            "the path of the temporary folder of the system has {first_length} bytes, more than \
             {LONGEST_FOLDER}, and a temporary folder in {SHORT_PLACE} cannot be created: {error}"
        ),
    };
    let second_length = second.path().as_os_str().as_bytes().len();
    assert!(
        second_length <= LONGEST_FOLDER,
        "the path of a temporary folder has {first_length} bytes in the temporary folder of the \
         system and {second_length} bytes in {SHORT_PLACE}: both are more than {LONGEST_FOLDER} \
         bytes, and a socket cannot be bound below a path that long (T3)"
    );
    second
}

/// `t/<rest>` of the test cases: the path of the temporary folder, a `/` and `rest`, byte for
/// byte. Nothing is removed from the text and nothing is added: a `/` or a `/.` at the end and
/// a `..` in the middle reach the function under test as they are written.
pub fn at(t: &TempDir, rest: &str) -> PathBuf {
    let mut text: OsString = t.path().as_os_str().to_owned();
    text.push("/");
    text.push(rest);
    PathBuf::from(text)
}

/// “Equal to the path that was given”: the bytes of both, `as_os_str()`. Two values of `Path`
/// that differ only in a `/` at the end or in a `.` are equal for `==`, and E1 says byte for
/// byte.
pub fn same_path(left: &Path, right: &Path) -> bool {
    left.as_os_str().as_bytes() == right.as_os_str().as_bytes()
}

/// `rel(x)` of the test cases, for an absolute path `x`: `n` times `../`, followed by `x`
/// without its first `/`, where `n` is the number of the components of
/// `std::env::current_dir()` that are names. The working directory is read and never changed;
/// when it cannot be read, the case fails and says so. The system resolves the result to `x`:
/// the `..` lead from the working directory to `/`, and one more `..` at `/` stays there.
pub fn rel(case: u32, absolute: &Path) -> PathBuf {
    let here = match std::env::current_dir() {
        Ok(here) => here,
        Err(error) => panic!("case {case}: cannot read the working directory: {error}"),
    };
    let names = here
        .components()
        .filter(|component| matches!(component, Component::Normal(_)))
        .count();
    let Some(rest) = absolute.as_os_str().as_bytes().strip_prefix(b"/") else {
        panic!(
            "case {case}: {} is no absolute path, and rel is for an absolute path",
            absolute.display()
        );
    };
    let mut text = OsString::new();
    for _ in 0..names {
        text.push("../");
    }
    text.push(OsStr::from_bytes(rest));
    PathBuf::from(text)
}

// ---------------------------------------------------------------------------------------------
// Entries
// ---------------------------------------------------------------------------------------------

/// `mode(p)` of the test cases: the twelve permission bits of the entry itself, also of a
/// link, asked with `std::fs::symlink_metadata`.
pub fn mode_of(path: &Path) -> u32 {
    match try_mode_of(path) {
        Ok(mode) => mode,
        Err(error) => panic!("cannot ask for the mode of {}: {error}", path.display()),
    }
}

/// `mode(p)` for a case that may not fail yet: a case that holds a guard keeps this result,
/// drops the guard and only then looks at it (T7).
pub fn try_mode_of(path: &Path) -> io::Result<u32> {
    fs::symlink_metadata(path).map(|metadata| metadata.mode() & 0o7777)
}

/// `set(p, m)` of the test cases: sets the mode of an entry that is no link, reads it back
/// and fails when it is not the one that was set: then the volume does not keep modes, and no
/// case that rests on a mode may pass (T6).
pub fn set(path: &Path, mode: u32) {
    if let Err(error) = fs::set_permissions(path, fs::Permissions::from_mode(mode)) {
        panic!(
            "cannot set the mode of {} to {mode:04o}: {error}",
            path.display()
        );
    }
    let kept = mode_of(path);
    assert_eq!(
        kept,
        mode,
        "the mode of {} was set to {mode:04o} and reads back as {kept:04o}: the volume of the \
         temporary folder does not keep modes",
        path.display()
    );
}

/// `sock(p)` of the test cases: `UnixListener::bind(p)`, which must succeed. The case keeps
/// the listener until its end, unless it drops it by name.
pub fn sock(path: &Path) -> UnixListener {
    match UnixListener::bind(path) {
        Ok(listener) => listener,
        Err(error) => panic!(
            "cannot bind the Unix socket {}, which the case needs: {error}",
            path.display()
        ),
    }
}

/// `file(p, bytes, m)` of the test cases: creates the file with these bytes and then does
/// `set(p, m)`.
pub fn file(path: &Path, bytes: &[u8], mode: u32) {
    if let Err(error) = fs::write(path, bytes) {
        panic!("cannot write the file {}: {error}", path.display());
    }
    set(path, mode);
}

/// `folder(p)` of the test cases.
pub fn folder(path: &Path) {
    if let Err(error) = fs::create_dir(path) {
        panic!("cannot create the folder {}: {error}", path.display());
    }
}

/// `link(p, target)` of the test cases: a symbolic link at `path` that leads to `target`.
pub fn link(path: &Path, target: &Path) {
    if let Err(error) = std::os::unix::fs::symlink(target, path) {
        panic!(
            "cannot make the symbolic link {} to {}: {error}",
            path.display(),
            target.display()
        );
    }
}

/// `std::fs::hard_link(entry, p)`, which must succeed: a second name of `entry` at `path`.
pub fn hard(entry: &Path, path: &Path) {
    if let Err(error) = fs::hard_link(entry, path) {
        panic!(
            "cannot make the hard link {} of {}: {error}",
            path.display(),
            entry.display()
        );
    }
}

/// `pipe(p)` of the test cases: a named pipe, made with the command `mkfifo`. The acceptance
/// crate has no `unsafe`, so it cannot make one itself, and the specification names this way
/// (T8). `mkfifo` ends at once; `status` runs it to its end and collects it. Nothing opens the
/// pipe here, and no test does.
pub fn pipe(path: &Path) {
    let status = match Command::new("mkfifo")
        .arg(path)
        .stdin(Stdio::null())
        .status()
    {
        Ok(status) => status,
        Err(error) => panic!(
            "cannot run mkfifo, which the case needs for the named pipe {}: {error}",
            path.display()
        ),
    };
    assert!(
        status.success(),
        "mkfifo {} ended with {status}: the case cannot make its named pipe",
        path.display()
    );
}

/// What a link leads to, by its text: `std::fs::read_link`, which must succeed.
pub fn target_of(path: &Path) -> PathBuf {
    match fs::read_link(path) {
        Ok(target) => target,
        Err(error) => panic!("cannot read the link {}: {error}", path.display()),
    }
}

/// Gives a folder a mode back when it is dropped, also when the test fails in between, so
/// that the temporary folder can always be removed (T7).
pub struct ModeGuard {
    path: PathBuf,
    back: u32,
}

impl Drop for ModeGuard {
    fn drop(&mut self) {
        // No panic here: the guard may be dropped while a failed test unwinds.
        let _ = fs::set_permissions(&self.path, fs::Permissions::from_mode(self.back));
    }
}

/// “With the guard”: `set(path, mode)`, and the returned guard gives the folder the mode
/// `back` when it is dropped. A test keeps the result of the call under test, drops the guard
/// and only then checks the result.
pub fn set_until_dropped(path: &Path, mode: u32, back: u32) -> ModeGuard {
    let guard = ModeGuard {
        path: path.to_owned(),
        back,
    };
    set(path, mode);
    guard
}

// ---------------------------------------------------------------------------------------------
// The call
// ---------------------------------------------------------------------------------------------

/// `call(p, m)` of the test cases: `pero_platform::set_socket_mode(Path::new(p), m)`. The path
/// reaches the function with exactly the bytes that the case wrote.
pub fn call(path: &Path, mode: u32) -> Answer {
    set_socket_mode(path, mode)
}

/// `threaded(call)` of the test cases: the call runs on a new thread, which sends the result
/// through a channel, and the test polls the channel with `wait_for`, one `try_recv` a poll.
///
/// The thread is never joined: a function that opened a named pipe in a way that waits would
/// wait for a writer that never comes, and a join would wait with it. The watchdog of
/// `wait_for` then ends the test as a failure, and the waiting thread ends with the test
/// process. A channel that closes without a result fails the test at once.
pub fn threaded(what: &str, call: impl FnOnce() -> Answer + Send + 'static) -> Answer {
    let (sender, receiver) = channel::<Answer>();
    std::thread::spawn(move || {
        // The test may have ended by its watchdog: then nobody receives.
        let _ = sender.send(call());
    });
    wait_for(what, || match receiver.try_recv() {
        Ok(answer) => Some(answer),
        Err(TryRecvError::Empty) => None,
        Err(TryRecvError::Disconnected) => {
            panic!("{what}: the thread ended without a result: the call panicked")
        }
    })
}

// ---------------------------------------------------------------------------------------------
// Who runs the tests
// ---------------------------------------------------------------------------------------------

/// `me` of the test cases. “An ordinary user” is every `me` but 0.
pub fn me() -> u32 {
    pero_platform::current_uid()
}

/// `as_user_0(N, what)` of the test cases: when the tests run as the user id 0, one line goes
/// directly to `std::io::stderr()`, with `writeln!` and not with `eprintln!`, whose output
/// the test runner holds back for a passing test. Returns whether the line was written: the
/// case then asserts nothing about the answer that its row names for an ordinary user. For an
/// ordinary user nothing is written (T6, T12).
pub fn as_user_0(case: u32, what: &str) -> bool {
    if me() != 0 {
        return false;
    }
    let _ = writeln!(
        io::stderr(),
        "platform_mode: case {case}, run as the user id 0, did not check: {what}"
    );
    true
}

// ---------------------------------------------------------------------------------------------
// What a case expects
// ---------------------------------------------------------------------------------------------

/// `Ok` of the test cases: the result is `Ok(())`.
pub fn expect_ok(what: &str, answer: Answer) {
    if let Err(error) = answer {
        panic!("{what}: expected Ok(()), got the error {error:?}");
    }
}

/// `Mode(m)` of the test cases: the result is `Err(SocketModeError::Mode { path, mode })`
/// with the path that was given, byte for byte, and `mode == m`.
pub fn expect_mode(what: &str, answer: Answer, given: &Path, expected: u32) {
    match answer {
        Err(SocketModeError::Mode { path, mode }) => {
            assert_eq!(
                mode, expected,
                "{what}: the mode in the error is {mode:#o}, and {expected:#o} was given"
            );
            assert!(
                same_path(&path, given),
                "{what}: the path in the error is {path:?}, and {given:?} was given"
            );
        }
        other => panic!("{what}: expected Mode with the mode {expected:#o}, got {other:?}"),
    }
}

/// `File` of the test cases: the result is `Err(SocketModeError::RegularFile { path })` with
/// the path that was given, byte for byte.
pub fn expect_file(what: &str, answer: Answer, given: &Path) {
    match answer {
        Err(SocketModeError::RegularFile { path }) => assert!(
            same_path(&path, given),
            "{what}: the path in the error is {path:?}, and {given:?} was given"
        ),
        other => panic!("{what}: expected RegularFile, got {other:?}"),
    }
}

/// `Not(k)` of the test cases: the result is `Err(SocketModeError::NotASocket { path, kind })`
/// with the path that was given, byte for byte, and this kind.
pub fn expect_not(what: &str, answer: Answer, given: &Path, expected: EntryKind) {
    match answer {
        Err(SocketModeError::NotASocket { path, kind }) => {
            assert_eq!(kind, expected, "{what}: the kind of the entry");
            assert!(
                same_path(&path, given),
                "{what}: the path in the error is {path:?}, and {given:?} was given"
            );
        }
        other => panic!("{what}: expected NotASocket with the kind {expected:?}, got {other:?}"),
    }
}

/// The result is `Err(SocketModeError::Io { path, source })` with the path that was given,
/// byte for byte. The source is returned for the case to look at.
pub fn expect_io_source(what: &str, answer: Answer, given: &Path) -> io::Error {
    match answer {
        Err(SocketModeError::Io { path, source }) => {
            assert!(
                same_path(&path, given),
                "{what}: the path in the error is {path:?}, and {given:?} was given"
            );
            source
        }
        other => panic!("{what}: expected Io, got {other:?}"),
    }
}

/// `Io(kind)` of the test cases: the result is `Err(SocketModeError::Io { path, source })`
/// with the path that was given, byte for byte, and `source.kind() == kind`. The text of the
/// system is never compared. The source is returned for a case that looks at its number.
pub fn expect_io(what: &str, answer: Answer, given: &Path, expected: io::ErrorKind) -> io::Error {
    let source = expect_io_source(what, answer, given);
    assert_eq!(
        source.kind(),
        expected,
        "{what}: the kind of the source {source:?}"
    );
    source
}
