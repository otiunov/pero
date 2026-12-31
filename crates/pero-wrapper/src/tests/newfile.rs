//! The opener and the result writer of 124-wrapper-links, its cases 40 to 44: no `pero`
//! process, no sender, a temporary folder.
//!
//! Every entry that a test stages is inside its own temporary folder, and every link, a
//! dangling one too, leads into the folder `outside` of that test. A picture of `outside`
//! is taken before anything is staged and compared at the end, so a test shows that nothing
//! outside the folder of the names was created, changed or removed.
//!
//! One test uses a named pipe (case 41). It makes the pipe with the command `mkfifo`, which
//! ends at once and is the one process that this module starts, and holds the pipe open
//! itself for reading and writing from before the code runs until the test ends: an open of
//! such a pipe returns at once, so no fault of the code can wait in an open. The code is
//! given at most 100 bytes, and the test never reads from the pipe.
//!
//! A test looks at a name without following a link before it reads it.

use std::error::Error;
use std::fs::File;
use std::io::{ErrorKind, Read, Write};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

use pero_platform::AtomicWriteError;

use crate::WrapperError;
use crate::newfile::{open_new, write_result};

use super::support::names;

/// What a leftover holds: 100 bytes of `z`.
pub(super) const LEFTOVER: [u8; 100] = [b'z'; 100];

/// One entry below `outside`, as a picture holds it.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Seen {
    File { bytes: Vec<u8>, names: u64 },
    Folder,
    Link(PathBuf),
    Other,
}

/// A temporary folder with the folder `attempt`, where the names are, and the folder
/// `outside`, where every link of a test leads.
pub(super) struct Place {
    _temp: tempfile::TempDir,
    pub(super) attempt: PathBuf,
    pub(super) outside: PathBuf,
    before: Vec<(PathBuf, Seen)>,
}

impl Place {
    /// `outside` holds two files of 100 bytes, `victim-log.txt` and `victim-result.txt`,
    /// and the folder `vault` with `keep.txt`. The picture is taken here.
    pub(super) fn new() -> Place {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let attempt = root.join("attempt");
        let outside = root.join("outside");
        std::fs::create_dir(&attempt).unwrap();
        std::fs::create_dir(&outside).unwrap();
        std::fs::write(outside.join("victim-log.txt"), [b'v'; 100]).unwrap();
        std::fs::write(outside.join("victim-result.txt"), [b'w'; 100]).unwrap();
        std::fs::create_dir(outside.join("vault")).unwrap();
        std::fs::write(outside.join("vault").join("keep.txt"), b"keep\n").unwrap();
        let before = picture(&outside);
        assert_eq!(before.len(), 4);
        Place {
            _temp: temp,
            attempt,
            outside,
            before,
        }
    }

    /// Puts the entry `kind` at `name`, which must be a name in `attempt`. `result` chooses
    /// the victim of the result in the place of the victim of the log.
    pub(super) fn stage(&self, kind: Staged, name: &Path, result: bool) {
        assert_eq!(name.parent(), Some(self.attempt.as_path()));
        let (victim, absent) = if result {
            ("victim-result.txt", "absent-result.txt")
        } else {
            ("victim-log.txt", "absent-log.txt")
        };
        match kind {
            Staged::Nothing => {}
            Staged::Leftover => std::fs::write(name, LEFTOVER).unwrap(),
            Staged::LinkToFile => {
                std::os::unix::fs::symlink(self.outside.join(victim), name).unwrap();
            }
            Staged::LinkToNothing => {
                std::os::unix::fs::symlink(self.outside.join(absent), name).unwrap();
            }
            Staged::LinkToFolder => {
                std::os::unix::fs::symlink(self.outside.join("vault"), name).unwrap();
            }
            Staged::SecondName => std::fs::hard_link(self.outside.join(victim), name).unwrap(),
            Staged::Folder => {
                std::fs::create_dir(name).unwrap();
                std::fs::write(name.join("inner.txt"), b"inner").unwrap();
            }
        }
    }

    /// Fails when anything below `outside` is not as it was when the place was made.
    pub(super) fn assert_outside_unchanged(&self) {
        assert_eq!(picture(&self.outside), self.before);
    }
}

/// What a test puts at a name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Staged {
    Nothing,
    /// A regular file with 100 bytes of `z`.
    Leftover,
    LinkToFile,
    LinkToNothing,
    LinkToFolder,
    /// A second name of a file of `outside`: a hard link.
    SecondName,
    /// A folder with the file `inner.txt`.
    Folder,
}

/// Every entry below `folder`, sorted by path, found without following a link.
fn picture(folder: &Path) -> Vec<(PathBuf, Seen)> {
    let mut seen = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            let found = std::fs::symlink_metadata(&path).unwrap();
            let kind = found.file_type();
            let entry = if kind.is_symlink() {
                Seen::Link(std::fs::read_link(&path).unwrap())
            } else if kind.is_dir() {
                folders.push(path.clone());
                Seen::Folder
            } else if kind.is_file() {
                Seen::File {
                    bytes: std::fs::read(&path).unwrap(),
                    names: found.nlink(),
                }
            } else {
                Seen::Other
            };
            seen.push((path, entry));
        }
    }
    seen.sort_by(|one, other| one.0.cmp(&other.0));
    seen
}

/// Fails unless `name` is a regular file with one name, and then gives its bytes. The look
/// comes first: a name that holds anything else is not read.
pub(super) fn plain_file(name: &Path) -> Vec<u8> {
    let found = std::fs::symlink_metadata(name).unwrap();
    assert!(found.file_type().is_file(), "{} is no file", name.display());
    assert_eq!(found.nlink(), 1, "{} has other names", name.display());
    std::fs::read(name).unwrap()
}

/// Fails unless nothing has the name.
pub(super) fn assert_nothing(name: &Path) {
    match std::fs::symlink_metadata(name) {
        Err(error) => assert_eq!(error.kind(), ErrorKind::NotFound),
        Ok(found) => panic!("{} is there: {:?}", name.display(), found.file_type()),
    }
}

/// Fails unless `name` is the folder that `Staged::Folder` made, with its file.
pub(super) fn assert_staged_folder(name: &Path) {
    assert!(std::fs::symlink_metadata(name).unwrap().is_dir());
    assert_eq!(names(name), ["inner.txt"]);
    assert_eq!(plain_file(&name.join("inner.txt")), b"inner");
}

/// All the bytes that the handle gives from where it stands.
pub(super) fn read_through(mut handle: &File) -> Vec<u8> {
    let mut bytes = Vec::new();
    handle.read_to_end(&mut bytes).unwrap();
    bytes
}

/// The permission bits of a file that the test creates itself in `folder`, in the ordinary
/// way: what a newly created file gets under the mode mask of this process.
fn mode_of_a_new_file(folder: &Path) -> u32 {
    let probe = folder.join("probe-of-the-test");
    drop(File::create(&probe).unwrap());
    let mode = std::fs::symlink_metadata(&probe)
        .unwrap()
        .permissions()
        .mode()
        & 0o7777;
    std::fs::remove_file(&probe).unwrap();
    mode
}

fn mode(name: &Path) -> u32 {
    std::fs::symlink_metadata(name)
        .unwrap()
        .permissions()
        .mode()
        & 0o7777
}

/// Makes a named pipe at `name` with the command `mkfifo` and opens it for reading and
/// writing. The handle is kept by the caller to the end of its test.
fn held_pipe(name: &Path) -> File {
    let status = std::process::Command::new("mkfifo")
        .arg(name)
        .stdin(std::process::Stdio::null())
        .status()
        .unwrap();
    assert!(status.success(), "mkfifo could not make {}", name.display());
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(name)
        .unwrap()
}

const EVERY_ENTRY_BUT_A_FOLDER: [Staged; 6] = [
    Staged::Nothing,
    Staged::Leftover,
    Staged::LinkToFile,
    Staged::LinkToNothing,
    Staged::LinkToFolder,
    Staged::SecondName,
];

/// Case 40 (NF1, NF2, NF3, NK1 to NK6), and the mode of a new file (NF2; finding 3 of
/// design review 1).
#[test]
fn the_opener_gives_a_new_file_whatever_has_the_name() {
    for (kind, read_only) in EVERY_ENTRY_BUT_A_FOLDER
        .into_iter()
        .map(|kind| (kind, false))
        .chain([(Staged::Leftover, true)])
    {
        let place = Place::new();
        let t = place.attempt.join(".attempt-1.log.tmp");
        place.stage(kind, &t, false);
        let old = (kind == Staged::Leftover).then(|| File::open(&t).unwrap());
        if read_only {
            std::fs::set_permissions(&t, std::fs::Permissions::from_mode(0o444)).unwrap();
        }

        let mut file = open_new(&t).unwrap_or_else(|error| panic!("{kind:?}: {error}"));
        let found = file.metadata().unwrap();
        assert!(found.file_type().is_file(), "{kind:?}");
        assert_eq!(found.len(), 0, "{kind:?}");
        assert_eq!(found.nlink(), 1, "{kind:?}");
        file.write_all(b"new").unwrap();

        assert_eq!(plain_file(&t), b"new", "{kind:?}");
        assert_eq!(mode(&t), mode_of_a_new_file(&place.attempt), "{kind:?}");
        assert_eq!(names(&place.attempt), [".attempt-1.log.tmp"], "{kind:?}");
        // The handle of the opener reads, too: the copy of a drop reads through it.
        let mut again = [0; 3];
        std::os::unix::fs::FileExt::read_exact_at(&file, &mut again, 0).unwrap();
        assert_eq!(&again, b"new");
        if let Some(old) = old {
            assert_eq!(read_through(&old), LEFTOVER);
        }
        place.assert_outside_unchanged();
    }
}

/// Case 41 (NF3, NK7, NS1; XN7): a named pipe at a temporary name is removed without an
/// open, so neither call waits.
#[test]
fn a_named_pipe_at_a_temporary_name_is_removed_and_not_opened() {
    let place = Place::new();
    let t = place.attempt.join(".attempt-1.log.tmp");
    let held = held_pipe(&t);
    drop(open_new(&t).unwrap());
    assert_eq!(plain_file(&t), b"");
    drop(held);

    let place = Place::new();
    let result = place.attempt.join("attempt-1.result.json");
    let temp = place.attempt.join(".attempt-1.result.json.tmp");
    let held = held_pipe(&temp);
    write_result(&result, &[b'r'; 100]).unwrap();
    assert_eq!(plain_file(&result), [b'r'; 100]);
    assert_nothing(&temp);
    assert_eq!(names(&place.attempt), ["attempt-1.result.json"]);
    place.assert_outside_unchanged();
    drop(held);
}

/// Case 42 (NF4, NF5).
#[test]
fn the_opener_fails_for_a_folder_and_where_no_file_can_be_created() {
    // (a) A folder has the name: the made error, and the folder stays.
    let place = Place::new();
    let t = place.attempt.join(".attempt-1.log.tmp");
    place.stage(Staged::Folder, &t, false);
    let error = open_new(&t).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::IsADirectory);
    assert_eq!(
        error.to_string(),
        format!("a folder has the temporary name {}", t.display())
    );
    assert_staged_folder(&t);
    assert_eq!(names(&place.attempt), [".attempt-1.log.tmp"]);

    // (b) The folder of the name does not exist.
    let missing = place.attempt.join("missing");
    let error = open_new(&missing.join(".attempt-1.log.tmp")).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::NotFound);
    assert_nothing(&missing);

    // (c) A regular file stands in the place of the folder of the name.
    let file = place.attempt.join("file");
    std::fs::write(&file, b"a file").unwrap();
    let error = open_new(&file.join(".attempt-1.log.tmp")).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::NotADirectory);
    assert_eq!(plain_file(&file), b"a file");

    assert_eq!(names(&place.attempt), [".attempt-1.log.tmp", "file"]);
    place.assert_outside_unchanged();
}

/// Case 43 (NS1, NS3, NS4, NK1 to NK6, NK9), and the mode of the result file (NS4; finding
/// 3 of design review 1): the result no longer goes through `pero_platform::write_atomic`,
/// whose frozen tests held the mode.
#[test]
fn the_result_writer_writes_a_plain_file_whatever_has_its_two_names() {
    let bytes = [b'r'; 300];
    let at_the_temporary_name = EVERY_ENTRY_BUT_A_FOLDER.map(|kind| (kind, true));
    let at_the_path = [
        Staged::Leftover,
        Staged::LinkToFile,
        Staged::LinkToNothing,
        Staged::LinkToFolder,
        Staged::SecondName,
    ]
    .map(|kind| (kind, false));
    for (kind, temporary) in at_the_temporary_name.into_iter().chain(at_the_path) {
        let place = Place::new();
        let result = place.attempt.join("attempt-1.result.json");
        let temp = place.attempt.join(".attempt-1.result.json.tmp");
        let staged_at = if temporary { &temp } else { &result };
        place.stage(kind, staged_at, true);
        let old = (kind == Staged::Leftover).then(|| File::open(staged_at).unwrap());

        write_result(&result, &bytes)
            .unwrap_or_else(|error| panic!("{kind:?}, {temporary}: {error}"));

        assert_eq!(plain_file(&result), bytes, "{kind:?}, {temporary}");
        assert_nothing(&temp);
        assert_eq!(mode(&result), mode_of_a_new_file(&place.attempt));
        assert_eq!(names(&place.attempt), ["attempt-1.result.json"]);
        if let Some(old) = old {
            assert_eq!(read_through(&old), LEFTOVER);
        }
        place.assert_outside_unchanged();
    }
}

/// The mode of the result file under the mode mask 022, which the processes of the tests
/// and of a daemon ordinarily have: 0o644 (NS4, 014 AW5; finding 3 of design review 1).
/// Under another mask the test compares with a file that it creates itself, as above, and
/// asserts no number.
#[test]
fn the_result_file_has_the_mode_of_a_newly_created_file() {
    let place = Place::new();
    let result = place.attempt.join("attempt-1.result.json");
    write_result(&result, b"{}").unwrap();
    let expected = mode_of_a_new_file(&place.attempt);
    assert_eq!(mode(&result), expected);
    // 0o666 without the bits of the mask: no bit beyond reading and writing.
    assert_eq!(mode(&result) & !0o666, 0);
    if expected == 0o644 {
        assert_eq!(mode(&result), 0o644);
    }

    // A leftover with another mode does not give its mode to the new file.
    let temp = place.attempt.join(".attempt-1.result.json.tmp");
    std::fs::write(&temp, LEFTOVER).unwrap();
    std::fs::set_permissions(&temp, std::fs::Permissions::from_mode(0o600)).unwrap();
    write_result(&result, b"{}").unwrap();
    assert_eq!(mode(&result), expected);
    assert_nothing(&temp);
}

/// Case 44 (NS1, NS2, NF4, NF5, NF6, NK8).
#[test]
fn the_result_writer_fails_with_the_errors_of_the_atomic_write() {
    let bytes = [b'r'; 300];

    // (a) A path without a file name.
    for path in ["/", ""] {
        match write_result(Path::new(path), &bytes) {
            Err(AtomicWriteError::NoFileName { path: named }) => {
                assert_eq!(named, Path::new(path));
            }
            other => panic!("expected NoFileName, found {other:?}"),
        }
    }

    // (b) A folder at the temporary name.
    let place = Place::new();
    let result = place.attempt.join("attempt-1.result.json");
    let temp = place.attempt.join(".attempt-1.result.json.tmp");
    place.stage(Staged::Folder, &temp, true);
    let error = write_result(&result, &bytes).unwrap_err();
    let AtomicWriteError::Create {
        temp: named,
        source,
    } = &error
    else {
        panic!("expected Create, found {error:?}");
    };
    assert_eq!(named, &temp);
    assert_eq!(source.kind(), ErrorKind::IsADirectory);
    assert_staged_folder(&temp);
    assert_nothing(&result);
    assert_eq!(names(&place.attempt), [".attempt-1.result.json.tmp"]);
    let path = result.to_str().unwrap().to_owned();
    let error = WrapperError::Write {
        path: path.clone(),
        source: error,
    };
    assert_eq!(
        error.to_string(),
        format!("cannot write the step result file {path}")
    );
    assert_eq!(
        error.source().unwrap().to_string(),
        format!("cannot create the temporary file {}", temp.display())
    );
    place.assert_outside_unchanged();

    // (c) A path in a folder that does not exist.
    let place = Place::new();
    let missing = place.attempt.join("missing");
    let error = write_result(&missing.join("attempt-1.result.json"), &bytes).unwrap_err();
    match &error {
        AtomicWriteError::Create { temp, source } => {
            assert_eq!(temp, &missing.join(".attempt-1.result.json.tmp"));
            assert_eq!(source.kind(), ErrorKind::NotFound);
        }
        other => panic!("expected Create, found {other:?}"),
    }
    assert_nothing(&missing);
    assert!(names(&place.attempt).is_empty());

    // (d) An empty folder at the path itself: the rename fails, and the file of the call
    // is removed.
    let result = place.attempt.join("attempt-1.result.json");
    let temp = place.attempt.join(".attempt-1.result.json.tmp");
    std::fs::create_dir(&result).unwrap();
    let error = write_result(&result, &bytes).unwrap_err();
    match &error {
        AtomicWriteError::Rename {
            temp: named,
            path,
            source,
        } => {
            assert_eq!(named, &temp);
            assert_eq!(path, &result);
            assert_eq!(source.kind(), ErrorKind::IsADirectory);
        }
        other => panic!("expected Rename, found {other:?}"),
    }
    assert_nothing(&temp);
    assert!(std::fs::symlink_metadata(&result).unwrap().is_dir());
    assert!(names(&result).is_empty());
    assert_eq!(names(&place.attempt), ["attempt-1.result.json"]);
    place.assert_outside_unchanged();
}
