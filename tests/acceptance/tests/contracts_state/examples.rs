//! The values of the examples E1 to E9 and C1 to C20 (specification, section 7), built as
//! struct literals, and what the tests need to know about each of the nine documents.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;

use pero_contracts::state::{
    AcceptedThrough, AcceptedWorkflow, ActiveRunMarker, Actor, Attempt, AuditEvent, AuditRecord,
    CommandList, Exit, FailureReason, Invocation, LastInterval, NotRunReason, PausedState,
    ProcessRef, RunContext, RunRequest, RunRequestKind, RunState, RunStatus, StateFile, StepKey,
    StepResult, StepState, StepStatus, StopCause, Trigger,
};
use pero_contracts::{
    ContentHash, FormatVersion, Interval, RunId, SpaceName, StepId, WorkflowName,
};
use serde_json::{Value, json};

use crate::support::ts;
use crate::texts;

/// One of the nine documents of statement F1, with its own example.
pub trait Document: StateFile + Debug + Clone + PartialEq {
    /// The text of the example of this document: one of E1 to E9, with its line feed.
    const TEXT: &'static str;
    /// The required members, in the order written (statement D1).
    const REQUIRED: &'static [&'static str];
    /// The optional members (statement D1).
    const OPTIONAL: &'static [&'static str];
    /// The value of that example.
    fn example() -> Self;
    /// Sets the field `format`.
    fn set_format(&mut self, format: FormatVersion);
}

macro_rules! document {
    ($type:ty, $text:expr, $example:path, [$($required:literal),*], [$($optional:literal),*]) => {
        impl Document for $type {
            const TEXT: &'static str = $text;
            const REQUIRED: &'static [&'static str] = &[$($required),*];
            const OPTIONAL: &'static [&'static str] = &[$($optional),*];

            fn example() -> Self {
                $example()
            }

            fn set_format(&mut self, format: FormatVersion) {
                self.format = format;
            }
        }
    };
}

document!(
    RunContext,
    texts::E1,
    e1,
    [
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
        "vars"
    ],
    ["source_root"]
);
document!(
    RunState,
    texts::E2,
    e2,
    [
        "format",
        "run_id",
        "space",
        "workflow",
        "status",
        "started_at",
        "requests"
    ],
    ["ended_at"]
);
document!(
    StepState,
    texts::E3,
    e3,
    ["format", "run_id", "step", "status", "attempts"],
    ["not_run", "reused_from", "retry_at", "invocation"]
);
document!(
    StepResult,
    texts::E4,
    e4,
    [
        "format",
        "run_id",
        "step",
        "attempt",
        "started_at",
        "ended_at",
        "exit"
    ],
    ["stop", "log_stop"]
);
document!(
    ActiveRunMarker,
    texts::E5,
    e5,
    ["format", "space", "workflow", "run_id"],
    []
);
document!(
    LastInterval,
    texts::E6,
    e6,
    ["format", "space", "workflow", "interval"],
    []
);
document!(
    PausedState,
    texts::E7,
    e7,
    [
        "format",
        "space",
        "workflow",
        "paused",
        "changed_at",
        "changed_by"
    ],
    []
);
document!(
    AcceptedWorkflow,
    texts::E8,
    e8,
    [
        "format",
        "space",
        "workflow",
        "version",
        "hash",
        "accepted_at",
        "accepted_by",
        "through"
    ],
    ["source_root", "source_file"]
);
document!(
    AuditRecord,
    texts::E9,
    e9,
    ["format", "at", "by", "space", "workflow", "event"],
    []
);

/// Calls the generic function `$check::<T>()` for each of the nine documents.
macro_rules! for_each_document {
    ($check:ident) => {{
        $check::<pero_contracts::state::RunContext>();
        $check::<pero_contracts::state::RunState>();
        $check::<pero_contracts::state::StepState>();
        $check::<pero_contracts::state::StepResult>();
        $check::<pero_contracts::state::ActiveRunMarker>();
        $check::<pero_contracts::state::LastInterval>();
        $check::<pero_contracts::state::PausedState>();
        $check::<pero_contracts::state::AcceptedWorkflow>();
        $check::<pero_contracts::state::AuditRecord>();
    }};
}
pub(crate) use for_each_document;

/// Calls the generic function `$check(name, &value, text)` for each of E1 to E9.
macro_rules! for_each_e_example {
    ($check:ident) => {{
        $check("E1", &$crate::examples::e1(), $crate::texts::E1);
        $check("E2", &$crate::examples::e2(), $crate::texts::E2);
        $check("E3", &$crate::examples::e3(), $crate::texts::E3);
        $check("E4", &$crate::examples::e4(), $crate::texts::E4);
        $check("E5", &$crate::examples::e5(), $crate::texts::E5);
        $check("E6", &$crate::examples::e6(), $crate::texts::E6);
        $check("E7", &$crate::examples::e7(), $crate::texts::E7);
        $check("E8", &$crate::examples::e8(), $crate::texts::E8);
        $check("E9", &$crate::examples::e9(), $crate::texts::E9);
    }};
}
pub(crate) use for_each_e_example;

/// Calls the generic function `$check(name, &value, text)` for each of C1 to C20.
macro_rules! for_each_c_example {
    ($check:ident) => {{
        $check("C1", &$crate::examples::c1(), $crate::texts::C1);
        $check("C2", &$crate::examples::c2(), $crate::texts::C2);
        $check("C3", &$crate::examples::c3(), $crate::texts::C3);
        $check("C4", &$crate::examples::c4(), $crate::texts::C4);
        $check("C5", &$crate::examples::c5(), $crate::texts::C5);
        $check("C6", &$crate::examples::c6(), $crate::texts::C6);
        $check("C7", &$crate::examples::c7(), $crate::texts::C7);
        $check("C8", &$crate::examples::c8(), $crate::texts::C8);
        $check("C9", &$crate::examples::c9(), $crate::texts::C9);
        $check("C10", &$crate::examples::c10(), $crate::texts::C10);
        $check("C11", &$crate::examples::c11(), $crate::texts::C11);
        $check("C12", &$crate::examples::c12(), $crate::texts::C12);
        $check("C13", &$crate::examples::c13(), $crate::texts::C13);
        $check("C14", &$crate::examples::c14(), $crate::texts::C14);
        $check("C15", &$crate::examples::c15(), $crate::texts::C15);
        $check("C16", &$crate::examples::c16(), $crate::texts::C16);
        $check("C17", &$crate::examples::c17(), $crate::texts::C17);
        $check("C18", &$crate::examples::c18(), $crate::texts::C18);
        $check("C19", &$crate::examples::c19(), $crate::texts::C19);
        $check("C20", &$crate::examples::c20(), $crate::texts::C20);
    }};
}
pub(crate) use for_each_c_example;

/// The start of a process in the examples: the form that the 014 design gives on Linux.
/// The contract takes any text.
fn process(pid: u32, ticks: &str) -> ProcessRef {
    ProcessRef {
        pid,
        start: format!("linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:{ticks}"),
    }
}

/// The run of the examples.
pub fn run() -> RunId {
    "2026-12-10T03-00-02Z_k7f2".parse().unwrap()
}

/// The run that the rerun and the reused step of the examples are based on.
pub fn old_run() -> RunId {
    "2026-12-09T03-00-01Z_ab12".parse().unwrap()
}

pub fn space(name: &str) -> SpaceName {
    SpaceName::new(name).unwrap()
}

pub fn workflow(name: &str) -> WorkflowName {
    WorkflowName::new(name).unwrap()
}

pub fn step_id(id: &str) -> StepId {
    StepId::new(id).unwrap()
}

/// The key of a step of the workflow.
pub fn step(id: &str) -> StepKey {
    StepKey::Step(step_id(id))
}

pub fn hash() -> ContentHash {
    ContentHash::of(b"abc")
}

pub fn alice() -> Actor {
    Actor::User {
        name: "alice".to_string(),
    }
}

/// The interval of the examples: the day that ends at the scheduled time.
pub fn day() -> Interval {
    Interval::new(ts("2026-12-09T03:00:00Z"), ts("2026-12-10T03:00:00Z")).unwrap()
}

/// The rerun trigger of C2, C17 and of the table in V4.
pub fn rerun() -> Trigger {
    Trigger::Rerun {
        based_on: old_run(),
        from_step: step_id("transform"),
    }
}

/// E1, a `RunContext`.
pub fn e1() -> RunContext {
    e1_filled(false)
}

/// The value of E1, with `params`, `vars` and `overridden` filled in ascending or in
/// descending order of the keys (case 7).
pub fn e1_filled(descending: bool) -> RunContext {
    let mut param_entries = vec![
        ("full_refresh", json!(false)),
        ("limit", json!(250)),
        ("region", json!("eu")),
    ];
    let mut overridden_names = vec!["limit", "region"];
    let mut var_entries = vec![
        ("BUCKET", "exports"),
        ("PORTAL_API_URL", "https://portal.example/api"),
    ];
    if descending {
        param_entries.reverse();
        overridden_names.reverse();
        var_entries.reverse();
    }

    let mut params: BTreeMap<String, Value> = BTreeMap::new();
    for (name, value) in param_entries {
        params.insert(name.to_string(), value);
    }
    let mut overridden: BTreeSet<String> = BTreeSet::new();
    for name in overridden_names {
        overridden.insert(name.to_string());
    }
    let mut vars: BTreeMap<String, String> = BTreeMap::new();
    for (key, value) in var_entries {
        vars.insert(key.to_string(), value.to_string());
    }

    RunContext {
        format: FormatVersion::V1,
        run_id: run(),
        space: space("team"),
        workflow: workflow("portal-export"),
        workflow_version: 7,
        workflow_hash: hash(),
        trigger: Trigger::Schedule {
            scheduled_for: ts("2026-12-10T03:00:00Z"),
        },
        started_by: Actor::Daemon,
        started_at: ts("2026-12-10T03:00:02.417Z"),
        interval: day(),
        run_attempt: 1,
        params,
        overridden,
        vars,
        source_root: None,
    }
}

/// E2, a `RunState`.
pub fn e2() -> RunState {
    RunState {
        format: FormatVersion::V1,
        run_id: run(),
        space: space("team"),
        workflow: workflow("portal-export"),
        status: RunStatus::Cancelled,
        started_at: ts("2026-12-10T03:00:02.417Z"),
        ended_at: Some(ts("2026-12-10T03:07:11Z")),
        requests: vec![RunRequest {
            kind: RunRequestKind::Cancel,
            by: alice(),
            at: ts("2026-12-10T03:06:10Z"),
        }],
    }
}

/// E3, a `StepState` with the key `StepKey::Step` of `fetch`.
pub fn e3() -> StepState {
    e3_filled(false)
}

/// The value of E3, with `env` filled in ascending or in descending order of the keys
/// (case 7).
pub fn e3_filled(descending: bool) -> StepState {
    let mut entries = vec![
        ("PATH", "/usr/local/bin:/usr/bin:/bin"),
        ("PERO_RUN_ID", "2026-12-10T03-00-02Z_k7f2"),
    ];
    if descending {
        entries.reverse();
    }
    let mut env: BTreeMap<String, String> = BTreeMap::new();
    for (key, value) in entries {
        env.insert(key.to_string(), value.to_string());
    }

    StepState {
        format: FormatVersion::V1,
        run_id: run(),
        step: step("fetch"),
        status: StepStatus::WaitingForRetry,
        not_run: None,
        reused_from: None,
        retry_at: Some(ts("2026-12-10T03:01:05.250Z")),
        invocation: Some(Invocation {
            command: "uv run fetch.py".to_string(),
            workdir: "/srv/pero/apps/tasks/portal".to_string(),
            machine: "etl-1".to_string(),
            env,
        }),
        attempts: vec![Attempt {
            number: 1,
            started_at: ts("2026-12-10T03:00:03Z"),
            ended_at: Some(ts("2026-12-10T03:00:35.250Z")),
            exit_code: Some(2),
            signal: None,
            reason: Some(FailureReason::ExitCode),
            detail: None,
            process: Some(process(4242, "8412345")),
            log_stop: None,
        }],
    }
}

/// E4, a `StepResult`.
pub fn e4() -> StepResult {
    StepResult {
        format: FormatVersion::V1,
        run_id: run(),
        step: step("fetch"),
        attempt: 2,
        started_at: ts("2026-12-10T03:01:05.300Z"),
        ended_at: ts("2026-12-10T03:11:06Z"),
        exit: Exit::Signaled { signal: 15 },
        stop: Some(StopCause::Timeout),
        log_stop: None,
    }
}

/// E5, an `ActiveRunMarker`.
pub fn e5() -> ActiveRunMarker {
    ActiveRunMarker {
        format: FormatVersion::V1,
        space: space("team"),
        workflow: workflow("portal-export"),
        run_id: run(),
    }
}

/// E6, a `LastInterval`.
pub fn e6() -> LastInterval {
    LastInterval {
        format: FormatVersion::V1,
        space: space("team"),
        workflow: workflow("portal-export"),
        interval: day(),
    }
}

/// E7, a `PausedState`.
pub fn e7() -> PausedState {
    PausedState {
        format: FormatVersion::V1,
        space: space("team"),
        workflow: workflow("portal-export"),
        paused: true,
        changed_at: ts("2026-12-10T09:30:00Z"),
        changed_by: alice(),
    }
}

/// E8, an `AcceptedWorkflow`.
pub fn e8() -> AcceptedWorkflow {
    AcceptedWorkflow {
        format: FormatVersion::V1,
        space: space("team"),
        workflow: workflow("portal-export"),
        version: 7,
        hash: hash(),
        accepted_at: ts("2026-12-08T14:00:00Z"),
        accepted_by: Actor::Daemon,
        through: AcceptedThrough::Reload,
        source_root: Some("/srv/pero/spaces/team/portal".to_string()),
        source_file: Some("/srv/pero/spaces/team/portal/pero/portal-export.yaml".to_string()),
    }
}

/// E9, an `AuditRecord`, in the space `sandbox`.
pub fn e9() -> AuditRecord {
    audit(
        alice(),
        AuditEvent::WorkflowAccepted {
            version: 3,
            hash: hash(),
            through: AcceptedThrough::Apply,
        },
    )
}

/// An `AuditRecord` of the examples: all of them have the same time, space and workflow.
fn audit(by: Actor, event: AuditEvent) -> AuditRecord {
    AuditRecord {
        format: FormatVersion::V1,
        at: ts("2026-12-08T14:00:00Z"),
        by,
        space: space("sandbox"),
        workflow: workflow("portal-export"),
        event,
    }
}

/// C1, a `RunState` that is queued.
pub fn c1() -> RunState {
    RunState {
        format: FormatVersion::V1,
        run_id: run(),
        space: space("team"),
        workflow: workflow("portal-export"),
        status: RunStatus::Queued,
        started_at: ts("2026-12-10T03:00:02.417Z"),
        ended_at: None,
        requests: Vec::new(),
    }
}

/// A `RunContext` started by alice, with no parameters and no variables: C2 and C3.
fn bare_context(trigger: Trigger, run_attempt: u32) -> RunContext {
    RunContext {
        format: FormatVersion::V1,
        run_id: run(),
        space: space("team"),
        workflow: workflow("portal-export"),
        workflow_version: 7,
        workflow_hash: hash(),
        trigger,
        started_by: alice(),
        started_at: ts("2026-12-10T03:00:02.417Z"),
        interval: day(),
        run_attempt,
        params: BTreeMap::new(),
        overridden: BTreeSet::new(),
        vars: BTreeMap::new(),
        source_root: None,
    }
}

/// C2, a `RunContext` of a rerun, with no parameters and no variables.
pub fn c2() -> RunContext {
    bare_context(rerun(), 2)
}

/// C3, a `RunContext` of a manual run.
pub fn c3() -> RunContext {
    bare_context(Trigger::Manual, 1)
}

/// A `StepState` of the step `publish` with nothing but its status: the base of C4 to C7.
fn bare_step(status: StepStatus) -> StepState {
    StepState {
        format: FormatVersion::V1,
        run_id: run(),
        step: step("publish"),
        status,
        not_run: None,
        reused_from: None,
        retry_at: None,
        invocation: None,
        attempts: Vec::new(),
    }
}

/// C4, a `StepState` that waits.
pub fn c4() -> StepState {
    bare_step(StepStatus::Waiting)
}

/// C5, a `StepState` not run after a failed step.
pub fn c5() -> StepState {
    StepState {
        not_run: Some(NotRunReason::StepFailed {
            step: step_id("fetch"),
        }),
        ..bare_step(StepStatus::NotRun)
    }
}

/// C6, a `StepState` not run after a cancel.
pub fn c6() -> StepState {
    StepState {
        not_run: Some(NotRunReason::Cancelled),
        ..bare_step(StepStatus::NotRun)
    }
}

/// C7, a `StepState` that is reused.
pub fn c7() -> StepState {
    StepState {
        reused_from: Some(old_run()),
        ..bare_step(StepStatus::Reused)
    }
}

/// An attempt that started at `started_at` and has nothing else.
fn attempt(number: u32, started_at: &str) -> Attempt {
    Attempt {
        number,
        started_at: ts(started_at),
        ended_at: None,
        exit_code: None,
        signal: None,
        reason: None,
        detail: None,
        process: None,
        log_stop: None,
    }
}

/// C8, a `StepState` of the first command of the failure hook, with a lost attempt and a
/// successful one.
pub fn c8() -> StepState {
    StepState {
        step: StepKey::Entry {
            list: CommandList::OnFailure,
            index: 0,
        },
        invocation: Some(Invocation {
            command: "./quarantine_files.sh".to_string(),
            workdir: "/srv/pero/apps/hooks".to_string(),
            machine: "etl-1".to_string(),
            env: BTreeMap::new(),
        }),
        attempts: vec![
            Attempt {
                ended_at: Some(ts("2026-12-10T03:15:00Z")),
                reason: Some(FailureReason::Lost),
                detail: Some("the process is gone and left no result".to_string()),
                process: Some(process(5001, "8484045")),
                ..attempt(1, "2026-12-10T03:12:00Z")
            },
            Attempt {
                ended_at: Some(ts("2026-12-10T03:15:02Z")),
                exit_code: Some(0),
                process: Some(process(5002, "8502145")),
                ..attempt(2, "2026-12-10T03:15:01Z")
            },
        ],
        ..bare_step(StepStatus::Success)
    }
}

/// What the step `publish` was started with in C9 and C20.
fn publish_invocation() -> Invocation {
    Invocation {
        command: "uv run publish.py".to_string(),
        workdir: "/srv/pero/apps/tasks/portal".to_string(),
        machine: "etl-1".to_string(),
        env: BTreeMap::new(),
    }
}

/// C9, a `StepState` that runs.
pub fn c9() -> StepState {
    StepState {
        invocation: Some(publish_invocation()),
        attempts: vec![Attempt {
            process: Some(process(5003, "8484051")),
            ..attempt(1, "2026-12-10T03:12:00Z")
        }],
        ..bare_step(StepStatus::Running)
    }
}

/// C10, a `StepResult` of a command that exited with 0.
pub fn c10() -> StepResult {
    StepResult {
        format: FormatVersion::V1,
        run_id: run(),
        step: step("fetch"),
        attempt: 1,
        started_at: ts("2026-12-10T03:01:05.300Z"),
        ended_at: ts("2026-12-10T03:11:06Z"),
        exit: Exit::Exited { code: 0 },
        stop: None,
        log_stop: None,
    }
}

/// C11, a `StepResult` of a command that could not be started.
pub fn c11() -> StepResult {
    StepResult {
        format: FormatVersion::V1,
        run_id: run(),
        step: step("fetch"),
        attempt: 1,
        started_at: ts("2026-12-10T03:00:03Z"),
        ended_at: ts("2026-12-10T03:00:03Z"),
        exit: Exit::NotStarted {
            error: "No such file or directory (os error 2)".to_string(),
        },
        stop: None,
        log_stop: None,
    }
}

/// C12, a `StepResult` of the second command of the failed notification, stopped on request.
pub fn c12() -> StepResult {
    StepResult {
        format: FormatVersion::V1,
        run_id: run(),
        step: StepKey::Entry {
            list: CommandList::NotifyFailed,
            index: 1,
        },
        attempt: 1,
        started_at: ts("2026-12-10T03:01:05.300Z"),
        ended_at: ts("2026-12-10T03:11:06Z"),
        exit: Exit::Exited { code: 143 },
        stop: Some(StopCause::Requested),
        log_stop: None,
    }
}

/// C13, a `PausedState` after a resume.
pub fn c13() -> PausedState {
    PausedState {
        paused: false,
        ..e7()
    }
}

/// C14, an `AcceptedWorkflow` of a built-in definition.
pub fn c14() -> AcceptedWorkflow {
    AcceptedWorkflow {
        format: FormatVersion::V1,
        space: space("system"),
        workflow: workflow("prune"),
        version: 1,
        hash: hash(),
        accepted_at: ts("2026-12-08T14:00:00Z"),
        accepted_by: Actor::Daemon,
        through: AcceptedThrough::BuiltIn,
        source_root: None,
        source_file: None,
    }
}

/// C15, an `AcceptedWorkflow` that was applied.
pub fn c15() -> AcceptedWorkflow {
    AcceptedWorkflow {
        format: FormatVersion::V1,
        space: space("team"),
        workflow: workflow("portal-export"),
        version: 7,
        hash: hash(),
        accepted_at: ts("2026-12-08T14:00:00Z"),
        accepted_by: alice(),
        through: AcceptedThrough::Apply,
        source_root: Some("/home/alice/src/portal".to_string()),
        source_file: None,
    }
}

/// C16, an `AuditRecord` of a scheduled run.
pub fn c16() -> AuditRecord {
    audit(
        Actor::Daemon,
        AuditEvent::RunStarted {
            run_id: run(),
            trigger: Trigger::Schedule {
                scheduled_for: ts("2026-12-10T03:00:00Z"),
            },
        },
    )
}

/// C17, an `AuditRecord` of a rerun.
pub fn c17() -> AuditRecord {
    audit(
        alice(),
        AuditEvent::RunStarted {
            run_id: run(),
            trigger: rerun(),
        },
    )
}

/// C18, an `AuditRecord` of a deleted workflow.
pub fn c18() -> AuditRecord {
    audit(alice(), AuditEvent::WorkflowDeleted { version: 3 })
}

/// C19, a `RunState` that runs again after a resume.
pub fn c19() -> RunState {
    RunState {
        status: RunStatus::Running,
        requests: vec![RunRequest {
            kind: RunRequestKind::Resume,
            by: alice(),
            at: ts("2026-12-10T03:06:10Z"),
        }],
        ..c1()
    }
}

/// C20, a `StepState` that failed on its timeout: the one attempt was ended by a signal
/// and has no `exit_code`.
pub fn c20() -> StepState {
    StepState {
        invocation: Some(publish_invocation()),
        attempts: vec![Attempt {
            ended_at: Some(ts("2026-12-10T03:23:00.500Z")),
            signal: Some(9),
            reason: Some(FailureReason::Timeout),
            detail: Some("the timeout of 10m passed".to_string()),
            process: Some(process(5003, "8484051")),
            ..attempt(1, "2026-12-10T03:12:00Z")
        }],
        ..bare_step(StepStatus::Failed)
    }
}
