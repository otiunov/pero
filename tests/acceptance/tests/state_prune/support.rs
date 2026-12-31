//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`, and
//! the rules T1 to T5 of section 6 of the specification.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;
use std::fs::{self, File};
use std::future::Future;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use pero_contracts::api::{RunLogRequest, RunRef, RunSummary};
use pero_contracts::state::{
    Actor, Attempt, CommandList, RunContext, RunState, RunStatus, StateFile, StepKey, StepState,
    StepStatus, Trigger,
};
use pero_contracts::{ContentHash, Duration, Interval, RunId, StepId, Timestamp};
use pero_state::{
    BlockReason, FileStore, ForeignEntries, ListRunsError, LogsRemoval, NewRun, OldRuns,
    OldRunsQuery, PruneError, PruneStore, RunPage, RunQuery, RunRemoval, RunScope, RunStanding,
    RunStore, StorageError, Sweep, TreeSize,
};
use tempfile::TempDir;

/// `YAML` of the test cases: the bytes of a small workflow file with the one step `fetch`.
pub const YAML: &[u8] =
    b"format: 1\nname: portal-export\nsteps:\n  - id: fetch\n    run: echo hi\n    timeout: 1m\n";

/// `LOG` of the test cases. The cleanup never reads a log.
pub const LOG: &[u8] = b"pero-log 1\nnot an entry\n";

/// The length of the file of `OUT/big`, and of `big.bin` of case 85.
pub const MIB: u64 = 1_048_576;

/// The grace period as the number of the specification, one hour in seconds. The fixtures use
/// the number and not the constant of the crate, so that a wrong constant is noticed.
const GRACE_SECS: u64 = 3_600;

/// What `pero_acceptance::tree` gives: every entry below a folder by its name, with the bytes
/// of a file and `None` for anything else.
pub type Tree = BTreeMap<String, Option<Vec<u8>>>;

/// What one entry is, taken with `std::fs` and without following a link.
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

/// The picture of the folder at the path (T4). No link is followed.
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

/// Everything below `TMP` at one moment: `tree()` of the test cases, and beside it the kind
/// of every entry, the permission bits of the folders and the files, and the text of every
/// link, which `tree()` does not tell apart.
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

    /// Whether nothing is below `TMP`.
    pub fn is_empty(&self) -> bool {
        self.tree.is_empty() && self.picture.is_empty()
    }

    /// Whether the entry with this name, relative to `TMP`, was there.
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
}

/// The temporary folder of one test: `TMP`, and `ROOT` in it (T1).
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
        let guard = tempfile::tempdir().unwrap();
        let path = guard.path().canonicalize().unwrap();
        let Some(text) = path.to_str() else {
            panic!("the temporary folder {} is not UTF-8", path.display());
        };
        let text = text.to_owned();
        let root = format!("{text}/data");
        Tmp {
            guard,
            path,
            text,
            root,
        }
    }

    /// `ROOT`: `TMP/data`, which does not exist when a test starts.
    pub fn root(&self) -> &str {
        &self.root
    }

    /// `store()` of the test cases: a new store value over `ROOT`. Before the store is built,
    /// the canonical path of the folder that holds `ROOT` must be the canonical path of the
    /// temporary folder that this value holds (T3).
    pub fn store(&self) -> FileStore {
        let Some(parent) = Path::new(&self.root).parent() else {
            panic!("the data root {} has no folder above it", self.root);
        };
        let parent = match parent.canonicalize() {
            Ok(parent) => parent,
            Err(error) => panic!("cannot resolve {}: {error}", parent.display()),
        };
        let held = match self.guard.path().canonicalize() {
            Ok(held) => held,
            Err(error) => panic!("cannot resolve the temporary folder of the test: {error}"),
        };
        assert_eq!(
            parent, held,
            "the data root {} does not lie directly in the temporary folder of the test",
            self.root
        );
        FileStore::new(self.root()).unwrap()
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
    fn relative(&self, path: &str) -> String {
        match path
            .strip_prefix(&self.text)
            .and_then(|rest| rest.strip_prefix('/'))
        {
            Some(relative) => relative.to_owned(),
            None => panic!("{path} is not below {}", self.text),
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

    /// `RUNS`.
    pub fn runs(&self) -> String {
        format!("{}/runs", self.root)
    }

    /// `ACTIVE`.
    pub fn active(&self) -> String {
        format!("{}/active", self.root)
    }

    /// `WF`: the folder of the workflow `portal-export` of the space `team`.
    pub fn wf(&self) -> String {
        format!("{}/runs/team/portal-export", self.root)
    }

    /// `SPACE(r)`.
    pub fn space_of(&self, r: &RunRef) -> String {
        format!("{}/runs/{}", self.root, r.space)
    }

    /// `WF(r)`.
    pub fn wf_of(&self, r: &RunRef) -> String {
        format!("{}/{}", self.space_of(r), r.workflow)
    }

    /// `DIR(r)`.
    pub fn dir(&self, r: &RunRef) -> String {
        format!("{}/{}", self.wf_of(r), r.run_id)
    }

    /// `RUN(r)`.
    pub fn run(&self, r: &RunRef) -> String {
        format!("{}/run.json", self.dir(r))
    }

    /// The path of `context.json` of the run.
    pub fn context(&self, r: &RunRef) -> String {
        format!("{}/context.json", self.dir(r))
    }

    /// `STEPS(r)`.
    pub fn steps(&self, r: &RunRef) -> String {
        format!("{}/steps", self.dir(r))
    }

    /// The step folder of the step `fetch` of the run.
    pub fn fetch(&self, r: &RunRef) -> String {
        format!("{}/fetch", self.steps(r))
    }

    /// `MARKER(r)`.
    pub fn marker(&self, r: &RunRef) -> String {
        format!("{}/{}", self.active(), marker_name(r))
    }

    /// The path in `ACTIVE` of the temporary file of the marker of the run.
    pub fn temporary_marker(&self, r: &RunRef) -> String {
        format!("{}/.{}.tmp", self.active(), marker_name(r))
    }

    /// `PARKED(r)`.
    pub fn parked(&self, r: &RunRef) -> String {
        format!("{}/{}", self.wf_of(r), parked_name(&r.run_id))
    }

    /// `hand(r, status)` of the test cases: by hand the folder `DIR(r)` with its two documents
    /// and nothing else.
    pub fn hand(&self, r: &RunRef, status: RunStatus) {
        write(&self.run(r), &json(&state(r, status)));
        write(&self.context(r), &json(&context(r)));
    }

    /// `hand_marker(r)` of the test cases: by hand the file `MARKER(r)` with no bytes.
    pub fn hand_marker(&self, r: &RunRef) {
        write(&self.marker(r), b"");
    }

    /// `empty(r)` of the test cases: by hand the folder `DIR(r)` with nothing in it.
    pub fn empty(&self, r: &RunRef) {
        folder(&self.dir(r));
    }

    /// One call of `old_runs` on a new store value, outside a runtime, through `ready`.
    fn list(&self, after: Option<&RunRef>, limit: u32) -> Result<OldRuns, ListRunsError> {
        let query = OldRunsQuery {
            after: after.cloned(),
            limit,
        };
        ready(self.store().old_runs(&query))
    }

    /// `old_runs(after, L)` of the test cases. It must be `Ok`.
    #[track_caller]
    pub fn old_runs(&self, after: Option<&RunRef>, limit: u32) -> OldRuns {
        match self.list(after, limit) {
            Ok(answer) => answer,
            Err(error) => panic!("old_runs({after:?}, {limit}) failed: {error:?}"),
        }
    }

    /// `old_runs(after, L)` that must be `Err`.
    #[track_caller]
    pub fn old_runs_refused(&self, after: Option<&RunRef>, limit: u32) -> ListRunsError {
        match self.list(after, limit) {
            Ok(answer) => panic!("old_runs({after:?}, {limit}) gave {answer:?}"),
            Err(error) => error,
        }
    }

    /// A *walk* of the test cases: `old_runs` without `after`, and then with the `next` of
    /// the answer before, until an answer has no `next`.
    #[track_caller]
    pub fn walk(&self, limit: u32) -> Vec<OldRuns> {
        let mut after: Option<RunRef> = None;
        let mut answers = Vec::new();
        loop {
            assert!(
                answers.len() < 100,
                "the walk with the limit {limit} does not end"
            );
            let answer = self.old_runs(after.as_ref(), limit);
            let next = answer.next.clone();
            answers.push(answer);
            match next {
                Some(address) => after = Some(address),
                None => return answers,
            }
        }
    }

    /// `standing(r)` of the test cases. It must be `Ok`.
    #[track_caller]
    pub fn standing(&self, r: &RunRef) -> RunStanding {
        match ready(self.store().run_standing(r)) {
            Ok(standing) => standing,
            Err(error) => panic!("run_standing({r:?}) failed: {error:?}"),
        }
    }

    /// `remove(r, now)` of the test cases. It must be `Ok`.
    #[track_caller]
    pub fn remove(&self, r: &RunRef, now: Timestamp) -> RunRemoval {
        match ready(self.store().remove_run(r, now)) {
            Ok(removal) => {
                if let RunRemoval::Removed { freed, .. } = &removal {
                    assert_blocks(*freed);
                }
                removal
            }
            Err(error) => panic!("remove_run({r:?}, {now}) failed: {error:?}"),
        }
    }

    /// `remove(r, now)` that must be `Err`.
    #[track_caller]
    pub fn remove_refused(&self, r: &RunRef, now: Timestamp) -> PruneError {
        match ready(self.store().remove_run(r, now)) {
            Ok(removal) => panic!("remove_run({r:?}, {now}) gave {removal:?}"),
            Err(error) => error,
        }
    }

    /// `remove_logs(r)` of the test cases. It must be `Ok`.
    #[track_caller]
    pub fn remove_logs(&self, r: &RunRef) -> LogsRemoval {
        match ready(self.store().remove_run_logs(r)) {
            Ok(removal) => {
                if let LogsRemoval::Removed { freed } = &removal {
                    assert_blocks(*freed);
                }
                removal
            }
            Err(error) => panic!("remove_run_logs({r:?}) failed: {error:?}"),
        }
    }

    /// `sweep(now)` of the test cases. It must be `Ok`.
    #[track_caller]
    pub fn sweep(&self, now: Timestamp) -> Sweep {
        match ready(self.store().sweep_leftovers(now)) {
            Ok(sweep) => {
                assert_blocks(sweep.freed);
                sweep
            }
            Err(error) => panic!("sweep_leftovers({now}) failed: {error:?}"),
        }
    }

    /// `sweep(now)` that must be `Err`.
    #[track_caller]
    pub fn sweep_refused(&self, now: Timestamp) -> PruneError {
        match ready(self.store().sweep_leftovers(now)) {
            Ok(sweep) => panic!("sweep_leftovers({now}) gave {sweep:?}"),
            Err(error) => error,
        }
    }

    /// `size()` of the test cases. It must be `Ok`.
    #[track_caller]
    pub fn size(&self) -> TreeSize {
        match ready(self.store().runs_size()) {
            Ok(size) => {
                assert_blocks(size);
                size
            }
            Err(error) => panic!("runs_size() failed: {error:?}"),
        }
    }

    /// `size()` that must be `Err`.
    #[track_caller]
    pub fn size_refused(&self) -> PruneError {
        match ready(self.store().runs_size()) {
            Ok(size) => panic!("runs_size() gave {size:?}"),
            Err(error) => error,
        }
    }
}

/// `OUT` of the test cases: a second temporary folder of the same test, into which every link
/// “beside the data root” leads (T4). No store is ever built over it.
pub struct Out {
    /// Removes the folder when the test ends.
    _guard: TempDir,
    text: String,
}

impl Out {
    /// A new second temporary folder, with its path resolved once.
    pub fn new() -> Out {
        let guard = tempfile::tempdir().unwrap();
        let path = guard.path().canonicalize().unwrap();
        let Some(text) = path.to_str() else {
            panic!("the temporary folder {} is not UTF-8", path.display());
        };
        let text = text.to_owned();
        Out {
            _guard: guard,
            text,
        }
    }

    /// `OUT`, as a text.
    pub fn path(&self) -> &str {
        &self.text
    }

    /// `OUT/run` of the test cases, made for the run: a folder with the two files of `hand`,
    /// with the status `Success`. Returns its path.
    pub fn run(&self, r: &RunRef) -> String {
        let dir = format!("{}/run", self.text);
        run_folder(&dir, r);
        dir
    }

    /// `OUT/wf`: a folder that holds `<run id>` like `OUT/run`. Returns its path.
    pub fn wf(&self, r: &RunRef) -> String {
        let dir = format!("{}/wf", self.text);
        run_folder(&format!("{dir}/{}", r.run_id), r);
        dir
    }

    /// `OUT/space`: a folder that holds `<workflow>/<run id>` like `OUT/run`. Returns its
    /// path.
    pub fn space(&self, r: &RunRef) -> String {
        let dir = format!("{}/space", self.text);
        run_folder(&format!("{dir}/{}/{}", r.workflow, r.run_id), r);
        dir
    }

    /// `OUT/runs`: a folder that holds `<space>/<workflow>/<run id>` like `OUT/run`. Returns
    /// its path.
    pub fn runs(&self, r: &RunRef) -> String {
        let dir = format!("{}/runs", self.text);
        run_folder(&format!("{dir}/{}/{}/{}", r.space, r.workflow, r.run_id), r);
        dir
    }

    /// `OUT/big` of the test cases: a folder with one file of 1 048 576 bytes. Returns the
    /// path of the folder; the file is `big_file()`.
    pub fn big(&self) -> String {
        write(&self.big_file(), &noise(MIB));
        format!("{}/big", self.text)
    }

    /// The path of the file of `OUT/big`.
    pub fn big_file(&self) -> String {
        format!("{}/big/file.bin", self.text)
    }

    /// `outside()` of the test cases: the picture of `OUT`.
    pub fn picture(&self) -> Picture {
        picture(&self.text)
    }

    /// `OUT` is as it was when the picture was taken (T4).
    #[track_caller]
    pub fn assert_unchanged(&self, before: &Picture) {
        let after = self.picture();
        assert!(
            *before == after,
            "the folder beside the data root changed: {:?}",
            differing(before, &after)
        );
    }
}

/// By hand, in the folder at the path, the two files of `hand(r, Success)`.
pub fn run_folder(dir: &str, r: &RunRef) {
    write(
        &format!("{dir}/run.json"),
        &json(&state(r, RunStatus::Success)),
    );
    write(&format!("{dir}/context.json"), &json(&context(r)));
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

/// Syncs the file at the path with `File::sync_all` (case 85).
pub fn sync(path: &str) {
    let synced = File::open(path).and_then(|file| file.sync_all());
    if let Err(error) = synced {
        panic!("cannot sync the file {path}: {error}");
    }
}

/// Writes a file by hand and syncs it.
pub fn write_synced(path: &str, bytes: &[u8]) {
    write(path, bytes);
    sync(path);
}

/// Makes a symbolic link at `path` that leads to `target`, with the folders above it.
pub fn link(target: &str, path: &str) {
    folders_above(path);
    if let Err(error) = symlink(target, path) {
        panic!("cannot make the link {path} to {target}: {error}");
    }
}

/// The bytes of the file at the path.
pub fn read(path: &str) -> Vec<u8> {
    match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => panic!("cannot read the file {path}: {error}"),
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

/// The permission bits of the entry at the path. No link is followed.
pub fn mode(path: &str) -> u32 {
    match fs::symlink_metadata(path) {
        Ok(entry) => entry.permissions().mode() & 0o7777,
        Err(error) => panic!("cannot look at {path}: {error}"),
    }
}

/// `len` bytes that do not compress: the output of a fixed generator.
pub fn noise(len: u64) -> Vec<u8> {
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut bytes = Vec::new();
    while (bytes.len() as u64) < len {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        bytes.extend_from_slice(&state.to_le_bytes());
    }
    bytes.truncate(usize::try_from(len).unwrap());
    bytes
}

/// The timestamp that the text names.
pub fn ts(text: &str) -> Timestamp {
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

/// `id(n)` of the test cases: the run id of `T0` plus `n` minutes with the suffix `0000`.
pub fn id(n: u64) -> RunId {
    RunId::new(plus(t0(), 60 * n), 0)
}

/// `rr(space, workflow, n)` of the test cases.
pub fn rr(space: &str, workflow: &str, n: u64) -> RunRef {
    RunRef {
        space: space.parse().unwrap(),
        workflow: workflow.parse().unwrap(),
        run_id: id(n),
    }
}

/// `r(n)` of the test cases: the run `id(n)` of the workflow `portal-export` in the space
/// `team`.
pub fn r(n: u64) -> RunRef {
    rr("team", "portal-export", n)
}

/// `r(n)` for every `n` from `first` to `last`: the oldest first.
pub fn rs(first: u64, last: u64) -> Vec<RunRef> {
    (first..=last).map(r).collect()
}

/// `start(n)` of the test cases: `T0` plus `n` minutes.
pub fn start(n: u64) -> Timestamp {
    id(n).start()
}

/// `old(n)` of the test cases: the first moment at which `id(n)` is old.
pub fn old(n: u64) -> Timestamp {
    plus(start(n), GRACE_SECS)
}

/// `young(n)` of the test cases: one millisecond before `old(n)`.
pub fn young(n: u64) -> Timestamp {
    Timestamp::from_unix_millis(old(n).as_unix_millis() - 1).unwrap()
}

/// `LATER` of the test cases: `T0` plus 30 days.
pub fn later() -> Timestamp {
    plus(t0(), 30 * 24 * 3_600)
}

/// The name of the marker of a run: `<space>.<workflow>.<run id>.json`.
pub fn marker_name(r: &RunRef) -> String {
    format!("{}.{}.{}.json", r.space, r.workflow, r.run_id)
}

/// The parked name of a run id: `.<run id>.removed`.
pub fn parked_name(run_id: &RunId) -> String {
    format!(".{run_id}.removed")
}

/// `state(r, status)` of the test cases.
pub fn state(r: &RunRef, status: RunStatus) -> RunState {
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

/// `context(r)` of the test cases.
pub fn context(r: &RunRef) -> RunContext {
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

/// The bytes of `to_json()` of a document that this build writes.
pub fn json<T: StateFile + Debug>(document: &T) -> Vec<u8> {
    match document.to_json() {
        Ok(bytes) => bytes,
        Err(error) => panic!("{document:?} was not written: {error}"),
    }
}

/// The key of the step `fetch`.
pub fn step() -> StepKey {
    StepKey::Step(StepId::new("fetch").unwrap())
}

/// The key of the first command of the hook `on_failure`: `on_failure.0`.
pub fn hook() -> StepKey {
    StepKey::Entry {
        list: CommandList::OnFailure,
        index: 0,
    }
}

/// The step state that `full` creates a run with: the step `fetch`, waiting and without
/// attempts.
pub fn waiting(r: &RunRef) -> StepState {
    StepState {
        format: StepState::FORMAT,
        run_id: r.run_id.clone(),
        step: step(),
        status: StepStatus::Waiting,
        not_run: None,
        reused_from: None,
        retry_at: None,
        invocation: None,
        attempts: Vec::new(),
    }
}

/// The step state that `full` writes next: that of the step `fetch` with one ended attempt,
/// number 1.
pub fn attempted(r: &RunRef) -> StepState {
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

/// `create_run` of the run with the status `Queued` and these step states.
fn create(store: &FileStore, r: &RunRef, steps: Vec<StepState>) {
    let new = NewRun {
        state: state(r, RunStatus::Queued),
        context: context(r),
        workflow: YAML.to_vec(),
        steps,
    };
    if let Err(error) = ready(store.create_run(&new)) {
        panic!("the run {r:?} was not created: {error:?}");
    }
}

/// `write_run_state(&state(r, status))` when the status is not `Queued`. For a finished
/// status the store has removed the marker afterwards (110, W4).
fn finish(store: &FileStore, r: &RunRef, status: RunStatus) {
    if status != RunStatus::Queued
        && let Err(error) = ready(store.write_run_state(&state(r, status)))
    {
        panic!("the state {status:?} of the run {r:?} was not written: {error:?}");
    }
    let marker = format!("{}/active/{}", store.data_root(), marker_name(r));
    assert_eq!(
        is_file(&marker),
        !status.is_finished(),
        "the marker {marker} of a run with the status {status:?}"
    );
}

/// `made(r, status)` of the test cases: the run is made through the store value.
pub fn made(store: &FileStore, r: &RunRef, status: RunStatus) {
    create(store, r, Vec::new());
    finish(store, r, status);
}

/// `full(r, status)` of the test cases: a run with a step, made through the store value, with
/// the log of its one attempt written by hand. `DIR(r)` then holds exactly `workflow.yaml`,
/// `context.json`, `run.json`, `steps/fetch/state.json` and `steps/fetch/attempt-1.log`: a
/// weight of 8 entries.
pub fn full(store: &FileStore, r: &RunRef, status: RunStatus) {
    create(store, r, vec![waiting(r)]);
    if let Err(error) = ready(store.write_step_state(r, &attempted(r))) {
        panic!("the step state of the run {r:?} was not written: {error:?}");
    }
    write(&store.attempt_files(r, &step(), 1).log_file, LOG);
    finish(store, r, status);
}

/// The sum of the lengths of the files that `full(r, status)` leaves in `DIR(r)`.
pub fn full_bytes(r: &RunRef, status: RunStatus) -> u64 {
    let lengths = [
        YAML.len(),
        json(&context(r)).len(),
        json(&state(r, status)).len(),
        json(&attempted(r)).len(),
        LOG.len(),
    ];
    lengths.iter().map(|length| *length as u64).sum()
}

/// Adds the weight of the entry at the path, and of everything below it, to the total.
fn add_weight(path: &Path, total: &mut TreeSize) {
    let seen = match fs::symlink_metadata(path) {
        Ok(seen) => seen,
        Err(error) => panic!("cannot look at {}: {error}", path.display()),
    };
    total.entries += 1;
    total.on_disk += 512 * seen.blocks();
    if seen.is_file() {
        total.bytes += seen.len();
    }
    if seen.is_dir() {
        let entries = match fs::read_dir(path) {
            Ok(entries) => entries,
            Err(error) => panic!("cannot list the folder {}: {error}", path.display()),
        };
        for entry in entries {
            match entry {
                Ok(entry) => add_weight(&entry.path(), total),
                Err(error) => panic!("cannot list the folder {}: {error}", path.display()),
            }
        }
    }
}

/// `weight(path)` of the test cases: the `TreeSize` of the entry at the path, computed with
/// `std::fs` as section 7 of the specification defines it, following no link.
pub fn weight(path: &str) -> TreeSize {
    let mut total = TreeSize::default();
    add_weight(Path::new(path), &mut total);
    total
}

/// The sum of `weight` of the entries of the folder at the path; the folder itself is not
/// counted.
pub fn weight_below(path: &str) -> TreeSize {
    let mut total = TreeSize::default();
    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(error) => panic!("cannot list the folder {path}: {error}"),
    };
    for entry in entries {
        match entry {
            Ok(entry) => add_weight(&entry.path(), &mut total),
            Err(error) => panic!("cannot list the folder {path}: {error}"),
        }
    }
    total
}

/// A weight of this many entries and bytes. Its `on_disk` is not compared by `assert_weight`.
pub fn entries_and_bytes(entries: u64, bytes: u64) -> TreeSize {
    TreeSize {
        bytes,
        on_disk: 0,
        entries,
    }
}

/// Two weights are *equal* for a case: their `bytes` and their `entries` are equal.
#[track_caller]
pub fn assert_weight(got: TreeSize, want: TreeSize, what: &str) {
    assert_eq!(
        (got.entries, got.bytes),
        (want.entries, want.bytes),
        "the entries and the bytes of {what}: got {got:?}, want {want:?}"
    );
}

/// The `on_disk` of a weight that a store method answered is a multiple of 512.
#[track_caller]
pub fn assert_blocks(size: TreeSize) {
    assert_eq!(size.on_disk % 512, 0, "{size:?}");
}

/// `Finished` as `state(r(n), status)` gives it: the status, `start(n)` and seven minutes
/// later.
pub fn finished(n: u64, status: RunStatus) -> RunStanding {
    RunStanding::Finished {
        status,
        started_at: start(n),
        ended_at: Some(plus(start(n), 7 * 60)),
    }
}

/// `Blocked` with this path and this reason.
pub fn blocked(path: String, reason: BlockReason) -> RunStanding {
    RunStanding::Blocked { path, reason }
}

/// A *clean* answer of `old_runs` with these runs and this `next`.
pub fn page(runs: &[RunRef], next: Option<&RunRef>) -> OldRuns {
    OldRuns {
        runs: runs.to_vec(),
        next: next.cloned(),
        foreign: ForeignEntries::default(),
    }
}

/// The standing and the weight of a removal that must be `Removed`.
#[track_caller]
pub fn removed(removal: RunRemoval) -> (RunStanding, TreeSize) {
    match removal {
        RunRemoval::Removed { standing, freed } => (standing, freed),
        RunRemoval::Kept(standing) => panic!("the run was kept: {standing:?}"),
    }
}

/// The removal is `Removed` with this standing and a weight *equal* to this one.
#[track_caller]
pub fn assert_removed(removal: RunRemoval, standing: &RunStanding, freed: TreeSize) {
    let (was, got) = removed(removal);
    assert_eq!(&was, standing);
    assert_weight(got, freed, "what the removal of the run freed");
}

/// The weight of a removal of logs that must be `Removed`.
#[track_caller]
pub fn logs_removed(removal: LogsRemoval) -> TreeSize {
    match removal {
        LogsRemoval::Removed { freed } => freed,
        LogsRemoval::Kept(standing) => panic!("the logs were kept: {standing:?}"),
    }
}

/// The sweep removed this many parked folders and temporary files, freed a weight *equal* to
/// this one, and met no refusal.
#[track_caller]
pub fn assert_swept(sweep: &Sweep, parked: u32, temporary: u32, freed: TreeSize) {
    assert_eq!(
        (sweep.parked, sweep.temporary, sweep.failed),
        (parked, temporary, 0),
        "parked, temporary and failed of {sweep:?}"
    );
    assert!(sweep.first_failure.is_none(), "{sweep:?}");
    assert_weight(sweep.freed, freed, "what the sweep freed");
}

/// The sweep removed nothing and met no refusal: every number is zero, `on_disk` included.
#[track_caller]
pub fn assert_swept_nothing(sweep: &Sweep) {
    assert_swept(sweep, 0, 0, TreeSize::default());
    assert_eq!(sweep.freed, TreeSize::default());
}

/// The name of the variant of a `StorageError` and its path.
pub fn storage(error: &StorageError) -> (&'static str, String) {
    match error {
        StorageError::CreateFolder { path, .. } => ("CreateFolder", path.clone()),
        StorageError::ListFolder { path, .. } => ("ListFolder", path.clone()),
        StorageError::Inspect { path, .. } => ("Inspect", path.clone()),
        StorageError::Read { path, .. } => ("Read", path.clone()),
        StorageError::Write { path, .. } => ("Write", path.clone()),
        StorageError::Remove { path, .. } => ("Remove", path.clone()),
    }
}

/// What a `PruneError` says, in a form that can be compared: the variant with its paths and
/// its numbers. The cause that the operating system names is never compared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    NotOwner {
        path: String,
        owner: u32,
        user: u32,
    },
    NotAFolder(String),
    Park {
        from: String,
        to: String,
    },
    RemoveFolder(String),
    Worker,
    /// `Storage`, with the name of the variant of `StorageError` and its path.
    Storage(&'static str, String),
}

/// What an error of the cleanup says. Every variant is named: one more or one less does not
/// compile.
pub fn refused(error: &PruneError) -> Refused {
    match error {
        PruneError::NotOwner { path, owner, user } => Refused::NotOwner {
            path: path.clone(),
            owner: *owner,
            user: *user,
        },
        PruneError::NotAFolder { path } => Refused::NotAFolder(path.clone()),
        PruneError::Park { from, to, .. } => Refused::Park {
            from: from.clone(),
            to: to.clone(),
        },
        PruneError::RemoveFolder { path, .. } => Refused::RemoveFolder(path.clone()),
        PruneError::Worker { .. } => Refused::Worker,
        PruneError::Storage(error) => {
            let (variant, path) = storage(error);
            Refused::Storage(variant, path)
        }
    }
}

/// What a `ListRunsError` says, in a form that can be compared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListRefused {
    NotAFolder(String),
    Worker,
    /// `Storage`, with the name of the variant of `StorageError` and its path.
    Storage(&'static str, String),
}

/// What an error of `old_runs` says. Every variant is named.
pub fn list_refused(error: &ListRunsError) -> ListRefused {
    match error {
        ListRunsError::NotAFolder { path } => ListRefused::NotAFolder(path.clone()),
        ListRunsError::Worker { .. } => ListRefused::Worker,
        ListRunsError::Storage(error) => {
            let (variant, path) = storage(error);
            ListRefused::Storage(variant, path)
        }
    }
}

/// The query of the run list of 114 for the workflow `portal-export` of the space `team`.
pub fn wf_query(active_only: bool) -> RunQuery {
    RunQuery {
        scope: RunScope::Workflow {
            space: "team".parse().unwrap(),
            workflow: "portal-export".parse().unwrap(),
        },
        active_only,
        after: None,
        limit: 50,
    }
}

/// The query of the run list of 114 for the space `team`.
pub fn space_query(active_only: bool) -> RunQuery {
    RunQuery {
        scope: RunScope::Spaces(BTreeSet::from(["team".parse().unwrap()])),
        active_only,
        after: None,
        limit: 50,
    }
}

/// A page of the run list of 114 is clean and not cut, and holds exactly these runs.
#[track_caller]
pub fn assert_listed(page: &RunPage, runs: &[RunRef]) {
    let listed: Vec<RunRef> = page.answer.runs.iter().map(RunSummary::run_ref).collect();
    assert_eq!(listed, runs, "{page:?}");
    assert_eq!(page.answer.next, None, "{page:?}");
    assert!(!page.cut, "{page:?}");
    assert!(page.unlisted.is_empty(), "{page:?}");
    assert_eq!(page.foreign, ForeignEntries::default(), "{page:?}");
}

/// The request of 112 for the log of the step `fetch` of the run, with this attempt.
pub fn log_request(r: &RunRef, attempt: Option<u32>) -> RunLogRequest {
    RunLogRequest {
        space: r.space.clone(),
        workflow: r.workflow.clone(),
        run_id: r.run_id.clone(),
        step: step(),
        attempt,
        after: None,
        search: None,
        limit: None,
        max_bytes: None,
    }
}
