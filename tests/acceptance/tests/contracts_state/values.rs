//! Cases 29 to 33 and 57: the enums and the start of a process (specification, V1 to V5,
//! V7, F6 and F9).

use std::fmt::{Debug, Display};

use pero_contracts::state::{
    AcceptedThrough, Actor, AuditEvent, CommandList, Exit, FailureReason, NotRunReason, ProcessRef,
    RunRequestKind, RunStatus, StateFile, StepState, StepStatus, StopCause, Trigger,
};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::examples::{alice, e3, hash, rerun, run, step_id};
use crate::support::{read, rejected, ts};

/// The variants of the seven enums without members and their texts, in the order of
/// declaration (statement V1).
pub const RUN_STATUSES: [(RunStatus, &str); 6] = [
    (RunStatus::Queued, "queued"),
    (RunStatus::Running, "running"),
    (RunStatus::NeedsAttention, "needs_attention"),
    (RunStatus::Success, "success"),
    (RunStatus::Failed, "failed"),
    (RunStatus::Cancelled, "cancelled"),
];

pub const RUN_REQUEST_KINDS: [(RunRequestKind, &str); 2] = [
    (RunRequestKind::Cancel, "cancel"),
    (RunRequestKind::Resume, "resume"),
];

pub const STEP_STATUSES: [(StepStatus, &str); 9] = [
    (StepStatus::Waiting, "waiting"),
    (StepStatus::Running, "running"),
    (StepStatus::Success, "success"),
    (StepStatus::Failed, "failed"),
    (StepStatus::Skipped, "skipped"),
    (StepStatus::NotRun, "not_run"),
    (StepStatus::WaitingForRetry, "waiting_for_retry"),
    (StepStatus::Lost, "lost"),
    (StepStatus::Reused, "reused"),
];

pub const FAILURE_REASONS: [(FailureReason, &str); 7] = [
    (FailureReason::ExitCode, "exit_code"),
    (FailureReason::Signal, "signal"),
    (FailureReason::Timeout, "timeout"),
    (FailureReason::CheckFailed, "check_failed"),
    (FailureReason::Stopped, "stopped"),
    (FailureReason::StartFailed, "start_failed"),
    (FailureReason::Lost, "lost"),
];

pub const STOP_CAUSES: [(StopCause, &str); 2] = [
    (StopCause::Timeout, "timeout"),
    (StopCause::Requested, "requested"),
];

pub const ACCEPTED_THROUGH: [(AcceptedThrough, &str); 3] = [
    (AcceptedThrough::Apply, "apply"),
    (AcceptedThrough::Reload, "reload"),
    (AcceptedThrough::BuiltIn, "built_in"),
];

pub const COMMAND_LISTS: [(CommandList, &str); 5] = [
    (CommandList::OnSuccess, "on_success"),
    (CommandList::OnFailure, "on_failure"),
    (CommandList::Always, "always"),
    (CommandList::NotifyFailed, "notify_failed"),
    (CommandList::NotifyRecovered, "notify_recovered"),
];

/// Every variant is written as its text, gives it from `as_str` and `Display`, and reads
/// back from it.
fn has_the_texts<T>(variants: &[(T, &str)], as_str: fn(T) -> &'static str)
where
    T: Copy + Debug + PartialEq + Display + Serialize + DeserializeOwned,
{
    for &(variant, text) in variants {
        let json = serde_json::to_string(&variant).unwrap();
        assert_eq!(json, format!("\"{text}\""));
        assert_eq!(as_str(variant), text);
        assert_eq!(variant.to_string(), text);
        assert_eq!(serde_json::from_str::<T>(&json).unwrap(), variant);
    }
}

/// Writing `value` gives `text`, and reading `text` gives `value`.
fn is_written_as<T>(value: &T, text: &str)
where
    T: Debug + PartialEq + Serialize + DeserializeOwned,
{
    assert_eq!(serde_json::to_string(value).unwrap(), text);
    assert_eq!(&serde_json::from_str::<T>(text).unwrap(), value);
}

#[test]
fn case_29_a_plain_enum_is_written_as_its_text() {
    has_the_texts(&RUN_STATUSES, RunStatus::as_str);
    has_the_texts(&RUN_REQUEST_KINDS, RunRequestKind::as_str);
    has_the_texts(&STEP_STATUSES, StepStatus::as_str);
    has_the_texts(&FAILURE_REASONS, FailureReason::as_str);
    has_the_texts(&STOP_CAUSES, StopCause::as_str);
    has_the_texts(&ACCEPTED_THROUGH, AcceptedThrough::as_str);
    has_the_texts(&COMMAND_LISTS, CommandList::as_str);
}

#[test]
fn case_30_a_plain_enum_reads_from_exactly_its_texts() {
    for json in [
        r#""Queued""#,
        r#""QUEUED""#,
        r#""needs attention""#,
        r#""needs-attention""#,
        r#""done""#,
        r#""""#,
        "5",
        "true",
        "null",
        r#"["queued"]"#,
    ] {
        rejected::<RunStatus>(json);
    }

    rejected::<RunRequestKind>(r#""Cancel""#);
    rejected::<RunRequestKind>(r#""x""#);
    rejected::<StepStatus>(r#""Waiting""#);
    rejected::<StepStatus>(r#""x""#);
    rejected::<FailureReason>(r#""Exit_code""#);
    rejected::<FailureReason>(r#""x""#);
    rejected::<StopCause>(r#""Timeout""#);
    rejected::<StopCause>(r#""x""#);
    rejected::<AcceptedThrough>(r#""Apply""#);
    rejected::<AcceptedThrough>(r#""x""#);
    rejected::<CommandList>(r#""On_success""#);
    rejected::<CommandList>(r#""x""#);

    // A text belongs to the enum that is read, not to the text alone.
    assert_eq!(
        serde_json::from_str::<FailureReason>(r#""timeout""#).unwrap(),
        FailureReason::Timeout
    );
    assert_eq!(
        serde_json::from_str::<StopCause>(r#""timeout""#).unwrap(),
        StopCause::Timeout
    );
    rejected::<RunStatus>(r#""timeout""#);
}

#[test]
fn case_31_a_run_is_finished_with_success_failed_and_cancelled() {
    assert!(!RunStatus::Queued.is_finished());
    assert!(!RunStatus::Running.is_finished());
    assert!(!RunStatus::NeedsAttention.is_finished());

    assert!(RunStatus::Success.is_finished());
    assert!(RunStatus::Failed.is_finished());
    assert!(RunStatus::Cancelled.is_finished());
}

#[test]
fn case_32_an_enum_with_a_tag_is_written_as_an_object_with_kind_first() {
    is_written_as(&Actor::Daemon, r#"{"kind":"daemon"}"#);
    is_written_as(&alice(), r#"{"kind":"user","name":"alice"}"#);

    is_written_as(
        &Trigger::Schedule {
            scheduled_for: ts("2026-12-10T03:00:00Z"),
        },
        r#"{"kind":"schedule","scheduled_for":"2026-12-10T03:00:00.000Z"}"#,
    );
    is_written_as(&Trigger::Manual, r#"{"kind":"manual"}"#);
    is_written_as(
        &rerun(),
        r#"{"kind":"rerun","based_on":"2026-12-09T03-00-01Z_ab12","from_step":"transform"}"#,
    );

    is_written_as(
        &NotRunReason::StepFailed {
            step: step_id("fetch"),
        },
        r#"{"kind":"step_failed","step":"fetch"}"#,
    );
    is_written_as(&NotRunReason::Cancelled, r#"{"kind":"cancelled"}"#);

    is_written_as(&Exit::Exited { code: 0 }, r#"{"kind":"exited","code":0}"#);
    is_written_as(
        &Exit::Signaled { signal: 9 },
        r#"{"kind":"signaled","signal":9}"#,
    );
    is_written_as(
        &Exit::NotStarted {
            error: "No such file or directory (os error 2)".to_string(),
        },
        r#"{"kind":"not_started","error":"No such file or directory (os error 2)"}"#,
    );

    is_written_as(
        &AuditEvent::RunStarted {
            run_id: run(),
            trigger: Trigger::Manual,
        },
        r#"{"kind":"run_started","run_id":"2026-12-10T03-00-02Z_k7f2","trigger":{"kind":"manual"}}"#,
    );
    is_written_as(
        &AuditEvent::WorkflowAccepted {
            version: 3,
            hash: hash(),
            through: AcceptedThrough::Apply,
        },
        r#"{"kind":"workflow_accepted","version":3,"hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","through":"apply"}"#,
    );
    is_written_as(
        &AuditEvent::WorkflowDeleted { version: 3 },
        r#"{"kind":"workflow_deleted","version":3}"#,
    );
}

#[test]
fn case_33_an_enum_with_a_tag_reads_exactly_the_members_of_its_variant() {
    assert_eq!(
        serde_json::from_str::<Actor>(r#"{"name":"alice","kind":"user"}"#).unwrap(),
        alice()
    );
    for json in [
        r#"{"kind":"token","name":"x"}"#,
        r#"{"kind":"Daemon"}"#,
        r#"{"kind":5}"#,
        r#"{"kind":null}"#,
        r#"{"name":"alice"}"#,
        "{}",
        r#"{"kind":"user"}"#,
        r#"{"kind":"user","name":5}"#,
        r#"{"kind":"user","name":null}"#,
        r#"{"kind":"user","name":"alice","uid":1}"#,
        r#"{"kind":"daemon","name":"x"}"#,
        r#""daemon""#,
        "5",
        "null",
    ] {
        rejected::<Actor>(json);
    }

    assert_eq!(
        serde_json::from_str::<Trigger>(
            r#"{"from_step":"transform","kind":"rerun","based_on":"2026-12-09T03-00-01Z_ab12"}"#
        )
        .unwrap(),
        rerun()
    );
    for json in [
        r#"{"kind":"manual","scheduled_for":"2026-12-10T03:00:00Z"}"#,
        r#"{"kind":"schedule"}"#,
        r#"{"kind":"schedule","scheduled_for":"x"}"#,
        r#"{"kind":"rerun","based_on":"2026-12-09T03-00-01Z_ab12"}"#,
        r#"{"kind":"rerun","based_on":"2026-12-09T03-00-01Z_ab12","from_step":"on_failure.0"}"#,
        r#"{"kind":"run_after"}"#,
    ] {
        rejected::<Trigger>(json);
    }

    for json in [
        r#"{"kind":"cancelled","step":"a"}"#,
        r#"{"kind":"step_failed"}"#,
        r#"{"kind":"skipped"}"#,
    ] {
        rejected::<NotRunReason>(json);
    }

    for json in [
        r#"{"kind":"exited","code":0,"signal":9}"#,
        r#"{"kind":"exited"}"#,
        r#"{"kind":"exited","code":"0"}"#,
        r#"{"kind":"killed","signal":9}"#,
    ] {
        rejected::<Exit>(json);
    }

    for json in [
        r#"{"kind":"workflow_deleted","version":3,"through":"apply"}"#,
        r#"{"kind":"workflow_paused"}"#,
        r#"{"kind":"run_started","run_id":"2026-12-10T03-00-02Z_k7f2"}"#,
    ] {
        rejected::<AuditEvent>(json);
    }
}

#[test]
fn case_57_the_start_of_a_process_is_any_text_and_is_kept_as_it_is() {
    let odd = " Boot 7, tick 42: é ";
    let long = "a".repeat(1000);
    let starts = [
        "linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345",
        "macos:1796872320123456",
        "8412345",
        "",
        odd,
        &long,
    ];
    for start in starts {
        let text = format!(r#"{{"pid":4242,"start":"{start}"}}"#);

        let process: ProcessRef = serde_json::from_str(&text).unwrap();
        assert_eq!(
            process,
            ProcessRef {
                pid: 4242,
                start: start.to_string()
            }
        );
        assert_eq!(serde_json::to_string(&process).unwrap(), text);
    }

    for start in [
        "8412345",
        "0",
        "1.5",
        "true",
        "null",
        r#"["linux"]"#,
        r#"{"boot":"x"}"#,
    ] {
        rejected::<ProcessRef>(&format!(r#"{{"pid":4242,"start":{start}}}"#));
    }
    rejected::<ProcessRef>(r#"{"pid":4242}"#);

    let mut state: StepState = e3();
    state.attempts[0].process = Some(ProcessRef {
        pid: 1,
        start: odd.to_string(),
    });
    let bytes = state.to_json().unwrap();
    let text = String::from_utf8(bytes.clone()).unwrap();
    assert!(
        text.split('\n')
            .any(|line| line == "        \"start\": \" Boot 7, tick 42: é \""),
        "{text}"
    );
    assert_eq!(read::<StepState>(&bytes), state);
}
