//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.
//!
//! What a helper of this file never does: compare a message of the stub with a text. A message
//! of an error of the stub is `On::msg`, the message that the same server gives to the same
//! request.

use std::collections::BTreeMap;
use std::error::Error;
use std::io::{self, Write};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use pero_acceptance::{HttpAnswer, Sandbox, Served, http_request, t0, within};
use pero_api::cli::{CliError, VERSION};
use pero_api::client::Client;
use pero_api::server::{Commands, Dispatch, Limits, SocketAccess};
use pero_api::stub::{Seed, Stub};
use pero_contracts::api::{
    AccessLevel, ApiError, Caller, Command, CommandInfo, DaemonReloadRequest, ErrorBody, ErrorCode,
    ManagedBy, ResponseError, command_path, decode_response, encode_error,
};
use pero_contracts::state::{AcceptedThrough, AcceptedWorkflow, Actor};
use pero_contracts::workflow::{SecretName, VarName};
use pero_contracts::{ContentHash, FormatVersion, ManualClock, SpaceName, WorkflowName};
use pero_platform::current_uid;
use serde_json::Value;

// ---------------------------------------------------------------------------------------
// Values of the conventions
// ---------------------------------------------------------------------------------------

/// `S`, the folder of `team`. Every path of these tests is a text: no test looks for a folder.
pub const S: &str = "/srv/pero/spaces/team";
/// `A`, the folder of `archive`.
pub const A: &str = "/srv/pero/spaces/archive";

/// `E1`: the text of 155 that names `report-eu` and nothing of a space.
pub const E1: &str = "format: 1\nname: report-eu\nsteps:\n  - id: report\n    run: uv run report.py --region eu\n    timeout: 5m\n";

/// `HELLO`: the text of 020.
pub const HELLO: &str = "format: 1\nname: hello\nsteps:\n  - id: hello\n    run: echo hello > hello.txt\n    timeout: 1m\n";

/// The version that `OTHER` names.
pub const OTHER_VERSION: &str = "9.9.9-other";

/// `OTHER`: a body that names a version and does not read as a `DaemonStatus`.
pub const OTHER: &str = r#"{"version":"9.9.9-other","steps":{"limit":8,"running":0,"waiting":0},"spaces":[],"added_later":true}"#;

/// `BAD`: a body that does not read as the answer of `daemon_reload`.
pub const BAD: &str = r#"{"files":[],"added_later":true}"#;

/// `NONE`: the answer of a reload without entries.
pub const NONE: &str = r#"{"files":[]}"#;

/// `ONE`: a status with the one space `team`, folder-managed, in which the caller is a member.
pub const ONE: &str = r#"{"version":"0.9.0-test","steps":{"limit":8,"running":0,"waiting":0},"spaces":[{"space":"team","level":"member","managed_by":"folder","timezone":"UTC","schedules_on":true,"pools":{}}]}"#;

/// The line of a reload that changed nothing in the spaces that it reloaded (5.7).
pub const NOTHING_CHANGED: &str =
    "nothing changed: every workflow file of the reloaded spaces is accepted as it is\n";

/// The line of a reload without a space that reloaded no space (5.7).
pub const NO_SPACE_OF_THE_CALLER: &str =
    "no space was reloaded: you are a member of no space that is managed through its folder\n";

/// `SAME`: a status that names the version of this pero.
pub fn same() -> String {
    let version = serde_json::to_string(VERSION).unwrap();
    format!(r#"{{"version":{version},"steps":{{"limit":8,"running":0,"waiting":0}},"spaces":[]}}"#)
}

/// `TAIL`: what the line of an `OtherVersion` has behind the failure of the request.
pub fn tail() -> String {
    format!(
        ": the daemon has the version {OTHER_VERSION} and this pero has the version {VERSION}, so the daemon has to be restarted"
    )
}

/// The text of the `decode_response` error of the command `C` for this status and this body,
/// and the text of its `serde_json` cause. The body must be one that does not read.
#[track_caller]
pub fn unread<C: Command>(status: u16, body: &[u8]) -> (String, String) {
    match decode_response::<C>(status, body) {
        Err(error) => {
            let cause = match &error {
                ResponseError::Malformed { source, .. } => source.to_string(),
                ResponseError::Api(api) => panic!(
                    "the body {:?} with the status {status} reads as an error of {}: {api}",
                    String::from_utf8_lossy(body),
                    C::NAME
                ),
            };
            (error.to_string(), cause)
        }
        Ok(_) => panic!(
            "the body {:?} reads as the answer of {}, and the case needs one that does not",
            String::from_utf8_lossy(body),
            C::NAME
        ),
    }
}

/// `M`: the text of `decode_response::<DaemonReloadRequest>(200, BAD).unwrap_err()`.
#[track_caller]
pub fn m() -> String {
    unread::<DaemonReloadRequest>(200, BAD.as_bytes()).0
}

/// The answer of the command `C` that this body holds. “A case whose body is meant to read
/// asserts first that `decode_response::<C>(200, body)` is `Ok`.”
#[track_caller]
pub fn reads<C: Command>(body: &str) -> C::Response {
    match decode_response::<C>(200, body.as_bytes()) {
        Ok(answer) => answer,
        Err(error) => panic!(
            "the body {body:?} of the case does not read as the answer of {}: {error}",
            C::NAME
        ),
    }
}

pub fn space(name: &str) -> SpaceName {
    SpaceName::new(name).unwrap()
}

pub fn workflow(name: &str) -> WorkflowName {
    WorkflowName::new(name).unwrap()
}

pub fn var(name: &str) -> VarName {
    VarName::new(name).unwrap()
}

/// The name of a secret. Every name in these tests is made up, and no test has a value.
pub fn secret(name: &str) -> SecretName {
    SecretName::new(name).unwrap()
}

/// `root(file)` of the test cases: the path without its last two names.
#[track_caller]
pub fn root(file: &str) -> String {
    let mut names = file.rsplitn(3, '/');
    match (names.next(), names.next(), names.next()) {
        (Some(_), Some(_), Some(root)) => root.to_owned(),
        _ => panic!("{file} has no two names to take away"),
    }
}

/// `rec(space, workflow, version, text, file)` of the test cases.
pub fn rec(space_name: &str, name: &str, version: u32, text: &str, file: &str) -> AcceptedWorkflow {
    AcceptedWorkflow {
        format: FormatVersion::V1,
        space: space(space_name),
        workflow: workflow(name),
        version,
        hash: ContentHash::of(text.as_bytes()),
        accepted_at: t0(),
        accepted_by: Actor::User {
            name: "tester".to_owned(),
        },
        through: AcceptedThrough::Reload,
        source_root: Some(root(file)),
        source_file: Some(file.to_owned()),
    }
}

/// `ME`: a seed with the user of the test itself, whatever its user id is, under the name
/// `tester`.
pub fn me_seed() -> Seed {
    Seed::new().user(current_uid(), "tester")
}

/// `TEAM`: `ME`, and the space `team`, folder-managed, in which `tester` is a member.
pub fn team_seed() -> Seed {
    let team = space("team");
    me_seed()
        .space(&team, ManagedBy::Folder)
        .grant(&team, "tester", AccessLevel::Member)
}

/// A text of the test cases from its lines: every line ends with a line feed, the last one
/// too.
pub fn lines(lines: &[&str]) -> String {
    lines.iter().map(|line| format!("{line}\n")).collect()
}

/// Whether the character is unsafe (specification, 5.4): a control character, one of the two
/// separators U+2028 and U+2029, or a character that reorders text.
pub fn is_unsafe(character: char) -> bool {
    matches!(
        character,
        '\u{0}'..='\u{1f}'
            | '\u{7f}'..='\u{9f}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2066}'..='\u{2069}'
    )
}

/// “No unsafe character but the line feeds that end its lines”: the text has exactly
/// `line_count` line feeds, the last character is one of them, and no other character of it
/// is unsafe.
#[track_caller]
pub fn assert_safe_lines(text: &str, line_count: usize) {
    let unsafe_ones: Vec<char> = text
        .chars()
        .filter(|&character| character != '\n' && is_unsafe(character))
        .collect();
    assert!(
        unsafe_ones.is_empty(),
        "the text {text:?} holds the unsafe characters {unsafe_ones:?}"
    );
    assert_eq!(text.matches('\n').count(), line_count, "{text:?}");
    assert!(text.ends_with('\n'), "{text:?}");
}

/// `L(e)`: the text of the error followed, for every source in turn, by `: ` and its text.
pub fn chain(error: &dyn Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}

// ---------------------------------------------------------------------------------------
// Arguments
// ---------------------------------------------------------------------------------------

/// The wrapper of the test cases: the grammar that the binary puts behind `pero <command>`.
#[derive(Debug, clap::Parser)]
#[command(name = "pero", no_binary_name = true)]
struct Line<A: clap::Args> {
    #[command(flatten)]
    args: A,
}

/// `parse::<A>(args)` of the test cases.
pub fn parse<A: clap::Args>(args: &[&str]) -> Result<A, clap::Error> {
    <Line<A> as clap::Parser>::try_parse_from(args).map(|line| line.args)
}

/// `parse::<A>(args)` for arguments that a case means to be accepted.
#[track_caller]
pub fn parsed<A: clap::Args>(args: &[&str]) -> A {
    match parse::<A>(args) {
        Ok(parsed) => parsed,
        Err(error) => panic!("the arguments {args:?} are not accepted: {error}"),
    }
}

/// “Refused” of the test cases: an `Err` whose `exit_code()` is 2 and whose `use_stderr()` is
/// true.
#[track_caller]
pub fn assert_refused<A: clap::Args + std::fmt::Debug>(args: &[&str]) {
    match parse::<A>(args) {
        Ok(parsed) => panic!("the arguments {args:?} are accepted as {parsed:?}"),
        Err(error) => {
            assert_eq!(error.exit_code(), 2, "{args:?}: {error}");
            assert!(error.use_stderr(), "{args:?}: {error}");
        }
    }
}

// ---------------------------------------------------------------------------------------
// A command in the test process
// ---------------------------------------------------------------------------------------

/// The writer of a command: it keeps the bytes and counts the calls of `write`.
#[derive(Default)]
struct Out {
    bytes: Vec<u8>,
    writes: usize,
}

impl Write for Out {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.writes += 1;
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// What `call` gives: the result of the command, the bytes it wrote as a text, and the number
/// of writes.
pub struct Called {
    pub result: Result<(), CliError>,
    pub text: String,
    pub writes: usize,
}

impl Called {
    /// The text is exactly this, written with one write, or with none when it is empty.
    #[track_caller]
    pub fn assert_text(&self, expected: &str) {
        assert_eq!(self.text, expected, "the result is {:?}", self.result);
        assert_eq!(
            self.writes,
            usize::from(!expected.is_empty()),
            "a command writes its output with one write, and nothing with none (G2)"
        );
    }

    /// “→ `Ok`, text `X`”: also one write, or none when `X` is empty.
    #[track_caller]
    pub fn assert_ok(&self, expected: &str) {
        if let Err(error) = &self.result {
            panic!(
                "the command failed: {}: {error:?}; it wrote {:?}",
                chain(error),
                self.text
            );
        }
        self.assert_text(expected);
    }

    /// “→ `Err(e)`”: the error.
    #[track_caller]
    pub fn error(&self) -> &CliError {
        match &self.result {
            Err(error) => error,
            Ok(()) => panic!("the command returned Ok; it wrote {:?}", self.text),
        }
    }

    /// “→ `Err(e)`, nothing written”: an empty text and no write. Returns the error.
    #[track_caller]
    pub fn assert_failed_silently(&self) -> &CliError {
        let error = self.error();
        assert_eq!(self.text, "", "a failed command wrote: {error:?}");
        assert_eq!(self.writes, 0, "a failed command called write: {error:?}");
        error
    }

    /// “→ `Err(CliError::Rejected { rejected, entries })`” with these two counts, and `L` of
    /// it.
    #[track_caller]
    pub fn assert_rejected(&self, rejected: usize, entries: usize) {
        let error = self.error();
        assert!(
            matches!(
                error,
                CliError::Rejected { rejected: r, entries: n } if *r == rejected && *n == entries
            ),
            "{error:?}"
        );
        assert_eq!(
            chain(error),
            format!("the reload has rejected entries: {rejected} of {entries}")
        );
    }

    /// `L(e)` of the error.
    #[track_caller]
    pub fn line(&self) -> String {
        chain(self.error())
    }
}

/// `call(f, args)` of the test cases with this client: runs `f(args, client, &mut out)` inside
/// `within` of the harness, on the runtime of the test.
pub async fn call<A, F>(f: F, args: A, client: &Client) -> Called
where
    F: AsyncFnOnce(A, &Client, &mut dyn Write) -> Result<(), CliError>,
{
    let mut out = Out::default();
    let result = within("the command", f(args, client, &mut out)).await;
    let text = match String::from_utf8(out.bytes) {
        Ok(text) => text,
        Err(error) => panic!("the command wrote bytes that are not UTF-8: {error}"),
    };
    Called {
        result,
        text,
        writes: out.writes,
    }
}

// ---------------------------------------------------------------------------------------
// `Canned`: a `Dispatch` of the target
// ---------------------------------------------------------------------------------------

#[derive(Default)]
struct CannedState {
    answers: BTreeMap<String, (u16, Vec<u8>)>,
    calls: Vec<(String, Vec<u8>)>,
}

/// `Canned` of the test cases: a `Dispatch` that answers a command with the status and the
/// body that the case gives, and records the name and the body of every request. Its clones
/// share one state.
#[derive(Clone, Default)]
pub struct Canned {
    state: Arc<Mutex<CannedState>>,
}

impl Canned {
    pub fn new() -> Canned {
        Canned::default()
    }

    fn lock(&self) -> MutexGuard<'_, CannedState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Fixes the status and the body that every request of the command `name` gets.
    #[must_use]
    pub fn answer(self, name: &str, status: u16, body: impl Into<Vec<u8>>) -> Canned {
        self.lock()
            .answers
            .insert(name.to_owned(), (status, body.into()));
        self
    }

    /// `answer` with `encode_error(&ApiError::new(code, message))`.
    #[must_use]
    pub fn error(self, name: &str, code: ErrorCode, message: &str) -> Canned {
        let (status, body) = encode_error(&ApiError::new(code, message));
        self.answer(name, status, body)
    }

    /// The name and the body of every request so far, in their order.
    pub fn calls(&self) -> Vec<(String, Vec<u8>)> {
        self.lock().calls.clone()
    }
}

impl Dispatch for Canned {
    async fn dispatch(
        &self,
        command: &'static CommandInfo,
        _caller: &Caller,
        body: &[u8],
    ) -> (u16, Vec<u8>) {
        let mut state = self.lock();
        state.calls.push((command.name.to_owned(), body.to_vec()));
        match state.answers.get(command.name) {
            Some(answer) => answer.clone(),
            None => encode_error(&ApiError::new(
                ErrorCode::Internal,
                format!("nothing is canned for {}", command.name),
            )),
        }
    }
}

// ---------------------------------------------------------------------------------------
// A server of the test on the socket of a sandbox
// ---------------------------------------------------------------------------------------

/// A server of the harness on the socket of a sandbox, with a client of that socket.
pub struct On {
    // The server comes first: it is dropped, and with that told to stop, before the folder of
    // its socket goes.
    served: Served,
    /// The dispatch that is served, when it is a `Canned`.
    canned: Option<Canned>,
    /// `client` of the test cases: `Client::new(sb.socket())`.
    pub client: Client,
    /// `sb` of the test cases, made for its temporary folder and the path of its socket.
    pub sb: Sandbox,
}

/// `stub(seed)` of the test cases: a clock at `t0()`, a stub of this seed, which must be
/// accepted, and `Commands::new(stub)` served on the socket of a new sandbox.
#[track_caller]
pub fn stub(seed: Seed) -> On {
    let sb = Sandbox::new();
    let clock = ManualClock::new(t0());
    let stub = match Stub::new(seed, Arc::new(clock.clone())) {
        Ok(stub) => stub,
        Err(error) => panic!("the seed is refused: {}", chain(&error)),
    };
    let served = Served::start(
        sb.socket(),
        SocketAccess::Owner,
        clock,
        Limits::default(),
        move || Commands::new(stub),
    );
    On {
        served,
        canned: None,
        client: Client::new(sb.socket()),
        sb,
    }
}

/// `canned(c)` of the test cases: a clone of the dispatch served as `stub` serves a stub.
pub fn canned(canned: Canned) -> On {
    let sb = Sandbox::new();
    let served_canned = canned.clone();
    let served = Served::start(
        sb.socket(),
        SocketAccess::Owner,
        ManualClock::new(t0()),
        Limits::default(),
        move || served_canned,
    );
    On {
        served,
        canned: Some(canned),
        client: Client::new(sb.socket()),
        sb,
    }
}

impl On {
    /// `call(f, args)` of the test cases.
    pub async fn call<A, F>(&self, f: F, args: A) -> Called
    where
        F: AsyncFnOnce(A, &Client, &mut dyn Write) -> Result<(), CliError>,
    {
        call(f, args, &self.client).await
    }

    /// One request of the test itself: `POST` of the command `name` with this body.
    pub fn post(&self, name: &str, body: &str) -> HttpAnswer {
        http_request(
            self.sb.socket(),
            "POST",
            &command_path(name),
            &[],
            body.as_bytes(),
        )
    }

    /// `msg(name, J)` of the test cases: the message of the error that the request of the
    /// command `name` with the body `J` is answered with by this server. The status is not
    /// 200, and the body reads as an `ErrorBody`.
    #[track_caller]
    pub fn msg(&self, name: &str, body: &str) -> String {
        let answer = self.post(name, body);
        assert_ne!(
            answer.status,
            200,
            "{name} with the body {body:?} is answered with {}",
            String::from_utf8_lossy(&answer.body)
        );
        match serde_json::from_slice::<ErrorBody>(&answer.body) {
            Ok(body) => body.error.message,
            Err(error) => panic!(
                "the answer of {name} with the status {} is no error body: {error}: {}",
                answer.status,
                String::from_utf8_lossy(&answer.body)
            ),
        }
    }

    /// The answer that this server gives to the command `C` with this body, which must have
    /// the status 200 and read.
    #[track_caller]
    pub fn answer_of<C: Command>(&self, body: &str) -> C::Response {
        let answer = self.post(C::NAME, body);
        // `decode_response` gives `Ok` only for the status 200.
        match decode_response::<C>(answer.status, &answer.body) {
            Ok(response) => response,
            Err(error) => panic!(
                "{} is answered with the status {} and no answer of the command: {error}",
                C::NAME,
                answer.status
            ),
        }
    }

    /// “Requests: `[(name, J), …]`”: the served `Canned` has exactly these calls in this
    /// order, and each body, read as JSON, equals the value of the text `J`. A body of zero
    /// bytes counts as `{}`.
    #[track_caller]
    pub fn assert_requests(&self, expected: &[(&str, &str)]) {
        let Some(canned) = &self.canned else {
            panic!("the requests are recorded only by a Canned");
        };
        let found: Vec<(String, Value)> = canned
            .calls()
            .into_iter()
            .map(|(name, body)| {
                let body = if body.is_empty() {
                    b"{}".to_vec()
                } else {
                    body
                };
                match serde_json::from_slice::<Value>(&body) {
                    Ok(value) => (name, value),
                    Err(error) => panic!(
                        "the body {:?} of a request of {name} is no JSON: {error}",
                        String::from_utf8_lossy(&body)
                    ),
                }
            })
            .collect();
        let expected: Vec<(String, Value)> = expected
            .iter()
            .map(|(name, body)| ((*name).to_owned(), serde_json::from_str(body).unwrap()))
            .collect();
        assert_eq!(found, expected, "the requests that the server got");
    }

    /// `served.stop()`: every case ends with it, so a server thread that has ended with a
    /// panic fails the case.
    pub fn stop(self) {
        self.served.stop();
    }
}
