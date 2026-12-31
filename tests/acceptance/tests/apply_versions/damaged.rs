//! A record that is damaged or cannot be used: the cases 75 to 82 and 110 (DM1 to DM5, PS1,
//! PS2, LG1, LG2, DL3, ER1, ER3, D12, and the first row of section 7).

use std::error::Error;
use std::fs;

use pero_contracts::api::{ApplyOutcome, ErrorCode};
use pero_contracts::state::ReadError;
use pero_preflight::{ApplyError, DeleteError};
use pero_state::{ChangeWorkflowError, ReadWorkflowError, WorkflowStore};

use crate::support::{
    AUDIT_FULL_TEXT, CREATE_CALLS, NOT_FOUND_TEXT, OVERFLOW_TEXT, Scene, Y1, Y2, alice, api,
    assert_api, assert_outcome, dev, err, export, h1, ok, read_file, t, ver_apply, write_file,
};

/// Replaces a text that a file holds exactly once.
fn replace_in_file(path: &str, from: &str, to: &str) {
    let bytes = read_file(path);
    let text = match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(error) => panic!("the file {path} is not UTF-8: {error}"),
    };
    assert_eq!(
        text.matches(from).count(),
        1,
        "the file {path} holds the text {from:?} once: {text}"
    );
    write_file(path, text.replace(from, to));
}

/// `Store(ChangeWorkflowError::Document { path, source })` with a `source` that is not
/// `ReadError::Invalid`.
fn assert_unusable(error: &ChangeWorkflowError, path: &str, what: &str) {
    match error {
        ChangeWorkflowError::Document {
            path: found,
            source,
        } => {
            assert_eq!(found, path, "{what}: the path");
            assert!(
                !matches!(source, ReadError::Invalid { .. }),
                "{what}: the source is ReadError::Invalid: {source:?}"
            );
        }
        other => panic!("{what}: expected ChangeWorkflowError::Document, got {other:?}"),
    }
}

#[tokio::test(flavor = "local")]
async fn case_75_an_apply_without_a_base_version_replaces_a_damaged_record() {
    let scene = Scene::new();
    scene.start_75().await;
    let rec = scene.rec();
    let path = scene.tmp.in_dir("accepted.json");

    let applied = ok(scene.case_75(&rec).await, "the apply");

    assert_eq!(applied.response.outcome, ApplyOutcome::Created);
    assert_eq!(applied.response.previous, None, "previous");
    assert_eq!(
        applied.response.accepted,
        ver_apply(3, h1(), t(7), "alice", None),
        "accepted"
    );
    assert_eq!(applied.damaged.as_deref(), Some(path.as_str()), "damaged");
    assert_eq!(
        rec.calls(),
        ["accepted_record", "accept_workflow"],
        "the store calls"
    );
    let Some(paused) = scene.paused().await else {
        panic!("store.paused_state is None after the apply");
    };
    assert!(paused.paused, "the workflow is still paused");
    assert_eq!(
        scene.log(),
        [(
            log::Level::Warn,
            format!(
                "the workflow export of the space dev was accepted as the version 3 over a damaged file: {path}"
            )
        )],
        "the records of the case"
    );
}

#[tokio::test(flavor = "local")]
async fn case_76_an_apply_with_a_base_version_is_refused_over_a_damaged_record() {
    let scene = Scene::new();
    scene.start_75().await;
    let path = scene.tmp.in_dir("accepted.json");
    let before = scene.tmp.tree();

    let error = err(scene.apply(&alice(), Y1, None, Some(2)).await, "the apply");

    match &error {
        ApplyError::DamagedRecord {
            workflow,
            path: found,
            source,
        } => {
            assert_eq!(*workflow, export(), "workflow");
            assert_eq!(*found, path, "path");
            assert!(
                matches!(source, ReadError::Invalid { .. }),
                "the source is not ReadError::Invalid: {source:?}"
            );
        }
        other => panic!("expected DamagedRecord, got {other:?}"),
    }
    assert!(error.source().is_some(), "source() is Some");
    assert_api(
        &api(error),
        ErrorCode::Internal,
        &format!(
            "the record of the workflow export is damaged, and a base version cannot be compared with it: an apply without a base version replaces the file {path}"
        ),
        "the apply",
    );
    assert_eq!(scene.tmp.tree(), before, "the call changes nothing");
    scene.assert_no_log("the case");
}

#[tokio::test(flavor = "local")]
async fn case_77_an_apply_gets_past_a_damaged_tombstone_and_forgets_the_leftovers() {
    let scene = Scene::new();
    scene.s1().await;
    ok(
        scene.delete(&alice(), t(4)).await,
        "the delete of the start",
    );
    let path = scene.tmp.in_dir("removed.json");
    write_file(&path, b"");
    scene.pl(true);
    scene.ll();
    let rec = scene.rec();

    scene.at(5);
    let applied = ok(
        scene.apply_on(&rec, &alice(), Y1, None, None).await,
        "the apply",
    );

    assert_outcome(&applied, ApplyOutcome::Created, 2, "the apply");
    assert_eq!(applied.response.previous, None, "previous");
    assert_eq!(applied.damaged.as_deref(), Some(path.as_str()), "damaged");
    assert_eq!(rec.calls(), CREATE_CALLS, "the store calls");
    let names = scene.tmp.file_names();
    assert!(
        !names.iter().any(|name| name == "paused.json"),
        "DIR/paused.json is gone: {names:?}"
    );
    assert!(
        !names.iter().any(|name| name == "last-interval.json"),
        "DIR/last-interval.json is gone: {names:?}"
    );
    assert_eq!(
        scene.log(),
        [(
            log::Level::Warn,
            format!(
                "the workflow export of the space dev was accepted as the version 2 over a damaged file: {path}"
            )
        )],
        "the records of the case"
    );
}

#[tokio::test(flavor = "local")]
async fn case_78_a_record_of_a_newer_format_is_neither_accepted_over_nor_removed() {
    let scene = Scene::new();
    scene.s1().await;
    scene.pw(true).await;
    let path = scene.tmp.in_dir("accepted.json");
    replace_in_file(&path, "\"format\": 1", "\"format\": 2");
    let before = scene.tmp.tree();
    let message = format!("the file {path} cannot be used");

    for base in [None, Some(1)] {
        let what = format!("apply(alice, Y2, -, {base:?})");
        let error = err(scene.apply(&alice(), Y2, None, base).await, &what);
        match &error {
            ApplyError::Store(inner) => assert_unusable(inner, &path, &what),
            other => panic!("{what}: expected Store, got {other:?}"),
        }
        assert_api(&api(error), ErrorCode::Internal, &message, &what);
        assert_eq!(scene.tmp.tree(), before, "{what}: the call changes nothing");
    }

    let error = err(scene.delete(&alice(), t(4)).await, "the delete");
    match &error {
        DeleteError::Store(inner) => assert_unusable(inner, &path, "the delete"),
        other => panic!("the delete: expected Store, got {other:?}"),
    }
    assert_api(&api(error), ErrorCode::Internal, &message, "the delete");
    assert_eq!(scene.tmp.tree(), before, "the delete changes nothing");

    scene.assert_no_log("the case");
}

#[tokio::test(flavor = "local")]
async fn case_79_a_version_without_a_next_one_is_internal() {
    let scene = Scene::new();
    scene.start_79().await;

    for base in [None, Some(u32::MAX)] {
        let what = format!("apply(alice, Y2, -, {base:?})");
        let error = err(scene.apply(&alice(), Y2, None, base).await, &what);
        assert!(
            matches!(
                error,
                ApplyError::Store(ChangeWorkflowError::VersionOverflow { .. })
            ),
            "{what}: expected Store(VersionOverflow), got {error:?}"
        );
        assert_api(&api(error), ErrorCode::Internal, OVERFLOW_TEXT, &what);
    }

    let applied = ok(
        scene.apply(&alice(), Y1, None, Some(u32::MAX)).await,
        "the accepted text",
    );
    assert_outcome(
        &applied,
        ApplyOutcome::Unchanged,
        u32::MAX,
        "the accepted text",
    );
}

#[tokio::test(flavor = "local")]
async fn case_80_the_error_that_follows_a_removal_of_leftovers_is_internal() {
    let scene = Scene::new();
    scene.start_79().await;
    let deleted = ok(
        scene.delete(&alice(), t(4)).await,
        "the delete of the start",
    );
    assert_eq!(
        deleted.deleted.version,
        u32::MAX,
        "the delete of the start: deleted.version"
    );
    scene.pl(true);
    scene.ll();
    let rec = scene.rec();

    let error = err(
        scene.apply_on(&rec, &alice(), Y1, None, None).await,
        "the first",
    );
    assert!(
        matches!(
            error,
            ApplyError::Store(ChangeWorkflowError::VersionOverflow { .. })
        ),
        "the first: expected Store(VersionOverflow), got {error:?}"
    );
    assert_api(&api(error), ErrorCode::Internal, OVERFLOW_TEXT, "the first");
    assert_eq!(rec.calls(), CREATE_CALLS, "the first: the store calls");
    let names = scene.tmp.file_names();
    assert!(
        !names.iter().any(|name| name == "paused.json"),
        "DIR/paused.json is gone: {names:?}"
    );
    assert!(
        !names.iter().any(|name| name == "last-interval.json"),
        "DIR/last-interval.json is gone: {names:?}"
    );
    scene.assert_no_workflow("after the first").await;

    let error = err(
        scene
            .apply_on(&rec, &alice(), Y1, None, Some(u32::MAX))
            .await,
        "the second",
    );
    assert_api(
        &api(error),
        ErrorCode::Conflict,
        "the workflow export of the space dev is not at the version 4294967295: it does not exist",
        "the second",
    );
}

#[tokio::test(flavor = "local")]
async fn case_81_an_audit_trail_without_a_next_number_is_internal() {
    let scene = Scene::new();
    let record = scene.start_79().await;
    write_file(&scene.tmp.in_dir("audit/4294967295.json"), b"");

    let error = err(
        scene.apply(&alice(), Y1, Some("/elsewhere"), None).await,
        "the apply",
    );
    assert!(
        matches!(
            error,
            ApplyError::Store(ChangeWorkflowError::AuditFull { .. })
        ),
        "the apply: expected Store(AuditFull), got {error:?}"
    );
    assert_api(
        &api(error),
        ErrorCode::Internal,
        AUDIT_FULL_TEXT,
        "the apply",
    );

    let error = err(scene.delete(&alice(), t(4)).await, "the delete");
    assert!(
        matches!(
            error,
            DeleteError::Store(ChangeWorkflowError::AuditFull { .. })
        ),
        "the delete: expected Store(AuditFull), got {error:?}"
    );
    assert_api(
        &api(error),
        ErrorCode::Internal,
        AUDIT_FULL_TEXT,
        "the delete",
    );

    assert_eq!(
        scene.record().await,
        Some(record),
        "afterwards the workflow exists, with the record of the start"
    );
}

#[tokio::test(flavor = "local")]
async fn case_82_an_apply_of_the_accepted_text_writes_a_cut_or_missing_copy_anew() {
    let scene = Scene::new();
    scene.s1().await;
    let copy = scene.tmp.in_dir("v1.yaml");
    let Some(cut) = Y1.strip_suffix("    run: echo one\n") else {
        panic!("Y1 does not end with its line run");
    };
    write_file(&copy, cut);

    let read = scene.store.accepted_workflow(&dev(), &export()).await;
    assert!(
        matches!(read, Err(ReadWorkflowError::CopyHash { .. })),
        "the first read: expected Err(CopyHash), got {read:?}"
    );

    let applied = ok(scene.apply(&alice(), Y1, None, None).await, "the apply");
    assert_outcome(&applied, ApplyOutcome::Unchanged, 1, "the apply");
    assert_eq!(
        scene.trail().await.len(),
        1,
        "the trail still has one record"
    );
    assert_eq!(
        read_file(&copy),
        Y1.as_bytes(),
        "DIR/v1.yaml after the apply"
    );

    let read = ok(
        scene.store.accepted_workflow(&dev(), &export()).await,
        "the second read",
    );
    let Some(found) = read else {
        panic!("the second read: the workflow does not exist");
    };
    assert_eq!(found.yaml, Y1, "the second read: yaml");

    if let Err(error) = fs::remove_file(&copy) {
        panic!("cannot remove the file {copy}: {error}");
    }
    let applied = ok(
        scene.apply(&alice(), Y1, None, Some(1)).await,
        "the last apply",
    );
    assert_outcome(&applied, ApplyOutcome::Unchanged, 1, "the last apply");
    assert_eq!(
        read_file(&copy),
        Y1.as_bytes(),
        "DIR/v1.yaml after the last apply"
    );
}

#[tokio::test(flavor = "local")]
async fn case_110_a_tombstone_of_a_newer_format_under_a_name_without_a_workflow() {
    let scene = Scene::new();
    scene.s1().await;
    ok(
        scene.delete(&alice(), t(4)).await,
        "the delete of the start",
    );
    let path = scene.tmp.in_dir("removed.json");
    replace_in_file(&path, "\"format\": 1", "\"format\": 2");
    let tombstone = read_file(&path);
    scene.pl(true);
    scene.ll();
    let rec = scene.rec();
    let alice = alice();

    // An apply with a base version: the conflict of ST7 (4).
    let before = scene.tmp.tree();
    let error = err(
        scene.apply_on(&rec, &alice, Y1, None, Some(1)).await,
        "the first",
    );
    assert_api(
        &api(error),
        ErrorCode::Conflict,
        "the workflow export of the space dev is not at the version 1: it does not exist",
        "the first",
    );
    assert_eq!(
        rec.calls(),
        ["accept_workflow"],
        "the first: the store calls"
    );
    assert_eq!(scene.tmp.tree(), before, "the first changes nothing");

    // A delete: not found.
    let error = err(scene.delete_on(&rec, &alice, t(5)).await, "the delete");
    assert!(
        matches!(error, DeleteError::NotFound { .. }),
        "the delete: expected NotFound, got {error:?}"
    );
    assert_api(
        &api(error),
        ErrorCode::NotFound,
        NOT_FOUND_TEXT,
        "the delete",
    );
    assert_eq!(
        rec.calls(),
        ["remove_workflow"],
        "the delete: the store calls"
    );
    assert_eq!(scene.tmp.tree(), before, "the delete changes nothing");

    // An apply without a base version: the leftovers are gone before the store refuses
    // the tombstone.
    let error = err(
        scene.apply_on(&rec, &alice, Y1, None, None).await,
        "the last",
    );
    match &error {
        ApplyError::Store(inner) => assert_unusable(inner, &path, "the last"),
        other => panic!("the last: expected Store, got {other:?}"),
    }
    assert_api(
        &api(error),
        ErrorCode::Internal,
        &format!("the file {path} cannot be used"),
        "the last",
    );
    assert_eq!(rec.calls(), CREATE_CALLS, "the last: the store calls");

    let files = scene.tmp.files();
    assert_eq!(
        files.keys().map(String::as_str).collect::<Vec<_>>(),
        [
            "audit/0000000001.json",
            "audit/0000000002.json",
            "removed.json"
        ],
        "the files of DIR afterwards"
    );
    assert_eq!(
        files["removed.json"], tombstone,
        "removed.json has the bytes it had"
    );
    scene.assert_no_workflow("afterwards").await;
}
