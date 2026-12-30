//! Cases 28 to 35: `workflow_delete` (specification, DL1 to DL8, with GE3, AP4 and AP7).
//!
//! The answer of a delete that succeeds is a value of the contract. A `conflict` and the
//! `not_found` of a delete are checked for their code and for what their message names: the
//! message of the `not_found` is the model's beyond the workflow that it names (DL2), so it is
//! never compared with `no_workflow`, which 154 fixes for `workflow_show`, `workflow_pause` and
//! `workflow_resume` only.
//!
//! No case looks at the version of a workflow that returns after a delete, or at a paused
//! state after a delete (F2).

use pero_contracts::api::CheckLayer;
use serde_json::json;

use crate::support::{
    ALICE, Answer, BASE_WORKFLOWS, BOB, CAROL, ROOT, Started, THREE_LAYERS, assert_conflict_naming,
    assert_exactly, assert_is, assert_json, assert_not_found_naming, base, hash, json as value_of,
    listed, no_workflow, ok_json, paused, record, report_of, show, space, space_body, start, step,
    step_of, steps_are, t, two, ver, workflow,
};
use crate::values::{AF, AS, AW, AX, DELETED, FAULTS, NIGHTLY, PG, PP, YM2, YML};

/// `start(BASE)` and the delete of case 28, which must succeed.
#[track_caller]
fn base_without_adhoc_report() -> Started {
    let started = start(base());
    assert_json(
        "the delete of adhoc-report",
        &started.delete(BOB, "sandbox", "adhoc-report"),
        &value_of(DELETED),
    );
    started
}

#[test]
fn case_28_a_delete_removes_the_record_and_the_text_and_nothing_else() {
    let started = start(base());

    // Three answers of commands of 154 that read nothing of a workflow.
    let asked = |started: &Started| -> [Answer; 3] {
        [
            started.call(CAROL, "daemon_status", "{}"),
            started.call(CAROL, "secret_names", &space_body("sandbox")),
            started.call(CAROL, "space_vars", &space_body("sandbox")),
        ]
    };
    let before = asked(&started);
    for answer in &before {
        assert_eq!(answer.0, 200, "{}", show(answer));
    }

    assert_json(
        "the delete of adhoc-report",
        &started.delete(BOB, "sandbox", "adhoc-report"),
        &value_of(DELETED),
    );

    assert_eq!(started.accepted("sandbox", "adhoc-report"), None);
    assert_eq!(started.yaml("sandbox", "adhoc-report"), None);
    started.assert_rest_as_seeded(&BASE_WORKFLOWS, ("sandbox", "adhoc-report"));
    assert_eq!(started.accepted("team", "portal-export"), Some(record(AW)));
    assert_eq!(started.yaml("team", "portal-export").as_deref(), Some(YML));
    assert_eq!(
        started.paused_state("team", "portal-export"),
        Some(paused(PP))
    );

    // A delete changes nothing that these three read: the same bytes (016, B32).
    let after = asked(&started);
    for (what, (was, is)) in ["daemon_status", "secret_names", "space_vars"]
        .into_iter()
        .zip(before.iter().zip(&after))
    {
        assert_is(&format!("{what} after the delete"), is, was);
    }
}

#[test]
fn case_29_a_deleted_workflow_does_not_exist_for_any_command() {
    let started = base_without_adhoc_report();

    assert_exactly(
        "workflow_list of sandbox",
        &started.list(BOB, Some("sandbox")),
        r#"{"workflows":[]}"#,
    );
    assert_eq!(
        listed("workflow_list of every space", &started.list(CAROL, None)),
        [
            ("system".to_owned(), "prune".to_owned()),
            ("team".to_owned(), "portal-export".to_owned()),
        ]
    );

    let before = started.snapshot();
    assert_is(
        "workflow_show of the deleted workflow",
        &started.show(BOB, "sandbox", "adhoc-report"),
        &no_workflow("adhoc-report", "sandbox"),
    );
    assert_is(
        "workflow_pause of the deleted workflow",
        &started.pause(BOB, "sandbox", "adhoc-report"),
        &no_workflow("adhoc-report", "sandbox"),
    );
    assert_is(
        "workflow_resume of the deleted workflow",
        &started.resume(BOB, "sandbox", "adhoc-report"),
        &no_workflow("adhoc-report", "sandbox"),
    );
    assert_not_found_naming(
        "a second delete",
        &started.delete(BOB, "sandbox", "adhoc-report"),
        &["adhoc-report"],
    );
    started.assert_state(&before);
}

#[test]
fn case_30_a_delete_in_a_folder_managed_space_is_a_conflict_that_names_the_space() {
    let started = start(base());

    // No workflow is looked for: the code is 409 and not 404 for one that does not exist. No
    // answer is compared with another.
    assert_conflict_naming(
        "the delete of portal-export in team",
        &started.delete(ALICE, "team", "portal-export"),
        &["team"],
    );
    assert_conflict_naming(
        "the delete in team of a workflow that does not exist",
        &started.delete(ALICE, "team", "ghost"),
        &["team"],
    );
    assert_conflict_naming(
        "the delete in archive of a workflow that does not exist",
        &started.delete(BOB, "archive", "ghost"),
        &["archive"],
    );

    started.assert_unchanged();
}

#[test]
fn case_31_a_delete_of_a_workflow_that_the_space_does_not_have_is_not_found() {
    // `PG` is a paused state without a record.
    let started = start(two().paused(paused(PG)));

    assert_not_found_naming(
        "the delete of a workflow that has a paused state and no record",
        &started.delete(BOB, "sandbox", "ghost"),
        &["ghost"],
    );
    assert_not_found_naming(
        "the delete in sandbox of a workflow of team",
        &started.delete(BOB, "sandbox", "portal-export"),
        &["portal-export"],
    );
    assert_not_found_naming(
        "the delete in sandbox of a workflow of system",
        &started.delete(BOB, "sandbox", "prune"),
        &["prune"],
    );

    started.assert_unchanged();
    assert_eq!(started.paused_state("sandbox", "ghost"), Some(paused(PG)));
}

#[test]
fn case_32_a_delete_leaves_every_other_workflow_and_the_codes_of_the_seed() {
    let started = start(two().probe_exit(
        &space("sandbox"),
        &workflow("nightly-load"),
        &step("fetch"),
        3,
    ));

    let answer = started.delete(BOB, "sandbox", "adhoc-report");
    let deleted = ok_json("the delete of adhoc-report in sandbox", &answer);
    assert_eq!(deleted["deleted"]["version"], 3, "{}", show(&answer));

    // The workflow of the same name in another space, and the other workflow of the space.
    assert_eq!(started.accepted("system", "adhoc-report"), Some(record(AX)));
    assert_eq!(started.accepted("sandbox", "env-faults"), Some(record(AF)));
    assert_eq!(
        started.yaml("sandbox", "env-faults").as_deref(),
        Some(FAULTS)
    );
    assert_eq!(
        listed(
            "workflow_list of sandbox",
            &started.list(BOB, Some("sandbox"))
        ),
        [("sandbox".to_owned(), "env-faults".to_owned())]
    );

    let answer = started.delete(CAROL, "system", "adhoc-report");
    let deleted = ok_json("the delete of adhoc-report in system", &answer);
    assert_eq!(deleted["deleted"], ver(&record(AX)), "{}", show(&answer));
    assert_eq!(started.accepted("sandbox", "env-faults"), Some(record(AF)));

    // The code of the seed is still there after the two deletes.
    let report = report_of(
        "the check of NIGHTLY",
        &started.check(BOB, "sandbox", NIGHTLY, Some(ROOT)),
    );
    assert_eq!(report.layers, THREE_LAYERS);
    assert_eq!(report.findings.len(), 1, "{report:?}");
    assert_eq!(report.findings[0].layer, CheckLayer::Probe);
    let found: Vec<Option<String>> = report.findings.iter().map(step_of).collect();
    assert_eq!(found, steps_are(&[Some("fetch")]));
}

#[test]
fn case_33_a_workflow_whose_file_the_space_would_refuse_is_deleted_like_any_other() {
    let started = start(two());

    // The space would refuse the accepted file today.
    let report = report_of(
        "the check of FAULTS",
        &started.check(BOB, "sandbox", FAULTS, None),
    );
    assert!(!report.findings.is_empty(), "{report:?}");

    // The accepted file is not checked: never `invalid`.
    let answer = started.delete(BOB, "sandbox", "env-faults");
    let deleted = ok_json("the delete of env-faults", &answer);
    assert_eq!(deleted["deleted"], ver(&record(AF)), "{}", show(&answer));
}

#[test]
fn case_34_a_built_in_workflow_is_deleted_like_any_other() {
    let started = start(base());

    let answer = started.delete(CAROL, "system", "prune");
    let deleted = ok_json("the delete of prune", &answer);
    assert_eq!(deleted["space"], "system", "{}", show(&answer));
    assert_eq!(deleted["workflow"], "prune", "{}", show(&answer));
    assert_eq!(deleted["deleted"], ver(&record(AS)), "{}", show(&answer));

    assert_exactly(
        "workflow_list of system",
        &started.list(CAROL, Some("system")),
        r#"{"workflows":[]}"#,
    );
}

#[test]
fn case_35_an_apply_after_a_delete_creates_the_workflow_again() {
    let started = start(base());

    let answer = started.delete(BOB, "sandbox", "adhoc-report");
    assert_eq!(answer.0, 200, "the delete: {}", show(&answer));

    started.at(100);

    // Right after a delete the workflow is at no version.
    let before = started.snapshot();
    assert_conflict_naming(
        "the apply on the version that was deleted",
        &started.apply(BOB, "sandbox", YM2, None, Some(3)),
        &["adhoc-report", "3"],
    );
    started.assert_state(&before);

    // The bytes that were deleted: created, with no previous version. The version of a name
    // that returns is the model's, and it is not looked at.
    let answer = started.apply(BOB, "sandbox", YM2, None, None);
    let applied = ok_json("the apply of the bytes that were deleted", &answer);
    assert_eq!(applied["outcome"], "created", "{}", show(&answer));
    assert!(applied.get("previous").is_none(), "{}", show(&answer));
    let accepted = &applied["accepted"];
    assert_eq!(accepted["hash"], hash(YM2).to_string(), "{}", show(&answer));
    assert_eq!(accepted["accepted_at"], t(100).to_string());
    assert_eq!(
        accepted["accepted_by"],
        json!({"kind": "user", "name": "bob"})
    );
    assert_eq!(accepted["through"], "apply");

    let answer = started.show(BOB, "sandbox", "adhoc-report");
    let detail = ok_json("workflow_show after the apply", &answer);
    assert_eq!(detail["yaml"], YM2, "{}", show(&answer));
}
