//! Apply, what is accepted: the cases 29 to 42 (ST1, ST2, ST7, AN1 to AN3, CK2, CK6 and the
//! examples E1 to E3).

use std::collections::BTreeSet;

use pero_contracts::ContentHash;
use pero_contracts::api::{AcceptedVersion, ApplyOutcome, ErrorCode, WorkflowApplyResponse};
use pero_contracts::state::{AcceptedThrough, Actor};
use pero_preflight::check_file;
use pero_state::{AcceptedCopy, NewVersion, WorkflowStore};

use crate::support::{
    CRLF, CRLF_HASH_TEXT, DOT, FRAME, H1_TEXT, OTHER, Scene, Y1, Y2, acc_apply, alice, assert_api,
    assert_outcome, bob, create_folder, dev, export, h1, h2, hash, json_of, ok, rec, rec_apply,
    refused, t, two_o_clock, ver_apply, workflow,
};

const ALICE_ROOT: &str = "/home/alice/portal";
const BOB_ROOT: &str = "/home/bob/portal";

#[tokio::test(flavor = "local")]
async fn case_29_a_first_apply_creates_the_version_1() {
    let scene = Scene::new();

    let applied = ok(scene.case_29().await, "the apply");

    assert_eq!(
        applied.response,
        WorkflowApplyResponse {
            space: dev(),
            workflow: export(),
            outcome: ApplyOutcome::Created,
            previous: None,
            accepted: ver_apply(1, h1(), t(0), "alice", Some(ALICE_ROOT)),
        },
        "the response"
    );
    // E1.
    let json = match serde_json::to_value(&applied.response) {
        Ok(json) => json,
        Err(error) => panic!("the response cannot be written as JSON: {error}"),
    };
    assert_eq!(
        json,
        serde_json::json!({
            "space": "dev",
            "workflow": "export",
            "outcome": "created",
            "accepted": {
                "version": 1,
                "hash": H1_TEXT,
                "accepted_at": "2026-12-25T03:00:00.000Z",
                "accepted_by": { "kind": "user", "name": "alice" },
                "through": "apply",
                "source_root": "/home/alice/portal"
            }
        }),
        "the JSON of the response is that of E1"
    );
    assert_eq!(applied.damaged, None, "damaged");
    assert_eq!(applied.definition.name, export(), "definition.name");

    let files = scene.tmp.files();
    assert_eq!(
        files.keys().map(String::as_str).collect::<Vec<_>>(),
        ["accepted.json", "audit/0000000001.json", "v1.yaml"],
        "the files of DIR"
    );
    assert_eq!(
        files["accepted.json"],
        json_of(&rec_apply(1, h1(), t(0), "alice", Some(ALICE_ROOT))),
        "accepted.json is the record"
    );
    assert_eq!(
        files["v1.yaml"],
        Y1.as_bytes(),
        "v1.yaml has the bytes of Y1"
    );
    assert_eq!(
        scene.trail().await,
        [acc_apply(1, h1(), t(0), "alice")],
        "the trail"
    );
}

#[tokio::test(flavor = "local")]
async fn case_30_after_an_apply_the_store_holds_the_record_and_the_text() {
    let scene = Scene::new();
    ok(scene.case_29().await, "the apply of case 29");

    let copy = ok(
        scene.store.accepted_workflow(&dev(), &export()).await,
        "accepted_workflow",
    );

    assert_eq!(
        copy,
        Some(AcceptedCopy {
            record: rec_apply(1, h1(), t(0), "alice", Some(ALICE_ROOT)),
            yaml: Y1.to_owned(),
        })
    );
}

#[tokio::test(flavor = "local")]
async fn case_31_the_accepted_text_from_the_same_root_changes_nothing() {
    let scene = Scene::new();
    ok(scene.case_29().await, "the apply of case 29");
    let before = scene.tmp.tree();

    scene.at(1);
    let applied = ok(
        scene.apply(&bob(), Y1, Some(ALICE_ROOT), None).await,
        "the apply",
    );

    let record = ver_apply(1, h1(), t(0), "alice", Some(ALICE_ROOT));
    assert_eq!(applied.response.outcome, ApplyOutcome::Unchanged);
    assert_eq!(applied.response.accepted, record, "accepted");
    assert_eq!(applied.response.previous, Some(record), "previous");
    assert_eq!(scene.tmp.tree(), before, "the call changes nothing");
}

#[tokio::test(flavor = "local")]
async fn case_32_the_accepted_text_from_another_root_changes_the_root_alone() {
    let scene = Scene::new();
    ok(scene.case_29().await, "the apply of case 29");
    let copy_before = scene.tmp.files()["v1.yaml"].clone();

    scene.at(2);
    let first = ok(
        scene.apply(&bob(), Y1, Some(BOB_ROOT), None).await,
        "the first apply",
    );

    assert_eq!(first.response.outcome, ApplyOutcome::Unchanged, "the first");
    assert_eq!(
        first.response.accepted,
        ver_apply(1, h1(), t(0), "alice", Some(BOB_ROOT)),
        "the first: accepted"
    );
    assert_eq!(
        first.response.previous,
        Some(ver_apply(1, h1(), t(0), "alice", Some(ALICE_ROOT))),
        "the first: previous"
    );
    let files = scene.tmp.files();
    assert_eq!(
        files["accepted.json"],
        json_of(&rec_apply(1, h1(), t(0), "alice", Some(BOB_ROOT))),
        "accepted.json is the record with the root of Bob"
    );
    assert_eq!(files["v1.yaml"], copy_before, "v1.yaml is as it was");
    assert_eq!(
        scene.trail().await,
        [
            acc_apply(1, h1(), t(0), "alice"),
            acc_apply(1, h1(), t(2), "bob"),
        ],
        "the trail"
    );

    let before = scene.tmp.tree();
    scene.at(3);
    let second = ok(
        scene.apply(&bob(), Y1, Some(BOB_ROOT), None).await,
        "the second apply",
    );
    assert_eq!(scene.tmp.tree(), before, "the second call changes nothing");
    assert_eq!(
        second.response.outcome,
        ApplyOutcome::Unchanged,
        "the second"
    );
    assert_eq!(
        second.response.previous.as_ref(),
        Some(&second.response.accepted),
        "the second: previous equals accepted"
    );
    assert_eq!(
        second.response.accepted,
        ver_apply(1, h1(), t(0), "alice", Some(BOB_ROOT)),
        "the second: accepted"
    );
}

#[tokio::test(flavor = "local")]
async fn case_33_the_accepted_text_without_a_root_takes_the_root_away() {
    let scene = Scene::new();
    scene.at(0);
    let start = ok(
        scene.apply(&alice(), Y1, Some("/r"), None).await,
        "the start",
    );
    assert_outcome(&start, ApplyOutcome::Created, 1, "the start");
    let names_before = scene.tmp.file_names();

    scene.at(1);
    let first = ok(scene.apply(&alice(), Y1, None, None).await, "the first");
    assert_eq!(first.response.outcome, ApplyOutcome::Unchanged, "the first");
    assert_eq!(
        first.response.accepted.source_root, None,
        "the first: accepted.source_root"
    );
    let Some(previous) = &first.response.previous else {
        panic!("the first names no previous version: {:?}", first.response);
    };
    assert_eq!(
        previous.source_root.as_deref(),
        Some("/r"),
        "the first: previous.source_root"
    );
    let new: Vec<String> = scene
        .tmp
        .file_names()
        .into_iter()
        .filter(|name| !names_before.contains(name))
        .collect();
    assert_eq!(
        new,
        ["audit/0000000002.json"],
        "the one new file of DIR after the first"
    );

    let before = scene.tmp.tree();
    let second = ok(scene.apply(&alice(), Y1, None, None).await, "the second");
    assert_eq!(
        second.response.outcome,
        ApplyOutcome::Unchanged,
        "the second"
    );
    assert_eq!(scene.tmp.tree(), before, "the second call changes nothing");
}

#[tokio::test(flavor = "local")]
async fn case_34_another_text_with_the_right_base_version_replaces_the_version() {
    let scene = Scene::new();
    scene.after_32().await;

    let applied = ok(scene.case_34().await, "the apply");

    assert_eq!(applied.response.outcome, ApplyOutcome::Replaced);
    assert_eq!(
        applied.response.accepted,
        ver_apply(2, h2(), t(3), "bob", None),
        "accepted"
    );
    assert_eq!(
        applied.response.previous,
        Some(ver_apply(1, h1(), t(0), "alice", Some(BOB_ROOT))),
        "previous"
    );
    let files = scene.tmp.files();
    assert_eq!(
        files.keys().map(String::as_str).collect::<Vec<_>>(),
        [
            "accepted.json",
            "audit/0000000001.json",
            "audit/0000000002.json",
            "audit/0000000003.json",
            "v2.yaml",
        ],
        "the files of DIR"
    );
    assert_eq!(
        files["v2.yaml"],
        Y2.as_bytes(),
        "v2.yaml has the bytes of Y2"
    );
    let trail = scene.trail().await;
    assert_eq!(trail.len(), 3, "the trail: {trail:?}");
    assert_eq!(
        trail[2],
        acc_apply(2, h2(), t(3), "bob"),
        "the third record of the trail"
    );
}

#[tokio::test(flavor = "local")]
async fn case_35_another_text_without_a_base_version_replaces_the_version() {
    let scene = Scene::new();
    scene.s1().await;

    scene.at(1);
    let applied = ok(scene.apply(&bob(), Y2, None, None).await, "the apply");

    assert_outcome(&applied, ApplyOutcome::Replaced, 2, "the apply");
    assert_eq!(
        applied
            .response
            .previous
            .as_ref()
            .map(|previous| previous.version),
        Some(1),
        "previous.version"
    );
}

#[tokio::test(flavor = "local")]
async fn case_36_a_text_that_was_accepted_before_gets_a_new_version() {
    let scene = Scene::new();
    scene.s2().await;

    scene.at(2);
    let applied = ok(scene.apply(&alice(), Y1, None, None).await, "the apply");

    assert_eq!(applied.response.outcome, ApplyOutcome::Replaced);
    assert_eq!(
        applied.response.accepted,
        ver_apply(3, h1(), t(2), "alice", None),
        "accepted"
    );
    let files = scene.tmp.files();
    let copies: Vec<&str> = files
        .keys()
        .map(String::as_str)
        .filter(|name| name.ends_with(".yaml"))
        .collect();
    assert_eq!(copies, ["v3.yaml"], "the copies of DIR");
    assert_eq!(
        files["v3.yaml"],
        Y1.as_bytes(),
        "v3.yaml has the bytes of Y1"
    );
}

#[tokio::test(flavor = "local")]
async fn case_37_the_workflow_of_an_apply_is_the_name_of_the_file() {
    let scene = Scene::new();
    scene.s1().await;
    let before = pero_acceptance::tree(std::path::Path::new(&scene.tmp.dir()));

    let applied = ok(scene.apply(&alice(), OTHER, None, None).await, "the apply");

    assert_eq!(applied.response.outcome, ApplyOutcome::Created);
    assert_eq!(
        applied.response.workflow,
        workflow("nightly-load"),
        "response.workflow"
    );
    assert_eq!(
        applied.definition.name,
        workflow("nightly-load"),
        "definition.name"
    );
    let names = ok(scene.store.workflow_names(&dev()).await, "workflow_names");
    assert_eq!(names, [export(), workflow("nightly-load")]);
    assert_eq!(
        pero_acceptance::tree(std::path::Path::new(&scene.tmp.dir())),
        before,
        "everything below DIR is as it was"
    );
}

#[tokio::test(flavor = "local")]
async fn case_38_a_record_that_the_reload_wrote_is_a_record_like_every_other() {
    let scene = Scene::new();
    let reloaded = NewVersion {
        space: dev(),
        workflow: export(),
        yaml: Y1.to_owned(),
        accepted_at: two_o_clock(),
        accepted_by: Actor::Daemon,
        through: AcceptedThrough::Reload,
        source_root: Some("/srv/src".to_owned()),
        source_file: Some("/srv/src/pero/export.yaml".to_owned()),
    };
    ok(
        scene.store.accept_workflow(&reloaded, None).await,
        "the record of the start",
    );
    let of_the_reload = |root: &str| {
        AcceptedVersion::new(&rec(
            1,
            h1(),
            two_o_clock(),
            Actor::Daemon,
            AcceptedThrough::Reload,
            Some(root),
            Some("/srv/src/pero/export.yaml"),
        ))
    };

    scene.at(0);
    let first = ok(
        scene.apply(&alice(), Y1, Some(ALICE_ROOT), None).await,
        "the first",
    );
    assert_eq!(first.response.outcome, ApplyOutcome::Unchanged, "the first");
    assert_eq!(
        first.response.accepted,
        of_the_reload(ALICE_ROOT),
        "the first: accepted"
    );
    assert_eq!(
        first.response.previous,
        Some(of_the_reload("/srv/src")),
        "the first: previous"
    );

    scene.at(1);
    let second = ok(scene.apply(&bob(), Y2, None, None).await, "the second");
    assert_eq!(
        second.response.outcome,
        ApplyOutcome::Replaced,
        "the second"
    );
    assert_eq!(
        second.response.accepted,
        ver_apply(2, h2(), t(1), "bob", None),
        "the second: accepted, without a source_file"
    );
    assert_eq!(
        second.response.previous,
        Some(first.response.accepted),
        "the second: previous is the accepted of the first"
    );
}

#[tokio::test(flavor = "local")]
async fn case_39_the_text_is_stored_byte_for_byte() {
    let scene = Scene::new();
    assert_eq!(CRLF, Y1.replace('\n', "\r\n"), "CRLF is Y1 with CR LF");

    let applied = ok(scene.apply(&alice(), CRLF, None, None).await, "the apply");

    assert_eq!(applied.response.outcome, ApplyOutcome::Created);
    assert_eq!(
        applied.response.accepted.hash,
        hash(CRLF_HASH_TEXT),
        "accepted.hash is the hash of the table"
    );
    assert_eq!(
        applied.response.accepted.hash,
        ContentHash::of(CRLF.as_bytes()),
        "accepted.hash is the hash of the bytes"
    );
    assert_eq!(
        scene.tmp.files()["v1.yaml"],
        CRLF.as_bytes(),
        "v1.yaml has the bytes of CRLF"
    );
}

#[tokio::test(flavor = "local")]
async fn case_40_a_text_of_the_greatest_size_is_accepted_and_two_more_bytes_are_refused() {
    let scene = Scene::new();
    let big = format!("{Y1}{}", "#\n".repeat(131_035));
    assert_eq!(big.len(), 262_144, "BIG has 262,144 bytes");

    let first = ok(scene.apply(&alice(), &big, None, None).await, "BIG");
    assert_eq!(first.response.outcome, ApplyOutcome::Created, "BIG");
    assert_eq!(
        scene.tmp.files()["v1.yaml"].len(),
        262_144,
        "the bytes of v1.yaml"
    );

    let before = scene.tmp.tree();
    let bigger = format!("{big}#\n");
    let (_, refusal) = refused(
        scene.apply(&alice(), &bigger, None, None).await,
        "BIG and one more line",
    );
    assert_api(
        &refusal,
        ErrorCode::Invalid,
        &format!(
            "{FRAME}the workflow file has 262146 bytes, and a workflow file has at most 262144"
        ),
        "BIG and one more line",
    );
    assert_eq!(scene.tmp.tree(), before, "the refused call changes nothing");
}

#[tokio::test(flavor = "local")]
async fn case_41_the_definition_is_the_workflow_that_the_check_gives_for_the_text() {
    let scene = Scene::new();
    let empty = BTreeSet::new();
    let in_place = check_file(Y1.as_bytes(), &scene.dev.environment(Ok(&empty), None)).workflow;
    let Some(workflow) = in_place else {
        panic!("check_file gives no workflow for Y1");
    };

    for what in ["the first apply", "the same apply again"] {
        let applied = ok(scene.apply(&alice(), Y1, None, None).await, what);
        assert_eq!(applied.definition, workflow, "{what}: definition");
    }
}

#[tokio::test(flavor = "local")]
async fn case_42_the_source_root_is_recorded_as_written_and_used_by_the_check() {
    // (a) A source root that holds the folder of the step.
    let scene = Scene::new();
    let clone = scene.tmp.at("clone");
    create_folder(&format!("{clone}/app"));
    let applied = ok(scene.apply(&alice(), DOT, Some(&clone), None).await, "(a)");
    assert_eq!(applied.response.outcome, ApplyOutcome::Created, "(a)");
    assert_eq!(
        applied.response.accepted.source_root.as_deref(),
        Some(clone.as_str()),
        "(a): accepted.source_root"
    );

    // (b) No source root.
    let scene = Scene::new();
    let (_, refusal) = refused(scene.apply(&alice(), DOT, None, None).await, "(b)");
    assert_api(
        &refusal,
        ErrorCode::Invalid,
        &format!(
            "{FRAME}a: the working directory \"./app\" is relative to the source of the workflow, and the workflow has no source root"
        ),
        "(b)",
    );
    assert!(!scene.tmp.data_exists(), "(b) changes nothing");

    // (c) A source root that does not exist.
    let scene = Scene::new();
    let (_, refusal) = refused(
        scene
            .apply(&alice(), DOT, Some("/nonexistent-221"), None)
            .await,
        "(c)",
    );
    assert_api(
        &refusal,
        ErrorCode::Invalid,
        &format!(
            "{FRAME}a: the working directory \"./app\" is not found: nothing is at /nonexistent-221/app"
        ),
        "(c)",
    );
    assert!(!scene.tmp.data_exists(), "(c) changes nothing");

    // (d) A source root with a parent part and a slash at its end.
    let scene = Scene::new();
    let applied = ok(
        scene.apply(&alice(), Y1, Some("/a/../b/"), None).await,
        "(d)",
    );
    assert_eq!(applied.response.outcome, ApplyOutcome::Created, "(d)");
    assert_eq!(
        applied.response.accepted.source_root.as_deref(),
        Some("/a/../b/"),
        "(d): accepted.source_root, as it was written"
    );
}
