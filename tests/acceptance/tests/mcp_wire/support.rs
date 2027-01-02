//! Helpers shared by the test modules of this task: the conventions of `test-cases.md` that
//! are new with it.
//!
//! The messages of a client and of the bridge, `Canned`, and `On` with `nobody`, `canned` and
//! `stub` are those of the target `mcp`, in the module `mcp_support`. Here are the texts of
//! the specification of this task; `HELLO` and `BASE`, which the target `mcp` keeps in a file
//! of cases and which are written anew; `NO_CLOCK`; a conversation with a `pero mcp` process
//! that keeps every line it heard (`say`, `hear`, `ONLY`); and what such a process left behind
//! (`QUIET`, `LINE1`, `CANNOT`, `FAILS`, `RESULT`).
//!
//! What a helper of this file never does: compare two messages as bytes, compare a cause that
//! the system words, or compare a text that only the stub engine or the skeleton gives.

use std::process::Command;

use pero_acceptance::{Conversation, HttpAnswer, Output, Sandbox, t0};
use pero_api::cli::safe_text;
use pero_api::stub::Seed;
use pero_contracts::api::{AccessLevel, ManagedBy};
use pero_contracts::state::{AcceptedThrough, AcceptedWorkflow, Actor};
use pero_contracts::workflow::{SecretName, VarName};
use pero_contracts::{ContentHash, FormatVersion, SpaceName, WorkflowName};
use pero_platform::{TEST_CLOCK_ENV, current_uid};
use serde_json::{Value, json};

use crate::mcp_support::{On, assert_same, bad, fail, good, initialized, req_with, res};

// ---------------------------------------------------------------------------------------
// Texts of the specification (section 5.1)
// ---------------------------------------------------------------------------------------

/// `LINE`: the line of the command in the help of `pero`, and the first line of its own help.
pub const LINE: &str =
    "Serves the commands of the daemon to an agent as MCP tools, over standard input and output";

/// `USAGE`: the usage of the command.
pub const USAGE: &str = "Usage: pero mcp [OPTIONS]";

// ---------------------------------------------------------------------------------------
// Messages and values of the conventions
// ---------------------------------------------------------------------------------------

/// The revision that `INIT` asks for and `INITIALIZED` names.
const LEGACY: &str = "2025-11-25";

/// `INIT(id)`.
pub fn init(id: impl Into<Value>) -> Value {
    req_with(
        id,
        "initialize",
        json!({
            "protocolVersion": LEGACY,
            "capabilities": {},
            "clientInfo": { "name": "case", "version": "0" },
        }),
    )
}

/// `INITIALIZED`: the result of `INIT`.
pub fn initialized_result() -> Value {
    initialized(LEGACY)
}

/// `GHOST`: the arguments of a start of a workflow that is not there.
pub fn ghost() -> Value {
    json!({ "space": "team", "workflow": "ghost" })
}

/// `HELLO`: the text of 020. It names no working directory, no secret, no variable, no pool
/// and no zone.
pub const HELLO: &str = "format: 1\nname: hello\nsteps:\n  - id: hello\n    run: echo hello > hello.txt\n    timeout: 1m\n";

/// The file of the record of `hello` in `BASE`. Every path of a seed is a text: the stub reads
/// no file.
const HELLO_FILE: &str = "/srv/pero/spaces/team/portal/pero/hello.yaml";

fn space(name: &str) -> SpaceName {
    SpaceName::new(name).unwrap()
}

/// `BASE` of the test cases of 153: the user of the test itself under the name `tester`;
/// `team`, folder-managed, and `sandbox`, API-managed, in each of which `tester` is a member;
/// the workflow `hello` of `team`, which `tester` accepted through a reload; one secret name
/// and one variable of `team`. The name of the secret is made up, and no test has a value of
/// it.
pub fn base() -> Seed {
    let team = space("team");
    let sandbox = space("sandbox");
    let root = match HELLO_FILE.strip_suffix("/pero/hello.yaml") {
        Some(root) => root,
        None => panic!("{HELLO_FILE} is no workflow file of a source"),
    };
    let hello = AcceptedWorkflow {
        format: FormatVersion::V1,
        space: team.clone(),
        workflow: WorkflowName::new("hello").unwrap(),
        version: 1,
        hash: ContentHash::of(HELLO.as_bytes()),
        accepted_at: t0(),
        accepted_by: Actor::User {
            name: "tester".to_owned(),
        },
        through: AcceptedThrough::Reload,
        source_root: Some(root.to_owned()),
        source_file: Some(HELLO_FILE.to_owned()),
    };
    Seed::new()
        .user(current_uid(), "tester")
        .space(&team, ManagedBy::Folder)
        .grant(&team, "tester", AccessLevel::Member)
        .space(&sandbox, ManagedBy::Api)
        .grant(&sandbox, "tester", AccessLevel::Member)
        .workflow(hello, HELLO)
        .secret(&team, SecretName::new("REPORT_KEY").unwrap())
        .var(&team, VarName::new("REGION").unwrap(), "eu")
}

/// `NO_CLOCK(command)`: the command with the variable of the test clock set to a path below
/// the data root of the sandbox at which nothing is. A process that asked for its clock fails
/// with the code 1.
#[track_caller]
pub fn no_clock(sb: &Sandbox, mut command: Command) -> Command {
    let nothing = sb.data_root().join("no-clock-file");
    assert!(
        std::fs::symlink_metadata(&nothing).is_err(),
        "something is at {}",
        nothing.display()
    );
    command.env(TEST_CLOCK_ENV, &nothing);
    command
}

/// `CANNOT`: how the sentence of a call starts when nothing could be connected to at the
/// socket of the case.
pub fn cannot(on: &On) -> String {
    safe_text(&format!(
        "cannot connect to the daemon on the socket {}: ",
        on.socket()
    ))
}

/// The body of an answer of `direct` as a text.
#[track_caller]
pub fn body_of(answer: &HttpAnswer) -> String {
    match String::from_utf8(answer.body.clone()) {
        Ok(body) => body,
        Err(error) => panic!("the body of an answer of the server is not UTF-8: {error}"),
    }
}

/// `RESULT(d)`: `GOOD(the body of d)` when the status of `d` is 200, and `BAD(the body of d)`
/// otherwise.
#[track_caller]
pub fn result_of(answer: &HttpAnswer) -> Value {
    let body = body_of(answer);
    if answer.status == 200 {
        good(&body)
    } else {
        bad(&body)
    }
}

// ---------------------------------------------------------------------------------------
// What a failure shows
// ---------------------------------------------------------------------------------------

/// The most characters of a text that a failure shows.
const SHOWN: usize = 600;

/// The text, cut for a failure: a message of a case can have megabytes.
pub fn short(text: &str) -> String {
    match text.char_indices().nth(SHOWN) {
        Some((end, _)) => format!("{:?}… ({} bytes)", &text[..end], text.len()),
        None => format!("{text:?}"),
    }
}

/// What a process left behind, with a long standard output cut.
fn left(out: &Output) -> String {
    format!(
        "the code {:?}, the standard output {}, the standard error {}",
        out.code,
        short(&out.stdout),
        short(&out.stderr)
    )
}

// ---------------------------------------------------------------------------------------
// Tool results
// ---------------------------------------------------------------------------------------

/// The text of the first entry of `content` of the result of this message.
#[track_caller]
pub fn text_of(message: &Value) -> &str {
    match message["result"]["content"][0]["text"].as_str() {
        Some(text) => text,
        None => panic!("the result has no text: {}", short(&message.to_string())),
    }
}

/// The one text of a tool result that is the sentence of a failure: the result has `isError`
/// true, no `structuredContent` and one entry in `content`. Returns the text of that entry.
#[track_caller]
pub fn one_sentence(message: &Value) -> String {
    let result = &message["result"];
    assert_eq!(result["isError"], json!(true), "{message}");
    assert!(result.get("structuredContent").is_none(), "{message}");
    match result["content"].as_array().map(Vec::as_slice) {
        Some([entry]) => match entry["text"].as_str() {
            Some(text) => text.to_owned(),
            None => panic!("the entry of `content` has no text: {message}"),
        },
        _ => panic!("`content` has not exactly one entry: {message}"),
    }
}

/// `FAILS(m, id, start)`: the result of the message has `isError` true, no
/// `structuredContent` and one entry in `content`; its text `t` starts with `start`; and the
/// message is `res(id, FAIL(t))`.
#[track_caller]
pub fn assert_fails(message: &Value, id: i64, start: &str) {
    let text = one_sentence(message);
    assert!(
        text.starts_with(start),
        "{text:?} does not start with {start:?}"
    );
    // The whole message: the result has no other member.
    assert_same(
        message,
        &res(id, fail(&text)),
        "the result of a call without an answer",
    );
}

// ---------------------------------------------------------------------------------------
// A conversation with a `pero mcp` process
// ---------------------------------------------------------------------------------------

/// A conversation of a case: a `Conversation` of the harness with the list `heard` of the
/// lines that `hear` returned.
pub struct Talk {
    conversation: Conversation,
    heard: Vec<String>,
}

/// `mcp(on)`: `Conversation::start(on.sb.command(&["mcp"]))`.
pub fn mcp(on: &On) -> Talk {
    Talk::start(on.sb.command(&["mcp"]))
}

impl Talk {
    /// `Conversation::start(command)`, with nothing heard yet.
    pub fn start(command: Command) -> Talk {
        Talk {
            conversation: Conversation::start(command),
            heard: Vec::new(),
        }
    }

    /// `Conversation::start_unread(command)`: a standard output that nobody reads.
    pub fn start_unread(command: Command) -> Talk {
        Talk {
            conversation: Conversation::start_unread(command),
            heard: Vec::new(),
        }
    }

    /// `say(J)`: `send` with the text of the value as `serde_json` writes it, which is one
    /// line.
    pub fn say(&mut self, message: &Value) {
        let text = message.to_string();
        assert!(!text.contains('\n'), "{}", short(&text));
        self.conversation.send(&text);
    }

    /// `send` of the harness: the text and one line feed.
    pub fn send(&mut self, line: &str) {
        self.conversation.send(line);
    }

    /// `send_bytes` of the harness: the bytes as they are.
    pub fn send_bytes(&mut self, bytes: &[u8]) {
        self.conversation.send_bytes(bytes);
    }

    /// `hear()`: the next line of the standard output. It holds no carriage return and reads
    /// as one JSON object whose member `jsonrpc` is the string `2.0`. The value is returned,
    /// and the line is kept in the list `heard`.
    #[track_caller]
    pub fn hear(&mut self) -> Value {
        let line = self.conversation.line();
        let number = self.heard.len() + 1;
        assert!(
            !line.contains('\r'),
            "the line {number} holds a carriage return: {}",
            short(&line)
        );
        let message: Value = match serde_json::from_str(&line) {
            Ok(message) => message,
            Err(error) => panic!("the line {number} is no JSON: {error}: {}", short(&line)),
        };
        assert!(
            message.is_object(),
            "the line {number} is no JSON object: {}",
            short(&line)
        );
        assert_eq!(
            message.get("jsonrpc"),
            Some(&json!("2.0")),
            "the line {number} has no member jsonrpc that is the string 2.0: {}",
            short(&line)
        );
        self.heard.push(line);
        message
    }

    /// `hear()`, and the message is this value.
    #[track_caller]
    pub fn hear_as(&mut self, expected: &Value) -> Value {
        let message = self.hear();
        let what = format!("the line {} of the bridge", self.heard.len());
        assert_same(&message, expected, &what);
        message
    }

    /// The number of bytes of the line that was heard last, without its line feed.
    #[track_caller]
    pub fn last_len(&self) -> usize {
        match self.heard.last() {
            Some(line) => line.len(),
            None => panic!("nothing was heard yet"),
        }
    }

    /// `close_input` of the harness.
    pub fn close_input(&mut self) {
        self.conversation.close_input();
    }

    /// `terminate` of the harness: it hands the termination signal for the process of the
    /// case to its sender.
    pub fn terminate(&mut self) {
        self.conversation.terminate();
    }

    /// `end` of the harness, with the lines that were heard.
    pub fn end(self) -> Ended {
        Ended {
            out: self.conversation.end(),
            heard: self.heard,
        }
    }
}

/// What a conversation left behind: the output of the process, and the lines that the case
/// heard while it ran.
pub struct Ended {
    pub out: Output,
    heard: Vec<String>,
}

impl Ended {
    /// The exit code of the process is this one; `None` is the end by a signal.
    #[track_caller]
    pub fn assert_code(&self, code: Option<i32>) {
        assert_eq!(self.out.code, code, "{}", left(&self.out));
    }

    /// `ONLY(out, n)`: `heard` has `n` lines, and the standard output is exactly those lines
    /// in their order, each followed by one line feed, and nothing else.
    #[track_caller]
    pub fn assert_only(&self, count: usize) {
        assert_eq!(
            self.heard.len(),
            count,
            "the case heard {} lines and not {count}",
            self.heard.len()
        );
        let mut expected = String::new();
        for line in &self.heard {
            expected.push_str(line);
            expected.push('\n');
        }
        if self.out.stdout != expected {
            // The first byte at which the two differ, and what stands there.
            let at = self
                .out
                .stdout
                .bytes()
                .zip(expected.bytes())
                .position(|(found, heard)| found != heard)
                .unwrap_or_else(|| self.out.stdout.len().min(expected.len()));
            let from = |text: &str| {
                let bytes = &text.as_bytes()[at.min(text.len())..];
                let end = bytes.len().min(200);
                String::from_utf8_lossy(&bytes[..end]).into_owned()
            };
            panic!(
                "the standard output has {} bytes and the {count} lines that were heard have {}; they differ at the byte {at}, where the output has {:?} and the lines have {:?}",
                self.out.stdout.len(),
                expected.len(),
                from(&self.out.stdout),
                from(&expected)
            );
        }
    }

    /// `QUIET(out)`.
    #[track_caller]
    pub fn assert_quiet(&self) {
        assert_quiet(&self.out);
    }
}

// ---------------------------------------------------------------------------------------
// What a `pero` process left behind
// ---------------------------------------------------------------------------------------

/// `QUIET(out)`: the standard error is empty.
#[track_caller]
pub fn assert_quiet(out: &Output) {
    assert_eq!(out.stderr, "", "{}", left(out));
}

/// `LINE1(out, start)`: the standard error is one line: it ends with a line feed, holds no
/// other, and starts with `start`.
#[track_caller]
pub fn assert_line1(out: &Output, start: &str) {
    assert!(
        out.stderr.ends_with('\n'),
        "the standard error does not end with a line feed: {}",
        left(out)
    );
    assert_eq!(
        out.stderr.matches('\n').count(),
        1,
        "the standard error is not one line: {}",
        left(out)
    );
    assert!(
        out.stderr.starts_with(start),
        "the standard error does not start with {start:?}: {}",
        left(out)
    );
}

/// Whether one line of the text is exactly this.
pub fn has_line(text: &str, line: &str) -> bool {
    text.lines().any(|found| found == line)
}

/// The first word of a line and what stands behind it, both without the spaces around them.
pub fn first_word(line: &str) -> (&str, &str) {
    let line = line.trim();
    match line.split_once(char::is_whitespace) {
        Some((word, rest)) => (word, rest.trim()),
        None => (line, ""),
    }
}
