//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.
//!
//! The first parts are this target's own copy of the helpers of
//! `tests/acceptance/tests/cli/support.rs` (152) that its cases use: the values, the seeds,
//! `Canned`, and `On` with `stub` and `canned`. That file is frozen and is not included. The
//! last parts are the conventions of this task: what a `pero` process left behind (`LINE`,
//! `STARTS`, `ONE LINE`, `QUIET`), `NO_CLOCK`, `SHOWS`, and the servers that more than one
//! module starts.
//!
//! What a helper of this file never does: compare a message of the stub with a text. A message
//! of an error of the stub is `On::msg`, the message that the same server gives to the same
//! request.

use std::collections::BTreeMap;
use std::error::Error;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use pero_acceptance::{HttpAnswer, Output, Sandbox, Served, http_request, t0};
use pero_api::cli::{VERSION, safe_text};
use pero_api::server::{Commands, Dispatch, Limits, SocketAccess};
use pero_api::stub::{FolderSeed, Seed, Stub};
use pero_contracts::api::{
    AccessLevel, ApiError, Caller, Command, CommandInfo, DaemonReloadRequest, ErrorBody, ErrorCode,
    ManagedBy, ReloadOutcome, ResponseError, SpaceVarsRequest, command_path, decode_response,
    encode_error,
};
use pero_contracts::workflow::{SecretName, VarName};
use pero_contracts::{ManualClock, SpaceName};
use pero_platform::current_uid;
use serde_json::Value;

// ---------------------------------------------------------------------------------------
// Values of the conventions
// ---------------------------------------------------------------------------------------

/// The folder of `team`. Every path of a seed is a text: the stub reads and writes no file.
pub const S: &str = "/srv/pero/spaces/team";

/// `E1`: the text of 155 that names `report-eu` and nothing of a space.
pub const E1: &str = "format: 1\nname: report-eu\nsteps:\n  - id: report\n    run: uv run report.py --region eu\n    timeout: 5m\n";

/// The version that `OTHER` names.
pub const OTHER_VERSION: &str = "9.9.9-other";

/// `OTHER`: a body that names a version and does not read as a `DaemonStatus`.
pub const OTHER: &str = r#"{"version":"9.9.9-other","steps":{"limit":8,"running":0,"waiting":0},"spaces":[],"added_later":true}"#;

/// `NONE`: the answer of a reload without entries.
pub const NONE: &str = r#"{"files":[]}"#;

/// `ONE`: a status with the one space `team`, folder-managed, in which the caller is a member.
pub const ONE: &str = r#"{"version":"0.9.0-test","steps":{"limit":8,"running":0,"waiting":0},"spaces":[{"space":"team","level":"member","managed_by":"folder","timezone":"UTC","schedules_on":true,"pools":{}}]}"#;

/// `UNSAFE_VARS`: the body of case 20 of 152. The values hold a line feed, U+001B, U+009B,
/// U+2028, U+202E and a backslash, each as its escape of JSON.
pub const UNSAFE_VARS: &str = r#"{"space":"team","vars":{"BANNER":"line one\nline two\u001b[0m","EDGE":"a\u009bb\u2028c\u202ed","PLAIN":"a=b \\ c"}}"#;

/// `SAME`: a status that names the version of this pero.
pub fn same() -> String {
    let version = serde_json::to_string(VERSION).unwrap();
    format!(r#"{{"version":{version},"steps":{{"limit":8,"running":0,"waiting":0}},"spaces":[]}}"#)
}

/// `TAIL`: what the line of another version has behind the failure of the request.
pub fn tail() -> String {
    format!(
        ": the daemon has the version {OTHER_VERSION} and this pero has the version {VERSION}, so the daemon has to be restarted"
    )
}

/// The text of the `decode_response` error of the command `C` for this status and this body,
/// and the text of its `serde_json` cause. The body must be one that does not read. The test
/// cases mean the first text wherever they write `unread`.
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

/// The answer of the command `C` that this body holds: a case whose body is meant to read
/// asserts first that it does.
#[track_caller]
pub fn reads<C: Command>(body: &str) -> C::Response {
    match decode_response::<C>(200, body.as_bytes()) {
        Ok(answer) => answer,
        Err(error) => panic!(
            "the body of the case does not read as the answer of {}: {error}",
            C::NAME
        ),
    }
}

pub fn space(name: &str) -> SpaceName {
    SpaceName::new(name).unwrap()
}

pub fn var(name: &str) -> VarName {
    VarName::new(name).unwrap()
}

/// The name of a secret. Every name in these tests is made up, and no test has a value.
pub fn secret(name: &str) -> SecretName {
    SecretName::new(name).unwrap()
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

/// Whether the character is unsafe (152, section 5.4): a control character, one of the two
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

/// The text of the error followed, for every source in turn, by `: ` and its text.
fn chain(error: &dyn Error) -> String {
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
// `Canned`: a `Dispatch` of the target
// ---------------------------------------------------------------------------------------

#[derive(Default)]
struct CannedState {
    answers: BTreeMap<String, (u16, Vec<u8>)>,
    calls: Vec<(String, Vec<u8>)>,
}

/// `Canned` of the test cases: a `Dispatch` that answers a command with the status and the
/// body that the case gives, answers every other command with an error `internal`, and records
/// the name and the body of every request. Its clones share one state.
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
    fn calls(&self) -> Vec<(String, Vec<u8>)> {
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
        // The request is recorded before it is answered, so a process that has its answer has
        // its request in the record.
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

/// A server of the harness on the socket of a sandbox. `Served` is the server of `pero-api`:
/// it reads a request whole before it hands it to the dispatch.
pub struct On {
    // The server comes first: it is dropped, and with that told to stop, before the folder of
    // its socket goes.
    served: Served,
    /// The dispatch that is served, when it is a `Canned`.
    canned: Option<Canned>,
    /// `sb` of the test cases: every `pero` process of the case is one of this sandbox, so it
    /// gets the socket that the server listens on.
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
        sb,
    }
}

impl On {
    /// One request of the test itself: `POST` of the command `name` with this body.
    pub fn post(&self, name: &str, body: &str) -> HttpAnswer {
        post(&self.sb, name, body)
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
    /// panic fails the case, and no thread of the case is left behind.
    pub fn stop(self) {
        self.served.stop();
    }
}

/// `POST` of the command `name` with this body to the socket of the sandbox, whatever
/// answers there.
fn post(sb: &Sandbox, name: &str, body: &str) -> HttpAnswer {
    http_request(
        sb.socket(),
        "POST",
        &command_path(name),
        &[],
        body.as_bytes(),
    )
}

// ---------------------------------------------------------------------------------------
// What a `pero` process left behind
// ---------------------------------------------------------------------------------------

/// `QUIET`: the standard output is empty.
#[track_caller]
pub fn assert_quiet(out: &Output) {
    assert_eq!(out.stdout, "", "{out:?}");
}

/// `ONE LINE`: the standard error ends with a line feed, holds exactly one line feed, and
/// holds no other unsafe character.
#[track_caller]
pub fn assert_one_line(out: &Output) {
    assert_safe_lines(&out.stderr, 1);
}

/// `LINE(x)`: the standard error is exactly `pero: `, `x` and one line feed.
#[track_caller]
pub fn assert_line(out: &Output, text: &str) {
    assert_eq!(out.stderr, format!("pero: {text}\n"), "{out:?}");
}

/// `STARTS(x)`: the standard error starts with `pero: ` and `x`, and is one line in the sense
/// of `ONE LINE`.
#[track_caller]
pub fn assert_starts(out: &Output, text: &str) {
    assert!(
        out.stderr.starts_with(&format!("pero: {text}")),
        "the standard error does not start with {text:?}: {out:?}"
    );
    assert_one_line(out);
}

/// Whether one line of the text is exactly this.
pub fn has_line(text: &str, line: &str) -> bool {
    text.lines().any(|found| found == line)
}

/// `NO_CLOCK(args)`: the command of `sb.command(args)` with `PERO_TEST_CLOCK` set to a path of
/// the sandbox at which nothing is, run with `sb.run`. A process that asked for its clock
/// fails with the code 1.
#[track_caller]
pub fn no_clock(sb: &Sandbox, args: &[&str]) -> Output {
    let nothing = sb.spaces_root().join("no-clock-file");
    assert!(
        std::fs::symlink_metadata(&nothing).is_err(),
        "something is at {}",
        nothing.display()
    );
    let mut command = sb.command(args);
    command.env("PERO_TEST_CLOCK", &nothing);
    sb.run(command)
}

// ---------------------------------------------------------------------------------------
// The texts of the commands (specification, section 5.3)
// ---------------------------------------------------------------------------------------

/// One of the four commands that this task wires: its name, the line of its help and its
/// full usage.
pub struct Wired {
    pub name: &'static str,
    pub help: &'static str,
    pub usage: &'static str,
}

/// “The four”, in the order of the help.
pub const FOUR: [Wired; 4] = [
    Wired {
        name: "status",
        help: "Shows the daemon: its version, its load and the spaces that you see",
        usage: "Usage: pero status [OPTIONS]",
    },
    Wired {
        name: "reload",
        help: "Makes the daemon read the workflow files of folder-managed spaces now",
        usage: "Usage: pero reload [OPTIONS] [SPACE]",
    },
    Wired {
        name: "secrets",
        help: "Lists the names of the secrets that a step of a space may name",
        usage: "Usage: pero secrets [OPTIONS] <SPACE>",
    },
    Wired {
        name: "vars",
        help: "Lists the variables of a space",
        usage: "Usage: pero vars [OPTIONS] <SPACE>",
    },
];

/// The line of the help of `pero run` (D7).
pub const RUN_HELP: &str =
    "Starts a run of a workflow and prints its run id, or with --json the answer of the daemon";

/// The one of the four with this name.
#[track_caller]
pub fn wired(name: &str) -> &'static Wired {
    match FOUR.iter().find(|wired| wired.name == name) {
        Some(wired) => wired,
        None => panic!("{name} is none of the four"),
    }
}

// ---------------------------------------------------------------------------------------
// `SHOWS`
// ---------------------------------------------------------------------------------------

/// Which side of `SHOWS` a row took.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The side of RD1: the daemon answered with an error, and `pero` wrote its message as
    /// the one line and exited with 1.
    Error,
    /// The side of RD2: the daemon answered with the status 200, and `pero --json` wrote the
    /// answer as one line and exited with 0.
    Answer,
}

/// `SHOWS(sb, args, name, body)`: the case sends `POST` of the command `name` with `body` to
/// the socket of the sandbox itself, then lets `pero` with these arguments ask, and compares
/// what `pero` shows with the answer that the case got. Returns the side it took.
///
/// The request is sent twice, so a row names a request that any daemon answers the same twice:
/// a read, or a change of something that is not there (specification, AD10). No text of what
/// answers is compared with a literal.
#[track_caller]
pub fn shows(sb: &Sandbox, args: &[&str], name: &str, body: &str) -> Side {
    let answer = post(sb, name, body);
    let answered = String::from_utf8_lossy(&answer.body).into_owned();

    if answer.status == 200 {
        // RD2 excepts a reload with a rejected entry, which ends with the code 1 (CM5).
        if name == DaemonReloadRequest::NAME {
            let reload = match decode_response::<DaemonReloadRequest>(200, &answer.body) {
                Ok(reload) => reload,
                Err(error) => panic!("the case cannot judge {args:?}: {error}: {answered}"),
            };
            assert!(
                reload
                    .files
                    .iter()
                    .all(|file| file.outcome != ReloadOutcome::Rejected),
                "the case cannot judge {args:?}: the answer of the reload has a rejected entry: {answered}"
            );
        }
        let sent: Value = match serde_json::from_slice(&answer.body) {
            Ok(sent) => sent,
            Err(error) => panic!("the answer of {name} is no JSON: {error}: {answered}"),
        };

        let mut with_json = args.to_vec();
        with_json.push("--json");
        let out = sb.pero(&with_json);

        assert_eq!(out.code, Some(0), "{args:?}: {out:?}");
        assert_eq!(out.stderr, "", "{args:?}: {out:?}");
        let Some(line) = out.stdout.strip_suffix('\n') else {
            panic!("{args:?}: the standard output does not end with a line feed: {out:?}");
        };
        assert!(!line.contains('\n'), "{args:?}: {out:?}");
        let written: Value = match serde_json::from_str(line) {
            Ok(written) => written,
            Err(error) => panic!("{args:?}: the standard output is no JSON: {error}: {out:?}"),
        };
        assert_eq!(written, sent, "{args:?}: {out:?}");
        Side::Answer
    } else {
        let error = match serde_json::from_slice::<ErrorBody>(&answer.body) {
            Ok(body) => body.error,
            Err(error) => panic!(
                "the case cannot judge {args:?}: the answer with the status {} is no error body: {error}: {answered}",
                answer.status
            ),
        };
        // After these two codes the command asks for the version of the daemon, and its line
        // may be another one (152, V2).
        assert!(
            !matches!(
                error.code,
                ErrorCode::UnknownCommand | ErrorCode::BadRequest
            ),
            "the case cannot judge {args:?}: the daemon answers with the code {}: {answered}",
            error.code
        );

        let out = sb.pero(args);

        assert_eq!(out.code, Some(1), "{args:?}: {out:?}");
        assert_quiet(&out);
        assert_line(&out, &safe_text(&error.message));
        Side::Error
    }
}

// ---------------------------------------------------------------------------------------
// Servers that more than one module starts
// ---------------------------------------------------------------------------------------

/// The path in the folder of `team` that a reload cannot read.
pub const VENDOR: &str = "/srv/pero/spaces/team/vendor";

/// The finding that the seed of case 10 gives for that path.
pub const VENDOR_FINDING: &str = "cannot read /srv/pero/spaces/team/vendor: permission denied";

/// The server of case 10: the stub of `TEAM` whose folder has the unreadable path `VENDOR`
/// with its finding. Every reload of it has the one rejected entry.
#[track_caller]
pub fn rejecting() -> On {
    stub(team_seed().folder(
        &space("team"),
        FolderSeed::new(S).unreadable(VENDOR, [VENDOR_FINDING]),
    ))
}

/// The three lines that `pero reload team` writes to its standard output against the server
/// of case 10.
pub fn rejected_lines() -> String {
    lines(&[
        "rejected  team  /srv/pero/spaces/team/vendor",
        &format!("    {VENDOR_FINDING}"),
        "0 accepted, 1 rejected, 0 removed",
    ])
}

/// The line that a reload with the one rejected entry of case 10 leaves on standard error,
/// behind `pero: `.
pub const ONE_REJECTED: &str = "the reload has rejected entries: 1 of 1";

/// How many variables `LONG` has.
const LONG_VARS: usize = 4_000;
/// How many letters the value of each has.
const LONG_VALUE: usize = 250;

/// `LONG`: the body `{"space":"team","vars":{…}}` with the 4 000 variables `V0000` to `V3999`
/// in the order of their names, each with a value of 250 letters `x`, written without a space:
/// about one megabyte, many times what a pipe holds.
pub fn long() -> String {
    let value = "x".repeat(LONG_VALUE);
    let vars: Vec<String> = (0..LONG_VARS)
        .map(|number| format!(r#""V{number:04}":"{value}""#))
        .collect();
    format!(r#"{{"space":"team","vars":{{{}}}}}"#, vars.join(","))
}

/// `TEXT`: what `pero vars team` writes for `LONG`, the 4 000 lines `V<number>=` and the 250
/// letters, 1 028 000 bytes.
pub fn text() -> String {
    let value = "x".repeat(LONG_VALUE);
    let text: String = (0..LONG_VARS)
        .map(|number| format!("V{number:04}={value}\n"))
        .collect();
    assert_eq!(text.len(), 1_028_000);
    text
}

/// The server of case 23: `canned` with `space_vars` answered 200 and `LONG`, which reads as
/// the answer of that command.
#[track_caller]
pub fn long_server() -> On {
    let long = long();
    let answer = reads::<SpaceVarsRequest>(&long);
    assert_eq!(answer.vars.len(), LONG_VARS);
    canned(Canned::new().answer("space_vars", 200, long))
}
