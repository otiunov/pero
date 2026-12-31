//! The texts of the specification (sections 4.2 and 6) and of the test cases (“Values and
//! texts”), byte for byte. Nothing here is computed: a text is what the specification prints.
//!
//! “The text of X” is what `to_json` gives, indented and with one line feed at its end. “The
//! line of X” is what `serde_json::to_string` gives.
//!
//! No text of this file holds the raw character U+202E: T3 and the member of X3 are written
//! with the escapes of section 6.

/// The source root of X1: the source of a folder-managed space.
pub const X1_ROOT: &str = "/srv/pero/spaces/team/portal";

/// The source root of X2: the clone path that an apply sent.
pub const X2_ROOT: &str = "/home/alice/src/portal";

/// The text of E1, example E1 of 012: 753 bytes with the final line feed.
pub const E1: &str = r#"{
  "format": 1,
  "run_id": "2026-12-10T03-00-02Z_k7f2",
  "space": "team",
  "workflow": "portal-export",
  "workflow_version": 7,
  "workflow_hash": "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
  "trigger": {
    "kind": "schedule",
    "scheduled_for": "2026-12-10T03:00:00.000Z"
  },
  "started_by": {
    "kind": "daemon"
  },
  "started_at": "2026-12-10T03:00:02.417Z",
  "interval": {
    "start": "2026-12-09T03:00:00.000Z",
    "end": "2026-12-10T03:00:00.000Z"
  },
  "run_attempt": 1,
  "params": {
    "full_refresh": false,
    "limit": 250,
    "region": "eu"
  },
  "overridden": [
    "limit",
    "region"
  ],
  "vars": {
    "BUCKET": "exports",
    "PORTAL_API_URL": "https://portal.example/api"
  }
}
"#;

/// The text of X1, E1 with the source root `X1_ROOT`: 802 bytes with the final line feed.
pub const X1: &str = r#"{
  "format": 1,
  "run_id": "2026-12-10T03-00-02Z_k7f2",
  "space": "team",
  "workflow": "portal-export",
  "workflow_version": 7,
  "workflow_hash": "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
  "trigger": {
    "kind": "schedule",
    "scheduled_for": "2026-12-10T03:00:00.000Z"
  },
  "started_by": {
    "kind": "daemon"
  },
  "started_at": "2026-12-10T03:00:02.417Z",
  "interval": {
    "start": "2026-12-09T03:00:00.000Z",
    "end": "2026-12-10T03:00:00.000Z"
  },
  "run_attempt": 1,
  "params": {
    "full_refresh": false,
    "limit": 250,
    "region": "eu"
  },
  "overridden": [
    "limit",
    "region"
  ],
  "vars": {
    "BUCKET": "exports",
    "PORTAL_API_URL": "https://portal.example/api"
  },
  "source_root": "/srv/pero/spaces/team/portal"
}
"#;

/// The line of X1: 652 bytes.
pub const X1_LINE: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","workflow_version":7,"workflow_hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","trigger":{"kind":"schedule","scheduled_for":"2026-12-10T03:00:00.000Z"},"started_by":{"kind":"daemon"},"started_at":"2026-12-10T03:00:02.417Z","interval":{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"},"run_attempt":1,"params":{"full_refresh":false,"limit":250,"region":"eu"},"overridden":["limit","region"],"vars":{"BUCKET":"exports","PORTAL_API_URL":"https://portal.example/api"},"source_root":"/srv/pero/spaces/team/portal"}"#;

/// The line of C3, example C3 of 012, a manual run by `alice` with no parameters and no
/// variables: 449 bytes.
pub const C3_LINE: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","workflow_version":7,"workflow_hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"alice"},"started_at":"2026-12-10T03:00:02.417Z","interval":{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"},"run_attempt":1,"params":{},"overridden":[],"vars":{}}"#;

/// The line of X2, C3 with the source root `X2_ROOT`: 488 bytes.
pub const X2_LINE: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","workflow_version":7,"workflow_hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"alice"},"started_at":"2026-12-10T03:00:02.417Z","interval":{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"},"run_attempt":1,"params":{},"overridden":[],"vars":{},"source_root":"/home/alice/src/portal"}"#;

/// The text of X2: 589 bytes with the final line feed.
pub const X2: &str = r#"{
  "format": 1,
  "run_id": "2026-12-10T03-00-02Z_k7f2",
  "space": "team",
  "workflow": "portal-export",
  "workflow_version": 7,
  "workflow_hash": "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
  "trigger": {
    "kind": "manual"
  },
  "started_by": {
    "kind": "user",
    "name": "alice"
  },
  "started_at": "2026-12-10T03:00:02.417Z",
  "interval": {
    "start": "2026-12-09T03:00:00.000Z",
    "end": "2026-12-10T03:00:00.000Z"
  },
  "run_attempt": 1,
  "params": {},
  "overridden": [],
  "vars": {},
  "source_root": "/home/alice/src/portal"
}
"#;

/// The member of X2 as its line holds it, with the comma before it. The line of C3 is the line
/// of X2 without this text.
pub const X2_MEMBER_WITH_COMMA: &str = r#","source_root":"/home/alice/src/portal""#;

/// The member of X2 as its line holds it. It occurs once there.
pub const X2_MEMBER: &str = r#""source_root":"/home/alice/src/portal""#;

/// The end of the text of X2 from the comma after `"vars": {}` to the end of the line of the
/// member. The text of C3 is the text of X2 without it.
pub const X2_MEMBER_LINE_WITH_COMMA: &str = ",\n  \"source_root\": \"/home/alice/src/portal\"";

/// T3: a text of 30 characters and 39 bytes with two control characters, an escape character,
/// a format character, letters outside ASCII, a quotation mark and a backslash.
pub const T3: &str = "/home/zo\u{eb}/\u{30c7}\u{30fc}\u{30bf}/a\tb\nc\u{1b}[31m\u{202e}d\"e\\f";

/// The member of X3 as `serde_json::to_string` writes it: 64 bytes.
pub const X3_MEMBER: &str = "\"source_root\":\"/home/zo\u{eb}/\u{30c7}\u{30fc}\u{30bf}/a\\tb\\nc\\u001b[31m\u{202e}d\\\"e\\\\f\"";

/// The member of X3 as `to_json` writes it, with one space after its colon: 65 bytes.
pub const X3_MEMBER_INDENTED: &str = "\"source_root\": \"/home/zo\u{eb}/\u{30c7}\u{30fc}\u{30bf}/a\\tb\\nc\\u001b[31m\u{202e}d\\\"e\\\\f\"";

/// The member of X3A, the value of X3 in ASCII only: 80 bytes. The backslashes are part of
/// the text.
pub const X3A_MEMBER: &str =
    r#""source_root":"/home/zo\u00eb/\u30c7\u30fc\u30bf/a\tb\nc\u001b[31m\u202ed\"e\\f""#;

/// X3A, X3 in ASCII only: 530 bytes.
pub const X3A: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","workflow_version":7,"workflow_hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"alice"},"started_at":"2026-12-10T03:00:02.417Z","interval":{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"},"run_attempt":1,"params":{},"overridden":[],"vars":{},"source_root":"/home/zo\u00eb/\u30c7\u30fc\u30bf/a\tb\nc\u001b[31m\u202ed\"e\\f"}"#;

/// X2N, X2 with `null` for the member: 468 bytes.
pub const X2N: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","workflow_version":7,"workflow_hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"alice"},"started_at":"2026-12-10T03:00:02.417Z","interval":{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"},"run_attempt":1,"params":{},"overridden":[],"vars":{},"source_root":null}"#;

/// X2W, X2 with a number for the member: 465 bytes.
pub const X2W: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","workflow_version":7,"workflow_hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"alice"},"started_at":"2026-12-10T03:00:02.417Z","interval":{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"},"run_attempt":1,"params":{},"overridden":[],"vars":{},"source_root":5}"#;

/// X2F, X2 with the member first, before `format`: 488 bytes.
pub const X2F: &str = r#"{"source_root":"/home/alice/src/portal","format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","workflow_version":7,"workflow_hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"alice"},"started_at":"2026-12-10T03:00:02.417Z","interval":{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"},"run_attempt":1,"params":{},"overridden":[],"vars":{}}"#;

/// X2M, X2 with the member in the middle, before `trigger`: 488 bytes.
pub const X2M: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","workflow_version":7,"workflow_hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","source_root":"/home/alice/src/portal","trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"alice"},"started_at":"2026-12-10T03:00:02.417Z","interval":{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"},"run_attempt":1,"params":{},"overridden":[],"vars":{}}"#;

/// The line of C1, example C1 of 012: the run state of the run of C3, queued.
pub const C1: &str = r#"{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","status":"queued","started_at":"2026-12-10T03:00:02.417Z","requests":[]}"#;

/// The workflow of section 6: seven lines, each with its line feed. Its one step has a working
/// directory that starts with `./`.
pub const YAML: &str = "format: 1\nname: portal-export\nsteps:\n  - id: fetch\n    workdir: ./loader\n    run: echo hi\n    timeout: 1m\n";

/// D: the answer of `run_show` for the run of C3, running, status 200: 575 bytes.
pub const D: &str = r#"{"run":{"space":"team","workflow":"portal-export","run_id":"2026-12-10T03-00-02Z_k7f2","status":"running","started_at":"2026-12-10T03:00:02.417Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"alice"},"interval":{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"},"workflow_version":7},"workflow_hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","run_attempt":1,"params":{},"overridden":[],"vars":{},"requests":[],"steps":[{"step":"fetch","needs":[],"status":"waiting","attempts":[]}]}"#;

/// The name of the member.
pub const MEMBER: &str = "source_root";

/// The fourteen members that a run context must name (S1).
pub const REQUIRED: [&str; 14] = [
    "format",
    "run_id",
    "space",
    "workflow",
    "workflow_version",
    "workflow_hash",
    "trigger",
    "started_by",
    "started_at",
    "interval",
    "run_attempt",
    "params",
    "overridden",
    "vars",
];

/// The six names of R8: members that a run context does not have, near the new one.
pub const NEAR_NAMES: [&str; 6] = [
    "sourceRoot",
    "source",
    "source_roots",
    "root",
    "source_file",
    "workdir",
];

/// The seven run commands of S3.
pub const RUN_COMMANDS: [&str; 7] = [
    "run_list",
    "run_show",
    "run_log",
    "run_start",
    "run_rerun",
    "run_resume",
    "run_cancel",
];
