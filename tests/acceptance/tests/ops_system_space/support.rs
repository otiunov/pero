//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.
//!
//! Test targets share no code, so nothing here comes from the helpers of another target.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use pero_config::{Config, Environment, Pool, SecretsError};
use pero_contracts::api::{CheckFinding, CheckLayer, CheckReport};
use pero_contracts::state::{AcceptedWorkflow, Actor, StepKey};
use pero_contracts::workflow::{Hook, PoolName, SecretName, VarName};
use pero_contracts::{Duration, SpaceName, StepId, Timestamp, WorkflowName};
use pero_ops::{EnsureError, Ensured, Kept, STEP_VAR_PREFIX, ensure_built_in};
use pero_preflight::{CheckEnvironment, FileReport, check_file};
use pero_state::{AcceptedCopy, ChangeWorkflowError, FileStore, ReadWorkflowError, WorkflowStore};
use tempfile::TempDir;

// ---------------------------------------------------------------------------------------------
// Texts of the test cases
// ---------------------------------------------------------------------------------------------

/// `TEXT` of the test cases.
pub const TEXT: &str = pero_ops::PRUNE_WORKFLOW_YAML;

/// `HASH`: the hash of section 4 of the specification.
pub const HASH: &str = "sha256:70e25fee272aee32f2864ebc97d36d94af0360d4a2f32479bbc5f30e68ebc6ba";

/// `EXPECTED`: the text of section 4 of the specification, copied from
/// `tasks/231-ops-system-space/prune.yaml`.
pub const EXPECTED: &str = r#"# The built-in cleanup workflow of Pero.
#
# The daemon writes this definition when the system space has no workflow named
# prune, and never replaces a version that is there. To change the schedule,
# apply your own version with pero apply. The two variables are set by the daemon.
format: 1
name: prune
description: Deletes old runs and logs
vars: [PERO_EXE, PRUNE_DATA_ROOT]
schedule:
  cron: "30 4 * * *"
concurrency:
  max_runs: 1
  on_overlap: skip
steps:
  - id: prune
    run: exec "$PERO_VAR_PERO_EXE" prune --step
    timeout: 3h
    safe_to_restart: true
"#;

/// The command of the one step of the definition.
pub const COMMAND: &str = r#"exec "$PERO_VAR_PERO_EXE" prune --step"#;

/// `VARS_TEXT`: a main file whose `[vars]` hold keys that the system space takes and keys
/// that it does not take. The two values with a `/` belong to keys that are not taken.
pub const VARS_TEXT: &str = r#"[vars]
BUCKET = "backups"
MY_PRUNE_X = "m"
PERO_EXE = "/bin/false"
PRUNES = "kept"
PRUNE_DATA_ROOT = "/"
PRUNE_EXTRA = "x"
PRUNE_KEEP_RUNS = "1d"
REGION = "eu"
"#;

/// `NOTIFY_TEXT`: a main file with default notification commands with and without secrets.
pub const NOTIFY_TEXT: &str = r#"[[notify.failed]]
run = "tell chat"
timeout = "1m"
secrets = ["CHAT_TOKEN"]

[[notify.failed]]
run = "tell mail"
timeout = "1m"

[[notify.recovered]]
run = "tell chat"
timeout = "1m"
secrets = ["CHAT_TOKEN", "CHAT_ROOM"]
"#;

/// `RULES`: the three retention rules, as variables of the daemon.
pub const RULES: [(&str, &str); 3] = [
    ("PERO_DAEMON_KEEP_LOGS", "30d"),
    ("PERO_DAEMON_KEEP_RUNS", "90d"),
    ("PERO_DAEMON_MAX_SIZE_MB", "100"),
];

/// The `path` of `ENV`: nothing is there.
pub const NO_PATH: &str = "/nonexistent-231";

/// The message of layer 2 for the secret of `CHAT` in the space `system`.
pub const NO_CHAT_TOKEN: &str = "the secret CHAT_TOKEN is not defined in the space system";

/// The message of `EnsureError::Refused` for `SYS` and `PRUNE`.
pub const REFUSED_MESSAGE: &str = "the built-in definition of the workflow prune of the space \
                                   system did not pass the preflight check and was not written";

// ---------------------------------------------------------------------------------------------
// Names and values
// ---------------------------------------------------------------------------------------------

/// A space name of a test.
pub fn space(name: &str) -> SpaceName {
    match SpaceName::new(name) {
        Ok(name) => name,
        Err(error) => panic!("the test names a space that cannot exist: {error}"),
    }
}

/// `SYS`: the space `system`.
pub fn sys() -> SpaceName {
    space("system")
}

/// `OPS`: the space `ops`.
pub fn ops() -> SpaceName {
    space("ops")
}

/// A workflow name of a test.
pub fn workflow(name: &str) -> WorkflowName {
    match WorkflowName::new(name) {
        Ok(name) => name,
        Err(error) => panic!("the test names a workflow that cannot exist: {error}"),
    }
}

/// `PRUNE`: the workflow `prune`.
pub fn prune() -> WorkflowName {
    workflow("prune")
}

/// A variable name of a test.
pub fn var(name: &str) -> VarName {
    match VarName::new(name) {
        Ok(name) => name,
        Err(error) => panic!("the test names a variable that cannot exist: {error}"),
    }
}

/// A secret name of a test.
pub fn secret(name: &str) -> SecretName {
    match SecretName::new(name) {
        Ok(name) => name,
        Err(error) => panic!("the test names a secret that cannot exist: {error}"),
    }
}

/// The key of the one step of the definition.
pub fn prune_step() -> StepKey {
    match StepId::new("prune") {
        Ok(id) => StepKey::Step(id),
        Err(error) => panic!("\"prune\" is no step id: {error}"),
    }
}

/// The timestamp that the text names.
pub fn ts(text: &str) -> Timestamp {
    match text.parse::<Timestamp>() {
        Ok(timestamp) => timestamp,
        Err(error) => panic!("{text:?} is not a timestamp: {error}"),
    }
}

/// `T1`.
pub fn t1() -> Timestamp {
    ts("2026-12-25T03:00:00.000Z")
}

/// `T2`.
pub fn t2() -> Timestamp {
    ts("2026-12-26T03:00:00.000Z")
}

/// A user of a test.
pub fn alice() -> Actor {
    Actor::User {
        name: "alice".to_owned(),
    }
}

/// A command of a default notification with the `timeout` 1 minute.
pub fn hook(run: &str, workdir: Option<&str>, secrets: &[&str]) -> Hook {
    Hook {
        workdir: workdir.map(str::to_owned),
        run: run.to_owned(),
        timeout: Some(Duration::from_secs(60)),
        secrets: secrets.iter().map(|name| secret(name)).collect(),
    }
}

/// `TELL`: a command that names no secret.
pub fn tell() -> Hook {
    hook("tell failed", None, &[])
}

/// `CHAT`: a command that names the secret `CHAT_TOKEN`.
pub fn chat() -> Hook {
    hook("tell chat", None, &["CHAT_TOKEN"])
}

/// `PREFIXED(pairs)`: the pairs with `pero_ops::STEP_VAR_PREFIX` in front of every key.
pub fn prefixed(pairs: &[(String, String)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(key, value)| (format!("{STEP_VAR_PREFIX}{key}"), value.clone()))
        .collect()
}

/// Pairs of texts, for a comparison with the `pairs` of `system_vars`.
pub fn pairs_of(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Files
// ---------------------------------------------------------------------------------------------

/// Creates a folder with the folders above it.
pub fn make_folder(path: &str) {
    if let Err(error) = fs::create_dir_all(path) {
        panic!("cannot create the folder {path:?}: {error}");
    }
}

/// Writes a file with these bytes.
pub fn write_file(path: &str, bytes: impl AsRef<[u8]>) {
    if let Err(error) = fs::write(path, bytes) {
        panic!("cannot write the file {path:?}: {error}");
    }
}

/// Writes a file with these bytes and the mode `0o755`.
pub fn write_program(path: &str, bytes: impl AsRef<[u8]>) {
    write_file(path, bytes);
    if let Err(error) = fs::set_permissions(path, fs::Permissions::from_mode(0o755)) {
        panic!("cannot set the mode of {path:?}: {error}");
    }
}

/// The bytes of a file.
pub fn read_file(path: &str) -> Vec<u8> {
    match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => panic!("cannot read the file {path:?}: {error}"),
    }
}

/// Whether anything is at the path. No link is followed.
pub fn exists(path: &str) -> bool {
    fs::symlink_metadata(path).is_ok()
}

/// The JSON document of a file, as a value.
pub fn read_json(path: &str) -> serde_json::Value {
    match serde_json::from_slice(&read_file(path)) {
        Ok(value) => value,
        Err(error) => panic!("the file {path:?} is no JSON document: {error}"),
    }
}

/// Sets one member of the JSON object in a file and writes the file again.
pub fn set_member(path: &str, member: &str, value: serde_json::Value) {
    let mut document = read_json(path);
    let Some(object) = document.as_object_mut() else {
        panic!("the file {path:?} holds no JSON object");
    };
    assert!(
        object.contains_key(member),
        "the document in {path:?} has no member {member}"
    );
    object.insert(member.to_owned(), value);
    match serde_json::to_vec_pretty(&document) {
        Ok(bytes) => write_file(path, bytes),
        Err(error) => panic!("the document of {path:?} cannot be written: {error}"),
    }
}

/// A path as text.
pub fn text_of(path: &Path) -> String {
    match path.to_str() {
        Some(text) => text.to_owned(),
        None => panic!("the path {} is not UTF-8", path.display()),
    }
}

// ---------------------------------------------------------------------------------------------
// The temporary folder
// ---------------------------------------------------------------------------------------------

/// What `pero_acceptance::tree` gives: every entry below a folder by its name, with the bytes
/// of a file and `None` for anything else.
pub type Tree = BTreeMap<String, Option<Vec<u8>>>;

/// `TMP` of the test cases, with `ROOT`, the empty folder `TMP/data`, in it. The folder is
/// removed when the value is dropped.
pub struct Tmp {
    path: String,
    _guard: TempDir,
}

impl Tmp {
    /// A new temporary folder. Its path is resolved once, because the temporary folder of
    /// macOS is reached through a link and the tests compare paths as text.
    pub fn new() -> Tmp {
        let guard = match tempfile::tempdir() {
            Ok(guard) => guard,
            Err(error) => panic!("cannot create a temporary folder: {error}"),
        };
        let path = match guard.path().canonicalize() {
            Ok(path) => text_of(&path),
            Err(error) => panic!(
                "cannot resolve the temporary folder {}: {error}",
                guard.path().display()
            ),
        };
        let tmp = Tmp {
            path,
            _guard: guard,
        };
        make_folder(&tmp.root());
        tmp
    }

    /// `TMP/<rest>`.
    pub fn at(&self, rest: &str) -> String {
        format!("{}/{rest}", self.path)
    }

    /// `ROOT`: `TMP/data`.
    pub fn root(&self) -> String {
        self.at("data")
    }

    /// `DIR`: `ROOT/workflows/system/prune`.
    pub fn dir(&self) -> String {
        self.dir_of("system", "prune")
    }

    /// The folder of a workflow of a space below `ROOT`.
    pub fn dir_of(&self, space: &str, workflow: &str) -> String {
        format!("{}/workflows/{space}/{workflow}", self.root())
    }

    /// `STORE`: `pero_state::FileStore::new(ROOT)`.
    pub fn store(&self) -> FileStore {
        match FileStore::new(self.root()) {
            Ok(store) => store,
            Err(error) => panic!("the data root of the test is refused: {error:?}"),
        }
    }

    /// `TREE`: `pero_acceptance::tree(ROOT)`.
    pub fn tree(&self) -> Tree {
        pero_acceptance::tree(Path::new(&self.root()))
    }

    /// `APPS`: the folder `TMP/apps`, which this call creates.
    pub fn apps(&self) -> String {
        let apps = self.at("apps");
        make_folder(&apps);
        apps
    }

    /// `BIN`: the folder `TMP/bin`, which this call creates with the one file `tell` in it.
    /// Nothing ever starts that file.
    pub fn bin(&self) -> String {
        let bin = self.at("bin");
        make_folder(&bin);
        write_program(&format!("{bin}/tell"), "#!/bin/sh\n");
        bin
    }
}

/// “Nothing is written”: `TREE` is what it was before the call.
#[track_caller]
pub fn assert_unchanged(tmp: &Tmp, before: &Tree) {
    let after = tmp.tree();
    let names: BTreeSet<&String> = before.keys().chain(after.keys()).collect();
    let changed: Vec<&String> = names
        .into_iter()
        .filter(|name| before.get(*name) != after.get(*name))
        .collect();
    assert!(
        changed.is_empty(),
        "these entries below the data root were changed: {changed:?}"
    );
}

/// “`TREE` has no entry”: not a file and not a folder is below `ROOT`.
#[track_caller]
pub fn assert_empty(tmp: &Tmp) {
    let tree = tmp.tree();
    assert!(
        tree.is_empty(),
        "the data root holds these entries: {:?}",
        tree.keys().collect::<Vec<_>>()
    );
}

// ---------------------------------------------------------------------------------------------
// The checks: the last argument of `ensure_built_in`
// ---------------------------------------------------------------------------------------------

/// A report with these layers, these findings and no command.
pub fn report_of(layers: &[CheckLayer], findings: &[CheckFinding]) -> CheckReport {
    CheckReport {
        layers: layers.to_vec(),
        findings: findings.to_vec(),
        commands: Vec::new(),
    }
}

/// `PASS`: fails the test when the bytes that it is given are not the bytes of `text`,
/// counts its calls, and returns a report with the layers `file` and `environment`, no
/// finding and no command.
pub fn pass<'a>(text: &'a str, calls: &'a Cell<u32>) -> impl FnOnce(&[u8]) -> CheckReport + 'a {
    move |bytes: &[u8]| {
        assert_eq!(
            bytes,
            text.as_bytes(),
            "the check was given other bytes than the text of the call"
        );
        calls.set(calls.get() + 1);
        report_of(&[CheckLayer::File, CheckLayer::Environment], &[])
    }
}

/// `NEVER`: fails the test when it is called.
pub fn never(_bytes: &[u8]) -> CheckReport {
    panic!("the check was called, and the case expects that it is not");
}

/// `REPORT(layers, findings)`: counts its calls and returns a report with these layers, these
/// findings and no command.
pub fn report<'a>(
    layers: &'a [CheckLayer],
    findings: &'a [CheckFinding],
    calls: &'a Cell<u32>,
) -> impl FnOnce(&[u8]) -> CheckReport + 'a {
    move |_bytes: &[u8]| {
        calls.set(calls.get() + 1);
        report_of(layers, findings)
    }
}

/// `REAL(env)`: `pero_preflight::check_file(bytes, &env).report`.
pub fn real(env: &Env) -> impl FnOnce(&[u8]) -> CheckReport + '_ {
    move |bytes: &[u8]| check_file(bytes, &env.get()).report
}

// ---------------------------------------------------------------------------------------------
// The environment of the real check
// ---------------------------------------------------------------------------------------------

/// The values that a `CheckEnvironment` borrows from, owned by the test.
#[derive(Debug)]
pub struct Env {
    pub space: SpaceName,
    pub vars: BTreeMap<VarName, String>,
    pub pools: BTreeMap<PoolName, Pool>,
    pub secrets: Result<BTreeSet<SecretName>, SecretsError>,
    pub apps_roots: Vec<String>,
    pub path: String,
    pub notify_failed: Vec<Hook>,
    pub notify_recovered: Vec<Hook>,
}

impl Env {
    /// The `CheckEnvironment` of these values, filled by hand, with no source root.
    pub fn get(&self) -> CheckEnvironment<'_> {
        CheckEnvironment {
            space: &self.space,
            vars: &self.vars,
            pools: &self.pools,
            secrets: self.secrets.as_ref(),
            apps_roots: &self.apps_roots,
            path: &self.path,
            notify_failed: &self.notify_failed,
            notify_recovered: &self.notify_recovered,
            source_root: None,
        }
    }

    /// `pero_preflight::check_file(bytes, &env)`.
    pub fn check(&self, bytes: &[u8]) -> FileReport {
        check_file(bytes, &self.get())
    }
}

/// `ENV(vars, apps)`: the space `SYS`; `vars` with the value `x` for each name; no pool;
/// `secrets` equal to `Ok` of an empty set; `apps_roots` equal to `[apps]`; the `path`
/// `/nonexistent-231`; no default notification; no source root.
pub fn env(vars: &[&str], apps: &str) -> Env {
    Env {
        space: sys(),
        vars: vars
            .iter()
            .map(|name| (var(name), "x".to_owned()))
            .collect(),
        pools: BTreeMap::new(),
        secrets: Ok(BTreeSet::new()),
        apps_roots: vec![apps.to_owned()],
        path: NO_PATH.to_owned(),
        notify_failed: Vec::new(),
        notify_recovered: Vec::new(),
    }
}

/// The two variables that the definition names.
pub const BOTH: [&str; 2] = ["PERO_EXE", "PRUNE_DATA_ROOT"];

/// `ENVN(failed, recovered, path)`: `ENV([PERO_EXE, PRUNE_DATA_ROOT], APPS)` with these two
/// lists as `notify_failed` and `notify_recovered` and this `path`.
pub fn envn(apps: &str, failed: &[Hook], recovered: &[Hook], path: &str) -> Env {
    Env {
        notify_failed: failed.to_vec(),
        notify_recovered: recovered.to_vec(),
        path: path.to_owned(),
        ..env(&BOTH, apps)
    }
}

/// The layers of a report of both layers.
pub const FILE_AND_ENVIRONMENT: [CheckLayer; 2] = [CheckLayer::File, CheckLayer::Environment];

// ---------------------------------------------------------------------------------------------
// The configuration
// ---------------------------------------------------------------------------------------------

/// The pairs of `CFG`: the three roots below `TMP`, and `more`.
fn daemon_pairs(tmp: &Tmp, more: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut pairs = vec![
        ("PERO_DAEMON_SPACES_ROOT".to_owned(), tmp.at("spaces")),
        ("PERO_DAEMON_APPS_ROOT".to_owned(), tmp.at("apps")),
        ("PERO_DAEMON_DATA_ROOT".to_owned(), tmp.root()),
    ];
    pairs.extend(pairs_of(more));
    pairs
}

/// `CFG(more)`: `Config::load(None, &Environment::new(pairs))`.
pub fn cfg(tmp: &Tmp, more: &[(&str, &str)]) -> Config {
    match Config::load(None, &Environment::new(daemon_pairs(tmp, more))) {
        Ok(config) => config,
        Err(error) => panic!("the configuration of the test is refused: {error:?}"),
    }
}

/// `MAIN(text, more)`: the same with the main file `TMP/pero.toml`, which holds `text`.
pub fn main_cfg(tmp: &Tmp, text: &str, more: &[(&str, &str)]) -> Config {
    let file = tmp.at("pero.toml");
    write_file(&file, text);
    match Config::load(
        Some(Path::new(&file)),
        &Environment::new(daemon_pairs(tmp, more)),
    ) {
        Ok(config) => config,
        Err(error) => panic!("the main file of the test is refused: {error:?}"),
    }
}

// ---------------------------------------------------------------------------------------------
// The call and its answers
// ---------------------------------------------------------------------------------------------

/// `ensure_built_in(&store, &SYS, &PRUNE, text, now, check)`.
pub async fn ensure<C>(
    store: &FileStore,
    text: &str,
    now: Timestamp,
    check: C,
) -> Result<Ensured, EnsureError>
where
    C: FnOnce(&[u8]) -> CheckReport,
{
    ensure_built_in(store, &sys(), &prune(), text, now, check).await
}

/// The members of an answer that must be `Ok(Ensured::Created { .. })`.
#[track_caller]
pub fn created(answer: Result<Ensured, EnsureError>) -> (AcceptedWorkflow, Option<String>) {
    match answer {
        Ok(Ensured::Created { accepted, damaged }) => (accepted, damaged),
        other => panic!("expected Ok(Created), got {other:?}"),
    }
}

/// The members of an answer that must be `Ok(Ensured::Kept { .. })`.
#[track_caller]
pub fn kept(answer: Result<Ensured, EnsureError>) -> (AcceptedWorkflow, Kept) {
    match answer {
        Ok(Ensured::Kept { accepted, what }) => (accepted, what),
        other => panic!("expected Ok(Kept), got {other:?}"),
    }
}

/// The source of an answer that must be `Err(EnsureError::Unreadable { .. })` with these two
/// names. The source is taken out of its box.
#[track_caller]
pub fn unreadable(
    answer: Result<Ensured, EnsureError>,
    in_space: &SpaceName,
    of_workflow: &WorkflowName,
) -> ReadWorkflowError {
    match answer {
        Err(EnsureError::Unreadable {
            space,
            workflow,
            source,
        }) => {
            assert_eq!(&space, in_space, "the space of the error");
            assert_eq!(&workflow, of_workflow, "the workflow of the error");
            let source: Box<ReadWorkflowError> = source;
            *source
        }
        other => panic!("expected Err(Unreadable), got {other:?}"),
    }
}

/// The source of an answer that must be `Err(EnsureError::NotAccepted { .. })` with these
/// two names. The source is taken out of its box.
#[track_caller]
pub fn not_accepted(
    answer: Result<Ensured, EnsureError>,
    in_space: &SpaceName,
    of_workflow: &WorkflowName,
) -> ChangeWorkflowError {
    match answer {
        Err(EnsureError::NotAccepted {
            space,
            workflow,
            source,
        }) => {
            assert_eq!(&space, in_space, "the space of the error");
            assert_eq!(&workflow, of_workflow, "the workflow of the error");
            let source: Box<ChangeWorkflowError> = source;
            *source
        }
        other => panic!("expected Err(NotAccepted), got {other:?}"),
    }
}

/// The report of an answer that must be `Err(EnsureError::Refused { .. })` with these two
/// names.
#[track_caller]
pub fn refused(
    answer: Result<Ensured, EnsureError>,
    in_space: &SpaceName,
    of_workflow: &WorkflowName,
) -> CheckReport {
    match answer {
        Err(EnsureError::Refused {
            space,
            workflow,
            report,
        }) => {
            assert_eq!(&space, in_space, "the space of the error");
            assert_eq!(&workflow, of_workflow, "the workflow of the error");
            report
        }
        other => panic!("expected Err(Refused), got {other:?}"),
    }
}

/// `accepted_workflow` of the store, which must succeed.
pub async fn copy_of(
    store: &FileStore,
    space: &SpaceName,
    workflow: &WorkflowName,
) -> Option<AcceptedCopy> {
    match store.accepted_workflow(space, workflow).await {
        Ok(copy) => copy,
        Err(error) => panic!("the store cannot read the workflow {workflow} of {space}: {error:?}"),
    }
}

/// `NEW` of the test cases: the store and the record after
/// `ensure_built_in(&STORE, &SYS, &PRUNE, TEXT, T1, PASS)` on a `ROOT` that holds nothing.
pub async fn new_state(tmp: &Tmp) -> (FileStore, AcceptedWorkflow) {
    assert_empty(tmp);
    let store = tmp.store();
    let calls = Cell::new(0);
    let (accepted, damaged) = created(ensure(&store, TEXT, t1(), pass(TEXT, &calls)).await);
    assert_eq!(damaged, None, "NEW: damaged");
    assert_eq!(calls.get(), 1, "NEW: the calls of the check");
    assert_eq!(accepted.version, 1, "NEW: the version");
    (store, accepted)
}
