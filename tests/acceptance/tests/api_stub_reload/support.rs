//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`. Those
//! of 154 and 156 are written again here, as the specification asks (section 10): no file of
//! another target is included.
//!
//! What a helper of this file never does (specification, F2 and F3): compare a message of the
//! model of the stub with a text. The texts of `pero_access` for a caller and a space (140)
//! and the one text of 154, W5 are held whole by the cases of those tasks, and here too.

use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

use pero_api::server::{Commands, Dispatch};
use pero_api::stub::{FolderSeed, Seed, SeedError, Stub};
use pero_contracts::api::{
    ApiError, Caller, CheckReport, Command, DaemonReloadRequest, ErrorCode, ReloadedFile,
    WorkflowCheckRequest, WorkflowDetail, WorkflowListRequest, WorkflowShowRequest, command_path,
    decode_request, decode_response, encode_error, route,
};
use pero_contracts::state::{AcceptedThrough, AcceptedWorkflow, Actor};
use pero_contracts::workflow::{SecretName, VarName};
use pero_contracts::{
    ContentHash, FormatVersion, ManualClock, SpaceName, StepId, Timestamp, WorkflowName,
};
use serde_json::{Map, Value, json};

// ---------------------------------------------------------------------------------------
// Values of the conventions
// ---------------------------------------------------------------------------------------

/// The users of the test cases, by user id.
pub const ALICE: u32 = 1001;
pub const BOB: u32 = 1002;
pub const CAROL: u32 = 1003;
pub const DAVE: u32 = 1004;
pub const ERIN: u32 = 1005;
/// A user id that no seed has.
pub const NOBODY: u32 = 1999;
/// The user id 0, which no seed has and which is not special for the stub.
pub const UID_ZERO: u32 = 0;

/// `S`, the folder of `team`. Every path of these tests is a text: no test looks for a folder.
pub const S: &str = "/srv/pero/spaces/team";
/// `P`, a source root of `team`.
pub const P: &str = "/srv/pero/spaces/team/portal";
/// `Q`, a source root of `team`. As texts, every path under `Q` is before `P`.
pub const Q: &str = "/srv/pero/spaces/team/billing";
/// `P2`, a source root of `team`. As texts, `P` is before every path under `P2`, and every
/// path under `P2` is before every path under `P/`.
pub const P2: &str = "/srv/pero/spaces/team/portal-eu";
/// `EU`, the folder of `team-eu`.
pub const EU: &str = "/srv/pero/spaces/team-eu";
/// `A`, the folder of `archive`.
pub const A: &str = "/srv/pero/spaces/archive";
/// `OLD`, a root outside every folder.
pub const OLD: &str = "/srv/pero/old/team/portal";

/// A timestamp of the test cases.
#[track_caller]
fn ts(text: &str) -> Timestamp {
    match text.parse() {
        Ok(timestamp) => timestamp,
        Err(error) => panic!("{text} is no timestamp: {error}"),
    }
}

/// `T0` of the test cases, as in the kind B cases.
pub fn t0() -> Timestamp {
    ts("2026-12-08T14:00:00.000Z")
}

/// `T1` of the test cases: the time at which every stub starts.
pub fn t1() -> Timestamp {
    ts("2026-12-20T09:00:00.000Z")
}

/// `T2` of the test cases.
pub fn t2() -> Timestamp {
    ts("2026-12-20T09:05:00.000Z")
}

pub fn space(name: &str) -> SpaceName {
    SpaceName::new(name).unwrap()
}

pub fn workflow(name: &str) -> WorkflowName {
    WorkflowName::new(name).unwrap()
}

pub fn step(name: &str) -> StepId {
    StepId::new(name).unwrap()
}

pub fn var(name: &str) -> VarName {
    VarName::new(name).unwrap()
}

/// The name of a secret. Every name in these tests is made up, and no test has a value.
pub fn secret(name: &str) -> SecretName {
    SecretName::new(name).unwrap()
}

/// A path as the test cases write it: `P/pero/x.yaml` is the text
/// `/srv/pero/spaces/team/portal/pero/x.yaml`, and `P` alone is the root itself. The first
/// name is one of `S`, `P`, `Q`, `P2`, `EU`, `A` and `OLD`; what follows it is kept as it is,
/// also an empty name.
#[track_caller]
pub fn path(written: &str) -> String {
    let (head, rest) = match written.split_once('/') {
        Some((head, rest)) => (head, Some(rest)),
        None => (written, None),
    };
    let base = match head {
        "S" => S,
        "P" => P,
        "Q" => Q,
        "P2" => P2,
        "EU" => EU,
        "A" => A,
        "OLD" => OLD,
        _ => panic!("{written} does not start with a path name of the test cases"),
    };
    match rest {
        Some(rest) => format!("{base}/{rest}"),
        None => base.to_owned(),
    }
}

/// The space of an expected entry, by its path as the test cases write it: `team`, unless the
/// path lies in `EU` (then `team-eu`) or in `A` (then `archive`).
pub fn space_of(written: &str) -> &'static str {
    match written.split('/').next() {
        Some("EU") => "team-eu",
        Some("A") => "archive",
        _ => "team",
    }
}

/// `root(path)` of the test cases: the path without its last two names.
#[track_caller]
pub fn root(full: &str) -> String {
    let mut names = full.rsplitn(3, '/');
    match (names.next(), names.next(), names.next()) {
        (Some(_), Some(_), Some(root)) => root.to_owned(),
        _ => panic!("{full} has no two names to take away"),
    }
}

/// `H(text)` of the test cases.
pub fn hash(text: &str) -> ContentHash {
    ContentHash::of(text.as_bytes())
}

/// `rec(space, workflow, version, text, at, by, file)` of the test cases, with the file as the
/// test cases write it.
pub fn rec(
    space_name: &str,
    name: &str,
    version: u32,
    text: &str,
    at: Timestamp,
    by: &str,
    file: &str,
) -> AcceptedWorkflow {
    let file = path(file);
    AcceptedWorkflow {
        format: FormatVersion::V1,
        space: space(space_name),
        workflow: workflow(name),
        version,
        hash: hash(text),
        accepted_at: at,
        accepted_by: Actor::User {
            name: by.to_owned(),
        },
        through: AcceptedThrough::Reload,
        source_root: Some(root(&file)),
        source_file: Some(file),
    }
}

/// `FU(path)` of the test cases: the one message of an unreadable path, with the full text of
/// the path. A text of these cases, seeded and read back; the stub has none of its own.
pub fn fu(full: &str) -> Vec<String> {
    vec![format!("cannot read {full}: permission denied")]
}

/// `FS(folder)` of the test cases: the two messages of a folder that cannot be read, in this
/// order, with the full text of the folder.
pub fn fs(folder: &str) -> Vec<String> {
    vec![
        format!("cannot list {folder}: no such file or directory"),
        format!("the sources of the space cannot be found under {folder}"),
    ]
}

// ---------------------------------------------------------------------------------------
// A stub and the calls of it
// ---------------------------------------------------------------------------------------

/// The status and the body of an answer.
pub type Answer = (u16, Vec<u8>);

/// The first characters of a text, for a failure message: a body can be long.
pub fn shorten(text: &str) -> String {
    const SHOWN: usize = 1200;
    match text.char_indices().nth(SHOWN) {
        Some((end, _)) => format!("{}… ({} bytes)", &text[..end], text.len()),
        None => text.to_owned(),
    }
}

/// An answer as a text, for a failure message.
pub fn show(answer: &Answer) -> String {
    format!(
        "{} {}",
        answer.0,
        shorten(&String::from_utf8_lossy(&answer.1))
    )
}

/// The value of a future that does not wait: one poll with a waker that does nothing. The
/// cases 1 to 82 wait for nothing (RL1), so a pending future is a failure and no test can
/// hang.
#[track_caller]
fn now<F: Future>(what: &str, future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    match future.as_mut().poll(&mut context) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("{what} was not complete at its first poll (RL1)"),
    }
}

/// `call(uid, name, body)` of the test cases on this stub: `Commands::dispatch` in the test
/// process, polled once. A body is the JSON text that is sent, and `""` is no body.
#[track_caller]
pub fn call_on(stub: &Stub, uid: u32, name: &str, body: &str) -> Answer {
    let info = match route("POST", &command_path(name)) {
        Ok(info) => info,
        Err(error) => panic!("{name} is no command of the table: {error}"),
    };
    let commands = Commands::new(stub.clone());
    now(
        &format!(
            "the call of {name} with the body {:?} by the user id {uid}",
            shorten(body)
        ),
        commands.dispatch(info, &Caller::Local { uid }, body.as_bytes()),
    )
}

/// The error of a seed, with its causes, joined by `: `.
pub fn chain(error: &dyn std::error::Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}

/// The body `{"space":…}`.
pub fn space_body(space_name: &str) -> String {
    json!({ "space": space_name }).to_string()
}

/// The body `{"space":…,"workflow":…}` of `workflow_show` and `workflow_pause`.
pub fn named_body(space_name: &str, name: &str) -> String {
    json!({ "space": space_name, "workflow": name }).to_string()
}

/// The body of `workflow_check`, written with `serde_json`, so that the text of a file is
/// escaped.
pub fn check_body(space_name: &str, yaml: &str, source_root: &str) -> String {
    let mut body = Map::new();
    body.insert("space".to_owned(), Value::from(space_name));
    body.insert("yaml".to_owned(), Value::from(yaml));
    body.insert("source_root".to_owned(), Value::from(source_root));
    Value::Object(body).to_string()
}

/// A clock that stands at `T1`.
pub fn clock() -> ManualClock {
    ManualClock::new(t1())
}

/// `Stub::new(seed, clock)` with a clock of its own, for a seed that a case expects to be
/// refused or accepted without calling the stub.
pub fn new_stub(seed: Seed) -> Result<Stub, SeedError> {
    Stub::new(seed, Arc::new(clock()))
}

/// `start(seed)` of the test cases.
pub struct Started {
    /// The clock of the stub; the test moves it.
    pub clock: ManualClock,
    pub stub: Stub,
}

/// `start(seed)` of the test cases: a clock at `T1` and a stub of this seed, which must be
/// accepted.
#[track_caller]
pub fn start(seed: Seed) -> Started {
    let clock = clock();
    let stub = match Stub::new(seed, Arc::new(clock.clone())) {
        Ok(stub) => stub,
        Err(error) => panic!("the seed is refused: {}", chain(&error)),
    };
    Started { clock, stub }
}

impl Started {
    /// `call(uid, name, body)` of the test cases.
    #[track_caller]
    pub fn call(&self, uid: u32, name: &str, body: &str) -> Answer {
        call_on(&self.stub, uid, name, body)
    }

    /// `at(T)` of the test cases: `clock.set(T)`.
    pub fn at(&self, time: Timestamp) {
        self.clock.set(time);
    }

    /// `reload(user)` and `reload(user, space)` of the test cases.
    #[track_caller]
    pub fn reload(&self, uid: u32, space_name: Option<&str>) -> Answer {
        match space_name {
            Some(name) => self.call(uid, "daemon_reload", &space_body(name)),
            None => self.call(uid, "daemon_reload", "{}"),
        }
    }

    /// `show(user, space, workflow)` of the test cases.
    #[track_caller]
    pub fn show(&self, uid: u32, space_name: &str, name: &str) -> Answer {
        self.call(uid, "workflow_show", &named_body(space_name, name))
    }

    /// `list(user, space)` of the test cases.
    #[track_caller]
    pub fn list(&self, uid: u32, space_name: &str) -> Answer {
        self.call(uid, "workflow_list", &space_body(space_name))
    }

    /// `check(user, space, yaml, root)` of the test cases.
    #[track_caller]
    pub fn check(&self, uid: u32, space_name: &str, yaml: &str, source_root: &str) -> Answer {
        self.call(
            uid,
            "workflow_check",
            &check_body(space_name, yaml, source_root),
        )
    }

    /// `stub.set_folder(space, folder)`, which must return `Ok(())`.
    #[track_caller]
    pub fn set_folder(&self, space_name: &str, folder: FolderSeed) {
        if let Err(error) = self.stub.set_folder(&space(space_name), folder) {
            panic!(
                "set_folder for the space {space_name} is refused: {}",
                chain(&error)
            );
        }
    }

    /// The state of the stub now.
    pub fn snapshot(&self) -> Seed {
        self.stub.snapshot()
    }

    /// `accepted_workflow(space, workflow)` of the snapshot.
    pub fn accepted(&self, space_name: &str, name: &str) -> Option<AcceptedWorkflow> {
        self.snapshot()
            .accepted_workflow(&space(space_name), &workflow(name))
            .cloned()
    }

    /// `workflow_yaml(space, workflow)` of the snapshot.
    pub fn yaml(&self, space_name: &str, name: &str) -> Option<String> {
        self.snapshot()
            .workflow_yaml(&space(space_name), &workflow(name))
            .map(str::to_owned)
    }

    /// `folder_seed(space)` of the snapshot.
    pub fn folder(&self, space_name: &str) -> Option<FolderSeed> {
        self.snapshot().folder_seed(&space(space_name)).cloned()
    }

    /// “As before” and “Unchanged” of the test cases: the snapshot equals the one that the
    /// case took before the call.
    #[track_caller]
    pub fn assert_state(&self, what: &str, expected: &Seed) {
        let found = self.snapshot();
        assert!(
            &found == expected,
            "{what}: the state of the stub is not the expected one:\n  the state is {found:?}\n  expected     {expected:?}"
        );
    }
}

// ---------------------------------------------------------------------------------------
// Expected answers that a contract fixes whole
// ---------------------------------------------------------------------------------------

/// `err(code, message)` of the test cases.
pub fn err(code: ErrorCode, message: impl Into<String>) -> Answer {
    encode_error(&ApiError::new(code, message))
}

/// `no_user(uid)` of the test cases: the text of `pero_access` (140), which the cases of 140
/// and of 154 hold whole.
pub fn no_user(uid: u32) -> Answer {
    err(
        ErrorCode::Unauthenticated,
        format!("no user has the user id {uid}"),
    )
}

/// `no_space(s)` of the test cases: the text of `pero_access`.
pub fn no_space(space_name: &str) -> Answer {
    err(
        ErrorCode::NotFound,
        format!("no space {space_name} is visible to the caller"),
    )
}

/// `low(command, s, level)` of the test cases: the text of `pero_access`.
pub fn low(command: &str, space_name: &str, level: &str) -> Answer {
    err(
        ErrorCode::Forbidden,
        format!(
            "{command} needs the level member in the space {space_name}, and the caller has the level {level}"
        ),
    )
}

/// `no_workflow(w, s)` of the test cases, which 154, W5 fixes for `workflow_show`.
pub fn no_workflow(name: &str, space_name: &str) -> Answer {
    err(
        ErrorCode::NotFound,
        format!("the workflow {name} has no accepted version in the space {space_name}"),
    )
}

/// What `decode_request::<DaemonReloadRequest>` answers for a body that it refuses, in the
/// test. A body that reads is a failure: the case means the body to be refused. The error has
/// the code `bad_request`, so the status is 400.
#[track_caller]
pub fn refused_request(body: &str) -> Answer {
    let error = match decode_request::<DaemonReloadRequest>(body.as_bytes()) {
        Ok(request) => panic!(
            "the body {body:?} reads as the request {request:?}, and the case needs one that is refused"
        ),
        Err(error) => error,
    };
    assert_eq!(
        error.code,
        ErrorCode::BadRequest,
        "the refusal of the body {body:?}"
    );
    let answer = encode_error(&error);
    assert_eq!(answer.0, 400, "the refusal of the body {body:?}");
    answer
}

/// The answer is exactly this pair: the status and the bytes.
#[track_caller]
pub fn assert_is(what: &str, got: &Answer, expected: &Answer) {
    assert!(
        got == expected,
        "{what}:\n  the answer is {}\n  expected      {}",
        show(got),
        show(expected)
    );
}

/// The body of an answer with the status 200, read as JSON.
#[track_caller]
pub fn ok_json(what: &str, got: &Answer) -> Value {
    assert_eq!(got.0, 200, "{what}: the answer is {}", show(got));
    match serde_json::from_slice(&got.1) {
        Ok(value) => value,
        Err(error) => panic!("{what}: the body is no JSON: {error}: {}", show(got)),
    }
}

/// “→ 200 `J`” of the test cases: the status 200, and the body, read as JSON, equals the value.
#[track_caller]
pub fn assert_json(what: &str, got: &Answer, expected: &Value) {
    let found = ok_json(what, got);
    assert!(
        found == *expected,
        "{what}:\n  the answer is {}\n  expected      200 {expected}",
        show(got)
    );
}

/// “→ no files” of the test cases: → 200 `{"files":[]}`.
#[track_caller]
pub fn assert_no_files(what: &str, got: &Answer) {
    assert_json(what, got, &json!({ "files": [] }));
}

/// The answer of a command with the status 200, read with `decode_response::<C>`.
#[track_caller]
fn decoded<C: Command>(what: &str, got: &Answer) -> C::Response {
    assert_eq!(got.0, 200, "{what}: the answer is {}", show(got));
    match decode_response::<C>(got.0, &got.1) {
        Ok(answer) => answer,
        Err(error) => panic!(
            "{what}: the answer is no answer of {}: {error}: {}",
            C::NAME,
            show(got)
        ),
    }
}

/// The entries of an answer of `daemon_reload`: the status is 200, and
/// `decode_response::<DaemonReloadRequest>` reads the body.
#[track_caller]
pub fn files_of(what: &str, got: &Answer) -> Vec<ReloadedFile> {
    decoded::<DaemonReloadRequest>(what, got).files
}

/// The report of an answer of `workflow_check`: the status is 200, and
/// `decode_response::<WorkflowCheckRequest>` reads the body.
#[track_caller]
pub fn report_of(what: &str, got: &Answer) -> CheckReport {
    decoded::<WorkflowCheckRequest>(what, got)
}

/// The answer of `workflow_show`: the status is 200, and
/// `decode_response::<WorkflowShowRequest>` reads the body.
#[track_caller]
pub fn detail_of(what: &str, got: &Answer) -> WorkflowDetail {
    decoded::<WorkflowShowRequest>(what, got)
}

/// The names of the workflows of an answer of `workflow_list`, in its order.
#[track_caller]
pub fn listed(what: &str, got: &Answer) -> Vec<String> {
    decoded::<WorkflowListRequest>(what, got)
        .workflows
        .iter()
        .map(|summary| summary.workflow.to_string())
        .collect()
}

// ---------------------------------------------------------------------------------------
// Messages of the model: the form, and what a message names (F3)
// ---------------------------------------------------------------------------------------

/// `form(m)` of the test cases: the message is not empty, its first character is not an
/// upper-case letter, it does not end with a full stop and it holds no line break.
pub fn form(message: &str) -> bool {
    let starts_low = message
        .chars()
        .next()
        .is_some_and(|first| !first.is_uppercase());
    starts_low && !message.ends_with('.') && !message.contains(['\n', '\r'])
}

/// `form(m, v)` of the test cases: `form(m)`, and the message contains the text `v`.
pub fn form_naming(message: &str, value: &str) -> bool {
    form(message) && message.contains(value)
}
