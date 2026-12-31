//! The values of the specification (section 6): the attempts A0, A1 and A2 and the step
//! states E3, Y1 and Y2, and the sixteen values that are no value of the member.
//!
//! The one complete struct literal of `Attempt` of this target is in `a1`. Every other attempt
//! is built from it with `..`, so a later member of the type changes one line here.

use std::collections::BTreeMap;

use pero_contracts::FormatVersion;
use pero_contracts::state::{
    Attempt, FailureReason, Invocation, LogStopCause, ProcessRef, StepKey, StepState, StepStatus,
};
use serde_json::{Value, json};

use crate::support::ts;

/// A process of the examples: its start is the boot id of the examples and this counter.
fn process(pid: u32, counter: &str) -> ProcessRef {
    ProcessRef {
        pid,
        start: format!("linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:{counter}"),
    }
}

/// A1: the attempt of E3 of 012 with the member. The literal names the nine members of an
/// attempt (statement I1, case 1).
pub fn a1() -> Attempt {
    Attempt {
        number: 1,
        started_at: ts("2026-12-10T03:00:03.000Z"),
        ended_at: Some(ts("2026-12-10T03:00:35.250Z")),
        exit_code: Some(2),
        signal: None,
        reason: Some(FailureReason::ExitCode),
        detail: None,
        process: Some(process(4242, "8412345")),
        log_stop: Some(LogStopCause::WriteFailed),
    }
}

/// A0: A1 with `log_stop` `None`.
pub fn a0() -> Attempt {
    Attempt {
        log_stop: None,
        ..a1()
    }
}

/// A2: an attempt without a process, whose command exited with 0 and whose log was given up.
pub fn a2() -> Attempt {
    Attempt {
        number: 3,
        started_at: ts("2026-12-10T03:30:00.000Z"),
        ended_at: Some(ts("2026-12-10T03:30:04.000Z")),
        exit_code: Some(0),
        reason: None,
        process: None,
        ..a1()
    }
}

/// The step key of a step with this id.
fn step(id: &str) -> StepKey {
    match id.parse() {
        Ok(key) => key,
        Err(error) => panic!("{id} is no step key: {error}"),
    }
}

/// The step state of E3 with this one attempt.
fn fetch(attempt: Attempt) -> StepState {
    let mut env: BTreeMap<String, String> = BTreeMap::new();
    env.insert(
        "PATH".to_string(),
        "/usr/local/bin:/usr/bin:/bin".to_string(),
    );
    env.insert(
        "PERO_RUN_ID".to_string(),
        "2026-12-10T03-00-02Z_k7f2".to_string(),
    );

    StepState {
        format: FormatVersion::V1,
        run_id: "2026-12-10T03-00-02Z_k7f2".parse().unwrap(),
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
        attempts: vec![attempt],
    }
}

/// E3: the step state of example E3 of 012, with the one attempt A0.
pub fn e3() -> StepState {
    fetch(a0())
}

/// Y1: E3 with the attempt A1 in the place of A0.
pub fn y1() -> StepState {
    fetch(a1())
}

/// Y2: a step that succeeded at its second attempt, after a first attempt that ran into the
/// timeout and whose log was given up.
pub fn y2() -> StepState {
    StepState {
        step: step("publish"),
        status: StepStatus::Success,
        retry_at: None,
        invocation: Some(Invocation {
            command: "uv run publish.py".to_string(),
            workdir: "/srv/pero/apps/tasks/portal".to_string(),
            machine: "etl-1".to_string(),
            env: BTreeMap::new(),
        }),
        attempts: vec![
            Attempt {
                started_at: ts("2026-12-10T03:12:00.000Z"),
                ended_at: Some(ts("2026-12-10T03:23:00.500Z")),
                exit_code: None,
                signal: Some(9),
                reason: Some(FailureReason::Timeout),
                detail: Some("the timeout of 10m passed".to_string()),
                process: Some(process(5003, "8484051")),
                ..a1()
            },
            Attempt {
                number: 2,
                started_at: ts("2026-12-10T03:23:10.000Z"),
                ended_at: Some(ts("2026-12-10T03:24:00.000Z")),
                exit_code: Some(0),
                reason: None,
                process: Some(process(5010, "8551051")),
                log_stop: None,
                ..a1()
            },
        ],
        ..y1()
    }
}

/// The sixteen values of R4, none of which is a value of the member. None is an object
/// (design review 1, finding 1).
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
