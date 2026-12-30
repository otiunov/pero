//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.
//!
//! Nothing here opens a named pipe or writes to one, sends a signal, sleeps or reads the time.
//! The one process that a helper starts is the command `mkfifo`, which ends at once (T2).

use std::ffi::OsString;
use std::fs;
use std::io::{self, Read, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{TryRecvError, channel};

use pero_acceptance::wait_for;
use pero_platform::{EntryKind, LastLink, OpenError, OpenedFile, open_regular};
use tempfile::TempDir;

pub mod swap;

/// `F` of the test cases.
pub const F: LastLink = LastLink::Follow;
/// `R` of the test cases.
pub const R: LastLink = LastLink::Refuse;

/// What one call of the function under test gives.
pub type Answer = Result<OpenedFile, OpenError>;

/// The six kinds with the texts of section 4 of the specification.
pub const KINDS: [(EntryKind, &str); 6] = [
    (EntryKind::Folder, "a folder"),
    (EntryKind::NamedPipe, "a named pipe"),
    (EntryKind::Socket, "a socket"),
    (EntryKind::Device, "a device"),
    (EntryKind::Link, "a symbolic link"),
    (EntryKind::Other, "an entry of another kind"),
];

// ---------------------------------------------------------------------------------------------
// Paths
// ---------------------------------------------------------------------------------------------

/// `t` of the test cases: a new `tempfile::tempdir()`. Its path is used as it is and is not
/// made canonical. The folder is removed when the value is dropped.
pub fn temp() -> TempDir {
    match tempfile::tempdir() {
        Ok(folder) => folder,
        Err(error) => panic!("cannot create a temporary folder: {error}"),
    }
}

/// `t/<rest>` of the test cases: the path of the temporary folder, a `/` and `rest`, byte for
/// byte. Nothing is removed from the text and nothing is added: a `/` or a `/.` at the end, a
/// `..` in the middle and a NUL byte reach the function under test as they are written.
pub fn at(t: &TempDir, rest: &str) -> PathBuf {
    let mut text: OsString = t.path().as_os_str().to_owned();
    text.push("/");
    text.push(rest);
    PathBuf::from(text)
}

/// “Equal to the path that was given”: the bytes of both, `as_os_str()`. Two values of `Path`
/// that differ only in a `/` at the end or in a `.` are equal for `==`, and E1 says unchanged.
pub fn same_path(left: &Path, right: &Path) -> bool {
    left.as_os_str().as_bytes() == right.as_os_str().as_bytes()
}

// ---------------------------------------------------------------------------------------------
// Entries
// ---------------------------------------------------------------------------------------------

/// The twelve permission bits of what the path names, asked with `std::fs::metadata`.
pub fn mode_of(path: &Path) -> u32 {
    match fs::metadata(path) {
        Ok(metadata) => metadata.permissions().mode() & 0o7777,
        Err(error) => panic!("cannot ask for the mode of {}: {error}", path.display()),
    }
}

/// Sets the mode of an entry, reads it back and fails when it is not the one that was set:
/// then the volume does not keep modes, and no case that rests on a mode may pass (T5).
pub fn set_mode(path: &Path, mode: u32) {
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

/// `file(p, bytes, m)` of the test cases: creates the file with these bytes, sets its mode and
/// reads the mode back.
pub fn file(path: &Path, bytes: &[u8], mode: u32) {
    if let Err(error) = fs::write(path, bytes) {
        panic!("cannot write the file {}: {error}", path.display());
    }
    set_mode(path, mode);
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

/// `pipe(p)` of the test cases: a named pipe, made with the command `mkfifo`. The acceptance
/// crate has no `unsafe`, so it cannot make one itself, and the specification names this way
/// (T2). `mkfifo` ends at once; `status` runs it to its end and collects it. Nothing opens the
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

/// Gives an entry its mode back when it is dropped, also when the test fails in between, so
/// that the temporary folder can always be removed (T6).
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

/// “With the guard”: sets the mode of an entry, and reads it back, until the returned guard is
/// dropped, which gives the entry the mode that it had before. A test keeps the result of the
/// call under test, drops the guard and only then checks the result.
pub fn mode_until_dropped(path: &Path, mode: u32) -> ModeGuard {
    let guard = ModeGuard {
        path: path.to_owned(),
        back: mode_of(path),
    };
    set_mode(path, mode);
    guard
}

// ---------------------------------------------------------------------------------------------
// The call
// ---------------------------------------------------------------------------------------------

/// `open(p, l)` of the test cases.
pub fn open(path: &Path, last_link: LastLink) -> Answer {
    open_regular(path, last_link)
}

/// `threaded(call)` of the test cases: the call runs on a new thread, which sends the result
/// through a channel, and the test polls the channel with `wait_for`, one `try_recv` a poll.
///
/// The thread is never joined: a function that waited in the open of a named pipe would wait
/// for a writer that never comes, and a join would wait with it. The watchdog of `wait_for`
/// then ends the test as a failure, and the waiting thread ends with the test process. A
/// channel that closes without a result fails the test at once.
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

/// `me` of the test cases.
pub fn me() -> u32 {
    pero_platform::current_uid()
}

/// `as_user_0(N, what)` of the test cases: when the tests run as the user id 0, one line goes
/// directly to `std::io::stderr()`, which the test runner does not hold back for a passing
/// test as it does with `eprintln!`. The case then goes on and checks what its row names for
/// that user. For an ordinary user nothing is written (T5).
pub fn as_user_0(case: u32, what: &str) {
    if me() == 0 {
        let _ = writeln!(
            io::stderr(),
            "platform_open: case {case}, run as the user id 0, did not check: {what}"
        );
    }
}

// ---------------------------------------------------------------------------------------------
// What a case expects
// ---------------------------------------------------------------------------------------------

/// `Ok(m, o, s)` of the test cases: the answer is `Ok(x)` with this mode, owner and size. The
/// opened file is returned for the reads of the case.
pub fn expect_ok(what: &str, answer: Answer, mode: u32, owner: u32, size: u64) -> OpenedFile {
    let opened = match answer {
        Ok(opened) => opened,
        Err(error) => {
            panic!("{what}: expected Ok({mode:04o}, {owner}, {size}), got the error {error:?}")
        }
    };
    assert_eq!(
        (opened.mode(), opened.owner(), opened.size()),
        (mode, owner, size),
        "{what}: the mode, the owner and the size, expected ({mode:04o}, {owner}, {size}), got \
         ({:04o}, {}, {})",
        opened.mode(),
        opened.owner(),
        opened.size()
    );
    opened
}

/// The answer is `Ok`, whatever its values; they are checked by the case afterwards.
pub fn expect_opened(what: &str, answer: Answer) -> OpenedFile {
    match answer {
        Ok(opened) => opened,
        Err(error) => panic!("{what}: expected Ok, got the error {error:?}"),
    }
}

/// `bytes(x)` of the test cases: everything that `read_to_end` reads from `x.into_file()`.
pub fn bytes(what: &str, opened: OpenedFile) -> Vec<u8> {
    let mut read = Vec::new();
    if let Err(error) = opened.into_file().read_to_end(&mut read) {
        panic!("{what}: cannot read the opened file: {error}");
    }
    read
}

/// `NotRegular(k)` of the test cases: the answer is `Err(OpenError::NotRegular { path, kind })`
/// with the path that was given, byte for byte, and this kind.
pub fn expect_not_regular(what: &str, answer: Answer, given: &Path, expected: EntryKind) {
    match answer {
        Err(OpenError::NotRegular { path, kind }) => {
            assert_eq!(kind, expected, "{what}: the kind of the entry");
            assert!(
                same_path(&path, given),
                "{what}: the path in the error is {path:?}, and {given:?} was given"
            );
        }
        other => panic!("{what}: expected NotRegular with the kind {expected:?}, got {other:?}"),
    }
}

/// `Io(kind)` of the test cases: the answer is `Err(OpenError::Io { path, source })` with the
/// path that was given, byte for byte, and a source of this kind. The text of the system is
/// never compared (T7). The source is returned for a case that looks at its number.
pub fn expect_io(what: &str, answer: Answer, given: &Path, expected: io::ErrorKind) -> io::Error {
    match answer {
        Err(OpenError::Io { path, source }) => {
            assert_eq!(
                source.kind(),
                expected,
                "{what}: the kind of the source {source:?}"
            );
            assert!(
                same_path(&path, given),
                "{what}: the path in the error is {path:?}, and {given:?} was given"
            );
            source
        }
        other => panic!("{what}: expected Io with the kind {expected:?}, got {other:?}"),
    }
}

/// The start of the cases 18 and 43: `link(a, b)` and `link(b, a)`, a circle. The test asks
/// `std::fs::metadata(a)`, which must fail, and the number of that error is returned: it is
/// the number that the system gives for a link in a circle, and no test writes it down, since
/// it differs between the systems.
pub fn number_of_a_circle(case: u32, a: &Path, b: &Path) -> i32 {
    link(a, b);
    link(b, a);
    let error = match fs::metadata(a) {
        Err(error) => error,
        Ok(_) => panic!(
            "case {case}: std::fs::metadata({}) succeeded for a link in a circle",
            a.display()
        ),
    };
    match error.raw_os_error() {
        Some(number) => number,
        None => panic!(
            "case {case}: the error of std::fs::metadata for a link in a circle has no number \
             of the system: {error:?}"
        ),
    }
}
