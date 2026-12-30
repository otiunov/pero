//! The examples of the test cases: the texts X1 and X2 of section 6 of the specification, the
//! texts E4 and C10 to C12 of `tasks/012-contracts-state/spec.md`, section 7, the values that
//! they hold, and the inputs that cases 13, 16 and 19 share.

use pero_contracts::state::{CommandList, Exit, LogStopCause, StepKey, StepResult, StopCause};
use pero_contracts::{FormatVersion, RunId, StepId};
use serde_json::{Value, json};

use crate::support::ts;

/// The text of X1: the indented example, with its one line feed at the end.
pub const X1: &str = r#"{
  "format": 1,
  "run_id": "2026-12-10T03-00-02Z_k7f2",
  "step": "fetch",
  "attempt": 2,
  "started_at": "2026-12-10T03:01:05.300Z",
  "ended_at": "2026-12-10T03:11:06.000Z",
  "exit": {
    "kind": "signaled",
    "signal": 15
  },
  "stop": "timeout",
  "log_stop": "write_failed"
}
"#;

/// X1 on one line: what `serde_json::to_string` gives for the value of X1.
pub const X1_LINE: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"fetch","attempt":2,"started_at":"2026-12-10T03:01:05.300Z","ended_at":"2026-12-10T03:11:06.000Z","exit":{"kind":"signaled","signal":15},"stop":"timeout","log_stop":"write_failed"}"#;

/// The text of X2: what `serde_json::to_string` gives for the value of X2.
pub const X2: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"fetch","attempt":1,"started_at":"2026-12-10T03:01:05.300Z","ended_at":"2026-12-10T03:11:06.000Z","exit":{"kind":"exited","code":0},"log_stop":"write_failed"}"#;

/// X2 indented: what `to_json` gives for the value of X2, with its one line feed at the end.
pub const X2_INDENTED: &str = r#"{
  "format": 1,
  "run_id": "2026-12-10T03-00-02Z_k7f2",
  "step": "fetch",
  "attempt": 1,
  "started_at": "2026-12-10T03:01:05.300Z",
  "ended_at": "2026-12-10T03:11:06.000Z",
  "exit": {
    "kind": "exited",
    "code": 0
  },
  "log_stop": "write_failed"
}
"#;

/// X1 with its members in the opposite order.
pub const X1_OPPOSITE: &str = r#"{"log_stop":"write_failed","stop":"timeout","exit":{"signal":15,"kind":"signaled"},"ended_at":"2026-12-10T03:11:06Z","started_at":"2026-12-10T03:01:05.300Z","attempt":2,"step":"fetch","run_id":"2026-12-10T03-00-02Z_k7f2","format":1}"#;

/// The text of E4 of 012: indented, with its line feed.
pub const E4: &str = r#"{
  "format": 1,
  "run_id": "2026-12-10T03-00-02Z_k7f2",
  "step": "fetch",
  "attempt": 2,
  "started_at": "2026-12-10T03:01:05.300Z",
  "ended_at": "2026-12-10T03:11:06.000Z",
  "exit": {
    "kind": "signaled",
    "signal": 15
  },
  "stop": "timeout"
}
"#;

/// The text of C10 of 012: a command that exited with 0.
pub const C10: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"fetch","attempt":1,"started_at":"2026-12-10T03:01:05.300Z","ended_at":"2026-12-10T03:11:06.000Z","exit":{"kind":"exited","code":0}}"#;

/// The text of C11 of 012: a command that could not be started.
pub const C11: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"fetch","attempt":1,"started_at":"2026-12-10T03:00:03.000Z","ended_at":"2026-12-10T03:00:03.000Z","exit":{"kind":"not_started","error":"No such file or directory (os error 2)"}}"#;

/// The text of C12 of 012: the second command of the failed notification, stopped on request.
pub const C12: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"notify_failed.1","attempt":1,"started_at":"2026-12-10T03:01:05.300Z","ended_at":"2026-12-10T03:11:06.000Z","exit":{"kind":"exited","code":143},"stop":"requested"}"#;

/// The member as it stands in the text of X1, for the changes that are made “in the text”.
pub const LOG_STOP_IN_X1: &str = r#""log_stop": "write_failed""#;

/// The four names that are near `log_stop` and that the type does not have (case 16).
pub const NEAR_NAMES: [&str; 4] = ["log", "log_stopped", "logStop", "log_stop_cause"];

/// The sixteen values that `log_stop` of a step result does not read from (case 13). Each is
/// one JSON value, so cases 13 and 19 give the same documents to the reader and to the schema.
pub fn not_a_log_stop() -> Vec<Value> {
    vec![
        json!("disk_full"),
        json!("Write_failed"),
        json!("WRITE_FAILED"),
        json!("write failed"),
        json!("write_failed "),
        json!("timeout"),
        json!("requested"),
        json!("capped"),
        json!(""),
        json!(5),
        json!(0),
        json!(1.5),
        json!(true),
        json!(false),
        json!(["write_failed"]),
        json!([]),
    ]
}

/// The run of the examples.
pub fn run() -> RunId {
    "2026-12-10T03-00-02Z_k7f2".parse().unwrap()
}

/// The key of the step `fetch`.
fn fetch() -> StepKey {
    StepKey::Step(StepId::new("fetch").unwrap())
}

/// The one complete `StepResult` literal of this target. It takes what differs between the
/// values of the test cases; the times are the start and the end.
fn step_result(
    step: StepKey,
    attempt: u32,
    times: (&str, &str),
    exit: Exit,
    stop: Option<StopCause>,
    log_stop: Option<LogStopCause>,
) -> StepResult {
    StepResult {
        format: FormatVersion::V1,
        run_id: run(),
        step,
        attempt,
        started_at: ts(times.0),
        ended_at: ts(times.1),
        exit,
        stop,
        log_stop,
    }
}

/// Attempt 2 of `fetch`, ended by signal 15 after the timeout: E4 and X1.
fn timed_out(log_stop: Option<LogStopCause>) -> StepResult {
    step_result(
        fetch(),
        2,
        ("2026-12-10T03:01:05.300Z", "2026-12-10T03:11:06Z"),
        Exit::Signaled { signal: 15 },
        Some(StopCause::Timeout),
        log_stop,
    )
}

/// Attempt 1 of `fetch`, a command that exited with 0: C10 and X2.
fn exited(log_stop: Option<LogStopCause>) -> StepResult {
    step_result(
        fetch(),
        1,
        ("2026-12-10T03:01:05.300Z", "2026-12-10T03:11:06Z"),
        Exit::Exited { code: 0 },
        None,
        log_stop,
    )
}

/// The value of X1: the value of E4, and the wrapper gave the log up.
pub fn x1() -> StepResult {
    timed_out(Some(LogStopCause::WriteFailed))
}

/// The value of X2: the value of C10, and the wrapper gave the log up.
pub fn x2() -> StepResult {
    exited(Some(LogStopCause::WriteFailed))
}

/// The value of E4: X1 with `log_stop: None`.
pub fn e4() -> StepResult {
    timed_out(None)
}

/// The value of C10: X2 with `log_stop: None`.
pub fn c10() -> StepResult {
    exited(None)
}

/// The value of C11: a command that could not be started.
pub fn c11() -> StepResult {
    step_result(
        fetch(),
        1,
        ("2026-12-10T03:00:03Z", "2026-12-10T03:00:03Z"),
        Exit::NotStarted {
            error: "No such file or directory (os error 2)".to_string(),
        },
        None,
        None,
    )
}

/// The value of C12: the second command of the failed notification, stopped on request.
pub fn c12() -> StepResult {
    step_result(
        StepKey::Entry {
            list: CommandList::NotifyFailed,
            index: 1,
        },
        1,
        ("2026-12-10T03:01:05.300Z", "2026-12-10T03:11:06Z"),
        Exit::Exited { code: 143 },
        Some(StopCause::Requested),
        None,
    )
}
