//! Cases 52 to 55: the audit trail (specification, AU1 to AU8, with LY3 and LY4).

use std::fs;

use pero_contracts::state::AuditRecord;
use pero_state::{Acceptance, Removal, WorkflowStore};

use crate::support::{
    Refusal, Said, Tmp, Y1, Y2, Y3, acc_apply, accept, alice, apply, apply_from, bob, by_hand,
    bytes_of, conflict, del, invalid, is_folder, json, last, misplaced, names_in, paused, ready,
    rec, rec_v1, refused, remove, run_started, sp, storage, trail, unchanged, v1, v2, wf, workflow,
    write_last, write_paused,
};

const AUDIT_KIND: &str = "audit record";

#[test]
fn case_52_one_audit_record_for_every_write_and_every_removal_of_the_record_and_for_nothing_else() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let from_x = apply_from(Y2, 2, alice(), "/home/x");

    accept(&store, &apply(Y1, 0, alice()));
    accept(&store, &apply(Y2, 1, bob()));
    accept(&store, &from_x);
    let again = accept(&store, &from_x);
    assert_eq!(again.previous.as_ref(), Some(&again.accepted));
    assert_eq!(
        refused(ready(
            store.accept_workflow(&apply(Y3, 2, alice()), Some(1))
        )),
        conflict(1, Some(2))
    );
    write_paused(&store, &paused(true, 2, alice()));
    write_last(&store, &last(0, 1));
    assert_eq!(remove(&store, 3, &bob()), Removal::Removed(again.accepted));
    assert_eq!(remove(&store, 3, &bob()), Removal::Absent);
    accept(&store, &apply(Y1, 4, alice()));

    assert_eq!(
        trail(&store),
        [
            acc_apply(0, alice(), 1, Y1),
            acc_apply(1, bob(), 2, Y2),
            acc_apply(2, alice(), 2, Y2),
            del(3, bob(), 2),
            acc_apply(4, alice(), 3, Y1),
        ]
    );
    assert_eq!(
        names_in(&tmp.audit_dir()),
        [
            "0000000001.json",
            "0000000002.json",
            "0000000003.json",
            "0000000004.json",
            "0000000005.json",
        ]
    );
}

#[test]
fn case_53_the_next_number_follows_the_greatest_record_name_and_other_names_are_ignored() {
    const OTHERS: [&str; 8] = [
        "41.json",
        "00000000099.json",
        "0000000000.json",
        "4294967296.json",
        "9999999999.json",
        "0000000077.json.bak",
        ".0000000078.json.tmp",
        "0000000079.JSON",
    ];
    let tmp = Tmp::new();
    let store = v1(&tmp);
    let audit = tmp.audit_dir();
    by_hand(&tmp.audit(41), json(&del(9, bob(), 1)));
    for name in OTHERS {
        fs::write(format!("{audit}/{name}"), name).unwrap();
    }
    let the_others_are_unchanged = || {
        for name in OTHERS {
            assert_eq!(bytes_of(&format!("{audit}/{name}")), name.as_bytes());
        }
    };

    assert_eq!(accept(&store, &apply(Y2, 1, bob())).accepted.version, 2);

    assert_eq!(bytes_of(&tmp.audit(42)), json(&acc_apply(1, bob(), 2, Y2)));
    assert_eq!(
        trail(&store),
        [
            acc_apply(0, alice(), 1, Y1),
            del(9, bob(), 1),
            acc_apply(1, bob(), 2, Y2),
        ]
    );
    the_others_are_unchanged();

    fs::remove_file(tmp.audit(41)).unwrap();
    assert_eq!(accept(&store, &apply(Y3, 2, alice())).accepted.version, 3);

    assert_eq!(
        bytes_of(&tmp.audit(43)),
        json(&acc_apply(2, alice(), 3, Y3))
    );
    the_others_are_unchanged();
    let mut expected: Vec<String> = OTHERS.iter().map(ToString::to_string).collect();
    expected
        .extend(["0000000001.json", "0000000042.json", "0000000043.json"].map(ToString::to_string));
    expected.sort();
    assert_eq!(names_in(&audit), expected);
}

#[test]
fn case_54_a_record_that_cannot_be_used_is_returned_beside_the_others_and_hides_none() {
    let tmp = Tmp::new();
    let store = v2(&tmp);
    accept(&store, &apply(Y2, 2, alice()));
    assert_eq!(trail(&store).len(), 3);
    let cut = bytes_of(&tmp.audit(2))[..30].to_vec();
    fs::write(tmp.audit(2), cut).unwrap();
    let of_billing = AuditRecord {
        workflow: workflow("billing"),
        ..acc_apply(5, bob(), 2, Y2)
    };
    fs::write(tmp.audit(4), json(&of_billing)).unwrap();
    fs::create_dir(tmp.audit(5)).unwrap();
    fs::write(tmp.audit(6), json(&run_started())).unwrap();
    let before = tmp.tree();

    let trail = ready(store.audit_trail(&sp(), &wf())).unwrap();

    assert_eq!(
        trail.records,
        [
            acc_apply(0, alice(), 1, Y1),
            acc_apply(2, alice(), 2, Y2),
            run_started(),
        ]
    );
    let damaged: Vec<Said> = trail.damaged.iter().map(Refusal::said).collect();
    assert_eq!(
        damaged,
        [
            invalid(&tmp.audit(2), AUDIT_KIND),
            misplaced(&tmp.audit(4), AUDIT_KIND),
            storage("Read", &tmp.audit(5)),
        ]
    );
    unchanged(&tmp, &before);
}

#[test]
fn case_55a_a_missing_audit_folder_is_an_empty_trail_and_the_next_accept_starts_it_again() {
    let tmp = Tmp::new();
    let store = v1(&tmp);
    fs::remove_dir_all(tmp.audit_dir()).unwrap();

    let trail_before = ready(store.audit_trail(&sp(), &wf())).unwrap();
    assert!(trail_before.records.is_empty());
    assert!(trail_before.damaged.is_empty());

    assert_eq!(
        accept(&store, &apply(Y2, 1, bob())),
        Acceptance {
            previous: Some(rec_v1()),
            accepted: rec(2, Y2, 1, bob()),
            damaged: None,
        }
    );

    assert!(is_folder(&tmp.audit_dir()));
    assert_eq!(names_in(&tmp.audit_dir()), ["0000000001.json"]);
    assert_eq!(bytes_of(&tmp.audit(1)), json(&acc_apply(1, bob(), 2, Y2)));
    assert_eq!(trail(&store), [acc_apply(1, bob(), 2, Y2)]);
}

#[test]
fn case_55b_a_plain_file_in_place_of_the_audit_folder_fails_the_trail() {
    let tmp = Tmp::new();
    let store = v1(&tmp);
    fs::remove_dir_all(tmp.audit_dir()).unwrap();
    fs::write(tmp.audit_dir(), b"not a folder").unwrap();
    let before = tmp.tree();

    assert_eq!(
        refused(ready(store.audit_trail(&sp(), &wf()))),
        storage("ListFolder", &tmp.audit_dir())
    );
    unchanged(&tmp, &before);
}
