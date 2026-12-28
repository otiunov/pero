//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.

use std::collections::BTreeMap;
use std::path::Path;

use pero_acceptance::{HttpAnswer, Output, Sandbox, http_request, tree};
use pero_contracts::api::{ErrorBody, ErrorCode, RunResponse};
use pero_contracts::{RunId, Timestamp};
use pero_platform::{current_uid, user_by_uid};

/// `ts("…")` of the test cases: the timestamp that the text names.
pub fn ts(text: &str) -> Timestamp {
    match text.parse::<Timestamp>() {
        Ok(timestamp) => timestamp,
        Err(error) => panic!("{text:?} is not a timestamp: {error}"),
    }
}

/// `me` of the test cases: the name of the user that runs the tests.
pub fn me() -> String {
    user_by_uid(current_uid()).unwrap().unwrap().name
}

/// The workflow file HELLO of section 7 of the specification.
pub const HELLO: &str = "\
format: 1
name: hello
steps:
  - id: hello
    run: echo hello > hello.txt
    timeout: 1m
";

/// “As HELLO” with another name, another step id and another command.
fn as_hello(name: &str, step: &str, run: &str) -> String {
    format!("format: 1\nname: {name}\nsteps:\n  - id: {step}\n    run: {run}\n    timeout: 1m\n")
}

/// The text of the workflow file with this name, from the table of the test cases.
pub fn workflow_text(name: &str) -> String {
    match name {
        "hello" => HELLO.to_owned(),
        "fail" => as_hello("fail", "boom", "sh -c 'exit 3'"),
        "env" => as_hello("env", "show", "env > env.txt"),
        "ps" => as_hello(
            "ps",
            "who",
            "ps -o pgid= -p $$ > pgid.txt; echo $PPID > ppid.txt; ps -o args= -p $PPID > parent.txt",
        ),
        "noop" => as_hello("noop", "noop", "\"true\""),
        "bad" => format!(
            "{}color: blue\n",
            as_hello("bad", "hello", "echo hello > hello.txt")
        ),
        other => panic!("the test cases have no workflow named {other}"),
    }
}

/// A sandbox with these workflow files of the table written into the space `demo`.
pub fn sandbox_with(workflows: &[&str]) -> Sandbox {
    let sb = Sandbox::new();
    for name in workflows {
        sb.write_workflow("demo", name, &workflow_text(name));
    }
    sb
}

/// `REQ` of the test cases: 35 bytes.
pub const REQ: &[u8] = br#"{"space":"demo","workflow":"hello"}"#;

/// `post(body)` of the test cases.
pub fn post(sb: &Sandbox, body: &[u8]) -> HttpAnswer {
    http_request(sb.socket(), "POST", "/v1/run_start", &[], body)
}

/// “The code of an answer”.
pub fn code_of(answer: &HttpAnswer) -> ErrorCode {
    error_of(answer).error.code
}

/// The error that the body of an answer holds.
pub fn error_of(answer: &HttpAnswer) -> ErrorBody {
    match serde_json::from_slice::<ErrorBody>(&answer.body) {
        Ok(body) => body,
        Err(error) => panic!(
            "the body {:?} is not an error body: {error}",
            String::from_utf8_lossy(&answer.body)
        ),
    }
}

/// The run id of an answer of `run_start` with the status 200.
pub fn run_id_of(answer: &HttpAnswer) -> RunId {
    assert_eq!(
        answer.status,
        200,
        "{}",
        String::from_utf8_lossy(&answer.body)
    );
    match serde_json::from_slice::<RunResponse>(&answer.body) {
        Ok(response) => response.run.run_id,
        Err(error) => panic!(
            "the body {:?} is not a run response: {error}",
            String::from_utf8_lossy(&answer.body)
        ),
    }
}

/// The tree of the data root: “nothing is created” means that the one taken before an action
/// equals the one taken after it.
pub fn data(sb: &Sandbox) -> BTreeMap<String, Option<Vec<u8>>> {
    tree(sb.data_root())
}

/// “One line”: the text ends with a line feed and holds no other line feed.
pub fn is_one_line(text: &str) -> bool {
    text.ends_with('\n') && text.matches('\n').count() == 1
}

/// The text of a path, which the sandbox keeps valid UTF-8.
pub fn text_of(path: &Path) -> &str {
    path.to_str().unwrap()
}

/// What a command that cannot reach a daemon gives (cases 9 and 11).
pub fn assert_no_daemon(sb: &Sandbox, out: &Output) {
    assert_eq!(out.code, Some(1), "{out:?}");
    assert_eq!(out.stdout, "", "{out:?}");
    assert!(is_one_line(&out.stderr), "{out:?}");
    assert!(out.stderr.starts_with("pero: "), "{out:?}");
    assert!(out.stderr.contains(text_of(sb.socket())), "{out:?}");
}

/// The file `name` of a folder as text.
pub fn read(folder: &Path, name: &str) -> String {
    let path = folder.join(name);
    match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => panic!("cannot read {}: {error}", path.display()),
    }
}
