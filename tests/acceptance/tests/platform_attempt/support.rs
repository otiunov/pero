//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.
//!
//! Test targets share no code (specification, D13). What this file has in common with the
//! helpers of `platform_walk` (the folder with its two texts, `dir`, `file`, `link`, `put`, the
//! guard of a mode, `say`) is a copy, and so is `support/mounts.rs`.
//!
//! Three things are written beyond the words of the conventions:
//!
//! - A folder knows both of its texts, `t` and `c`. A case that says “in `c`” gets a folder
//!   whose every path starts with `c`.
//! - The text of a temporary folder must be an absolute path without a `/` at its end, because
//!   the tests compare it in the texts of errors and in walked paths. A folder that is not
//!   fails the test with a message that says so.
//! - “What the call asked” of an error is compared byte for byte, as a path: the field `path`
//!   of `AttemptError` is a `PathBuf`, and two values of `Path` that differ only in a `/` at
//!   the end or in a part `.` are equal for `==`.

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fmt::Debug;
use std::fs;
use std::io::{self, ErrorKind, Write as _};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::Path;

use pero_platform::{AttemptError, EntryKind, Found, Place, WalkAttempt};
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
    say(&format!(
        "platform_attempt: case {case} did not run: {reason}"
    ));
}

/// A case that can show a part: one line, and the case goes on (T3).
pub fn did_not_check(case: u32, what: &str) {
    say(&format!(
        "platform_attempt: case {case} did not check: {what}"
    ));
}

/// The line of a case that depends on who runs it, written as the user id 0, for whom no mode
/// closes a folder (T9).
pub fn as_user_0(case: u32, what: &str) {
    say(&format!(
        "platform_attempt: case {case}, run as the user id 0, did not check: {what}"
    ));
}

/// The reason of the cases 9 and 22.
pub const TELLS_CASE_APART: &str = "the volume of the temporary folder tells case apart";

/// The reason of the cases 10, 13, 23 and 26.
pub const NO_SECOND_PATH: &str = "the temporary folder has no second path";

/// What the cases 13, 25 and 26 do not check on a volume that gives a file number again.
pub const NUMBER_AGAIN: &str = "the volume gives a file number again, so a link after the \
                                fortieth that went there and back can pass";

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
    /// canonical. On macOS it leads through a link, so every attempt there reads at least one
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
         the temporary folder does not keep modes. The acceptance tests of \
         033-platform-link-attempt need a temporary folder on a volume that keeps them: point \
         TMPDIR to a folder on a local volume"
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

/// A file of `size` bytes, as `file` makes it: “n bytes” of the swap cases.
pub fn file_of_the_size(path: &str, size: usize) {
    file(path, &vec![b'#'; size]);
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

/// `remove(p)` of the test cases: `std::fs::remove_file` of a file or a link of a test, in its
/// own temporary folder.
pub fn remove(path: &str) {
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

/// “Under a guard”: sets the mode of an entry, and reads it back, until the returned guard is
/// dropped, which gives the entry the mode that it had before. A test keeps the result of the
/// call under test, drops the guard and only then checks the result (T9).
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

/// Makes `file(<folder>/casecheck, b"")` and asks `std::fs::symlink_metadata` for
/// `<folder>/CASECHECK`: whether the volume of the folder takes the two spellings for one name
/// (the cases 9 and 22).
pub fn ignores_case(folder: &Folder) -> bool {
    file(&folder.at("casecheck"), b"");
    fs::symlink_metadata(folder.at("CASECHECK")).is_ok()
}

/// *The volume gives a number again* of the conventions, asked in the new folder `own`, which
/// the function makes: `link(p, "a")`, and then 100 times a `put`, of `put(p, "b")` and
/// `put(p, "a")` in turn, with `ino()` of `std::fs::symlink_metadata(p)` noted at the start
/// and after every `put`. The volume gives a number again when two of the 101 noted numbers
/// are the same.
///
/// It is a heuristic (specification, section 7): a file system that gives a number again only
/// after more than 100 replacements is read as one that never does.
pub fn gives_a_number_again(own: &str) -> bool {
    let number_of = |path: &str| match fs::symlink_metadata(path) {
        Ok(about) => about.ino(),
        Err(error) => panic!("cannot ask for the file number of the link {path:?}: {error}"),
    };
    dir(own);
    let p = format!("{own}/p");
    link(&p, "a");
    let mut noted = BTreeSet::new();
    noted.insert(number_of(&p));
    for turn in 0..100 {
        put(&p, if turn % 2 == 0 { "b" } else { "a" });
        noted.insert(number_of(&p));
    }
    noted.len() < 101
}

// ---------------------------------------------------------------------------------------------
// The fill
// ---------------------------------------------------------------------------------------------

/// The links of the fill: `f00` to `f40`.
pub const FILL_LINKS: usize = 41;

/// The name of a link of the fill.
pub fn fill_name(index: usize) -> String {
    format!("f{index:02}")
}

/// *The fill* of the conventions, below the folder `b`: `file(b/fill/target, b"#")` and the 41
/// links `link(b/fill/f00, "target")` to `link(b/fill/f40, "target")`.
pub fn make_the_fill(b: &str) {
    file(&format!("{b}/fill/target"), b"#");
    for index in 0..FILL_LINKS {
        link(&format!("{b}/fill/{}", fill_name(index)), "target");
    }
}

/// An attempt *walks the fill* of a case in `c`: `walk(c/fill/f00)` to `walk(c/fill/f40)` in
/// that order, each of which must be `Place(c/fill/target; 1)` and `File`. After that the
/// attempt has at least 41 records, 40 of them held, and no link that it reads for the first
/// time later is held.
pub fn walk_the_fill_in_c(what: &str, attempt: &mut WalkAttempt, c: &str) {
    let target = format!("{c}/fill/target");
    for index in 0..FILL_LINKS {
        let path = format!("{c}/fill/{}", fill_name(index));
        expect_file(
            &format!("{what}: the fill: walk({path:?})"),
            attempt.walk(&path),
            &target,
            1,
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Answers
// ---------------------------------------------------------------------------------------------

/// The answer of `walk` and of `entry`.
pub type Answer = Result<(Place, Found), AttemptError>;

/// Whether a path has exactly the bytes of a text. Two values of `Path` that differ only in a
/// `/` at the end or in a part `.` are equal for `==`, and a walked path has neither.
pub fn same_bytes(path: &Path, text: &str) -> bool {
    path.as_os_str().as_bytes() == text.as_bytes()
}

/// The field `path` of an error: what the call asked, byte for byte.
fn expect_asked(what: &str, path: &Path, asked: &str) {
    assert!(
        same_bytes(path, asked),
        "{what}: the field `path` of the error is {path:?}, expected what the call asked, \
         {asked:?}"
    );
}

/// An `Ok` of `walk` or of `entry`, whatever its values.
pub fn expect_ok(what: &str, answer: Answer) -> (Place, Found) {
    match answer {
        Ok(answer) => answer,
        Err(error) => panic!("{what}: expected Ok, got the error {error:?}"),
    }
}

/// `Place(p; n)` of the test cases: an `Ok` whose place has a `path()` with exactly the bytes
/// of `p` and `links()` equal to `n`.
pub fn expect_place(what: &str, answer: Answer, p: &str, n: usize) -> (Place, Found) {
    let (place, found) = expect_ok(what, answer);
    assert!(
        same_bytes(place.path(), p),
        "{what}: path() of the place is {:?}, expected {p:?}",
        place.path()
    );
    assert_eq!(place.links(), n, "{what}: links() of the place {place:?}");
    (place, found)
}

/// `File` of the test cases, about a `Found`: `is_file()` is true, `is_folder()` is false and
/// `kind` is `None`.
pub fn is_a_file(found: &Found) -> bool {
    found.is_file() && !found.is_folder() && found.kind.is_none()
}

/// `Folder` of the test cases, about a `Found`: `is_folder()` is true, `is_file()` is false
/// and `kind` is `Some(EntryKind::Folder)`.
pub fn is_a_folder(found: &Found) -> bool {
    found.is_folder() && !found.is_file() && found.kind == Some(EntryKind::Folder)
}

/// `Place(p; n)`, `File`.
pub fn expect_file(what: &str, answer: Answer, p: &str, n: usize) -> (Place, Found) {
    let (place, found) = expect_place(what, answer, p, n);
    assert!(
        is_a_file(&found),
        "{what}: expected File, which is is_file(), not is_folder() and the kind None; got \
         is_file() {}, is_folder() {} and {found:?}",
        found.is_file(),
        found.is_folder()
    );
    (place, found)
}

/// `Place(p; n)`, `Folder`.
pub fn expect_folder(what: &str, answer: Answer, p: &str, n: usize) -> (Place, Found) {
    let (place, found) = expect_place(what, answer, p, n);
    assert!(
        is_a_folder(&found),
        "{what}: expected Folder, which is is_folder(), not is_file() and the kind \
         Some(EntryKind::Folder); got is_file() {}, is_folder() {} and {found:?}",
        found.is_file(),
        found.is_folder()
    );
    (place, found)
}

/// `Io(K)` of the test cases: `AttemptError::Io` whose `source` has the kind `K`, with `path`
/// as the call asked. The text of the system is never compared.
pub fn expect_io<T: Debug>(
    what: &str,
    answer: Result<T, AttemptError>,
    asked: &str,
    kind: ErrorKind,
) {
    match answer {
        Err(AttemptError::Io { path, source }) => {
            assert_eq!(
                source.kind(),
                kind,
                "{what}: the kind of the source {source:?}"
            );
            expect_asked(what, &path, asked);
        }
        other => panic!("{what}: expected Io with a source of the kind {kind:?}, got {other:?}"),
    }
}

/// `IoAs(q)` of the test cases: `AttemptError::Io` whose `source` has the kind of the error
/// that the test's own `std::fs::symlink_metadata(q)` gives, which must be an error.
pub fn expect_io_as<T: Debug>(what: &str, answer: Result<T, AttemptError>, asked: &str, q: &str) {
    let kind = match fs::symlink_metadata(q) {
        Err(error) => error.kind(),
        Ok(about) => panic!(
            "{what}: the test's own std::fs::symlink_metadata({q:?}) must fail, and it answered \
             {about:?}"
        ),
    };
    expect_io(what, answer, asked, kind);
}

/// `AttemptError::NotAbsolute` with the text as `path`. The error is returned for a case that
/// looks at its message.
pub fn expect_not_absolute<T: Debug>(
    what: &str,
    answer: Result<T, AttemptError>,
    asked: &str,
) -> AttemptError {
    match answer {
        Err(AttemptError::NotAbsolute { path }) => {
            expect_asked(what, &path, asked);
            AttemptError::NotAbsolute { path }
        }
        other => panic!("{what}: expected NotAbsolute, got {other:?}"),
    }
}

/// `AttemptError::TooManyLinks` with `path` as the call asked. The error is returned for a
/// case that looks at its message.
pub fn expect_too_many_links<T: Debug>(
    what: &str,
    answer: Result<T, AttemptError>,
    asked: &str,
) -> AttemptError {
    match answer {
        Err(AttemptError::TooManyLinks { path }) => {
            expect_asked(what, &path, asked);
            AttemptError::TooManyLinks { path }
        }
        other => panic!("{what}: expected TooManyLinks, got {other:?}"),
    }
}

/// `AttemptError::TooManyKept` with this `bound` and with `path` as the call asked. The error
/// is returned for a case that looks at its message.
pub fn expect_too_many_kept<T: Debug>(
    what: &str,
    answer: Result<T, AttemptError>,
    asked: &str,
    expected: usize,
) -> AttemptError {
    match answer {
        Err(AttemptError::TooManyKept { path, bound }) => {
            assert_eq!(bound, expected, "{what}: the field `bound` of the error");
            expect_asked(what, &path, asked);
            AttemptError::TooManyKept { path, bound }
        }
        other => panic!("{what}: expected TooManyKept with the bound {expected}, got {other:?}"),
    }
}

/// `AttemptError::NotAName` with the walked path of the place as `folder` and the name as it
/// was given.
pub fn expect_not_a_name<T: Debug>(
    what: &str,
    answer: Result<T, AttemptError>,
    expected_folder: &str,
    expected_name: &OsStr,
) {
    match answer {
        Err(AttemptError::NotAName { folder, name }) => {
            assert!(
                same_bytes(&folder, expected_folder),
                "{what}: the field `folder` of the error is {folder:?}, expected the walked path \
                 of the place, {expected_folder:?}"
            );
            assert_eq!(
                name.as_bytes(),
                expected_name.as_bytes(),
                "{what}: the field `name` of the error is not the name as it was given"
            );
        }
        other => panic!("{what}: expected NotAName with the name {expected_name:?}, got {other:?}"),
    }
}

/// `AttemptError::OtherAttempt` whose `place` is the walked path of the place that was given.
/// The error is returned for a case that looks at its message.
pub fn expect_other_attempt<T: Debug>(
    what: &str,
    answer: Result<T, AttemptError>,
    expected: &str,
) -> AttemptError {
    match answer {
        Err(AttemptError::OtherAttempt { place }) => {
            assert!(
                same_bytes(&place, expected),
                "{what}: the field `place` of the error is {place:?}, expected the walked path \
                 of the place that was given, {expected:?}"
            );
            AttemptError::OtherAttempt { place }
        }
        other => panic!("{what}: expected OtherAttempt, got {other:?}"),
    }
}
