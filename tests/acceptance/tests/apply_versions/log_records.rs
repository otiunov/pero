//! The log: case 99 (LG2).

use pero_contracts::api::{ApiError, ApplyOutcome, ErrorCode};

use crate::support::{
    NOVAR, Scene, Y1, Y2, alice, api, assert_outcome, dev, err, ok, request, rita, t,
};

#[tokio::test(flavor = "local")]
async fn case_99_no_everyday_call_writes_a_log_record() {
    let scene = Scene::new();
    let alice = alice();
    let mut errors: Vec<ApiError> = Vec::new();

    // A create, an unchanged apply and a replace.
    scene.at(0);
    let applied = ok(scene.apply(&alice, Y1, None, None).await, "the create");
    assert_outcome(&applied, ApplyOutcome::Created, 1, "the create");
    let applied = ok(scene.apply(&alice, Y1, None, None).await, "the unchanged");
    assert_outcome(&applied, ApplyOutcome::Unchanged, 1, "the unchanged");
    let applied = ok(scene.apply(&alice, Y2, None, None).await, "the replace");
    assert_outcome(&applied, ApplyOutcome::Replaced, 2, "the replace");

    // A conflict of a base version, a refused file, a folder-managed space, a caller that
    // is not admitted.
    errors.push(api(err(
        scene.apply(&alice, Y1, None, Some(1)).await,
        "the conflict",
    )));
    errors.push(api(err(
        scene.apply(&alice, NOVAR, None, None).await,
        "the refused file",
    )));
    errors.push(api(err(
        scene
            .apply_in(
                &scene.tmp.dev_folder(),
                &scene.none,
                &alice,
                request(&dev(), Y1, None, None),
            )
            .await,
        "the apply with DEV_FOLDER",
    )));
    errors.push(api(err(
        scene.apply(&rita(), Y1, None, None).await,
        "the apply by rita",
    )));

    // A delete, and a delete that is not found.
    let deleted = ok(scene.delete(&alice, t(4)).await, "the delete");
    assert_eq!(deleted.deleted.version, 2, "the delete");
    errors.push(api(err(
        scene.delete(&alice, t(5)).await,
        "the delete that is not found",
    )));

    let codes: Vec<ErrorCode> = errors.iter().map(|error| error.code).collect();
    assert_eq!(
        codes,
        [
            ErrorCode::Conflict,
            ErrorCode::Invalid,
            ErrorCode::Conflict,
            ErrorCode::Internal,
            ErrorCode::NotFound,
        ],
        "the codes of the five errors: {errors:?}"
    );
    scene.assert_no_log("the case");
}
