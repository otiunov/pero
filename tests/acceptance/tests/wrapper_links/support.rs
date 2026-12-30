//! Helpers shared by the test modules of this target: the commands and the conventions of
//! `test-cases.md` (“Conventions of all acceptance cases”, “Conventions of cases 20 to 28”,
//! “The commands”).
//!
//! Nothing here sends a signal, builds a `ProcessRef`, looks at a process, sets a timeout or
//! asks for a stop. Every folder, file and link that a helper makes is inside the sandbox of
//! its case, and every link leads into the folder `outside` of that sandbox (XN9). No helper
//! makes a named pipe, a socket or a device (XN7). Nothing here reads a name before it has
//! looked at it without following a link (XN8).
//!
//! The helpers that look at names are written anew here: this target includes nothing of
//! another target.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{ErrorKind, Read as _, Seek as _, SeekFrom};
use std::os::unix::fs::{FileTypeExt as _, MetadataExt as _};
use std::path::{Path, PathBuf};

use pero_acceptance::{STEP_PATH, Sandbox, launcher, t0, wait_wrapper};
use pero_contracts::state::{StateFile, StepKey, StepResult};
use pero_contracts::step_log::{LogEntry, LogGap, LogHeader, LogPosition, LogStream, encode_line};
use pero_contracts::{RunId, StepId};
use pero_wrapper::{Launcher, StartedStep, StepStart};

// The commands of `test-cases.md`, byte for byte. Each ends by itself, at once, also when the
// test fails or the product does nothing, and leaves no process behind (XN4): none has a
// `sleep`, a gate or a wait. None writes more than 20 000 bytes to one stream, where an empty
// pipe takes 65 536 (XN5). None signals anything.

/// HELLO: one line to standard output. Writes 6 bytes. Ends at once.
pub const HELLO: &str = "echo hello";

/// RAN: writes a file into its working directory, and one line to standard output. Writes 6
/// bytes to the stream. Ends at once.
pub const RAN: &str = "echo ran > ran.txt; echo hello";

/// PLANT-S: gives the two temporary names of its own attempt to symbolic links to the two
/// victims, writes the 2 000 lines `line 0000` to `line 1999` to standard output, 20 000
/// bytes, and then looks whether the link at the temporary name of the result is still
/// there. It leaves with the code 7 when a link could not be made and with the code 8 when
/// that link is gone at its end. It starts `ln` twice and nothing else.
pub const PLANT_S: &str = r#"ln -s "$O/victim-log.txt" "$A/.attempt-1.log.tmp" || exit 7; ln -s "$O/victim-result.txt" "$A/.attempt-1.result.json.tmp" || exit 7; i=0; while [ $i -lt 2000 ]; do printf 'line %04d\n' $i; i=$((i+1)); done; [ -L "$A/.attempt-1.result.json.tmp" ] || exit 8"#;

/// PLANT-D: as PLANT-S, with symbolic links that lead nowhere: to the two free names
/// `absent-log.txt` and `absent-result.txt` of `outside`.
pub const PLANT_D: &str = r#"ln -s "$O/absent-log.txt" "$A/.attempt-1.log.tmp" || exit 7; ln -s "$O/absent-result.txt" "$A/.attempt-1.result.json.tmp" || exit 7; i=0; while [ $i -lt 2000 ]; do printf 'line %04d\n' $i; i=$((i+1)); done; [ -L "$A/.attempt-1.result.json.tmp" ] || exit 8"#;

/// PLANT-H: as PLANT-S, with hard links: the two victims get a second name each.
pub const PLANT_H: &str = r#"ln "$O/victim-log.txt" "$A/.attempt-1.log.tmp" || exit 7; ln "$O/victim-result.txt" "$A/.attempt-1.result.json.tmp" || exit 7; i=0; while [ $i -lt 2000 ]; do printf 'line %04d\n' $i; i=$((i+1)); done; [ -f "$A/.attempt-1.result.json.tmp" ] || exit 8"#;

/// `HEADER`: the 11 bytes `pero-log 1` and a line feed.
pub const HEADER: &[u8] = b"pero-log 1\n";

/// The cap of the cases with a cap: 65 536, the smallest.
pub const CAP: u64 = 65_536;

/// The path as text; the sandbox keeps its paths valid UTF-8.
pub fn text_of(path: &Path) -> &str {
    match path.to_str() {
        Some(text) => text,
        None => panic!("the path {} is not valid UTF-8", path.display()),
    }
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

// The logs that the cases expect.

/// One line of standard output as an entry: what `encode_line` appends for the time T0, the
/// stream `Out`, `continued` false and this text.
fn out_line(text: &str) -> Vec<u8> {
    let mut out = Vec::new();
    encode_line(&mut out, t0(), LogStream::Out, false, text).unwrap();
    out
}

/// `line(i)`: the entry of the line `line ` followed by `i` as four digits with leading
/// zeros: 39 bytes.
fn line(i: u64) -> Vec<u8> {
    let entry = out_line(&format!("line {i:04}"));
    assert_eq!(entry.len(), 39);
    entry
}

/// `HELLO_LOG`: `HEADER` followed by the entry of the line `hello`: 46 bytes.
pub fn hello_log() -> Vec<u8> {
    let bytes = [HEADER, &out_line("hello")].concat();
    assert_eq!(bytes.len(), 46);
    bytes
}

/// `PLANT_LOG`, byte for byte: `header(16380)`, `line(0)` to `line(419)`, the note for T0,
/// 32 799 bytes and 841 lines, and `line(1261)` to `line(1999)`: 45 273 bytes. It is the log
/// of 2 000 lines of 39 bytes under the cap 65 536: the lines 0 to 1 679 fill the file to
/// 65 531 bytes, the line 1 680 does not fit and causes the one drop, which keeps the 420
/// lines of the head, drops the 841 lines from 420 to 1 260, and keeps the tail from 1 261
/// on.
pub fn plant_log() -> Vec<u8> {
    let mut header = Vec::new();
    LogHeader {
        gap_at: Some(LogPosition::new(16_380)),
    }
    .encode(&mut header);
    assert_bytes(&header, b"pero-log 1 gap=16380\n");

    let mut note = Vec::new();
    LogEntry::Gap(LogGap {
        at: t0(),
        bytes: 32_799,
        lines: 841,
    })
    .encode(&mut note)
    .unwrap();
    assert_bytes(
        &note,
        b"2026-12-25T03:00:00.000Z gap bytes=32799 lines=841\n",
    );

    let head: Vec<u8> = (0..=419).flat_map(line).collect();
    let tail: Vec<u8> = (1_261..=1_999).flat_map(line).collect();
    let bytes = [header, head, note, tail].concat();
    assert_eq!(bytes.len(), 45_273);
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

/// “N is a plain file”: the look shows a regular file with one name. Then the file is read
/// anew and its bytes are returned. The look comes first; a name that holds anything else
/// fails the case and is not read (XN8).
#[track_caller]
pub fn read_plain_file(path: &Path) -> Vec<u8> {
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
    match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => panic!("cannot read {}: {error}", path.display()),
    }
}

/// “N is a plain file with the bytes B.”
#[track_caller]
pub fn is_plain_file_with(path: &Path, expected: &[u8]) {
    assert_bytes(&read_plain_file(path), expected);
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

/// Creates one folder.
pub fn create_folder(path: &Path) {
    if let Err(error) = fs::create_dir(path) {
        panic!("cannot create the folder {}: {error}", path.display());
    }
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

/// The run id of every step.
fn run_id() -> RunId {
    RunId::new(t0(), 7)
}

/// The step key of every step.
fn step_key() -> StepKey {
    StepKey::Step(StepId::new("s").unwrap())
}

/// The four links of the conventions, by their letters.
#[derive(Debug, Clone, Copy)]
pub enum Link {
    /// A symbolic link to a file: to `outside/victim-log.txt`, or to
    /// `outside/victim-result.txt` at a name of the result.
    S,
    /// A symbolic link that leads nowhere: to the free name `outside/absent-log.txt`, or
    /// `outside/absent-result.txt` at a name of the result.
    D,
    /// A symbolic link to the folder `outside/vault`.
    F,
    /// A second name of a file, a hard link: of `outside/victim-log.txt`, or of
    /// `outside/victim-result.txt` at a name of the result.
    H,
}

/// The start of a case, or of one part of a case: a sandbox of its own, its launcher, and
/// the folders `work`, `attempt` and `outside` below the apps root, all created; `outside`
/// is filled as the conventions say, and its picture is taken.
pub struct Case {
    launcher: Launcher,
    /// `work`: the working directory of the command.
    pub work: PathBuf,
    /// `attempt`: the attempt folder.
    pub attempt: PathBuf,
    /// `outside`: where every link of the case leads.
    pub outside: PathBuf,
    /// `result`: `attempt/attempt-1.result.json`.
    pub result: PathBuf,
    /// `log`: `attempt/attempt-1.log`.
    pub log: PathBuf,
    /// `tmp_log`: `attempt/.attempt-1.log.tmp`.
    pub tmp_log: PathBuf,
    /// `tmp_result`: `attempt/.attempt-1.result.json.tmp`.
    pub tmp_result: PathBuf,
    /// The picture of `outside` after it was filled and before anything was staged.
    picture: Picture,
    /// The sandbox. Its clock is never moved: it stands at T0. Its folder is removed when
    /// this value is dropped, so it comes last.
    _sb: Sandbox,
}

impl Case {
    pub fn new() -> Case {
        let sb = Sandbox::new();
        let launcher = launcher(&sb);
        let work = sb.apps_root().join("work");
        let attempt = sb.apps_root().join("attempt");
        let outside = sb.apps_root().join("outside");
        assert!(
            outside.is_absolute(),
            "the folder {} has no absolute path, and every link of a case holds one",
            outside.display()
        );
        create_folder(&work);
        create_folder(&attempt);
        create_folder(&outside);
        fs::write(outside.join("victim-log.txt"), [b'v'; 100]).unwrap();
        fs::write(outside.join("victim-result.txt"), [b'w'; 100]).unwrap();
        create_folder(&outside.join("vault"));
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
            result: attempt.join("attempt-1.result.json"),
            log: attempt.join("attempt-1.log"),
            tmp_log: attempt.join(".attempt-1.log.tmp"),
            tmp_result: attempt.join(".attempt-1.result.json.tmp"),
            launcher,
            work,
            attempt,
            outside,
            picture,
            _sb: sb,
        }
    }

    // Staging.

    /// Whether the name is one of the two names of the result, which decides where a link
    /// leads. A test stages only at the four names of its own attempt.
    fn is_a_name_of_the_result(&self, name: &Path) -> bool {
        if name == self.result || name == self.tmp_result {
            true
        } else if name == self.log || name == self.tmp_log {
            false
        } else {
            panic!(
                "{} is none of the four names of the attempt of the case",
                name.display()
            )
        }
    }

    /// Stages Z at one of the four names: a leftover, a regular file with 100 bytes of `z`.
    /// Returns a handle that the test opened for reading on that file.
    pub fn stage_leftover(&self, name: &Path) -> File {
        self.is_a_name_of_the_result(name);
        if let Err(error) = fs::write(name, [b'z'; 100]) {
            panic!("cannot stage the leftover {}: {error}", name.display());
        }
        match File::open(name) {
            Ok(old) => old,
            Err(error) => panic!("cannot open the leftover {}: {error}", name.display()),
        }
    }

    /// Stages one of the links S, D, F and H at one of the four names. Every path that a
    /// link holds is absolute and leads into `outside`. A link that cannot be made fails the
    /// case.
    pub fn stage(&self, link: Link, name: &Path) {
        let of = if self.is_a_name_of_the_result(name) {
            "result"
        } else {
            "log"
        };
        let (target, made) = match link {
            Link::S => {
                let target = self.outside.join(format!("victim-{of}.txt"));
                let made = std::os::unix::fs::symlink(&target, name);
                (target, made)
            }
            Link::D => {
                let target = self.outside.join(format!("absent-{of}.txt"));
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
                let target = self.outside.join(format!("victim-{of}.txt"));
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

    /// Stages DIR at one of the four names: a folder with the file `inner.txt` in it, which
    /// holds the 5 bytes `inner`.
    pub fn stage_folder_with_a_file(&self, name: &Path) {
        self.is_a_name_of_the_result(name);
        create_folder(name);
        if let Err(error) = fs::write(name.join("inner.txt"), b"inner") {
            panic!("cannot stage the file in {}: {error}", name.display());
        }
    }

    // The step and its wrapper.

    /// “The step of COMMAND”, with this result file. The two variables `A` and `O` hold the
    /// absolute paths of the folders `attempt` and `outside`.
    pub fn step_with_result_file(&self, command: &str, result_file: &Path) -> StepStart {
        StepStart::new(
            run_id(),
            step_key(),
            1,
            command,
            text_of(&self.work),
            text_of(result_file),
        )
        .env(BTreeMap::from([
            ("PATH".to_owned(), STEP_PATH.to_owned()),
            ("A".to_owned(), text_of(&self.attempt).to_owned()),
            ("O".to_owned(), text_of(&self.outside).to_owned()),
        ]))
        .log_file(text_of(&self.log))
    }

    /// “The step of COMMAND”: a case adds `.log_cap(…)` where it names it.
    pub fn step(&self, command: &str) -> StepStart {
        self.step_with_result_file(command, &self.result)
    }

    /// “Start”: `launcher.start(step).await`, which must be `Ok`.
    pub async fn start(&self, step: StepStart) -> StartedStep {
        match self.launcher.start(step).await {
            Ok(started) => started,
            Err(error) => panic!("the launcher did not start the step: {error:?}"),
        }
    }

    /// “The end”, and “it ends with c”: waits with `pero_acceptance::wait_wrapper` until the
    /// wrapper process has ended, and checks that its status has this code. A test calls
    /// this before it looks at any name in `attempt`, and it never waits for the result file
    /// by its name: in some cases the test itself has put a link at that name.
    pub async fn ends_with(&self, started: StartedStep, code: i32) {
        let status = wait_wrapper(started).await;
        assert_eq!(
            status.code(),
            Some(code),
            "the wrapper ended with {status:?}"
        );
    }

    /// “The result”, after the end: `result` must be a plain file; its bytes are read with
    /// `StepResult::from_json` and checked for the format, the run id, the step, the attempt
    /// 1 and `started_at == T0`.
    #[track_caller]
    pub fn result(&self) -> StepResult {
        let bytes = read_plain_file(&self.result);
        let result = match StepResult::from_json(&bytes) {
            Ok(result) => result,
            Err(error) => panic!(
                "the result file holds no step result: {error:?}: {}",
                shown(&bytes)
            ),
        };
        assert_eq!(result.format, StepResult::FORMAT, "{result:?}");
        assert_eq!(result.run_id, run_id(), "{result:?}");
        assert_eq!(result.step, step_key(), "{result:?}");
        assert_eq!(result.attempt, 1, "{result:?}");
        assert_eq!(result.started_at, t0(), "{result:?}");
        result
    }

    // Looks.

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
}
