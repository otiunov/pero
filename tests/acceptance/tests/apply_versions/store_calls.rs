//! Apply, the store calls and the base version: the cases 60 to 67 (ST3 to ST7, GN6, PS1,
//! ER3, ER5, and the example E4).

use std::error::Error;
use std::pin::pin;

use pero_contracts::api::{ApplyOutcome, ErrorCode};
use pero_preflight::ApplyError;
use pero_state::{ChangeWorkflowError, StorageError};

use crate::support::{
    CREATE_CALLS, NO_CALLS, NOVAR, Scene, Y1, Y2, Y3, alice, api, assert_api, assert_outcome, bob,
    dev, err, export, h2, h3, hold_pool, names_of, ok, one_poll_number, own_runtime, polled,
    refused, user,
};

#[tokio::test(flavor = "local")]
async fn case_60_the_store_calls_of_an_apply_are_those_of_st3_and_no_others() {
    let scene = Scene::new();
    let rec = scene.rec();
    let alice = alice();

    let applied = ok(
        scene.apply_on(&rec, &alice, Y1, None, None).await,
        "the first",
    );
    assert_outcome(&applied, ApplyOutcome::Created, 1, "the first");
    assert_eq!(rec.calls(), CREATE_CALLS, "the first: created");

    let applied = ok(
        scene.apply_on(&rec, &alice, Y2, None, None).await,
        "the second",
    );
    assert_outcome(&applied, ApplyOutcome::Replaced, 2, "the second");
    assert_eq!(
        rec.calls(),
        ["accepted_record", "accept_workflow"],
        "the second: replaced"
    );

    let applied = ok(
        scene.apply_on(&rec, &alice, Y2, None, None).await,
        "the third",
    );
    assert_outcome(&applied, ApplyOutcome::Unchanged, 2, "the third");
    assert_eq!(
        rec.calls(),
        ["accepted_record", "accept_workflow"],
        "the third: unchanged"
    );

    let applied = ok(
        scene.apply_on(&rec, &alice, Y1, None, Some(2)).await,
        "the fourth",
    );
    assert_outcome(&applied, ApplyOutcome::Replaced, 3, "the fourth");
    assert_eq!(rec.calls(), ["accept_workflow"], "the fourth: replaced");

    let error = err(
        scene.apply_on(&rec, &alice, Y2, None, Some(2)).await,
        "the fifth",
    );
    assert!(
        matches!(
            error,
            ApplyError::Store(ChangeWorkflowError::Conflict { .. })
        ),
        "the fifth: expected a conflict, got {error:?}"
    );
    assert_eq!(rec.calls(), ["accept_workflow"], "the fifth: a conflict");

    refused(
        scene.apply_on(&rec, &alice, NOVAR, None, None).await,
        "the sixth",
    );
    assert_eq!(rec.calls(), NO_CALLS, "the sixth: refused");
}

/// A conflict of a base version: the variant with its four members, `api`, and that the
/// call changes nothing.
async fn assert_conflict(scene: &Scene, text: &str, base: u32, found: Option<u32>, message: &str) {
    let what = format!("the base version {base}");
    let before = scene.tmp.tree();
    let existed = scene.tmp.data_exists();

    let error = err(scene.apply(&alice(), text, None, Some(base)).await, &what);

    match &error {
        ApplyError::Store(ChangeWorkflowError::Conflict {
            space,
            workflow,
            base: named,
            found: accepted,
        }) => {
            assert_eq!(*space, dev(), "{what}: space");
            assert_eq!(*workflow, export(), "{what}: workflow");
            assert_eq!(*named, base, "{what}: base");
            assert_eq!(*accepted, found, "{what}: found");
        }
        other => panic!("{what}: expected Store(Conflict), got {other:?}"),
    }
    assert_api(&api(error), ErrorCode::Conflict, message, &what);
    assert_eq!(scene.tmp.tree(), before, "{what}: the call changes nothing");
    assert_eq!(
        scene.tmp.data_exists(),
        existed,
        "{what}: the call changes nothing"
    );
}

#[tokio::test(flavor = "local")]
async fn case_61_a_base_version_that_is_not_the_accepted_one_is_a_conflict() {
    let scene = Scene::new();
    scene.s2().await;

    // E4.
    let error = err(scene.apply(&alice(), Y1, None, Some(1)).await, "E4");
    let json = match serde_json::to_value(api(error)) {
        Ok(json) => json,
        Err(error) => panic!("the error cannot be written as JSON: {error}"),
    };
    assert_eq!(
        json,
        serde_json::json!({
            "code": "conflict",
            "message": "the workflow export of the space dev is not at the version 1: its accepted version is 2"
        }),
        "the JSON of the error is that of E4"
    );

    assert_conflict(
        &scene,
        Y1,
        1,
        Some(2),
        "the workflow export of the space dev is not at the version 1: its accepted version is 2",
    )
    .await;
    assert_conflict(
        &scene,
        Y1,
        0,
        Some(2),
        "the workflow export of the space dev is not at the version 0: its accepted version is 2",
    )
    .await;
    assert_conflict(
        &scene,
        Y1,
        7,
        Some(2),
        "the workflow export of the space dev is not at the version 7: its accepted version is 2",
    )
    .await;
    // The accepted text with a stale base version.
    assert_conflict(
        &scene,
        Y2,
        1,
        Some(2),
        "the workflow export of the space dev is not at the version 1: its accepted version is 2",
    )
    .await;
}

#[tokio::test(flavor = "local")]
async fn case_62_every_base_version_conflicts_for_a_workflow_that_does_not_exist() {
    let scene = Scene::new();
    assert_conflict(
        &scene,
        Y1,
        1,
        None,
        "the workflow export of the space dev is not at the version 1: it does not exist",
    )
    .await;
    assert_conflict(
        &scene,
        Y1,
        0,
        None,
        "the workflow export of the space dev is not at the version 0: it does not exist",
    )
    .await;
    assert!(
        !scene.tmp.data_exists(),
        "from S0, DATA still does not exist"
    );

    let scene = Scene::new();
    scene.sd().await;
    assert_conflict(
        &scene,
        Y1,
        2,
        None,
        "the workflow export of the space dev is not at the version 2: it does not exist",
    )
    .await;
}

#[tokio::test(flavor = "local")]
async fn case_63_the_accepted_text_with_the_accepted_version_as_its_base_is_unchanged() {
    let scene = Scene::new();
    scene.s1().await;
    let before = scene.tmp.tree();

    let applied = ok(scene.apply(&alice(), Y1, None, Some(1)).await, "the apply");

    assert_outcome(&applied, ApplyOutcome::Unchanged, 1, "the apply");
    assert_eq!(scene.tmp.tree(), before, "the call changes nothing");
}

#[tokio::test(flavor = "local")]
async fn case_64_of_two_applies_with_the_same_base_version_exactly_one_is_accepted() {
    let scene = Scene::new();
    scene.s1().await;
    let alice = alice();
    let bob = bob();

    let (of_alice, of_bob) = tokio::join!(
        scene.apply(&alice, Y2, None, Some(1)),
        scene.apply(&bob, Y3, None, Some(1)),
    );

    let (applied, error, hash, name) = match (of_alice, of_bob) {
        (Ok(applied), Err(error)) => (applied, error, h2(), "alice"),
        (Err(error), Ok(applied)) => (applied, error, h3(), "bob"),
        other => panic!("expected exactly one Ok, got {other:?}"),
    };
    assert_outcome(&applied, ApplyOutcome::Replaced, 2, "the one that is Ok");
    match &error {
        ApplyError::Store(ChangeWorkflowError::Conflict { base, found, .. }) => {
            assert_eq!(*base, 1, "the conflict: base");
            assert_eq!(*found, Some(2), "the conflict: found");
        }
        other => panic!("the other: expected Store(Conflict), got {other:?}"),
    }
    let Some(record) = scene.record().await else {
        panic!("the workflow does not exist after the two applies");
    };
    assert_eq!(record.version, 2, "the record: version");
    assert_eq!(
        record.hash, hash,
        "the record: the hash of the one that is Ok"
    );
    assert_eq!(
        record.accepted_by,
        user(name),
        "the record: the caller of the one that is Ok"
    );
}

#[test]
fn case_65_a_the_store_calls_of_a_create_fall_into_one_poll_after_the_check() {
    own_runtime(async {
        let scene = Scene::new();
        scene.pl(false);
        scene.ll();
        let rec = scene.rec();
        let alice = alice();
        let pool = hold_pool();

        let mut action = pin!(rec.counted(scene.apply_on(&rec, &alice, Y1, None, None)));
        polled(action.as_mut(), 50, "the apply of Y1", || {
            assert_eq!(
                rec.calls(),
                NO_CALLS,
                "REC noted a call while the pool is held"
            );
        })
        .await;
        assert_eq!(rec.polls(), 50, "the case polled the action 50 times");

        pool.open().await;
        let applied = ok(action.await, "the apply after the gate");

        assert_outcome(
            &applied,
            ApplyOutcome::Created,
            1,
            "the apply after the gate",
        );
        let calls = rec.numbered();
        assert_eq!(names_of(&calls), CREATE_CALLS, "the store calls");
        let number = one_poll_number(&calls, "the apply");
        assert!(
            number > 50,
            "the poll number of the store calls is {number}, which is not greater than 50"
        );
        assert_eq!(scene.paused().await, None, "store.paused_state");
        assert_eq!(scene.last().await, None, "store.last_interval");
    });
}

#[tokio::test(flavor = "local")]
async fn case_65_b_the_store_calls_of_every_kind_of_apply_fall_into_one_poll() {
    let scene = Scene::new();
    scene.pl(false);
    scene.ll();
    let rec = scene.rec();
    let alice = alice();

    let applied = ok(
        rec.counted(scene.apply_on(&rec, &alice, Y1, None, None))
            .await,
        "the first",
    );
    assert_outcome(&applied, ApplyOutcome::Created, 1, "the first");
    let calls = rec.numbered();
    assert_eq!(names_of(&calls), CREATE_CALLS, "the first: four calls");
    one_poll_number(&calls, "the first");

    let applied = ok(
        rec.counted(scene.apply_on(&rec, &alice, Y2, None, None))
            .await,
        "the second",
    );
    assert_outcome(&applied, ApplyOutcome::Replaced, 2, "the second");
    let calls = rec.numbered();
    assert_eq!(calls.len(), 2, "the second: two calls: {calls:?}");
    one_poll_number(&calls, "the second");

    let applied = ok(
        rec.counted(scene.apply_on(&rec, &alice, Y2, Some("/x"), None))
            .await,
        "the third",
    );
    assert_outcome(&applied, ApplyOutcome::Unchanged, 2, "the third");
    let calls = rec.numbered();
    assert_eq!(calls.len(), 2, "the third: two calls: {calls:?}");
    one_poll_number(&calls, "the third");

    let applied = ok(
        rec.counted(scene.apply_on(&rec, &alice, Y1, None, Some(2)))
            .await,
        "the fourth",
    );
    assert_outcome(&applied, ApplyOutcome::Replaced, 3, "the fourth");
    let calls = rec.numbered();
    assert_eq!(calls.len(), 1, "the fourth: one call: {calls:?}");
    one_poll_number(&calls, "the fourth");
}

#[tokio::test(flavor = "local")]
async fn case_66_an_error_of_the_accept_is_returned_as_it_is_after_the_leftovers_are_gone() {
    let scene = Scene::new();
    scene.pl(true);
    scene.ll();
    let rec = scene.rec_failing(&["accept_workflow"]);

    let error = err(
        scene.apply_on(&rec, &alice(), Y1, None, None).await,
        "the apply",
    );

    match &error {
        ApplyError::Store(ChangeWorkflowError::Storage(StorageError::Read { .. })) => {}
        other => panic!("expected Store(Storage(Read)), got {other:?}"),
    }
    assert!(error.source().is_some(), "source() is Some");
    assert_api(
        &api(error),
        ErrorCode::Internal,
        "cannot read the file /x",
        "the apply",
    );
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
    scene.assert_no_workflow("after the apply").await;
}

#[tokio::test(flavor = "local")]
async fn case_67_an_error_of_the_look_at_the_record_only_keeps_the_leftovers() {
    let scene = Scene::new();
    scene.pl(true);
    let rec = scene.rec_failing(&["accepted_record"]);

    let applied = ok(
        scene.apply_on(&rec, &alice(), Y1, None, None).await,
        "the apply",
    );

    assert_outcome(&applied, ApplyOutcome::Created, 1, "the apply");
    assert_eq!(
        rec.calls(),
        ["accepted_record", "accept_workflow"],
        "the store calls"
    );
    let Some(paused) = scene.paused().await else {
        panic!("store.paused_state of the FileStore is None after the apply");
    };
    assert!(paused.paused, "the paused state is still that of PL(true)");
}
