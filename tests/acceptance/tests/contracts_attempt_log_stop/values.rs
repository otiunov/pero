//! The texts of the specification (sections 4.3 and 6) and of the test cases (“Values and
//! texts”), byte for byte. Nothing here is computed: a text is what the specification prints.

/// A0: the attempt of E3 of 012, without the member (specification, 4.3).
pub const A0: &str = r#"{"number":1,"started_at":"2026-12-10T03:00:03.000Z","ended_at":"2026-12-10T03:00:35.250Z","exit_code":2,"reason":"exit_code","process":{"pid":4242,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345"}}"#;

/// A1: A0 with the member (specification, 4.3).
pub const A1: &str = r#"{"number":1,"started_at":"2026-12-10T03:00:03.000Z","ended_at":"2026-12-10T03:00:35.250Z","exit_code":2,"reason":"exit_code","process":{"pid":4242,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345"},"log_stop":"write_failed"}"#;

/// A2: an attempt without a process, whose command exited with 0 and whose log was given up.
pub const A2: &str = r#"{"number":3,"started_at":"2026-12-10T03:30:00.000Z","ended_at":"2026-12-10T03:30:04.000Z","exit_code":0,"log_stop":"write_failed"}"#;

/// A1R: the members of A1 in the opposite order, with the start time in its short form.
pub const A1R: &str = r#"{"log_stop":"write_failed","process":{"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345","pid":4242},"reason":"exit_code","exit_code":2,"ended_at":"2026-12-10T03:00:35.250Z","started_at":"2026-12-10T03:00:03Z","number":1}"#;

/// RUN: an attempt that has not ended and has the member.
pub const RUN: &str =
    r#"{"number":1,"started_at":"2026-12-10T03:00:03.000Z","log_stop":"write_failed"}"#;

/// A0N: A0 with `null` for the member.
pub const A0N: &str = r#"{"number":1,"started_at":"2026-12-10T03:00:03.000Z","ended_at":"2026-12-10T03:00:35.250Z","exit_code":2,"reason":"exit_code","process":{"pid":4242,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345"},"log_stop":null}"#;

/// The text of E3, the step state of example E3 of 012: 709 bytes with the final line feed.
pub const E3: &str = r#"{
  "format": 1,
  "run_id": "2026-12-10T03-00-02Z_k7f2",
  "step": "fetch",
  "status": "waiting_for_retry",
  "retry_at": "2026-12-10T03:01:05.250Z",
  "invocation": {
    "command": "uv run fetch.py",
    "workdir": "/srv/pero/apps/tasks/portal",
    "machine": "etl-1",
    "env": {
      "PATH": "/usr/local/bin:/usr/bin:/bin",
      "PERO_RUN_ID": "2026-12-10T03-00-02Z_k7f2"
    }
  },
  "attempts": [
    {
      "number": 1,
      "started_at": "2026-12-10T03:00:03.000Z",
      "ended_at": "2026-12-10T03:00:35.250Z",
      "exit_code": 2,
      "reason": "exit_code",
      "process": {
        "pid": 4242,
        "start": "linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345"
      }
    }
  ]
}
"#;

/// The text of Y1, E3 with the attempt A1 in the place of A0: 743 bytes with the final line
/// feed.
pub const Y1: &str = r#"{
  "format": 1,
  "run_id": "2026-12-10T03-00-02Z_k7f2",
  "step": "fetch",
  "status": "waiting_for_retry",
  "retry_at": "2026-12-10T03:01:05.250Z",
  "invocation": {
    "command": "uv run fetch.py",
    "workdir": "/srv/pero/apps/tasks/portal",
    "machine": "etl-1",
    "env": {
      "PATH": "/usr/local/bin:/usr/bin:/bin",
      "PERO_RUN_ID": "2026-12-10T03-00-02Z_k7f2"
    }
  },
  "attempts": [
    {
      "number": 1,
      "started_at": "2026-12-10T03:00:03.000Z",
      "ended_at": "2026-12-10T03:00:35.250Z",
      "exit_code": 2,
      "reason": "exit_code",
      "process": {
        "pid": 4242,
        "start": "linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345"
      },
      "log_stop": "write_failed"
    }
  ]
}
"#;

/// The member as the text of Y1 holds it. It occurs once there.
pub const LOG_STOP_IN_Y1: &str = r#""log_stop": "write_failed""#;

/// Y1 in one line, as `serde_json::to_string` gives it.
pub const Y1_LINE: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"fetch","status":"waiting_for_retry","retry_at":"2026-12-10T03:01:05.250Z","invocation":{"command":"uv run fetch.py","workdir":"/srv/pero/apps/tasks/portal","machine":"etl-1","env":{"PATH":"/usr/local/bin:/usr/bin:/bin","PERO_RUN_ID":"2026-12-10T03-00-02Z_k7f2"}},"attempts":[{"number":1,"started_at":"2026-12-10T03:00:03.000Z","ended_at":"2026-12-10T03:00:35.250Z","exit_code":2,"reason":"exit_code","process":{"pid":4242,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345"},"log_stop":"write_failed"}]}"#;

/// Y2 in one line: a step that succeeded at its second attempt, after a first attempt that
/// ran into the timeout and whose log was given up.
pub const Y2_LINE: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","step":"publish","status":"success","invocation":{"command":"uv run publish.py","workdir":"/srv/pero/apps/tasks/portal","machine":"etl-1","env":{}},"attempts":[{"number":1,"started_at":"2026-12-10T03:12:00.000Z","ended_at":"2026-12-10T03:23:00.500Z","signal":9,"reason":"timeout","detail":"the timeout of 10m passed","process":{"pid":5003,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8484051"},"log_stop":"write_failed"},{"number":2,"started_at":"2026-12-10T03:23:10.000Z","ended_at":"2026-12-10T03:24:00.000Z","exit_code":0,"process":{"pid":5010,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8551051"}}]}"#;

/// The copy of the workflow of the seed of section 6: 75 bytes.
pub const COPY: &str =
    "format: 1\nname: log-demo\nsteps:\n  - id: only\n    run: echo\n    timeout: 1m\n";

/// `SHOW`: the request of `run_show`.
pub const SHOW: &str =
    r#"{"space":"team","workflow":"log-demo","run_id":"2026-12-05T00-00-00Z_0000"}"#;

/// `LOG`: the request of `run_log`.
pub const LOG: &str =
    r#"{"space":"team","workflow":"log-demo","run_id":"2026-12-05T00-00-00Z_0000","step":"only"}"#;

/// D1: the answer of `run_show` for the seed of section 6, status 200, 769 bytes.
pub const D1: &str = r#"{"run":{"space":"team","workflow":"log-demo","run_id":"2026-12-05T00-00-00Z_0000","status":"success","started_at":"2026-12-05T00:00:00.000Z","ended_at":"2026-12-05T00:02:00.000Z","cancel_requested":false,"trigger":{"kind":"schedule","scheduled_for":"2026-12-05T00:00:00.000Z"},"started_by":{"kind":"daemon"},"interval":{"start":"2026-12-04T00:00:00.000Z","end":"2026-12-05T00:00:00.000Z"},"workflow_version":1},"workflow_hash":"sha256:90ee4e243b88840c2fd674457c8325c8cb991532586a2b83679db8770b7d2721","run_attempt":1,"params":{},"overridden":[],"vars":{},"requests":[],"steps":[{"step":"only","needs":[],"status":"success","attempts":[{"number":1,"started_at":"2026-12-05T00:00:01.000Z","ended_at":"2026-12-05T00:01:59.000Z","exit_code":0,"log_stop":"write_failed"}]}]}"#;

/// The member with the comma before it, as the one-line texts hold it. D0 is D1 without this
/// text, and the line of A0 is the line of A1 without it.
pub const MEMBER_WITH_COMMA: &str = r#","log_stop":"write_failed""#;

/// The member as the one-line texts hold it. It occurs once in D1.
pub const MEMBER: &str = r#""log_stop":"write_failed""#;

/// L: the answer of `run_log` for the request `LOG`, status 200, the same for both seeds.
pub const L: &str = r#"{"attempt":1,"entries":[{"position":"0","entry":{"kind":"line","at":"2026-12-05T00:00:02.000Z","stream":"out","continued":false,"text":"first"}},{"position":"35","entry":{"kind":"line","at":"2026-12-05T00:00:03.000Z","stream":"err","continued":false,"text":"second"}}],"next":"71","more":false,"ended":true}"#;

/// D2: the answer of `run_show` for the seed of D2, status 200: a running attempt with the
/// member.
pub const D2: &str = r#"{"run":{"space":"team","workflow":"log-demo","run_id":"2026-12-05T00-00-00Z_0000","status":"running","started_at":"2026-12-05T00:00:00.000Z","cancel_requested":false,"trigger":{"kind":"schedule","scheduled_for":"2026-12-05T00:00:00.000Z"},"started_by":{"kind":"daemon"},"interval":{"start":"2026-12-04T00:00:00.000Z","end":"2026-12-05T00:00:00.000Z"},"workflow_version":1},"workflow_hash":"sha256:90ee4e243b88840c2fd674457c8325c8cb991532586a2b83679db8770b7d2721","run_attempt":1,"params":{},"overridden":[],"vars":{},"requests":[],"steps":[{"step":"only","needs":[],"status":"running","attempts":[{"number":1,"started_at":"2026-12-05T00:00:01.000Z","log_stop":"write_failed"}]}]}"#;

/// The four names of R6: members that an attempt does not have, near the new one.
pub const NEAR_NAMES: [&str; 4] = ["log", "log_stopped", "logStop", "log_stop_cause"];

/// The nine names: the members of an attempt.
pub const NINE_NAMES: [&str; 9] = [
    "number",
    "started_at",
    "ended_at",
    "exit_code",
    "signal",
    "reason",
    "detail",
    "process",
    "log_stop",
];

/// The seven run commands of S4.
pub const RUN_COMMANDS: [&str; 7] = [
    "run_list",
    "run_show",
    "run_log",
    "run_start",
    "run_rerun",
    "run_resume",
    "run_cancel",
];
