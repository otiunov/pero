//! Helpers shared by the test modules of this target: the conventions of `test-cases.md`
//! (“Conventions of all acceptance cases”, “Conventions of cases 1 to 17”).
//!
//! Every folder, file, link and pipe that a helper makes is inside the temporary folder of
//! its case, and every link leads into the folder `outside` of that case (XN9). The one
//! process that a helper starts is the command `mkfifo` of case 6, which ends at once (XN2,
//! XN7). Nothing here reads a name before it has looked at it without following a link
//! (XN8).

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Read as _, Seek as _, SeekFrom};
use std::os::unix::fs::{FileTypeExt as _, MetadataExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use pero_contracts::Timestamp;
use pero_contracts::step_log::{LogEntry, LogGap, LogHeader, LogPosition, LogStream, encode_line};
use pero_wrapper::LogFile;
use tempfile::TempDir;

/// `HEADER`: the 11 bytes `pero-log 1` and a line feed.
pub const HEADER: &[u8] = b"pero-log 1\n";

/// `SMALL`: 65 536, the smallest cap.
pub const SMALL: u64 = 65_536;

/// T0 of the test cases: `2026-12-25T03:00:00.000Z`.
pub fn t0() -> Timestamp {
    match "2026-12-25T03:00:00.000Z".parse() {
        Ok(timestamp) => timestamp,
        Err(error) => panic!("T0 is not a timestamp: {error}"),
    }
}

/// “T0 + i ms”.
fn t0_plus_ms(i: u64) -> Timestamp {
    let millis = t0().as_unix_millis() + i64::try_from(i).unwrap();
    Timestamp::from_unix_millis(millis).unwrap()
}

/// Bytes as text, for the message of a failed comparison.
pub fn shown(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    if text.len() > 200 {
        let start: String = text.chars().take(200).collect();
        format!("{start:?}… ({} bytes)", bytes.len())
    } else {
        format!("{text:?}")
    }
}

/// Compares bytes. When they differ, the message names the first byte that differs and shows
/// the two texts from there.
#[track_caller]
pub fn assert_bytes(actual: &[u8], expected: &[u8]) {
    if actual == expected {
        return;
    }
    let same = actual
        .iter()
        .zip(expected)
        .take_while(|(left, right)| left == right)
        .count();
    panic!(
        "the bytes are {} long, expected {}; they differ from the byte {same} on: {} against the expected {}",
        actual.len(),
        expected.len(),
        shown(&actual[same..]),
        shown(&expected[same..])
    );
}

// The entries, the note and the header.

/// `entry(i, n)`: a line of output of exactly `n` bytes with its line feed, for the time
/// T0 + i ms, the stream `Out` when i is even and `Err` when it is odd, not continued, with
/// a text of `n − 30` bytes, all of them the lower-case letter with the number `i mod 26`.
pub fn entry(i: u64, n: usize) -> Vec<u8> {
    assert!(n >= 30, "an entry has 30 bytes at least, not {n}");
    let stream = if i % 2 == 0 {
        LogStream::Out
    } else {
        LogStream::Err
    };
    let letter = char::from(b'a' + u8::try_from(i % 26).unwrap());
    let text = letter.to_string().repeat(n - 30);
    let mut out = Vec::new();
    encode_line(&mut out, t0_plus_ms(i), stream, false, &text).unwrap();
    assert_eq!(out.len(), n);
    out
}

/// “The entries i to j”: `entry(i, 1000)` to `entry(j, 1000)`, joined.
pub fn thousands(numbers: std::ops::RangeInclusive<u64>) -> Vec<u8> {
    numbers.flat_map(|i| entry(i, 1_000)).collect()
}

/// `note(i, bytes, lines)`: the note with the time T0 + i ms.
pub fn note(i: u64, bytes: u64, lines: u64) -> Vec<u8> {
    let mut out = Vec::new();
    let gap = LogGap {
        at: t0_plus_ms(i),
        bytes,
        lines,
    };
    match LogEntry::Gap(gap).encode(&mut out) {
        Ok(()) => out,
        Err(error) => panic!("a note for {bytes} bytes and {lines} lines: {error}"),
    }
}

/// `header(g)`: the header that names a note at the position `g`.
pub fn header(g: u64) -> Vec<u8> {
    let mut out = Vec::new();
    LogHeader {
        gap_at: Some(LogPosition::new(g)),
    }
    .encode(&mut out);
    out
}

/// `BEFORE`: `HEADER` and the entries 0 to 64, 65 011 bytes. The file of case 6 of 123 in
/// front of its first drop.
pub fn before() -> Vec<u8> {
    let bytes = [HEADER, &thousands(0..=64)].concat();
    assert_eq!(bytes.len(), 65_011);
    bytes
}

/// `AFTER`: `header(16000)`, the entries 0 to 15, `note(65, 34000, 34)`, the entries 50 to
/// 64 and the entry 65, 32 071 bytes. The file of case 6 of 123 after its first drop.
pub fn after() -> Vec<u8> {
    let bytes = [
        header(16_000),
        thousands(0..=15),
        note(65, 34_000, 34),
        thousands(50..=64),
        entry(65, 1_000),
    ]
    .concat();
    assert_eq!(bytes.len(), 32_071);
    bytes
}

// Looks at a name. None of them follows a link at the name.

/// A number of names in words, for the message of a failed check.
fn names_in_words(names: u64) -> String {
    if names == 1 {
        "one name".to_owned()
    } else {
        format!("{names} names")
    }
}

/// What a look shows at a name, in words, for the message of a failed check.
fn what_is_at(path: &Path) -> String {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => "nothing".to_owned(),
        Err(error) => format!("something that cannot be looked at ({error})"),
        Ok(found) => {
            let kind = found.file_type();
            if kind.is_symlink() {
                match fs::read_link(path) {
                    Ok(to) => format!("a symbolic link to {}", to.display()),
                    Err(error) => format!("a symbolic link that cannot be read ({error})"),
                }
            } else if kind.is_dir() {
                "a folder".to_owned()
            } else if kind.is_file() {
                format!(
                    "a regular file of {} bytes with {}",
                    found.len(),
                    names_in_words(found.nlink())
                )
            } else if kind.is_fifo() {
                "a named pipe".to_owned()
            } else {
                "an entry that is no file, no folder, no link and no pipe".to_owned()
            }
        }
    }
}

/// “N is a plain file with the bytes B”: the look shows a regular file with one name, and
/// then, read anew, its bytes are B. The look comes first; a name that holds anything else
/// fails the case and is not read (XN8).
#[track_caller]
pub fn is_plain_file_with(path: &Path, expected: &[u8]) {
    let found = match fs::symlink_metadata(path) {
        Ok(found) => found,
        Err(error) => panic!(
            "{} is expected to be a plain file, and the look at it failed: {error}",
            path.display()
        ),
    };
    assert!(
        found.file_type().is_file(),
        "{} is expected to be a plain file and is {}",
        path.display(),
        what_is_at(path)
    );
    assert_eq!(
        found.nlink(),
        1,
        "{} is a regular file with {}, expected one name",
        path.display(),
        names_in_words(found.nlink())
    );
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => panic!("cannot read {}: {error}", path.display()),
    };
    assert_bytes(&bytes, expected);
}

/// “Nothing has the name N”: the look fails with the kind `NotFound`.
#[track_caller]
pub fn nothing_has_the_name(path: &Path) {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        _ => panic!(
            "nothing is expected to have the name {}, and it is {}",
            path.display(),
            what_is_at(path)
        ),
    }
}

/// The look shows a symbolic link at the name.
#[track_caller]
pub fn is_a_symbolic_link(path: &Path) {
    let is_link = fs::symlink_metadata(path).is_ok_and(|found| found.file_type().is_symlink());
    assert!(
        is_link,
        "{} is expected to be a symbolic link and is {}",
        path.display(),
        what_is_at(path)
    );
}

/// The look shows a folder at the name, and the folder holds exactly these names.
#[track_caller]
fn is_a_folder_with(path: &Path, names: &[&str]) {
    let is_folder = fs::symlink_metadata(path).is_ok_and(|found| found.file_type().is_dir());
    assert!(
        is_folder,
        "{} is expected to be a folder and is {}",
        path.display(),
        what_is_at(path)
    );
    assert_eq!(names_in(path), names, "the names in {}", path.display());
}

/// The name still holds the entry DIR as the test staged it: a folder that holds exactly
/// `inner.txt`, a plain file with the bytes `inner`.
#[track_caller]
pub fn is_the_staged_folder(path: &Path) {
    is_a_folder_with(path, &["inner.txt"]);
    is_plain_file_with(&path.join("inner.txt"), b"inner");
}

/// The name holds a folder, and the folder is empty.
#[track_caller]
pub fn is_an_empty_folder(path: &Path) {
    is_a_folder_with(path, &[]);
}

/// The names of the entries of a folder, sorted.
pub fn names_in(folder: &Path) -> Vec<String> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => panic!("cannot list the folder {}: {error}", folder.display()),
    };
    let mut names: Vec<String> = entries
        .map(|entry| match entry {
            Ok(entry) => entry.file_name().to_string_lossy().into_owned(),
            Err(error) => panic!("cannot list the folder {}: {error}", folder.display()),
        })
        .collect();
    names.sort();
    names
}

/// “Read through a handle”: all the bytes that the handle gives from its start. The handle
/// is one that the test opened itself on a regular file that it wrote itself.
pub fn read_through(handle: &mut File) -> Vec<u8> {
    handle.seek(SeekFrom::Start(0)).unwrap();
    let mut bytes = Vec::new();
    handle.read_to_end(&mut bytes).unwrap();
    bytes
}

// The picture of `outside`.

/// What the picture holds of one entry below `outside`.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Seen {
    /// A regular file: its bytes and its number of names.
    File { bytes: Vec<u8>, names: u64 },
    /// A folder. What it holds has lines of its own in the picture.
    Folder,
    /// A symbolic link: the text that it holds.
    Link { to: PathBuf },
    /// Anything else.
    Other,
}

impl Seen {
    /// The entry in words, for the message of a picture that changed.
    fn in_words(&self) -> String {
        match self {
            Seen::File { bytes, names } => format!(
                "a file of {} bytes with {}: {}",
                bytes.len(),
                names_in_words(*names),
                shown(bytes)
            ),
            Seen::Folder => "a folder".to_owned(),
            Seen::Link { to } => format!("a symbolic link to {}", to.display()),
            Seen::Other => "an entry that is no file, no folder and no link".to_owned(),
        }
    }
}

/// “The picture of `outside`”: every entry below the folder, found without following a
/// link, by its path below the folder. The map keeps the paths sorted.
type Picture = BTreeMap<PathBuf, Seen>;

/// Takes the picture of a folder.
fn picture_of(folder: &Path) -> Picture {
    let mut picture = Picture::new();
    add_to_picture(folder, Path::new(""), &mut picture);
    picture
}

/// Adds the entries of `folder/below`, and of the folders in it, to the picture.
fn add_to_picture(folder: &Path, below: &Path, picture: &mut Picture) {
    for name in names_in(&folder.join(below)) {
        let relative = below.join(&name);
        let path = folder.join(&relative);
        let found = match fs::symlink_metadata(&path) {
            Ok(found) => found,
            Err(error) => panic!("cannot look at {}: {error}", path.display()),
        };
        let kind = found.file_type();
        let seen = if kind.is_symlink() {
            match fs::read_link(&path) {
                Ok(to) => Seen::Link { to },
                Err(error) => panic!("cannot read the link {}: {error}", path.display()),
            }
        } else if kind.is_dir() {
            add_to_picture(folder, &relative, picture);
            Seen::Folder
        } else if kind.is_file() {
            // The look showed a regular file, so this read follows no link.
            match fs::read(&path) {
                Ok(bytes) => Seen::File {
                    bytes,
                    names: found.nlink(),
                },
                Err(error) => panic!("cannot read {}: {error}", path.display()),
            }
        } else {
            Seen::Other
        };
        picture.insert(relative, seen);
    }
}

/// “The picture is unchanged”: the two pictures are equal. The message of a failure names
/// every entry that is new, gone or changed.
#[track_caller]
fn assert_same_picture(before: &Picture, after: &Picture, folder: &Path) {
    if before == after {
        return;
    }
    let mut changes = Vec::new();
    for (path, was) in before {
        match after.get(path) {
            None => changes.push(format!(
                "{} was {} and is gone",
                path.display(),
                was.in_words()
            )),
            Some(is) if is != was => changes.push(format!(
                "{} was {} and is now {}",
                path.display(),
                was.in_words(),
                is.in_words()
            )),
            Some(_) => {}
        }
    }
    for (path, is) in after {
        if !before.contains_key(path) {
            changes.push(format!("{} is new: {}", path.display(), is.in_words()));
        }
    }
    panic!(
        "the picture of {} changed: {}",
        folder.display(),
        changes.join("; ")
    );
}

// A case.

/// The four links of the conventions, by their letters.
#[derive(Debug, Clone, Copy)]
pub enum Link {
    /// A symbolic link to the file `outside/victim-log.txt`.
    S,
    /// A symbolic link that leads nowhere: to the free name `outside/absent-log.txt`.
    D,
    /// A symbolic link to the folder `outside/vault`.
    F,
    /// A second name of the file `outside/victim-log.txt`: a hard link.
    H,
}

/// `dir`, `attempt`, `outside`, `path` and `tmp` of one case, or of one part of a case, and
/// the picture of `outside` that was taken when the case began.
pub struct Case {
    /// `attempt`: `dir/attempt`, the attempt folder.
    pub attempt: PathBuf,
    /// `outside`: `dir/outside`, where every link of the case leads.
    pub outside: PathBuf,
    /// `path`: `attempt/attempt-1.log`.
    pub path: PathBuf,
    /// `tmp`: `attempt/.attempt-1.log.tmp`.
    pub tmp: PathBuf,
    /// The picture of `outside` after it was filled and before anything was staged.
    picture: Picture,
    /// `dir`: the temporary folder. It is removed when this value is dropped, so it comes
    /// last.
    _dir: TempDir,
}

impl Case {
    /// A new temporary folder with the folders `attempt`, which is empty, and `outside`,
    /// which is filled as the conventions say: the file `victim-log.txt` with 100 bytes of
    /// `v`, the file `victim-result.txt` with 100 bytes of `w`, and the folder `vault` with
    /// the file `keep.txt`, the 5 bytes `keep` and a line feed. The picture is taken here.
    pub fn new() -> Case {
        let dir = match tempfile::tempdir() {
            Ok(dir) => dir,
            Err(error) => panic!("cannot create the temporary folder of a case: {error}"),
        };
        assert!(
            dir.path().is_absolute(),
            "the temporary folder {} has no absolute path, and every link of a case holds one",
            dir.path().display()
        );
        let attempt = dir.path().join("attempt");
        let outside = dir.path().join("outside");
        fs::create_dir(&attempt).unwrap();
        fs::create_dir(&outside).unwrap();
        fs::write(outside.join("victim-log.txt"), [b'v'; 100]).unwrap();
        fs::write(outside.join("victim-result.txt"), [b'w'; 100]).unwrap();
        fs::create_dir(outside.join("vault")).unwrap();
        fs::write(outside.join("vault").join("keep.txt"), b"keep\n").unwrap();

        let picture = picture_of(&outside);
        assert_eq!(
            picture.keys().collect::<Vec<_>>(),
            [
                Path::new("vault"),
                Path::new("vault/keep.txt"),
                Path::new("victim-log.txt"),
                Path::new("victim-result.txt"),
            ],
            "the folder outside does not hold what the conventions say"
        );
        Case {
            path: attempt.join("attempt-1.log"),
            tmp: attempt.join(".attempt-1.log.tmp"),
            attempt,
            outside,
            picture,
            _dir: dir,
        }
    }

    /// Stages Z at a name of the attempt folder: a leftover, a regular file with 100 bytes
    /// of `z`. Returns `old`, a handle that the test opened for reading on that file.
    pub fn stage_leftover(&self, name: &Path) -> File {
        self.is_in_attempt(name);
        if let Err(error) = fs::write(name, [b'z'; 100]) {
            panic!("cannot stage the leftover {}: {error}", name.display());
        }
        match File::open(name) {
            Ok(old) => old,
            Err(error) => panic!("cannot open the leftover {}: {error}", name.display()),
        }
    }

    /// Stages one of the links S, D, F and H at a name of the attempt folder. Every path
    /// that a link holds is absolute and leads into `outside`. A link that cannot be made
    /// fails the case.
    pub fn stage(&self, link: Link, name: &Path) {
        self.is_in_attempt(name);
        let (target, made) = match link {
            Link::S => {
                let target = self.outside.join("victim-log.txt");
                let made = std::os::unix::fs::symlink(&target, name);
                (target, made)
            }
            Link::D => {
                let target = self.outside.join("absent-log.txt");
                nothing_has_the_name(&target);
                let made = std::os::unix::fs::symlink(&target, name);
                (target, made)
            }
            Link::F => {
                let target = self.outside.join("vault");
                let made = std::os::unix::fs::symlink(&target, name);
                (target, made)
            }
            Link::H => {
                let target = self.outside.join("victim-log.txt");
                let made = fs::hard_link(&target, name);
                (target, made)
            }
        };
        if let Err(error) = made {
            panic!(
                "the case cannot stage {link:?} at {}, which leads to {}: {error}",
                name.display(),
                target.display()
            );
        }
    }

    /// Stages DIR at a name of the attempt folder: a folder with the file `inner.txt` in it,
    /// which holds the 5 bytes `inner`.
    pub fn stage_folder_with_a_file(&self, name: &Path) {
        self.is_in_attempt(name);
        if let Err(error) = fs::create_dir(name) {
            panic!("cannot stage the folder {}: {error}", name.display());
        }
        if let Err(error) = fs::write(name.join("inner.txt"), b"inner") {
            panic!("cannot stage the file in {}: {error}", name.display());
        }
    }

    /// Stages P at a name of the attempt folder, as case 6 and XN7 say: a named pipe, made
    /// with the command `mkfifo`, which is run to its end with its standard input from
    /// `/dev/null` and must end with success. Then the test opens the pipe itself for
    /// reading and writing, which returns at once, and the caller keeps the handle that is
    /// returned to the end of the case: while it is held, an open of the pipe by the code
    /// under test cannot wait. Nothing ever reads from the handle.
    pub fn stage_pipe(&self, name: &Path) -> File {
        self.is_in_attempt(name);
        let status = match Command::new("mkfifo")
            .arg(name)
            .stdin(Stdio::null())
            .status()
        {
            Ok(status) => status,
            Err(error) => panic!(
                "cannot run mkfifo, which the case needs for the named pipe {}: {error}",
                name.display()
            ),
        };
        assert!(
            status.success(),
            "mkfifo {} ended with {status}: the case cannot make its named pipe",
            name.display()
        );
        let is_pipe = fs::symlink_metadata(name).is_ok_and(|found| found.file_type().is_fifo());
        assert!(
            is_pipe,
            "mkfifo ended with success, and {} is {}: the case cannot make its named pipe",
            name.display(),
            what_is_at(name)
        );
        match OpenOptions::new().read(true).write(true).open(name) {
            Ok(held) => held,
            Err(error) => panic!(
                "the case cannot hold its named pipe {} open: {error}",
                name.display()
            ),
        }
    }

    /// Gives the file at a name of the attempt folder the mode 0o444, and reads the mode
    /// back.
    pub fn make_read_only(&self, name: &Path) {
        self.is_in_attempt(name);
        fs::set_permissions(name, fs::Permissions::from_mode(0o444)).unwrap();
        let mode = fs::symlink_metadata(name).unwrap().permissions().mode() & 0o777;
        assert_eq!(
            mode,
            0o444,
            "the file {} did not keep the mode 0o444",
            name.display()
        );
    }

    /// “A log”: `LogFile::with_cap(path, SMALL)`, which must be `Ok`.
    pub fn log(&self) -> LogFile {
        match LogFile::with_cap(&self.path, SMALL) {
            Ok(log) => log,
            Err(error) => panic!("the log file was not created: {error:?}"),
        }
    }

    /// “`attempt` holds exactly …”: the names in the folder `attempt`, sorted, are exactly
    /// these.
    #[track_caller]
    pub fn attempt_holds_exactly(&self, names: &[&str]) {
        assert_eq!(names_in(&self.attempt), names, "the names in attempt");
    }

    /// “The picture is unchanged”: the picture of `outside`, taken again, equals the one of
    /// the start of the case. So nothing below `outside` was created, changed, emptied,
    /// removed or left with a second name.
    #[track_caller]
    pub fn picture_is_unchanged(&self) {
        assert_same_picture(&self.picture, &picture_of(&self.outside), &self.outside);
    }

    /// A test stages only at a name directly in the attempt folder of its own case.
    fn is_in_attempt(&self, name: &Path) {
        assert_eq!(
            name.parent(),
            Some(self.attempt.as_path()),
            "{} is no name in the attempt folder of the case",
            name.display()
        );
    }
}

/// Appends the entries `entry(i, 1000)` for these numbers, each with a call of its own;
/// every call must be `Ok`.
pub fn append_thousands(log: &mut LogFile, numbers: std::ops::RangeInclusive<u64>) {
    for i in numbers {
        if let Err(error) = log.append(&entry(i, 1_000)) {
            panic!("the entry {i} was not appended: {error:?}");
        }
    }
}
