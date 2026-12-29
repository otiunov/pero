//! Cases 36 to 39: removing a workflow, and the name that returns (specification, RM1 to RM6
//! and the examples E5 and E6).

use std::fs;

use pero_state::{Acceptance, Removal, WorkflowStore};

use crate::scenes::removal_of_case_36;
use crate::support::{
    Reads, Tmp, Y1, Y2, acc_apply, accept, after_case_36, alice, apply, bob, by_hand, bytes_of,
    conflict, del, five_reads, json, last, names, paused, paused_state, ready, rec, rec_v2, record,
    refused, remove, start_of_case_36, unchanged, v2,
};

#[test]
fn case_36_a_removal_keeps_the_record_as_the_tombstone_and_leaves_the_small_documents() {
    let tmp = Tmp::new();
    let store = start_of_case_36(&tmp);
    let record_bytes = bytes_of(&tmp.accepted());
    let paused_bytes = bytes_of(&tmp.paused());
    let last_bytes = bytes_of(&tmp.last());
    let first_audit = bytes_of(&tmp.audit(1));
    let second_audit = bytes_of(&tmp.audit(2));
    assert_eq!(record_bytes, json(&rec_v2()));

    removal_of_case_36(&store);

    let expected = tmp
        .expect()
        .file(&tmp.removed(), &record_bytes)
        .file(&tmp.paused(), &paused_bytes)
        .file(&tmp.last(), &last_bytes)
        .file(&tmp.audit(1), &first_audit)
        .file(&tmp.audit(2), &second_audit)
        .file(&tmp.audit(3), json(&del(3, bob(), 2)))
        .tree();
    assert_eq!(tmp.tree(), expected);
    assert_eq!(
        five_reads(&store),
        Reads {
            record: None,
            copy: None,
            paused: Some(paused(true, 2, alice())),
            last: Some(last(0, 1)),
            trail: vec![
                acc_apply(0, alice(), 1, Y1),
                acc_apply(1, bob(), 2, Y2),
                del(3, bob(), 2),
            ],
        }
    );
    assert!(names(&store, "team").is_empty());
}

#[test]
fn case_36_rm2_the_tombstone_holds_the_bytes_of_the_record_in_whatever_spelling_they_had() {
    let tmp = Tmp::new();
    let store = v2(&tmp);
    // The same document on one line: another spelling of the same JSON.
    let on_one_line = serde_json::to_vec(&rec_v2()).unwrap();
    assert_ne!(on_one_line, json(&rec_v2()));
    fs::write(tmp.accepted(), &on_one_line).unwrap();
    assert_eq!(record(&store), Some(rec_v2()));

    assert_eq!(remove(&store, 3, &bob()), Removal::Removed(rec_v2()));

    assert_eq!(bytes_of(&tmp.removed()), on_one_line);
    assert_eq!(
        accept(&store, &apply(Y1, 4, alice())),
        Acceptance {
            previous: None,
            accepted: rec(3, Y1, 4, alice()),
            damaged: None,
        }
    );
}

#[test]
fn case_37_removing_a_workflow_that_does_not_exist_changes_nothing() {
    // (a) The workflow was removed before.
    let tmp = Tmp::new();
    let store = after_case_36(&tmp);
    let before = tmp.tree();

    assert_eq!(remove(&store, 4, &alice()), Removal::Absent);
    unchanged(&tmp, &before);

    // (b) A folder that holds a copy and no record.
    let tmp = Tmp::new();
    by_hand(&tmp.copy(1), Y1);
    let store = tmp.store();
    let before = tmp.tree();

    assert_eq!(remove(&store, 4, &alice()), Removal::Absent);
    unchanged(&tmp, &before);
    assert_eq!(bytes_of(&tmp.copy(1)), Y1.as_bytes());
}

#[test]
fn case_38_the_version_count_goes_on_when_the_name_returns() {
    let tmp = Tmp::new();
    let store = after_case_36(&tmp);
    let tombstone = bytes_of(&tmp.removed());
    let paused_bytes = bytes_of(&tmp.paused());
    let last_bytes = bytes_of(&tmp.last());
    assert_eq!(tombstone, json(&rec_v2()));

    let first = ready(store.accept_workflow(&apply(Y1, 4, alice()), None)).unwrap();

    let third = rec(3, Y1, 4, alice());
    assert_eq!(
        first,
        Acceptance {
            previous: None,
            accepted: third.clone(),
            damaged: None,
        }
    );
    assert_eq!(bytes_of(&tmp.copy(3)), Y1.as_bytes());
    assert_eq!(bytes_of(&tmp.removed()), tombstone);
    assert_eq!(bytes_of(&tmp.paused()), paused_bytes);
    assert_eq!(bytes_of(&tmp.last()), last_bytes);
    assert_eq!(bytes_of(&tmp.audit(4)), json(&acc_apply(4, alice(), 3, Y1)));
    assert_eq!(paused_state(&store), Some(paused(true, 2, alice())));

    assert_eq!(remove(&store, 5, &bob()), Removal::Removed(third.clone()));
    assert_eq!(bytes_of(&tmp.removed()), json(&third));

    let second = ready(store.accept_workflow(&apply(Y1, 6, alice()), None)).unwrap();

    assert_eq!(
        second,
        Acceptance {
            previous: None,
            accepted: rec(4, Y1, 6, alice()),
            damaged: None,
        }
    );
}

#[test]
fn case_39_the_version_of_a_removed_workflow_is_no_base_version() {
    let tmp = Tmp::new();
    let store = after_case_36(&tmp);
    let before = tmp.tree();

    assert_eq!(
        refused(ready(
            store.accept_workflow(&apply(Y1, 4, alice()), Some(2))
        )),
        conflict(2, None)
    );

    unchanged(&tmp, &before);
}
