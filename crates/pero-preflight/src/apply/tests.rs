//! The unit cases 104 to 109 of `test-cases.md`, and the log records of the three calls
//! that fail after they changed something (LG2).

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};
use std::thread::ThreadId;

use pero_access::{Admitted, Identity, Scope};
use pero_config::{SecretProvider, SecretValue, SecretsError};
use pero_contracts::api::{
    AcceptedVersion, AccessLevel, ApiError, ApplyOutcome, ErrorCode, ManagedBy,
    WorkflowApplyRequest, WorkflowApplyResponse, WorkflowDeleteRequest,
};
use pero_contracts::state::{
    AcceptedThrough, AcceptedWorkflow, Actor, LastInterval, PausedState, ReadError, StateFile,
    WriteError,
};
use pero_contracts::workflow::SecretName;
use pero_contracts::{
    ContentHash, FormatVersion, ManualClock, SharedClock, SpaceName, Timestamp, WorkflowName,
};
use pero_state::{
    Acceptance, AcceptedCopy, AuditTrail, ChangeWorkflowError, NewVersion, ReadWorkflowError,
    Removal, StorageError, WorkflowStore, WriteWorkflowError,
};

use super::{
    Applied, ApplyError, DeleteError, TargetSpace, apply_workflow, delete_workflow, refusal_text,
};
use crate::check_file;

const Y1: &str = "format: 1\nname: export\nsteps:\n  - id: a\n    timeout: 1m\n    run: echo one\n";
const NOVAR: &str = "format: 1\nname: export\nvars: [MISSING]\nsteps:\n  - id: a\n    timeout: 1m\n    run: echo one\n";

fn space(name: &str) -> SpaceName {
    name.parse().expect("a space name")
}

fn dev() -> SpaceName {
    space("dev")
}

fn export() -> WorkflowName {
    "export".parse().expect("a workflow name")
}

fn t0() -> Timestamp {
    "2026-12-25T03:00:00.000Z".parse().expect("a timestamp")
}

fn clock() -> SharedClock {
    Arc::new(ManualClock::new(t0()))
}

/// The space `dev` with one apps root: an empty folder of the test, which the check of a
/// step without a working directory looks for.
fn target_at(apps: &tempfile::TempDir) -> TargetSpace {
    let root = apps.path().to_str().expect("a UTF-8 path").to_owned();
    TargetSpace {
        apps_roots: vec![root],
        ..target()
    }
}

/// The space `dev` without an apps root, for the calls that check no file.
fn target() -> TargetSpace {
    TargetSpace {
        name: dev(),
        managed_by: ManagedBy::Api,
        vars: BTreeMap::new(),
        pools: BTreeMap::new(),
        apps_roots: Vec::new(),
        path: "/usr/bin:/bin".to_owned(),
        notify_failed: Vec::new(),
        notify_recovered: Vec::new(),
    }
}

fn caller(level: Option<AccessLevel>) -> Admitted {
    let mut levels = BTreeMap::new();
    // A level in another space never admits to `dev`.
    levels.insert(space("team"), AccessLevel::Administrator);
    if let Some(level) = level {
        levels.insert(dev(), level);
    }
    Admitted {
        identity: Identity::new("alice", Vec::<String>::new()),
        scope: Scope::new(levels),
    }
}

fn member() -> Admitted {
    caller(Some(AccessLevel::Member))
}

fn record(version: u32) -> AcceptedWorkflow {
    AcceptedWorkflow {
        format: FormatVersion::V1,
        space: dev(),
        workflow: export(),
        version,
        hash: ContentHash::of(Y1.as_bytes()),
        accepted_at: t0(),
        accepted_by: Actor::User {
            name: "bob".to_owned(),
        },
        through: AcceptedThrough::Apply,
        source_root: None,
        source_file: None,
    }
}

fn apply_request(base_version: Option<u32>) -> WorkflowApplyRequest {
    WorkflowApplyRequest {
        space: dev(),
        yaml: Y1.to_owned(),
        source_root: None,
        base_version,
    }
}

fn delete_request() -> WorkflowDeleteRequest {
    WorkflowDeleteRequest {
        space: dev(),
        workflow: export(),
    }
}

fn remove_error(path: &str) -> StorageError {
    StorageError::Remove {
        path: path.to_owned(),
        source: std::io::Error::other("no"),
    }
}

fn invalid() -> ReadError {
    match AcceptedWorkflow::from_json(b"") {
        Err(error @ ReadError::Invalid { .. }) => error,
        other => panic!("an empty record is not valid, got {other:?}"),
    }
}

fn unsupported() -> ReadError {
    let json = String::from_utf8(record(1).to_json().expect("a record")).expect("text");
    assert!(json.contains("\"format\": 1"), "{json}");
    let newer = json.replace("\"format\": 1", "\"format\": 2");
    match AcceptedWorkflow::from_json(newer.as_bytes()) {
        Err(error @ ReadError::Unsupported { .. }) => error,
        other => panic!("a record of a newer format is not read, got {other:?}"),
    }
}

/// What the two removals of the double do.
#[derive(Clone, Copy)]
enum Removals {
    Succeed,
    Fail,
    /// A call fails the test.
    Forbidden,
}

/// A store whose answers the test fixes. It notes the name of every call.
struct Double {
    calls: RefCell<Vec<&'static str>>,
    news: RefCell<Vec<(NewVersion, Option<u32>)>>,
    accept: RefCell<Option<Result<Acceptance, ChangeWorkflowError>>>,
    removal: RefCell<Option<Result<Removal, ChangeWorkflowError>>>,
    removals: Removals,
}

impl Double {
    fn new(removals: Removals) -> Double {
        Double {
            calls: RefCell::new(Vec::new()),
            news: RefCell::new(Vec::new()),
            accept: RefCell::new(None),
            removal: RefCell::new(None),
            removals,
        }
    }

    fn accepting(self, answer: Result<Acceptance, ChangeWorkflowError>) -> Double {
        *self.accept.borrow_mut() = Some(answer);
        self
    }

    fn removing(self, answer: Result<Removal, ChangeWorkflowError>) -> Double {
        *self.removal.borrow_mut() = Some(answer);
        self
    }

    fn calls(&self) -> Vec<&'static str> {
        self.calls.borrow().clone()
    }

    fn remove(&self, name: &'static str) -> Result<(), StorageError> {
        self.calls.borrow_mut().push(name);
        match self.removals {
            Removals::Succeed => Ok(()),
            Removals::Fail => Err(remove_error(&format!("/x/{name}"))),
            Removals::Forbidden => panic!("{name} was called"),
        }
    }
}

impl WorkflowStore for Double {
    async fn accept_workflow(
        &self,
        new: &NewVersion,
        base_version: Option<u32>,
    ) -> Result<Acceptance, ChangeWorkflowError> {
        self.calls.borrow_mut().push("accept_workflow");
        self.news.borrow_mut().push((new.clone(), base_version));
        match self.accept.borrow_mut().take() {
            Some(answer) => answer,
            None => panic!("accept_workflow has no answer"),
        }
    }

    async fn remove_workflow(
        &self,
        _space: &SpaceName,
        _workflow: &WorkflowName,
        _at: Timestamp,
        _by: &Actor,
    ) -> Result<Removal, ChangeWorkflowError> {
        self.calls.borrow_mut().push("remove_workflow");
        match self.removal.borrow_mut().take() {
            Some(answer) => answer,
            None => panic!("remove_workflow has no answer"),
        }
    }

    async fn accepted_record(
        &self,
        _space: &SpaceName,
        _workflow: &WorkflowName,
    ) -> Result<Option<AcceptedWorkflow>, ReadWorkflowError> {
        self.calls.borrow_mut().push("accepted_record");
        Ok(None)
    }

    async fn accepted_workflow(
        &self,
        _space: &SpaceName,
        _workflow: &WorkflowName,
    ) -> Result<Option<AcceptedCopy>, ReadWorkflowError> {
        panic!("accepted_workflow was called")
    }

    async fn workflow_names(&self, _space: &SpaceName) -> Result<Vec<WorkflowName>, StorageError> {
        panic!("workflow_names was called")
    }

    async fn paused_state(
        &self,
        _space: &SpaceName,
        _workflow: &WorkflowName,
    ) -> Result<Option<PausedState>, ReadWorkflowError> {
        panic!("paused_state was called")
    }

    async fn write_paused_state(&self, _state: &PausedState) -> Result<(), WriteWorkflowError> {
        panic!("write_paused_state was called")
    }

    async fn remove_paused_state(
        &self,
        _space: &SpaceName,
        _workflow: &WorkflowName,
    ) -> Result<(), StorageError> {
        self.remove("remove_paused_state")
    }

    async fn last_interval(
        &self,
        _space: &SpaceName,
        _workflow: &WorkflowName,
    ) -> Result<Option<LastInterval>, ReadWorkflowError> {
        panic!("last_interval was called")
    }

    async fn write_last_interval(&self, _last: &LastInterval) -> Result<(), WriteWorkflowError> {
        panic!("write_last_interval was called")
    }

    async fn remove_last_interval(
        &self,
        _space: &SpaceName,
        _workflow: &WorkflowName,
    ) -> Result<(), StorageError> {
        self.remove("remove_last_interval")
    }

    async fn audit_trail(
        &self,
        _space: &SpaceName,
        _workflow: &WorkflowName,
    ) -> Result<AuditTrail, StorageError> {
        panic!("audit_trail was called")
    }
}

/// A provider without secrets; `fetch` fails the test.
struct NoSecrets;

impl SecretProvider for NoSecrets {
    async fn names(&self, _space: &SpaceName) -> Result<BTreeSet<SecretName>, SecretsError> {
        Ok(BTreeSet::new())
    }

    async fn fetch(
        &self,
        _space: &SpaceName,
        _names: &[SecretName],
    ) -> Result<BTreeMap<SecretName, SecretValue>, SecretsError> {
        panic!("fetch was called")
    }
}

/// The one listener of the `log` facade in the unit tests of this crate. It keeps every
/// record with its thread; a test reads the records of its own thread, on which the two
/// functions run all their code but the check.
struct Listener {
    heard: Mutex<Vec<(ThreadId, log::Level, String)>>,
}

static LISTENER: Listener = Listener {
    heard: Mutex::new(Vec::new()),
};

impl log::Log for Listener {
    fn enabled(&self, _metadata: &log::Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &log::Record<'_>) {
        let mut heard = self.heard.lock().unwrap_or_else(|error| error.into_inner());
        heard.push((
            std::thread::current().id(),
            record.level(),
            record.args().to_string(),
        ));
    }

    fn flush(&self) {}
}

/// Installs the listener. Call it before the action of a test that reads the records.
fn listen() {
    // The second and every later call finds the listener installed.
    let _ = log::set_logger(&LISTENER);
    log::set_max_level(log::LevelFilter::Trace);
}

/// The records that were written on the thread of the test.
fn heard() -> Vec<(log::Level, String)> {
    let me = std::thread::current().id();
    let heard = LISTENER
        .heard
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    heard
        .iter()
        .filter(|(thread, _, _)| *thread == me)
        .map(|(_, level, text)| (*level, text.clone()))
        .collect()
}

async fn apply_with(
    store: &Double,
    admitted: &Admitted,
    base_version: Option<u32>,
) -> Result<Applied, ApplyError> {
    let apps = tempfile::tempdir().expect("a temporary folder");
    apply_workflow(
        store,
        &NoSecrets,
        &clock(),
        admitted,
        &target_at(&apps),
        apply_request(base_version),
    )
    .await
}

async fn apply(store: &Double, admitted: &Admitted) -> Result<Applied, ApplyError> {
    apply_with(store, admitted, None).await
}

fn created() -> Result<Acceptance, ChangeWorkflowError> {
    Ok(Acceptance {
        previous: None,
        accepted: record(1),
        damaged: None,
    })
}

/// Case 104, for an apply.
#[tokio::test(flavor = "local")]
async fn case_104_an_apply_needs_the_level_member_in_the_space_of_the_request() {
    for level in [None, Some(AccessLevel::Reader)] {
        let store = Double::new(Removals::Forbidden);
        let error = apply(&store, &caller(level))
            .await
            .expect_err("not admitted");
        match &error {
            ApplyError::NotAdmitted { command, space } => {
                assert_eq!(*command, "workflow_apply");
                assert_eq!(*space, dev());
            }
            other => panic!("{level:?}: {other:?}"),
        }
        assert_eq!(error.code(), ErrorCode::Internal);
        assert!(store.calls().is_empty(), "{level:?}");
    }
    for level in [AccessLevel::Member, AccessLevel::Administrator] {
        let store = Double::new(Removals::Succeed).accepting(created());
        let applied = apply(&store, &caller(Some(level))).await.expect("admitted");
        assert_eq!(applied.response.outcome, ApplyOutcome::Created);
        assert_eq!(
            store.calls(),
            [
                "accepted_record",
                "remove_paused_state",
                "remove_last_interval",
                "accept_workflow"
            ]
        );
    }
}

/// Case 104, for a delete.
#[tokio::test(flavor = "local")]
async fn case_104_a_delete_needs_the_level_member_in_the_space_of_the_request() {
    for level in [None, Some(AccessLevel::Reader)] {
        let store = Double::new(Removals::Forbidden);
        let error = delete_workflow(&store, &caller(level), &target(), delete_request(), t0())
            .await
            .expect_err("not admitted");
        match &error {
            DeleteError::NotAdmitted { command, space } => {
                assert_eq!(*command, "workflow_delete");
                assert_eq!(*space, dev());
            }
            other => panic!("{level:?}: {other:?}"),
        }
        assert!(!error.removed());
        assert!(store.calls().is_empty(), "{level:?}");
    }
    for level in [AccessLevel::Member, AccessLevel::Administrator] {
        let store = Double::new(Removals::Succeed).removing(Ok(Removal::Removed(record(2))));
        let response = delete_workflow(
            &store,
            &caller(Some(level)),
            &target(),
            delete_request(),
            t0(),
        )
        .await
        .expect("admitted");
        assert_eq!(response.deleted, AcceptedVersion::new(&record(2)));
        assert_eq!(
            store.calls(),
            [
                "remove_workflow",
                "remove_paused_state",
                "remove_last_interval"
            ]
        );
    }
}

/// The seven variants of `ChangeWorkflowError`, each with whether it is the conflict.
fn store_errors() -> Vec<(ChangeWorkflowError, bool)> {
    vec![
        (
            ChangeWorkflowError::Conflict {
                space: dev(),
                workflow: export(),
                base: 1,
                found: Some(2),
            },
            true,
        ),
        (
            ChangeWorkflowError::VersionOverflow {
                space: dev(),
                workflow: export(),
            },
            false,
        ),
        (
            ChangeWorkflowError::AuditFull {
                space: dev(),
                workflow: export(),
            },
            false,
        ),
        (
            ChangeWorkflowError::Encode {
                space: dev(),
                workflow: export(),
                source: WriteError::WrongFormat {
                    kind: "accepted workflow",
                    found: 2,
                    expected: 1,
                },
            },
            false,
        ),
        (
            ChangeWorkflowError::Document {
                path: "/d/accepted.json".to_owned(),
                source: invalid(),
            },
            false,
        ),
        (
            ChangeWorkflowError::Misplaced {
                path: "/d/accepted.json".to_owned(),
                kind: "accepted workflow",
            },
            false,
        ),
        (
            ChangeWorkflowError::Storage(StorageError::Read {
                path: "/d/x".to_owned(),
                source: std::io::Error::other("no"),
            }),
            false,
        ),
    ]
}

/// Case 105.
#[test]
fn case_105_of_the_errors_of_the_store_only_the_conflict_of_an_apply_is_a_conflict() {
    for (error, conflict) in store_errors() {
        let text = error.to_string();
        let apply = ApplyError::Store(error);
        let expected = if conflict {
            ErrorCode::Conflict
        } else {
            ErrorCode::Internal
        };
        assert_eq!(apply.code(), expected, "{text}");
        assert_eq!(apply.to_string(), text);
        assert_eq!(ApiError::from(apply), ApiError::new(expected, text));
    }
    for (error, _) in store_errors() {
        let text = error.to_string();
        let delete = DeleteError::Store(error);
        assert_eq!(delete.code(), ErrorCode::Internal, "{text}");
        assert!(!delete.removed(), "{text}");
        assert_eq!(delete.to_string(), text);
    }
}

/// Case 106.
#[test]
fn case_106_refused_writes_the_message_of_the_refusal() {
    let names = BTreeSet::new();
    let apps = tempfile::tempdir().expect("a temporary folder");
    let space = target_at(&apps);
    let environment = space.environment(Ok(&names), None);

    let one = check_file(NOVAR.as_bytes(), &environment).report;
    assert_eq!(one.findings.len(), 1);
    let mut three = one.clone();
    three.findings.push(one.findings[0].clone());
    three.findings.push(one.findings[0].clone());
    for report in [one, three] {
        let refusal = report.refusal().expect("a refusal");
        assert!(
            refusal.message.starts_with(&format!(
                "the workflow file fails the preflight check, finding 1 of {}: ",
                report.findings.len()
            )),
            "{}",
            refusal.message
        );
        assert_eq!(refusal_text(&report), refusal.message);
        let error = ApplyError::Refused { report };
        assert_eq!(error.to_string(), refusal.message);
        assert_eq!(error.code(), ErrorCode::Invalid);
        assert_eq!(ApiError::from(error), refusal);
    }

    let none = check_file(Y1.as_bytes(), &environment).report;
    assert!(none.findings.is_empty());
    let error = ApplyError::Refused { report: none };
    assert_eq!(
        error.to_string(),
        "the workflow file fails the preflight check"
    );
    assert_eq!(error.code(), ErrorCode::Invalid);
}

/// Case 107.
#[tokio::test(flavor = "local")]
async fn case_107_an_acceptance_over_a_damaged_file_is_passed_on_and_logged() {
    listen();
    let store = Double::new(Removals::Succeed).accepting(Ok(Acceptance {
        previous: Some(record(1)),
        accepted: record(2),
        damaged: Some("/d/accepted.json".to_owned()),
    }));
    let applied = apply(&store, &member()).await.expect("accepted");

    assert_eq!(applied.damaged.as_deref(), Some("/d/accepted.json"));
    assert_eq!(
        applied.response,
        WorkflowApplyResponse::new(
            dev(),
            export(),
            Some(AcceptedVersion::new(&record(1))),
            AcceptedVersion::new(&record(2)),
        )
    );
    assert_eq!(applied.response.outcome, ApplyOutcome::Replaced);
    assert_eq!(applied.definition.name, export());
    assert_eq!(
        heard(),
        [(
            log::Level::Warn,
            "the workflow export of the space dev was accepted as the version 2 over a damaged file: /d/accepted.json"
                .to_owned()
        )]
    );

    // What the store was given: ST2.
    let news = store.news.borrow();
    assert_eq!(
        *news,
        [(
            NewVersion {
                space: dev(),
                workflow: export(),
                yaml: Y1.to_owned(),
                accepted_at: t0(),
                accepted_by: Actor::User {
                    name: "alice".to_owned()
                },
                through: AcceptedThrough::Apply,
                source_root: None,
                source_file: None,
            },
            None
        )]
    );
}

/// Case 108.
#[tokio::test(flavor = "local")]
async fn case_108_a_delete_that_finds_nothing_makes_no_removal() {
    let store = Double::new(Removals::Forbidden).removing(Ok(Removal::Absent));
    let error = delete_workflow(&store, &member(), &target(), delete_request(), t0())
        .await
        .expect_err("not found");
    match &error {
        DeleteError::NotFound { space, workflow } => {
            assert_eq!(*space, dev());
            assert_eq!(*workflow, export());
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(error.code(), ErrorCode::NotFound);
    assert!(!error.removed());
    assert_eq!(store.calls(), ["remove_workflow"]);
}

/// Case 109.
#[tokio::test(flavor = "local")]
async fn case_109_only_a_record_that_is_not_valid_is_a_damaged_record() {
    let store = Double::new(Removals::Forbidden).accepting(Err(ChangeWorkflowError::Document {
        path: "/d/accepted.json".to_owned(),
        source: invalid(),
    }));
    let error = apply_with(&store, &member(), Some(1))
        .await
        .expect_err("damaged");
    match &error {
        ApplyError::DamagedRecord {
            workflow,
            path,
            source,
        } => {
            assert_eq!(*workflow, export());
            assert_eq!(path, "/d/accepted.json");
            assert!(matches!(source, ReadError::Invalid { .. }));
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(error.code(), ErrorCode::Internal);
    assert_eq!(store.calls(), ["accept_workflow"]);

    let store = Double::new(Removals::Forbidden).accepting(Err(ChangeWorkflowError::Document {
        path: "/d/accepted.json".to_owned(),
        source: unsupported(),
    }));
    let error = apply_with(&store, &member(), Some(1))
        .await
        .expect_err("not usable");
    match &error {
        ApplyError::Store(ChangeWorkflowError::Document { path, source }) => {
            assert_eq!(path, "/d/accepted.json");
            assert!(matches!(source, ReadError::Unsupported { .. }));
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(error.code(), ErrorCode::Internal);
    assert_eq!(
        error.to_string(),
        "the file /d/accepted.json cannot be used"
    );
}

/// LG2 for the calls that fail after they changed something, which no frozen case holds: a
/// delete that answers `Damaged`, a delete that answers `Leftover` and an apply that answers
/// `Leftover` write no log record.
#[tokio::test(flavor = "local")]
async fn a_call_that_fails_after_it_changed_something_writes_no_log_record() {
    listen();

    let store = Double::new(Removals::Succeed).removing(Ok(Removal::RemovedDamaged {
        path: "/d/accepted.json".to_owned(),
        version: 3,
    }));
    let error = delete_workflow(&store, &member(), &target(), delete_request(), t0())
        .await
        .expect_err("damaged");
    assert!(
        matches!(&error, DeleteError::Damaged { path, version: 3, .. } if path == "/d/accepted.json"),
        "{error:?}"
    );
    assert!(error.removed());

    let store = Double::new(Removals::Fail).removing(Ok(Removal::Removed(record(1))));
    let error = delete_workflow(&store, &member(), &target(), delete_request(), t0())
        .await
        .expect_err("a leftover");
    match &error {
        DeleteError::Leftover { source, .. } => assert!(
            matches!(&**source, StorageError::Remove { path, .. } if path == "/x/remove_paused_state"),
            "{source:?}"
        ),
        other => panic!("{other:?}"),
    }
    assert!(error.removed());
    assert_eq!(
        store.calls(),
        [
            "remove_workflow",
            "remove_paused_state",
            "remove_last_interval"
        ]
    );

    let store = Double::new(Removals::Fail);
    let error = apply(&store, &member()).await.expect_err("a leftover");
    assert!(matches!(error, ApplyError::Leftover { .. }), "{error:?}");
    assert_eq!(store.calls(), ["accepted_record", "remove_paused_state"]);

    assert_eq!(heard(), []);
}
