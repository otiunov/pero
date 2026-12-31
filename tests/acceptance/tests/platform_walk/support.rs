//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.
//!
//! Test targets share no code. What this file has in common with the helpers of `config_links`
//! (the folder with its two texts, `dir`, `file`, `link`, `put`, the guard of a mode, `say`,
//! `as_user_0`) is a copy.
//!
//! Three things are written beyond the words of the conventions:
//!
//! - A folder knows both of its texts, `t` and `c`. A case that says “in `c`” gets a folder
//!   whose every path starts with `c`.
//! - The text of a temporary folder must be an absolute path without a `/` at its end, because
//!   the tests compare it in the texts of errors and in walked paths. A folder that is not
//!   fails the test with a message that says so.
//! - `as_user_0` writes its line for every user that it is called for, with the id of that
//!   user. A case calls it only where it found that it cannot check what it is for: as the
//!   user id 0 the line is exactly the one of the conventions, and for another user whom a
//!   mode does not stop the line names that user, so that no such case passes in silence.

use std::fmt::Debug;
use std::fs;
use std::io::{self, ErrorKind, Read as _, Write as _};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use pero_platform::{EntryKind, OpenedFile, WalkError, WalkedPath, open_walked};
use tempfile::TempDir;

pub mod mounts;
pub mod swap;

// ---------------------------------------------------------------------------------------------
// The lines of a case
// ---------------------------------------------------------------------------------------------

/// Writes one line directly to `std::io::stderr()`, with `writeln!` and not with `eprintln!`,
/// whose output the test runner holds back for a passing test.
pub fn say(line: &str) {
    let _ = writeln!(io::stderr(), "{line}");
}

/// A case that cannot show its behaviour where it runs: one line, and the case returns (T3).
/// The reasons are those that the rows of `test-cases.md` name, and no other.
pub fn did_not_run(case: u32, reason: &str) {
    say(&format!("platform_walk: case {case} did not run: {reason}"));
}

/// A case that can show a part: one line, and the case goes on (T3).
pub fn did_not_check(case: u32, what: &str) {
    say(&format!("platform_walk: case {case} did not check: {what}"));
}

/// The line of a case that depends on who runs it, written where the case found that it
/// cannot check what it is for. As the user id 0 the line is exactly
/// `platform_walk: case N, run as the user id 0, did not check: <what>`; for any other user in
/// that position the same line names that user id.
pub fn as_user_0(case: u32, what: &str) {
    say(&format!(
        "platform_walk: case {case}, run as the user id {}, did not check: {what}",
        me()
    ));
}

/// `me` of the test cases.
pub fn me() -> u32 {
    pero_platform::current_uid()
}

// ---------------------------------------------------------------------------------------------
// Folders
// ---------------------------------------------------------------------------------------------

/// A new temporary folder of a case, or of one part or one round of a case. It is removed,
/// with everything in it, when the value is dropped.
pub struct Folder {
    /// The text that the case uses for the folder: `t`, or `c` for a case that says “in `c`”.
    root: String,
    /// `c` of the test cases.
    canonical: String,
    _folder: TempDir,
}

impl Folder {
    fn make(in_c: bool) -> Folder {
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
        // Asked once, when the folder is new and nothing moves.
        let canonical = match fs::canonicalize(&t) {
            Ok(path) => match path.to_str() {
                Some(c) => c.to_owned(),
                None => panic!(
                    "the temporary folder {} without its links is not valid UTF-8",
                    path.display()
                ),
            },
            Err(error) => panic!("cannot resolve the links of the temporary folder {t:?}: {error}"),
        };
        for text in [&t, &canonical] {
            assert!(
                text.starts_with('/') && !text.ends_with('/') && !text.contains('\0'),
                "the temporary folder {text:?} is no absolute path without a / at its end, which \
                 the expected texts of the tests rely on"
            );
        }
        Folder {
            root: if in_c { canonical.clone() } else { t },
            canonical,
            _folder: folder,
        }
    }

    /// A new temporary folder whose text is `t`: the path as `tempfile` gives it, not made
    /// canonical. On macOS it leads through a link, so every call there reads at least one
    /// link.
    pub fn bare() -> Folder {
        Folder::make(false)
    }

    /// A new temporary folder whose text is `c`: `std::fs::canonicalize(t)`, a text without a
    /// link.
    pub fn in_c() -> Folder {
        Folder::make(true)
    }

    /// `<t>`, or `<c>` for a folder in `c`.
    pub fn root(&self) -> &str {
        &self.root
    }

    /// `<c>`, whatever the text of the folder is.
    pub fn c(&self) -> &str {
        &self.canonical
    }

    /// `<t>/<rest>`, byte for byte: a `/` at the end and a `.` in `rest` stay.
    pub fn at(&self, rest: &str) -> String {
        format!("{}/{rest}", self.root)
    }

    /// `<c>/<rest>`, whatever the text of the folder is.
    pub fn c_at(&self, rest: &str) -> String {
        format!("{}/{rest}", self.canonical)
    }
}

// ---------------------------------------------------------------------------------------------
// Entries
// ---------------------------------------------------------------------------------------------

/// `dir(p)` of the test cases: creates the folder `p` with the folders above it.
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

/// The twelve permission bits of what a path names, asked with `std::fs::metadata`.
pub fn mode_of(path: &str) -> u32 {
    match fs::metadata(path) {
        Ok(metadata) => metadata.permissions().mode() & 0o7777,
        Err(error) => panic!("cannot ask for the mode of {path:?}: {error}"),
    }
}

/// Sets the mode of an entry with `std::fs::set_permissions`, reads it back and fails when it
/// is not the one that was set: then the volume of the temporary folder does not keep modes,
/// and no case that rests on a mode may pass.
pub fn set_mode(path: &str, mode: u32) {
    if let Err(error) = fs::set_permissions(path, fs::Permissions::from_mode(mode)) {
        panic!("cannot set the mode of {path:?} to {mode:04o}: {error}");
    }
    let kept = mode_of(path);
    assert_eq!(
        kept, mode,
        "the mode of {path:?} was set to {mode:04o} and reads back as {kept:04o}: the volume of \
         the temporary folder does not keep modes. The acceptance tests of 028-platform-link-walk \
         need a temporary folder on a volume that keeps them: point TMPDIR to a folder on a \
         local volume"
    );
}

/// `file(p, bytes)` of the test cases: creates the file `p` with these bytes and the folders
/// above it, with the mode `0o644`, which is read back.
pub fn file(path: &str, bytes: &[u8]) {
    file_of_the_mode(path, bytes, 0o644);
}

/// A file as `file` makes it, whose mode is then set to another one and read back.
pub fn file_of_the_mode(path: &str, bytes: &[u8], mode: u32) {
    dir_above(path);
    if let Err(error) = fs::write(path, bytes) {
        panic!("cannot write the file {path:?}: {error}");
    }
    set_mode(path, mode);
}

/// `link(p, text)` of the test cases: `std::os::unix::fs::symlink(text, p)`, with the folders
/// above `p` created. The text is used exactly as the case writes it, so `r1` stays a
/// relative text.
pub fn link(path: &str, text: &str) {
    dir_above(path);
    if let Err(error) = std::os::unix::fs::symlink(text, path) {
        panic!("cannot make the symbolic link {path:?} with the text {text:?}: {error}");
    }
}

/// `put(p, text)` of the test cases: replaces what is at `p` by a symbolic link in one step:
/// `link(p.next, text)` and then `std::fs::rename(p.next, p)`.
pub fn put(path: &str, text: &str) {
    let next = format!("{path}.next");
    link(&next, text);
    if let Err(error) = fs::rename(&next, path) {
        panic!("cannot rename {next:?} to {path:?}: {error}");
    }
}

/// `std::fs::remove_file` of a file or a link of a test, in its own temporary folder.
pub fn remove_file(path: &str) {
    if let Err(error) = fs::remove_file(path) {
        panic!("cannot remove {path:?}: {error}");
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

/// “With the guard”: sets the mode of an entry, and reads it back, until the returned guard is
/// dropped, which gives the entry the mode that it had before. A test keeps the result of the
/// call under test, drops the guard and only then checks the result.
pub fn mode_until_dropped(path: &str, mode: u32) -> ModeGuard {
    let guard = ModeGuard {
        path: path.to_owned(),
        back: mode_of(path),
    };
    set_mode(path, mode);
    guard
}

/// Whether `std::fs::symlink_metadata` gives no symbolic link for the path and for every path
/// above it. A path for which the question fails is not such a path.
pub fn no_link_on(path: &Path) -> bool {
    path.ancestors()
        .all(|part| fs::symlink_metadata(part).is_ok_and(|about| !about.file_type().is_symlink()))
}

// ---------------------------------------------------------------------------------------------
// Answers
// ---------------------------------------------------------------------------------------------

/// What `read(p)` of the test cases gives: the bytes of the opened file, or the error of
/// `open_walked`.
pub type ReadAnswer = Result<Vec<u8>, WalkError>;

/// Every byte of the file that a call opened.
pub fn whole(opened: OpenedFile) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    opened.into_file().read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// `read(p)` of the test cases: `open_walked(p)` followed by reading every byte of
/// `into_file()`.
pub fn read(path: &str) -> ReadAnswer {
    let opened = open_walked(path)?;
    match whole(opened) {
        Ok(bytes) => Ok(bytes),
        Err(error) => panic!("cannot read the file that open_walked({path:?}) opened: {error}"),
    }
}

/// Bytes as a text for a message.
pub fn shown(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// Whether a path has exactly the bytes of a text. Two values of `Path` that differ only in a
/// `/` at the end or in a part `.` are equal for `==`, and a walked path has neither.
pub fn same_bytes(path: &Path, text: &str) -> bool {
    path.as_os_str().as_bytes() == text.as_bytes()
}

/// “In every error the field `path` is the text that the call was given, byte for byte.”
fn expect_given(what: &str, path: &str, given: &str) {
    assert_eq!(
        path, given,
        "{what}: the field `path` of the error is not the text that the call was given"
    );
}

/// The walked path of the link that an error names.
fn expect_link(what: &str, link: &Path, expected: &str) {
    assert!(
        same_bytes(link, expected),
        "{what}: the field `link` of the error is {link:?}, expected the walked path {expected:?}"
    );
}

/// `Bytes(b)` of the test cases: an `Ok` whose bytes are `b`.
pub fn expect_bytes(what: &str, answer: &ReadAnswer, expected: &[u8]) {
    match answer {
        Ok(bytes) => assert!(
            bytes == expected,
            "{what}: expected the bytes {:?}, got the bytes {:?}",
            shown(expected),
            shown(bytes)
        ),
        Err(error) => panic!(
            "{what}: expected the bytes {:?}, got the error {error:?}",
            shown(expected)
        ),
    }
}

/// `Io(K)` of the test cases: `WalkError::Io` whose `source` has the kind `K`, with the path
/// as given. The text of the system is never compared. The source is returned.
pub fn expect_io<T: Debug>(
    what: &str,
    answer: Result<T, WalkError>,
    given: &str,
    kind: ErrorKind,
) -> io::Error {
    match answer {
        Err(WalkError::Io { path, source }) => {
            assert_eq!(
                source.kind(),
                kind,
                "{what}: the kind of the source {source:?}"
            );
            expect_given(what, &path, given);
            source
        }
        other => panic!("{what}: expected Io with a source of the kind {kind:?}, got {other:?}"),
    }
}

/// `IoAs(q)` of the test cases: `WalkError::Io` whose `source` has the kind of the error that
/// the test's own `std::fs::symlink_metadata(q)` gives for the path `q`, which must be an
/// error. The source is returned.
pub fn expect_io_as<T: Debug>(
    what: &str,
    answer: Result<T, WalkError>,
    given: &str,
    q: &str,
) -> io::Error {
    let kind = match fs::symlink_metadata(q) {
        Err(error) => error.kind(),
        Ok(about) => panic!(
            "{what}: the test's own std::fs::symlink_metadata({q:?}) must fail, and it answered \
             {about:?}"
        ),
    };
    expect_io(what, answer, given, kind)
}

/// `TooMany` of the test cases. The error is returned for a case that looks at its message.
pub fn expect_too_many<T: Debug>(
    what: &str,
    answer: Result<T, WalkError>,
    given: &str,
) -> WalkError {
    match answer {
        Err(WalkError::TooManyLinks { path }) => {
            expect_given(what, &path, given);
            WalkError::TooManyLinks { path }
        }
        other => panic!("{what}: expected TooManyLinks, got {other:?}"),
    }
}

/// `Changed` of the test cases.
pub fn expect_changed<T: Debug>(what: &str, answer: Result<T, WalkError>, given: &str) {
    match answer {
        Err(WalkError::Changed { path }) => expect_given(what, &path, given),
        other => panic!("{what}: expected Changed, got {other:?}"),
    }
}

/// `NotAbsolute` of the test cases. The error is returned for a case that looks at its
/// message.
pub fn expect_not_absolute<T: Debug>(
    what: &str,
    answer: Result<T, WalkError>,
    given: &str,
) -> WalkError {
    match answer {
        Err(WalkError::NotAbsolute { path }) => {
            expect_given(what, &path, given);
            WalkError::NotAbsolute { path }
        }
        other => panic!("{what}: expected NotAbsolute, got {other:?}"),
    }
}

/// `Not(kind)` of the test cases: `NotRegular` with that `EntryKind`. The error is returned
/// for a case that looks at its message.
pub fn expect_not<T: Debug>(
    what: &str,
    answer: Result<T, WalkError>,
    given: &str,
    expected: EntryKind,
) -> WalkError {
    match answer {
        Err(WalkError::NotRegular { path, kind }) => {
            assert_eq!(kind, expected, "{what}: the kind of the entry");
            expect_given(what, &path, given);
            WalkError::NotRegular { path, kind }
        }
        other => panic!("{what}: expected NotRegular with the kind {expected:?}, got {other:?}"),
    }
}

/// `Foreign(l, o)` of the test cases: `ForeignLink` with the path `l` as `link` and `o` as
/// `owner`. The error is returned for a case that looks at its message.
pub fn expect_foreign<T: Debug>(
    what: &str,
    answer: Result<T, WalkError>,
    given: &str,
    l: &str,
    o: u32,
) -> WalkError {
    match answer {
        Err(WalkError::ForeignLink { path, link, owner }) => {
            expect_given(what, &path, given);
            expect_link(what, &link, l);
            assert_eq!(owner, o, "{what}: the field `owner` of the error");
            WalkError::ForeignLink { path, link, owner }
        }
        other => panic!("{what}: expected ForeignLink with the link {l:?}, got {other:?}"),
    }
}

/// `Unreadable(l)` of the test cases: `UnreadableLink` with the path `l` as `link`. The error
/// is returned for a case that looks at its message.
pub fn expect_unreadable<T: Debug>(
    what: &str,
    answer: Result<T, WalkError>,
    given: &str,
    l: &str,
) -> WalkError {
    match answer {
        Err(WalkError::UnreadableLink { path, link }) => {
            expect_given(what, &path, given);
            expect_link(what, &link, l);
            WalkError::UnreadableLink { path, link }
        }
        other => panic!("{what}: expected UnreadableLink with the link {l:?}, got {other:?}"),
    }
}

/// `NoFollow(l)` of the test cases: `NoFollowMount` with the path `l` as `link`. The error is
/// returned for a case that looks at its message.
pub fn expect_no_follow<T: Debug>(
    what: &str,
    answer: Result<T, WalkError>,
    given: &str,
    l: &str,
) -> WalkError {
    match answer {
        Err(WalkError::NoFollowMount { path, link }) => {
            expect_given(what, &path, given);
            expect_link(what, &link, l);
            WalkError::NoFollowMount { path, link }
        }
        other => panic!("{what}: expected NoFollowMount with the link {l:?}, got {other:?}"),
    }
}

/// What a walked path names, for `Walked(p; what; n)`.
#[derive(Clone, Copy, Debug)]
pub enum Names {
    /// `file`: `is_file()`, not `is_folder()`, and `kind()` is `None`.
    File,
    /// `folder`: `is_folder()`, not `is_file()`, and `kind()` is `Some(EntryKind::Folder)`.
    Folder,
}

/// The `what` of `Walked(p; what; n)`.
pub fn expect_names(what: &str, walked: &WalkedPath, names: Names) {
    let found = (walked.is_file(), walked.is_folder(), walked.kind());
    let expected = match names {
        Names::File => (true, false, None),
        Names::Folder => (false, true, Some(EntryKind::Folder)),
    };
    assert_eq!(
        found, expected,
        "{what}: is_file(), is_folder() and kind() of {walked:?}, expected those of {names:?}"
    );
}

/// An `Ok` of `walk_path`, whatever its values.
pub fn expect_a_walk(what: &str, answer: Result<WalkedPath, WalkError>) -> WalkedPath {
    match answer {
        Ok(walked) => walked,
        Err(error) => panic!("{what}: expected Ok, got the error {error:?}"),
    }
}

/// `Walked(p; what; n)` of the test cases: an `Ok` of `walk_path` whose `path()` is `p`, whose
/// `links()` is `n`, and for which `what` holds. The value is returned for a case that looks
/// at more of it.
pub fn expect_walked(
    what: &str,
    answer: Result<WalkedPath, WalkError>,
    p: &str,
    names: Names,
    n: usize,
) -> WalkedPath {
    let walked = expect_a_walk(what, answer);
    assert!(
        same_bytes(walked.path(), p),
        "{what}: path() is {:?}, expected {p:?}",
        walked.path()
    );
    expect_names(what, &walked, names);
    assert_eq!(walked.links(), n, "{what}: links() of {walked:?}");
    walked
}
