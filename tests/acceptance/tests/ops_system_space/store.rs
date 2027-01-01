//! The built-in definition in the store: the cases 14 to 24 (specification, section 6.3, E1
//! to E8, E11 and E13, and the decisions D4 to D6 and D16). The store is a
//! `pero_state::FileStore` over `TMP/data`, the check is a closure of the test, and no
//! process is started.

use std::cell::Cell;
use std::fs;

use pero_contracts::state::{
    AcceptedThrough, AcceptedWorkflow, Actor, AuditEvent, AuditRecord, LastInterval, PausedState,
    StateFile,
};
use pero_contracts::{ContentHash, Interval, SpaceName, Timestamp, WorkflowName};
use pero_ops::Kept;
use pero_state::{
    Acceptance, AcceptedCopy, ChangeWorkflowError, FileStore, NewVersion, ReadWorkflowError,
    Removal, WorkflowStore,
};
use serde_json::json;

use crate::support::{
    HASH, TEXT, Tmp, alice, assert_empty, assert_unchanged, copy_of, created, ensure, exists, kept,
    make_folder, never, new_state, not_accepted, ops, pass, prune, read_json, set_member, sys, t1,
    t2, unreadable, workflow, write_file,
};

/// `STORE.accept_workflow` by a user, through `Apply`, which must succeed.
async fn applied(
    store: &FileStore,
    space: &SpaceName,
    workflow: &WorkflowName,
    yaml: &str,
    at: Timestamp,
    base_version: Option<u32>,
    source_root: &str,
) -> Acceptance {
    let new = NewVersion {
        space: space.clone(),
        workflow: workflow.clone(),
        yaml: yaml.to_owned(),
        accepted_at: at,
        accepted_by: alice(),
        through: AcceptedThrough::Apply,
        source_root: Some(source_root.to_owned()),
        source_file: None,
    };
    match store.accept_workflow(&new, base_version).await {
        Ok(acceptance) => acceptance,
        Err(error) => panic!("the store refuses the workflow {workflow} of {space}: {error:?}"),
    }
}

/// `STORE.remove_workflow(&SYS, &PRUNE, T2, &Actor::Daemon)`, which must remove the workflow.
async fn removed(store: &FileStore) {
    match store
        .remove_workflow(&sys(), &prune(), t2(), &Actor::Daemon)
        .await
    {
        Ok(Removal::Removed(_)) => {}
        other => panic!("the store did not remove the workflow: {other:?}"),
    }
}

#[tokio::test(flavor = "local")]
async fn case_14_a_workflow_that_is_missing_is_checked_and_written() {
    let tmp = Tmp::new();
    assert_empty(&tmp);
    let store = tmp.store();
    let calls = Cell::new(0);

    let (accepted, damaged) = created(ensure(&store, TEXT, t1(), pass(TEXT, &calls)).await);

    assert_eq!(damaged, None);
    assert_eq!(calls.get(), 1, "the calls of the check");
    assert_eq!(accepted.hash.to_string(), HASH);
    assert_eq!(
        accepted,
        AcceptedWorkflow {
            format: AcceptedWorkflow::FORMAT,
            space: sys(),
            workflow: prune(),
            version: 1,
            hash: ContentHash::of(TEXT.as_bytes()),
            accepted_at: t1(),
            accepted_by: Actor::Daemon,
            through: AcceptedThrough::BuiltIn,
            source_root: None,
            source_file: None,
        }
    );

    // The record, as the file holds it.
    let document = read_json(&format!("{}/accepted.json", tmp.dir()));
    let Some(object) = document.as_object() else {
        panic!("accepted.json holds no JSON object: {document}");
    };
    let mut members: Vec<&str> = object.keys().map(String::as_str).collect();
    members.sort_unstable();
    assert_eq!(
        members,
        [
            "accepted_at",
            "accepted_by",
            "format",
            "hash",
            "space",
            "through",
            "version",
            "workflow",
        ]
    );
    assert_eq!(object["space"], json!("system"));
    assert_eq!(object["workflow"], json!("prune"));
    assert_eq!(object["version"], json!(1));
    assert_eq!(object["hash"], json!(HASH));
    assert_eq!(object["accepted_at"], json!("2026-12-25T03:00:00.000Z"));
    assert_eq!(object["accepted_by"], json!({"kind": "daemon"}));
    assert_eq!(object["through"], json!("built_in"));

    // What the store reads.
    assert_eq!(
        copy_of(&store, &sys(), &prune()).await,
        Some(AcceptedCopy {
            record: accepted,
            yaml: TEXT.to_owned(),
        })
    );
    let trail = match store.audit_trail(&sys(), &prune()).await {
        Ok(trail) => trail,
        Err(error) => panic!("the store cannot read the audit trail: {error:?}"),
    };
    assert!(trail.damaged.is_empty(), "{:?}", trail.damaged);
    assert_eq!(
        trail.records,
        [AuditRecord {
            format: AuditRecord::FORMAT,
            at: t1(),
            by: Actor::Daemon,
            space: sys(),
            workflow: prune(),
            event: AuditEvent::WorkflowAccepted {
                version: 1,
                hash: ContentHash::of(TEXT.as_bytes()),
                through: AcceptedThrough::BuiltIn,
            },
        }]
    );

    // Every name lies at or below `ROOT/workflows`.
    let tree = tmp.tree();
    assert!(!tree.is_empty());
    for name in tree.keys() {
        assert!(
            name == "workflows" || name.starts_with("workflows/"),
            "the entry {name:?} does not lie at or below the folder workflows"
        );
    }
}

#[tokio::test(flavor = "local")]
async fn case_15_the_definition_that_is_there_is_kept() {
    let tmp = Tmp::new();
    let (store, record) = new_state(&tmp).await;
    let before = tmp.tree();

    let (accepted, what) = kept(ensure(&store, TEXT, t2(), never).await);

    assert_eq!(what, Kept::Current);
    assert_eq!(accepted, record);
    assert_eq!(accepted.accepted_at, t1());
    assert_unchanged(&tmp, &before);
}

#[tokio::test(flavor = "local")]
async fn case_16_an_earlier_built_in_definition_is_not_replaced() {
    let tmp = Tmp::new();
    let (store, record) = new_state(&tmp).await;
    let before = tmp.tree();
    let later = format!("{TEXT}# a later definition\n");

    let (accepted, what) = kept(ensure(&store, &later, t2(), never).await);

    assert_eq!(what, Kept::EarlierBuiltIn);
    assert_eq!(accepted, record);
    assert_unchanged(&tmp, &before);
    match copy_of(&store, &sys(), &prune()).await {
        Some(copy) => assert_eq!(copy.yaml, TEXT),
        None => panic!("the workflow is gone"),
    }
}

#[tokio::test(flavor = "local")]
async fn case_17_a_definition_that_somebody_changed_is_kept() {
    let tmp = Tmp::new();
    let (store, _) = new_state(&tmp).await;
    let changed = TEXT.replace("30 4", "0 5");
    assert_ne!(changed, TEXT);
    // The source root is a text of the test below `TMP`: the store does not look at it.
    let acceptance = applied(
        &store,
        &sys(),
        &prune(),
        &changed,
        t2(),
        Some(1),
        &tmp.at("clone"),
    )
    .await;
    assert_eq!(acceptance.accepted.version, 2);
    let before = tmp.tree();

    let (accepted, what) = kept(ensure(&store, TEXT, t2(), never).await);

    assert_eq!(what, Kept::Changed);
    assert_eq!(accepted.version, 2);
    assert_eq!(accepted.through, AcceptedThrough::Apply);
    assert_eq!(accepted, acceptance.accepted);
    assert_unchanged(&tmp, &before);
    match copy_of(&store, &sys(), &prune()).await {
        Some(copy) => assert_eq!(copy.yaml, changed),
        None => panic!("the workflow is gone"),
    }
}

#[tokio::test(flavor = "local")]
async fn case_18_the_hash_decides_before_the_way_the_definition_came() {
    let tmp = Tmp::new();
    assert_empty(&tmp);
    let store = tmp.store();
    let acceptance = applied(&store, &sys(), &prune(), TEXT, t1(), None, &tmp.at("clone")).await;
    assert_eq!(acceptance.accepted.through, AcceptedThrough::Apply);
    let before = tmp.tree();

    let (accepted, what) = kept(ensure(&store, TEXT, t2(), never).await);

    assert_eq!(what, Kept::Current);
    assert_eq!(accepted, acceptance.accepted);
    assert_unchanged(&tmp, &before);
}

#[tokio::test(flavor = "local")]
async fn case_19_a_workflow_that_cannot_be_read_is_an_error_and_nothing_is_written() {
    for part in ["a", "b", "c", "d", "e", "f", "g"] {
        let tmp = Tmp::new();
        let (store, _) = new_state(&tmp).await;
        let record = format!("{}/accepted.json", tmp.dir());
        let copy = format!("{}/v1.yaml", tmp.dir());
        assert!(exists(&record), "({part}) NEW has no accepted.json");
        assert!(exists(&copy), "({part}) NEW has no v1.yaml");

        match part {
            "a" => write_file(&record, ""),
            "b" => write_file(&record, "{"),
            "c" => set_member(&record, "format", json!(2)),
            "d" => set_member(&record, "workflow", json!("other")),
            "e" => {
                let gone = format!("{}/gone", tmp.dir());
                if let Err(error) = fs::rename(&copy, &gone) {
                    panic!("cannot rename {copy:?}: {error}");
                }
            }
            "f" => write_file(&copy, "format: 1\n"),
            _ => write_file(&copy, [0xFF_u8, 0xFE]),
        }
        let before = tmp.tree();

        let answer = ensure(&store, TEXT, t2(), never).await;

        let source = unreadable(answer, &sys(), &prune());
        assert_unchanged(&tmp, &before);
        let as_expected = match part {
            "a" | "b" | "c" => matches!(source, ReadWorkflowError::Document { .. }),
            "d" => matches!(source, ReadWorkflowError::Misplaced { .. }),
            "e" => matches!(source, ReadWorkflowError::CopyMissing { .. }),
            _ => matches!(source, ReadWorkflowError::CopyHash { .. }),
        };
        assert!(
            as_expected,
            "({part}) the source of the error is {source:?}"
        );
    }
}

#[tokio::test(flavor = "local")]
async fn case_20_a_store_that_cannot_be_read_is_an_error() {
    let tmp = Tmp::new();
    write_file(&format!("{}/workflows", tmp.root()), "a plain file\n");
    let store = tmp.store();
    let before = tmp.tree();

    let answer = ensure(&store, TEXT, t1(), never).await;

    let source = unreadable(answer, &sys(), &prune());
    assert!(
        matches!(source, ReadWorkflowError::Storage(_)),
        "the source of the error is {source:?}"
    );
    assert_unchanged(&tmp, &before);
}

#[tokio::test(flavor = "local")]
async fn case_21_a_definition_that_the_store_refuses_is_an_error() {
    let tmp = Tmp::new();
    let (store, _) = new_state(&tmp).await;
    removed(&store).await;
    set_member(&format!("{}/removed.json", tmp.dir()), "format", json!(2));
    let before = tmp.tree();
    let calls = Cell::new(0);

    let answer = ensure(&store, TEXT, t2(), pass(TEXT, &calls)).await;

    let source = not_accepted(answer, &sys(), &prune());
    assert!(
        matches!(source, ChangeWorkflowError::Document { .. }),
        "the source of the error is {source:?}"
    );
    assert_eq!(calls.get(), 1, "the calls of the check");
    assert_unchanged(&tmp, &before);
    assert_eq!(copy_of(&store, &sys(), &prune()).await, None);
}

#[tokio::test(flavor = "local")]
async fn case_22_a_store_that_cannot_be_written_is_an_error() {
    let tmp = Tmp::new();
    make_folder(&tmp.dir());
    write_file(&format!("{}/audit", tmp.dir()), "a plain file\n");
    let store = tmp.store();
    let before = tmp.tree();
    let calls = Cell::new(0);

    let answer = ensure(&store, TEXT, t1(), pass(TEXT, &calls)).await;

    let source = not_accepted(answer, &sys(), &prune());
    assert!(
        matches!(source, ChangeWorkflowError::Storage(_)),
        "the source of the error is {source:?}"
    );
    assert_unchanged(&tmp, &before);
}

#[tokio::test(flavor = "local")]
async fn case_23_a_workflow_that_was_removed_is_checked_and_written_again() {
    let tmp = Tmp::new();
    let (store, _) = new_state(&tmp).await;
    removed(&store).await;
    let calls = Cell::new(0);

    let (accepted, damaged) = created(ensure(&store, TEXT, t2(), pass(TEXT, &calls)).await);

    assert_eq!(damaged, None);
    assert_eq!(accepted.version, 2);
    assert_eq!(accepted.accepted_at, t2());
    assert_eq!(accepted.through, AcceptedThrough::BuiltIn);
    assert_eq!(calls.get(), 1, "the calls of the check");
    assert_eq!(
        copy_of(&store, &sys(), &prune()).await,
        Some(AcceptedCopy {
            record: accepted.clone(),
            yaml: TEXT.to_owned(),
        })
    );

    // Once more.
    let before = tmp.tree();
    let (again, what) = kept(ensure(&store, TEXT, t2(), never).await);
    assert_eq!(what, Kept::Current);
    assert_eq!(again, accepted);
    assert_unchanged(&tmp, &before);
}

#[tokio::test(flavor = "local")]
async fn case_24_nothing_beside_the_definition_is_touched() {
    const OTHER_TEXT: &str = "# the workflow other of the space system\n";
    const OPS_TEXT: &str = "# the workflow prune of the space ops\n";

    for part in ["a", "b"] {
        let tmp = Tmp::new();
        let (store, record) = new_state(&tmp).await;
        let paused = PausedState {
            format: PausedState::FORMAT,
            space: sys(),
            workflow: prune(),
            paused: true,
            changed_at: t1(),
            changed_by: alice(),
        };
        if let Err(error) = store.write_paused_state(&paused).await {
            panic!("({part}) the store refuses the paused state: {error:?}");
        }
        let last = LastInterval {
            format: LastInterval::FORMAT,
            space: sys(),
            workflow: prune(),
            interval: match Interval::new(t1(), t2()) {
                Ok(interval) => interval,
                Err(error) => panic!("the interval of the test is refused: {error}"),
            },
        };
        if let Err(error) = store.write_last_interval(&last).await {
            panic!("({part}) the store refuses the last interval: {error:?}");
        }
        let clone = tmp.at("clone");
        applied(
            &store,
            &sys(),
            &workflow("other"),
            OTHER_TEXT,
            t1(),
            None,
            &clone,
        )
        .await;
        applied(&store, &ops(), &prune(), OPS_TEXT, t1(), None, &clone).await;
        let tombstone = format!("{}/removed.json", tmp.dir());
        if part == "b" {
            removed(&store).await;
            assert!(exists(&tombstone), "(b) the removal left no removed.json");
            write_file(&tombstone, "{");
        }
        let before = tmp.tree();
        let calls = Cell::new(0);

        if part == "a" {
            let (accepted, what) = kept(ensure(&store, TEXT, t2(), never).await);
            assert_eq!(what, Kept::Current, "(a)");
            assert_eq!(accepted, record, "(a)");
        } else {
            let (_, damaged) = created(ensure(&store, TEXT, t2(), pass(TEXT, &calls)).await);
            assert_eq!(damaged, Some(tombstone), "(b)");
            assert_eq!(calls.get(), 1, "(b) the calls of the check");
        }

        match store.paused_state(&sys(), &prune()).await {
            Ok(found) => assert_eq!(found, Some(paused), "({part}) the paused state"),
            Err(error) => panic!("({part}) the paused state cannot be read: {error:?}"),
        }
        match store.last_interval(&sys(), &prune()).await {
            Ok(found) => assert_eq!(found, Some(last), "({part}) the last interval"),
            Err(error) => panic!("({part}) the last interval cannot be read: {error:?}"),
        }
        // Every entry that is not at or below `DIR` is what it was before the call.
        let after = tmp.tree();
        let outside = |name: &&String| {
            *name != "workflows/system/prune" && !name.starts_with("workflows/system/prune/")
        };
        let before_outside: Vec<_> = before.iter().filter(|(name, _)| outside(name)).collect();
        let after_outside: Vec<_> = after.iter().filter(|(name, _)| outside(name)).collect();
        assert!(!before_outside.is_empty(), "({part})");
        assert!(
            before_outside == after_outside,
            "({part}) an entry outside the folder of the workflow was changed: before {:?}, \
             after {:?}",
            before_outside
                .iter()
                .map(|(name, _)| name)
                .collect::<Vec<_>>(),
            after_outside
                .iter()
                .map(|(name, _)| name)
                .collect::<Vec<_>>()
        );
        // D16: a workflow of another name, and one of the same name in another space.
        for (space, name, text) in [
            (sys(), workflow("other"), OTHER_TEXT),
            (ops(), prune(), OPS_TEXT),
        ] {
            match copy_of(&store, &space, &name).await {
                Some(copy) => assert_eq!(copy.yaml, text, "({part}) {name} of {space}"),
                None => panic!("({part}) the workflow {name} of {space} is gone"),
            }
        }
    }
}
