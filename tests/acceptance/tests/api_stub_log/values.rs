//! The texts of the section “Values” of `tasks/158-api-stub-run-log/test-cases.md`, one constant
//! for each, under the name that the test cases use. A script copied them from that file; none
//! was typed by hand. A workflow file is the text itself, and every other value is its JSON
//! text on one line.
//!
//! No text of this file is a message of `spec.md`, 5.6, and none holds the value of
//! `RUN_LOG_SLACK`.

/// `YL`, the copy of every run: a workflow file of 270 bytes with the hash
/// `sha256:e08d4f5051775c94de866aeddfa8bccab610b11f3c726e9943050345a5d148dc`, with the steps
/// `fetch`, `transform` and `load` and one command of the hook `on_failure`. It names no zone.
pub const YL: &str = "format: 1\nname: portal-export\ndefaults:\n  timeout: 10m\nsteps:\n  - id: fetch\n    run: uv run fetch.py\n  - id: transform\n    needs: [fetch]\n    run: uv run transform.py\n  - id: load\n    needs: [transform]\n    run: uv run load.py\non_failure:\n  - run: ./quarantine_files.sh\n";

/// `UNREAD`, a text that `pero_workflow::parse` refuses.
pub const UNREAD: &str = "format: 1\nname: portal-export\nsteps: [\n";

/// `AW_L`, the record of `portal-export` in `team`, read as `state::AcceptedWorkflow`; its file is `YL`.
pub const AW_L: &str = r##"{"format":1,"space":"team","workflow":"portal-export","version":7,"hash":"sha256:e08d4f5051775c94de866aeddfa8bccab610b11f3c726e9943050345a5d148dc","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"reload","source_root":"/srv/pero/spaces/team/portal","source_file":"/srv/pero/spaces/team/portal/pero/portal-export.yaml"}"##;

/// `AW_S`, the record of `portal-export` in `sandbox`; its file is `YL`.
pub const AW_S: &str = r##"{"format":1,"space":"sandbox","workflow":"portal-export","version":1,"hash":"sha256:e08d4f5051775c94de866aeddfa8bccab610b11f3c726e9943050345a5d148dc","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"carol"},"through":"apply","source_root":"/home/carol/portal"}"##;

/// `PP`, the paused state of `portal-export` in `team`, read as `state::PausedState`.
pub const PP: &str = r##"{"format":1,"space":"team","workflow":"portal-export","paused":true,"changed_at":"2026-12-10T02:30:00.000Z","changed_by":{"kind":"user","name":"carol"}}"##;

/// `J(e1)`, the JSON text of the entry `e1` in an answer.
pub const J_E1: &str = r##"{"kind":"line","at":"2026-12-10T03:00:02.500Z","stream":"out","continued":false,"text":"fetching page 1"}"##;

/// `J(e2)`, the JSON text of the entry `e2` in an answer.
pub const J_E2: &str = r##"{"kind":"line","at":"2026-12-10T03:00:02.731Z","stream":"err","continued":false,"text":"warning: slow response"}"##;

/// `J(e3)`, the JSON text of the entry `e3` in an answer.
pub const J_E3: &str = r##"{"kind":"line","at":"2026-12-10T03:00:03.004Z","stream":"out","continued":false,"text":"done"}"##;

/// `J(e4)`, the JSON text of the entry `e4` in an answer.
pub const J_E4: &str = r##"{"kind":"line","at":"2026-12-10T03:00:04.000Z","stream":"out","continued":false,"text":"fetching page 2"}"##;

/// `J(e5)`, the JSON text of the entry `e5` in an answer.
pub const J_E5: &str = r##"{"kind":"line","at":"2026-12-10T03:00:04.250Z","stream":"out","continued":true,"text":" (retry)"}"##;

/// `J(e6)`, the JSON text of the entry `e6` in an answer.
pub const J_E6: &str = r##"{"kind":"line","at":"2026-12-10T03:00:05.000Z","stream":"err","continued":false,"text":""}"##;

/// `J(e7)`, the JSON text of the entry `e7` in an answer.
pub const J_E7: &str = r##"{"kind":"line","at":"2026-12-10T03:00:06.000Z","stream":"out","continued":false,"text":"bye"}"##;

/// `J(g3)`, the JSON text of the entry `g3` in an answer.
pub const J_G3: &str = r##"{"kind":"gap","at":"2026-12-10T03:00:05.100Z","bytes":86,"lines":2}"##;

/// `J(g4)`, the JSON text of the entry `g4` in an answer.
pub const J_G4: &str = r##"{"kind":"gap","at":"2026-12-10T03:00:06.100Z","bytes":131,"lines":3}"##;

/// `J(gx)`, the JSON text of the entry `gx` in an answer.
pub const J_GX: &str =
    r##"{"kind":"gap","at":"2026-12-10T03:00:05.100Z","bytes":18446744073709551584,"lines":1}"##;

/// `J(x1)`, the JSON text of the entry `x1` in an answer.
pub const J_X1: &str = r##"{"kind":"line","at":"2026-12-10T03:00:02.100Z","stream":"out","continued":false,"text":"\u001b[31mFAILED\u001b[0m\u0007 3 rows\tskipped\r"}"##;

/// `J(x2)`, the JSON text of the entry `x2` in an answer.
pub const J_X2: &str = r##"{"kind":"line","at":"2026-12-10T03:00:02.200Z","stream":"err","continued":false,"text":"  gr\u00f6\u00dfe: 5 \u00b5s \u2713  "}"##;

/// `J(x6)`, the JSON text of the entry `x6` in an answer.
pub const J_X6: &str = r##"{"kind":"line","at":"2026-12-10T03:00:02.600Z","stream":"err","continued":false,"text":"2026-12-10T03:00:09.000Z out fake"}"##;

/// `J(x7)`, the JSON text of the entry `x7` in an answer.
pub const J_X7: &str = r##"{"kind":"line","at":"2026-12-10T03:00:02.700Z","stream":"out","continued":false,"text":"2026-12-10T03:00:09.000Z gap bytes=5 lines=1"}"##;

/// `J(x8)`, the JSON text of the entry `x8` in an answer.
pub const J_X8: &str = r##"{"kind":"line","at":"2026-12-10T03:00:02.800Z","stream":"out","continued":false,"text":"cafe\u0301"}"##;

/// `J(x9)`, the JSON text of the entry `x9` in an answer.
pub const J_X9: &str = r##"{"kind":"line","at":"2026-12-10T03:00:02.900Z","stream":"out","continued":false,"text":"caf\u00e9"}"##;

/// `J(h1)`, the JSON text of the entry `h1` in an answer.
pub const J_H1: &str = r##"{"kind":"line","at":"2026-12-10T03:00:02.500Z","stream":"out","continued":false,"text":"connecting as "}"##;

/// `J(h2)`, the JSON text of the entry `h2` in an answer.
pub const J_H2: &str = r##"{"kind":"line","at":"2026-12-10T03:00:05.500Z","stream":"out","continued":true,"text":"portal-reader"}"##;

/// `X_E1`, the whole answer for the log `E1` of an attempt that has ended: 455 bytes.
pub const X_E1: &str = r##"{"attempt":1,"entries":[{"position":"0","entry":{"kind":"line","at":"2026-12-10T03:00:02.500Z","stream":"out","continued":false,"text":"fetching page 1"}},{"position":"45","entry":{"kind":"line","at":"2026-12-10T03:00:02.731Z","stream":"err","continued":false,"text":"warning: slow response"}},{"position":"97","entry":{"kind":"line","at":"2026-12-10T03:00:03.004Z","stream":"out","continued":false,"text":"done"}}],"next":"131","more":false,"ended":true}"##;

/// `X_NONE`, the answer for a log with no entry: 64 bytes.
pub const X_NONE: &str = r##"{"attempt":1,"entries":[],"next":"0","more":false,"ended":false}"##;

/// `SS_A`, the step states of `run_of(a)` for every attempt `a` that is `A` with a log or
/// without one.
pub const SS_A: &str = r##"[{"format":1,"run_id":"2026-12-10T03-00-00Z_k7f2","step":"fetch","status":"running","attempts":[{"number":1,"started_at":"2026-12-10T03:00:02.000Z"}]}]"##;
