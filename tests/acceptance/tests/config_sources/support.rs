//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.
//!
//! Test targets share no code, so nothing here comes from the helpers of another target.

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::io::{ErrorKind, Write};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, TryRecvError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use pero_acceptance::wait_for;
use pero_config::{
    ScanEntryError, ScanError, SpaceScan, WorkdirError, WorkflowFile, WorkflowFileError,
    resolve_workdir, scan_space,
};
use tempfile::TempDir;

/// The answer of `scan_space`.
pub type Scanned = Result<SpaceScan, ScanError>;

/// The answer of `resolve_workdir`.
pub type Looked = Result<String, WorkdirError>;

/// The answer of `WorkflowFile::read`.
pub type Bytes = Result<Vec<u8>, WorkflowFileError>;

// ---------------------------------------------------------------------------------------------
// The case folder
// ---------------------------------------------------------------------------------------------

/// The case folder of the test cases: a new temporary folder, removed when the value is
/// dropped. Its path `t` is used as a text, as `tempfile` gives it, and is never made
/// canonical: on macOS it leads through a link, and the results keep that text (C3).
pub struct Case {
    t: String,
    _folder: TempDir,
}

impl Case {
    /// A bare case folder: nothing is in it.
    pub fn bare() -> Case {
        let folder = match tempfile::tempdir() {
            Ok(folder) => folder,
            Err(error) => panic!("cannot create a temporary folder: {error}"),
        };
        let t = match folder.path().to_str() {
            Some(t) => t.to_owned(),
            None => panic!(
                "the temporary folder {} is not valid UTF-8",
                folder.path().display()
            ),
        };
        assert!(
            t.starts_with('/') && !t.ends_with('/') && !t.chars().any(char::is_control),
            "the temporary folder {t:?} is no absolute path without a control character and \
             without a / at its end, which the expected texts of the tests rely on"
        );
        Case { t, _folder: folder }
    }

    /// A case folder: a bare one with the empty folder `S`.
    pub fn with_space() -> Case {
        let case = Case::bare();
        dir(&case.space());
        case
    }

    /// `<t>`.
    pub fn t(&self) -> &str {
        &self.t
    }

    /// `<t>/<rest>`.
    pub fn at(&self, rest: &str) -> String {
        format!("{}/{rest}", self.t)
    }

    /// `S`: the text `<t>/space`.
    pub fn space(&self) -> String {
        self.at("space")
    }

    /// `S/<rest>`.
    pub fn s(&self, rest: &str) -> String {
        format!("{}/space/{rest}", self.t)
    }

    /// `scan()` of the test cases: `scan_space(S)`, which must have returned `Ok`.
    pub fn scan(&self, what: &str) -> SpaceScan {
        scanned(what, scan_space(&self.space()))
    }

    /// `OWN`: `<t>/own`.
    pub fn own(&self) -> String {
        self.at("own")
    }

    /// `MAIN`: `<t>/main`.
    pub fn main(&self) -> String {
        self.at("main")
    }

    /// `SRC`: `<t>/src`.
    pub fn src(&self) -> String {
        self.at("src")
    }

    /// `APPS`: the list of `OWN` and `MAIN`, in this order.
    pub fn apps(&self) -> Vec<String> {
        vec![self.own(), self.main()]
    }

    /// `look(w)` of the test cases: `resolve_workdir(Some(w), &APPS, Some(SRC))`.
    pub fn look(&self, workdir: &str) -> Looked {
        resolve_workdir(Some(workdir), &self.apps(), Some(&self.src()))
    }

    /// `look(none)` of the test cases: `resolve_workdir(None, &APPS, Some(SRC))`.
    pub fn look_none(&self) -> Looked {
        resolve_workdir(None, &self.apps(), Some(&self.src()))
    }

    /// The part of a path of a result that lies below `<t>`; panics when the path does not
    /// start with `<t>`.
    pub fn below<'a>(&self, what: &str, path: &'a str) -> &'a str {
        match path.strip_prefix(self.t.as_str()) {
            Some(rest) => rest,
            None => panic!("{what}: the path {path:?} does not start with {:?}", self.t),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Writing
// ---------------------------------------------------------------------------------------------

/// `dir(p)`: creates the folder `p` with the folders above it.
pub fn dir(path: &str) {
    if let Err(error) = fs::create_dir_all(path) {
        panic!("cannot create the folder {path:?}: {error}");
    }
}

/// Creates the folders above `path`.
fn dir_above(path: &str) {
    match Path::new(path).parent() {
        Some(above) => {
            if let Err(error) = fs::create_dir_all(above) {
                panic!("cannot create the folder above {path:?}: {error}");
            }
        }
        None => panic!("the path {path:?} has no folder above it"),
    }
}

/// `file(p)`: writes a file with the one byte `x`, creating the folders above it.
pub fn file(path: &str) {
    file_with(path, b"x");
}

/// `file(p, bytes)`: writes a file with those bytes, creating the folders above it. A file
/// that is there is written again in place.
pub fn file_with(path: &str, bytes: &[u8]) {
    dir_above(path);
    if let Err(error) = fs::write(path, bytes) {
        panic!("cannot write the file {path:?}: {error}");
    }
}

/// `link(p, target)`: creates a symbolic link at `p`, creating the folders above `p`. The
/// target is written into the link as it is given.
pub fn link(path: &str, target: &str) {
    dir_above(path);
    if let Err(error) = std::os::unix::fs::symlink(target, path) {
        panic!("cannot create the link {path:?} to {target:?}: {error}");
    }
}

/// `pipe(p)`: creates a named pipe with the command `mkfifo`, creating the folders above
/// it, and checks that the command succeeded. Nothing ever opens the pipe.
pub fn pipe(path: &str) {
    dir_above(path);
    // `mkfifo` ends at once; `status` runs it to its end and collects it.
    let status = match Command::new("mkfifo")
        .arg(path)
        .stdin(Stdio::null())
        .status()
    {
        Ok(status) => status,
        Err(error) => panic!("cannot run mkfifo: {error}"),
    };
    assert!(status.success(), "mkfifo {path:?} ended with {status}");
}

/// Removes a file or a link of a test in its own temporary folder.
pub fn remove_file(path: &str) {
    if let Err(error) = fs::remove_file(path) {
        panic!("cannot remove {path:?}: {error}");
    }
}

/// Removes an empty folder of a test in its own temporary folder.
pub fn remove_folder(path: &str) {
    if let Err(error) = fs::remove_dir(path) {
        panic!("cannot remove the folder {path:?}: {error}");
    }
}

/// Gives an entry its mode back when it is dropped, also when the test fails in between, so
/// that the temporary folder can always be removed.
pub struct ModeGuard {
    path: String,
    back: u32,
}

impl Drop for ModeGuard {
    fn drop(&mut self) {
        // No panic here: the guard may be dropped while a failed test unwinds.
        let _ = fs::set_permissions(&self.path, fs::Permissions::from_mode(self.back));
    }
}

/// `mode(p, m)` for a folder: sets the mode until the returned guard is dropped, which sets
/// `0o755` again. A test keeps the result of the call under test, drops the guard and only
/// then checks the result.
pub fn mode(path: &str, mode: u32) -> ModeGuard {
    mode_until_dropped(path, mode, 0o755)
}

/// Sets the mode of an entry to `mode` until the returned guard is dropped, which sets it to
/// `back`.
pub fn mode_until_dropped(path: &str, mode: u32, back: u32) -> ModeGuard {
    let guard = ModeGuard {
        path: path.to_owned(),
        back,
    };
    if let Err(error) = fs::set_permissions(path, fs::Permissions::from_mode(mode)) {
        panic!("cannot set the mode of {path:?} to {mode:04o}: {error}");
    }
    guard
}

/// Sets the modification date of a file to a moment; the file is opened for writing, as
/// `File::set_modified` asks. No clock is read.
pub fn set_date(path: &str, moment: SystemTime) -> std::io::Result<()> {
    let file = fs::OpenOptions::new().write(true).open(path)?;
    file.set_modified(moment)
}

/// `date(p, s)`: sets the modification date of the file to `s` seconds after
/// `std::time::UNIX_EPOCH`.
pub fn date(path: &str, seconds: u64) {
    if let Err(error) = set_date(path, UNIX_EPOCH + Duration::from_secs(seconds)) {
        panic!("cannot set the modification date of {path:?} to {seconds} s: {error}");
    }
}

// ---------------------------------------------------------------------------------------------
// A case that does not run
// ---------------------------------------------------------------------------------------------

/// Writes one line to standard error, directly to `std::io::stderr()`: the test runner holds
/// back what a passing test writes with `eprintln!`, and does not hold back this (design
/// review 1, finding 10).
pub fn say(line: &str) {
    let _ = writeln!(std::io::stderr(), "{line}");
}

/// The line of a case that cannot run where it is: `config_sources: case N did not run:
/// <reason>`.
pub fn did_not_run(case_number: &str, reason: &str) {
    say(&format!(
        "config_sources: case {case_number} did not run: {reason}"
    ));
}

/// Whether permissions stop the user of the tests, asked before a case that takes a
/// permission away: a folder of the mode `0o000` in a temporary folder of its own is listed.
///
/// The listing fails: `true`, and the case runs. The listing succeeds for the user id 0:
/// the line of a case that does not run is written, and `false`. The listing succeeds for
/// any other user: the test fails, because then the volume of the temporary folder does not
/// keep modes, and a case that passed over itself would hide that (design review 1,
/// finding 10 (b)).
///
/// `part` is empty when the whole case depends on the answer; otherwise it names the part
/// that does, and ends with a colon and a space.
pub fn permissions_stop_this_user(case_number: &str, part: &str) -> bool {
    let probe = Case::bare();
    let locked = probe.at("locked");
    dir(&locked);
    let guard = mode(&locked, 0o000);
    let listed = fs::read_dir(&locked).is_ok();
    drop(guard);
    if !listed {
        return true;
    }
    let uid = pero_platform::current_uid();
    if uid == 0 {
        did_not_run(
            case_number,
            &format!(
                "{part}the user id is 0, and permissions do not stop this user: a folder of \
                 the mode 0o000 can be listed. Run the tests as an ordinary user to check the \
                 case"
            ),
        );
        return false;
    }
    panic!(
        "case {case_number}: the folder {locked:?} of the mode 0o000 can be listed by the user \
         id {uid}, which is not 0: the volume of the temporary folder {:?} does not keep \
         modes. The acceptance tests of 134-config-sources need a temporary folder on a \
         volume that keeps them: point TMPDIR to a folder on a local volume",
        probe.t()
    );
}

// ---------------------------------------------------------------------------------------------
// Waiting
// ---------------------------------------------------------------------------------------------

/// “Waiting” of the test cases: runs the call in a new thread, which sends the result
/// through a channel, and waits for it with `wait_for` of the harness, each poll being one
/// `try_recv`.
///
/// The thread is never joined: a function that opened a named pipe would wait for a writer
/// that never comes, and a join would wait with it. The watchdog of `wait_for` then ends
/// the test as a failure, and the waiting thread ends with the test process. A call that
/// panicked closes the channel, which fails the test at once.
pub fn on_a_thread<T: Send + 'static>(what: &str, call: impl FnOnce() -> T + Send + 'static) -> T {
    let (sender, receiver) = mpsc::channel::<T>();
    std::thread::spawn(move || {
        // The test may have ended by its watchdog: then nobody receives.
        let _ = sender.send(call());
    });
    wait_for(what, || match receiver.try_recv() {
        Ok(result) => Some(result),
        Err(TryRecvError::Empty) => None,
        Err(TryRecvError::Disconnected) => {
            panic!("{what}: the thread ended without a result: the call panicked")
        }
    })
}

// ---------------------------------------------------------------------------------------------
// Texts
// ---------------------------------------------------------------------------------------------

/// The chain of an error: its text and the texts of its causes, joined by `: `.
pub fn chain(error: &dyn Error) -> String {
    let mut text = error.to_string();
    let mut cause = error.source();
    while let Some(error) = cause {
        text.push_str(": ");
        text.push_str(&error.to_string());
        cause = error.source();
    }
    text
}

/// G2 for one text: it starts in lower case, has no full stop at its end and is one line
/// without a control character.
pub fn assert_one_plain_line(what: &str, text: &str) {
    assert!(
        text.chars().next().is_some_and(char::is_lowercase),
        "{what}: the text {text:?} does not start in lower case"
    );
    assert!(
        !text.ends_with('.'),
        "{what}: the text {text:?} has a full stop at its end"
    );
    assert!(
        !text.chars().any(char::is_control),
        "{what}: the text {text:?} holds a control character"
    );
}

/// Checks that a path of a result has no two `/` characters in a row below `<t>`.
pub fn assert_no_double_slash(what: &str, case: &Case, path: &str) {
    assert!(
        !case.below(what, path).contains("//"),
        "{what}: the path {path:?} has two / characters in a row"
    );
}

// ---------------------------------------------------------------------------------------------
// Scanning
// ---------------------------------------------------------------------------------------------

/// The scan of an answer that must be `Ok`.
pub fn scanned(what: &str, result: Scanned) -> SpaceScan {
    match result {
        Ok(scan) => scan,
        Err(error) => panic!("{what}: the scan failed with {error:?}: {}", chain(&error)),
    }
}

/// “Sources: a, b”: `sources()` holds exactly these texts in this order.
pub fn assert_sources(what: &str, scan: &SpaceScan, expected: &[String]) {
    assert_eq!(scan.sources(), expected, "{what}: the sources");
}

/// The `path()` values of `files()`, in their order.
pub fn paths_of(scan: &SpaceScan) -> Vec<&str> {
    scan.files().iter().map(WorkflowFile::path).collect()
}

/// “Files: a, b”: the `path()` values of `files()` are exactly these in this order.
pub fn assert_files(what: &str, scan: &SpaceScan, expected: &[String]) {
    assert_eq!(paths_of(scan), expected, "{what}: the paths of the files");
}

/// “Roots: a, b”: the `source_root()` values of `files()` are exactly these in this order.
pub fn assert_roots(what: &str, scan: &SpaceScan, expected: &[String]) {
    let found: Vec<&str> = scan.files().iter().map(WorkflowFile::source_root).collect();
    assert_eq!(found, expected, "{what}: the roots of the files");
}

/// A fault that a case expects.
#[derive(Debug)]
pub enum Fault {
    /// `Read(p)`: `ScanEntryError::Read` with that path; the cause is not compared.
    Read(String),
    /// `Read(p, K)`: `ScanEntryError::Read` with that path and that kind of the cause.
    ReadOf(String, ErrorKind),
    /// `NotAFile(p)`.
    NotAFile(String),
    /// `NotUtf8(p)`.
    NotUtf8(String),
    /// `ControlCharacter(p)`.
    ControlCharacter(String),
}

/// “Faults: …”: `faults()` is exactly this list, in this order. For every fault, `path()`
/// returns the text of the field, and `source()` is the cause of a `Read` and nothing for
/// the others.
pub fn assert_faults(what: &str, scan: &SpaceScan, expected: &[Fault]) {
    let found = scan.faults();
    assert_eq!(
        found.len(),
        expected.len(),
        "{what}: the faults are {found:?}, and expected are {expected:?}"
    );
    for (fault, expected) in found.iter().zip(expected) {
        let (path, has_cause) = match (fault, expected) {
            (ScanEntryError::Read { path, .. }, Fault::Read(wanted)) if path == wanted => {
                (path, true)
            }
            (ScanEntryError::Read { path, source }, Fault::ReadOf(wanted, kind))
                if path == wanted =>
            {
                assert_eq!(
                    source.kind(),
                    *kind,
                    "{what}: the kind of the cause of the fault at {path:?}, which is {source}"
                );
                (path, true)
            }
            (ScanEntryError::NotAFile { path }, Fault::NotAFile(wanted)) if path == wanted => {
                (path, false)
            }
            (ScanEntryError::NotUtf8 { path }, Fault::NotUtf8(wanted)) if path == wanted => {
                (path, false)
            }
            (ScanEntryError::ControlCharacter { path }, Fault::ControlCharacter(wanted))
                if path == wanted =>
            {
                (path, false)
            }
            _ => panic!(
                "{what}: the fault {fault:?} is not the expected {expected:?}; the faults are \
                 {found:?}"
            ),
        };
        assert_eq!(
            fault.path(),
            path,
            "{what}: path() of the fault {fault:?} is not its field"
        );
        assert_eq!(
            fault.source().is_some(),
            has_cause,
            "{what}: source() of the fault {fault:?}"
        );
    }
}

/// “No source, no file, no fault.”
pub fn assert_nothing_found(what: &str, scan: &SpaceScan) {
    assert_sources(what, scan, &[]);
    assert_files(what, scan, &[]);
    assert_faults(what, scan, &[]);
}

/// The one file of a scan that has this path.
pub fn file_at<'a>(what: &str, scan: &'a SpaceScan, path: &str) -> &'a WorkflowFile {
    match scan.files().iter().find(|file| file.path() == path) {
        Some(file) => file,
        None => panic!(
            "{what}: the scan has no file {path:?}; its files are {:?}",
            paths_of(scan)
        ),
    }
}

/// `ScanError::NotAbsolute` with this text as `folder`.
pub fn assert_not_absolute(what: &str, result: Scanned, folder: &str) {
    match result {
        Err(ScanError::NotAbsolute { folder: found }) => {
            assert_eq!(found, folder, "{what}: the folder of NotAbsolute");
        }
        other => panic!("{what}: expected ScanError::NotAbsolute, got {other:?}"),
    }
}

/// `ScanError::Missing` with this text as `folder`.
pub fn assert_missing(what: &str, result: Scanned, folder: &str) {
    match result {
        Err(ScanError::Missing { folder: found }) => {
            assert_eq!(found, folder, "{what}: the folder of Missing");
        }
        other => panic!("{what}: expected ScanError::Missing, got {other:?}"),
    }
}

/// `ScanError::NotAFolder` with this text as `folder`.
pub fn assert_scan_not_a_folder(what: &str, result: Scanned, folder: &str) {
    match result {
        Err(ScanError::NotAFolder { folder: found }) => {
            assert_eq!(found, folder, "{what}: the folder of NotAFolder");
        }
        other => panic!("{what}: expected ScanError::NotAFolder, got {other:?}"),
    }
}

/// `ScanError::Read` with this path and, when one is named, this kind of the cause. Returns
/// the text of the error.
pub fn assert_scan_read(
    what: &str,
    result: Scanned,
    path: &str,
    kind: Option<ErrorKind>,
) -> String {
    match result {
        Err(ScanError::Read {
            path: found,
            source,
        }) => {
            assert_eq!(found, path, "{what}: the path of ScanError::Read");
            if let Some(kind) = kind {
                assert_eq!(
                    source.kind(),
                    kind,
                    "{what}: the kind of the cause, which is {source}"
                );
            }
            let error = ScanError::Read {
                path: found,
                source,
            };
            assert!(
                error.source().is_some(),
                "{what}: source() of ScanError::Read"
            );
            error.to_string()
        }
        other => panic!("{what}: expected ScanError::Read at {path:?}, got {other:?}"),
    }
}

/// `ScanError::TooManyEntries` with this folder and the limit 10 000.
pub fn assert_too_many(what: &str, result: Scanned, folder: &str) {
    match result {
        Err(ScanError::TooManyEntries {
            folder: found,
            limit,
        }) => {
            assert_eq!(found, folder, "{what}: the folder of TooManyEntries");
            assert_eq!(limit, 10_000, "{what}: the limit of TooManyEntries");
        }
        other => panic!("{what}: expected ScanError::TooManyEntries, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------------------------
// Reading
// ---------------------------------------------------------------------------------------------

/// The bytes of a read that must be `Ok`.
pub fn assert_bytes(what: &str, result: Bytes, expected: &[u8]) {
    match result {
        Ok(found) => assert_eq!(found, expected, "{what}: the bytes of the read"),
        Err(error) => panic!("{what}: the read failed with {error:?}: {}", chain(&error)),
    }
}

/// `WorkflowFileError::TooLarge` with this path and this limit.
pub fn assert_too_large(what: &str, result: Bytes, path: &str, limit: usize) {
    match result {
        Err(WorkflowFileError::TooLarge {
            path: found,
            limit: found_limit,
        }) => {
            assert_eq!(found, path, "{what}: the path of TooLarge");
            assert_eq!(found_limit, limit, "{what}: the limit of TooLarge");
        }
        other => panic!(
            "{what}: expected WorkflowFileError::TooLarge with the limit {limit}, got {}",
            short(&other)
        ),
    }
}

/// `WorkflowFileError::Read` with this path and this kind of the cause.
pub fn assert_file_read_error(what: &str, result: Bytes, path: &str, kind: ErrorKind) {
    match result {
        Err(WorkflowFileError::Read {
            path: found,
            source,
        }) => {
            assert_eq!(found, path, "{what}: the path of WorkflowFileError::Read");
            assert_eq!(
                source.kind(),
                kind,
                "{what}: the kind of the cause, which is {source}"
            );
        }
        other => panic!(
            "{what}: expected WorkflowFileError::Read, got {}",
            short(&other)
        ),
    }
}

/// `WorkflowFileError::NotAFile` with this path.
pub fn assert_file_not_a_file(what: &str, result: Bytes, path: &str) {
    match result {
        Err(WorkflowFileError::NotAFile { path: found }) => {
            assert_eq!(
                found, path,
                "{what}: the path of WorkflowFileError::NotAFile"
            );
        }
        other => panic!(
            "{what}: expected WorkflowFileError::NotAFile, got {}",
            short(&other)
        ),
    }
}

/// An answer of a read for a message: the error, or the number of bytes, so that a message
/// never prints a quarter of a megabyte.
fn short(result: &Bytes) -> String {
    match result {
        Ok(bytes) => format!("Ok with {} bytes", bytes.len()),
        Err(error) => format!("{error:?}"),
    }
}

// ---------------------------------------------------------------------------------------------
// The lookup
// ---------------------------------------------------------------------------------------------

/// “Gives `p`”: `Ok(p)`.
pub fn assert_gives(what: &str, result: Looked, expected: &str) {
    match result {
        Ok(found) => assert_eq!(found, expected, "{what}: the folder that was found"),
        Err(error) => panic!(
            "{what}: expected {expected:?}, got {error:?}: {}",
            chain(&error)
        ),
    }
}

/// `NotFound(w, [a, b])`: `WorkdirError::NotFound` with this working directory and these
/// candidates. Returns the text of the error.
pub fn assert_not_found(
    what: &str,
    result: Looked,
    workdir: Option<&str>,
    candidates: &[String],
) -> String {
    match result {
        Err(WorkdirError::NotFound {
            workdir: found,
            candidates: found_candidates,
        }) => {
            assert_eq!(found.as_deref(), workdir, "{what}: the workdir of NotFound");
            assert_eq!(
                found_candidates, candidates,
                "{what}: the candidates of NotFound"
            );
            let error = WorkdirError::NotFound {
                workdir: found,
                candidates: found_candidates,
            };
            assert!(error.source().is_none(), "{what}: source() of NotFound");
            error.to_string()
        }
        other => panic!("{what}: expected WorkdirError::NotFound, got {other:?}"),
    }
}

/// `WorkdirError::NotAFolder` with this working directory and this path. Returns the text
/// of the error.
pub fn assert_look_not_a_folder(
    what: &str,
    result: Looked,
    workdir: Option<&str>,
    path: &str,
) -> String {
    match result {
        Err(WorkdirError::NotAFolder {
            workdir: found,
            path: found_path,
        }) => {
            assert_eq!(
                found.as_deref(),
                workdir,
                "{what}: the workdir of NotAFolder"
            );
            assert_eq!(found_path, path, "{what}: the path of NotAFolder");
            WorkdirError::NotAFolder {
                workdir: found,
                path: found_path,
            }
            .to_string()
        }
        other => panic!("{what}: expected WorkdirError::NotAFolder, got {other:?}"),
    }
}

/// `WorkdirError::Read` with this working directory, this path and, when one is named, this
/// kind of the cause. Returns the text of the error.
pub fn assert_look_read(
    what: &str,
    result: Looked,
    workdir: Option<&str>,
    path: &str,
    kind: Option<ErrorKind>,
) -> String {
    match result {
        Err(WorkdirError::Read {
            workdir: found,
            path: found_path,
            source,
        }) => {
            assert_eq!(found.as_deref(), workdir, "{what}: the workdir of Read");
            assert_eq!(found_path, path, "{what}: the path of Read");
            if let Some(kind) = kind {
                assert_eq!(
                    source.kind(),
                    kind,
                    "{what}: the kind of the cause, which is {source}"
                );
            }
            let error = WorkdirError::Read {
                workdir: found,
                path: found_path,
                source,
            };
            assert!(error.source().is_some(), "{what}: source() of Read");
            error.to_string()
        }
        other => panic!("{what}: expected WorkdirError::Read, got {other:?}"),
    }
}

/// `WorkdirError::CannotEnter` with this working directory, this path and, when one is
/// named, this kind of the cause.
pub fn assert_cannot_enter(
    what: &str,
    result: Looked,
    workdir: Option<&str>,
    path: &str,
    kind: Option<ErrorKind>,
) {
    match result {
        Err(WorkdirError::CannotEnter {
            workdir: found,
            path: found_path,
            source,
        }) => {
            assert_eq!(
                found.as_deref(),
                workdir,
                "{what}: the workdir of CannotEnter"
            );
            assert_eq!(found_path, path, "{what}: the path of CannotEnter");
            if let Some(kind) = kind {
                assert_eq!(
                    source.kind(),
                    kind,
                    "{what}: the kind of the cause, which is {source}"
                );
            }
        }
        other => panic!("{what}: expected WorkdirError::CannotEnter, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------------------------
// What is on the disk
// ---------------------------------------------------------------------------------------------

/// What case 33 records of one entry, without following links: its mode, its size and its
/// modification date in seconds and nanoseconds.
pub type Recorded = (u32, u64, i64, i64);

/// Records every entry below a folder, without following links: its path, its mode, its
/// size and its modification date.
pub fn record(root: &str) -> BTreeMap<String, Recorded> {
    let mut entries = BTreeMap::new();
    record_into(root, &mut entries);
    entries
}

fn record_into(folder: &str, entries: &mut BTreeMap<String, Recorded>) {
    let listing = match fs::read_dir(folder) {
        Ok(listing) => listing,
        Err(error) => panic!("cannot list {folder:?}: {error}"),
    };
    for entry in listing {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => panic!("cannot list {folder:?}: {error}"),
        };
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            panic!("an entry of {folder:?} has the name {name:?}, which is not valid UTF-8");
        };
        let path = format!("{folder}/{name}");
        let about = match fs::symlink_metadata(&path) {
            Ok(about) => about,
            Err(error) => panic!("cannot ask about {path:?}: {error}"),
        };
        entries.insert(
            path.clone(),
            (
                about.mode(),
                about.size(),
                about.mtime(),
                about.mtime_nsec(),
            ),
        );
        if about.is_dir() {
            record_into(&path, entries);
        }
    }
}
