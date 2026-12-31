//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`, and
//! the rules RT1 to RT6 of section 6 of the specification.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;
use std::fs;
use std::future::Future;
use std::num::NonZeroU32;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use pero_contracts::api::{LogItem, RunLogRequest, RunRef};
use pero_contracts::state::{
    Actor, Attempt, Exit, ReadError, RunContext, RunState, RunStatus, StateFile, StepKey,
    StepResult, StepState, StepStatus, Trigger,
};
use pero_contracts::step_log::{LogEntry, LogLine, LogStream, encode_line};
use pero_contracts::{ContentHash, Duration, Interval, RunId, StepId, Timestamp};
use pero_state::{
    CommandError, CommandFiles, CommandStore, CommandSweep, FileStore, LogRead, LogStore, NewRun,
    ReadLogError, RunStore, StorageError,
};
use tempfile::TempDir;

/// The bytes of a small workflow file with the one step `fetch`, for the runs of `twin` and
/// of case 46.
const YAML: &[u8] =
    b"format: 1\nname: portal-export\nsteps:\n  - id: fetch\n    run: echo hi\n    timeout: 1m\n";

/// `HEADER` of the test cases: the 11 bytes `pero-log 1` and a line feed.
pub const HEADER: &[u8] = b"pero-log 1\n";

/// The length of the large file of the cases 28 and 39.
const MIB: usize = 1_048_576;

/// What `pero_acceptance::tree` gives: every entry below a folder by its name, with the bytes
/// of a file and `None` for anything else.
pub type Tree = BTreeMap<String, Option<Vec<u8>>>;

/// What one entry is, taken with `std::fs::symlink_metadata`, so without following a link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    /// A folder, with its permission bits.
    Folder { mode: u32 },
    /// A regular file, with its permission bits and its bytes.
    File { mode: u32, bytes: Vec<u8> },
    /// A symbolic link, with the text it holds.
    Link { target: String },
    /// Anything else.
    Other,
}

/// A picture of a folder: every path below it, relative to it, with what is there.
pub type Picture = BTreeMap<String, Entry>;

/// The picture of the folder at the path. No link is followed.
pub fn picture(root: &str) -> Picture {
    let mut found = Picture::new();
    let mut folders = vec![PathBuf::from(root)];
    while let Some(folder) = folders.pop() {
        let entries = match fs::read_dir(&folder) {
            Ok(entries) => entries,
            Err(error) => panic!("cannot list the folder {}: {error}", folder.display()),
        };
        for entry in entries {
            let path = match entry {
                Ok(entry) => entry.path(),
                Err(error) => panic!("cannot list the folder {}: {error}", folder.display()),
            };
            let seen = match fs::symlink_metadata(&path) {
                Ok(seen) => seen,
                Err(error) => panic!("cannot look at {}: {error}", path.display()),
            };
            let mode = seen.permissions().mode() & 0o7777;
            let entry = if seen.is_dir() {
                folders.push(path.clone());
                Entry::Folder { mode }
            } else if seen.is_file() {
                match fs::read(&path) {
                    Ok(bytes) => Entry::File { mode, bytes },
                    Err(error) => panic!("cannot read the file {}: {error}", path.display()),
                }
            } else if seen.file_type().is_symlink() {
                match fs::read_link(&path) {
                    Ok(target) => Entry::Link {
                        target: target.to_string_lossy().into_owned(),
                    },
                    Err(error) => panic!("cannot read the link {}: {error}", path.display()),
                }
            } else {
                Entry::Other
            };
            let relative = path.strip_prefix(root).unwrap_or(&path);
            found.insert(relative.to_string_lossy().into_owned(), entry);
        }
    }
    found
}

/// The names in which two maps differ: those that only one of them has, and those with another
/// value.
fn differing<V: PartialEq>(
    before: &BTreeMap<String, V>,
    after: &BTreeMap<String, V>,
) -> Vec<String> {
    let names: BTreeSet<&String> = before.keys().chain(after.keys()).collect();
    names
        .into_iter()
        .filter(|name| before.get(*name) != after.get(*name))
        .cloned()
        .collect()
}

/// Everything below `TMP` at one moment: `tree()` of the test cases, and beside it the look
/// that `tree()` does not take: the kind of every entry, the permission bits of the folders
/// and the files, and the text of every link (design review 1, finding 5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    tree: Tree,
    picture: Picture,
}

impl Seen {
    /// The names of the entries in which two moments differ.
    pub fn differences(&self, other: &Seen) -> Vec<String> {
        let mut names = differing(&self.tree, &other.tree);
        names.extend(differing(&self.picture, &other.picture));
        names.sort();
        names.dedup();
        names
    }

    /// The paths that `tree()` holds, relative to `TMP`, in their order.
    pub fn names(&self) -> Vec<&str> {
        self.tree.keys().map(String::as_str).collect()
    }

    /// Whether the entry with this name, relative to `TMP`, is there.
    fn has(&self, relative: &str) -> bool {
        self.picture.contains_key(relative)
    }

    /// Forgets the entry with this name and everything below it.
    fn forget(&mut self, relative: &str) {
        let below = format!("{relative}/");
        self.tree
            .retain(|name, _| name != relative && !name.starts_with(&below));
        self.picture
            .retain(|name, _| name != relative && !name.starts_with(&below));
    }

    /// This moment without the entry with this name, relative to `TMP`, and without
    /// everything below it.
    pub fn without(&self, relative: &str) -> Seen {
        let mut rest = self.clone();
        rest.forget(relative);
        rest
    }

    /// Of this moment only the entry with this name, relative to `TMP`, and everything below
    /// it.
    pub fn only(&self, relative: &str) -> Seen {
        let below = format!("{relative}/");
        let mut part = self.clone();
        part.tree
            .retain(|name, _| name == relative || name.starts_with(&below));
        part.picture
            .retain(|name, _| name == relative || name.starts_with(&below));
        part
    }
}

/// The text of a path, which must be UTF-8.
pub fn text_of(path: &Path) -> String {
    match path.to_str() {
        Some(text) => text.to_owned(),
        None => panic!("the path {} is not UTF-8", path.display()),
    }
}

/// The canonical path of a path that exists.
pub fn canonical(path: &Path) -> PathBuf {
    match path.canonicalize() {
        Ok(resolved) => resolved,
        Err(error) => panic!("cannot resolve {}: {error}", path.display()),
    }
}

/// A store value over this data root. Only a function that has made the check of RT3 for the
/// root calls it.
pub fn build(root: &str) -> FileStore {
    match FileStore::new(root) {
        Ok(store) => store,
        Err(error) => panic!("no store over {root}: {error:?}"),
    }
}

/// The temporary folder of one test: `TMP`, and `ROOT` in it (RT1).
pub struct Tmp {
    /// Removes the folder when the test ends.
    guard: TempDir,
    path: PathBuf,
    text: String,
    root: String,
}

impl Tmp {
    /// A new temporary folder. Its path is resolved once, because the temporary folder of
    /// macOS is reached through a link and the tests compare paths as text.
    pub fn new() -> Tmp {
        let guard = match tempfile::tempdir() {
            Ok(guard) => guard,
            Err(error) => panic!("cannot make the temporary folder of the test: {error}"),
        };
        let path = canonical(guard.path());
        let text = text_of(&path);
        let root = format!("{text}/data");
        Tmp {
            guard,
            path,
            text,
            root,
        }
    }

    /// `TMP`, as a text.
    pub fn path(&self) -> &str {
        &self.text
    }

    /// `ROOT`: `TMP/data`, which does not exist when a test starts.
    pub fn root(&self) -> &str {
        &self.root
    }

    /// The canonical path of the temporary folder that this value holds.
    fn held(&self) -> PathBuf {
        canonical(self.guard.path())
    }

    /// `store()` of the test cases: a new store value over `ROOT`. Before the store is built,
    /// the canonical path of the folder that holds `ROOT` must be the canonical path of the
    /// temporary folder that this value holds (RT3).
    pub fn store(&self) -> FileStore {
        self.store_over_text(&self.root)
    }

    /// A store over another text of `ROOT`, such as `ROOT` followed by `//` (case 10). The
    /// check of RT3 is that of `store()`.
    pub fn store_over_text(&self, root: &str) -> FileStore {
        let Some(parent) = Path::new(root).parent() else {
            panic!("the data root {root} has no folder above it");
        };
        assert_eq!(
            canonical(parent),
            self.held(),
            "the data root {root} does not lie directly in the temporary folder of the test"
        );
        build(root)
    }

    /// The store of the first test of case 10, whose data root `TMP/<alias>/data` is reached
    /// through the link `TMP/<alias>`. The check of RT3 for this one case: the canonical path
    /// of the folder that holds the data root is `TMP/<real>`, a folder directly in the
    /// temporary folder that this value holds.
    pub fn store_through_link(&self, alias: &str, real: &str) -> FileStore {
        let root = format!("{}/{alias}/data", self.text);
        let resolved = canonical(Path::new(&format!("{}/{alias}", self.text)));
        assert_eq!(
            resolved,
            self.held().join(real),
            "the link {alias} does not lead to the folder {real} of the test"
        );
        assert_eq!(
            resolved.parent(),
            Some(self.held().as_path()),
            "the folder {real} does not lie directly in the temporary folder of the test"
        );
        assert!(is_folder(&text_of(&resolved)), "{real} is no folder");
        build(&root)
    }

    /// `tree()` of the test cases, with the picture of `TMP` beside it.
    pub fn seen(&self) -> Seen {
        let path: &Path = &self.path;
        Seen {
            tree: pero_acceptance::tree(path),
            picture: picture(&self.text),
        }
    }

    /// The name of a path below `TMP`, relative to `TMP`.
    pub fn relative(&self, path: &str) -> String {
        match path
            .strip_prefix(&self.text)
            .and_then(|rest| rest.strip_prefix('/'))
        {
            Some(relative) if !relative.is_empty() => relative.to_owned(),
            _ => panic!("{path} is not below {}", self.text),
        }
    }

    /// “Unchanged” of the test cases: everything below `TMP` is as it was at `before`.
    #[track_caller]
    pub fn assert_unchanged(&self, before: &Seen, what: &str) {
        let after = self.seen();
        assert!(
            *before == after,
            "{what} changed {:?}",
            before.differences(&after)
        );
    }

    /// “Exactly X is gone” of the test cases: everything below `TMP` is as it was at `before`,
    /// without the named paths and everything below them.
    #[track_caller]
    pub fn assert_gone(&self, before: &Seen, gone: &[&str], what: &str) {
        let mut expected = before.clone();
        for path in gone {
            let relative = self.relative(path);
            assert!(before.has(&relative), "{path} was not there before {what}");
            expected.forget(&relative);
        }
        let after = self.seen();
        assert!(
            expected == after,
            "after {what}, with {gone:?} gone, these are not as expected: {:?}",
            expected.differences(&after)
        );
    }

    /// `COMMANDS`.
    pub fn commands(&self) -> String {
        format!("{}/commands", self.root)
    }

    /// `DIR(c)`.
    pub fn dir(&self, c: &RunId) -> String {
        format!("{}/commands/{c}", self.root)
    }

    /// `RESULT(c)`.
    pub fn result(&self, c: &RunId) -> String {
        format!("{}/result.json", self.dir(c))
    }

    /// `LOG(c)`.
    pub fn log(&self, c: &RunId) -> String {
        format!("{}/output.log", self.dir(c))
    }

    /// `PARKED(c)`.
    pub fn parked(&self, c: &RunId) -> String {
        format!("{}/commands/.{c}.removed", self.root)
    }

    /// The answer of `create_command(c)` over `ROOT`: the three paths of section 7.
    pub fn files(&self, c: &RunId) -> CommandFiles {
        CommandFiles {
            dir: self.dir(c),
            result_file: self.result(c),
            log_file: self.log(c),
        }
    }

    /// `filled(c)` of the test cases: by hand the folder `DIR(c)` with `RESULT(c)` holding
    /// `RES(c)` and `LOG(c)` holding `LOG3`.
    pub fn filled(&self, c: &RunId) {
        fill(&self.dir(c), c);
    }

    /// `placed(c)` of the test cases: `create(c)` on the store value, which must be `Ok`, and
    /// then by hand the two files of `filled(c)`.
    #[track_caller]
    pub fn placed(&self, store: &FileStore, c: &RunId) {
        let files = created(store, c);
        assert_eq!(files, self.files(c), "the paths of the place of {c}");
        fill(&self.dir(c), c);
    }

    /// Removes by hand the entry at a path below `TMP`, as a name: a file or a link.
    pub fn remove_name(&self, path: &str) {
        let _ = self.relative(path);
        if let Err(error) = fs::remove_file(path) {
            panic!("cannot remove the entry {path}: {error}");
        }
    }

    /// Removes by hand the empty folder at a path below `TMP`.
    pub fn remove_empty_folder(&self, path: &str) {
        let _ = self.relative(path);
        if let Err(error) = fs::remove_dir(path) {
            panic!("cannot remove the empty folder {path}: {error}");
        }
    }

    /// Removes by hand the folder at a path below `TMP` with everything in it. The path must
    /// be a real folder in the temporary folder that this value holds.
    pub fn remove_folder(&self, path: &str) {
        let _ = self.relative(path);
        assert!(is_folder(path), "{path} is no folder");
        assert!(
            canonical(Path::new(path)).starts_with(self.held()),
            "{path} does not lie in the temporary folder of the test"
        );
        if let Err(error) = fs::remove_dir_all(path) {
            panic!("cannot remove the folder {path}: {error}");
        }
    }
}

/// `OUT` of the test cases: a second temporary folder of the same test, into which every link
/// “beside the data root” leads (RT4). No store is ever built over it.
pub struct Out {
    /// Removes the folder when the test ends.
    _guard: TempDir,
    text: String,
}

impl Out {
    /// A new second temporary folder, with its path resolved once.
    pub fn new() -> Out {
        let guard = match tempfile::tempdir() {
            Ok(guard) => guard,
            Err(error) => panic!("cannot make the second temporary folder of the test: {error}"),
        };
        let text = text_of(&canonical(guard.path()));
        Out {
            _guard: guard,
            text,
        }
    }

    /// `OUT/place` of the test cases, made for the command id: a folder with the two files of
    /// `filled`. Returns its path.
    pub fn place(&self, c: &RunId) -> String {
        let dir = format!("{}/place", self.text);
        fill(&dir, c);
        dir
    }

    /// `OUT/file.txt` of the test cases: a file with the bytes `keep`. Returns its path.
    pub fn file_txt(&self) -> String {
        let path = format!("{}/file.txt", self.text);
        write(&path, b"keep");
        path
    }

    /// `OUT/absent`: a free name. Nothing is ever made there.
    pub fn absent(&self) -> String {
        format!("{}/absent", self.text)
    }

    /// `OUT/commands`: a folder, made with nothing in it. Returns its path.
    pub fn commands(&self) -> String {
        let dir = format!("{}/commands", self.text);
        folder(&dir);
        dir
    }

    /// `outside()` of the test cases: the picture of `OUT`.
    pub fn picture(&self) -> Picture {
        picture(&self.text)
    }

    /// `OUT` is as it was when the picture was taken (RT4), and nothing is at `OUT/absent`.
    #[track_caller]
    pub fn assert_unchanged(&self, before: &Picture) {
        let after = self.picture();
        assert!(
            *before == after,
            "the folder beside the data root changed: {:?}",
            differing(before, &after)
        );
        assert!(!exists(&self.absent()), "something is at OUT/absent");
    }
}

/// `ready(future)` of the test cases: one poll with `Waker::noop()`, and the future must be
/// ready.
#[track_caller]
pub fn ready<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    match future.as_mut().poll(&mut context) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the future is not ready at its first poll"),
    }
}

/// Runs the work on a thread of its own, which no runtime has entered, and gives its result.
/// A test that runs on a runtime makes its calls “outside a runtime” this way. The thread is
/// joined before the function returns, and a panic of the work is the panic of the caller.
pub fn outside_runtime<T: Send>(work: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|scope| {
        let thread = scope.spawn(|| {
            assert!(
                tokio::runtime::Handle::try_current().is_err(),
                "the thread of the call has a runtime"
            );
            work()
        });
        match thread.join() {
            Ok(result) => result,
            Err(panic) => std::panic::resume_unwind(panic),
        }
    })
}

// By hand: with `std::fs`, outside the store.

/// Creates the folder at the path, with the folders above it.
pub fn folder(path: &str) {
    if let Err(error) = fs::create_dir_all(path) {
        panic!("cannot create the folder {path}: {error}");
    }
}

/// The folders above the path.
fn folders_above(path: &str) {
    let Some(parent) = Path::new(path).parent().and_then(Path::to_str) else {
        panic!("{path} has no folder above it");
    };
    folder(parent);
}

/// Writes a file by hand, with the folders above it. A file that is there is replaced.
pub fn write(path: &str, bytes: &[u8]) {
    folders_above(path);
    if let Err(error) = fs::write(path, bytes) {
        panic!("cannot write the file {path}: {error}");
    }
}

/// Makes a symbolic link at `path` that leads to `target`, with the folders above it.
pub fn link(target: &str, path: &str) {
    folders_above(path);
    if let Err(error) = symlink(target, path) {
        panic!("cannot make the link {path} to {target}: {error}");
    }
}

/// Renames an entry by hand.
pub fn rename(from: &str, to: &str) {
    if let Err(error) = fs::rename(from, to) {
        panic!("cannot rename {from} to {to}: {error}");
    }
}

/// Whether anything is at the path. No link is followed.
pub fn exists(path: &str) -> bool {
    fs::symlink_metadata(path).is_ok()
}

/// Whether a regular file is at the path. No link is followed.
pub fn is_file(path: &str) -> bool {
    fs::symlink_metadata(path).is_ok_and(|entry| entry.is_file())
}

/// Whether a real folder is at the path. No link is followed.
pub fn is_folder(path: &str) -> bool {
    fs::symlink_metadata(path).is_ok_and(|entry| entry.is_dir())
}

/// Whether a symbolic link is at the path.
pub fn is_link(path: &str) -> bool {
    fs::symlink_metadata(path).is_ok_and(|entry| entry.file_type().is_symlink())
}

/// Whether a real folder with nothing in it is at the path.
pub fn is_empty_folder(path: &str) -> bool {
    is_folder(path) && fs::read_dir(path).is_ok_and(|mut entries| entries.next().is_none())
}

/// The names of the entries of the folder at the path, sorted.
pub fn names_in(path: &str) -> Vec<String> {
    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(error) => panic!("cannot list the folder {path}: {error}"),
    };
    let mut names: Vec<String> = entries
        .map(|entry| match entry {
            Ok(entry) => entry.file_name().to_string_lossy().into_owned(),
            Err(error) => panic!("cannot list the folder {path}: {error}"),
        })
        .collect();
    names.sort();
    names
}

/// The bits of an entry, as the conventions define them: the mode that `symlink_metadata`
/// gives, and with `0o777`.
pub fn bits(path: &str) -> u32 {
    match fs::symlink_metadata(path) {
        Ok(entry) => entry.permissions().mode() & 0o777,
        Err(error) => panic!("cannot look at {path}: {error}"),
    }
}

/// Gives the entry at the path these permission bits, by hand.
pub fn set_bits(path: &str, mode: u32) {
    if let Err(error) = fs::set_permissions(path, fs::Permissions::from_mode(mode)) {
        panic!("cannot give {path} the bits {mode:o}: {error}");
    }
}

/// `M` of the test cases: the nine permission bits of a folder that the test itself makes in
/// `TMP` with `std::fs::DirBuilder` and the mode `0o777`, which is what the mode mask of the
/// process leaves.
pub fn mask_bits(tmp: &Tmp) -> u32 {
    let path = format!("{}/mask-probe", tmp.path());
    if let Err(error) = fs::DirBuilder::new().mode(0o777).create(&path) {
        panic!("cannot create the folder {path}: {error}");
    }
    bits(&path)
}

// The values of the conventions.

/// The timestamp that the text names.
fn ts(text: &str) -> Timestamp {
    match text.parse::<Timestamp>() {
        Ok(timestamp) => timestamp,
        Err(error) => panic!("{text:?} is not a timestamp: {error}"),
    }
}

/// The moment this many seconds after another.
pub fn plus(at: Timestamp, secs: u64) -> Timestamp {
    at.checked_add(Duration::from_secs(secs)).unwrap()
}

/// `T0` of the test cases.
pub fn t0() -> Timestamp {
    ts("2026-12-10T03:00:00Z")
}

/// `c(n)` of the test cases: the command id `RunId::new(T0 + n minutes, 0)`.
pub fn c(n: u64) -> RunId {
    RunId::new(plus(t0(), 60 * n), 0)
}

/// The key of the step with this id.
pub fn step_named(id: &str) -> StepKey {
    StepKey::Step(StepId::new(id).unwrap())
}

/// `res(c)` of the test cases.
pub fn res(c: &RunId) -> StepResult {
    StepResult {
        format: StepResult::FORMAT,
        run_id: c.clone(),
        step: step_named("fetch"),
        attempt: 1,
        started_at: t0(),
        ended_at: plus(t0(), 2),
        exit: Exit::Exited { code: 0 },
        stop: None,
        log_stop: None,
    }
}

/// The bytes of `to_json()` of a document that this build writes.
pub fn json<T: StateFile + Debug>(document: &T) -> Vec<u8> {
    match document.to_json() {
        Ok(bytes) => bytes,
        Err(error) => panic!("{document:?} was not written: {error}"),
    }
}

/// `RES(c)` of the test cases.
pub fn res_bytes(c: &RunId) -> Vec<u8> {
    json(&res(c))
}

/// `line(text)` of the test cases: the bytes that `encode_line` appends for the time `T0`,
/// the stream `Out`, `continued` false and the text.
pub fn line(text: &str) -> Vec<u8> {
    let mut out = Vec::new();
    if let Err(error) = encode_line(&mut out, t0(), LogStream::Out, false, text) {
        panic!("the line {text:?} was not encoded: {error}");
    }
    out
}

/// `HEADER` and `line` of every text.
pub fn log_of(texts: &[&str]) -> Vec<u8> {
    let mut out = HEADER.to_vec();
    for text in texts {
        out.extend_from_slice(&line(text));
    }
    out
}

/// `LOG3` of the test cases.
pub fn log3() -> Vec<u8> {
    log_of(&["one", "two", "three"])
}

/// By hand, in the folder at the path, the two files of `filled(c)`.
pub fn fill(dir: &str, c: &RunId) {
    write(&format!("{dir}/result.json"), &res_bytes(c));
    write(&format!("{dir}/output.log"), &log3());
}

/// The entries of case 28, by hand in the folder at the path, which is the place of the
/// command `c` or will be: the two temporary names of the wrapper with some bytes, a folder
/// `sub` with a file `deep.txt`, a file of 1 048 576 bytes, a link to the folder `OUT/place`,
/// a link to `OUT/file.txt` and a link to the free name `OUT/absent`.
pub fn litter(dir: &str, out: &Out, c: &RunId) {
    write(&format!("{dir}/.result.json.tmp"), b"half a result");
    write(&format!("{dir}/.output.log.tmp"), b"half a log");
    write(&format!("{dir}/sub/deep.txt"), b"deep");
    write(&format!("{dir}/big.bin"), &vec![b'x'; MIB]);
    link(&out.place(c), &format!("{dir}/to-folder"));
    link(&out.file_txt(), &format!("{dir}/to-file"));
    link(&out.absent(), &format!("{dir}/to-nothing"));
}

/// A line of a log of this stream with this text, at this time and not continued.
pub fn entry(at: Timestamp, stream: LogStream, text: &str) -> LogEntry {
    LogEntry::Line(LogLine {
        at,
        stream,
        continued: false,
        text: text.to_owned(),
    })
}

/// The entries of an answer, without their positions.
pub fn entries_of(read: &LogRead) -> Vec<LogEntry> {
    read.answer
        .entries
        .iter()
        .map(|item: &LogItem| item.entry.clone())
        .collect()
}

/// The lines that `line(text)` writes for these texts: the time `T0`, the stream `Out`.
pub fn out_lines(texts: &[&str]) -> Vec<LogEntry> {
    texts
        .iter()
        .map(|text| entry(t0(), LogStream::Out, text))
        .collect()
}

/// A limit of the read of a log.
pub fn nz(n: u32) -> Option<NonZeroU32> {
    Some(NonZeroU32::new(n).unwrap())
}

// The five methods, each through `ready`.

/// `create(c)` of the test cases, on this store value.
#[track_caller]
pub fn create(store: &FileStore, c: &RunId) -> Result<CommandFiles, CommandError> {
    ready(store.create_command(c))
}

/// `create(c)` that must be `Ok`.
#[track_caller]
pub fn created(store: &FileStore, c: &RunId) -> CommandFiles {
    match create(store, c) {
        Ok(files) => files,
        Err(error) => panic!("create_command({c}) failed: {error:?}"),
    }
}

/// `result(c)` of the test cases, on this store value.
#[track_caller]
pub fn result(store: &FileStore, c: &RunId) -> Result<Option<StepResult>, CommandError> {
    ready(store.command_result(c))
}

/// `log(c, limit, max_bytes)` of the test cases, on this store value, outside a runtime.
#[track_caller]
pub fn log(
    store: &FileStore,
    c: &RunId,
    limit: Option<NonZeroU32>,
    max_bytes: Option<NonZeroU32>,
) -> Result<LogRead, CommandError> {
    ready(store.command_log(c, limit, max_bytes))
}

/// `log(c, limit, max_bytes)` that must be `Ok`.
#[track_caller]
pub fn logged(
    store: &FileStore,
    c: &RunId,
    limit: Option<NonZeroU32>,
    max_bytes: Option<NonZeroU32>,
) -> LogRead {
    match log(store, c, limit, max_bytes) {
        Ok(read) => read,
        Err(error) => panic!("command_log({c}, {limit:?}, {max_bytes:?}) failed: {error:?}"),
    }
}

/// `remove(c)` of the test cases, on this store value.
#[track_caller]
pub fn remove(store: &FileStore, c: &RunId) -> Result<bool, CommandError> {
    ready(store.remove_command(c))
}

/// `sweep()` of the test cases, on this store value.
#[track_caller]
pub fn sweep(store: &FileStore) -> Result<CommandSweep, CommandError> {
    ready(store.sweep_commands())
}

/// `sweep()` that must be `Ok`.
#[track_caller]
pub fn swept(store: &FileStore) -> CommandSweep {
    match sweep(store) {
        Ok(sweep) => sweep,
        Err(error) => panic!("sweep_commands() failed: {error:?}"),
    }
}

/// The four counters of a sweep are these: `removed`, `in_use`, `foreign`, `failed`. And
/// `first_failure` is `None` exactly when `failed` is 0 (section 5).
#[track_caller]
pub fn assert_sweep(sweep: &CommandSweep, removed: u32, in_use: u32, foreign: u32, failed: u32) {
    assert_eq!(
        (sweep.removed, sweep.in_use, sweep.foreign, sweep.failed),
        (removed, in_use, foreign, failed),
        "removed, in_use, foreign and failed of {sweep:?}"
    );
    assert_eq!(
        sweep.first_failure.is_none(),
        sweep.failed == 0,
        "first_failure of {sweep:?}"
    );
}

// What an error says.

/// The name of the variant of a `StorageError` and its path.
fn storage(error: &StorageError) -> (&'static str, String) {
    match error {
        StorageError::CreateFolder { path, .. } => ("CreateFolder", path.clone()),
        StorageError::ListFolder { path, .. } => ("ListFolder", path.clone()),
        StorageError::Inspect { path, .. } => ("Inspect", path.clone()),
        StorageError::Read { path, .. } => ("Read", path.clone()),
        StorageError::Write { path, .. } => ("Write", path.clone()),
        StorageError::Remove { path, .. } => ("Remove", path.clone()),
    }
}

/// What an error of the read of a log says, as far as a case of this task names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogSaid {
    NoLog(String),
    NotAFile(String),
    NotALog(String),
    Unsupported(String),
    /// Any other variant, as it prints itself.
    Other(String),
}

/// What a `CommandError` says, in a form that can be compared: the variant with its ids and
/// its paths. The cause that the operating system or `serde_json` names is never compared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    NotOwned(RunId),
    IdTaken {
        command: RunId,
        path: String,
    },
    NotAFolder(String),
    NotAFile(String),
    /// `Document`, with the path and the name of the variant of `ReadError`.
    Document(String, &'static str),
    Misplaced {
        path: String,
        found: RunId,
    },
    Park {
        from: String,
        to: String,
    },
    RemoveFolder(String),
    Log(LogSaid),
    /// `Storage`, with the name of the variant of `StorageError` and its path.
    Storage(&'static str, String),
}

/// What an error says. Every variant of `CommandError` is named: one more or one less does
/// not compile.
pub fn said(error: &CommandError) -> Said {
    match error {
        CommandError::NotOwned { command } => Said::NotOwned(command.clone()),
        CommandError::IdTaken { command, path } => Said::IdTaken {
            command: command.clone(),
            path: path.clone(),
        },
        CommandError::NotAFolder { path } => Said::NotAFolder(path.clone()),
        CommandError::NotAFile { path } => Said::NotAFile(path.clone()),
        CommandError::Document { path, source } => {
            let reason = match source {
                ReadError::Invalid { .. } => "Invalid",
                ReadError::Unsupported { .. } => "Unsupported",
            };
            Said::Document(path.clone(), reason)
        }
        CommandError::Misplaced { path, found } => Said::Misplaced {
            path: path.clone(),
            found: found.clone(),
        },
        CommandError::Park { from, to, .. } => Said::Park {
            from: from.clone(),
            to: to.clone(),
        },
        CommandError::RemoveFolder { path, .. } => Said::RemoveFolder(path.clone()),
        CommandError::Log(error) => Said::Log(match error {
            ReadLogError::NoLog { path } => LogSaid::NoLog(path.clone()),
            ReadLogError::NotAFile { path } => LogSaid::NotAFile(path.clone()),
            ReadLogError::NotALog { path } => LogSaid::NotALog(path.clone()),
            ReadLogError::Unsupported { path, .. } => LogSaid::Unsupported(path.clone()),
            other => LogSaid::Other(format!("{other:?}")),
        }),
        CommandError::Storage(error) => {
            let (variant, path) = storage(error);
            Said::Storage(variant, path)
        }
    }
}

/// What the error of a call says. The call must be `Err`.
#[track_caller]
pub fn refused<T: Debug>(answer: Result<T, CommandError>) -> Said {
    match answer {
        Ok(value) => panic!("the call gave {value:?} and no error"),
        Err(error) => said(&error),
    }
}

/// `NotOwned { command: c }`.
pub fn not_owned(c: &RunId) -> Said {
    Said::NotOwned(c.clone())
}

/// `IdTaken { command: c, path }`.
pub fn id_taken(c: &RunId, path: String) -> Said {
    Said::IdTaken {
        command: c.clone(),
        path,
    }
}

/// `Log(NoLog { path })`.
pub fn no_log(path: String) -> Said {
    Said::Log(LogSaid::NoLog(path))
}

// The twin, and the runs of case 46.

/// The run with this id of the workflow `portal-export` in the space `team`.
pub fn run_of(run_id: RunId) -> RunRef {
    RunRef {
        space: "team".parse().unwrap(),
        workflow: "portal-export".parse().unwrap(),
        run_id,
    }
}

/// `state(r, status)` of the test cases of 113.
fn state(r: &RunRef, status: RunStatus) -> RunState {
    let started_at = r.run_id.start();
    RunState {
        format: RunState::FORMAT,
        run_id: r.run_id.clone(),
        space: r.space.clone(),
        workflow: r.workflow.clone(),
        status,
        started_at,
        ended_at: status.is_finished().then(|| plus(started_at, 7 * 60)),
        requests: Vec::new(),
    }
}

/// `context(r)` of the test cases of 113.
fn context(r: &RunRef) -> RunContext {
    RunContext {
        format: RunContext::FORMAT,
        run_id: r.run_id.clone(),
        space: r.space.clone(),
        workflow: r.workflow.clone(),
        workflow_version: 7,
        workflow_hash: ContentHash::of(YAML),
        trigger: Trigger::Manual,
        started_by: Actor::User {
            name: "alice".to_owned(),
        },
        started_at: r.run_id.start(),
        interval: Interval::new(ts("2026-12-09T03:00:00Z"), ts("2026-12-10T03:00:00Z")).unwrap(),
        run_attempt: 1,
        params: BTreeMap::new(),
        overridden: BTreeSet::new(),
        vars: BTreeMap::new(),
        source_root: None,
    }
}

/// The step state that `full` of 113 creates a run with: the step `fetch`, waiting and without
/// attempts.
fn waiting(r: &RunRef) -> StepState {
    StepState {
        format: StepState::FORMAT,
        run_id: r.run_id.clone(),
        step: step_named("fetch"),
        status: StepStatus::Waiting,
        not_run: None,
        reused_from: None,
        retry_at: None,
        invocation: None,
        attempts: Vec::new(),
    }
}

/// The step state that `full` of 113 writes next: one ended attempt, number 1.
fn attempted(r: &RunRef) -> StepState {
    let started_at = r.run_id.start();
    StepState {
        status: StepStatus::Success,
        attempts: vec![Attempt {
            number: 1,
            started_at,
            ended_at: Some(plus(started_at, 30)),
            exit_code: Some(0),
            signal: None,
            reason: None,
            detail: None,
            process: None,
            log_stop: None,
        }],
        ..waiting(r)
    }
}

/// The run made through `RunStore` of the store value, as the test cases of 113 make one:
/// `create_run` with the status `Queued`; with a step, the state of the step `fetch` with its
/// one ended attempt; then `write_run_state` when the status is another one. Without a step
/// this is `made(r, status)` of 113, and with one `full(r, status)` before its log.
async fn make_run(store: &FileStore, r: &RunRef, with_step: bool, status: RunStatus) {
    let new = NewRun {
        state: state(r, RunStatus::Queued),
        context: context(r),
        workflow: YAML.to_vec(),
        steps: if with_step {
            vec![waiting(r)]
        } else {
            Vec::new()
        },
    };
    if let Err(error) = store.create_run(&new).await {
        panic!("the run {r:?} was not created: {error:?}");
    }
    if with_step && let Err(error) = store.write_step_state(r, &attempted(r)).await {
        panic!("the step state of the run {r:?} was not written: {error:?}");
    }
    if status != RunStatus::Queued
        && let Err(error) = store.write_run_state(&state(r, status)).await
    {
        panic!("the state {status:?} of the run {r:?} was not written: {error:?}");
    }
}

/// `made(r, status)` of the test cases of 113: the run is made through the store value,
/// outside a runtime.
pub fn made(store: &FileStore, r: &RunRef, status: RunStatus) {
    ready(make_run(store, r, false, status));
}

/// `twin` of the test cases: the run `RunId::new(T0 + 59 minutes, 0)` of the workflow
/// `portal-export` in the space `team`, made through `RunStore` of a store value as `full` of
/// the test cases of 113 makes a run, with the status `Success`: its one step `fetch` has one
/// attempt, number 1, with an end time.
pub struct Twin {
    run: RunRef,
    log_file: String,
}

impl Twin {
    /// Makes the run of the twin through this store value. Outside a runtime the future is
    /// ready at its first poll.
    pub async fn make(store: &FileStore) -> Twin {
        let run = run_of(c(59));
        make_run(store, &run, true, RunStatus::Success).await;
        let log_file = store.attempt_files(&run, &step_named("fetch"), 1).log_file;
        Twin { run, log_file }
    }

    /// `twin(bytes, limit, max_bytes)`: the bytes by hand at the log of the attempt, and then
    /// `LogStore::read_log` with no `attempt`, no `after` and no `search`, which must be `Ok`.
    /// Outside a runtime the future is ready at its first poll.
    pub async fn read(
        &self,
        store: &FileStore,
        bytes: &[u8],
        limit: Option<NonZeroU32>,
        max_bytes: Option<NonZeroU32>,
    ) -> LogRead {
        write(&self.log_file, bytes);
        let request = RunLogRequest {
            space: self.run.space.clone(),
            workflow: self.run.workflow.clone(),
            run_id: self.run.run_id.clone(),
            step: step_named("fetch"),
            attempt: None,
            after: None,
            search: None,
            limit,
            max_bytes,
        };
        match store.read_log(&request).await {
            Ok(read) => read,
            Err(error) => panic!("the read of the twin failed: {error:?}"),
        }
    }
}

/// `twin(bytes, limit, max_bytes)` of the test cases, outside a runtime, for a test that asks
/// for one twin: the run is made and its log is read, both through this store value.
pub fn twin(
    store: &FileStore,
    bytes: &[u8],
    limit: Option<NonZeroU32>,
    max_bytes: Option<NonZeroU32>,
) -> LogRead {
    let twin = ready(Twin::make(store));
    ready(twin.read(store, bytes, limit, max_bytes))
}
