//! Cases 68 to 71: a damaged record and a damaged tombstone (specification, DM1 to DM7, with
//! CR8, CR9 and example E7).

use std::fs;

use pero_contracts::state::{AcceptedWorkflow, AuditRecord};
use pero_state::{Acceptance, Removal, WorkflowStore};

use crate::support::{
    Reads, Tmp, Y1, Y2, Y3, acc_apply, accept, alice, apply, bob, by_hand, bytes_of, del, empty,
    five_reads, folder_by_hand, four_damaged_contents, json, json_with_format_2, last, names,
    names_in, pair, paused, ready, rec, rec_v1, record, refused, remove, run_started, sp,
    start_of_case_36, storage, t, trail, unchanged, v1, v2, version_overflow, wf, workflow,
    write_paused,
};

/// Case 68 for one of the four damaged contents.
fn accept_over_a_damaged_record(which: usize) {
    let tmp = Tmp::new();
    let store = start_of_case_36(&tmp);
    let (name, content) = four_damaged_contents(&bytes_of(&tmp.accepted()))[which].clone();
    fs::write(tmp.accepted(), &content).unwrap();
    let paused_bytes = bytes_of(&tmp.paused());
    let last_bytes = bytes_of(&tmp.last());
    let first_audit = bytes_of(&tmp.audit(1));
    let second_audit = bytes_of(&tmp.audit(2));

    let acceptance = ready(store.accept_workflow(&apply(Y1, 3, alice()), None)).unwrap();

    let third = rec(3, Y1, 3, alice());
    assert_eq!(
        acceptance,
        Acceptance {
            previous: None,
            accepted: third.clone(),
            damaged: Some(tmp.accepted()),
        },
        "{name}"
    );
    let expected = tmp
        .expect()
        .file(&tmp.accepted(), json(&third))
        .file(&tmp.copy(3), Y1)
        .file(&tmp.paused(), &paused_bytes)
        .file(&tmp.last(), &last_bytes)
        .file(&tmp.audit(1), &first_audit)
        .file(&tmp.audit(2), &second_audit)
        .file(&tmp.audit(3), json(&acc_apply(3, alice(), 3, Y1)))
        .tree();
    assert_eq!(tmp.tree(), expected, "{name}");
    assert_eq!(
        five_reads(&store),
        Reads {
            record: Some(third.clone()),
            copy: Some(pair(third, Y1)),
            paused: Some(paused(true, 2, alice())),
            last: Some(last(0, 1)),
            trail: vec![
                acc_apply(0, alice(), 1, Y1),
                acc_apply(1, bob(), 2, Y2),
                acc_apply(3, alice(), 3, Y1),
            ],
        },
        "{name}"
    );
    assert_eq!(names(&store, "team"), ["portal-export"], "{name}");
}

#[test]
fn case_68_an_accept_without_a_base_version_replaces_a_record_of_no_bytes() {
    accept_over_a_damaged_record(0);
}

#[test]
fn case_68_an_accept_without_a_base_version_replaces_a_record_that_was_cut_short() {
    accept_over_a_damaged_record(1);
}

#[test]
fn case_68_an_accept_without_a_base_version_replaces_a_record_without_members() {
    accept_over_a_damaged_record(2);
}

#[test]
fn case_68_an_accept_without_a_base_version_replaces_a_document_of_another_kind() {
    accept_over_a_damaged_record(3);
}

/// The answer of case 69 for the version `version`: the accept of `apply(Y1, 0, alice)` over
/// `EMPTY`.
fn counted_on_to(tmp: &Tmp, version: u32) -> Acceptance {
    Acceptance {
        previous: None,
        accepted: rec(version, Y1, 0, alice()),
        damaged: Some(tmp.accepted()),
    }
}

#[test]
fn case_69a_nothing_survives_and_the_count_starts_at_1() {
    let tmp = Tmp::new();
    let store = empty(&tmp);
    assert_eq!(names_in(&tmp.dir()), ["accepted.json"]);

    let acceptance = ready(store.accept_workflow(&apply(Y1, 0, alice()), None)).unwrap();

    assert_eq!(acceptance, counted_on_to(&tmp, 1));
    let expected = tmp
        .expect()
        .file(&tmp.accepted(), json(&rec_v1()))
        .file(&tmp.copy(1), Y1)
        .file(&tmp.audit(1), json(&acc_apply(0, alice(), 1, Y1)))
        .tree();
    assert_eq!(tmp.tree(), expected);
}

#[test]
fn case_69b_the_copy_names_count_whatever_kind_of_entry_has_them() {
    const NO_COPY_NAMES: [&str; 3] = ["v012.yaml", "v4294967296.yaml", ".v15.yaml.tmp"];
    let tmp = Tmp::new();
    let store = empty(&tmp);
    let dir = tmp.dir();
    fs::write(format!("{dir}/v7.yaml"), b"an older copy").unwrap();
    for name in NO_COPY_NAMES {
        fs::write(format!("{dir}/{name}"), name).unwrap();
    }
    folder_by_hand(&format!("{dir}/v9.yaml"));

    let acceptance = ready(store.accept_workflow(&apply(Y1, 0, alice()), None)).unwrap();

    assert_eq!(acceptance, counted_on_to(&tmp, 10));
    let mut expected = tmp
        .expect()
        .file(&tmp.accepted(), json(&rec(10, Y1, 0, alice())))
        .file(&tmp.copy(10), Y1)
        .file(&tmp.audit(1), json(&acc_apply(0, alice(), 10, Y1)))
        .folder(&format!("{dir}/v9.yaml"));
    for name in NO_COPY_NAMES {
        expected = expected.file(&format!("{dir}/{name}"), name);
    }
    assert_eq!(tmp.tree(), expected.tree());
}

#[test]
fn case_69c_the_audit_records_of_the_trail_count_and_what_cannot_be_used_gives_no_number() {
    let tmp = Tmp::new();
    let store = empty(&tmp);
    by_hand(&tmp.audit(1), json(&acc_apply(0, alice(), 4, Y1)));
    by_hand(&tmp.audit(2), json(&del(1, bob(), 6)));
    let of_billing = AuditRecord {
        workflow: workflow("billing"),
        ..acc_apply(2, bob(), 40, Y1)
    };
    by_hand(&tmp.audit(3), json(&of_billing));
    let whole = json(&acc_apply(2, bob(), 50, Y1));
    by_hand(&tmp.audit(4), &whole[..whole.len() - 10]);
    folder_by_hand(&tmp.audit(5));
    by_hand(&tmp.audit(6), json(&run_started()));
    by_hand(
        &format!("{}/77.json", tmp.audit_dir()),
        json(&acc_apply(2, bob(), 60, Y1)),
    );

    let acceptance = ready(store.accept_workflow(&apply(Y1, 0, alice()), None)).unwrap();

    assert_eq!(acceptance, counted_on_to(&tmp, 7));
    assert_eq!(bytes_of(&tmp.audit(7)), json(&acc_apply(0, alice(), 7, Y1)));
    assert_eq!(
        names_in(&tmp.audit_dir()),
        [
            "0000000001.json",
            "0000000002.json",
            "0000000003.json",
            "0000000004.json",
            "0000000005.json",
            "0000000006.json",
            "0000000007.json",
            "77.json",
        ]
    );
}

#[test]
fn case_69d_a_tombstone_of_the_workflow_counts() {
    let tmp = Tmp::new();
    let store = empty(&tmp);
    let tombstone = json(&rec(12, Y2, 0, bob()));
    fs::write(tmp.removed(), &tombstone).unwrap();

    let acceptance = ready(store.accept_workflow(&apply(Y1, 0, alice()), None)).unwrap();

    assert_eq!(acceptance, counted_on_to(&tmp, 13));
    assert_eq!(bytes_of(&tmp.removed()), tombstone);
}

/// Case 69 (e): a tombstone that cannot be used gives no number and no error, and is left as
/// it is.
fn a_tombstone_that_gives_no_number(by_hand: impl FnOnce(&Tmp)) {
    let tmp = Tmp::new();
    let store = empty(&tmp);
    by_hand(&tmp);
    let before = tmp.tree();
    let tombstone = tmp.name(&tmp.removed());

    let acceptance = ready(store.accept_workflow(&apply(Y1, 0, alice()), None)).unwrap();

    assert_eq!(acceptance, counted_on_to(&tmp, 1));
    let after = tmp.tree();
    assert!(before.contains_key(&tombstone));
    assert_eq!(after.get(&tombstone), before.get(&tombstone));
}

#[test]
fn case_69e_a_tombstone_of_another_workflow_gives_no_number() {
    a_tombstone_that_gives_no_number(|tmp| {
        let of_billing = AcceptedWorkflow {
            workflow: workflow("billing"),
            ..rec(12, Y2, 0, bob())
        };
        fs::write(tmp.removed(), json(&of_billing)).unwrap();
    });
}

#[test]
fn case_69e_a_tombstone_of_a_newer_format_gives_no_number() {
    a_tombstone_that_gives_no_number(|tmp| {
        fs::write(tmp.removed(), json_with_format_2(&rec(12, Y2, 0, bob()))).unwrap();
    });
}

#[test]
fn case_69e_a_folder_in_place_of_the_tombstone_gives_no_number() {
    a_tombstone_that_gives_no_number(|tmp| fs::create_dir(tmp.removed()).unwrap());
}

#[test]
fn case_69e_a_tombstone_of_one_byte_gives_no_number() {
    a_tombstone_that_gives_no_number(|tmp| fs::write(tmp.removed(), b"{").unwrap());
}

#[test]
fn case_69f_a_copy_name_of_the_greatest_version_leaves_no_next_one() {
    let tmp = Tmp::new();
    let store = empty(&tmp);
    fs::write(format!("{}/v4294967295.yaml", tmp.dir()), b"a copy").unwrap();
    let before = tmp.tree();

    assert_eq!(
        refused(ready(store.accept_workflow(&apply(Y1, 0, alice()), None))),
        version_overflow()
    );
    unchanged(&tmp, &before);
}

#[test]
fn case_69g_a_listing_that_fails_fails_the_count_and_the_accept() {
    let tmp = Tmp::new();
    let store = empty(&tmp);
    fs::write(tmp.audit_dir(), b"not a folder").unwrap();
    let before = tmp.tree();

    assert_eq!(
        refused(ready(store.accept_workflow(&apply(Y1, 0, alice()), None))),
        storage("ListFolder", &tmp.audit_dir())
    );
    unchanged(&tmp, &before);
}

#[test]
fn case_70a_the_count_does_not_fall_back_over_a_damaged_record() {
    let tmp = Tmp::new();
    let store = v2(&tmp);
    fs::write(tmp.accepted(), b"").unwrap();

    let acceptance = ready(store.accept_workflow(&apply(Y3, 2, alice()), None)).unwrap();

    assert_eq!(
        acceptance,
        Acceptance {
            previous: None,
            accepted: rec(3, Y3, 2, alice()),
            damaged: Some(tmp.accepted()),
        }
    );
    assert_eq!(
        trail(&store),
        [
            acc_apply(0, alice(), 1, Y1),
            acc_apply(1, bob(), 2, Y2),
            acc_apply(2, alice(), 3, Y3),
        ]
    );
}

#[test]
fn case_70b_an_old_tombstone_beside_a_damaged_record_does_not_set_the_count_back() {
    let tmp = Tmp::new();
    let store = v1(&tmp);
    assert_eq!(remove(&store, 1, &bob()), Removal::Removed(rec_v1()));
    assert_eq!(accept(&store, &apply(Y2, 2, alice())).accepted.version, 2);
    assert_eq!(accept(&store, &apply(Y3, 3, alice())).accepted.version, 3);
    fs::write(tmp.accepted(), b"").unwrap();
    assert_eq!(bytes_of(&tmp.removed()), json(&rec_v1()));

    let acceptance = ready(store.accept_workflow(&apply(Y1, 4, alice()), None)).unwrap();

    assert_eq!(
        acceptance,
        Acceptance {
            previous: None,
            accepted: rec(4, Y1, 4, alice()),
            damaged: Some(tmp.accepted()),
        }
    );
}

#[test]
fn case_70c_a_copy_that_an_interrupted_accept_left_counts_and_its_number_is_left_out() {
    let tmp = Tmp::new();
    let store = v2(&tmp);
    fs::write(tmp.copy(3), Y3).unwrap();
    fs::write(tmp.accepted(), b"").unwrap();

    let acceptance = ready(store.accept_workflow(&apply(Y1, 4, alice()), None)).unwrap();

    assert_eq!(
        acceptance,
        Acceptance {
            previous: None,
            accepted: rec(4, Y1, 4, alice()),
            damaged: Some(tmp.accepted()),
        }
    );
    assert_eq!(names_in(&tmp.dir()), ["accepted.json", "audit", "v4.yaml"]);
    assert_eq!(bytes_of(&tmp.copy(4)), Y1.as_bytes());
}

/// Case 71 (a) and (b): the removal of `V2` with a pause, whose record holds `content`, and
/// the accept after it.
fn remove_a_damaged_record(content: &[u8]) {
    let tmp = Tmp::new();
    let store = v2(&tmp);
    write_paused(&store, &paused(true, 2, alice()));
    fs::write(tmp.accepted(), content).unwrap();
    let paused_bytes = bytes_of(&tmp.paused());
    let first_audit = bytes_of(&tmp.audit(1));
    let second_audit = bytes_of(&tmp.audit(2));

    let removal = ready(store.remove_workflow(&sp(), &wf(), t(3), &bob())).unwrap();

    assert_eq!(
        removal,
        Removal::RemovedDamaged {
            path: tmp.accepted(),
            version: 2,
        }
    );
    let expected = tmp
        .expect()
        .file(&tmp.removed(), content)
        .file(&tmp.paused(), &paused_bytes)
        .file(&tmp.audit(1), &first_audit)
        .file(&tmp.audit(2), &second_audit)
        .file(&tmp.audit(3), json(&del(3, bob(), 2)))
        .tree();
    assert_eq!(tmp.tree(), expected);
    assert_eq!(record(&store), None);
    assert!(names(&store, "team").is_empty());

    assert_eq!(remove(&store, 3, &bob()), Removal::Absent);
    unchanged(&tmp, &expected);

    let acceptance = ready(store.accept_workflow(&apply(Y1, 5, alice()), None)).unwrap();

    assert_eq!(
        acceptance,
        Acceptance {
            previous: None,
            accepted: rec(3, Y1, 5, alice()),
            damaged: Some(tmp.removed()),
        }
    );
    assert_eq!(bytes_of(&tmp.removed()), content);
    assert_eq!(
        trail(&store),
        [
            acc_apply(0, alice(), 1, Y1),
            acc_apply(1, bob(), 2, Y2),
            del(3, bob(), 2),
            acc_apply(5, alice(), 3, Y1),
        ]
    );
}

#[test]
fn case_71a_a_removal_removes_a_record_of_no_bytes_and_keeps_the_count_in_its_audit_record() {
    remove_a_damaged_record(b"");
}

#[test]
fn case_71b_a_removal_removes_a_record_that_was_cut_short_and_keeps_its_bytes_as_the_tombstone() {
    let cut = br#"{"format": 1,"#;
    assert_eq!(cut.len(), 13);
    remove_a_damaged_record(cut);
}

#[test]
fn case_71c_a_removal_over_a_damaged_record_of_which_nothing_survives_names_the_version_0() {
    let tmp = Tmp::new();
    let store = empty(&tmp);

    let removal = ready(store.remove_workflow(&sp(), &wf(), t(3), &bob())).unwrap();

    assert_eq!(
        removal,
        Removal::RemovedDamaged {
            path: tmp.accepted(),
            version: 0,
        }
    );
    let expected = tmp
        .expect()
        .file(&tmp.removed(), b"")
        .file(&tmp.audit(1), json(&del(3, bob(), 0)))
        .tree();
    assert_eq!(tmp.tree(), expected);
    assert_eq!(record(&store), None);
    assert!(names(&store, "team").is_empty());

    assert_eq!(remove(&store, 3, &bob()), Removal::Absent);
    unchanged(&tmp, &expected);
}
