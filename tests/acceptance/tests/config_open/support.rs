//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.
//!
//! Test targets share no code. What this file has in common with the helpers of
//! `config_secrets` (`ready`, `chain`, the provider of a case folder), of `config_sources`
//! (`dir`, `link`, `pipe`, the guard of a mode) and of `platform_open` (`as_user_0`,
//! `threaded`) is a copy.
//!
//! Three things are written beyond the words of the conventions, because the cases need them:
//!
//! - `hard` and `pipe` create the folders above their path, as `file` and `link` do: the cases
//!   8, 23 and 38 name a hard link or a named pipe as the first entry of its folder.
//! - A folder knows both of its texts, `t` and `c`. A case that says “in `c`” gets a folder
//!   whose every path starts with `c`, the main file and the spaces root included.
//! - The text of a temporary folder must be an absolute path without a control character,
//!   without a `/` at its end and without a single quote, because the tests write it between
//!   single quotes into a space file and compare it in the texts of errors. A folder that is
//!   not fails the test with a message that says so.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::Debug;
use std::fs;
use std::io::{self, ErrorKind, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::pin::pin;
use std::process::{Command, Stdio};
use std::sync::mpsc::{TryRecvError, channel};
use std::task::{Context, Poll, Waker};

use pero_acceptance::wait_for;
use pero_config::{
    Config, EnvFileSecrets, Environment, SecretProvider, SecretValue, SecretsError, SpaceScan,
    Spaces, WorkflowFile, WorkflowFileError, scan_space,
};
use pero_contracts::SpaceName;
use pero_contracts::workflow::SecretName;
use tempfile::TempDir;

pub mod pipe;
pub mod swap;

// ---------------------------------------------------------------------------------------------
// The texts of the cases
// ---------------------------------------------------------------------------------------------

/// `ONE` of the test cases. Every value is plainly made up.
pub const ONE: &str = "A=made-up-one\n";
/// `TWO` of the test cases.
pub const TWO: &str = "A=made-up-two\n";
/// `THREE` of the test cases.
pub const THREE: &str = "A=made-up-three\n";
/// `FOUR` of the test cases.
pub const FOUR: &str = "A=made-up-four\n";
/// `GOOD` of the test cases.
pub const GOOD: &str = "A=made-up-good\n";
/// `WIDE` of the test cases.
pub const WIDE: &str = "A=made-up-wide\n";

/// `TOO_MANY` of the test cases: the text of the error that the walk builds for more than 40
/// links (specification, section 4).
pub const TOO_MANY: &str = "more than 40 symbolic links on the path";

/// `MOVED` of the test cases: the text of the error of a second attempt that ended as out of
/// date (specification, section 4).
pub const MOVED: &str = "a symbolic link took the place of a part of the path while it was read";

/// What the message of a swap case adds to an answer that is the error `MOVED`: no case
/// allows it, and the cases 22 and 23 name it as the answer of a read without its second
/// attempt.
pub fn note_on(source: &io::Error) -> &'static str {
    if source.kind() == ErrorKind::Other && source.to_string() == MOVED {
        ", which is the error of a second attempt that ended as out of date (X8)"
    } else {
        ""
    }
}

/// `UNREADABLE(l)` of the test cases: the text of the error for a link that may not be read
/// (specification, section 4).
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
                 without a single quote and without a / at its end, which the space files and \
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
    /// canonical. On macOS it leads through a link, so every read there walks at least one.
    pub fn bare() -> Folder {
        Folder::make(false)
    }

    /// A new temporary folder whose text is `c`: `std::fs::canonicalize(t)`, a text without a
    /// link.
    pub fn bare_in_c() -> Folder {
        Folder::make(true)
    }

    /// “A case folder”: a new temporary folder with the file `pero.toml`, whose text is
    /// empty, and the empty folder `spaces`.
    pub fn case() -> Folder {
        Folder::make(false).with_the_main_file()
    }

    /// “In `c`. A case folder”.
    pub fn case_in_c() -> Folder {
        Folder::make(true).with_the_main_file()
    }

    fn with_the_main_file(self) -> Folder {
        file(&self.at("pero.toml"), b"", 0o644);
        dir(&self.at("spaces"));
        self
    }

    /// `<t>`, or `<c>` for a folder in `c`.
    pub fn root(&self) -> &str {
        &self.root
    }

    /// `<c>`, whatever the text of the folder is.
    pub fn c(&self) -> &str {
        &self.canonical
    }

    /// `<t>/<rest>`, byte for byte: a `/` at the end, a `//` and a `.` in `rest` stay.
    pub fn at(&self, rest: &str) -> String {
        format!("{}/{rest}", self.root)
    }

    /// `named(x, p)` of the test cases: writes the file `<t>/spaces.d/x.toml` with the one
    /// line `secrets_file = '<p>'`, and creates `<t>/spaces.d` first when it is not there.
    pub fn named(&self, x: &str, p: &str) {
        assert!(
            !p.contains('\''),
            "the secrets path {p:?} holds a single quote and cannot stand between two"
        );
        file(
            &self.at(&format!("spaces.d/{x}.toml")),
            format!("secrets_file = '{p}'\n").as_bytes(),
            0o644,
        );
    }

    /// `s` of `provider()`: `Spaces::load(&c)`, where `c` is
    /// `Config::load(Some("<t>/pero.toml"), &Environment::new(ROOTS))`. Both must succeed.
    pub fn spaces(&self) -> Spaces {
        let main = self.at("pero.toml");
        let spaces_root = self.at("spaces");
        // `ROOTS` of the test cases. Nothing looks at the three paths below `/x`.
        let roots = [
            ("PERO_DAEMON_SPACES_ROOT", spaces_root.as_str()),
            ("PERO_DAEMON_APPS_ROOT", "/x/apps"),
            ("PERO_DAEMON_DATA_ROOT", "/x/data"),
            ("PERO_DAEMON_SOCKET", "/x/pero.sock"),
        ];
        let config = match Config::load(
            Some(Path::new(&main)),
            &Environment::new(roots.iter().copied()),
        ) {
            Ok(config) => config,
            Err(error) => panic!(
                "the main file {main:?} of the case must load, and Config::load returned \
                 {error:?}: {}",
                chain(&error)
            ),
        };
        match Spaces::load(&config) {
            Ok(spaces) => spaces,
            Err(error) => panic!(
                "the spaces of the case must load, and Spaces::load returned {error:?}: {}",
                chain(&error)
            ),
        }
    }

    /// `provider()` of the test cases: `EnvFileSecrets::new(&s)`.
    pub fn provider(&self) -> EnvFileSecrets {
        EnvFileSecrets::new(&self.spaces())
    }

    /// `names(x)` of the test cases, with a new provider.
    pub fn names(&self, x: &str) -> Names {
        names_of(&self.provider(), x)
    }

    /// `fetch(x, [N, …])` of the test cases, with a new provider.
    pub fn fetch(&self, x: &str, names: &[&str]) -> Fetched {
        fetch_of(&self.provider(), x, names)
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
         the temporary folder does not keep modes. The acceptance tests of 136-config-open need \
         a temporary folder on a volume that keeps them: point TMPDIR to a folder on a local \
         volume"
    );
}

/// `file(p, bytes, m)` of the test cases: creates the file `p` with these bytes and the
/// folders above it, sets its mode to `m`, reads the mode back and fails when it is not `m`.
pub fn file(path: &str, bytes: &[u8], mode: u32) {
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

/// `hard(p, entry)` of the test cases: `std::fs::hard_link(entry, p)`, with the folders above
/// `p` created.
pub fn hard(path: &str, entry: &str) {
    dir_above(path);
    if let Err(error) = fs::hard_link(entry, path) {
        panic!("cannot make the hard link {path:?} of {entry:?}: {error}");
    }
}

/// `pipe(p)` of the test cases: runs the command `mkfifo` with `p` through
/// `std::process::Command`, checks that it succeeded and sets the mode `0o600`. The folders
/// above `p` are created. The acceptance crate has no `unsafe`, so it cannot make a named pipe
/// itself; `mkfifo` ends at once, and `status` runs it to its end and collects it. Nothing
/// opens the pipe here: asking for its mode does not.
pub fn pipe(path: &str) {
    dir_above(path);
    let status = match Command::new("mkfifo")
        .arg(path)
        .stdin(Stdio::null())
        .status()
    {
        Ok(status) => status,
        Err(error) => {
            panic!("cannot run mkfifo, which the case needs for the named pipe {path:?}: {error}")
        }
    };
    assert!(
        status.success(),
        "mkfifo {path:?} ended with {status}: the case cannot make its named pipe"
    );
    set_mode(path, 0o600);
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

/// `std::fs::remove_dir` of an empty folder of a test, in its own temporary folder.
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
// The secrets read
// ---------------------------------------------------------------------------------------------

/// The answer of `names`.
pub type Names = Result<BTreeSet<SecretName>, SecretsError>;

/// The answer of `fetch`.
pub type Fetched = Result<BTreeMap<SecretName, SecretValue>, SecretsError>;

/// `ready(future)` of the test cases: one poll with a context made of
/// `std::task::Waker::noop()`, and the future must be ready (S7). There is no runtime.
pub fn ready<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    match future.as_mut().poll(&mut context) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the future is not ready at its first poll"),
    }
}

/// A space name of a test.
pub fn space_name(name: &str) -> SpaceName {
    match SpaceName::new(name) {
        Ok(name) => name,
        Err(error) => panic!("the test names a space that cannot exist: {error}"),
    }
}

/// A secret name of a test.
pub fn secret(name: &str) -> SecretName {
    match SecretName::new(name) {
        Ok(name) => name,
        Err(error) => panic!("the test names a secret that cannot exist: {error}"),
    }
}

/// `names(x)` of the test cases with this provider: one poll of `names`.
pub fn names_of(provider: &EnvFileSecrets, x: &str) -> Names {
    ready(provider.names(&space_name(x)))
}

/// `fetch(x, [N, …])` of the test cases with this provider: one poll of `fetch`, with the
/// names built by `SecretName::new`.
pub fn fetch_of(provider: &EnvFileSecrets, x: &str, names: &[&str]) -> Fetched {
    let names: Vec<SecretName> = names.iter().map(|name| secret(name)).collect();
    ready(provider.fetch(&space_name(x), &names))
}

/// The answer of a `fetch` with the values exposed, so that a message can show them: every
/// value of a test is plainly made up, and `Debug` of a `SecretValue` shows none.
pub fn exposed(result: &Fetched) -> Result<BTreeMap<String, String>, &SecretsError> {
    match result {
        Ok(found) => Ok(found
            .iter()
            .map(|(name, value)| (name.as_str().to_owned(), value.expose().to_owned()))
            .collect()),
        Err(error) => Err(error),
    }
}

/// Whether an answer of `fetch(x, [A])` “gives `v`”: it is `Ok`, its one key is `A`, and
/// `expose()` of the value is `v`.
pub fn is_value(result: &Fetched, value: &str) -> bool {
    match result {
        Ok(found) => {
            found.len() == 1
                && found
                    .iter()
                    .all(|(name, found)| name.as_str() == "A" && found.expose() == value)
        }
        Err(_) => false,
    }
}

/// “Gives `v`” of the test cases.
pub fn expect_gives(what: &str, result: Fetched, value: &str) {
    assert!(
        is_value(&result, value),
        "{what}: expected the one name A with the value {value:?}, got {:?}",
        exposed(&result)
    );
}

/// “The name `A`” of the test cases: the answer of `names` is `Ok` and holds exactly `A`.
pub fn expect_the_name_a(what: &str, result: Names) {
    match result {
        Ok(found) => assert_eq!(
            found,
            BTreeSet::from([secret("A")]),
            "{what}: the names of the space"
        ),
        Err(error) => panic!(
            "{what}: expected the name A, got {error:?}: {}",
            chain(&error)
        ),
    }
}

/// The parts of a `SecretsError::Read`; any other result fails the test.
fn read_error<T: Debug>(
    what: &str,
    result: Result<T, SecretsError>,
    x: &str,
    p: &str,
) -> io::Error {
    match result {
        Err(SecretsError::Read {
            space,
            file,
            source,
        }) => {
            assert_eq!(
                (space.as_str(), file.as_str()),
                (x, p),
                "{what}: the space and the file of SecretsError::Read, whose source is {source:?}"
            );
            source
        }
        other => {
            panic!("{what}: expected SecretsError::Read for the file {p:?}, got {other:?}")
        }
    }
}

/// `Read(x, p, K)` of the test cases: `SecretsError::Read` with the space `x`, the file `p`
/// and a source whose `kind()` is `K`. The text of such a source is never compared.
pub fn expect_read<T: Debug>(
    what: &str,
    result: Result<T, SecretsError>,
    x: &str,
    p: &str,
    kind: ErrorKind,
) {
    let source = read_error(what, result, x, p);
    assert_eq!(
        source.kind(),
        kind,
        "{what}: the kind of the source, which is {source:?}"
    );
}

/// `ReadText(x, p, text)` of the test cases: `SecretsError::Read` with a source whose kind is
/// `Other` and whose `to_string()` is exactly the text.
pub fn expect_read_text<T: Debug>(
    what: &str,
    result: Result<T, SecretsError>,
    x: &str,
    p: &str,
    text: &str,
) {
    let source = read_error(what, result, x, p);
    assert_eq!(
        (source.kind(), source.to_string().as_str()),
        (ErrorKind::Other, text),
        "{what}: the kind and the text of the source, which is {source:?}"
    );
}

/// `ReadDenied(x, p, text)` of the test cases: `SecretsError::Read` with a source whose kind
/// is `PermissionDenied` and whose `to_string()` is exactly the text.
pub fn expect_read_denied<T: Debug>(
    what: &str,
    result: Result<T, SecretsError>,
    x: &str,
    p: &str,
    text: &str,
) {
    let source = read_error(what, result, x, p);
    assert_eq!(
        (source.kind(), source.to_string().as_str()),
        (ErrorKind::PermissionDenied, text),
        "{what}: the kind and the text of the source, which is {source:?}"
    );
}

/// Whether a result is `NotAFile(x, p)`.
pub fn is_not_a_file<T>(result: &Result<T, SecretsError>, x: &str, p: &str) -> bool {
    matches!(
        result,
        Err(SecretsError::NotAFile { space, file }) if space.as_str() == x && file == p
    )
}

/// `NotAFile(x, p)` of the test cases.
pub fn expect_not_a_file<T: Debug>(what: &str, result: Result<T, SecretsError>, x: &str, p: &str) {
    assert!(
        is_not_a_file(&result, x, p),
        "{what}: expected SecretsError::NotAFile for the space {x} and the file {p:?}, got \
         {result:?}"
    );
}

/// Whether a result is `OpenToOthers(x, p, m)`.
pub fn is_open_to_others<T>(result: &Result<T, SecretsError>, x: &str, p: &str, m: u32) -> bool {
    matches!(
        result,
        Err(SecretsError::OpenToOthers { space, file, mode })
            if space.as_str() == x && file == p && *mode == m
    )
}

/// `OpenToOthers(x, p, m)` of the test cases.
pub fn expect_open_to_others<T: Debug>(
    what: &str,
    result: Result<T, SecretsError>,
    x: &str,
    p: &str,
    m: u32,
) {
    assert!(
        is_open_to_others(&result, x, p, m),
        "{what}: expected SecretsError::OpenToOthers for the space {x}, the file {p:?} and the \
         mode {m:04o}, got {result:?}"
    );
}

// ---------------------------------------------------------------------------------------------
// The read of a workflow file
// ---------------------------------------------------------------------------------------------

/// The answer of `WorkflowFile::read`.
pub type Bytes = Result<Vec<u8>, WorkflowFileError>;

/// `scan(f)` of the test cases: `scan_space(f)`, which must return `Ok`.
pub fn scan(folder: &str) -> SpaceScan {
    match scan_space(folder) {
        Ok(scan) => scan,
        Err(error) => panic!(
            "the scan of {folder:?} must succeed, and it failed with {error:?}: {}",
            chain(&error)
        ),
    }
}

/// `kept(s, p)` of the test cases: a clone of the `WorkflowFile` of the scan whose `path()` is
/// the text `p`; the test fails when there is none.
pub fn kept(scan: &SpaceScan, p: &str) -> WorkflowFile {
    match scan.files().iter().find(|file| file.path() == p) {
        Some(file) => file.clone(),
        None => panic!(
            "the scan has no file {p:?}; its files are {:?}",
            scan.files()
                .iter()
                .map(WorkflowFile::path)
                .collect::<Vec<_>>()
        ),
    }
}

/// An answer of a read for a message: the error, or the bytes when they are few, so that a
/// message never prints a megabyte.
pub fn short(result: &Bytes) -> String {
    match result {
        Ok(bytes) if bytes.len() <= 64 => format!("Ok({:?})", String::from_utf8_lossy(bytes)),
        Ok(bytes) => format!("Ok with {} bytes", bytes.len()),
        Err(error) => format!("{error:?}"),
    }
}

/// Whether a read gave exactly these bytes.
pub fn is_bytes(result: &Bytes, expected: &[u8]) -> bool {
    matches!(result, Ok(found) if found == expected)
}

/// The bytes of a read that must be `Ok`.
pub fn expect_bytes(what: &str, result: Bytes, expected: &[u8]) {
    assert!(
        is_bytes(&result, expected),
        "{what}: expected the {} bytes {:?}, got {}",
        expected.len(),
        String::from_utf8_lossy(&expected[..expected.len().min(64)]),
        short(&result)
    );
}

/// The source of a `WorkflowFileError::Read` with this path; any other result fails the test.
fn workflow_read_error(what: &str, result: Bytes, p: &str) -> io::Error {
    match result {
        Err(WorkflowFileError::Read { path, source }) => {
            assert_eq!(
                path, p,
                "{what}: the path of WorkflowFileError::Read, whose source is {source:?}"
            );
            source
        }
        other => panic!(
            "{what}: expected WorkflowFileError::Read for {p:?}, got {}",
            short(&other)
        ),
    }
}

/// `WRead(p, K)` of the test cases: `WorkflowFileError::Read` with the path `p` and a source
/// of the kind `K`.
pub fn expect_wread(what: &str, result: Bytes, p: &str, kind: ErrorKind) {
    let source = workflow_read_error(what, result, p);
    assert_eq!(
        source.kind(),
        kind,
        "{what}: the kind of the source, which is {source:?}"
    );
}

/// `WReadText(p, text)` of the test cases: `WorkflowFileError::Read` with a source of the
/// kind `Other` and exactly that text.
pub fn expect_wread_text(what: &str, result: Bytes, p: &str, text: &str) {
    let source = workflow_read_error(what, result, p);
    assert_eq!(
        (source.kind(), source.to_string().as_str()),
        (ErrorKind::Other, text),
        "{what}: the kind and the text of the source, which is {source:?}"
    );
}

/// Whether a read is `WNotAFile(p)`.
pub fn is_wnot_a_file(result: &Bytes, p: &str) -> bool {
    matches!(result, Err(WorkflowFileError::NotAFile { path }) if path == p)
}

/// `WNotAFile(p)` of the test cases.
pub fn expect_wnot_a_file(what: &str, result: Bytes, p: &str) {
    assert!(
        is_wnot_a_file(&result, p),
        "{what}: expected WorkflowFileError::NotAFile for {p:?}, got {}",
        short(&result)
    );
}

/// `WTooLarge(p, n)` of the test cases.
pub fn expect_wtoo_large(what: &str, result: Bytes, p: &str, n: usize) {
    match result {
        Err(WorkflowFileError::TooLarge { path, limit }) => {
            assert_eq!(
                (path.as_str(), limit),
                (p, n),
                "{what}: the path and the limit of WorkflowFileError::TooLarge"
            );
        }
        other => panic!(
            "{what}: expected WorkflowFileError::TooLarge for {p:?} with the limit {n}, got {}",
            short(&other)
        ),
    }
}

// ---------------------------------------------------------------------------------------------
// Errors, users, threads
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

/// `as_user_0(N, what)` of the test cases: when `me` is 0, the case writes one line directly
/// to `std::io::stderr()`. Then the case goes on and checks what its row names for the user
/// 0. For an ordinary user nothing is written (T7).
pub fn as_user_0(case: u32, what: &str) {
    if me() == 0 {
        say(&format!(
            "config_open: case {case}, run as the user id 0, did not check: {what}"
        ));
    }
}

/// `threaded(call)` of the test cases: the call runs on a new thread, which sends the result
/// through a channel, and the test polls the channel with `wait_for`, one `try_recv` a poll.
///
/// The thread is never joined: a read that waited in the open of a named pipe would wait for
/// a writer that may never come, and a join would wait with it. The watchdog of `wait_for`
/// then ends the test as a failure, and the waiting thread ends with the test process. A
/// channel that closes without a result fails the test at once.
pub fn threaded<T: Send + 'static>(what: &str, call: impl FnOnce() -> T + Send + 'static) -> T {
    let (sender, receiver) = channel::<T>();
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
