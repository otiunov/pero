//! The errors as values: the cases 7 to 28 (ER1, ER2, ER4 to ER7, and the tables of
//! sections 5.2 and 5.3).
//!
//! Each case builds the value by hand and checks `to_string()`, `code()`, whether
//! `std::error::Error::source` is `Some`, and `ApiError::from`, which equals
//! `ApiError::new(code, text)`. Each case of a `DeleteError` also checks `removed()`.

use std::collections::BTreeSet;
use std::error::Error;

use pero_contracts::api::{ApiError, CheckReport, ErrorCode, MAX_MESSAGE_CHARS};
use pero_contracts::state::{AcceptedWorkflow, ReadError, StateFile};
use pero_preflight::{ApplyError, DeleteError, check_file};
use pero_state::{ChangeWorkflowError, StorageError};
use tokio::task::JoinError;

use crate::support::{
    APPLY_LEFTOVER_TEXT, AUDIT_FULL_TEXT, DELETE_LEFTOVER_TEXT, FOLDER_TEXT, FRAME, NOT_FOUND_TEXT,
    NOVAR, OVERFLOW_TEXT, Tmp, Y1, dev, export, team,
};

/// What a case expects of one value.
struct Expected {
    text: String,
    code: ErrorCode,
    source: bool,
}

fn expected(text: &str, code: ErrorCode, source: bool) -> Expected {
    Expected {
        text: text.to_owned(),
        code,
        source,
    }
}

/// The checks of every `ApplyError`. The `ApiError` of the value is returned.
fn check_apply(what: &str, value: ApplyError, expected: &Expected) -> ApiError {
    assert_eq!(value.to_string(), expected.text, "{what}: the text");
    assert_eq!(value.code(), expected.code, "{what}: the code");
    assert_eq!(
        value.source().is_some(),
        expected.source,
        "{what}: whether the value has a source, which is {:?}",
        value.source()
    );
    let api = ApiError::from(value);
    assert_eq!(
        api,
        ApiError::new(expected.code, expected.text.clone()),
        "{what}: ApiError::from"
    );
    api
}

/// The checks of every `DeleteError`. The `ApiError` of the value is returned.
fn check_delete(what: &str, value: DeleteError, expected: &Expected, removed: bool) -> ApiError {
    assert_eq!(value.to_string(), expected.text, "{what}: the text");
    assert_eq!(value.code(), expected.code, "{what}: the code");
    assert_eq!(
        value.source().is_some(),
        expected.source,
        "{what}: whether the value has a source, which is {:?}",
        value.source()
    );
    assert_eq!(value.removed(), removed, "{what}: removed()");
    let api = ApiError::from(value);
    assert_eq!(
        api,
        ApiError::new(expected.code, expected.text.clone()),
        "{what}: ApiError::from"
    );
    api
}

// The values, each as its case builds it.

fn not_admitted() -> ApplyError {
    ApplyError::NotAdmitted {
        command: "workflow_apply",
        space: dev(),
    }
}

fn other_space() -> ApplyError {
    ApplyError::OtherSpace {
        command: "workflow_apply",
        space: dev(),
        given: team(),
    }
}

fn request_errors() -> [ApiError; 2] {
    [
        ApiError::new(ErrorCode::BadRequest, "x is wrong"),
        ApiError::new(ErrorCode::Forbidden, "x is wrong"),
    ]
}

fn folder_managed() -> ApplyError {
    ApplyError::FolderManaged { space: team() }
}

/// The `JoinError` of a task that the case started with
/// `spawn_local(std::future::pending::<()>())` and aborted.
async fn join_error() -> JoinError {
    let task = tokio::task::spawn_local(std::future::pending::<()>());
    task.abort();
    match task.await {
        Err(error) => error,
        Ok(()) => panic!("a task that waits for ever returned"),
    }
}

/// The report of `check_file` for a text in `DEV` without secrets and without a source root.
fn report_of(tmp: &Tmp, text: &str) -> CheckReport {
    let empty = BTreeSet::new();
    let target = tmp.dev();
    check_file(text.as_bytes(), &target.environment(Ok(&empty), None)).report
}

fn remove_error() -> StorageError {
    StorageError::Remove {
        path: "/d/paused.json".to_owned(),
        source: std::io::Error::other("no"),
    }
}

fn apply_leftover() -> ApplyError {
    ApplyError::Leftover {
        space: dev(),
        workflow: export(),
        source: Box::new(remove_error()),
    }
}

/// The error of `AcceptedWorkflow::from_json(b"")`.
fn read_error() -> ReadError {
    match AcceptedWorkflow::from_json(b"") {
        Err(error) => error,
        Ok(record) => panic!("an empty file read as the record {record:?}"),
    }
}

fn damaged_record(path: &str) -> ApplyError {
    ApplyError::DamagedRecord {
        workflow: export(),
        path: path.to_owned(),
        source: read_error(),
    }
}

fn conflict(found: Option<u32>) -> ChangeWorkflowError {
    ChangeWorkflowError::Conflict {
        space: dev(),
        workflow: export(),
        base: 1,
        found,
    }
}

fn overflow() -> ChangeWorkflowError {
    ChangeWorkflowError::VersionOverflow {
        space: dev(),
        workflow: export(),
    }
}

fn audit_full() -> ChangeWorkflowError {
    ChangeWorkflowError::AuditFull {
        space: dev(),
        workflow: export(),
    }
}

fn storage() -> ChangeWorkflowError {
    ChangeWorkflowError::Storage(StorageError::Read {
        path: "/d/x".to_owned(),
        source: std::io::Error::other("no"),
    })
}

fn delete_damaged(path: &str) -> DeleteError {
    DeleteError::Damaged {
        space: dev(),
        workflow: export(),
        path: path.to_owned(),
        version: 3,
    }
}

fn delete_leftover() -> DeleteError {
    DeleteError::Leftover {
        space: dev(),
        workflow: export(),
        source: Box::new(remove_error()),
    }
}

const NOT_ADMITTED_APPLY: &str =
    "workflow_apply was called for the space dev without an admission of the caller to it";
const OTHER_SPACE_APPLY: &str =
    "workflow_apply was called for the space dev with the values of the space team";
const NOT_ADMITTED_DELETE: &str =
    "workflow_delete was called for the space dev without an admission of the caller to it";
const OTHER_SPACE_DELETE: &str =
    "workflow_delete was called for the space dev with the values of the space team";
const FOLDER_TEAM: &str =
    "the space team is managed through its folder: its workflows are changed there";
const WORKER: &str = "the check of the workflow file did not finish";
const NO_FINDING: &str = "the workflow file fails the preflight check";
const DAMAGED_RECORD: &str = "the record of the workflow export is damaged, and a base version cannot be compared with it: an apply without a base version replaces the file /d/accepted.json";
const CONFLICT_2: &str =
    "the workflow export of the space dev is not at the version 1: its accepted version is 2";
const CONFLICT_NONE: &str =
    "the workflow export of the space dev is not at the version 1: it does not exist";
const STORAGE: &str = "cannot read the file /d/x";
const DELETE_DAMAGED: &str = "the workflow export of the space dev was deleted, and its record /d/accepted.json was damaged: the version that was deleted cannot be shown";

#[test]
fn case_7_apply_not_admitted() {
    let api = check_apply(
        "NotAdmitted",
        not_admitted(),
        &expected(NOT_ADMITTED_APPLY, ErrorCode::Internal, false),
    );
    assert_eq!(api.code, ErrorCode::Internal);
    assert_eq!(api.message, NOT_ADMITTED_APPLY);
}

#[test]
fn case_8_apply_other_space() {
    check_apply(
        "OtherSpace",
        other_space(),
        &expected(OTHER_SPACE_APPLY, ErrorCode::Internal, false),
    );
}

#[test]
fn case_9_apply_request_has_the_text_and_the_kind_of_its_inner_error() {
    for (inner, code) in request_errors()
        .into_iter()
        .zip([ErrorCode::BadRequest, ErrorCode::Forbidden])
    {
        let what = format!("Request with the code {code:?}");
        let api = check_apply(
            &what,
            ApplyError::Request(inner.clone()),
            &expected("x is wrong", code, false),
        );
        assert_eq!(api, inner, "{what}: ApiError::from equals the inner error");
    }
}

#[test]
fn case_10_apply_folder_managed() {
    assert_eq!(
        FOLDER_TEXT,
        FOLDER_TEAM.replace("team", "dev"),
        "the text of the cases 53 and 91 is that of case 10 for the space dev"
    );
    check_apply(
        "FolderManaged",
        folder_managed(),
        &expected(FOLDER_TEAM, ErrorCode::Conflict, false),
    );
}

#[tokio::test(flavor = "local")]
async fn case_11_apply_worker_keeps_the_join_error_as_its_source() {
    let source = join_error().await;
    check_apply(
        "Worker",
        ApplyError::Worker { source },
        &expected(WORKER, ErrorCode::Internal, true),
    );
}

#[test]
fn case_12_apply_refused_writes_the_message_of_the_refusal() {
    let tmp = Tmp::new();
    let report = report_of(&tmp, NOVAR);
    let refusal = report.refusal();
    assert!(refusal.is_some(), "the report of NOVAR has a finding");

    let api = check_apply(
        "Refused",
        ApplyError::Refused { report },
        &expected(
            &format!("{FRAME}the space dev has no variable MISSING"),
            ErrorCode::Invalid,
            false,
        ),
    );
    assert_eq!(Some(api), refusal, "ApiError::from equals report.refusal()");
}

#[test]
fn case_13_apply_refused_for_a_report_without_findings() {
    let tmp = Tmp::new();
    let report = report_of(&tmp, Y1);
    assert!(
        report.findings.is_empty(),
        "the report of Y1 has no finding: {:?}",
        report.findings
    );
    check_apply(
        "Refused without a finding",
        ApplyError::Refused { report },
        &expected(NO_FINDING, ErrorCode::Invalid, false),
    );
}

#[test]
fn case_14_apply_leftover_keeps_the_error_of_the_removal_as_its_source() {
    let value = apply_leftover();
    let Some(source) = value.source() else {
        panic!("Leftover has no source");
    };
    assert_eq!(
        source.to_string(),
        "cannot remove the file /d/paused.json",
        "the text of the source"
    );
    check_apply(
        "Leftover",
        value,
        &expected(APPLY_LEFTOVER_TEXT, ErrorCode::Internal, true),
    );
}

#[test]
fn case_15_apply_damaged_record_names_the_way_out_before_the_path() {
    check_apply(
        "DamagedRecord",
        damaged_record("/d/accepted.json"),
        &expected(DAMAGED_RECORD, ErrorCode::Internal, true),
    );
}

#[test]
fn case_16_apply_store_conflict_is_a_conflict() {
    check_apply(
        "Store(Conflict), found 2",
        ApplyError::Store(conflict(Some(2))),
        &expected(CONFLICT_2, ErrorCode::Conflict, false),
    );
    check_apply(
        "Store(Conflict), found nothing",
        ApplyError::Store(conflict(None)),
        &expected(CONFLICT_NONE, ErrorCode::Conflict, false),
    );
}

#[test]
fn case_17_apply_store_version_overflow_is_internal() {
    check_apply(
        "Store(VersionOverflow)",
        ApplyError::Store(overflow()),
        &expected(OVERFLOW_TEXT, ErrorCode::Internal, false),
    );
}

#[test]
fn case_18_apply_store_audit_full_is_internal() {
    check_apply(
        "Store(AuditFull)",
        ApplyError::Store(audit_full()),
        &expected(AUDIT_FULL_TEXT, ErrorCode::Internal, false),
    );
}

#[test]
fn case_19_apply_store_storage_has_the_text_and_the_source_of_its_inner_error() {
    check_apply(
        "Store(Storage)",
        ApplyError::Store(storage()),
        &expected(STORAGE, ErrorCode::Internal, true),
    );
}

#[test]
fn case_20_delete_not_admitted_and_other_space() {
    check_delete(
        "NotAdmitted",
        DeleteError::NotAdmitted {
            command: "workflow_delete",
            space: dev(),
        },
        &expected(NOT_ADMITTED_DELETE, ErrorCode::Internal, false),
        false,
    );
    check_delete(
        "OtherSpace",
        DeleteError::OtherSpace {
            command: "workflow_delete",
            space: dev(),
            given: team(),
        },
        &expected(OTHER_SPACE_DELETE, ErrorCode::Internal, false),
        false,
    );
}

#[test]
fn case_21_delete_folder_managed() {
    check_delete(
        "FolderManaged",
        DeleteError::FolderManaged { space: team() },
        &expected(FOLDER_TEAM, ErrorCode::Conflict, false),
        false,
    );
}

#[test]
fn case_22_delete_not_found() {
    check_delete(
        "NotFound",
        DeleteError::NotFound {
            space: dev(),
            workflow: export(),
        },
        &expected(NOT_FOUND_TEXT, ErrorCode::NotFound, false),
        false,
    );
}

#[test]
fn case_23_delete_damaged_says_that_the_workflow_was_removed() {
    check_delete(
        "Damaged",
        delete_damaged("/d/accepted.json"),
        &expected(DELETE_DAMAGED, ErrorCode::Internal, false),
        true,
    );
}

#[test]
fn case_24_delete_leftover_says_that_the_workflow_was_removed() {
    check_delete(
        "Leftover",
        delete_leftover(),
        &expected(DELETE_LEFTOVER_TEXT, ErrorCode::Internal, true),
        true,
    );
}

/// The four inner errors of case 25, each with its text and whether it has a source.
fn store_errors() -> Vec<(ChangeWorkflowError, &'static str, bool)> {
    vec![
        (conflict(Some(2)), CONFLICT_2, false),
        (overflow(), OVERFLOW_TEXT, false),
        (audit_full(), AUDIT_FULL_TEXT, false),
        (storage(), STORAGE, true),
    ]
}

#[test]
fn case_25_delete_store_is_internal_for_every_inner_error() {
    for (inner, text, source) in store_errors() {
        assert_eq!(inner.to_string(), text, "the text of the inner error");
        assert_eq!(
            inner.source().is_some(),
            source,
            "the source of the inner error {inner:?}"
        );
        check_delete(
            &format!("Store({text})"),
            DeleteError::Store(inner),
            &expected(text, ErrorCode::Internal, source),
            false,
        );
    }
}

/// ER4 for one text.
fn assert_wording(what: &str, text: &str) {
    let Some(first) = text.chars().next() else {
        panic!("{what}: the text is empty");
    };
    assert!(
        first.is_lowercase(),
        "{what}: the text does not start with a lower-case letter: {text:?}"
    );
    assert!(
        !text.ends_with('.'),
        "{what}: the text ends with a full stop: {text:?}"
    );
}

#[tokio::test(flavor = "local")]
async fn case_26_every_text_starts_in_lower_case_and_has_no_full_stop_at_its_end() {
    let tmp = Tmp::new();
    let [bad_request, forbidden] = request_errors();
    let apply: Vec<(&str, ApplyError)> = vec![
        ("case 7", not_admitted()),
        ("case 8", other_space()),
        ("case 9, bad_request", ApplyError::Request(bad_request)),
        ("case 9, forbidden", ApplyError::Request(forbidden)),
        ("case 10", folder_managed()),
        (
            "case 11",
            ApplyError::Worker {
                source: join_error().await,
            },
        ),
        (
            "case 12",
            ApplyError::Refused {
                report: report_of(&tmp, NOVAR),
            },
        ),
        (
            "case 13",
            ApplyError::Refused {
                report: report_of(&tmp, Y1),
            },
        ),
        ("case 14", apply_leftover()),
        ("case 15", damaged_record("/d/accepted.json")),
        ("case 16, found 2", ApplyError::Store(conflict(Some(2)))),
        ("case 16, found nothing", ApplyError::Store(conflict(None))),
        ("case 17", ApplyError::Store(overflow())),
        ("case 18", ApplyError::Store(audit_full())),
        ("case 19", ApplyError::Store(storage())),
    ];
    let mut delete: Vec<(String, DeleteError)> = vec![
        (
            "case 20, NotAdmitted".to_owned(),
            DeleteError::NotAdmitted {
                command: "workflow_delete",
                space: dev(),
            },
        ),
        (
            "case 20, OtherSpace".to_owned(),
            DeleteError::OtherSpace {
                command: "workflow_delete",
                space: dev(),
                given: team(),
            },
        ),
        (
            "case 21".to_owned(),
            DeleteError::FolderManaged { space: team() },
        ),
        (
            "case 22".to_owned(),
            DeleteError::NotFound {
                space: dev(),
                workflow: export(),
            },
        ),
        ("case 23".to_owned(), delete_damaged("/d/accepted.json")),
        ("case 24".to_owned(), delete_leftover()),
    ];
    for (inner, text, _) in store_errors() {
        delete.push((format!("case 25, {text}"), DeleteError::Store(inner)));
    }

    assert_eq!(apply.len(), 15, "the values of the cases 7 to 19");
    assert_eq!(delete.len(), 10, "the values of the cases 20 to 25");
    for (what, value) in &apply {
        assert_wording(what, &value.to_string());
    }
    for (what, value) in &delete {
        assert_wording(what, &value.to_string());
    }
}

#[test]
fn case_27_a_cut_message_loses_the_end_of_the_path_and_keeps_what_the_caller_must_know() {
    let letters = "a".repeat(5_000);

    let value = delete_damaged(&letters);
    let text = value.to_string();
    let message = ApiError::from(value).message;
    assert_eq!(
        message.chars().count(),
        MAX_MESSAGE_CHARS,
        "Damaged: the length of the message"
    );
    assert_eq!(
        message,
        text.chars().take(MAX_MESSAGE_CHARS).collect::<String>(),
        "Damaged: the message is the start of to_string()"
    );
    assert!(
        message.contains("was deleted"),
        "Damaged: the cut message no longer says that the workflow was deleted: {message}"
    );

    let value = damaged_record(&format!("/{letters}"));
    let text = value.to_string();
    let message = ApiError::from(value).message;
    assert_eq!(
        message.chars().count(),
        MAX_MESSAGE_CHARS,
        "DamagedRecord: the length of the message"
    );
    assert_eq!(
        message,
        text.chars().take(MAX_MESSAGE_CHARS).collect::<String>(),
        "DamagedRecord: the message is the start of to_string()"
    );
    assert!(
        message.contains("an apply without a base version replaces the file /aaa"),
        "DamagedRecord: the cut message no longer names the way out: {message}"
    );
}

#[test]
fn case_28_both_error_types_are_smaller_than_128_bytes() {
    let apply = std::mem::size_of::<ApplyError>();
    let delete = std::mem::size_of::<DeleteError>();
    assert!(apply < 128, "ApplyError has {apply} bytes");
    assert!(delete < 128, "DeleteError has {delete} bytes");
}
