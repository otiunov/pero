//! The paused state and the last interval: the cases 69 to 74 (PS1 to PS3, ST3, ST5, ER3).

use std::error::Error;

use pero_contracts::api::{ApplyOutcome, ErrorCode};
use pero_preflight::ApplyError;
use pero_state::StorageError;

use crate::support::{
    APPLY_LEFTOVER_TEXT, FRAME, NOVAR, Scene, Y1, Y2, alice, api, assert_api, assert_outcome, dev,
    err, export, ok, read_file, refused,
};

#[tokio::test(flavor = "local")]
async fn case_69_an_apply_that_creates_a_workflow_forgets_the_leftovers_of_its_name() {
    for flag in [false, true] {
        let what = format!("with PL({flag}) and LL");
        let scene = Scene::new();
        scene.pl(flag);
        scene.ll();

        let applied = ok(scene.apply(&alice(), Y1, None, None).await, &what);

        assert_outcome(&applied, ApplyOutcome::Created, 1, &what);
        assert_eq!(scene.paused().await, None, "{what}: store.paused_state");
        assert_eq!(scene.last().await, None, "{what}: store.last_interval");
        let names = scene.tmp.file_names();
        assert!(
            !names.iter().any(|name| name == "paused.json"),
            "{what}: DIR/paused.json is gone: {names:?}"
        );
        assert!(
            !names.iter().any(|name| name == "last-interval.json"),
            "{what}: DIR/last-interval.json is gone: {names:?}"
        );
    }
}

#[tokio::test(flavor = "local")]
async fn case_70_a_name_that_was_deleted_starts_afresh() {
    let scene = Scene::new();
    scene.sd().await;
    scene.pl(true);

    scene.at(6);
    let applied = ok(scene.apply(&alice(), Y2, None, None).await, "the apply");

    assert_outcome(&applied, ApplyOutcome::Created, 3, "the apply");
    assert_eq!(applied.response.previous, None, "previous");
    assert_eq!(scene.paused().await, None, "store.paused_state");
}

#[tokio::test(flavor = "local")]
async fn case_71_an_apply_for_a_workflow_that_exists_keeps_its_pause_and_its_last_interval() {
    let scene = Scene::new();
    scene.s1().await;
    let paused = scene.pw(true).await;
    let last = scene.lw().await;
    let alice = alice();

    // Each action with the outcome and the version that the case names for it.
    let replace = (Y2, None, None);
    let new_root = (Y2, Some("/x"), None);
    let with_a_base = (Y1, None, Some(2));
    let actions = [
        ("the replace", replace, ApplyOutcome::Replaced, 2),
        (
            "the unchanged apply that changes the root",
            new_root,
            ApplyOutcome::Unchanged,
            2,
        ),
        ("the same again", new_root, ApplyOutcome::Unchanged, 2),
        (
            "the replace with a base version",
            with_a_base,
            ApplyOutcome::Replaced,
            3,
        ),
    ];
    for (what, (text, root, base), outcome, version) in actions {
        let applied = ok(scene.apply(&alice, text, root, base).await, what);
        assert_outcome(&applied, outcome, version, what);
        assert_eq!(
            scene.paused().await,
            Some(paused.clone()),
            "{what}: store.paused_state"
        );
        assert_eq!(
            scene.last().await,
            Some(last.clone()),
            "{what}: store.last_interval"
        );
    }
}

#[tokio::test(flavor = "local")]
async fn case_72_an_apply_that_conflicts_or_is_refused_keeps_the_leftovers() {
    let scene = Scene::new();
    scene.pl(false);
    scene.ll();
    let before = scene.tmp.tree();

    let error = err(
        scene.apply(&alice(), Y1, None, Some(1)).await,
        "the apply with a base version",
    );
    assert_api(
        &api(error),
        ErrorCode::Conflict,
        "the workflow export of the space dev is not at the version 1: it does not exist",
        "the apply with a base version",
    );
    assert_eq!(
        scene.tmp.tree(),
        before,
        "the apply with a base version changes nothing"
    );

    let (_, refusal) = refused(
        scene.apply(&alice(), NOVAR, None, None).await,
        "the apply of NOVAR",
    );
    assert_api(
        &refusal,
        ErrorCode::Invalid,
        &format!("{FRAME}the space dev has no variable MISSING"),
        "the apply of NOVAR",
    );
    assert_eq!(
        scene.tmp.tree(),
        before,
        "the apply of NOVAR changes nothing"
    );
}

/// The members of `ApplyError::Leftover` of the cases 73 and 74.
fn assert_leftover(error: &ApplyError, path: &str) {
    match error {
        ApplyError::Leftover {
            space,
            workflow,
            source,
        } => {
            assert_eq!(*space, dev(), "space");
            assert_eq!(*workflow, export(), "workflow");
            match &**source {
                StorageError::Remove { path: found, .. } => {
                    assert_eq!(found, path, "the path of the source");
                }
                other => panic!("expected a source StorageError::Remove, got {other:?}"),
            }
        }
        other => panic!("expected Leftover, got {other:?}"),
    }
}

#[tokio::test(flavor = "local")]
async fn case_73_a_paused_state_that_cannot_be_removed_stops_the_apply() {
    let scene = Scene::new();
    scene.pl(true);
    scene.ll();
    let before = scene.tmp.tree();
    let rec = scene.rec_failing(&["remove_paused_state"]);

    let error = err(
        scene.apply_on(&rec, &alice(), Y1, None, None).await,
        "the apply",
    );

    assert_leftover(&error, "/x/remove_paused_state");
    assert!(error.source().is_some(), "source() is Some");
    assert_api(
        &api(error),
        ErrorCode::Internal,
        APPLY_LEFTOVER_TEXT,
        "the apply",
    );
    assert_eq!(
        rec.calls(),
        ["accepted_record", "remove_paused_state"],
        "the store calls"
    );
    assert_eq!(scene.tmp.tree(), before, "the call changes nothing");
    scene.assert_no_workflow("after the apply").await;
}

#[tokio::test(flavor = "local")]
async fn case_74_a_last_interval_that_cannot_be_removed_stops_the_apply() {
    let scene = Scene::new();
    scene.pl(true);
    let last = scene.ll();
    let rec = scene.rec_failing(&["remove_last_interval"]);

    let error = err(
        scene.apply_on(&rec, &alice(), Y1, None, None).await,
        "the apply",
    );

    assert_leftover(&error, "/x/remove_last_interval");
    assert_eq!(
        rec.calls(),
        [
            "accepted_record",
            "remove_paused_state",
            "remove_last_interval"
        ],
        "the store calls"
    );
    let names = scene.tmp.file_names();
    assert!(
        !names.iter().any(|name| name == "paused.json"),
        "DIR/paused.json is gone: {names:?}"
    );
    assert_eq!(
        read_file(&scene.tmp.in_dir("last-interval.json")),
        last,
        "DIR/last-interval.json is as it was"
    );
    scene.assert_no_workflow("after the apply").await;
}
