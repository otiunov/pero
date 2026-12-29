//! Cases 10 to 28: accepting a workflow file (specification, AC1 to AC11, with AU2, AU3,
//! LY2, LY4 and the examples E2, E3 and E7).

use std::fs;

use pero_contracts::ContentHash;
use pero_contracts::state::{AcceptedThrough, AcceptedWorkflow, Actor, AuditRecord, StateFile};
use pero_state::{Acceptance, AcceptedCopy, FileStore, NewVersion, Removal, WorkflowStore};

use crate::scenes::call_of_case_10;
use crate::support::{
    Expected, F1, F2, RA, RECORD_KIND, Refusal, SRC, Said, Tmp, Wrong, Y1, Y2, Y3, acc, acc_apply,
    accept, accept_at, alice, apply, apply_from, audit_full, bob, by_hand, bytes_of, changed,
    conflict, copy, del, exists, folder_by_hand, is_file, json, json_with_format_2, misplaced,
    names, names_in, pair, paused, ready, rec, rec_v1, rec_v2, record, refusal, refused, reload,
    remove, seven_record_contents, sp, space, storage, t, unchanged, unsupported, v1, v2,
    version_overflow, wf, workflow,
};

/// `rec` with another `source_root`.
fn rec_from(record: AcceptedWorkflow, root: &str) -> AcceptedWorkflow {
    AcceptedWorkflow {
        source_root: Some(root.to_owned()),
        ..record
    }
}

#[test]
fn case_10_a_new_version_replaces_the_record_and_removes_the_older_copy() {
    let tmp = Tmp::new();
    let store = v1(&tmp);

    call_of_case_10(&store);

    let expected = tmp
        .expect()
        .file(&tmp.accepted(), json(&rec_v2()))
        .file(&tmp.copy(2), Y2)
        .file(&tmp.audit(1), json(&acc_apply(0, alice(), 1, Y1)))
        .file(&tmp.audit(2), json(&acc_apply(1, bob(), 2, Y2)))
        .tree();
    assert_eq!(tmp.tree(), expected);
}

#[test]
fn case_11_the_same_file_from_the_same_source_writes_nothing() {
    let tmp = Tmp::new();
    let store = v1(&tmp);
    let before = tmp.tree();
    let same = Acceptance {
        previous: Some(rec_v1()),
        accepted: rec_v1(),
        damaged: None,
    };

    assert_eq!(accept(&store, &apply(Y1, 3, bob())), same);
    unchanged(&tmp, &before);

    let by_the_daemon = NewVersion {
        space: sp(),
        workflow: wf(),
        yaml: Y1.to_owned(),
        accepted_at: t(4),
        accepted_by: Actor::Daemon,
        through: AcceptedThrough::Reload,
        source_root: Some(RA.to_owned()),
        source_file: None,
    };
    assert_eq!(accept(&store, &by_the_daemon), same);
    unchanged(&tmp, &before);
    assert!(!exists(&tmp.audit(2)));
}

#[test]
fn case_12_the_same_file_from_another_clone_changes_the_source_root_alone() {
    let tmp = Tmp::new();
    let store = v2(&tmp);
    let before = tmp.tree();
    let from_alice = rec(2, Y2, 1, bob());

    let first = accept(&store, &apply(Y2, 2, alice()));

    assert_eq!(
        first,
        Acceptance {
            previous: Some(rec_v2()),
            accepted: from_alice.clone(),
            damaged: None,
        }
    );
    let after = tmp.tree();
    assert_eq!(
        changed(&before, &after),
        [tmp.name(&tmp.accepted()), tmp.name(&tmp.audit(3))]
    );
    assert_eq!(bytes_of(&tmp.accepted()), json(&from_alice));
    assert_eq!(bytes_of(&tmp.copy(2)), Y2.as_bytes());
    assert_eq!(bytes_of(&tmp.audit(3)), json(&acc_apply(2, alice(), 2, Y2)));

    let second = accept(&store, &apply(Y2, 2, alice()));

    assert_eq!(
        second,
        Acceptance {
            previous: Some(from_alice.clone()),
            accepted: from_alice,
            damaged: None,
        }
    );
    unchanged(&tmp, &after);
}

#[test]
fn case_13_the_same_file_without_a_source_root_takes_the_root_away() {
    let tmp = Tmp::new();
    let store = v1(&tmp);
    let new = NewVersion {
        source_root: None,
        ..apply(Y1, 2, bob())
    };
    let without_root = AcceptedWorkflow {
        source_root: None,
        ..rec_v1()
    };

    let acceptance = accept(&store, &new);

    assert_eq!(
        acceptance,
        Acceptance {
            previous: Some(rec_v1()),
            accepted: without_root.clone(),
            damaged: None,
        }
    );
    let bytes = bytes_of(&tmp.accepted());
    assert_eq!(bytes, json(&without_root));
    assert!(!String::from_utf8(bytes).unwrap().contains("source_root"));
    assert_eq!(bytes_of(&tmp.audit(2)), json(&acc_apply(2, bob(), 1, Y1)));
}

#[test]
fn case_14_a_record_follows_its_file_and_an_apply_leaves_the_file_of_the_record_alone() {
    const BILLING: &str = "/srv/pero/spaces/team/billing";
    let tmp = Tmp::new();
    let store = tmp.store();

    let start = accept(&store, &reload(Y1, 0, F1));

    let first = AcceptedWorkflow {
        accepted_by: Actor::Daemon,
        through: AcceptedThrough::Reload,
        source_root: Some(SRC.to_owned()),
        source_file: Some(F1.to_owned()),
        ..rec(1, Y1, 0, alice())
    };
    assert_eq!(
        start,
        Acceptance {
            previous: None,
            accepted: first.clone(),
            damaged: None,
        }
    );

    // (a) The same text from another file of another root, in Bob's name.
    let moved = NewVersion {
        accepted_by: bob(),
        source_root: Some(BILLING.to_owned()),
        ..reload(Y1, 4, F2)
    };
    let a = accept(&store, &moved);

    let second = AcceptedWorkflow {
        source_root: Some(BILLING.to_owned()),
        source_file: Some(F2.to_owned()),
        ..first.clone()
    };
    assert_eq!(
        a,
        Acceptance {
            previous: Some(first),
            accepted: second.clone(),
            damaged: None,
        }
    );
    assert_eq!(bytes_of(&tmp.accepted()), json(&second));
    assert_eq!(
        bytes_of(&tmp.audit(2)),
        json(&acc(4, bob(), 1, Y1, AcceptedThrough::Reload))
    );

    // (b) An apply of the same text: it has a root and no file.
    let b = accept(&store, &apply(Y1, 5, alice()));

    let third = rec_from(second.clone(), RA);
    assert_eq!(third.source_file.as_deref(), Some(F2));
    assert_eq!(
        b,
        Acceptance {
            previous: Some(second),
            accepted: third.clone(),
            damaged: None,
        }
    );
    assert_eq!(bytes_of(&tmp.accepted()), json(&third));
    assert_eq!(bytes_of(&tmp.audit(3)), json(&acc_apply(5, alice(), 1, Y1)));
    assert_eq!(
        names_in(&tmp.audit_dir()),
        ["0000000001.json", "0000000002.json", "0000000003.json"]
    );
}

#[test]
fn case_15_only_the_accepted_hash_counts_and_an_earlier_text_is_a_new_version() {
    let tmp = Tmp::new();
    let store = v2(&tmp);

    let acceptance = accept(&store, &apply(Y1, 2, alice()));

    assert_eq!(
        acceptance,
        Acceptance {
            previous: Some(rec_v2()),
            accepted: rec(3, Y1, 2, alice()),
            damaged: None,
        }
    );
    assert_eq!(names_in(&tmp.dir()), ["accepted.json", "audit", "v3.yaml"]);
    assert_eq!(bytes_of(&tmp.copy(3)), Y1.as_bytes());
    assert_eq!(
        names_in(&tmp.audit_dir()),
        ["0000000001.json", "0000000002.json", "0000000003.json"]
    );
}

#[test]
fn case_16_a_base_version_is_compared_with_the_accepted_version_before_anything_else() {
    let tmp = Tmp::new();
    let store = v1(&tmp);

    // (a)
    let a = accept_at(&store, &apply(Y2, 1, bob()), 1);
    let second = rec(2, Y2, 1, bob());
    assert_eq!(
        a,
        Acceptance {
            previous: Some(rec_v1()),
            accepted: second.clone(),
            damaged: None,
        }
    );

    // (b)
    let before = tmp.tree();
    let error = refusal(ready(
        store.accept_workflow(&apply(Y3, 2, alice()), Some(1)),
    ));
    assert_eq!(error.said(), conflict(1, Some(2)));
    assert_eq!(
        error.to_string(),
        "the workflow portal-export of the space team is not at the version 1: its accepted \
         version is 2"
    );
    unchanged(&tmp, &before);

    // (c)
    assert_eq!(
        refused(ready(
            store.accept_workflow(&apply(Y3, 2, alice()), Some(0))
        )),
        conflict(0, Some(2))
    );
    unchanged(&tmp, &before);

    // (d) The same file from another root is refused too.
    let from_x = apply_from(Y2, 2, alice(), "/home/x");
    assert_eq!(
        refused(ready(store.accept_workflow(&from_x, Some(1)))),
        conflict(1, Some(2))
    );
    unchanged(&tmp, &before);

    // (e)
    let e = accept_at(&store, &from_x, 2);
    let at_x = rec_from(second.clone(), "/home/x");
    assert_eq!(
        e,
        Acceptance {
            previous: Some(second),
            accepted: at_x.clone(),
            damaged: None,
        }
    );
    assert_eq!(bytes_of(&tmp.audit(3)), json(&acc_apply(2, alice(), 2, Y2)));

    // (f)
    let f = accept_at(&store, &apply(Y3, 3, alice()), 2);
    assert_eq!(
        f,
        Acceptance {
            previous: Some(at_x),
            accepted: rec(3, Y3, 3, alice()),
            damaged: None,
        }
    );
}

#[test]
fn case_17_every_base_version_conflicts_for_a_workflow_that_does_not_exist() {
    let tmp = Tmp::new();
    let store = tmp.store();

    let error = refusal(ready(
        store.accept_workflow(&apply(Y1, 0, alice()), Some(1)),
    ));
    assert_eq!(error.said(), conflict(1, None));
    assert_eq!(
        error.to_string(),
        "the workflow portal-export of the space team is not at the version 1: it does not exist"
    );
    assert_eq!(
        refused(ready(
            store.accept_workflow(&apply(Y1, 0, alice()), Some(0))
        )),
        conflict(0, None)
    );

    assert!(!exists(tmp.root()));
}

#[test]
fn case_18_every_workflow_has_its_own_record_copy_and_audit_records() {
    let tmp = Tmp::new();
    let store = tmp.store();
    let in_place = |space_name: &str, workflow_name: &str, new: NewVersion| NewVersion {
        space: space(space_name),
        workflow: workflow(workflow_name),
        ..new
    };
    let calls = [
        apply(Y1, 0, alice()),
        in_place("team", "billing", apply(Y2, 1, bob())),
        in_place("sandbox", "portal-export", apply(Y2, 1, bob())),
        in_place("sandbox", "portal-export", apply(Y2, 1, bob())),
        in_place("sandbox", "portal-export", apply(Y1, 0, alice())),
    ];

    let versions: Vec<u32> = calls
        .iter()
        .map(|new| accept(&store, new).accepted.version)
        .collect();

    assert_eq!(versions, [1, 1, 1, 1, 2]);
    let billing = tmp.dir_of("team", "billing");
    let sandbox = tmp.dir_of("sandbox", "portal-export");
    let expected = tmp
        .expect()
        .file(&tmp.accepted(), json(&rec_v1()))
        .file(&tmp.copy(1), Y1)
        .file(&tmp.audit(1), json(&acc_apply(0, alice(), 1, Y1)))
        .file(
            &format!("{billing}/accepted.json"),
            json(&AcceptedWorkflow {
                workflow: workflow("billing"),
                ..rec(1, Y2, 1, bob())
            }),
        )
        .file(&format!("{billing}/v1.yaml"), Y2)
        .file(
            &format!("{billing}/audit/0000000001.json"),
            json(&AuditRecord {
                workflow: workflow("billing"),
                ..acc_apply(1, bob(), 1, Y2)
            }),
        )
        .file(
            &format!("{sandbox}/accepted.json"),
            json(&AcceptedWorkflow {
                space: space("sandbox"),
                ..rec(2, Y1, 0, alice())
            }),
        )
        .file(&format!("{sandbox}/v2.yaml"), Y1)
        .file(
            &format!("{sandbox}/audit/0000000001.json"),
            json(&AuditRecord {
                space: space("sandbox"),
                ..acc_apply(1, bob(), 1, Y2)
            }),
        )
        .file(
            &format!("{sandbox}/audit/0000000002.json"),
            json(&AuditRecord {
                space: space("sandbox"),
                ..acc_apply(0, alice(), 2, Y1)
            }),
        )
        .tree();
    assert_eq!(tmp.tree(), expected);

    assert_eq!(names(&store, "team"), ["billing", "portal-export"]);
    assert_eq!(names(&store, "sandbox"), ["portal-export"]);
    assert!(names(&store, "other").is_empty());
}

#[test]
fn case_19_the_text_the_times_and_the_source_are_stored_as_given() {
    let tmp = Tmp::new();
    let store = v1(&tmp);
    let renamed = Y1.replace("portal-export", "other-name");
    assert_ne!(renamed, Y1);
    let calls = [
        apply("", 5, alice()),
        apply("not: [yaml", 1, alice()),
        apply("name: café\r\nsteps: []\r\n", 2, alice()),
        NewVersion {
            source_root: Some("rel".to_owned()),
            source_file: Some("x.yaml".to_owned()),
            ..apply(&renamed, 3, alice())
        },
    ];

    for (new, version) in calls.iter().zip(2_u32..) {
        let acceptance = accept(&store, new);

        let expected = AcceptedWorkflow {
            format: AcceptedWorkflow::FORMAT,
            space: sp(),
            workflow: wf(),
            version,
            hash: ContentHash::of(new.yaml.as_bytes()),
            accepted_at: new.accepted_at,
            accepted_by: alice(),
            through: AcceptedThrough::Apply,
            source_root: new.source_root.clone(),
            source_file: new.source_file.clone(),
        };
        assert_eq!(acceptance.accepted, expected, "the version {version}");
        assert_eq!(acceptance.damaged, None);
        assert_eq!(bytes_of(&tmp.copy(version)), new.yaml.as_bytes());
        assert_eq!(
            copy(&store),
            Some(AcceptedCopy {
                record: expected,
                yaml: new.yaml.clone(),
            })
        );
    }
    assert!(bytes_of(&tmp.copy(5)).starts_with(b"format: 1\nname: other-name\n"));
    assert_eq!(names_in(&tmp.dir()), ["accepted.json", "audit", "v5.yaml"]);
}

#[test]
fn case_20_the_greatest_version_has_no_next_one_and_still_follows_its_source() {
    let tmp = Tmp::new();
    let greatest = rec(4_294_967_295, Y1, 0, alice());
    by_hand(&tmp.accepted(), json(&greatest));
    by_hand(&format!("{}/v4294967295.yaml", tmp.dir()), Y1);
    let store = tmp.store();

    assert_eq!(copy(&store), Some(pair(greatest.clone(), Y1)));

    let before = tmp.tree();
    assert_eq!(
        refused(ready(store.accept_workflow(&apply(Y2, 1, bob()), None))),
        version_overflow()
    );
    unchanged(&tmp, &before);

    let moved = accept(&store, &apply_from(Y1, 1, bob(), "/home/x"));
    assert_eq!(
        moved,
        Acceptance {
            previous: Some(greatest.clone()),
            accepted: rec_from(greatest, "/home/x"),
            damaged: None,
        }
    );
    assert_eq!(
        bytes_of(&tmp.audit(1)),
        json(&acc_apply(1, bob(), 4_294_967_295, Y1))
    );
}

#[test]
fn case_20_a_tombstone_of_the_greatest_version_leaves_no_next_one() {
    let tmp = Tmp::new();
    by_hand(&tmp.removed(), json(&rec(4_294_967_295, Y1, 0, alice())));
    let store = tmp.store();
    let before = tmp.tree();

    assert_eq!(
        refused(ready(store.accept_workflow(&apply(Y1, 1, bob()), None))),
        version_overflow()
    );
    unchanged(&tmp, &before);
}

#[test]
fn case_21_a_full_audit_trail_refuses_the_first_accept_before_anything_is_written() {
    let tmp = Tmp::new();
    by_hand(&format!("{}/4294967295.json", tmp.audit_dir()), b"");
    assert_eq!(
        tmp.audit(4_294_967_295),
        format!("{}/4294967295.json", tmp.audit_dir())
    );
    let store = tmp.store();
    let before = tmp.tree();

    assert_eq!(
        refused(ready(store.accept_workflow(&apply(Y1, 0, alice()), None))),
        audit_full()
    );

    unchanged(&tmp, &before);
    assert!(!exists(&tmp.accepted()));
    assert!(!exists(&tmp.copy(1)));
}

#[test]
fn case_21_a_full_audit_trail_refuses_every_change_that_needs_a_record() {
    let tmp = Tmp::new();
    let store = v1(&tmp);
    by_hand(&tmp.audit(4_294_967_295), b"");
    let before = tmp.tree();

    assert_eq!(
        refused(ready(store.accept_workflow(&apply(Y2, 1, bob()), None))),
        audit_full()
    );
    unchanged(&tmp, &before);

    assert_eq!(
        refused(ready(
            store.accept_workflow(&apply_from(Y1, 1, bob(), "/home/x"), None)
        )),
        audit_full()
    );
    unchanged(&tmp, &before);

    assert_eq!(
        accept(&store, &apply(Y1, 1, bob())),
        Acceptance {
            previous: Some(rec_v1()),
            accepted: rec_v1(),
            damaged: None,
        }
    );
    unchanged(&tmp, &before);

    assert_eq!(
        refused(ready(store.remove_workflow(&sp(), &wf(), t(2), &bob()))),
        audit_full()
    );
    unchanged(&tmp, &before);
}

#[test]
fn case_22_a_record_that_cannot_be_used_refuses_a_base_version_and_what_is_not_damaged_refuses_every_change()
 {
    let tmp = Tmp::new();
    let store = v1(&tmp);

    for (name, bytes, wrong) in seven_record_contents() {
        fs::write(tmp.accepted(), &bytes).unwrap();
        let before = tmp.tree();
        let expected = wrong.at(&tmp.accepted());

        assert_eq!(
            refused(ready(store.accept_workflow(&apply(Y2, 1, bob()), Some(1)))),
            expected,
            "{name}, with the base version"
        );
        unchanged(&tmp, &before);

        if wrong == Wrong::Invalid {
            // The cases 68 and 71 say what the calls without a base version do here.
            continue;
        }
        assert_eq!(
            refused(ready(store.accept_workflow(&apply(Y2, 1, bob()), None))),
            expected,
            "{name}, without a base version"
        );
        unchanged(&tmp, &before);
        assert_eq!(
            refused(ready(store.remove_workflow(&sp(), &wf(), t(1), &bob()))),
            expected,
            "{name}, the removal"
        );
        unchanged(&tmp, &before);
    }
}

/// `V1`, and then the removal of case 23: the tombstone holds the record of the version 1,
/// and the trail has two records.
fn removed_at_version_1(tmp: &Tmp) -> FileStore {
    let store = v1(tmp);
    assert_eq!(remove(&store, 1, &bob()), Removal::Removed(rec_v1()));
    assert_eq!(bytes_of(&tmp.removed()), json(&rec_v1()));
    store
}

#[test]
fn case_23_a_tombstone_of_a_newer_format_or_of_another_place_refuses_the_accept() {
    let tmp = Tmp::new();
    let store = removed_at_version_1(&tmp);
    let of_billing = AcceptedWorkflow {
        workflow: workflow("billing"),
        ..rec_v1()
    };
    let contents = [
        (
            json_with_format_2(&rec_v1()),
            unsupported(&tmp.removed(), RECORD_KIND),
        ),
        (json(&of_billing), misplaced(&tmp.removed(), RECORD_KIND)),
    ];

    for (bytes, expected) in contents {
        fs::write(tmp.removed(), &bytes).unwrap();
        let before = tmp.tree();

        assert_eq!(
            refused(ready(store.accept_workflow(&apply(Y1, 2, alice()), None))),
            expected
        );
        unchanged(&tmp, &before);

        // With a base version the tombstone is not read: the workflow does not exist.
        assert_eq!(
            refused(ready(
                store.accept_workflow(&apply(Y1, 2, alice()), Some(1))
            )),
            conflict(1, None)
        );
        unchanged(&tmp, &before);
    }
}

#[test]
fn case_23_an_accept_counts_past_a_damaged_tombstone_and_says_so() {
    let tmp = Tmp::new();
    let store = removed_at_version_1(&tmp);
    let cut = bytes_of(&tmp.removed())[..20].to_vec();
    fs::write(tmp.removed(), &cut).unwrap();
    let before = tmp.tree();

    assert_eq!(
        refused(ready(
            store.accept_workflow(&apply(Y1, 2, alice()), Some(1))
        )),
        conflict(1, None)
    );
    unchanged(&tmp, &before);

    let acceptance = ready(store.accept_workflow(&apply(Y1, 2, alice()), None)).unwrap();

    let second = rec(2, Y1, 2, alice());
    assert_eq!(
        acceptance,
        Acceptance {
            previous: None,
            accepted: second.clone(),
            damaged: Some(tmp.removed()),
        }
    );
    assert_eq!(bytes_of(&tmp.audit(3)), json(&acc_apply(2, alice(), 2, Y1)));
    assert_eq!(bytes_of(&tmp.removed()), cut);

    assert_eq!(remove(&store, 3, &bob()), Removal::Removed(second.clone()));
    assert_eq!(bytes_of(&tmp.removed()), json(&second));
    assert_eq!(bytes_of(&tmp.audit(4)), json(&del(3, bob(), 2)));
}

#[test]
fn case_23_without_a_tombstone_the_count_starts_again() {
    let tmp = Tmp::new();
    let store = removed_at_version_1(&tmp);
    fs::remove_file(tmp.removed()).unwrap();

    let acceptance = accept(&store, &apply(Y1, 2, alice()));

    assert_eq!(
        acceptance,
        Acceptance {
            previous: None,
            accepted: rec(1, Y1, 2, alice()),
            damaged: None,
        }
    );
    assert_eq!(bytes_of(&tmp.audit(3)), json(&acc_apply(2, alice(), 1, Y1)));
}

#[test]
fn case_23_dm6_a_tombstone_that_the_system_refuses_to_read_refuses_the_accept() {
    let tmp = Tmp::new();
    let store = removed_at_version_1(&tmp);
    fs::remove_file(tmp.removed()).unwrap();
    fs::create_dir(tmp.removed()).unwrap();
    let before = tmp.tree();

    assert_eq!(
        refused(ready(store.accept_workflow(&apply(Y1, 2, alice()), None))),
        storage("Read", &tmp.removed())
    );
    unchanged(&tmp, &before);

    assert_eq!(
        refused(ready(
            store.accept_workflow(&apply(Y1, 2, alice()), Some(1))
        )),
        conflict(1, None)
    );
    unchanged(&tmp, &before);
}

#[test]
fn case_24_a_tombstone_is_not_read_while_the_workflow_exists() {
    let tmp = Tmp::new();
    let store = v1(&tmp);
    let no_document = b"twenty bytes, no doc";
    assert_eq!(no_document.len(), 20);
    fs::write(tmp.removed(), no_document).unwrap();

    let second = accept(&store, &apply(Y2, 1, bob()));

    assert_eq!(
        second,
        Acceptance {
            previous: Some(rec_v1()),
            accepted: rec(2, Y2, 1, bob()),
            damaged: None,
        }
    );
    assert_eq!(bytes_of(&tmp.removed()), no_document);

    let of_version_9 = json(&rec(9, Y3, 0, alice()));
    fs::write(tmp.removed(), &of_version_9).unwrap();

    let third = accept(&store, &apply(Y3, 2, alice()));

    assert_eq!(
        third,
        Acceptance {
            previous: Some(rec(2, Y2, 1, bob())),
            accepted: rec(3, Y3, 2, alice()),
            damaged: None,
        }
    );
    assert_eq!(bytes_of(&tmp.removed()), of_version_9);
}

#[test]
fn case_25_accepting_the_same_text_writes_a_missing_or_a_cut_copy_anew() {
    let tmp = Tmp::new();
    let store = v1(&tmp);
    let tree_of_v1 = tmp.tree();
    let repaired = |store: &FileStore| {
        assert_eq!(
            accept(store, &apply(Y1, 3, bob())),
            Acceptance {
                previous: Some(rec_v1()),
                accepted: rec_v1(),
                damaged: None,
            }
        );
        assert_eq!(copy(store), Some(pair(rec_v1(), Y1)));
        unchanged(&tmp, &tree_of_v1);
        assert!(!exists(&tmp.audit(2)));
    };

    // The copy is missing.
    fs::remove_file(tmp.copy(1)).unwrap();
    assert_eq!(
        refused(ready(store.accepted_workflow(&sp(), &wf()))),
        Said::CopyMissing { path: tmp.copy(1) }
    );
    repaired(&store);

    // The copy is cut short.
    let cut = &Y1.as_bytes()[..40];
    fs::write(tmp.copy(1), cut).unwrap();
    assert_eq!(
        refused(ready(store.accepted_workflow(&sp(), &wf()))),
        Said::CopyHash {
            path: tmp.copy(1),
            expected: ContentHash::of(Y1.as_bytes()),
            found: ContentHash::of(cut),
        }
    );
    repaired(&store);
}

#[test]
fn case_25_a_folder_in_place_of_the_copy_fails_the_read_and_the_accept() {
    let tmp = Tmp::new();
    let store = v1(&tmp);
    fs::remove_file(tmp.copy(1)).unwrap();
    fs::create_dir(tmp.copy(1)).unwrap();
    let before = tmp.tree();
    let expected = storage("Read", &tmp.copy(1));

    assert_eq!(
        refused(ready(store.accepted_workflow(&sp(), &wf()))),
        expected
    );
    assert_eq!(
        refused(ready(store.accept_workflow(&apply(Y1, 3, bob()), None))),
        expected
    );
    unchanged(&tmp, &before);
    assert_eq!(
        refused(ready(store.accepted_workflow(&sp(), &wf()))),
        expected
    );
}

/// The calls of case 26 but the last, over a tree in which a plain file is above `DIR` or
/// at `DIR`.
fn calls_of_case_26(tmp: &Tmp, store: &FileStore) {
    let before = tmp.tree();
    let no_record = storage("Read", &tmp.accepted());

    assert_eq!(
        refused(ready(store.accept_workflow(&apply(Y1, 0, alice()), None))),
        no_record
    );
    assert_eq!(
        refused(ready(store.remove_workflow(&sp(), &wf(), t(1), &bob()))),
        no_record
    );
    assert_eq!(
        refused(ready(store.accepted_record(&sp(), &wf()))),
        no_record
    );
    assert_eq!(
        refused(ready(store.accepted_workflow(&sp(), &wf()))),
        no_record
    );
    assert_eq!(
        refused(ready(store.paused_state(&sp(), &wf()))),
        storage("Read", &tmp.paused())
    );
    assert_eq!(
        refused(ready(store.write_paused_state(&paused(true, 0, alice())))),
        storage("Inspect", &tmp.accepted())
    );
    assert_eq!(
        refused(ready(store.audit_trail(&sp(), &wf()))),
        storage("ListFolder", &tmp.audit_dir())
    );

    unchanged(tmp, &before);
}

#[test]
fn case_26_a_plain_file_in_place_of_the_folder_workflows_fails_every_call() {
    let tmp = Tmp::new();
    by_hand(&format!("{}/workflows", tmp.root()), b"not a folder");
    let store = tmp.store();
    let before = tmp.tree();

    calls_of_case_26(&tmp, &store);

    assert_eq!(
        refused(ready(store.workflow_names(&sp()))),
        storage("ListFolder", &format!("{}/workflows/team", tmp.root()))
    );
    unchanged(&tmp, &before);
}

#[test]
fn case_26_a_plain_file_in_place_of_the_folder_of_the_workflow_fails_every_call_for_it() {
    let tmp = Tmp::new();
    by_hand(&tmp.dir(), b"not a folder");
    let store = tmp.store();
    let before = tmp.tree();

    calls_of_case_26(&tmp, &store);

    assert!(names(&store, "team").is_empty());
    unchanged(&tmp, &before);
}

#[test]
fn case_27a_a_folder_in_place_of_the_new_copy_fails_the_accept_before_its_audit_record() {
    let tmp = Tmp::new();
    let store = v1(&tmp);
    fs::create_dir(tmp.copy(2)).unwrap();
    let before = tmp.tree();

    assert_eq!(
        refused(ready(store.accept_workflow(&apply(Y2, 1, bob()), None))),
        storage("Write", &tmp.copy(2))
    );

    unchanged(&tmp, &before);
    assert!(!exists(&tmp.audit(2)));
    assert_eq!(copy(&store), Some(pair(rec_v1(), Y1)));
}

#[test]
fn case_27b_a_plain_file_in_place_of_the_audit_folder_fails_every_change_before_it_writes() {
    let tmp = Tmp::new();
    let store = v1(&tmp);
    fs::rename(tmp.audit_dir(), tmp.beside("moved")).unwrap();
    fs::write(tmp.audit_dir(), b"not a folder").unwrap();
    let before = tmp.tree();
    let expected = storage("ListFolder", &tmp.audit_dir());

    assert_eq!(
        refused(ready(store.accept_workflow(&apply(Y2, 1, bob()), None))),
        expected
    );
    unchanged(&tmp, &before);
    assert_eq!(
        refused(ready(
            store.accept_workflow(&apply_from(Y1, 1, bob(), "/home/x"), None)
        )),
        expected
    );
    unchanged(&tmp, &before);
    assert_eq!(
        refused(ready(store.remove_workflow(&sp(), &wf(), t(2), &bob()))),
        expected
    );
    unchanged(&tmp, &before);

    assert!(!exists(&tmp.copy(2)));
    assert!(!exists(&tmp.removed()));
    assert_eq!(record(&store), Some(rec_v1()));
}

#[test]
fn case_27c_a_folder_in_place_of_the_tombstone_fails_the_removal() {
    let tmp = Tmp::new();
    let store = v1(&tmp);
    fs::create_dir(tmp.removed()).unwrap();
    let before = tmp.tree();

    assert_eq!(
        refused(ready(store.remove_workflow(&sp(), &wf(), t(1), &bob()))),
        storage("Write", &tmp.removed())
    );

    unchanged(&tmp, &before);
    assert_eq!(record(&store), Some(rec_v1()));
}

#[test]
fn case_27d_a_folder_with_the_name_of_an_audit_record_counts_for_the_next_number() {
    let tmp = Tmp::new();
    let store = v1(&tmp);
    fs::create_dir(tmp.audit(2)).unwrap();

    let acceptance = accept(&store, &apply(Y2, 1, bob()));

    assert_eq!(
        acceptance,
        Acceptance {
            previous: Some(rec_v1()),
            accepted: rec(2, Y2, 1, bob()),
            damaged: None,
        }
    );
    assert!(is_file(&tmp.audit(3)));
    assert_eq!(bytes_of(&tmp.audit(3)), json(&acc_apply(1, bob(), 2, Y2)));
    assert_eq!(
        names_in(&tmp.audit_dir()),
        ["0000000001.json", "0000000002.json", "0000000003.json"]
    );

    let trail = ready(store.audit_trail(&sp(), &wf())).unwrap();
    assert_eq!(
        trail.records,
        [acc_apply(0, alice(), 1, Y1), acc_apply(1, bob(), 2, Y2)]
    );
    let damaged: Vec<Said> = trail.damaged.iter().map(Refusal::said).collect();
    assert_eq!(damaged, [storage("Read", &tmp.audit(2))]);
}

#[test]
fn case_28_a_cleanup_removes_regular_files_with_a_copy_name_and_nothing_else() {
    const OTHERS: [&str; 7] = [
        "v01.yaml",
        "v0.yaml",
        "V3.yaml",
        "v3.yml",
        "v4294967296.yaml",
        "notes.txt",
        ".v5.yaml.tmp",
    ];
    let tmp = Tmp::new();
    let store = v1(&tmp);
    let dir = tmp.dir();
    fs::write(format!("{dir}/v7.yaml"), b"an older copy").unwrap();
    for name in OTHERS {
        fs::write(format!("{dir}/{name}"), name).unwrap();
    }
    folder_by_hand(&format!("{dir}/v9.yaml"));
    // The eight entries that no cleanup may touch, added to a tree.
    fn with_the_eight<'a>(mut expected: Expected<'a>, dir: &str) -> Expected<'a> {
        for name in OTHERS {
            expected = expected.file(&format!("{dir}/{name}"), name);
        }
        expected.folder(&format!("{dir}/v9.yaml"))
    }

    let second = rec(2, Y2, 1, bob());
    assert_eq!(accept(&store, &apply(Y2, 1, bob())).accepted, second);

    let after_the_accept = with_the_eight(
        tmp.expect()
            .file(&tmp.accepted(), json(&second))
            .file(&tmp.copy(2), Y2)
            .file(&tmp.audit(1), json(&acc_apply(0, alice(), 1, Y1)))
            .file(&tmp.audit(2), json(&acc_apply(1, bob(), 2, Y2))),
        &dir,
    )
    .tree();
    assert_eq!(tmp.tree(), after_the_accept);

    assert_eq!(remove(&store, 2, &bob()), Removal::Removed(second.clone()));

    let after_the_removal = with_the_eight(
        tmp.expect()
            .file(&tmp.removed(), json(&second))
            .file(&tmp.audit(1), json(&acc_apply(0, alice(), 1, Y1)))
            .file(&tmp.audit(2), json(&acc_apply(1, bob(), 2, Y2)))
            .file(&tmp.audit(3), json(&del(2, bob(), 2))),
        &dir,
    )
    .tree();
    assert_eq!(tmp.tree(), after_the_removal);
}
