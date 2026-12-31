//! Delete: the cases 83 to 98 (DL1 to DL6, DM1, DM3, FR1, FR2, FR4, GN3, GN6, PS3, ST4, ER3,
//! ER7, and the example E5).

use std::pin::pin;
use std::task::Poll;

use pero_contracts::api::{AccessLevel, ApplyOutcome, ErrorCode, WorkflowDeleteResponse};
use pero_preflight::{DeleteError, apply_workflow, delete_workflow};
use pero_state::{ChangeWorkflowError, StorageError};

use crate::support::{
    DELETE_CALLS, DELETE_LEFTOVER_TEXT, FOLDER_TEXT, NO_CALLS, NOT_FOUND_TEXT, OTHER, Scene, Y1,
    Y2, alice, api, assert_api, assert_outcome, caller, del, delete_request, dev, err, export,
    files_of, h1, h2, json_of, names_of, ok, poll_by_hand, read_file, rec_apply, request, rita, t,
    team, ver_apply, write_file,
};

/// `Err(NotFound { space: dev, workflow: export })`.
fn assert_not_found(error: &DeleteError, what: &str) {
    match error {
        DeleteError::NotFound { space, workflow } => {
            assert_eq!(*space, dev(), "{what}: space");
            assert_eq!(*workflow, export(), "{what}: workflow");
        }
        other => panic!("{what}: expected NotFound, got {other:?}"),
    }
}

/// `Err(Leftover { space: dev, workflow: export, source })`, where `*source` is
/// `StorageError::Remove { path, .. }`.
fn assert_leftover(error: &DeleteError, path: &str, what: &str) {
    match error {
        DeleteError::Leftover {
            space,
            workflow,
            source,
        } => {
            assert_eq!(*space, dev(), "{what}: space");
            assert_eq!(*workflow, export(), "{what}: workflow");
            match &**source {
                StorageError::Remove { path: found, .. } => {
                    assert_eq!(found, path, "{what}: the path of the source");
                }
                other => panic!("{what}: expected a source StorageError::Remove, got {other:?}"),
            }
        }
        other => panic!("{what}: expected Leftover, got {other:?}"),
    }
}

#[tokio::test(flavor = "local")]
async fn case_83_a_delete_removes_the_workflow_and_forgets_its_pause_and_its_last_interval() {
    let scene = Scene::new();
    scene.after_32().await;
    ok(scene.case_34().await, "the start, case 34");
    scene.pw(true).await;
    scene.lw().await;
    let rec = scene.rec();

    let deleted = ok(scene.delete_on(&rec, &alice(), t(4)).await, "the delete");

    assert_eq!(
        deleted,
        WorkflowDeleteResponse {
            space: dev(),
            workflow: export(),
            deleted: ver_apply(2, h2(), t(3), "bob", None),
        },
        "the response"
    );
    assert_eq!(rec.calls(), DELETE_CALLS, "the store calls");
    let files = scene.tmp.files();
    assert_eq!(
        files.keys().map(String::as_str).collect::<Vec<_>>(),
        [
            "audit/0000000001.json",
            "audit/0000000002.json",
            "audit/0000000003.json",
            "audit/0000000004.json",
            "removed.json",
        ],
        "the files of DIR"
    );
    assert_eq!(
        files["removed.json"],
        json_of(&rec_apply(2, h2(), t(3), "bob", None)),
        "removed.json is the record of the version 2"
    );
    let trail = scene.trail().await;
    assert_eq!(trail.len(), 4, "the trail: {trail:?}");
    assert_eq!(
        trail[3],
        del(2, t(4), "alice"),
        "the fourth record of the trail"
    );
    assert_eq!(scene.record().await, None, "store.accepted_record");
    assert_eq!(scene.paused().await, None, "store.paused_state");
    assert_eq!(scene.last().await, None, "store.last_interval");
}

#[tokio::test(flavor = "local")]
async fn case_84_a_delete_touches_the_files_of_its_workflow_and_nothing_else() {
    let scene = Scene::new();
    scene.s1().await;
    scene.pw(true).await;
    scene.lw().await;
    ok(
        scene.apply(&alice(), OTHER, None, None).await,
        "the apply of OTHER",
    );
    let in_team = caller("tom", &[("team", AccessLevel::Member)]);
    let applied = ok(
        apply_workflow(
            &scene.store,
            &scene.none,
            &scene.clock,
            &in_team,
            &scene.tmp.team(),
            request(&team(), Y1, None, None),
        )
        .await,
        "the apply in the space team",
    );
    assert_outcome(
        &applied,
        ApplyOutcome::Created,
        1,
        "the apply in the space team",
    );
    write_file(
        &format!("{}/runs/dev/export/x/run.json", scene.tmp.data()),
        b"a run of the workflow\n",
    );
    write_file(
        &format!("{}/active/dev/export/x", scene.tmp.data()),
        b"a marker\n",
    );
    let before = files_of(&scene.tmp.tree());

    ok(scene.delete(&alice(), t(4)).await, "the delete");

    let after = files_of(&scene.tmp.tree());
    let gone = [
        "workflows/dev/export/accepted.json",
        "workflows/dev/export/last-interval.json",
        "workflows/dev/export/paused.json",
        "workflows/dev/export/v1.yaml",
    ];
    let new = [
        "workflows/dev/export/audit/0000000002.json",
        "workflows/dev/export/removed.json",
    ];
    for name in gone {
        assert!(
            before.contains_key(name),
            "before the delete there is {name}"
        );
        assert!(!after.contains_key(name), "{name} is gone");
    }
    let added: Vec<&str> = after
        .keys()
        .map(String::as_str)
        .filter(|name| !before.contains_key(*name))
        .collect();
    assert_eq!(added, new, "the new files");
    for (name, bytes) in &before {
        if gone.contains(&name.as_str()) {
            continue;
        }
        assert_eq!(
            after.get(name),
            Some(bytes),
            "the file {name} has the bytes it had"
        );
    }
}

#[tokio::test(flavor = "local")]
async fn case_85_a_delete_of_a_workflow_that_does_not_exist_is_not_found() {
    let scene = Scene::new();
    let rec = scene.rec();

    let error = err(scene.delete_on(&rec, &alice(), t(0)).await, "the delete");

    assert_not_found(&error, "the delete");
    assert!(!error.removed(), "removed() is false");
    assert_api(
        &api(error),
        ErrorCode::NotFound,
        NOT_FOUND_TEXT,
        "the delete",
    );
    assert_eq!(rec.calls(), ["remove_workflow"], "the store calls");
    assert!(!scene.tmp.data_exists(), "DATA does not exist");
}

#[tokio::test(flavor = "local")]
async fn case_86_a_delete_that_is_not_found_keeps_the_leftovers_of_the_name() {
    let scene = Scene::new();
    let paused = scene.pl(false);
    let last = scene.ll();
    let before = scene.tmp.tree();
    let rec = scene.rec();

    let error = err(scene.delete_on(&rec, &alice(), t(0)).await, "the delete");

    assert_not_found(&error, "the delete");
    assert_eq!(rec.calls(), ["remove_workflow"], "the store calls");
    assert_eq!(scene.tmp.tree(), before, "the call changes nothing");
    assert_eq!(
        read_file(&scene.tmp.in_dir("paused.json")),
        paused,
        "DIR/paused.json is there with its bytes"
    );
    assert_eq!(
        read_file(&scene.tmp.in_dir("last-interval.json")),
        last,
        "DIR/last-interval.json is there with its bytes"
    );
}

#[tokio::test(flavor = "local")]
async fn case_87_a_second_delete_is_not_found_and_the_next_apply_counts_on() {
    let scene = Scene::new();
    scene.sd().await;
    let before = scene.tmp.tree();

    let error = err(scene.delete(&alice(), t(5)).await, "the delete");
    assert_not_found(&error, "the delete");
    assert_eq!(scene.tmp.tree(), before, "the delete changes nothing");

    scene.at(6);
    let applied = ok(scene.apply(&alice(), Y2, None, None).await, "the apply");
    assert_eq!(applied.response.outcome, ApplyOutcome::Created);
    assert_eq!(
        applied.response.accepted,
        ver_apply(3, h2(), t(6), "alice", None),
        "accepted"
    );
    assert_eq!(applied.response.previous, None, "previous");
    assert_eq!(applied.damaged, None, "damaged");
}

#[tokio::test(flavor = "local")]
async fn case_88_a_delete_makes_both_removals_also_when_there_is_nothing_to_forget() {
    let scene = Scene::new();
    scene.s1().await;
    let rec = scene.rec();

    ok(scene.delete_on(&rec, &alice(), t(4)).await, "the delete");

    assert_eq!(rec.calls(), DELETE_CALLS, "the store calls");
}

#[tokio::test(flavor = "local")]
async fn case_89_a_delete_is_complete_at_its_first_poll() {
    // (a) A workflow with a paused state and a last interval.
    let scene = Scene::new();
    scene.s1().await;
    scene.pw(true).await;
    scene.lw().await;
    let rec = scene.rec();
    let alice = alice();
    {
        let mut action = pin!(rec.counted(scene.delete_on(&rec, &alice, t(4))));
        let Poll::Ready(answer) = poll_by_hand(action.as_mut()) else {
            panic!(
                "(a): the delete is pending after its first poll, with the store calls {:?}",
                rec.numbered()
            );
        };
        let response = ok(answer, "(a)");
        assert_eq!(response.deleted.version, 1, "(a): deleted.version");
    }
    let calls = rec.numbered();
    assert_eq!(names_of(&calls), DELETE_CALLS, "(a): the store calls");
    assert!(
        calls.iter().all(|(_, number)| *number == 1),
        "(a): every store call has the poll number 1: {calls:?}"
    );
    assert_eq!(scene.record().await, None, "(a): store.accepted_record");
    assert_eq!(scene.paused().await, None, "(a): store.paused_state");
    assert_eq!(scene.last().await, None, "(a): store.last_interval");

    // (b) No workflow.
    let scene = Scene::new();
    let rec = scene.rec();
    {
        let mut action = pin!(rec.counted(scene.delete_on(&rec, &alice, t(4))));
        let Poll::Ready(answer) = poll_by_hand(action.as_mut()) else {
            panic!(
                "(b): the delete is pending after its first poll, with the store calls {:?}",
                rec.numbered()
            );
        };
        assert_not_found(&err(answer, "(b)"), "(b)");
    }
    assert_eq!(
        rec.numbered(),
        [("remove_workflow", 1)],
        "(b): the store calls, each with its poll number"
    );
    assert!(!scene.tmp.data_exists(), "(b): DATA does not exist");
}

#[tokio::test(flavor = "local")]
async fn case_90_of_two_deletes_at_once_one_removes_and_the_other_finds_nothing() {
    let scene = Scene::new();
    scene.s1().await;
    let alice = alice();

    let answers = tokio::join!(scene.delete(&alice, t(4)), scene.delete(&alice, t(4)));

    let (deleted, error) = match answers {
        (Ok(deleted), Err(error)) | (Err(error), Ok(deleted)) => (deleted, error),
        other => panic!("expected one Ok and one Err, got {other:?}"),
    };
    assert_eq!(deleted.deleted.version, 1, "the one that is Ok");
    assert_not_found(&error, "the other");
}

#[tokio::test(flavor = "local")]
async fn case_91_a_delete_in_a_folder_managed_space_is_a_conflict() {
    for start in ["S0", "S1"] {
        let what = format!("from {start}");
        let scene = Scene::new();
        if start == "S1" {
            scene.s1().await;
        }
        let before = scene.tmp.tree();
        let existed = scene.tmp.data_exists();
        let rec = scene.rec();

        let error = err(
            delete_workflow(
                &rec,
                &alice(),
                &scene.tmp.dev_folder(),
                delete_request(),
                t(4),
            )
            .await,
            &what,
        );

        match &error {
            DeleteError::FolderManaged { space } => assert_eq!(*space, dev(), "{what}"),
            other => panic!("{what}: expected FolderManaged, got {other:?}"),
        }
        assert_api(&api(error), ErrorCode::Conflict, FOLDER_TEXT, &what);
        assert_eq!(rec.calls(), NO_CALLS, "{what}: the store calls");
        assert_eq!(scene.tmp.tree(), before, "{what}: the call changes nothing");
        assert_eq!(
            scene.tmp.data_exists(),
            existed,
            "{what}: the call changes nothing"
        );
        if start == "S1" {
            assert!(
                scene.record().await.is_some(),
                "{what}: the workflow exists afterwards"
            );
        }
    }
}

#[tokio::test(flavor = "local")]
async fn case_92_a_delete_outside_the_admission_or_with_the_values_of_another_space() {
    let scene = Scene::new();
    scene.s1().await;
    let rec = scene.rec();

    let error = err(scene.delete_on(&rec, &rita(), t(4)).await, "the first");
    match &error {
        DeleteError::NotAdmitted { command, space } => {
            assert_eq!(*command, "workflow_delete", "the first: command");
            assert_eq!(*space, dev(), "the first: space");
        }
        other => panic!("the first: expected NotAdmitted, got {other:?}"),
    }
    assert_api(
        &api(error),
        ErrorCode::Internal,
        "workflow_delete was called for the space dev without an admission of the caller to it",
        "the first",
    );
    assert_eq!(rec.calls(), NO_CALLS, "the first: the store calls");

    let error = err(
        delete_workflow(&rec, &alice(), &scene.tmp.team(), delete_request(), t(4)).await,
        "the second",
    );
    match &error {
        DeleteError::OtherSpace {
            command,
            space,
            given,
        } => {
            assert_eq!(*command, "workflow_delete", "the second: command");
            assert_eq!(*space, dev(), "the second: space");
            assert_eq!(*given, team(), "the second: given");
        }
        other => panic!("the second: expected OtherSpace, got {other:?}"),
    }
    assert_api(
        &api(error),
        ErrorCode::Internal,
        "workflow_delete was called for the space dev with the values of the space team",
        "the second",
    );
    assert_eq!(rec.calls(), NO_CALLS, "the second: the store calls");

    assert!(
        scene.record().await.is_some(),
        "the workflow exists afterwards"
    );
}

#[tokio::test(flavor = "local")]
async fn case_93_the_checks_in_front_of_a_delete_are_made_in_their_order() {
    let scene = Scene::new();
    let team_folder = scene.tmp.team_folder();
    let dev_folder = scene.tmp.dev_folder();

    let error = err(
        delete_workflow(&scene.store, &rita(), &team_folder, delete_request(), t(4)).await,
        "(1)",
    );
    assert!(
        matches!(error, DeleteError::NotAdmitted { .. }),
        "(1): expected NotAdmitted, got {error:?}"
    );

    let error = err(
        delete_workflow(&scene.store, &alice(), &team_folder, delete_request(), t(4)).await,
        "(2)",
    );
    assert!(
        matches!(error, DeleteError::OtherSpace { .. }),
        "(2): expected OtherSpace, got {error:?}"
    );

    let error = err(
        delete_workflow(&scene.store, &alice(), &dev_folder, delete_request(), t(4)).await,
        "(3)",
    );
    assert!(
        matches!(error, DeleteError::FolderManaged { .. }),
        "(3): expected FolderManaged, not NotFound, got {error:?}"
    );
}

#[tokio::test(flavor = "local")]
async fn case_94_a_delete_removes_a_workflow_whose_record_is_damaged_and_says_so() {
    let scene = Scene::new();
    scene.start_75().await;
    let applied = ok(scene.case_75(&scene.store).await, "the start, case 75");
    assert_outcome(&applied, ApplyOutcome::Created, 3, "the start, case 75");
    let path = scene.tmp.in_dir("accepted.json");
    write_file(&path, b"{");
    let rec = scene.rec();

    let error = err(scene.delete_on(&rec, &alice(), t(8)).await, "the delete");

    match &error {
        DeleteError::Damaged {
            space,
            workflow,
            path: found,
            version,
        } => {
            assert_eq!(*space, dev(), "space");
            assert_eq!(*workflow, export(), "workflow");
            assert_eq!(*found, path, "path");
            assert_eq!(*version, 3, "version");
        }
        other => panic!("expected Damaged, got {other:?}"),
    }
    assert!(error.removed(), "removed() is true");
    assert_api(
        &api(error),
        ErrorCode::Internal,
        &format!(
            "the workflow export of the space dev was deleted, and its record {path} was damaged: the version that was deleted cannot be shown"
        ),
        "the delete",
    );
    assert_eq!(rec.calls(), DELETE_CALLS, "the store calls");
    assert_eq!(scene.record().await, None, "store.accepted_record");
    assert_eq!(scene.paused().await, None, "store.paused_state");
    let trail = scene.trail().await;
    assert_eq!(
        trail.last(),
        Some(&del(3, t(8), "alice")),
        "the last record of the trail"
    );

    scene.at(9);
    let applied = ok(scene.apply(&alice(), Y1, None, None).await, "the apply");
    assert_outcome(&applied, ApplyOutcome::Created, 4, "the apply");
    assert_eq!(
        applied.damaged,
        Some(scene.tmp.in_dir("removed.json")),
        "the apply: damaged"
    );
}

#[tokio::test(flavor = "local")]
async fn case_95_a_paused_state_that_cannot_be_removed_does_not_stop_the_second_removal() {
    let scene = Scene::new();
    scene.s1().await;
    let paused = json_of(&scene.pw(true).await);
    scene.lw().await;
    assert_eq!(
        read_file(&scene.tmp.in_dir("paused.json")),
        paused,
        "the start: DIR/paused.json"
    );
    let rec = scene.rec_failing(&["remove_paused_state"]);

    let error = err(scene.delete_on(&rec, &alice(), t(4)).await, "the delete");

    assert_leftover(&error, "/x/remove_paused_state", "the delete");
    assert!(error.removed(), "removed() is true");
    assert_api(
        &api(error),
        ErrorCode::Internal,
        DELETE_LEFTOVER_TEXT,
        "the delete",
    );
    assert_eq!(rec.calls(), DELETE_CALLS, "the store calls");
    scene.assert_no_workflow("afterwards").await;
    let names = scene.tmp.file_names();
    assert!(
        names.iter().any(|name| name == "removed.json"),
        "DIR/removed.json is there: {names:?}"
    );
    assert!(
        !names.iter().any(|name| name == "last-interval.json"),
        "DIR/last-interval.json is gone: {names:?}"
    );
    assert_eq!(
        read_file(&scene.tmp.in_dir("paused.json")),
        paused,
        "DIR/paused.json is as it was"
    );
}

#[tokio::test(flavor = "local")]
async fn case_96_the_first_removal_that_failed_is_the_one_that_is_reported() {
    // (a) The last interval cannot be removed.
    let scene = Scene::new();
    scene.s1().await;
    scene.pw(true).await;
    scene.lw().await;
    let rec = scene.rec_failing(&["remove_last_interval"]);
    let error = err(scene.delete_on(&rec, &alice(), t(4)).await, "(a)");
    assert_leftover(&error, "/x/remove_last_interval", "(a)");
    let names = scene.tmp.file_names();
    assert!(
        !names.iter().any(|name| name == "paused.json"),
        "(a): DIR/paused.json is gone: {names:?}"
    );
    scene.assert_no_workflow("(a)").await;

    // (b) Neither can be removed.
    let scene = Scene::new();
    scene.s1().await;
    scene.pw(true).await;
    scene.lw().await;
    let rec = scene.rec_failing(&["remove_paused_state", "remove_last_interval"]);
    let error = err(scene.delete_on(&rec, &alice(), t(4)).await, "(b)");
    assert_leftover(&error, "/x/remove_paused_state", "(b)");
    assert_eq!(rec.calls(), DELETE_CALLS, "(b): the store calls");
    scene.assert_no_workflow("(b)").await;
}

#[tokio::test(flavor = "local")]
async fn case_97_a_leftover_is_reported_before_a_damaged_record() {
    let scene = Scene::new();
    scene.s1().await;
    write_file(&scene.tmp.in_dir("accepted.json"), b"");
    let rec = scene.rec_failing(&["remove_paused_state"]);

    let error = err(scene.delete_on(&rec, &alice(), t(4)).await, "the delete");

    assert!(
        matches!(error, DeleteError::Leftover { .. }),
        "expected Leftover, not Damaged, got {error:?}"
    );
    assert!(error.removed(), "removed() is true");
    scene.assert_no_workflow("afterwards").await;
}

#[tokio::test(flavor = "local")]
async fn case_98_an_error_of_the_removal_leaves_the_workflow_and_its_leftovers() {
    let scene = Scene::new();
    scene.s1().await;
    let paused = scene.pw(true).await;
    let before = scene.tmp.tree();
    let rec = scene.rec_failing(&["remove_workflow"]);

    let error = err(scene.delete_on(&rec, &alice(), t(4)).await, "the delete");

    assert!(
        matches!(error, DeleteError::Store(ChangeWorkflowError::Storage(_))),
        "expected Store(Storage), got {error:?}"
    );
    assert!(!error.removed(), "removed() is false");
    assert_api(
        &api(error),
        ErrorCode::Internal,
        "cannot read the file /x",
        "the delete",
    );
    assert_eq!(rec.calls(), ["remove_workflow"], "the store calls");
    assert_eq!(scene.tmp.tree(), before, "the call changes nothing");
    assert_eq!(
        scene.record().await,
        Some(rec_apply(1, h1(), t(0), "alice", None)),
        "the workflow is there"
    );
    assert_eq!(
        scene.paused().await,
        Some(paused),
        "its paused state is there"
    );
}
