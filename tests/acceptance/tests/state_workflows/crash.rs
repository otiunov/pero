//! Cases 56 to 59 and 75 to 77: what a death of the daemon leaves, built by hand; one write
//! that fails alone; and a link at the path of the record (specification, CR1 to CR7, AC8,
//! RM3, AU6 and GN5).

use std::fs;
use std::os::unix::fs::symlink;

use pero_state::{Acceptance, Removal, WorkflowStore};

use crate::support::{
    RB, Reads, Tmp, Y1, Y2, Y3, acc_apply, accept, after_case_36, alice, apply, apply_from, bob,
    by_hand, bytes_of, changed, copy, exists, five_reads, folder_by_hand, is_file, json, names,
    names_in, pair, paused, paused_state, ready, rec, rec_v1, rec_v2, record, refused, remove, sp,
    storage, t, trail, unchanged, v1, v2, wf,
};

#[test]
fn case_56_a_temporary_file_of_an_interrupted_write_is_ignored_and_replaced_by_the_next_write() {
    let tmp = Tmp::new();
    let store = v1(&tmp);
    let temporary = [
        format!("{}/.accepted.json.tmp", tmp.dir()),
        format!("{}/.v2.yaml.tmp", tmp.dir()),
        format!("{}/.paused.json.tmp", tmp.dir()),
        format!("{}/.0000000002.json.tmp", tmp.audit_dir()),
    ];
    for path in &temporary {
        fs::write(path, b"what an interrupted write left").unwrap();
    }

    assert_eq!(
        five_reads(&store),
        Reads {
            record: Some(rec_v1()),
            copy: Some(pair(rec_v1(), Y1)),
            paused: None,
            last: None,
            trail: vec![acc_apply(0, alice(), 1, Y1)],
        }
    );
    assert_eq!(names(&store, "team"), ["portal-export"]);

    assert_eq!(
        accept(&store, &apply(Y2, 1, bob())),
        Acceptance {
            previous: Some(rec_v1()),
            accepted: rec(2, Y2, 1, bob()),
            damaged: None,
        }
    );
    ready(store.write_paused_state(&paused(true, 2, alice()))).unwrap();

    for path in &temporary {
        assert!(!exists(path), "{path} is still there");
    }
    assert_eq!(paused_state(&store), Some(paused(true, 2, alice())));
    assert_eq!(
        names_in(&tmp.audit_dir()),
        ["0000000001.json", "0000000002.json"]
    );
}

#[test]
fn case_57a_a_copy_without_a_record_is_no_workflow_and_the_first_accept_writes_over_it() {
    let tmp = Tmp::new();
    by_hand(&tmp.copy(1), Y2);
    folder_by_hand(&tmp.audit_dir());
    let store = tmp.store();

    assert_eq!(record(&store), None);
    assert!(names(&store, "team").is_empty());

    assert_eq!(
        accept(&store, &apply(Y1, 1, alice())),
        Acceptance {
            previous: None,
            accepted: rec(1, Y1, 1, alice()),
            damaged: None,
        }
    );
    assert_eq!(bytes_of(&tmp.copy(1)), Y1.as_bytes());
    assert_eq!(trail(&store), [acc_apply(1, alice(), 1, Y1)]);
}

#[test]
fn case_57b_the_same_call_after_a_death_takes_the_same_version_and_the_next_audit_number() {
    let tmp = Tmp::new();
    by_hand(&tmp.copy(1), Y2);
    by_hand(&tmp.audit(1), json(&acc_apply(0, alice(), 1, Y1)));
    let store = tmp.store();

    assert_eq!(record(&store), None);
    assert!(names(&store, "team").is_empty());

    assert_eq!(
        accept(&store, &apply(Y1, 1, alice())),
        Acceptance {
            previous: None,
            accepted: rec(1, Y1, 1, alice()),
            damaged: None,
        }
    );
    assert_eq!(bytes_of(&tmp.copy(1)), Y1.as_bytes());
    assert_eq!(
        trail(&store),
        [acc_apply(0, alice(), 1, Y1), acc_apply(1, alice(), 1, Y1)]
    );
}

#[test]
fn case_58_an_older_copy_that_a_cleanup_left_is_removed_by_the_next_new_version() {
    let tmp = Tmp::new();
    let store = v2(&tmp);
    fs::write(tmp.copy(1), Y1).unwrap();

    assert_eq!(copy(&store), Some(pair(rec_v2(), Y2)));

    let before = tmp.tree();
    assert_eq!(
        accept(&store, &apply_from(Y2, 2, bob(), RB)),
        Acceptance {
            previous: Some(rec_v2()),
            accepted: rec_v2(),
            damaged: None,
        }
    );
    unchanged(&tmp, &before);
    assert_eq!(bytes_of(&tmp.copy(1)), Y1.as_bytes());

    assert_eq!(accept(&store, &apply(Y3, 2, alice())).accepted.version, 3);
    assert_eq!(names_in(&tmp.dir()), ["accepted.json", "audit", "v3.yaml"]);
}

#[test]
fn case_59a_a_tombstone_beside_a_record_that_can_be_read_is_not_read() {
    let tmp = Tmp::new();
    let store = v1(&tmp);
    fs::write(tmp.removed(), bytes_of(&tmp.accepted())).unwrap();

    assert_eq!(copy(&store), Some(pair(rec_v1(), Y1)));
    assert_eq!(
        accept(&store, &apply(Y2, 1, bob())),
        Acceptance {
            previous: Some(rec_v1()),
            accepted: rec(2, Y2, 1, bob()),
            damaged: None,
        }
    );
}

#[test]
fn case_59b_a_copy_that_a_removal_left_is_removed_when_the_name_returns() {
    let tmp = Tmp::new();
    let store = after_case_36(&tmp);
    fs::write(tmp.copy(2), Y2).unwrap();

    assert_eq!(record(&store), None);
    assert!(names(&store, "team").is_empty());

    assert_eq!(
        accept(&store, &apply(Y1, 4, alice())),
        Acceptance {
            previous: None,
            accepted: rec(3, Y1, 4, alice()),
            damaged: None,
        }
    );
    assert!(!exists(&tmp.copy(2)));
    assert_eq!(bytes_of(&tmp.copy(3)), Y1.as_bytes());
}

#[test]
fn case_75_when_the_write_of_the_record_fails_its_audit_record_is_removed_again() {
    let tmp = Tmp::new();
    let store = v1(&tmp);
    let blocker = format!("{}/.accepted.json.tmp", tmp.dir());
    fs::create_dir(&blocker).unwrap();
    let before = tmp.tree();
    let expected = storage("Write", &tmp.accepted());

    // A new version: the copy is written, the record is not.
    assert_eq!(
        refused(ready(store.accept_workflow(&apply(Y2, 1, bob()), None))),
        expected
    );
    let after_the_first = tmp.tree();
    assert_eq!(changed(&before, &after_the_first), [tmp.name(&tmp.copy(2))]);
    assert!(!exists(&tmp.audit(2)));
    assert_eq!(bytes_of(&tmp.copy(2)), Y2.as_bytes());
    assert_eq!(copy(&store), Some(pair(rec_v1(), Y1)));

    // The same file from another root: nothing but the record would be written.
    assert_eq!(
        refused(ready(
            store.accept_workflow(&apply_from(Y1, 1, bob(), "/home/x"), None)
        )),
        expected
    );
    unchanged(&tmp, &after_the_first);
    assert!(!exists(&tmp.audit(2)));

    fs::remove_dir(&blocker).unwrap();
    assert_eq!(
        accept(&store, &apply(Y2, 1, bob())),
        Acceptance {
            previous: Some(rec_v1()),
            accepted: rec(2, Y2, 1, bob()),
            damaged: None,
        }
    );
    assert_eq!(bytes_of(&tmp.audit(2)), json(&acc_apply(1, bob(), 2, Y2)));
    assert_eq!(
        names_in(&tmp.audit_dir()),
        ["0000000001.json", "0000000002.json"]
    );
}

#[test]
fn case_76a_when_the_write_of_the_audit_record_fails_the_accept_leaves_the_workflow_as_it_was() {
    let tmp = Tmp::new();
    let store = v1(&tmp);
    fs::create_dir(format!("{}/.0000000002.json.tmp", tmp.audit_dir())).unwrap();
    let before = tmp.tree();

    assert_eq!(
        refused(ready(store.accept_workflow(&apply(Y2, 1, bob()), None))),
        storage("Write", &tmp.audit(2))
    );

    assert_eq!(changed(&before, &tmp.tree()), [tmp.name(&tmp.copy(2))]);
    assert_eq!(bytes_of(&tmp.copy(2)), Y2.as_bytes());
    assert_eq!(bytes_of(&tmp.accepted()), json(&rec_v1()));
    assert_eq!(copy(&store), Some(pair(rec_v1(), Y1)));
}

#[test]
fn case_76b_when_the_write_of_the_audit_record_fails_the_removal_leaves_the_workflow_as_it_was() {
    let tmp = Tmp::new();
    let store = v1(&tmp);
    let blocker = format!("{}/.0000000002.json.tmp", tmp.audit_dir());
    fs::create_dir(&blocker).unwrap();
    let record_bytes = bytes_of(&tmp.accepted());
    let before = tmp.tree();

    assert_eq!(
        refused(ready(store.remove_workflow(&sp(), &wf(), t(1), &bob()))),
        storage("Write", &tmp.audit(2))
    );

    assert_eq!(changed(&before, &tmp.tree()), [tmp.name(&tmp.removed())]);
    assert_eq!(bytes_of(&tmp.removed()), record_bytes);
    assert_eq!(bytes_of(&tmp.accepted()), record_bytes);
    assert_eq!(copy(&store), Some(pair(rec_v1(), Y1)));

    // A tombstone beside a record that can be read is not read.
    fs::remove_dir(&blocker).unwrap();
    assert_eq!(
        accept(&store, &apply(Y2, 1, bob())),
        Acceptance {
            previous: Some(rec_v1()),
            accepted: rec(2, Y2, 1, bob()),
            damaged: None,
        }
    );
}

#[test]
fn case_77_a_link_that_leads_nowhere_at_the_path_of_the_record() {
    let tmp = Tmp::new();
    let store = v1(&tmp);
    let nowhere = tmp.beside("nowhere");
    fs::remove_file(tmp.accepted()).unwrap();
    symlink(&nowhere, tmp.accepted()).unwrap();
    let is_link =
        |path: &str| fs::symlink_metadata(path).is_ok_and(|entry| entry.file_type().is_symlink());
    assert!(is_link(&tmp.accepted()));

    assert_eq!(names(&store, "team"), ["portal-export"]);
    assert_eq!(record(&store), None);
    assert_eq!(copy(&store), None);

    let before = tmp.tree();
    assert_eq!(remove(&store, 1, &bob()), Removal::Absent);
    unchanged(&tmp, &before);
    assert!(is_link(&tmp.accepted()));

    ready(store.write_paused_state(&paused(true, 1, alice()))).unwrap();
    assert_eq!(paused_state(&store), Some(paused(true, 1, alice())));

    let first = rec(1, Y2, 2, bob());
    assert_eq!(
        accept(&store, &apply(Y2, 2, bob())),
        Acceptance {
            previous: None,
            accepted: first.clone(),
            damaged: None,
        }
    );
    assert!(is_file(&tmp.accepted()));
    assert_eq!(bytes_of(&tmp.accepted()), json(&first));
    assert!(!exists(&nowhere));
    assert_eq!(copy(&store), Some(pair(first, Y2)));
}
