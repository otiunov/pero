//! Cases 45 to 51 and 72 to 74: the paused state and the last scheduled interval
//! (specification, SD1 to SD7 and example E4).

use std::fs;

use pero_contracts::state::{LastInterval, PausedState, StateFile};
use pero_state::{Acceptance, FileStore, Removal, WorkflowStore};

use crate::scenes::calls_of_case_45;
use crate::support::{
    Refusal, Tmp, Y1, Y2, acc_apply, accept, after_case_36, alice, apply, apply_from, bob, by_hand,
    bytes_of, changed, copy, del, exists, folder_by_hand, format_2, invalid, is_folder, json, last,
    last_interval, misplaced, not_found, pair, paused, paused_state, ready, rec, rec_v1, refusal,
    refused, remove, sp, space, storage, trail, ts, unchanged, v1, wf, workflow, write_last,
    write_paused, wrong_format,
};

const PAUSED_KIND: &str = "paused state";
const LAST_KIND: &str = "last interval";

#[test]
fn case_45_a_write_replaces_the_whole_document_and_changes_only_its_file() {
    let tmp = Tmp::new();
    let store = v1(&tmp);

    calls_of_case_45(&tmp, &store);
}

#[test]
fn case_46_the_paused_state_is_the_json_text_of_example_e4() {
    const PAUSED: &str = r#"{
  "format": 1,
  "space": "team",
  "workflow": "portal-export",
  "paused": true,
  "changed_at": "2026-12-10T09:30:00.000Z",
  "changed_by": {
    "kind": "user",
    "name": "alice"
  }
}
"#;
    let tmp = Tmp::new();
    let store = v1(&tmp);
    let state = PausedState {
        format: PausedState::FORMAT,
        space: sp(),
        workflow: wf(),
        paused: true,
        changed_at: ts("2026-12-10T09:30:00.000Z"),
        changed_by: alice(),
    };

    ready(store.write_paused_state(&state)).unwrap();

    assert_eq!(
        String::from_utf8(fs::read(tmp.paused()).unwrap()).unwrap(),
        PAUSED
    );
}

/// The two writes of case 47, for a workflow that does not exist.
fn writes_of_case_47(tmp: &Tmp, store: &FileStore) {
    let before = tmp.tree();

    let error = refusal(ready(store.write_paused_state(&paused(false, 5, alice()))));
    assert_eq!(error.said(), not_found());
    assert_eq!(
        error.to_string(),
        "the workflow portal-export does not exist in the space team"
    );
    let error = refusal(ready(store.write_last_interval(&last(1, 2))));
    assert_eq!(error.said(), not_found());
    assert_eq!(
        error.to_string(),
        "the workflow portal-export does not exist in the space team"
    );

    unchanged(tmp, &before);
}

#[test]
fn case_47_a_write_for_a_workflow_that_does_not_exist_is_refused_and_creates_nothing() {
    // (a) The data root does not exist.
    let tmp = Tmp::new();
    let store = tmp.store();
    writes_of_case_47(&tmp, &store);
    assert!(!exists(tmp.root()));

    // (b) The workflow was removed: its documents are still read, and no longer written.
    let tmp = Tmp::new();
    let store = after_case_36(&tmp);
    writes_of_case_47(&tmp, &store);
    assert_eq!(paused_state(&store), Some(paused(true, 2, alice())));
    assert_eq!(last_interval(&store), Some(last(0, 1)));

    // (c) A folder that holds a copy and no record.
    let tmp = Tmp::new();
    by_hand(&tmp.copy(1), Y1);
    let store = tmp.store();
    writes_of_case_47(&tmp, &store);
}

/// The two writes of case 48: documents that carry the format 2.
fn writes_of_case_48(tmp: &Tmp, store: &FileStore) {
    let before = tmp.tree();
    let state = PausedState {
        format: format_2(),
        ..paused(true, 1, alice())
    };
    let interval = LastInterval {
        format: format_2(),
        ..last(0, 1)
    };

    assert_eq!(
        refused(ready(store.write_paused_state(&state))),
        wrong_format(PAUSED_KIND)
    );
    assert_eq!(
        refused(ready(store.write_last_interval(&interval))),
        wrong_format(LAST_KIND)
    );

    unchanged(tmp, &before);
}

#[test]
fn case_48_a_document_that_cannot_be_written_is_refused_before_the_workflow_is_looked_for() {
    // (a) The workflow does not exist: the answer is `Encode`, not `NotFound`.
    let tmp = Tmp::new();
    let store = tmp.store();
    writes_of_case_48(&tmp, &store);
    assert!(!exists(tmp.root()));

    // (b) The workflow exists.
    let tmp = Tmp::new();
    let store = v1(&tmp);
    writes_of_case_48(&tmp, &store);
}

#[test]
fn case_49_a_paused_state_that_cannot_be_used_is_an_error_of_its_own_read_alone() {
    let tmp = Tmp::new();
    let store = v1(&tmp);
    let path = tmp.paused();
    let the_others_are_read = || {
        assert_eq!(copy(&store), Some(pair(rec_v1(), Y1)));
        assert_eq!(last_interval(&store), None);
    };
    let of_billing = PausedState {
        workflow: workflow("billing"),
        ..paused(true, 1, alice())
    };
    let contents = [
        (Vec::new(), invalid(&path, PAUSED_KIND)),
        (json(&last(0, 1)), invalid(&path, PAUSED_KIND)),
        (json(&of_billing), misplaced(&path, PAUSED_KIND)),
    ];

    for (bytes, expected) in contents {
        fs::write(&path, &bytes).unwrap();
        assert_eq!(refused(ready(store.paused_state(&sp(), &wf()))), expected);
        the_others_are_read();
    }

    // A folder in place of the file.
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    assert_eq!(
        refused(ready(store.paused_state(&sp(), &wf()))),
        storage("Read", &path)
    );
    the_others_are_read();
    let before = tmp.tree();
    assert_eq!(
        refused(ready(store.write_paused_state(&paused(true, 1, alice())))),
        storage("Write", &path)
    );
    unchanged(&tmp, &before);
    assert!(is_folder(&path));

    // The file is empty again: the next write replaces it.
    fs::remove_dir(&path).unwrap();
    fs::write(&path, b"").unwrap();
    ready(store.write_paused_state(&paused(true, 3, bob()))).unwrap();
    assert_eq!(paused_state(&store), Some(paused(true, 3, bob())));
    assert_eq!(bytes_of(&path), json(&paused(true, 3, bob())));
}

#[test]
fn case_49_a_last_interval_that_cannot_be_used_is_an_error_of_its_own_read_alone() {
    let tmp = Tmp::new();
    let store = v1(&tmp);
    let path = tmp.last();
    let the_others_are_read = || {
        assert_eq!(copy(&store), Some(pair(rec_v1(), Y1)));
        assert_eq!(paused_state(&store), None);
    };
    let of_sandbox = LastInterval {
        space: space("sandbox"),
        ..last(0, 1)
    };
    let contents = [
        (Vec::new(), invalid(&path, LAST_KIND)),
        (json(&paused(true, 1, alice())), invalid(&path, LAST_KIND)),
        (json(&of_sandbox), misplaced(&path, LAST_KIND)),
    ];

    for (bytes, expected) in contents {
        fs::write(&path, &bytes).unwrap();
        assert_eq!(refused(ready(store.last_interval(&sp(), &wf()))), expected);
        the_others_are_read();
    }

    // A folder in place of the file.
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    assert_eq!(
        refused(ready(store.last_interval(&sp(), &wf()))),
        storage("Read", &path)
    );
    the_others_are_read();
    let before = tmp.tree();
    assert_eq!(
        refused(ready(store.write_last_interval(&last(0, 1)))),
        storage("Write", &path)
    );
    unchanged(&tmp, &before);
    assert!(is_folder(&path));
}

#[test]
fn case_50_an_accept_leaves_the_paused_state_and_the_last_interval_alone() {
    let tmp = Tmp::new();
    let store = v1(&tmp);
    write_paused(&store, &paused(true, 1, alice()));
    write_last(&store, &last(0, 1));
    let paused_bytes = bytes_of(&tmp.paused());
    let last_bytes = bytes_of(&tmp.last());
    let both_are_as_they_were = || {
        assert_eq!(bytes_of(&tmp.paused()), paused_bytes);
        assert_eq!(bytes_of(&tmp.last()), last_bytes);
        assert_eq!(paused_state(&store), Some(paused(true, 1, alice())));
        assert_eq!(last_interval(&store), Some(last(0, 1)));
    };

    assert_eq!(accept(&store, &apply(Y2, 1, bob())).accepted.version, 2);
    both_are_as_they_were();

    let moved = accept(&store, &apply_from(Y2, 3, bob(), "/home/x"));
    assert_eq!(moved.accepted.source_root.as_deref(), Some("/home/x"));
    assert!(exists(&tmp.audit(3)));
    both_are_as_they_were();
}

#[test]
fn case_51_a_workflow_with_a_damaged_record_exists_for_the_write_of_a_paused_state() {
    let tmp = Tmp::new();
    let store = v1(&tmp);
    fs::write(tmp.accepted(), b"").unwrap();

    ready(store.write_paused_state(&paused(true, 1, alice()))).unwrap();

    assert_eq!(paused_state(&store), Some(paused(true, 1, alice())));
}

#[test]
fn case_72_each_of_the_two_documents_is_removed_by_its_own_method_and_by_no_other() {
    let tmp = Tmp::new();
    let store = v1(&tmp);
    write_paused(&store, &paused(false, 1, alice()));
    write_last(&store, &last(0, 1));
    let before = tmp.tree();

    ready(store.remove_paused_state(&sp(), &wf())).unwrap();

    let without_the_pause = tmp.tree();
    assert_eq!(
        changed(&before, &without_the_pause),
        [tmp.name(&tmp.paused())]
    );
    assert!(!exists(&tmp.paused()));
    assert_eq!(paused_state(&store), None);
    assert_eq!(last_interval(&store), Some(last(0, 1)));

    ready(store.remove_paused_state(&sp(), &wf())).unwrap();
    unchanged(&tmp, &without_the_pause);

    ready(store.remove_last_interval(&sp(), &wf())).unwrap();

    assert_eq!(
        changed(&without_the_pause, &tmp.tree()),
        [tmp.name(&tmp.last())]
    );
    assert!(!exists(&tmp.last()));
    assert_eq!(paused_state(&store), None);
    assert_eq!(last_interval(&store), None);
    assert_eq!(trail(&store), [acc_apply(0, alice(), 1, Y1)]);

    // A damaged document is removed like any other.
    fs::write(tmp.paused(), b"").unwrap();
    assert_eq!(
        refused(ready(store.paused_state(&sp(), &wf()))),
        invalid(&tmp.paused(), PAUSED_KIND)
    );
    ready(store.remove_paused_state(&sp(), &wf())).unwrap();
    assert!(!exists(&tmp.paused()));
    assert_eq!(paused_state(&store), None);
}

#[test]
fn case_73_the_two_documents_of_a_removed_workflow_can_be_removed_so_that_the_name_starts_afresh() {
    let tmp = Tmp::new();
    let store = v1(&tmp);
    write_paused(&store, &paused(false, 1, alice()));
    write_last(&store, &last(0, 1));
    assert_eq!(remove(&store, 2, &alice()), Removal::Removed(rec_v1()));

    assert_eq!(paused_state(&store), Some(paused(false, 1, alice())));
    ready(store.remove_paused_state(&sp(), &wf())).unwrap();
    ready(store.remove_last_interval(&sp(), &wf())).unwrap();

    let expected = tmp
        .expect()
        .file(&tmp.removed(), json(&rec_v1()))
        .file(&tmp.audit(1), json(&acc_apply(0, alice(), 1, Y1)))
        .file(&tmp.audit(2), json(&del(2, alice(), 1)))
        .tree();
    assert_eq!(tmp.tree(), expected);

    assert_eq!(
        accept(&store, &apply(Y2, 9, bob())),
        Acceptance {
            previous: None,
            accepted: rec(2, Y2, 9, bob()),
            damaged: None,
        }
    );
    assert_eq!(paused_state(&store), None);
    assert_eq!(last_interval(&store), None);
}

/// The two removals of case 74, which the system refuses.
fn removals_of_case_74(tmp: &Tmp, store: &FileStore) {
    let before = tmp.tree();

    assert_eq!(
        refused(ready(store.remove_paused_state(&sp(), &wf()))),
        storage("Remove", &tmp.paused())
    );
    assert_eq!(
        refused(ready(store.remove_last_interval(&sp(), &wf()))),
        storage("Remove", &tmp.last())
    );

    unchanged(tmp, &before);
}

#[test]
fn case_74_a_removal_that_the_system_refuses_is_an_error_and_changes_nothing() {
    // (a) A folder at each of the two paths.
    let tmp = Tmp::new();
    let store = v1(&tmp);
    folder_by_hand(&tmp.paused());
    folder_by_hand(&tmp.last());
    removals_of_case_74(&tmp, &store);

    // (b) A plain file in place of the folder `workflows`.
    let tmp = Tmp::new();
    by_hand(&format!("{}/workflows", tmp.root()), b"not a folder");
    removals_of_case_74(&tmp, &tmp.store());

    // (c) A plain file in place of the folder of the workflow.
    let tmp = Tmp::new();
    by_hand(&tmp.dir(), b"not a folder");
    removals_of_case_74(&tmp, &tmp.store());
}
