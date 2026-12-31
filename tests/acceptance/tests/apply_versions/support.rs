//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;
use std::fs;
use std::future::Future;
use std::path::Path;
use std::pin::Pin;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, Once};
use std::task::{Context, Poll, Waker};
use std::thread::ThreadId;

use pero_access::{Admitted, Identity, Scope};
use pero_config::{SecretProvider, SecretValue, SecretsError};
use pero_contracts::api::{
    AcceptedVersion, AccessLevel, ApiError, ApplyOutcome, CheckReport, ErrorCode, ManagedBy,
    WorkflowApplyRequest, WorkflowDeleteRequest, WorkflowDeleteResponse,
};
use pero_contracts::state::{
    AcceptedThrough, AcceptedWorkflow, Actor, AuditEvent, AuditRecord, LastInterval, PausedState,
    StateFile,
};
use pero_contracts::workflow::SecretName;
use pero_contracts::{
    Clock, ContentHash, Duration, FormatVersion, Interval, ManualClock, SharedClock, Sleep,
    SpaceName, Timestamp, WorkflowName,
};
use pero_preflight::{
    Applied, ApplyError, DeleteError, TargetSpace, apply_workflow, delete_workflow,
};
use pero_state::{
    Acceptance, AcceptedCopy, AuditTrail, ChangeWorkflowError, FileStore, NewVersion,
    ReadWorkflowError, Removal, StorageError, WorkflowStore, WriteWorkflowError,
};
use tempfile::TempDir;

// ---------------------------------------------------------------------------------------
// The texts
// ---------------------------------------------------------------------------------------

/// `Y1`: 74 bytes.
pub const Y1: &str =
    "format: 1\nname: export\nsteps:\n  - id: a\n    timeout: 1m\n    run: echo one\n";

/// `Y2`: `Y1` with `echo two`.
pub const Y2: &str =
    "format: 1\nname: export\nsteps:\n  - id: a\n    timeout: 1m\n    run: echo two\n";

/// `Y3`: `Y1` with `echo three`.
pub const Y3: &str =
    "format: 1\nname: export\nsteps:\n  - id: a\n    timeout: 1m\n    run: echo three\n";

/// `CRLF`: `Y1` with every `\n` replaced by `\r\n`.
pub const CRLF: &str =
    "format: 1\r\nname: export\r\nsteps:\r\n  - id: a\r\n    timeout: 1m\r\n    run: echo one\r\n";

/// `OTHER`: `Y1` with `name: nightly-load`.
pub const OTHER: &str =
    "format: 1\nname: nightly-load\nsteps:\n  - id: a\n    timeout: 1m\n    run: echo one\n";

/// `NOVAR`: `Y1` with the line `vars: [MISSING]` after the line `name: export`.
pub const NOVAR: &str = "format: 1\nname: export\nvars: [MISSING]\nsteps:\n  - id: a\n    timeout: 1m\n    run: echo one\n";

/// `SECRET`: `Y1` followed by the line `    secrets: [TOKEN]`.
pub const SECRET: &str = "format: 1\nname: export\nsteps:\n  - id: a\n    timeout: 1m\n    run: echo one\n    secrets: [TOKEN]\n";

/// `DOT`: `Y1` with the line `    workdir: ./app` before the line `    run: echo one`.
pub const DOT: &str = "format: 1\nname: export\nsteps:\n  - id: a\n    timeout: 1m\n    workdir: ./app\n    run: echo one\n";

/// `NOTYAML`.
pub const NOTYAML: &str = "format: 1\nname: export\nsteps: [\n";

/// `NUL`.
pub const NUL: &str = "format: 1\nname: export\u{0}\nsteps: []\n";

/// `POOLED`.
pub const POOLED: &str = "format: 1\nname: export\nsteps:\n  - id: a\n    timeout: 1m\n    pool: gpu\n    run: only-here-221 one\n";

/// `FRAME`.
pub const FRAME: &str = "the workflow file fails the preflight check, finding 1 of 1: ";

/// The text of `H1`, the hash of `Y1`.
pub const H1_TEXT: &str = "sha256:405b014931fd50b5f1995584cdaddf33f9b396838e5818685b0ac7abe93b7504";

/// The text of `H2`, the hash of `Y2`.
pub const H2_TEXT: &str = "sha256:41eb5788205a6c36861142d2010b5d115abf641cdb794d0402160d79715997d8";

/// The text of the hash of `CRLF`.
pub const CRLF_HASH_TEXT: &str =
    "sha256:03cd940773fe47f68234defa4b54e584977af6524b09ffd468793f3baa769e2d";

/// The message of 016 B24 for the space `dev`.
pub const FOLDER_TEXT: &str =
    "the space dev is managed through its folder: its workflows are changed there";

/// The message of `ApplyError::Leftover` for `export` of `dev` (case 14).
pub const APPLY_LEFTOVER_TEXT: &str = "the workflow export of the space dev was not created: the paused state or the last interval that an earlier workflow of that name left could not be removed";

/// The message of `DeleteError::Leftover` for `export` of `dev` (case 24).
pub const DELETE_LEFTOVER_TEXT: &str = "the workflow export of the space dev was deleted, and its paused state or its last interval could not be removed";

/// The message of `DeleteError::NotFound` for `export` of `dev` (case 22).
pub const NOT_FOUND_TEXT: &str = "the workflow export has no accepted version in the space dev";

/// The message of a version without a next one (case 17).
pub const OVERFLOW_TEXT: &str =
    "the workflow export of the space dev has the version 4294967295, and there is no next one";

/// The message of an audit trail without a next number (case 18).
pub const AUDIT_FULL_TEXT: &str = "the audit trail of the workflow export of the space dev has the number 4294967295, and there is no next one";

/// A hash from its text.
pub fn hash(text: &str) -> ContentHash {
    match text.parse() {
        Ok(hash) => hash,
        Err(error) => panic!("{text:?} is no content hash: {error:?}"),
    }
}

/// `H1`. The table of the test cases gives the text; it must be the hash of `Y1`.
pub fn h1() -> ContentHash {
    let hash = hash(H1_TEXT);
    assert_eq!(Y1.len(), 74, "Y1 has 74 bytes");
    assert_eq!(hash, ContentHash::of(Y1.as_bytes()), "H1 is the hash of Y1");
    hash
}

/// `H2`.
pub fn h2() -> ContentHash {
    let hash = hash(H2_TEXT);
    assert_eq!(hash, ContentHash::of(Y2.as_bytes()), "H2 is the hash of Y2");
    hash
}

/// The hash of `Y3`.
pub fn h3() -> ContentHash {
    ContentHash::of(Y3.as_bytes())
}

// ---------------------------------------------------------------------------------------
// Names and times
// ---------------------------------------------------------------------------------------

/// A space name from its text.
pub fn space(name: &str) -> SpaceName {
    match name.parse() {
        Ok(space) => space,
        Err(error) => panic!("{name:?} is no space name: {error:?}"),
    }
}

/// A workflow name from its text.
pub fn workflow(name: &str) -> WorkflowName {
    match name.parse() {
        Ok(workflow) => workflow,
        Err(error) => panic!("{name:?} is no workflow name: {error:?}"),
    }
}

/// The space `dev`.
pub fn dev() -> SpaceName {
    space("dev")
}

/// The space `team`.
pub fn team() -> SpaceName {
    space("team")
}

/// The workflow `export`.
pub fn export() -> WorkflowName {
    workflow("export")
}

/// A timestamp from its text.
pub fn ts(text: &str) -> Timestamp {
    match text.parse() {
        Ok(time) => time,
        Err(error) => panic!("{text:?} is no timestamp: {error:?}"),
    }
}

/// `T+n`: `n` minutes after `T0` = `2026-12-25T03:00:00.000Z`, for `n` below 60.
pub fn t(minutes: u32) -> Timestamp {
    assert!(minutes < 60, "T+n is written for n below 60");
    ts(&format!("2026-12-25T03:{minutes:02}:00.000Z"))
}

/// `2026-12-25T02:00:00.000Z`, the time of a record that a case writes through the store.
pub fn two_o_clock() -> Timestamp {
    ts("2026-12-25T02:00:00.000Z")
}

/// `2026-12-25T04:00:00.000Z` (case 44).
pub fn four_o_clock() -> Timestamp {
    ts("2026-12-25T04:00:00.000Z")
}

/// A duration from its text, such as `2m`.
pub fn duration(text: &str) -> Duration {
    match text.parse() {
        Ok(duration) => duration,
        Err(error) => panic!("{text:?} is no duration: {error:?}"),
    }
}

/// The name of a secret.
pub fn secret(name: &str) -> SecretName {
    match name.parse() {
        Ok(secret) => secret,
        Err(error) => panic!("{name:?} is no secret name: {error:?}"),
    }
}

// ---------------------------------------------------------------------------------------
// The callers
// ---------------------------------------------------------------------------------------

/// `Actor::User { name }`.
pub fn user(name: &str) -> Actor {
    Actor::User {
        name: name.to_owned(),
    }
}

/// A caller without groups, with these levels.
pub fn caller(name: &str, levels: &[(&str, AccessLevel)]) -> Admitted {
    let map: BTreeMap<SpaceName, AccessLevel> = levels
        .iter()
        .map(|(name, level)| (space(name), *level))
        .collect();
    Admitted {
        identity: Identity::new(name, Vec::<String>::new()),
        scope: Scope::new(map),
    }
}

/// `alice`: a member of `dev`.
pub fn alice() -> Admitted {
    caller("alice", &[("dev", AccessLevel::Member)])
}

/// `bob`: an administrator of `dev`.
pub fn bob() -> Admitted {
    caller("bob", &[("dev", AccessLevel::Administrator)])
}

/// `rita`: a reader of `dev`.
pub fn rita() -> Admitted {
    caller("rita", &[("dev", AccessLevel::Reader)])
}

// ---------------------------------------------------------------------------------------
// Files
// ---------------------------------------------------------------------------------------

/// What `pero_acceptance::tree` gives: every entry below a folder by its name, with the
/// bytes of a file and `None` for anything else.
pub type Tree = BTreeMap<String, Option<Vec<u8>>>;

/// Writes a file with the folders above it.
pub fn write_file(path: &str, bytes: impl AsRef<[u8]>) {
    if let Some(parent) = Path::new(path).parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        panic!("cannot create the folder {}: {error}", parent.display());
    }
    if let Err(error) = fs::write(path, bytes) {
        panic!("cannot write the file {path}: {error}");
    }
}

/// The bytes of a file.
pub fn read_file(path: &str) -> Vec<u8> {
    match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => panic!("cannot read the file {path}: {error}"),
    }
}

/// Makes a folder with the folders above it.
pub fn create_folder(path: &str) {
    if let Err(error) = fs::create_dir_all(path) {
        panic!("cannot create the folder {path}: {error}");
    }
}

/// Whether something is at the path. A link is not followed.
pub fn exists(path: &str) -> bool {
    fs::symlink_metadata(path).is_ok()
}

/// The files of a tree, without its folders.
pub fn files_of(tree: &Tree) -> BTreeMap<String, Vec<u8>> {
    tree.iter()
        .filter_map(|(name, content)| content.clone().map(|bytes| (name.clone(), bytes)))
        .collect()
}

/// The bytes of the file that holds a document.
pub fn json_of<D: StateFile>(document: &D) -> Vec<u8> {
    match document.to_json() {
        Ok(bytes) => bytes,
        Err(error) => panic!("a document of the case cannot be written: {error:?}"),
    }
}

/// The temporary folder of one case: `TMP`, with `APPS` in it.
pub struct Tmp {
    /// Removes the folder when the case ends.
    _guard: TempDir,
    path: String,
}

impl Tmp {
    /// A new temporary folder with the empty folder `apps`. Its path is resolved once,
    /// because the temporary folder of macOS is reached through a link and the cases
    /// compare the paths of messages as text.
    pub fn new() -> Tmp {
        let guard = match tempfile::tempdir() {
            Ok(guard) => guard,
            Err(error) => panic!("cannot create a temporary folder: {error}"),
        };
        let canonical = match guard.path().canonicalize() {
            Ok(path) => path,
            Err(error) => panic!(
                "cannot resolve the temporary folder {}: {error}",
                guard.path().display()
            ),
        };
        let Some(path) = canonical.to_str() else {
            panic!("the temporary folder {} is not UTF-8", canonical.display());
        };
        let tmp = Tmp {
            _guard: guard,
            path: path.to_owned(),
        };
        create_folder(&tmp.apps());
        tmp
    }

    /// `TMP`.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// `TMP/<name>`.
    pub fn at(&self, name: &str) -> String {
        format!("{}/{name}", self.path)
    }

    /// `APPS`: `TMP/apps`, an empty folder.
    pub fn apps(&self) -> String {
        self.at("apps")
    }

    /// `DATA`: `TMP/data`. The case does not create it.
    pub fn data(&self) -> String {
        self.at("data")
    }

    /// The folder of a workflow of a space below `DATA`.
    pub fn dir_of(&self, space: &str, workflow: &str) -> String {
        format!("{}/workflows/{space}/{workflow}", self.data())
    }

    /// `DIR`: `DATA/workflows/dev/export`.
    pub fn dir(&self) -> String {
        self.dir_of("dev", "export")
    }

    /// `DIR/<name>`.
    pub fn in_dir(&self, name: &str) -> String {
        format!("{}/{name}", self.dir())
    }

    /// `FileStore::new(DATA)`.
    pub fn store(&self) -> FileStore {
        match FileStore::new(self.data()) {
            Ok(store) => store,
            Err(error) => panic!("the store of the case cannot be built: {error:?}"),
        }
    }

    /// `pero_acceptance::tree(DATA)`.
    pub fn tree(&self) -> Tree {
        pero_acceptance::tree(Path::new(&self.data()))
    }

    /// Whether `DATA` exists.
    pub fn data_exists(&self) -> bool {
        exists(&self.data())
    }

    /// The files of `DIR`: the files below it, by their paths relative to `DIR`.
    pub fn files(&self) -> BTreeMap<String, Vec<u8>> {
        files_of(&pero_acceptance::tree(Path::new(&self.dir())))
    }

    /// The names of the files of `DIR`.
    pub fn file_names(&self) -> Vec<String> {
        self.files().into_keys().collect()
    }

    /// `DEV`.
    pub fn dev(&self) -> TargetSpace {
        TargetSpace {
            name: dev(),
            managed_by: ManagedBy::Api,
            vars: BTreeMap::new(),
            pools: BTreeMap::new(),
            apps_roots: vec![self.apps()],
            path: "/usr/bin:/bin".to_owned(),
            notify_failed: Vec::new(),
            notify_recovered: Vec::new(),
        }
    }

    /// `DEV_FOLDER`.
    pub fn dev_folder(&self) -> TargetSpace {
        TargetSpace {
            managed_by: ManagedBy::Folder,
            ..self.dev()
        }
    }

    /// `TEAM`.
    pub fn team(&self) -> TargetSpace {
        TargetSpace {
            name: team(),
            ..self.dev()
        }
    }

    /// `TEAM_FOLDER`.
    pub fn team_folder(&self) -> TargetSpace {
        TargetSpace {
            managed_by: ManagedBy::Folder,
            ..self.team()
        }
    }
}

// ---------------------------------------------------------------------------------------
// Results
// ---------------------------------------------------------------------------------------

/// The value of an `Ok`; anything else fails the case.
pub fn ok<T, E: Debug>(result: Result<T, E>, what: &str) -> T {
    match result {
        Ok(value) => value,
        Err(error) => panic!("{what}: expected Ok, got the error {error:?}"),
    }
}

/// The error of an `Err`; anything else fails the case.
pub fn err<T: Debug, E>(result: Result<T, E>, what: &str) -> E {
    match result {
        Ok(value) => panic!("{what}: expected an error, got {value:?}"),
        Err(error) => error,
    }
}

/// `api(error)` of the test cases: `ApiError::from(error)`.
pub fn api(error: impl Into<ApiError>) -> ApiError {
    error.into()
}

/// An `ApiError` written as `code / message`.
pub fn assert_api(found: &ApiError, code: ErrorCode, message: &str, what: &str) {
    assert_eq!(found.code, code, "{what}: the code of {found:?}");
    assert_eq!(found.message, message, "{what}: the message");
}

/// The outcome and the version of an answer.
pub fn assert_outcome(applied: &Applied, outcome: ApplyOutcome, version: u32, what: &str) {
    assert_eq!(
        applied.response.outcome, outcome,
        "{what}: the outcome of {:?}",
        applied.response
    );
    assert_eq!(
        applied.response.accepted.version, version,
        "{what}: the accepted version"
    );
}

/// The report of an apply that was refused, and `api` of that error; anything else fails
/// the case.
pub fn refused(result: Result<Applied, ApplyError>, what: &str) -> (CheckReport, ApiError) {
    match result {
        Err(ApplyError::Refused { report }) => {
            // The variant holds the report and nothing else, so this is the error again.
            let api = ApiError::from(ApplyError::Refused {
                report: report.clone(),
            });
            (report, api)
        }
        other => panic!("{what}: expected Err(Refused {{ .. }}), got {other:?}"),
    }
}

// ---------------------------------------------------------------------------------------
// Records
// ---------------------------------------------------------------------------------------

/// `rec(version, hash, at, by, through, root, file)` of the test cases, for `export` of
/// `dev`.
pub fn rec(
    version: u32,
    hash: ContentHash,
    at: Timestamp,
    by: Actor,
    through: AcceptedThrough,
    root: Option<&str>,
    file: Option<&str>,
) -> AcceptedWorkflow {
    AcceptedWorkflow {
        format: FormatVersion::V1,
        space: dev(),
        workflow: export(),
        version,
        hash,
        accepted_at: at,
        accepted_by: by,
        through,
        source_root: root.map(str::to_owned),
        source_file: file.map(str::to_owned),
    }
}

/// `rec(version, hash, at, <name>, apply, root, -)`.
pub fn rec_apply(
    version: u32,
    hash: ContentHash,
    at: Timestamp,
    name: &str,
    root: Option<&str>,
) -> AcceptedWorkflow {
    rec(
        version,
        hash,
        at,
        user(name),
        AcceptedThrough::Apply,
        root,
        None,
    )
}

/// `ver(version, hash, at, <name>, apply, root, -)`.
pub fn ver_apply(
    version: u32,
    hash: ContentHash,
    at: Timestamp,
    name: &str,
    root: Option<&str>,
) -> AcceptedVersion {
    AcceptedVersion::new(&rec_apply(version, hash, at, name, root))
}

/// `acc(version, hash, through, at, by)` of the test cases.
pub fn acc(
    version: u32,
    hash: ContentHash,
    through: AcceptedThrough,
    at: Timestamp,
    by: Actor,
) -> AuditRecord {
    AuditRecord {
        format: AuditRecord::FORMAT,
        at,
        by,
        space: dev(),
        workflow: export(),
        event: AuditEvent::WorkflowAccepted {
            version,
            hash,
            through,
        },
    }
}

/// `acc(version, hash, apply, at, <name>)`.
pub fn acc_apply(version: u32, hash: ContentHash, at: Timestamp, name: &str) -> AuditRecord {
    acc(version, hash, AcceptedThrough::Apply, at, user(name))
}

/// `del(version, at, <name>)` of the test cases.
pub fn del(version: u32, at: Timestamp, name: &str) -> AuditRecord {
    AuditRecord {
        format: AuditRecord::FORMAT,
        at,
        by: user(name),
        space: dev(),
        workflow: export(),
        event: AuditEvent::WorkflowDeleted { version },
    }
}

/// The document of `PL(flag)` and `PW(flag)`.
pub fn paused_doc(flag: bool) -> PausedState {
    PausedState {
        format: PausedState::FORMAT,
        space: dev(),
        workflow: export(),
        paused: flag,
        changed_at: ts("2026-12-24T00:00:00.000Z"),
        changed_by: user("carol"),
    }
}

/// The document of `LL` and `LW`.
pub fn last_doc() -> LastInterval {
    let interval = match Interval::new(
        ts("2026-12-24T00:00:00.000Z"),
        ts("2026-12-24T01:00:00.000Z"),
    ) {
        Ok(interval) => interval,
        Err(error) => panic!("the interval of the case is refused: {error:?}"),
    };
    LastInterval {
        format: LastInterval::FORMAT,
        space: dev(),
        workflow: export(),
        interval,
    }
}

// ---------------------------------------------------------------------------------------
// The requests
// ---------------------------------------------------------------------------------------

/// A request of `workflow_apply`.
pub fn request(
    space: &SpaceName,
    text: &str,
    root: Option<&str>,
    base: Option<u32>,
) -> WorkflowApplyRequest {
    WorkflowApplyRequest {
        space: space.clone(),
        yaml: text.to_owned(),
        source_root: root.map(str::to_owned),
        base_version: base,
    }
}

/// The request of `workflow_delete` for `export` of `dev`.
pub fn delete_request() -> WorkflowDeleteRequest {
    WorkflowDeleteRequest {
        space: dev(),
        workflow: export(),
    }
}

// ---------------------------------------------------------------------------------------
// `NAMES(answer)`, the secret provider
// ---------------------------------------------------------------------------------------

/// The fixed answer of a provider. `SecretsError` cannot be cloned, so the error that a
/// case names is built anew for every call.
enum Answer {
    Names(BTreeSet<SecretName>),
    UnknownSpace(SpaceName),
}

/// `NAMES(answer)`: `names` counts its calls and gives the fixed answer, and `fetch` fails
/// the case.
pub struct Names {
    answer: Answer,
    asked: RefCell<Vec<SpaceName>>,
}

impl Names {
    /// `NONE`: `NAMES(Ok(the empty set))`.
    pub fn none() -> Names {
        Names::of(&[])
    }

    /// `NAMES(Ok({names}))`.
    pub fn of(names: &[&str]) -> Names {
        Names {
            answer: Answer::Names(names.iter().map(|name| secret(name)).collect()),
            asked: RefCell::new(Vec::new()),
        }
    }

    /// `NAMES(Err(SecretsError::UnknownSpace { space }))`.
    pub fn unknown(space: SpaceName) -> Names {
        Names {
            answer: Answer::UnknownSpace(space),
            asked: RefCell::new(Vec::new()),
        }
    }

    /// How often `names` was called.
    pub fn calls(&self) -> usize {
        self.asked.borrow().len()
    }

    /// The spaces that `names` was called with, in the order of the calls.
    pub fn asked(&self) -> Vec<SpaceName> {
        self.asked.borrow().clone()
    }
}

impl SecretProvider for Names {
    async fn names(&self, space: &SpaceName) -> Result<BTreeSet<SecretName>, SecretsError> {
        self.asked.borrow_mut().push(space.clone());
        match &self.answer {
            Answer::Names(names) => Ok(names.clone()),
            Answer::UnknownSpace(space) => Err(SecretsError::UnknownSpace {
                space: space.clone(),
            }),
        }
    }

    async fn fetch(
        &self,
        space: &SpaceName,
        names: &[SecretName],
    ) -> Result<BTreeMap<SecretName, SecretValue>, SecretsError> {
        panic!("fetch was called for the space {space} and the names {names:?}: CK1 forbids it");
    }
}

// ---------------------------------------------------------------------------------------
// `COUNT`, the clock that counts
// ---------------------------------------------------------------------------------------

/// `COUNT`: `now` counts its calls and gives the time of a `ManualClock`; a sleep fails
/// the case.
pub struct CountClock {
    time: ManualClock,
    nows: AtomicU32,
}

impl Clock for CountClock {
    fn now(&self) -> Timestamp {
        self.nows.fetch_add(1, Ordering::SeqCst);
        self.time.now()
    }

    fn sleep_until(&self, deadline: Timestamp) -> Sleep {
        panic!("sleep_until({deadline}) was called on the clock of the case: GN4 forbids it");
    }

    fn sleep(&self, duration: Duration) -> Sleep {
        panic!("sleep({duration}) was called on the clock of the case: GN4 forbids it");
    }
}

/// `COUNT` with the `SharedClock` that is passed to the function under test.
pub struct Counting {
    count: Arc<CountClock>,
    /// The clock as the functions take it.
    pub clock: SharedClock,
}

impl Counting {
    /// A counting clock that stands at `start`.
    pub fn new(start: Timestamp) -> Counting {
        let count = Arc::new(CountClock {
            time: ManualClock::new(start),
            nows: AtomicU32::new(0),
        });
        let clock: SharedClock = count.clone();
        Counting { count, clock }
    }

    /// How often `now` was called since the clock was made.
    pub fn nows(&self) -> u32 {
        self.count.nows.load(Ordering::SeqCst)
    }
}

// ---------------------------------------------------------------------------------------
// `REC`, the recording store
// ---------------------------------------------------------------------------------------

/// The methods that a case may let fail.
const FAILING: [&str; 5] = [
    "accepted_record",
    "accept_workflow",
    "remove_workflow",
    "remove_paused_state",
    "remove_last_interval",
];

/// `X` of the test cases.
fn x() -> StorageError {
    StorageError::Read {
        path: "/x".to_owned(),
        source: std::io::Error::other("no"),
    }
}

/// The error of a removal that the store of a case lets fail.
fn remove_error(method: &str) -> StorageError {
    StorageError::Remove {
        path: format!("/x/{method}"),
        source: std::io::Error::other("no"),
    }
}

/// `REC`: notes the name of the method of every call, with the poll number, and passes the
/// call on to the `FileStore`. A failing method answers with an error of its own after
/// noting the call and without passing it on.
pub struct Rec<'a> {
    store: &'a FileStore,
    polls: Cell<u32>,
    calls: RefCell<Vec<(&'static str, u32)>>,
    failing: Vec<&'static str>,
}

impl<'a> Rec<'a> {
    /// `REC` over a store.
    pub fn new(store: &'a FileStore) -> Rec<'a> {
        Rec::failing(store, &[])
    }

    /// `REC` with failing methods.
    pub fn failing(store: &'a FileStore, methods: &[&'static str]) -> Rec<'a> {
        for method in methods {
            assert!(
                FAILING.contains(method),
                "the test cases define no error of REC for the method {method}"
            );
        }
        Rec {
            store,
            polls: Cell::new(0),
            calls: RefCell::new(Vec::new()),
            failing: methods.to_vec(),
        }
    }

    /// Notes a call where it starts to run, and says whether the method is a failing one.
    fn note(&self, method: &'static str) -> bool {
        self.calls.borrow_mut().push((method, self.polls.get()));
        self.failing.contains(&method)
    }

    /// The calls noted since the last look, in order, each with its poll number. The list
    /// is emptied.
    pub fn numbered(&self) -> Vec<(&'static str, u32)> {
        std::mem::take(&mut *self.calls.borrow_mut())
    }

    /// The calls noted since the last look, in order. The list is emptied.
    pub fn calls(&self) -> Vec<&'static str> {
        self.numbered().into_iter().map(|(name, _)| name).collect()
    }

    /// The counter of polls.
    pub fn polls(&self) -> u32 {
        self.polls.get()
    }

    /// `counted(action)`: sets the counter to 0 and returns a future around the future of
    /// the action. Every time it is polled, it adds 1 to the counter and then polls the
    /// action once.
    pub fn counted<'r, F>(&'r self, action: F) -> impl Future<Output = F::Output> + 'r
    where
        F: Future + 'r,
    {
        self.polls.set(0);
        let mut action = Box::pin(action);
        std::future::poll_fn(move |context| {
            self.polls.set(self.polls.get() + 1);
            action.as_mut().poll(context)
        })
    }
}

impl WorkflowStore for Rec<'_> {
    async fn accept_workflow(
        &self,
        new: &NewVersion,
        base_version: Option<u32>,
    ) -> Result<Acceptance, ChangeWorkflowError> {
        if self.note("accept_workflow") {
            return Err(ChangeWorkflowError::Storage(x()));
        }
        self.store.accept_workflow(new, base_version).await
    }

    async fn remove_workflow(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
        at: Timestamp,
        by: &Actor,
    ) -> Result<Removal, ChangeWorkflowError> {
        if self.note("remove_workflow") {
            return Err(ChangeWorkflowError::Storage(x()));
        }
        self.store.remove_workflow(space, workflow, at, by).await
    }

    async fn accepted_record(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<AcceptedWorkflow>, ReadWorkflowError> {
        if self.note("accepted_record") {
            return Err(ReadWorkflowError::Storage(x()));
        }
        self.store.accepted_record(space, workflow).await
    }

    async fn accepted_workflow(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<AcceptedCopy>, ReadWorkflowError> {
        self.note("accepted_workflow");
        self.store.accepted_workflow(space, workflow).await
    }

    async fn workflow_names(&self, space: &SpaceName) -> Result<Vec<WorkflowName>, StorageError> {
        self.note("workflow_names");
        self.store.workflow_names(space).await
    }

    async fn paused_state(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<PausedState>, ReadWorkflowError> {
        self.note("paused_state");
        self.store.paused_state(space, workflow).await
    }

    async fn write_paused_state(&self, state: &PausedState) -> Result<(), WriteWorkflowError> {
        self.note("write_paused_state");
        self.store.write_paused_state(state).await
    }

    async fn remove_paused_state(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<(), StorageError> {
        if self.note("remove_paused_state") {
            return Err(remove_error("remove_paused_state"));
        }
        self.store.remove_paused_state(space, workflow).await
    }

    async fn last_interval(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<LastInterval>, ReadWorkflowError> {
        self.note("last_interval");
        self.store.last_interval(space, workflow).await
    }

    async fn write_last_interval(&self, last: &LastInterval) -> Result<(), WriteWorkflowError> {
        self.note("write_last_interval");
        self.store.write_last_interval(last).await
    }

    async fn remove_last_interval(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<(), StorageError> {
        if self.note("remove_last_interval") {
            return Err(remove_error("remove_last_interval"));
        }
        self.store.remove_last_interval(space, workflow).await
    }

    async fn audit_trail(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<AuditTrail, StorageError> {
        self.note("audit_trail");
        self.store.audit_trail(space, workflow).await
    }
}

/// No store call.
pub const NO_CALLS: [&str; 0] = [];

/// The four calls of an apply that creates a workflow (ST3).
pub const CREATE_CALLS: [&str; 4] = [
    "accepted_record",
    "remove_paused_state",
    "remove_last_interval",
    "accept_workflow",
];

/// The three calls of a delete that removes a workflow (DL2).
pub const DELETE_CALLS: [&str; 3] = [
    "remove_workflow",
    "remove_paused_state",
    "remove_last_interval",
];

/// *One poll number*: every call of the action has the same. The number itself is returned
/// and is not fixed by any case.
pub fn one_poll_number(calls: &[(&'static str, u32)], what: &str) -> u32 {
    let Some((_, first)) = calls.first() else {
        panic!("{what}: the action made no store call");
    };
    assert!(
        calls.iter().all(|(_, number)| number == first),
        "{what}: the store calls of one action fall into more than one poll of its future: {calls:?}"
    );
    *first
}

/// The names of numbered calls.
pub fn names_of(calls: &[(&'static str, u32)]) -> Vec<&'static str> {
    calls.iter().map(|(name, _)| *name).collect()
}

// ---------------------------------------------------------------------------------------
// Polls
// ---------------------------------------------------------------------------------------

/// *Polled once by hand*: one poll with a `Context` made of `std::task::Waker::noop()`.
pub fn poll_by_hand<F: Future>(action: Pin<&mut F>) -> Poll<F::Output> {
    let mut context = Context::from_waker(Waker::noop());
    action.poll(&mut context)
}

/// *Polled n times*: the future of the action is polled once and the case then yields with
/// `tokio::task::yield_now().await`, n times. Every poll must be pending, and `each` runs
/// after every poll.
pub async fn polled<F>(mut action: Pin<&mut F>, times: usize, what: &str, mut each: impl FnMut())
where
    F: Future,
    F::Output: Debug,
{
    for round in 1..=times {
        let poll = std::future::poll_fn(|context| Poll::Ready(action.as_mut().poll(context))).await;
        if let Poll::Ready(answer) = poll {
            panic!(
                "{what}: poll {round} of {times} is not pending while the pool is held: {answer:?}"
            );
        }
        each();
        tokio::task::yield_now().await;
    }
}

/// *A runtime of its own*: one thread, a blocking pool of one thread; it is ended with
/// `shutdown_background()`.
pub fn own_runtime<F: Future>(case: F) -> F::Output {
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .max_blocking_threads(1)
        .build_local(Default::default())
    {
        Ok(runtime) => runtime,
        Err(error) => panic!("the runtime of the case cannot be built: {error}"),
    };
    let answer = runtime.block_on(case);
    runtime.shutdown_background();
    answer
}

/// *The pool is held*: a closure given to `spawn_blocking` has told the case that it runs
/// and waits on a channel of the case.
pub struct HeldPool {
    gate: mpsc::Sender<()>,
    held: tokio::task::JoinHandle<()>,
}

/// Holds the one thread of the blocking pool. It returns when the closure runs.
pub fn hold_pool() -> HeldPool {
    let (runs, told) = mpsc::channel::<()>();
    let (gate, waits) = mpsc::channel::<()>();
    let held = tokio::task::spawn_blocking(move || {
        // The case hears that the thread of the pool is taken.
        let _ = runs.send(());
        // Until the gate opens, or until the case ends and drops its end.
        let _ = waits.recv();
    });
    if told.recv().is_err() {
        panic!("the closure that holds the blocking pool ended before it ran");
    }
    HeldPool { gate, held }
}

impl HeldPool {
    /// *The gate opens*: the case sends on the channel and awaits the closure.
    pub async fn open(self) {
        if self.gate.send(()).is_err() {
            panic!("the closure that holds the blocking pool is gone");
        }
        if let Err(error) = self.held.await {
            panic!("the closure that holds the blocking pool did not return: {error}");
        }
    }
}

// ---------------------------------------------------------------------------------------
// The log
// ---------------------------------------------------------------------------------------

/// One record of the `log` facade.
#[derive(Clone)]
struct Heard {
    level: log::Level,
    target: String,
    text: String,
    thread: ThreadId,
}

/// The one listener of the test target: it keeps the level, the text and the thread of
/// every record.
struct Listener {
    records: Mutex<Vec<Heard>>,
}

impl Listener {
    fn records(&self) -> Vec<Heard> {
        match self.records.lock() {
            Ok(records) => records.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        }
    }
}

impl log::Log for Listener {
    fn enabled(&self, _metadata: &log::Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &log::Record<'_>) {
        let heard = Heard {
            level: record.level(),
            target: record.target().to_owned(),
            text: record.args().to_string(),
            thread: std::thread::current().id(),
        };
        match self.records.lock() {
            Ok(mut records) => records.push(heard),
            Err(poisoned) => poisoned.into_inner().push(heard),
        }
    }

    fn flush(&self) {}
}

static LISTENER: Listener = Listener {
    records: Mutex::new(Vec::new()),
};
static INSTALL: Once = Once::new();

/// The target of the record with which a case finds out that the listener hears.
const PROBE_TARGET: &str = "apply_versions_probe";

/// Installs the listener, once, with the level `Trace`.
pub fn listen() {
    INSTALL.call_once(|| {
        if let Err(error) = log::set_logger(&LISTENER) {
            panic!("the test process has a logger already, and the cases need their own: {error}");
        }
        log::set_max_level(log::LevelFilter::Trace);
    });
}

/// *The records of a case*: those that were written on the thread of the case or whose
/// text holds `TMP`, each with its level and its text. Before it answers, the function
/// writes a record of its own and looks for it, so a listener that does not hear fails the
/// case; that record is not counted.
pub fn log_records(tmp: &Tmp) -> Vec<(log::Level, String)> {
    listen();
    let thread = std::thread::current().id();
    let mark = format!("the listener hears the case of {}", tmp.path());
    log::trace!(target: PROBE_TARGET, "{mark}");
    let records = LISTENER.records();
    assert!(
        records
            .iter()
            .any(|heard| heard.target == PROBE_TARGET && heard.text == mark),
        "the listener of the test target did not get the record of the case itself"
    );
    records
        .into_iter()
        .filter(|heard| heard.target != PROBE_TARGET)
        .filter(|heard| heard.thread == thread || heard.text.contains(tmp.path()))
        .map(|heard| (heard.level, heard.text))
        .collect()
}

// ---------------------------------------------------------------------------------------
// The scene of a case
// ---------------------------------------------------------------------------------------

/// What nearly every case has: `TMP`, the store over `DATA`, the clock at `T0`, `NONE` and
/// `DEV`.
pub struct Scene {
    /// `TMP`.
    pub tmp: Tmp,
    /// `FileStore::new(DATA)`.
    pub store: FileStore,
    /// The `ManualClock`, which starts at `T0`.
    pub manual: ManualClock,
    /// The same clock as the functions take it.
    pub clock: SharedClock,
    /// `NONE`.
    pub none: Names,
    /// `DEV`.
    pub dev: TargetSpace,
}

impl Scene {
    /// `S0`: nothing; `DATA` does not exist. The listener of the log is installed.
    pub fn new() -> Scene {
        listen();
        let tmp = Tmp::new();
        let store = tmp.store();
        let manual = ManualClock::new(t(0));
        let clock: SharedClock = Arc::new(manual.clone());
        let dev = tmp.dev();
        assert!(!tmp.data_exists(), "S0: DATA does not exist");
        Scene {
            tmp,
            store,
            manual,
            clock,
            none: Names::none(),
            dev,
        }
    }

    /// Sets the clock to `T+n`.
    pub fn at(&self, minutes: u32) {
        self.manual.set(t(minutes));
    }

    /// `REC` over the store of the scene.
    pub fn rec(&self) -> Rec<'_> {
        Rec::new(&self.store)
    }

    /// `REC` with failing methods over the store of the scene.
    pub fn rec_failing(&self, methods: &[&'static str]) -> Rec<'_> {
        Rec::failing(&self.store, methods)
    }

    /// `apply(caller, text, root, base)`.
    pub async fn apply(
        &self,
        caller: &Admitted,
        text: &str,
        root: Option<&str>,
        base: Option<u32>,
    ) -> Result<Applied, ApplyError> {
        self.apply_on(&self.store, caller, text, root, base).await
    }

    /// `apply(caller, text, root, base)` with another store.
    pub async fn apply_on<S: WorkflowStore>(
        &self,
        store: &S,
        caller: &Admitted,
        text: &str,
        root: Option<&str>,
        base: Option<u32>,
    ) -> Result<Applied, ApplyError> {
        apply_workflow(
            store,
            &self.none,
            &self.clock,
            caller,
            &self.dev,
            request(&dev(), text, root, base),
        )
        .await
    }

    /// `apply(caller, text, root, base)` with another space value and another provider.
    pub async fn apply_in(
        &self,
        space: &TargetSpace,
        names: &Names,
        caller: &Admitted,
        apply: WorkflowApplyRequest,
    ) -> Result<Applied, ApplyError> {
        apply_workflow(&self.store, names, &self.clock, caller, space, apply).await
    }

    /// `delete(caller, at)`.
    pub async fn delete(
        &self,
        caller: &Admitted,
        at: Timestamp,
    ) -> Result<WorkflowDeleteResponse, DeleteError> {
        self.delete_on(&self.store, caller, at).await
    }

    /// `delete(caller, at)` with another store.
    pub async fn delete_on<S: WorkflowStore>(
        &self,
        store: &S,
        caller: &Admitted,
        at: Timestamp,
    ) -> Result<WorkflowDeleteResponse, DeleteError> {
        delete_workflow(store, caller, &self.dev, delete_request(), at).await
    }

    /// `S1`: `S0`, then at `T0` `apply(alice, Y1, -, -)`: the version 1.
    pub async fn s1(&self) {
        self.at(0);
        let applied = ok(self.apply(&alice(), Y1, None, None).await, "S1");
        assert_outcome(&applied, ApplyOutcome::Created, 1, "S1");
    }

    /// `S2`: `S1`, then at `T+1` `apply(bob, Y2, -, -)`: the version 2.
    pub async fn s2(&self) {
        self.s1().await;
        self.at(1);
        let applied = ok(self.apply(&bob(), Y2, None, None).await, "S2");
        assert_outcome(&applied, ApplyOutcome::Replaced, 2, "S2");
    }

    /// `SD`: `S2`, then `delete(alice, T+4)`.
    pub async fn sd(&self) {
        self.s2().await;
        let deleted = ok(self.delete(&alice(), t(4)).await, "SD");
        assert_eq!(deleted.deleted.version, 2, "SD: the deleted version");
    }

    /// The action of case 29: at `T0`, `apply(alice, Y1, Some("/home/alice/portal"), -)`.
    pub async fn case_29(&self) -> Result<Applied, ApplyError> {
        self.at(0);
        self.apply(&alice(), Y1, Some("/home/alice/portal"), None)
            .await
    }

    /// The state after case 32: case 29, then at `T+2` and again at `T+3`
    /// `apply(bob, Y1, Some("/home/bob/portal"), -)`: the version 1 with the root of Bob.
    pub async fn after_32(&self) {
        ok(self.case_29().await, "the start, case 29");
        for minutes in [2, 3] {
            self.at(minutes);
            let applied = ok(
                self.apply(&bob(), Y1, Some("/home/bob/portal"), None).await,
                "the start, case 32",
            );
            assert_outcome(&applied, ApplyOutcome::Unchanged, 1, "the start, case 32");
        }
    }

    /// The action of case 34 on the state after case 32: at `T+3`,
    /// `apply(bob, Y2, -, Some(1))`.
    pub async fn case_34(&self) -> Result<Applied, ApplyError> {
        self.at(3);
        self.apply(&bob(), Y2, None, Some(1)).await
    }

    /// The start of case 75: `S2`, then `PW(true)`; then `DIR/accepted.json` is replaced
    /// by an empty file.
    pub async fn start_75(&self) {
        self.s2().await;
        self.pw(true).await;
        write_file(&self.tmp.in_dir("accepted.json"), b"");
    }

    /// The action of case 75: at `T+7`, `apply(alice, Y1, -, -)`.
    pub async fn case_75<S: WorkflowStore>(&self, store: &S) -> Result<Applied, ApplyError> {
        self.at(7);
        self.apply_on(store, &alice(), Y1, None, None).await
    }

    /// The start of case 79: `S1`; then `DIR/accepted.json` is replaced by `to_json` of its
    /// record with `version` = 4294967295, and `DIR/v1.yaml` is renamed to
    /// `DIR/v4294967295.yaml`. The record of the start is returned.
    pub async fn start_79(&self) -> AcceptedWorkflow {
        self.s1().await;
        let record = rec_apply(u32::MAX, h1(), t(0), "alice", None);
        write_file(&self.tmp.in_dir("accepted.json"), json_of(&record));
        let from = self.tmp.in_dir("v1.yaml");
        let to = self.tmp.in_dir("v4294967295.yaml");
        if let Err(error) = fs::rename(&from, &to) {
            panic!("cannot rename {from} to {to}: {error}");
        }
        record
    }

    /// `PL(flag)`: the file `DIR/paused.json`, written by the case with its folders. The
    /// bytes are returned.
    pub fn pl(&self, flag: bool) -> Vec<u8> {
        let bytes = json_of(&paused_doc(flag));
        write_file(&self.tmp.in_dir("paused.json"), &bytes);
        bytes
    }

    /// `LL`: the file `DIR/last-interval.json`, written by the case with its folders. The
    /// bytes are returned.
    pub fn ll(&self) -> Vec<u8> {
        let bytes = json_of(&last_doc());
        write_file(&self.tmp.in_dir("last-interval.json"), &bytes);
        bytes
    }

    /// `PW(flag)`: the document of `PL(flag)` written through the store, for a workflow
    /// that exists.
    pub async fn pw(&self, flag: bool) -> PausedState {
        let document = paused_doc(flag);
        ok(self.store.write_paused_state(&document).await, "PW");
        document
    }

    /// `LW`: the document of `LL` written through the store, for a workflow that exists.
    pub async fn lw(&self) -> LastInterval {
        let document = last_doc();
        ok(self.store.write_last_interval(&document).await, "LW");
        document
    }

    /// `store.accepted_record(&dev, &export)`.
    pub async fn record(&self) -> Option<AcceptedWorkflow> {
        ok(
            self.store.accepted_record(&dev(), &export()).await,
            "accepted_record",
        )
    }

    /// `store.paused_state(&dev, &export)`.
    pub async fn paused(&self) -> Option<PausedState> {
        ok(
            self.store.paused_state(&dev(), &export()).await,
            "paused_state",
        )
    }

    /// `store.last_interval(&dev, &export)`.
    pub async fn last(&self) -> Option<LastInterval> {
        ok(
            self.store.last_interval(&dev(), &export()).await,
            "last_interval",
        )
    }

    /// *The trail*: the records of `store.audit_trail(&dev, &export)`, whose `damaged` is
    /// empty.
    pub async fn trail(&self) -> Vec<AuditRecord> {
        let trail = ok(
            self.store.audit_trail(&dev(), &export()).await,
            "audit_trail",
        );
        assert!(
            trail.damaged.is_empty(),
            "the trail has damaged records: {:?}",
            trail.damaged
        );
        trail.records
    }

    /// No workflow `export` exists in `dev`.
    pub async fn assert_no_workflow(&self, what: &str) {
        assert_eq!(self.record().await, None, "{what}: no workflow exists");
    }

    /// *The records of the case* in the log.
    pub fn log(&self) -> Vec<(log::Level, String)> {
        log_records(&self.tmp)
    }

    /// The case has no log record.
    pub fn assert_no_log(&self, what: &str) {
        let records = self.log();
        assert!(
            records.is_empty(),
            "{what}: expected no log record, got {records:?}"
        );
    }
}
