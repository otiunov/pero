//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.
//!
//! Test targets share no code. What this file has in common with the helpers of
//! `config_sources` (`dir`, `link`, the guard of a mode) and of `config_open` (the folder with
//! its two texts, `put`, the tree, `chain`, `say`, `as_user_0`) is a copy.
//!
//! Three things are written beyond the words of the conventions:
//!
//! - A folder knows both of its texts, `t` and `c`. A case that says “in `c`” gets a folder
//!   whose every path starts with `c`.
//! - The text of a temporary folder must be an absolute path without a control character,
//!   without a `/` at its end and without a single quote, because the tests compare it in the
//!   texts of errors and case 30 writes it between single quotes into a space file. A folder
//!   that is not fails the test with a message that says so.
//! - `as_user_0` writes its line for every user that it is called for, with the id of that
//!   user. A case calls it only where it found that it cannot check what it is for: as the
//!   user id 0 the line is exactly the one of the conventions, and for another user whom a
//!   mode does not stop, or who owns `/bin/sh`, the line names that user, so that no such case
//!   passes in silence.

use std::error::Error;
use std::fmt::Debug;
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use tempfile::TempDir;

pub mod answers;
pub mod secrets;
pub mod swap;

// ---------------------------------------------------------------------------------------------
// The texts of the cases
// ---------------------------------------------------------------------------------------------

/// `TOO_MANY` of the test cases: the text of the error that a walk builds for more than 40
/// links on the way from `/` (specification, section 4.3).
pub const TOO_MANY: &str = "more than 40 symbolic links on the path";

/// `CHANGED` of the test cases: the text of the refusal of a call whose two attempts were both
/// out of date (specification, E4 and section 4.3).
pub const CHANGED: &str = "a symbolic link changed during each of the two attempts to read it";

/// `TOO_MANY_KEPT` of the test cases: the text of the error of an attempt that read more than
/// 10 000 links (specification, E6 and section 4.3).
pub const TOO_MANY_KEPT: &str = "more than 10000 symbolic links were read";

/// `UNREADABLE(l)` of the test cases: the text of the error for a link that may not be read
/// (specification, section 4.3).
pub fn unreadable(link: &str) -> String {
    format!("the symbolic link {link} may not be read by the user of the daemon")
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
                text.starts_with('/')
                    && !text.ends_with('/')
                    && !text.contains('\'')
                    && !text.chars().any(char::is_control),
                "the temporary folder {text:?} is no absolute path without a control character, \
                 without a single quote and without a / at its end, which the expected texts of \
                 the tests and the space file of case 30 rely on"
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
    /// link and makes its end check.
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
         the temporary folder does not keep modes. The acceptance tests of 137-config-scan-links \
         need a temporary folder on a volume that keeps them: point TMPDIR to a folder on a \
         local volume"
    );
}

/// `file(p, bytes)` of the test cases: creates the file `p` with these bytes and the folders
/// above it, with the mode `0o644`, which is read back.
pub fn file(path: &str, bytes: &[u8]) {
    file_of_the_mode(path, bytes, 0o644);
}

/// A file as `file` makes it, with another mode: the secrets file of case 30.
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
    rename(&next, path);
}

/// `std::fs::rename` of an entry of a test; panics when that fails.
pub fn rename(from: &str, to: &str) {
    if let Err(error) = fs::rename(from, to) {
        panic!("cannot rename {from:?} to {to:?}: {error}");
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

/// One entry of “the tree”: its path below the folder, its kind, its mode, and for a link its
/// text.
pub type TreeEntry = (String, &'static str, u32, Option<String>);

/// “The tree” of the test cases: the list of every entry below a folder, each with its path,
/// its kind, its mode, and for a link its text; sorted. No link is followed.
pub fn tree(folder: &str) -> Vec<TreeEntry> {
    fn walk(root: &str, folder: &str, found: &mut Vec<TreeEntry>) {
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
            let kind = about.file_type();
            let (kind, text) = if kind.is_symlink() {
                let text = match fs::read_link(&path) {
                    Ok(text) => text.to_string_lossy().into_owned(),
                    Err(error) => panic!("cannot read the link {path:?}: {error}"),
                };
                ("a symbolic link", Some(text))
            } else if kind.is_dir() {
                ("a folder", None)
            } else if kind.is_file() {
                ("a regular file", None)
            } else {
                ("an entry of another kind", None)
            };
            found.push((
                path[root.len()..].to_owned(),
                kind,
                about.permissions().mode() & 0o7777,
                text,
            ));
            if about.is_dir() {
                walk(root, &path, found);
            }
        }
    }

    let mut found = Vec::new();
    walk(folder, folder, &mut found);
    found.sort();
    found
}

// ---------------------------------------------------------------------------------------------
// Errors, users
// ---------------------------------------------------------------------------------------------

/// “The chain” of the test cases: the `Display` text of the error followed, for every source
/// in turn, by `: ` and the `Display` text of the source.
pub fn chain(error: &dyn Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}

/// The chain of a result that must be an error.
pub fn chain_of<T: Debug, E: Error>(what: &str, result: &Result<T, E>) -> String {
    match result {
        Err(error) => chain(error),
        Ok(found) => panic!("{what}: expected an error, got {found:?}"),
    }
}

/// Writes one line directly to `std::io::stderr()`, with `writeln!` and not with `eprintln!`,
/// whose output the test runner holds back for a passing test.
pub fn say(line: &str) {
    let _ = writeln!(io::stderr(), "{line}");
}

/// `me` of the test cases.
pub fn me() -> u32 {
    pero_platform::current_uid()
}

/// `as_user_0(N, what)` of the test cases: the case writes one line directly to
/// `std::io::stderr()` and then goes on and checks what its row names for that user (T9).
///
/// A case calls this only where it found that it cannot check what it is for. As the user id
/// 0 the line is exactly `config_links: case N, run as the user id 0, did not check: <what>`.
/// For any other user in that position the same line names that user id.
pub fn as_user_0(case: u32, what: &str) {
    say(&format!(
        "config_links: case {case}, run as the user id {}, did not check: {what}",
        me()
    ));
}
