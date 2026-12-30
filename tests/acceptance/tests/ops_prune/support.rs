//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`, and
//! the rules OT1 to OT7 of section 6 of the specification.

use std::sync::atomic::{AtomicU32, Ordering};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;
use std::fs::{self, File};
use std::future::Future;
use std::io::{self, Write};
use std::ops::Deref;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::{Component, Path, PathBuf};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use pero_contracts::api::RunRef;
use pero_contracts::state::{
    Actor, Attempt, ReadError, RunContext, RunState, RunStatus, StateFile, StepKey, StepState,
    StepStatus, Trigger,
};
use pero_contracts::{ContentHash, Duration, Interval, RunId, StepId, Timestamp};
use pero_ops::{
    ByAge, BySize, CleanupError, DaemonLogLimits, KeptCounts, PruneContext, PruneReport,
    PruneSettings, RootError, SettingsError, StopError,
};
use pero_platform::Platform;
use pero_state::{FileStore, NewRun, PruneError, PruneStore, RunStore, StorageError, TreeSize};
use tempfile::TempDir;

/// `YAML` of the test cases: the bytes of a small workflow file with the one step `fetch`.
pub const YAML: &[u8] =
    b"format: 1\nname: portal-export\nsteps:\n  - id: fetch\n    run: echo hi\n    timeout: 1m\n";

/// `LOG` of the test cases. The cleanup never reads a log.
pub const LOG: &[u8] = b"pero-log 1\nnot an entry\n";

/// The length of `big.bin` of `big(r)`.
pub const MIB: u64 = 1_048_576;

/// One day, in seconds.
pub const DAY: u64 = 86_400;

/// `SWEPT0` of the test cases.
pub const SWEPT0: &str = "swept: parked=0 temporary=0 freed=0 failed=0";

/// The text of `NOW` in the first line of every report.
const NOW_TEXT: &str = "2027-03-20T03:00:00.000Z";

/// The one text that is put in front of a path of the temporary folder, on macOS, for a second
/// spelling of a folder (OT2, the convention `ALIAS`).
const DATA_VOLUME: &str = "/System/Volumes/Data";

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

/// The picture of the folder at the path (OT5). No link is followed.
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

    /// Whether the entry with this name, relative to `TMP`, was there.
    fn has(&self, relative: &str) -> bool {
        self.picture.contains_key(relative)
    }

    /// Gives the regular file with this name, relative to `TMP`, these bytes.
    #[track_caller]
    fn rewrite(&mut self, relative: &str, bytes: &[u8]) {
        match self.tree.get_mut(relative) {
            Some(Some(found)) => *found = bytes.to_vec(),
            other => panic!("{relative} was no regular file: {other:?}"),
        }
        match self.picture.get_mut(relative) {
            Some(Entry::File { bytes: found, .. }) => *found = bytes.to_vec(),
            other => panic!("{relative} was no regular file: {other:?}"),
        }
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

/// The paths of one data root, and the fixtures that are made in it by hand.
///
/// “By hand” means with `std::fs`, outside the store, with the folders above the entry. A
/// value of this type is made only by `Tmp`, for a folder below the temporary folder of the
/// test (OT1).
#[derive(Debug, Clone)]
pub struct Layout {
    root: String,
}

impl Layout {
    /// The data root, as a text.
    pub fn root(&self) -> &str {
        &self.root
    }

    /// `RUNS`.
    pub fn runs(&self) -> String {
        format!("{}/runs", self.root)
    }

    /// `ACTIVE`.
    pub fn active(&self) -> String {
        format!("{}/active", self.root)
    }

    /// `LOGFILE`: `daemon.log` at the top of the data root. The name is written out here and
    /// not taken from the constant of the crate, so that a wrong constant is noticed.
    pub fn log_file(&self) -> String {
        format!("{}/daemon.log", self.root)
    }

    /// `WF`: the folder of the workflow `portal-export` of the space `team`.
    pub fn wf(&self) -> String {
        format!("{}/runs/team/portal-export", self.root)
    }

    /// The folder of the workflow of the run.
    pub fn wf_of(&self, r: &RunRef) -> String {
        format!("{}/runs/{}/{}", self.root, r.space, r.workflow)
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

    /// `LOGOF(r)`: the log of the first attempt of the step `fetch`.
    pub fn log_of(&self, r: &RunRef) -> String {
        format!("{}/attempt-1.log", self.fetch(r))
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
        format!("{}/.{}.removed", self.wf_of(r), r.run_id)
    }

    /// `hand(r, status)` of the test cases: by hand the folder `DIR(r)` with its two documents
    /// and nothing else.
    pub fn hand(&self, r: &RunRef, status: RunStatus) {
        write(&self.run(r), &json(&state(r, status)));
        write(&self.context(r), &json(&context(r)));
    }

    /// `hand_state(r, started, ended)` of the test cases: `hand` with a run state of the
    /// status `Success` that holds these two times.
    pub fn hand_state(&self, r: &RunRef, started: Timestamp, ended: Timestamp) {
        let state = RunState {
            started_at: started,
            ended_at: Some(ended),
            ..state(r, RunStatus::Success)
        };
        write(&self.run(r), &json(&state));
        write(&self.context(r), &json(&context(r)));
    }

    /// `hand` with a run state of a finished status that has no `ended_at` (case 30).
    pub fn hand_without_end(&self, r: &RunRef, status: RunStatus) {
        assert!(status.is_finished(), "{status:?} is not a finished status");
        let state = RunState {
            ended_at: None,
            ..state(r, status)
        };
        write(&self.run(r), &json(&state));
        write(&self.context(r), &json(&context(r)));
    }

    /// `hand_log(r)` of the test cases: by hand the file `LOGOF(r)` with the bytes `LOG`.
    pub fn hand_log(&self, r: &RunRef) {
        write(&self.log_of(r), LOG);
    }

    /// `hand_marker(r)` of the test cases: by hand the file `MARKER(r)` with no bytes.
    pub fn hand_marker(&self, r: &RunRef) {
        write(&self.marker(r), b"");
    }

    /// `empty(r)` of the test cases: by hand the folder `DIR(r)` with nothing in it.
    pub fn empty(&self, r: &RunRef) {
        folder(&self.dir(r));
    }

    /// `damaged(r)` of the test cases: by hand `DIR(r)` with `run.json` holding the one
    /// byte `{`.
    pub fn damaged(&self, r: &RunRef) {
        write(&self.run(r), b"{");
    }

    /// `newer(r)` of the test cases: by hand `DIR(r)` with `run.json` holding
    /// `state(r, Success).to_json()` with the value of `format` raised by one.
    pub fn newer(&self, r: &RunRef) {
        let text = String::from_utf8(json(&state(r, RunStatus::Success))).unwrap();
        let written = format!("\"format\": {}", RunState::FORMAT.get());
        let raised = format!("\"format\": {}", RunState::FORMAT.get() + 1);
        assert_eq!(text.matches(&written).count(), 1, "{text}");
        let bytes = text.replace(&written, &raised).into_bytes();
        assert!(
            matches!(
                RunState::from_json(&bytes),
                Err(ReadError::Unsupported { .. })
            ),
            "the fixture is not a run state of a newer format"
        );
        write(&self.run(r), &bytes);
    }

    /// Syncs every regular file of the run folder with `File::sync_all`, for a case that
    /// compares the space on disk of a run that was made by hand.
    pub fn sync_run(&self, r: &RunRef) {
        sync_below(Path::new(&self.dir(r)));
    }

    /// The path of `big.bin` of `big(r)`.
    pub fn big_file(&self, r: &RunRef) -> String {
        format!("{}/output/big.bin", self.fetch(r))
    }

    /// The two documents of `hand(r, status)` and `big.bin`, each synced.
    fn big_with(&self, r: &RunRef, status: RunStatus) {
        write_synced(&self.run(r), &json(&state(r, status)));
        write_synced(&self.context(r), &json(&context(r)));
        let big = self.big_file(r);
        write_synced(&big, &noise(MIB));
        // The cases with `big` need a file system that reports the blocks of a file once the
        // file is synced. Where it does not, they cannot run and fail.
        let on_disk = match fs::symlink_metadata(&big) {
            Ok(seen) => 512 * seen.blocks(),
            Err(error) => panic!("cannot look at {big}: {error}"),
        };
        assert!(
            on_disk >= MIB,
            "a synced file of 1 048 576 bytes takes {on_disk} bytes on disk: this file system \
             reports the blocks of a file late, or not at all, so the cases of the size rule \
             cannot run here and fail"
        );
    }

    /// `big(r)` of the test cases: `hand(r, Success)` with a file `big.bin` of 1 048 576 bytes
    /// that do not compress in `DIR(r)/steps/fetch/output`; every file of it is synced.
    pub fn big(&self, r: &RunRef) {
        self.big_with(r, RunStatus::Success);
    }

    /// `big_active(r)` of the test cases: `big` with the status `Running` and a marker made
    /// by hand.
    pub fn big_active(&self, r: &RunRef) {
        self.big_with(r, RunStatus::Running);
        self.hand_marker(r);
    }
}

/// What a test has shown of a data root before it hands it to `prune` (OT1 to OT4).
#[derive(Debug, Clone, Copy)]
pub enum Proof<'a> {
    /// OT4: the canonical path of the data root lies below the canonical path of the
    /// temporary folder that the test holds, and is not that path itself.
    Inside,
    /// The case expects a refusal, and its data root is a text below the temporary folder of
    /// the test at which no folder is: nothing, a regular file, a link that leads to nothing
    /// or to a file, or a path through a regular file.
    NoFolder,
    /// The data root is a second spelling of this folder of the temporary folder (OT4): it
    /// has the device number and the file number of that folder.
    Alias(&'a str),
    /// The case expects the refusal of a text that names nothing (cases 14 and 25): the text
    /// is empty, or it is no absolute path, which no store accepts, or nothing is at it. The
    /// test fails here for the user 0.
    NamesNothing,
    /// The data root is the root of the file system, by its name or through a link of the
    /// temporary folder (cases 15 and 16 alone, OT3). The test fails here for the user 0.
    FileSystemRoot,
}

/// The temporary folder of one test: `TMP`, and `ROOT` in it (OT1). The paths and the
/// fixtures of `ROOT` are reached through it.
pub struct Tmp {
    /// Removes the folder when the test ends.
    guard: TempDir,
    path: PathBuf,
    text: String,
    data: Layout,
    uid: u32,
    aliases: AtomicU32,
}

impl Deref for Tmp {
    type Target = Layout;

    fn deref(&self) -> &Layout {
        &self.data
    }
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
        let uid = match fs::metadata(&path) {
            Ok(seen) => seen.uid(),
            Err(error) => panic!("cannot look at {text}: {error}"),
        };
        assert_eq!(
            uid,
            pero_platform::current_uid(),
            "the owner of the temporary folder {text} is not the effective user of the test"
        );
        let data = Layout {
            root: format!("{text}/data"),
        };
        Tmp {
            guard,
            path,
            text,
            data,
            uid,
            aliases: AtomicU32::new(0),
        }
    }

    /// `TMP`, as a text.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The path `TMP/<name>`.
    pub fn below(&self, name: &str) -> String {
        format!("{}/{name}", self.text)
    }

    /// `UID`: the owner of `TMP`, which is the effective user of the test.
    pub fn uid(&self) -> u32 {
        self.uid
    }

    /// A user that the test does not run as: `UID + 1`.
    pub fn other_uid(&self) -> u32 {
        self.uid + 1
    }

    /// The test fails here, before it calls the product, when its effective user is 0 (OT3,
    /// and the cases that need a file system that honours permission bits).
    #[track_caller]
    pub fn fail_for_user_0(&self) {
        assert!(
            self.uid != 0 && pero_platform::current_uid() != 0,
            "this case does not run as the user 0: it fails at its start, before the product \
             is called"
        );
    }

    /// The paths of a second data root, `TMP/<name>`.
    pub fn layout(&self, name: &str) -> Layout {
        assert!(
            Path::new(name)
                .components()
                .all(|part| matches!(part, Component::Normal(_))),
            "{name:?} is not a plain name below the temporary folder"
        );
        Layout {
            root: self.below(name),
        }
    }

    /// The canonical path of the temporary folder that this value holds.
    #[track_caller]
    fn held(&self) -> PathBuf {
        match self.guard.path().canonicalize() {
            Ok(held) => held,
            Err(error) => panic!("cannot resolve the temporary folder of the test: {error}"),
        }
    }

    /// OT4: the canonical path of the path lies below the canonical path of the temporary
    /// folder that this value holds, and is not that path itself.
    #[track_caller]
    pub fn assert_inside(&self, path: &str) {
        let resolved = match Path::new(path).canonicalize() {
            Ok(resolved) => resolved,
            Err(error) => panic!("cannot resolve {path}: {error}"),
        };
        let held = self.held();
        assert!(
            resolved.starts_with(&held) && resolved != held,
            "{path} leads to {}, which does not lie below the temporary folder {} of the test",
            resolved.display(),
            held.display()
        );
    }

    /// A store over the data root of the paths. The data root need not exist yet; the folder
    /// that holds it must, and its canonical path must be the canonical path of the temporary
    /// folder that this value holds or lie below it (OT1).
    #[track_caller]
    pub fn store_over(&self, layout: &Layout) -> FileStore {
        let Some(parent) = Path::new(&layout.root).parent() else {
            panic!("the data root {} has no folder above it", layout.root);
        };
        let parent = match parent.canonicalize() {
            Ok(parent) => parent,
            Err(error) => panic!("cannot resolve {}: {error}", parent.display()),
        };
        assert!(
            parent.starts_with(self.held()),
            "the data root {} does not lie in the temporary folder of the test",
            layout.root
        );
        FileStore::new(layout.root()).unwrap()
    }

    /// `store()` of the test cases: a new store value over `ROOT`.
    #[track_caller]
    pub fn store(&self) -> FileStore {
        self.store_over(&self.data)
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
    #[track_caller]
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
        self.assert_after(before, gone, &[], what);
    }

    /// “Exactly X is gone” for a call that also changed the bytes of regular files, which is
    /// what a trim does to the log of the daemon: everything below `TMP` is as it was at
    /// `before`, without the paths that are gone, and with these bytes in the files that were
    /// rewritten. Their kind and their mode are as before.
    #[track_caller]
    pub fn assert_after(
        &self,
        before: &Seen,
        gone: &[&str],
        rewritten: &[(&str, &[u8])],
        what: &str,
    ) {
        let mut expected = before.clone();
        for path in gone {
            let relative = self.relative(path);
            assert!(before.has(&relative), "{path} was not there before {what}");
            expected.forget(&relative);
        }
        for (path, bytes) in rewritten {
            expected.rewrite(&self.relative(path), bytes);
        }
        let after = self.seen();
        assert!(
            expected == after,
            "after {what}, with {gone:?} gone, these are not as expected: {:?}",
            expected.differences(&after)
        );
    }

    /// `SIZE()` of the test cases: `ready(store().runs_size())`, taken twice. The case fails
    /// when the two differ in any field.
    #[track_caller]
    pub fn size(&self) -> TreeSize {
        let first = match ready(self.store().runs_size()) {
            Ok(size) => size,
            Err(error) => panic!("runs_size() failed: {error:?}"),
        };
        let second = match ready(self.store().runs_size()) {
            Ok(size) => size,
            Err(error) => panic!("runs_size() failed: {error:?}"),
        };
        assert!(
            first == second,
            "the file system changed its report under the test, from {first:?} to {second:?}: \
             this case needs one that reports the blocks of a file as soon as the file is \
             synced, and fails here"
        );
        first
    }

    /// `ctx()` of the test cases.
    pub fn ctx(&self) -> PruneContext {
        PruneContext {
            now: now(),
            platform: Platform::Linux,
            user: self.uid,
            home: None,
            daemon_log: DaemonLogLimits::default(),
        }
    }

    /// `ctx()` with this home folder.
    pub fn ctx_home(&self, home: &str) -> PruneContext {
        PruneContext {
            home: Some(home.to_owned()),
            ..self.ctx()
        }
    }

    /// `mac(max, keep)` of the test cases.
    pub fn mac(&self, max_bytes: u64, keep_bytes: u64) -> PruneContext {
        PruneContext {
            platform: Platform::Macos,
            daemon_log: DaemonLogLimits {
                max_bytes,
                keep_bytes,
            },
            ..self.ctx()
        }
    }

    /// `rules(logs, runs, size)` of the test cases, for `ROOT`.
    pub fn rules(
        &self,
        logs: Option<&str>,
        runs: Option<&str>,
        size: Option<u64>,
    ) -> PruneSettings {
        rules_for(self.root(), logs, runs, size)
    }

    /// `AGE` of the test cases: `rules(30d, 90d, None)`.
    pub fn age(&self) -> PruneSettings {
        age_for(self.root())
    }

    /// The first form of `ALIAS(x)`, when this system has it for the folder: the text
    /// `/System/Volumes/Data` in front of the path, where that text names the folder itself.
    fn data_volume_spelling(folder: &str) -> Option<String> {
        if Platform::current() != Platform::Macos {
            return None;
        }
        let wanted = identity(folder);
        let second = format!("{DATA_VOLUME}{folder}");
        fs::metadata(&second)
            .is_ok_and(|seen| (seen.dev(), seen.ino()) == wanted)
            .then_some(second)
    }

    /// `ALIAS(x)` of the test cases: a second spelling of a folder of `TMP`.
    ///
    /// The first form, on macOS, is the text `/System/Volumes/Data` followed by the path of
    /// the folder; the second form is a symbolic link `TMP/alias-<n>` to the folder. One line
    /// on standard error says which form the case ran with: only the first tells a comparison
    /// of folders from a comparison of names or of canonical paths. In both forms the device
    /// number and the file number of the second spelling are those of the folder, or the test
    /// fails here, before the product is called (OT4).
    #[track_caller]
    pub fn alias(&self, folder: &str) -> String {
        self.assert_inside(folder);
        let (alias, form) = match Tmp::data_volume_spelling(folder) {
            Some(second) => (
                second,
                "the first form, the data volume of macOS: canonicalize returns this text \
                 unchanged, so the case tells a comparison of folders from a comparison of \
                 names or of canonical paths",
            ),
            None => {
                let number = self.aliases.fetch_add(1, Ordering::Relaxed) + 1;
                let path = self.below(&format!("alias-{number}"));
                link(folder, &path);
                (
                    path,
                    "the link form: here the case does NOT tell a comparison of folders from a \
                     comparison of canonical paths; unit case 114 holds that on this system \
                     (design review 2, F22)",
                )
            }
        };
        say(&format!("ops_prune: ALIAS({folder}) is {alias}: {form}"));
        self.assert_alias(&alias, folder);
        alias
    }

    /// The second spelling has the device number and the file number of the folder, and the
    /// folder lies in the temporary folder of the test (OT4).
    #[track_caller]
    pub fn assert_alias(&self, alias: &str, folder: &str) {
        self.assert_inside(folder);
        assert_eq!(
            identity(alias),
            identity(folder),
            "{alias} is not a second spelling of {folder}: the product is not called with it"
        );
    }

    /// Shows of the data root what the proof asks, and fails the test otherwise.
    #[track_caller]
    fn prove(&self, proof: Proof<'_>, data_root: &str) {
        match proof {
            Proof::Inside => self.assert_inside(data_root),
            Proof::NoFolder => {
                let path = Path::new(data_root);
                assert!(
                    path.starts_with(&self.path)
                        && path != self.path
                        && path
                            .components()
                            .all(|part| !matches!(part, Component::ParentDir)),
                    "{data_root} is not a text below the temporary folder of the test"
                );
                assert!(
                    !fs::metadata(path).is_ok_and(|seen| seen.is_dir()),
                    "a folder is at {data_root}: this proof is for a data root that is none"
                );
            }
            Proof::Alias(folder) => self.assert_alias(data_root, folder),
            Proof::NamesNothing => {
                self.fail_for_user_0();
                if data_root.starts_with('/') {
                    let nothing = fs::symlink_metadata(data_root)
                        .is_err_and(|error| error.kind() == io::ErrorKind::NotFound);
                    assert!(
                        nothing,
                        "something is at {data_root:?} on this system: the case needs a text \
                         that names nothing, cannot run here and fails before it calls the \
                         product"
                    );
                }
            }
            Proof::FileSystemRoot => self.fail_for_user_0(),
        }
    }

    /// One call of `prune`, through `ready`, with this writer, after the proof (OT4).
    #[track_caller]
    pub fn prune_into(
        &self,
        proof: Proof<'_>,
        settings: &PruneSettings,
        context: &PruneContext,
        out: &mut dyn Write,
    ) -> Result<PruneReport, CleanupError> {
        self.prove(proof, &settings.data_root);
        ready(pero_ops::prune(settings, context, out))
    }

    /// One call of `prune`, through `ready`, with a `Vec<u8>` as the writer, after the proof.
    #[track_caller]
    pub fn call(
        &self,
        proof: Proof<'_>,
        settings: &PruneSettings,
        context: &PruneContext,
    ) -> Cleaned {
        let mut out = Vec::new();
        let result = self.prune_into(proof, settings, context, &mut out);
        Cleaned {
            result,
            lines: lines_of(&out),
        }
    }

    /// `clean(settings, context)` of the test cases, for a data root in the temporary folder
    /// of the test: the check of OT4, then the call.
    #[track_caller]
    pub fn clean(&self, settings: &PruneSettings, context: &PruneContext) -> Cleaned {
        self.call(Proof::Inside, settings, context)
    }
}

/// `OUT` of the test cases: a second temporary folder of the same test, into which every link
/// “beside the data root” leads (OT5). No store is ever built over it, and the product is
/// never given a path of it.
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

    /// The path `OUT/<name>`.
    pub fn below(&self, name: &str) -> String {
        format!("{}/{name}", self.text)
    }

    /// The picture of `OUT`: every name with its kind, the bytes of a file and the text of a
    /// link, following no link.
    pub fn picture(&self) -> Picture {
        picture(&self.text)
    }

    /// `OUT` is as it was when the picture was taken (OT5).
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

/// What one call of `prune` gave: its result, and the lines it wrote.
#[derive(Debug)]
pub struct Cleaned {
    pub result: Result<PruneReport, CleanupError>,
    pub lines: Vec<String>,
}

impl Cleaned {
    /// The call returned `Ok`.
    #[track_caller]
    pub fn ok(self) -> (PruneReport, Vec<String>) {
        match self.result {
            Ok(report) => (report, self.lines),
            Err(error) => panic!(
                "the cleanup failed: {error:?}; its lines: {:#?}",
                self.lines
            ),
        }
    }

    /// The call returned `Incomplete`. Gives the report, the text of the error and the lines.
    #[track_caller]
    pub fn incomplete(self) -> (PruneReport, String, Vec<String>) {
        match self.result {
            Err(error @ CleanupError::Incomplete { .. }) => {
                let text = error.to_string();
                let CleanupError::Incomplete { report } = error else {
                    panic!("the error changed its variant");
                };
                (*report, text, self.lines)
            }
            other => panic!(
                "the cleanup did not end as incomplete: {other:?}; its lines: {:#?}",
                self.lines
            ),
        }
    }

    /// The call returned `Stopped`. Gives the cause, the report and the lines.
    #[track_caller]
    pub fn stopped(self) -> (StopError, PruneReport, Vec<String>) {
        match self.result {
            Err(CleanupError::Stopped { source, report }) => (source, *report, self.lines),
            other => panic!(
                "the cleanup did not stop: {other:?}; its lines: {:#?}",
                self.lines
            ),
        }
    }

    /// The call returned `Root`, and wrote no line (OE4).
    #[track_caller]
    pub fn root(self) -> Rooted {
        match self.result {
            Err(CleanupError::Root(error)) => {
                assert!(
                    self.lines.is_empty(),
                    "a cleanup that refused its data root wrote {:?}",
                    self.lines
                );
                rooted(&error)
            }
            other => panic!(
                "the data root was not refused: {other:?}; the lines: {:#?}",
                self.lines
            ),
        }
    }

    /// The call returned `Root`, and wrote no line. Gives the error itself.
    #[track_caller]
    pub fn root_error(self) -> RootError {
        match self.result {
            Err(CleanupError::Root(error)) => {
                assert!(
                    self.lines.is_empty(),
                    "a cleanup that refused its data root wrote {:?}",
                    self.lines
                );
                error
            }
            other => panic!(
                "the data root was not refused: {other:?}; the lines: {:#?}",
                self.lines
            ),
        }
    }

    /// The call returned `Settings`, and wrote no line (OE4).
    #[track_caller]
    pub fn settings(self) -> SettingsError {
        match self.result {
            Err(CleanupError::Settings(error)) => {
                assert!(
                    self.lines.is_empty(),
                    "a cleanup that refused its settings wrote {:?}",
                    self.lines
                );
                error
            }
            other => panic!(
                "the settings were not refused: {other:?}; the lines: {:#?}",
                self.lines
            ),
        }
    }
}

/// What a `RootError` says, in a form that can be compared: the variant with its texts and
/// its numbers. The cause that the operating system names is never compared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rooted {
    Empty,
    ControlCharacter(String),
    NotAbsolute(String),
    ParentComponent(String),
    FileSystemRoot(String),
    HomeFolder { path: String, home: String },
    Missing(String),
    NotAFolder(String),
    Inspect(String),
    NotOwner { path: String, owner: u32, user: u32 },
}

/// What a refusal of the data root says. Every variant is named: one more or one less does
/// not compile.
pub fn rooted(error: &RootError) -> Rooted {
    match error {
        RootError::Empty => Rooted::Empty,
        RootError::ControlCharacter { path } => Rooted::ControlCharacter(path.clone()),
        RootError::NotAbsolute { path } => Rooted::NotAbsolute(path.clone()),
        RootError::ParentComponent { path } => Rooted::ParentComponent(path.clone()),
        RootError::FileSystemRoot { path } => Rooted::FileSystemRoot(path.clone()),
        RootError::HomeFolder { path, home } => Rooted::HomeFolder {
            path: path.clone(),
            home: home.clone(),
        },
        RootError::Missing { path } => Rooted::Missing(path.clone()),
        RootError::NotAFolder { path } => Rooted::NotAFolder(path.clone()),
        RootError::Inspect { path, source: _ } => Rooted::Inspect(path.clone()),
        RootError::NotOwner { path, owner, user } => Rooted::NotOwner {
            path: path.clone(),
            owner: *owner,
            user: *user,
        },
    }
}

/// `HomeFolder` with these two texts.
pub fn home_folder(path: &str, home: &str) -> Rooted {
    Rooted::HomeFolder {
        path: path.to_owned(),
        home: home.to_owned(),
    }
}

/// The cause of a stop must be `Store(NotAFolder { path })` with this path.
#[track_caller]
pub fn assert_stopped_at_no_folder(source: &StopError, path: &str) {
    match source {
        StopError::Store(PruneError::NotAFolder { path: found }) => assert_eq!(found, path),
        other => panic!("the cleanup stopped for another reason: {other:?}"),
    }
}

/// The output of a call as lines: split at its line feeds, and it must end with one.
#[track_caller]
pub fn lines_of(out: &[u8]) -> Vec<String> {
    if out.is_empty() {
        return Vec::new();
    }
    let Ok(text) = std::str::from_utf8(out) else {
        panic!(
            "the output is not UTF-8: {:?}",
            String::from_utf8_lossy(out)
        );
    };
    let Some(body) = text.strip_suffix('\n') else {
        panic!("the output does not end with a line feed: {text:?}");
    };
    body.split('\n').map(str::to_owned).collect()
}

/// `HEAD` of the test cases: the first two lines of a report for these settings.
pub fn head(settings: &PruneSettings) -> Vec<String> {
    assert_eq!(now().to_string(), NOW_TEXT);
    let duration = |rule: Option<Duration>| match rule {
        Some(length) => length.to_string(),
        None => "none".to_owned(),
    };
    let size = match settings.max_size_bytes {
        Some(bytes) => bytes.to_string(),
        None => "none".to_owned(),
    };
    vec![
        format!("cleanup of {} at {NOW_TEXT}", settings.data_root),
        format!(
            "rules: keep_logs={} keep_runs={} max_size_bytes={size}",
            duration(settings.keep_logs),
            duration(settings.keep_runs),
        ),
    ]
}

/// `HEAD` and then these lines.
pub fn head_and(settings: &PruneSettings, rest: &[String]) -> Vec<String> {
    let mut lines = head(settings);
    lines.extend(rest.iter().cloned());
    lines
}

/// The line `by age:` for what the time rules did, as section 5.8 writes it.
pub fn by_age_line(by_age: &ByAge) -> String {
    format!(
        "by age: visited={} runs={} logs={} freed={} active={} unfinished={} blocked={} \
         unusable={}",
        by_age.visited,
        by_age.runs,
        by_age.logs,
        by_age.freed_runs.on_disk + by_age.freed_logs.on_disk,
        by_age.kept.active,
        by_age.kept.unfinished,
        by_age.kept.blocked,
        by_age.kept.unusable,
    )
}

/// The line `by size:` for what the size rule did, as section 5.8 writes it.
pub fn by_size_line(by_size: &BySize) -> String {
    format!(
        "by size: limit={} before={} visited={} runs={} freed={} after={} met={} active={} \
         unfinished={} blocked={} unusable={}",
        by_size.limit,
        by_size.before.on_disk,
        by_size.visited,
        by_size.runs,
        by_size.freed.on_disk,
        by_size.after,
        if by_size.met { "yes" } else { "no" },
        by_size.kept.active,
        by_size.kept.unfinished,
        by_size.kept.blocked,
        by_size.kept.unusable,
    )
}

/// These counts of the runs that a pass kept.
pub fn kept(active: u64, unfinished: u64, blocked: u64, unusable: u64) -> KeptCounts {
    KeptCounts {
        active,
        unfinished,
        blocked,
        unusable,
    }
}

/// The line `kept:` of a run with this reason.
pub fn kept_line(r: &RunRef, reason: &str) -> String {
    format!("kept: {}: {reason}", address(r))
}

/// The cases 36, 43 and 49 need a file system that reports at least one block for the
/// folders and the small files of a run, so that what is left below `runs` is above the size
/// rule of 1 byte. Where it reports none, the case cannot run and fails.
#[track_caller]
pub fn assert_above_one_byte(on_disk: u64) {
    assert!(
        on_disk > 1,
        "the folders and the small files below `runs` take {on_disk} bytes on disk: this file \
         system reports no block for them, so a size rule of 1 byte is met and this case \
         cannot run here; it fails"
    );
}

/// The place of the one line that begins with the text.
#[track_caller]
pub fn line_at(lines: &[String], begins: &str) -> usize {
    let places: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.starts_with(begins))
        .map(|(place, _)| place)
        .collect();
    match places.as_slice() {
        [place] => *place,
        _ => panic!("not exactly one line begins with {begins:?}: {lines:#?}"),
    }
}

/// How many lines begin with the text.
pub fn count_lines(lines: &[String], begins: &str) -> usize {
    lines.iter().filter(|line| line.starts_with(begins)).count()
}

/// `rules(logs, runs, size)` for a data root that is given as a text.
pub fn rules_for(
    data_root: &str,
    logs: Option<&str>,
    runs: Option<&str>,
    size: Option<u64>,
) -> PruneSettings {
    PruneSettings {
        data_root: data_root.to_owned(),
        keep_logs: logs.map(duration),
        keep_runs: runs.map(duration),
        max_size_bytes: size,
    }
}

/// The rules of `AGE`, `30d` and `90d` and no size, for a data root that is given as a text.
pub fn age_for(data_root: &str) -> PruneSettings {
    rules_for(data_root, Some("30d"), Some("90d"), None)
}

/// The duration that the text names.
pub fn duration(text: &str) -> Duration {
    match text.parse::<Duration>() {
        Ok(duration) => duration,
        Err(error) => panic!("{text:?} is not a duration: {error}"),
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

/// One line on standard error, written directly, so that it is seen also where the output of
/// a passing test is captured.
pub fn say(line: &str) {
    let mut error = io::stderr().lock();
    // Nothing can be done about a standard error that is closed.
    let _ = writeln!(error, "{line}");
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

/// Writes a file by hand and syncs it with `File::sync_all`.
pub fn write_synced(path: &str, bytes: &[u8]) {
    write(path, bytes);
    let synced = File::open(path).and_then(|file| file.sync_all());
    if let Err(error) = synced {
        panic!("cannot sync the file {path}: {error}");
    }
}

/// Syncs every regular file below the path. No link is followed.
fn sync_below(path: &Path) {
    let seen = match fs::symlink_metadata(path) {
        Ok(seen) => seen,
        Err(error) => panic!("cannot look at {}: {error}", path.display()),
    };
    if seen.is_file() {
        let synced = File::open(path).and_then(|file| file.sync_all());
        if let Err(error) = synced {
            panic!("cannot sync the file {}: {error}", path.display());
        }
    } else if seen.is_dir() {
        let entries = match fs::read_dir(path) {
            Ok(entries) => entries,
            Err(error) => panic!("cannot list the folder {}: {error}", path.display()),
        };
        for entry in entries.flatten() {
            sync_below(&entry.path());
        }
    }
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

/// The file number of the entry at the path. No link is followed.
pub fn file_number(path: &str) -> u64 {
    match fs::symlink_metadata(path) {
        Ok(entry) => entry.ino(),
        Err(error) => panic!("cannot look at {path}: {error}"),
    }
}

/// The identity of a path: the device number and the file number that `std::fs::metadata`
/// reports for it, which follows links.
#[track_caller]
pub fn identity(path: &str) -> (u64, u64) {
    match fs::metadata(path) {
        Ok(seen) => (seen.dev(), seen.ino()),
        Err(error) => panic!("cannot look at {path}: {error}"),
    }
}

/// Sets the permission bits of the entry at the path, which lies in the temporary folder of
/// the test.
#[track_caller]
pub fn set_mode(path: &str, mode: u32) {
    if let Err(error) = fs::set_permissions(path, fs::Permissions::from_mode(mode)) {
        panic!("cannot set the mode of {path}: {error}");
    }
}

/// The guard of OT6: an entry of the temporary folder of the test has another mode while this
/// value lives. When it is dropped, also by a test that fails, it sets the former mode on the
/// entry at the path that the entry has then, so that the temporary folder can remove itself.
pub struct ModeGuard {
    /// Where the entry may be: where a removal of the store moves it, and where it was made.
    paths: Vec<String>,
    /// The name of the entry, for the search below `search`.
    name: String,
    /// The mode it has while the guard lives.
    held: u32,
    /// The mode it had before.
    former: u32,
    /// A folder of the temporary folder of the test below which the entry is looked for when
    /// it is at none of its paths.
    search: Option<String>,
}

impl ModeGuard {
    /// Gives the entry at the path the mode `held`. `moved_to` are the other places where the
    /// entry may be when the guard sets the mode back; `search` is a folder of the temporary
    /// folder of the test that is searched when the entry is at none of them.
    #[track_caller]
    pub fn set(path: &str, moved_to: &[&str], held: u32, search: Option<&str>) -> ModeGuard {
        let Some(name) = Path::new(path).file_name().and_then(|name| name.to_str()) else {
            panic!("{path} has no name");
        };
        let mut paths: Vec<String> = moved_to.iter().map(|path| (*path).to_owned()).collect();
        paths.push(path.to_owned());
        let guard = ModeGuard {
            paths,
            name: name.to_owned(),
            held,
            former: mode(path),
            search: search.map(str::to_owned),
        };
        set_mode(path, held);
        guard
    }

    /// Sets the former mode on the entry at the first of its paths where it is. Returns that
    /// path, when the entry was at one of them and the mode was set.
    pub fn restore(&self) -> Option<&str> {
        self.paths
            .iter()
            .find(|path| exists(path))
            .filter(|path| {
                fs::set_permissions(path, fs::Permissions::from_mode(self.former)).is_ok()
            })
            .map(String::as_str)
    }

    /// For a product that moved the entry to a path that is none of the known ones: sets the
    /// former mode on every entry with the name and the held mode below the path. No link is
    /// followed.
    fn restore_below(&self, path: &Path) {
        let Ok(seen) = fs::symlink_metadata(path) else {
            return;
        };
        if seen.file_type().is_symlink() {
            return;
        }
        if path
            .file_name()
            .is_some_and(|name| name == self.name.as_str())
            && seen.permissions().mode() & 0o7777 == self.held
        {
            // As in `drop`: nothing can be done about a refusal.
            let _ = fs::set_permissions(path, fs::Permissions::from_mode(self.former));
        }
        if seen.is_dir()
            && let Ok(entries) = fs::read_dir(path)
        {
            for entry in entries.flatten() {
                self.restore_below(&entry.path());
            }
        }
    }
}

impl Drop for ModeGuard {
    fn drop(&mut self) {
        // Nothing can be done here about a refusal, and a panic in a drop would hide the
        // failure of the test.
        if self.restore().is_none()
            && let Some(search) = &self.search
        {
            self.restore_below(Path::new(search));
        }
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

/// A text of `count` lines of `width` bytes each: `width - 1` bytes that say which line it
/// is, then a line feed.
pub fn lines_of_width(count: usize, width: usize) -> Vec<u8> {
    let mut text = Vec::with_capacity(count * width);
    for number in 0..count {
        let line = format!("line {number:09} of the log of the daemon ");
        let mut line = line.into_bytes();
        assert!(line.len() < width, "a line of {width} bytes is too short");
        line.resize(width - 1, b'.');
        line.push(b'\n');
        text.extend_from_slice(&line);
    }
    assert_eq!(text.len(), count * width);
    text
}

/// `LINES(n)` of the test cases: `n` lines of 40 bytes each, so a line feed is at every
/// position `40k - 1`.
pub fn lines(count: usize) -> Vec<u8> {
    lines_of_width(count, 40)
}

/// The timestamp that the text names.
pub fn ts(text: &str) -> Timestamp {
    match text.parse::<Timestamp>() {
        Ok(timestamp) => timestamp,
        Err(error) => panic!("{text:?} is not a timestamp: {error}"),
    }
}

/// The moment this many seconds after another.
pub fn after(at: Timestamp, secs: u64) -> Timestamp {
    at.checked_add(Duration::from_secs(secs)).unwrap()
}

/// The moment this many seconds before another.
pub fn before(at: Timestamp, secs: u64) -> Timestamp {
    at.checked_sub(Duration::from_secs(secs)).unwrap()
}

/// The moment this many milliseconds after another; before it, for a negative number.
pub fn millis_after(at: Timestamp, millis: i64) -> Timestamp {
    Timestamp::from_unix_millis(at.as_unix_millis() + millis).unwrap()
}

/// `T0` of the test cases.
pub fn t0() -> Timestamp {
    ts("2026-12-10T03:00:00Z")
}

/// `NOW` of the test cases: `T0` plus 100 days.
pub fn now() -> Timestamp {
    after(t0(), 100 * DAY)
}

/// `id(d, n)` of the test cases: the run id of `T0` plus `d` days and `n` minutes, with the
/// suffix `0000`.
pub fn id(d: u64, n: u64) -> RunId {
    RunId::new(after(t0(), d * DAY + n * 60), 0)
}

/// `rr(space, workflow, d)` of the test cases: the address of `id(d, 0)` in a workflow.
pub fn rr(space: &str, workflow: &str, d: u64) -> RunRef {
    RunRef {
        space: space.parse().unwrap(),
        workflow: workflow.parse().unwrap(),
        run_id: id(d, 0),
    }
}

/// `r(d, n)` of the test cases: the address of the run `id(d, n)` of the workflow
/// `portal-export` in the space `team`.
pub fn rn(d: u64, n: u64) -> RunRef {
    RunRef {
        space: "team".parse().unwrap(),
        workflow: "portal-export".parse().unwrap(),
        run_id: id(d, n),
    }
}

/// `r(d)` of the test cases: `r(d, 0)`.
pub fn r(d: u64) -> RunRef {
    rn(d, 0)
}

/// `at(t, e)` of the test cases: the address, in `team/portal-export`, of the run id
/// `RunId::new(t, e)`.
pub fn at(t: Timestamp, e: u32) -> RunRef {
    RunRef {
        space: "team".parse().unwrap(),
        workflow: "portal-export".parse().unwrap(),
        run_id: RunId::new(t, e),
    }
}

/// `<run>` of the lines of a report: the space, the workflow and the run id, joined by `/`.
pub fn address(r: &RunRef) -> String {
    format!("{}/{}/{}", r.space, r.workflow, r.run_id)
}

/// The name of the marker of a run: `<space>.<workflow>.<run id>.json`.
pub fn marker_name(r: &RunRef) -> String {
    format!("{}.{}.{}.json", r.space, r.workflow, r.run_id)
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
        ended_at: status.is_finished().then(|| after(started_at, 7 * 60)),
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

/// The step state that `full` creates a run with: the step `fetch`, waiting and without
/// attempts.
fn waiting(r: &RunRef) -> StepState {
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
fn attempted(r: &RunRef) -> StepState {
    let started_at = r.run_id.start();
    StepState {
        status: StepStatus::Success,
        attempts: vec![Attempt {
            number: 1,
            started_at,
            ended_at: Some(after(started_at, 30)),
            exit_code: Some(0),
            signal: None,
            reason: None,
            detail: None,
            process: None,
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

/// `BASE` of the test cases, made through the store value: `full(r(0), Success)`,
/// `full(r(20), Failed)`, `full(r(70), Success)` and `full(r(80), Success)`.
pub fn base(store: &FileStore) {
    full(store, &r(0), RunStatus::Success);
    full(store, &r(20), RunStatus::Failed);
    full(store, &r(70), RunStatus::Success);
    full(store, &r(80), RunStatus::Success);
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
/// `std::fs` as section 7 of the specification of 113 defines it, following no link.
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

/// The sum of two weights.
pub fn sum(one: TreeSize, other: TreeSize) -> TreeSize {
    TreeSize {
        bytes: one.bytes + other.bytes,
        on_disk: one.on_disk + other.on_disk,
        entries: one.entries + other.entries,
    }
}

/// Two weights are *equal* for a case, `≡`: their `bytes` and their `entries` are equal.
#[track_caller]
pub fn assert_weight(got: TreeSize, want: TreeSize, what: &str) {
    assert_eq!(
        (got.entries, got.bytes),
        (want.entries, want.bytes),
        "the entries and the bytes of {what}: got {got:?}, want {want:?}"
    );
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
