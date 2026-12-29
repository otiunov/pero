//! Cases 1 to 9: the names of the crate root, the interface used through generics, on the
//! local runtime and outside every runtime, the texts of the errors, and the first version of
//! a workflow (specification, section 5, GN1 to GN9 and example E1).

use std::error::Error;
use std::fmt::Debug;
use std::fs;
use std::rc::Rc;

use pero_contracts::state::{AcceptedWorkflow, PausedState, ReadError, StateFile, WriteError};
use pero_state::{
    Acceptance, AcceptedCopy, AuditTrail, ChangeWorkflowError, FileStore, NewVersion,
    ReadWorkflowError, Removal, RunStore, StorageError, WorkflowStore, WriteWorkflowError,
};

use crate::scenes::{call_of_case_10, calls_of_case_8, calls_of_case_45, removal_of_case_36};
use crate::support::{
    RB, Tmp, Tree, Y1, Y2, acc_apply, accept, alice, apply, apply_from, bob, by_hand, bytes_of,
    copy, exists, format_2, h, json, last, names, not_found, pair, paused, ready, rec_v1, rec_v2,
    refused, remove, sp, t, trail, wf,
};

fn named<T>() {}
fn a_workflow_store<S: WorkflowStore>() {}
fn a_value<T: Debug + Clone + PartialEq + Eq>() {}
fn an_error<T: Error + Debug + 'static>() {}

/// `f` of case 1: every method of `WorkflowStore` and one of `RunStore`, through a store of
/// any type that is both. Returns the version of the accept and the number of active runs.
async fn f<S: RunStore + WorkflowStore>(store: &S) -> (u32, usize) {
    let (space, workflow) = (sp(), wf());
    let acceptance = store
        .accept_workflow(&apply(Y1, 0, alice()), None)
        .await
        .unwrap();
    store.accepted_record(&space, &workflow).await.unwrap();
    store.accepted_workflow(&space, &workflow).await.unwrap();
    store.workflow_names(&space).await.unwrap();
    store
        .write_paused_state(&paused(true, 1, alice()))
        .await
        .unwrap();
    store.paused_state(&space, &workflow).await.unwrap();
    store.write_last_interval(&last(0, 1)).await.unwrap();
    store.last_interval(&space, &workflow).await.unwrap();
    store.remove_paused_state(&space, &workflow).await.unwrap();
    store.remove_last_interval(&space, &workflow).await.unwrap();
    store.audit_trail(&space, &workflow).await.unwrap();
    store
        .remove_workflow(&space, &workflow, t(2), &bob())
        .await
        .unwrap();
    let active = store.active_runs().await.unwrap();
    (acceptance.accepted.version, active.len())
}

#[tokio::test(flavor = "local")]
async fn case_01_a_shared_store_of_both_interfaces_is_used_through_generics_on_the_local_runtime() {
    a_workflow_store::<FileStore>();
    a_value::<NewVersion>();
    a_value::<Acceptance>();
    a_value::<Removal>();
    a_value::<AcceptedCopy>();
    named::<AuditTrail>();
    an_error::<ReadWorkflowError>();
    an_error::<ChangeWorkflowError>();
    an_error::<WriteWorkflowError>();

    let tmp = Tmp::new();
    let store = Rc::new(tmp.store());

    let shared = Rc::clone(&store);
    let task = tokio::task::spawn_local(async move { f(&*shared).await });

    assert_eq!(task.await.unwrap(), (1, 0));
}

#[test]
fn case_01_the_values_have_the_public_members_of_section_5_1() {
    let record = rec_v1();
    let new = NewVersion {
        space: record.space.clone(),
        workflow: record.workflow.clone(),
        yaml: Y1.to_owned(),
        accepted_at: record.accepted_at,
        accepted_by: record.accepted_by.clone(),
        through: record.through,
        source_root: record.source_root.clone(),
        source_file: None,
    };
    assert_eq!(new, apply(Y1, 0, alice()));

    let acceptance = Acceptance {
        previous: None,
        accepted: record.clone(),
        damaged: Some("/d/accepted.json".to_owned()),
    };
    assert_eq!(acceptance.clone(), acceptance);

    let removals = [
        Removal::Absent,
        Removal::Removed(record.clone()),
        Removal::RemovedDamaged {
            path: "/d/accepted.json".to_owned(),
            version: 2,
        },
    ];
    for (i, one) in removals.iter().enumerate() {
        for (j, other) in removals.iter().enumerate() {
            assert_eq!(one == other, i == j, "{one:?} and {other:?}");
        }
    }

    let copy = AcceptedCopy {
        record,
        yaml: Y1.to_owned(),
    };
    assert_eq!(copy.clone(), copy);

    let trail = AuditTrail {
        records: vec![acc_apply(0, alice(), 1, Y1)],
        damaged: vec![ReadWorkflowError::CopyMissing {
            path: "/d/v2.yaml".to_owned(),
        }],
    };
    assert!(format!("{trail:?}").contains("CopyMissing"));
}

/// Every method of `WorkflowStore`, called once through a store of any type and polled once.
fn poll_every_method_once<S: WorkflowStore>(store: &S) {
    let (space, workflow) = (sp(), wf());
    ready(store.accept_workflow(&apply(Y1, 0, alice()), None)).unwrap();
    ready(store.accepted_record(&space, &workflow)).unwrap();
    ready(store.accepted_workflow(&space, &workflow)).unwrap();
    ready(store.workflow_names(&space)).unwrap();
    ready(store.write_paused_state(&paused(true, 1, alice()))).unwrap();
    ready(store.paused_state(&space, &workflow)).unwrap();
    ready(store.write_last_interval(&last(0, 1))).unwrap();
    ready(store.last_interval(&space, &workflow)).unwrap();
    ready(store.remove_paused_state(&space, &workflow)).unwrap();
    ready(store.remove_last_interval(&space, &workflow)).unwrap();
    ready(store.audit_trail(&space, &workflow)).unwrap();
    ready(store.remove_workflow(&space, &workflow, t(2), &bob())).unwrap();
}

#[test]
fn case_02_every_future_of_the_file_store_is_ready_at_its_first_poll() {
    let tmp = Tmp::new();
    let store = tmp.store();

    poll_every_method_once(&store);
}

/// The message of an error and the message of its direct cause.
fn described(error: &dyn Error) -> (String, Option<String>) {
    (
        error.to_string(),
        error.source().map(|cause| cause.to_string()),
    )
}

/// The `ReadError` that `AcceptedWorkflow::from_json(b"")` gives.
fn read_error() -> ReadError {
    AcceptedWorkflow::from_json(b"").unwrap_err()
}

/// The `WriteError` that `to_json()` gives for `paused(true, 0, alice)` with the format 2.
fn write_error() -> WriteError {
    let wrong = PausedState {
        format: format_2(),
        ..paused(true, 0, alice())
    };
    wrong.to_json().unwrap_err()
}

/// A refusal of the storage with the cause `cause`.
fn storage_error() -> StorageError {
    StorageError::Read {
        path: "/d/accepted.json".to_owned(),
        source: std::io::Error::other("cause"),
    }
}

#[test]
fn case_03_every_error_prints_the_text_of_section_5_3_and_keeps_its_cause() {
    const H1: &str = "sha256:da90fcaaed29471dfd5d5bbe564e2d483e7026077977e04ed52b5e37d36d692a";
    const H2: &str = "sha256:1935bcb032ea21e9261e7ecb33d0f63041279a58b09f1db49971f264b5454d39";
    const READ_CAUSE: &str = "the accepted workflow is not valid";
    const WRITE_CAUSE: &str =
        "the paused state has format version 2, and this version of Pero writes 1";
    const STORAGE: &str = "cannot read the file /d/accepted.json";
    assert_eq!(h(Y1).to_string(), H1);
    assert_eq!(h(Y2).to_string(), H2);
    assert_eq!(read_error().to_string(), READ_CAUSE);
    assert_eq!(write_error().to_string(), WRITE_CAUSE);
    assert_eq!(
        described(&storage_error()),
        (STORAGE.to_owned(), Some("cause".to_owned()))
    );

    let record = || "/d/accepted.json".to_owned();
    let copy = || "/d/v2.yaml".to_owned();
    let with = |message: &str, cause: &str| (message.to_owned(), Some(cause.to_owned()));
    let alone = |message: &str| (message.to_owned(), None);

    // Reading.
    let read = [
        (
            ReadWorkflowError::Document {
                path: record(),
                source: read_error(),
            },
            with("the file /d/accepted.json cannot be used", READ_CAUSE),
        ),
        (
            ReadWorkflowError::Misplaced {
                path: record(),
                kind: "paused state",
            },
            alone("the paused state in the file /d/accepted.json belongs to another place"),
        ),
        (
            ReadWorkflowError::CopyMissing { path: copy() },
            alone("the accepted copy /d/v2.yaml is missing"),
        ),
        (
            ReadWorkflowError::CopyHash {
                path: copy(),
                expected: h(Y1),
                found: h(Y2),
            },
            alone(
                "the accepted copy /d/v2.yaml has the hash \
                 sha256:1935bcb032ea21e9261e7ecb33d0f63041279a58b09f1db49971f264b5454d39, and \
                 its record names \
                 sha256:da90fcaaed29471dfd5d5bbe564e2d483e7026077977e04ed52b5e37d36d692a",
            ),
        ),
        (
            ReadWorkflowError::CopyNotText { path: copy() },
            alone("the accepted copy /d/v2.yaml is not UTF-8 text"),
        ),
        (
            ReadWorkflowError::Storage(storage_error()),
            with(STORAGE, "cause"),
        ),
        (
            ReadWorkflowError::from(storage_error()),
            with(STORAGE, "cause"),
        ),
    ];
    for (error, expected) in &read {
        assert_eq!(described(error), *expected, "{error:?}");
    }

    // Changing.
    let change = [
        (
            ChangeWorkflowError::Conflict {
                space: sp(),
                workflow: wf(),
                base: 1,
                found: Some(3),
            },
            alone(
                "the workflow portal-export of the space team is not at the version 1: its \
                 accepted version is 3",
            ),
        ),
        (
            ChangeWorkflowError::Conflict {
                space: sp(),
                workflow: wf(),
                base: 1,
                found: None,
            },
            alone(
                "the workflow portal-export of the space team is not at the version 1: it does \
                 not exist",
            ),
        ),
        (
            ChangeWorkflowError::VersionOverflow {
                space: sp(),
                workflow: wf(),
            },
            alone(
                "the workflow portal-export of the space team has the version 4294967295, and \
                 there is no next one",
            ),
        ),
        (
            ChangeWorkflowError::AuditFull {
                space: sp(),
                workflow: wf(),
            },
            alone(
                "the audit trail of the workflow portal-export of the space team has the number \
                 4294967295, and there is no next one",
            ),
        ),
        (
            ChangeWorkflowError::Encode {
                space: sp(),
                workflow: wf(),
                source: write_error(),
            },
            with(
                "a document of the workflow portal-export of the space team cannot be written",
                WRITE_CAUSE,
            ),
        ),
        (
            ChangeWorkflowError::Document {
                path: record(),
                source: read_error(),
            },
            with("the file /d/accepted.json cannot be used", READ_CAUSE),
        ),
        (
            ChangeWorkflowError::Misplaced {
                path: record(),
                kind: "paused state",
            },
            alone("the paused state in the file /d/accepted.json belongs to another place"),
        ),
        (
            ChangeWorkflowError::Storage(storage_error()),
            with(STORAGE, "cause"),
        ),
        (
            ChangeWorkflowError::from(storage_error()),
            with(STORAGE, "cause"),
        ),
    ];
    for (error, expected) in &change {
        assert_eq!(described(error), *expected, "{error:?}");
    }

    // Writing a paused state or a last interval.
    let write = [
        (
            WriteWorkflowError::NotFound {
                space: sp(),
                workflow: wf(),
            },
            alone("the workflow portal-export does not exist in the space team"),
        ),
        (
            WriteWorkflowError::Encode {
                space: sp(),
                workflow: wf(),
                source: write_error(),
            },
            with(
                "a document of the workflow portal-export of the space team cannot be written",
                WRITE_CAUSE,
            ),
        ),
        (
            WriteWorkflowError::Storage(storage_error()),
            with(STORAGE, "cause"),
        ),
        (
            WriteWorkflowError::from(storage_error()),
            with(STORAGE, "cause"),
        ),
    ];
    for (error, expected) in &write {
        assert_eq!(described(error), *expected, "{error:?}");
    }
}

#[test]
fn case_04_nothing_is_read_from_and_nothing_is_created_in_a_data_root_that_does_not_exist() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let (space, workflow) = (sp(), wf());

    assert_eq!(
        ready(store.accepted_record(&space, &workflow)).unwrap(),
        None
    );
    assert_eq!(
        ready(store.accepted_workflow(&space, &workflow)).unwrap(),
        None
    );
    assert_eq!(ready(store.paused_state(&space, &workflow)).unwrap(), None);
    assert_eq!(ready(store.last_interval(&space, &workflow)).unwrap(), None);
    assert!(ready(store.workflow_names(&space)).unwrap().is_empty());
    let trail = ready(store.audit_trail(&space, &workflow)).unwrap();
    assert!(trail.records.is_empty());
    assert!(trail.damaged.is_empty());
    assert_eq!(
        ready(store.remove_workflow(&space, &workflow, t(0), &alice())).unwrap(),
        Removal::Absent
    );
    assert_eq!(
        refused(ready(store.write_paused_state(&paused(true, 0, alice())))),
        not_found()
    );
    assert_eq!(
        refused(ready(store.write_last_interval(&last(0, 1)))),
        not_found()
    );
    ready(store.remove_paused_state(&space, &workflow)).unwrap();
    ready(store.remove_last_interval(&space, &workflow)).unwrap();

    assert!(!exists(tmp.root()));
    assert!(tmp.tree().is_empty());
}

/// The part of a tree that is below the folder `workflows` of the data root.
fn below_workflows(tree: &Tree) -> Tree {
    tree.iter()
        .filter(|(name, _)| name.starts_with("data/workflows"))
        .map(|(name, content)| (name.clone(), content.clone()))
        .collect()
}

/// The part of a tree that is not below the folder `workflows` of the data root.
fn outside_workflows(tree: &Tree) -> Tree {
    tree.iter()
        .filter(|(name, _)| !name.starts_with("data/workflows"))
        .map(|(name, content)| (name.clone(), content.clone()))
        .collect()
}

/// The calls of case 5, with the names and the length of the trail after each group.
fn calls_of_case_5(tmp: &Tmp, store: &FileStore) {
    calls_of_case_8(store);
    assert_eq!(names(store, "team"), ["portal-export"]);
    assert_eq!(trail(store).len(), 1);

    call_of_case_10(store);
    assert_eq!(names(store, "team"), ["portal-export"]);
    assert_eq!(trail(store).len(), 2);

    calls_of_case_45(tmp, store);
    assert_eq!(names(store, "team"), ["portal-export"]);
    assert_eq!(trail(store).len(), 2);

    removal_of_case_36(store);
    assert!(names(store, "team").is_empty());
    assert_eq!(trail(store).len(), 3);
}

#[test]
fn case_05_the_store_works_the_same_when_runs_and_active_are_plain_files() {
    let tmp = Tmp::new();
    let root = tmp.root();
    by_hand(&format!("{root}/runs"), b"not a folder");
    by_hand(&format!("{root}/active"), b"not a folder either");
    let store = tmp.store();
    let outside = outside_workflows(&tmp.tree());

    calls_of_case_5(&tmp, &store);

    assert_eq!(outside_workflows(&tmp.tree()), outside);
    assert_eq!(bytes_of(&format!("{root}/runs")), b"not a folder");
    assert_eq!(bytes_of(&format!("{root}/active")), b"not a folder either");

    // The same calls over a root that has neither file leave the same files below `workflows`.
    let plain = Tmp::new();
    calls_of_case_5(&plain, &plain.store());
    assert_eq!(below_workflows(&tmp.tree()), below_workflows(&plain.tree()));
}

#[test]
fn case_06_nothing_below_runs_or_active_is_touched_by_an_accept_or_a_removal() {
    let tmp = Tmp::new();
    let root = tmp.root();
    by_hand(
        &format!("{root}/runs/team/portal-export/2026-12-10T03-00-02Z_k7f2/run.json"),
        b"any bytes",
    );
    by_hand(
        &format!("{root}/active/team.portal-export.2026-12-10T03-00-02Z_k7f2.json"),
        b"other bytes",
    );
    let store = tmp.store();
    let outside = outside_workflows(&tmp.tree());
    assert_eq!(outside.len(), 8, "{outside:?}");

    assert_eq!(accept(&store, &apply(Y1, 0, alice())).accepted.version, 1);
    assert_eq!(outside_workflows(&tmp.tree()), outside);

    assert_eq!(accept(&store, &apply(Y2, 1, bob())).accepted.version, 2);
    assert_eq!(outside_workflows(&tmp.tree()), outside);

    assert!(matches!(remove(&store, 2, &bob()), Removal::Removed(_)));
    assert_eq!(outside_workflows(&tmp.tree()), outside);
}

#[test]
fn case_07_a_second_store_over_the_same_root_reads_and_continues_what_the_first_wrote() {
    let tmp = Tmp::new();
    let a = tmp.store();
    let b = tmp.store();

    accept(&a, &apply(Y1, 0, alice()));

    assert_eq!(copy(&b), Some(pair(rec_v1(), Y1)));
    assert_eq!(
        accept(&b, &apply_from(Y2, 1, bob(), RB)),
        Acceptance {
            previous: Some(rec_v1()),
            accepted: rec_v2(),
            damaged: None,
        }
    );

    assert_eq!(copy(&a), Some(pair(rec_v2(), Y2)));
    assert_eq!(names(&a, "team"), ["portal-export"]);
    assert_eq!(
        trail(&a),
        [acc_apply(0, alice(), 1, Y1), acc_apply(1, bob(), 2, Y2)]
    );
}

#[test]
fn case_08_the_first_accept_writes_the_copy_the_audit_record_and_the_record() {
    let tmp = Tmp::new();
    let store = tmp.store();

    calls_of_case_8(&store);

    let expected = tmp
        .expect()
        .file(&tmp.accepted(), json(&rec_v1()))
        .file(&tmp.copy(1), Y1)
        .file(&tmp.audit(1), json(&acc_apply(0, alice(), 1, Y1)))
        .tree();
    assert_eq!(tmp.tree(), expected);
    assert_eq!(
        expected.keys().collect::<Vec<_>>(),
        [
            "data",
            "data/workflows",
            "data/workflows/team",
            "data/workflows/team/portal-export",
            "data/workflows/team/portal-export/accepted.json",
            "data/workflows/team/portal-export/audit",
            "data/workflows/team/portal-export/audit/0000000001.json",
            "data/workflows/team/portal-export/v1.yaml",
        ]
    );
    assert_eq!(
        tmp.accepted(),
        format!("{}/workflows/team/portal-export/accepted.json", tmp.root())
    );
}

#[test]
fn case_09_the_record_and_the_audit_record_are_the_json_texts_of_example_e1() {
    const ACCEPTED: &str = r#"{
  "format": 1,
  "space": "team",
  "workflow": "portal-export",
  "version": 1,
  "hash": "sha256:da90fcaaed29471dfd5d5bbe564e2d483e7026077977e04ed52b5e37d36d692a",
  "accepted_at": "2026-12-08T14:00:00.000Z",
  "accepted_by": {
    "kind": "user",
    "name": "alice"
  },
  "through": "apply",
  "source_root": "/home/alice/portal"
}
"#;
    const AUDIT: &str = r#"{
  "format": 1,
  "at": "2026-12-08T14:00:00.000Z",
  "by": {
    "kind": "user",
    "name": "alice"
  },
  "space": "team",
  "workflow": "portal-export",
  "event": {
    "kind": "workflow_accepted",
    "version": 1,
    "hash": "sha256:da90fcaaed29471dfd5d5bbe564e2d483e7026077977e04ed52b5e37d36d692a",
    "through": "apply"
  }
}
"#;
    let tmp = Tmp::new();
    let store = tmp.store();
    let new = apply(Y1, 0, alice());
    assert_eq!(new.accepted_at.to_string(), "2026-12-08T14:00:00.000Z");

    accept(&store, &new);

    assert_eq!(
        String::from_utf8(fs::read(tmp.accepted()).unwrap()).unwrap(),
        ACCEPTED
    );
    assert_eq!(
        String::from_utf8(fs::read(tmp.audit(1)).unwrap()).unwrap(),
        AUDIT
    );
}
