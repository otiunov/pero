//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::Debug;
use std::fs;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use pero_contracts::state::{
    AcceptedThrough, AcceptedWorkflow, Actor, AuditEvent, AuditRecord, LastInterval, PausedState,
    ReadError, StateFile, Trigger, WriteError,
};
use pero_contracts::{ContentHash, FormatVersion, Interval, SpaceName, Timestamp, WorkflowName};
use pero_state::{
    Acceptance, AcceptedCopy, ChangeWorkflowError, FileStore, NewVersion, ReadWorkflowError,
    Removal, StorageError, WorkflowStore, WriteWorkflowError,
};
use tempfile::TempDir;

/// `Y1` of the test cases: a workflow text of 84 bytes.
pub const Y1: &str =
    "format: 1\nname: portal-export\nsteps:\n  - id: fetch\n    run: echo hi\n    timeout: 1m\n";

/// `Y2`: `Y1` with the timeout `2m`.
pub const Y2: &str =
    "format: 1\nname: portal-export\nsteps:\n  - id: fetch\n    run: echo hi\n    timeout: 2m\n";

/// `Y3`: `Y1` with the timeout `3m`.
pub const Y3: &str =
    "format: 1\nname: portal-export\nsteps:\n  - id: fetch\n    run: echo hi\n    timeout: 3m\n";

/// `RA`: the clone of Alice.
pub const RA: &str = "/home/alice/portal";

/// `RB`: the clone of Bob.
pub const RB: &str = "/home/bob/portal";

/// `SRC`: the source of a folder-managed space.
pub const SRC: &str = "/srv/pero/spaces/team/portal";

/// `F1`: a workflow file of `SRC`.
pub const F1: &str = "/srv/pero/spaces/team/portal/pero/portal-export.yaml";

/// `F2`: another workflow file of `SRC`.
pub const F2: &str = "/srv/pero/spaces/team/portal/pero/export.yaml";

/// The kind of an `AcceptedWorkflow` document in messages and errors.
pub const RECORD_KIND: &str = "accepted workflow";

/// What `tree()` gives: every entry below `TMP` by its name, with the bytes of a file and
/// `None` for anything else.
pub type Tree = BTreeMap<String, Option<Vec<u8>>>;

/// The temporary folder of one test: `TMP`, and `ROOT` in it.
pub struct Tmp {
    /// Removes the folder when the test ends.
    _guard: TempDir,
    path: PathBuf,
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
        let root = format!("{text}/data");
        Tmp {
            _guard: guard,
            path,
            root,
        }
    }

    /// A path below `TMP` and outside `ROOT`.
    pub fn beside(&self, name: &str) -> String {
        format!("{}/{name}", self.path.to_str().unwrap())
    }

    /// `ROOT`: `TMP/data`, which does not exist when a test starts.
    pub fn root(&self) -> &str {
        &self.root
    }

    /// `store()` of the test cases.
    pub fn store(&self) -> FileStore {
        FileStore::new(self.root()).unwrap()
    }

    /// `tree()` of the test cases.
    pub fn tree(&self) -> Tree {
        pero_acceptance::tree(&self.path)
    }

    /// The name that `tree()` gives to the entry at `path`, which is below `TMP`.
    pub fn name(&self, path: &str) -> String {
        let Ok(below) = Path::new(path).strip_prefix(&self.path) else {
            panic!("{path} is not below {}", self.path.display());
        };
        below.to_str().unwrap().to_owned()
    }

    /// An empty tree to which a test adds what it expects below `TMP`.
    pub fn expect(&self) -> Expected<'_> {
        Expected {
            tmp: self,
            tree: Tree::new(),
        }
    }

    /// The folder of a workflow of a space.
    pub fn dir_of(&self, space: &str, workflow: &str) -> String {
        format!("{}/workflows/{space}/{workflow}", self.root)
    }

    /// `DIR`: the folder of the workflow `WF` of the space `SP`.
    pub fn dir(&self) -> String {
        self.dir_of("team", "portal-export")
    }

    /// `ACCEPTED`.
    pub fn accepted(&self) -> String {
        format!("{}/accepted.json", self.dir())
    }

    /// `COPY(n)`.
    pub fn copy(&self, version: u32) -> String {
        format!("{}/v{version}.yaml", self.dir())
    }

    /// `REMOVED`.
    pub fn removed(&self) -> String {
        format!("{}/removed.json", self.dir())
    }

    /// `PAUSED`.
    pub fn paused(&self) -> String {
        format!("{}/paused.json", self.dir())
    }

    /// `LAST`.
    pub fn last(&self) -> String {
        format!("{}/last-interval.json", self.dir())
    }

    /// `DIR/audit`.
    pub fn audit_dir(&self) -> String {
        format!("{}/audit", self.dir())
    }

    /// `AUDIT(n)`.
    pub fn audit(&self, number: u32) -> String {
        format!("{}/{number:010}.json", self.audit_dir())
    }
}

/// A tree that a test expects below `TMP`. Every folder above an entry is part of it.
pub struct Expected<'a> {
    tmp: &'a Tmp,
    tree: Tree,
}

impl Expected<'_> {
    fn with_folders_above(&mut self, path: &str) {
        let name = self.tmp.name(path);
        let mut above = Path::new(&name).parent();
        while let Some(folder) = above {
            if folder.as_os_str().is_empty() {
                break;
            }
            self.tree.insert(folder.to_str().unwrap().to_owned(), None);
            above = folder.parent();
        }
    }

    /// A regular file with these bytes at `path`.
    pub fn file(mut self, path: &str, bytes: impl AsRef<[u8]>) -> Self {
        self.with_folders_above(path);
        self.tree
            .insert(self.tmp.name(path), Some(bytes.as_ref().to_vec()));
        self
    }

    /// A folder, or anything else that is not a regular file, at `path`.
    pub fn folder(mut self, path: &str) -> Self {
        self.with_folders_above(path);
        self.tree.insert(self.tmp.name(path), None);
        self
    }

    /// The tree.
    pub fn tree(self) -> Tree {
        self.tree
    }
}

/// The names of the entries in which two trees differ: those that only one of them has, and
/// those with other bytes.
pub fn changed(before: &Tree, after: &Tree) -> Vec<String> {
    let names: BTreeSet<&String> = before.keys().chain(after.keys()).collect();
    names
        .into_iter()
        .filter(|name| before.get(*name) != after.get(*name))
        .cloned()
        .collect()
}

/// "Nothing is changed": `tree()` is what it was before the call.
#[track_caller]
pub fn unchanged(tmp: &Tmp, before: &Tree) {
    assert_eq!(
        changed(before, &tmp.tree()),
        Vec::<String>::new(),
        "these entries below TMP were changed"
    );
}

/// Whether a regular file is at the path. No link is followed.
pub fn is_file(path: &str) -> bool {
    fs::symlink_metadata(path).is_ok_and(|entry| entry.is_file())
}

/// Whether a folder is at the path. No link is followed.
pub fn is_folder(path: &str) -> bool {
    fs::symlink_metadata(path).is_ok_and(|entry| entry.is_dir())
}

/// Whether anything is at the path. No link is followed.
pub fn exists(path: &str) -> bool {
    fs::symlink_metadata(path).is_ok()
}

/// The sorted names of the entries of a folder.
pub fn names_in(dir: &str) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// "By hand": a file with these bytes at `path`, with the folders above it.
pub fn by_hand(path: &str, bytes: impl AsRef<[u8]>) {
    if let Some(above) = Path::new(path).parent() {
        fs::create_dir_all(above).unwrap();
    }
    fs::write(path, bytes).unwrap();
}

/// "By hand": a folder at `path`, with the folders above it.
pub fn folder_by_hand(path: &str) {
    fs::create_dir_all(path).unwrap();
}

/// The bytes of the file at `path`.
#[track_caller]
pub fn bytes_of(path: &str) -> Vec<u8> {
    match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => panic!("the file {path} was not read: {error}"),
    }
}

/// `ready(future)` of the test cases: one poll with `Waker::noop()`, and the future must be
/// ready (GN3).
#[track_caller]
pub fn ready<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    match future.as_mut().poll(&mut context) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the future is not ready at its first poll"),
    }
}

/// The space with this name.
pub fn space(name: &str) -> SpaceName {
    name.parse().unwrap()
}

/// The workflow with this name.
pub fn workflow(name: &str) -> WorkflowName {
    name.parse().unwrap()
}

/// `SP`: the space `team`.
pub fn sp() -> SpaceName {
    space("team")
}

/// `WF`: the workflow `portal-export`.
pub fn wf() -> WorkflowName {
    workflow("portal-export")
}

/// `alice` of the test cases.
pub fn alice() -> Actor {
    Actor::User {
        name: "alice".to_owned(),
    }
}

/// `bob` of the test cases.
pub fn bob() -> Actor {
    Actor::User {
        name: "bob".to_owned(),
    }
}

/// The timestamp that the text names.
pub fn ts(text: &str) -> Timestamp {
    match text.parse::<Timestamp>() {
        Ok(timestamp) => timestamp,
        Err(error) => panic!("{text:?} is not a timestamp: {error}"),
    }
}

/// `T(n)`: `2026-12-08T14:00:00.000Z` plus n minutes.
pub fn t(minutes: i64) -> Timestamp {
    let start = ts("2026-12-08T14:00:00.000Z");
    Timestamp::from_unix_millis(start.as_unix_millis() + minutes * 60_000).unwrap()
}

/// `H(text)`.
pub fn h(text: &str) -> ContentHash {
    ContentHash::of(text.as_bytes())
}

/// The format version 2, which no document of this build may carry.
pub fn format_2() -> FormatVersion {
    FormatVersion::new(2).unwrap()
}

/// `apply(text, n, who)` of the test cases.
pub fn apply(text: &str, n: i64, who: Actor) -> NewVersion {
    NewVersion {
        space: sp(),
        workflow: wf(),
        yaml: text.to_owned(),
        accepted_at: t(n),
        accepted_by: who,
        through: AcceptedThrough::Apply,
        source_root: Some(RA.to_owned()),
        source_file: None,
    }
}

/// `apply(text, n, who)` with another `source_root`.
pub fn apply_from(text: &str, n: i64, who: Actor, root: &str) -> NewVersion {
    NewVersion {
        source_root: Some(root.to_owned()),
        ..apply(text, n, who)
    }
}

/// `reload(text, n, file)` of the test cases.
pub fn reload(text: &str, n: i64, file: &str) -> NewVersion {
    NewVersion {
        space: sp(),
        workflow: wf(),
        yaml: text.to_owned(),
        accepted_at: t(n),
        accepted_by: Actor::Daemon,
        through: AcceptedThrough::Reload,
        source_root: Some(SRC.to_owned()),
        source_file: Some(file.to_owned()),
    }
}

/// `rec(v, text, n, who)` of the test cases.
pub fn rec(version: u32, text: &str, n: i64, who: Actor) -> AcceptedWorkflow {
    AcceptedWorkflow {
        format: AcceptedWorkflow::FORMAT,
        space: sp(),
        workflow: wf(),
        version,
        hash: h(text),
        accepted_at: t(n),
        accepted_by: who,
        through: AcceptedThrough::Apply,
        source_root: Some(RA.to_owned()),
        source_file: None,
    }
}

/// The record of `V1`.
pub fn rec_v1() -> AcceptedWorkflow {
    rec(1, Y1, 0, alice())
}

/// The record of `V2`.
pub fn rec_v2() -> AcceptedWorkflow {
    AcceptedWorkflow {
        source_root: Some(RB.to_owned()),
        ..rec(2, Y2, 1, bob())
    }
}

/// A record with the text of its accepted copy.
pub fn pair(record: AcceptedWorkflow, text: &str) -> AcceptedCopy {
    AcceptedCopy {
        record,
        yaml: text.to_owned(),
    }
}

/// `acc(n, who, v, text, through)` of the test cases.
pub fn acc(n: i64, who: Actor, version: u32, text: &str, through: AcceptedThrough) -> AuditRecord {
    AuditRecord {
        format: AuditRecord::FORMAT,
        at: t(n),
        by: who,
        space: sp(),
        workflow: wf(),
        event: AuditEvent::WorkflowAccepted {
            version,
            hash: h(text),
            through,
        },
    }
}

/// `acc(n, who, v, text, Apply)`.
pub fn acc_apply(n: i64, who: Actor, version: u32, text: &str) -> AuditRecord {
    acc(n, who, version, text, AcceptedThrough::Apply)
}

/// `del(n, who, v)` of the test cases.
pub fn del(n: i64, who: Actor, version: u32) -> AuditRecord {
    AuditRecord {
        format: AuditRecord::FORMAT,
        at: t(n),
        by: who,
        space: sp(),
        workflow: wf(),
        event: AuditEvent::WorkflowDeleted { version },
    }
}

/// `paused(flag, n, who)` of the test cases.
pub fn paused(flag: bool, n: i64, who: Actor) -> PausedState {
    PausedState {
        format: PausedState::FORMAT,
        space: sp(),
        workflow: wf(),
        paused: flag,
        changed_at: t(n),
        changed_by: who,
    }
}

/// `last(a, b)` of the test cases.
pub fn last(a: i64, b: i64) -> LastInterval {
    LastInterval {
        format: LastInterval::FORMAT,
        space: sp(),
        workflow: wf(),
        interval: Interval::new(t(a), t(b)).unwrap(),
    }
}

/// The bytes of `to_json()` of a document that this build writes.
#[track_caller]
pub fn json<T: StateFile + Debug>(document: &T) -> Vec<u8> {
    match document.to_json() {
        Ok(bytes) => bytes,
        Err(error) => panic!("{document:?} was not written: {error}"),
    }
}

/// The bytes of a document with `"format": 2` in place of `"format": 1`.
pub fn json_with_format_2<T: StateFile + Debug>(document: &T) -> Vec<u8> {
    let text = String::from_utf8(json(document)).unwrap();
    assert!(text.contains("\"format\": 1,"), "{text}");
    text.replacen("\"format\": 1,", "\"format\": 2,", 1)
        .into_bytes()
}

/// *The four damaged contents* of a record, with a name for each: no bytes, the first 20
/// bytes of the record that was there, the two bytes `{}`, and the bytes of
/// `paused(true, 0, alice)`.
pub fn four_damaged_contents(record_bytes: &[u8]) -> [(&'static str, Vec<u8>); 4] {
    [
        ("no bytes", Vec::new()),
        ("the first 20 bytes", record_bytes[..20].to_vec()),
        ("the two bytes {}", b"{}".to_vec()),
        ("a paused state", json(&paused(true, 0, alice()))),
    ]
}

/// How a content of `ACCEPTED` that cannot be used is wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wrong {
    /// Damaged (DM1): reading it gives `ReadError::Invalid`.
    Invalid,
    /// A whole document of a newer format: `ReadError::Unsupported`.
    Unsupported,
    /// A whole record of another space or workflow.
    Misplaced,
}

impl Wrong {
    /// What the error for a record or a tombstone at `path` says.
    pub fn at(self, path: &str) -> Said {
        match self {
            Wrong::Invalid => invalid(path, RECORD_KIND),
            Wrong::Unsupported => unsupported(path, RECORD_KIND),
            Wrong::Misplaced => misplaced(path, RECORD_KIND),
        }
    }
}

/// The seven contents of `ACCEPTED` of case 22, for the record of `V1`, with a name for
/// each: the four damaged contents, the record with `"format": 2`, the record for the
/// workflow `billing`, and the record for the space `sandbox`.
pub fn seven_record_contents() -> Vec<(&'static str, Vec<u8>, Wrong)> {
    let record = rec_v1();
    let mut contents: Vec<(&'static str, Vec<u8>, Wrong)> = four_damaged_contents(&json(&record))
        .into_iter()
        .map(|(name, bytes)| (name, bytes, Wrong::Invalid))
        .collect();
    contents.push((
        "the format 2",
        json_with_format_2(&record),
        Wrong::Unsupported,
    ));
    let of_billing = AcceptedWorkflow {
        workflow: workflow("billing"),
        ..record.clone()
    };
    contents.push(("the workflow billing", json(&of_billing), Wrong::Misplaced));
    let of_sandbox = AcceptedWorkflow {
        space: space("sandbox"),
        ..record
    };
    contents.push(("the space sandbox", json(&of_sandbox), Wrong::Misplaced));
    contents
}

/// The `RunStarted` record of case 54: an event that the store never writes.
pub fn run_started() -> AuditRecord {
    AuditRecord {
        format: AuditRecord::FORMAT,
        at: t(6),
        by: alice(),
        space: sp(),
        workflow: wf(),
        event: AuditEvent::RunStarted {
            run_id: "2026-12-10T03-00-02Z_k7f2".parse().unwrap(),
            trigger: Trigger::Manual,
        },
    }
}

/// `accept_workflow(new, None)`, which must succeed.
#[track_caller]
pub fn accept(store: &FileStore, new: &NewVersion) -> Acceptance {
    match ready(store.accept_workflow(new, None)) {
        Ok(acceptance) => acceptance,
        Err(error) => panic!("the workflow was not accepted: {error:?}"),
    }
}

/// `accept_workflow(new, Some(base))`, which must succeed.
#[track_caller]
pub fn accept_at(store: &FileStore, new: &NewVersion, base: u32) -> Acceptance {
    match ready(store.accept_workflow(new, Some(base))) {
        Ok(acceptance) => acceptance,
        Err(error) => panic!("the workflow was not accepted: {error:?}"),
    }
}

/// `remove_workflow(SP, WF, T(n), who)`, which must succeed.
#[track_caller]
pub fn remove(store: &FileStore, n: i64, who: &Actor) -> Removal {
    match ready(store.remove_workflow(&sp(), &wf(), t(n), who)) {
        Ok(removal) => removal,
        Err(error) => panic!("the workflow was not removed: {error:?}"),
    }
}

/// `accepted_record(SP, WF)`, which must succeed.
#[track_caller]
pub fn record(store: &FileStore) -> Option<AcceptedWorkflow> {
    ready(store.accepted_record(&sp(), &wf())).unwrap()
}

/// `accepted_workflow(SP, WF)`, which must succeed.
#[track_caller]
pub fn copy(store: &FileStore) -> Option<AcceptedCopy> {
    ready(store.accepted_workflow(&sp(), &wf())).unwrap()
}

/// `workflow_names(space)`, which must succeed, as texts.
#[track_caller]
pub fn names(store: &FileStore, space_name: &str) -> Vec<String> {
    ready(store.workflow_names(&space(space_name)))
        .unwrap()
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// `paused_state(SP, WF)`, which must succeed.
#[track_caller]
pub fn paused_state(store: &FileStore) -> Option<PausedState> {
    ready(store.paused_state(&sp(), &wf())).unwrap()
}

/// `last_interval(SP, WF)`, which must succeed.
#[track_caller]
pub fn last_interval(store: &FileStore) -> Option<LastInterval> {
    ready(store.last_interval(&sp(), &wf())).unwrap()
}

/// `write_paused_state`, which must succeed.
#[track_caller]
pub fn write_paused(store: &FileStore, state: &PausedState) {
    ready(store.write_paused_state(state)).unwrap();
}

/// `write_last_interval`, which must succeed.
#[track_caller]
pub fn write_last(store: &FileStore, last: &LastInterval) {
    ready(store.write_last_interval(last)).unwrap();
}

/// The records of `audit_trail(SP, WF)`, which must succeed and report nothing damaged.
#[track_caller]
pub fn trail(store: &FileStore) -> Vec<AuditRecord> {
    let trail = ready(store.audit_trail(&sp(), &wf())).unwrap();
    assert!(
        trail.damaged.is_empty(),
        "the trail reports damaged records: {:?}",
        trail.damaged
    );
    trail.records
}

/// "The five reads" of the workflow `WF` of `SP`, each of which must succeed.
#[derive(Debug, PartialEq, Eq)]
pub struct Reads {
    pub record: Option<AcceptedWorkflow>,
    pub copy: Option<AcceptedCopy>,
    pub paused: Option<PausedState>,
    pub last: Option<LastInterval>,
    pub trail: Vec<AuditRecord>,
}

/// "The five reads".
#[track_caller]
pub fn five_reads(store: &FileStore) -> Reads {
    Reads {
        record: record(store),
        copy: copy(store),
        paused: paused_state(store),
        last: last_interval(store),
        trail: trail(store),
    }
}

/// `V1` of the test cases: a store over a new root in which `Y1` was accepted.
pub fn v1(tmp: &Tmp) -> FileStore {
    let store = tmp.store();
    let acceptance = accept(&store, &apply(Y1, 0, alice()));
    assert_eq!(acceptance.accepted, rec_v1());
    store
}

/// `V2` of the test cases: `V1`, and then `Y2` accepted from `RB`.
pub fn v2(tmp: &Tmp) -> FileStore {
    let store = v1(tmp);
    let acceptance = accept(&store, &apply_from(Y2, 1, bob(), RB));
    assert_eq!(acceptance.accepted, rec_v2());
    store
}

/// The start of case 36: `V2` with a pause of Alice and a last interval.
pub fn start_of_case_36(tmp: &Tmp) -> FileStore {
    let store = v2(tmp);
    write_paused(&store, &paused(true, 2, alice()));
    write_last(&store, &last(0, 1));
    store
}

/// "The state after case 36": its start, and then the removal at `T(3)` in Bob's name.
pub fn after_case_36(tmp: &Tmp) -> FileStore {
    let store = start_of_case_36(tmp);
    assert_eq!(remove(&store, 3, &bob()), Removal::Removed(rec_v2()));
    store
}

/// `EMPTY` of the test cases: the folder `DIR` with one file in it, an `ACCEPTED` of no
/// bytes.
pub fn empty(tmp: &Tmp) -> FileStore {
    by_hand(&tmp.accepted(), b"");
    tmp.store()
}

/// `chain(error)` of the test cases: the messages of the error and of each of its sources.
pub fn chain(error: &dyn Error) -> Vec<String> {
    let mut messages = vec![error.to_string()];
    let mut cause = error.source();
    while let Some(error) = cause {
        messages.push(error.to_string());
        cause = error.source();
    }
    messages
}

/// What an error of this task says, without the cause that the operating system or the
/// reader of a document names. Two values are equal when the variant and its members are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    /// A `StorageError`: the name of its variant and its path.
    Storage {
        operation: &'static str,
        path: String,
    },
    /// `Document`: the path, the variant of the `ReadError` and the kind it names.
    Document {
        path: String,
        read: &'static str,
        kind: &'static str,
    },
    Misplaced {
        path: String,
        kind: &'static str,
    },
    CopyMissing {
        path: String,
    },
    CopyHash {
        path: String,
        expected: ContentHash,
        found: ContentHash,
    },
    CopyNotText {
        path: String,
    },
    Conflict {
        space: SpaceName,
        workflow: WorkflowName,
        base: u32,
        found: Option<u32>,
    },
    VersionOverflow {
        space: SpaceName,
        workflow: WorkflowName,
    },
    AuditFull {
        space: SpaceName,
        workflow: WorkflowName,
    },
    NotFound {
        space: SpaceName,
        workflow: WorkflowName,
    },
    /// `Encode` with a `WriteError::WrongFormat`: the kind, and the two versions.
    EncodeWrongFormat {
        space: SpaceName,
        workflow: WorkflowName,
        kind: &'static str,
        found: u32,
        expected: u32,
    },
    /// `Encode` with a `WriteError::Json`.
    EncodeJson {
        space: SpaceName,
        workflow: WorkflowName,
        kind: &'static str,
    },
}

/// `Storage(StorageError::<operation> { path, .. })`.
pub fn storage(operation: &'static str, path: &str) -> Said {
    Said::Storage {
        operation,
        path: path.to_owned(),
    }
}

/// `Document { path, source }` with a `ReadError::Invalid` of this kind.
pub fn invalid(path: &str, kind: &'static str) -> Said {
    Said::Document {
        path: path.to_owned(),
        read: "Invalid",
        kind,
    }
}

/// `Document { path, source }` with a `ReadError::Unsupported` of this kind.
pub fn unsupported(path: &str, kind: &'static str) -> Said {
    Said::Document {
        path: path.to_owned(),
        read: "Unsupported",
        kind,
    }
}

/// `Misplaced { path, kind }`.
pub fn misplaced(path: &str, kind: &'static str) -> Said {
    Said::Misplaced {
        path: path.to_owned(),
        kind,
    }
}

/// `Conflict { space: SP, workflow: WF, base, found }`.
pub fn conflict(base: u32, found: Option<u32>) -> Said {
    Said::Conflict {
        space: sp(),
        workflow: wf(),
        base,
        found,
    }
}

/// `VersionOverflow { space: SP, workflow: WF }`.
pub fn version_overflow() -> Said {
    Said::VersionOverflow {
        space: sp(),
        workflow: wf(),
    }
}

/// `AuditFull { space: SP, workflow: WF }`.
pub fn audit_full() -> Said {
    Said::AuditFull {
        space: sp(),
        workflow: wf(),
    }
}

/// `NotFound { space: SP, workflow: WF }`.
pub fn not_found() -> Said {
    Said::NotFound {
        space: sp(),
        workflow: wf(),
    }
}

/// `Encode { space: SP, workflow: WF, source }` with a `WriteError::WrongFormat` of this
/// kind for a document that carries the format 2.
pub fn wrong_format(kind: &'static str) -> Said {
    Said::EncodeWrongFormat {
        space: sp(),
        workflow: wf(),
        kind,
        found: 2,
        expected: 1,
    }
}

/// An error of this task.
pub trait Refusal: Error + Debug {
    /// What the error says.
    fn said(&self) -> Said;
}

fn said_by_storage(error: &StorageError) -> Said {
    let (operation, path) = match error {
        StorageError::CreateFolder { path, .. } => ("CreateFolder", path),
        StorageError::ListFolder { path, .. } => ("ListFolder", path),
        StorageError::Inspect { path, .. } => ("Inspect", path),
        StorageError::Read { path, .. } => ("Read", path),
        StorageError::Write { path, .. } => ("Write", path),
        StorageError::Remove { path, .. } => ("Remove", path),
    };
    storage(operation, path)
}

fn said_by_document(path: &str, source: &ReadError) -> Said {
    match source {
        ReadError::Invalid { kind, .. } => invalid(path, kind),
        ReadError::Unsupported { kind, .. } => unsupported(path, kind),
    }
}

fn said_by_encode(space: &SpaceName, workflow: &WorkflowName, source: &WriteError) -> Said {
    let (space, workflow) = (space.clone(), workflow.clone());
    match source {
        WriteError::WrongFormat {
            kind,
            found,
            expected,
        } => Said::EncodeWrongFormat {
            space,
            workflow,
            kind,
            found: *found,
            expected: *expected,
        },
        WriteError::Json { kind, .. } => Said::EncodeJson {
            space,
            workflow,
            kind,
        },
    }
}

impl Refusal for StorageError {
    fn said(&self) -> Said {
        said_by_storage(self)
    }
}

impl Refusal for ReadWorkflowError {
    fn said(&self) -> Said {
        match self {
            ReadWorkflowError::Document { path, source } => said_by_document(path, source),
            ReadWorkflowError::Misplaced { path, kind } => misplaced(path, kind),
            ReadWorkflowError::CopyMissing { path } => Said::CopyMissing { path: path.clone() },
            ReadWorkflowError::CopyHash {
                path,
                expected,
                found,
            } => Said::CopyHash {
                path: path.clone(),
                expected: *expected,
                found: *found,
            },
            ReadWorkflowError::CopyNotText { path } => Said::CopyNotText { path: path.clone() },
            ReadWorkflowError::Storage(error) => said_by_storage(error),
        }
    }
}

impl Refusal for ChangeWorkflowError {
    fn said(&self) -> Said {
        match self {
            ChangeWorkflowError::Conflict {
                space,
                workflow,
                base,
                found,
            } => Said::Conflict {
                space: space.clone(),
                workflow: workflow.clone(),
                base: *base,
                found: *found,
            },
            ChangeWorkflowError::VersionOverflow { space, workflow } => Said::VersionOverflow {
                space: space.clone(),
                workflow: workflow.clone(),
            },
            ChangeWorkflowError::AuditFull { space, workflow } => Said::AuditFull {
                space: space.clone(),
                workflow: workflow.clone(),
            },
            ChangeWorkflowError::Encode {
                space,
                workflow,
                source,
            } => said_by_encode(space, workflow, source),
            ChangeWorkflowError::Document { path, source } => said_by_document(path, source),
            ChangeWorkflowError::Misplaced { path, kind } => misplaced(path, kind),
            ChangeWorkflowError::Storage(error) => said_by_storage(error),
        }
    }
}

impl Refusal for WriteWorkflowError {
    fn said(&self) -> Said {
        match self {
            WriteWorkflowError::NotFound { space, workflow } => Said::NotFound {
                space: space.clone(),
                workflow: workflow.clone(),
            },
            WriteWorkflowError::Encode {
                space,
                workflow,
                source,
            } => said_by_encode(space, workflow, source),
            WriteWorkflowError::Storage(error) => said_by_storage(error),
        }
    }
}

/// The error of a call that must be refused. Where the error is a refusal of the storage or
/// a document that cannot be used, its cause is only required to be there: no test looks at
/// what the operating system or the JSON reader says.
#[track_caller]
pub fn refusal<T: Debug, E: Refusal>(result: Result<T, E>) -> E {
    let error = match result {
        Ok(value) => panic!("expected an error, got Ok({value:?})"),
        Err(error) => error,
    };
    if matches!(error.said(), Said::Storage { .. } | Said::Document { .. }) {
        assert!(
            error.source().is_some(),
            "the error has no cause: {error:?}"
        );
    }
    error
}

/// What the error of a call that must be refused says.
#[track_caller]
pub fn refused<T: Debug, E: Refusal>(result: Result<T, E>) -> Said {
    refusal(result).said()
}
