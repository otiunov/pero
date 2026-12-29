//! Cases 41 to 44: reading the record, the accepted copy and the names of a space
//! (specification, RD1 to RD5, with GN5 and LY4).

use std::fs;

use pero_contracts::ContentHash;
use pero_contracts::state::AcceptedWorkflow;
use pero_state::{NewVersion, ReadWorkflowError, Removal, WorkflowStore};

use crate::support::{
    RECORD_KIND, Refusal, Said, Tmp, Wrong, Y1, Y2, alice, apply, bob, by_hand, chain,
    folder_by_hand, h, invalid, json, names, ready, rec_v1, rec_v2, record, refusal, refused,
    seven_record_contents, sp, storage, t, unchanged, v1, v2, wf, workflow,
};

/// `V2` with its copy changed by hand: the record is still read, and the read of the pair
/// fails with the error that is returned. Neither read changes anything.
fn read_of_v2_after(by_hand: impl FnOnce(&Tmp)) -> (Tmp, ReadWorkflowError) {
    let tmp = Tmp::new();
    let store = v2(&tmp);
    by_hand(&tmp);
    let before = tmp.tree();

    assert_eq!(record(&store), Some(rec_v2()));
    let error = refusal(ready(store.accepted_workflow(&sp(), &wf())));

    unchanged(&tmp, &before);
    (tmp, error)
}

#[test]
fn case_41_the_copy_is_checked_against_the_record_at_every_read() {
    // (a) The copy is missing.
    let (tmp, error) = read_of_v2_after(|tmp| fs::remove_file(tmp.copy(2)).unwrap());
    assert_eq!(error.said(), Said::CopyMissing { path: tmp.copy(2) });

    // (b) The copy holds another text.
    let (tmp, error) = read_of_v2_after(|tmp| fs::write(tmp.copy(2), Y1).unwrap());
    assert_eq!(
        error.said(),
        Said::CopyHash {
            path: tmp.copy(2),
            expected: h(Y2),
            found: h(Y1),
        }
    );
    assert_eq!(
        error.to_string(),
        format!(
            "the accepted copy {} has the hash \
             sha256:da90fcaaed29471dfd5d5bbe564e2d483e7026077977e04ed52b5e37d36d692a, and its \
             record names \
             sha256:1935bcb032ea21e9261e7ecb33d0f63041279a58b09f1db49971f264b5454d39",
            tmp.copy(2)
        )
    );

    // (c) The copy is empty.
    let (tmp, error) = read_of_v2_after(|tmp| fs::write(tmp.copy(2), b"").unwrap());
    assert_eq!(
        error.said(),
        Said::CopyHash {
            path: tmp.copy(2),
            expected: h(Y2),
            found: ContentHash::of(b""),
        }
    );

    // (d) A folder is in its place.
    let (tmp, error) = read_of_v2_after(|tmp| {
        fs::remove_file(tmp.copy(2)).unwrap();
        fs::create_dir(tmp.copy(2)).unwrap();
    });
    assert_eq!(error.said(), storage("Read", &tmp.copy(2)));

    // (e) The text is there under the name of another version.
    let (tmp, error) = read_of_v2_after(|tmp| {
        fs::remove_file(tmp.copy(2)).unwrap();
        fs::write(tmp.copy(1), Y2).unwrap();
    });
    assert_eq!(error.said(), Said::CopyMissing { path: tmp.copy(2) });
}

/// `B` of case 42: four bytes that are not UTF-8 text.
const B: [u8; 4] = [0xff, 0xfe, 0x00, 0x41];

#[test]
fn case_42_a_copy_with_the_hash_of_its_record_that_is_not_text_is_refused() {
    let tmp = Tmp::new();
    let of_b = AcceptedWorkflow {
        hash: ContentHash::of(&B),
        ..rec_v1()
    };
    by_hand(&tmp.accepted(), json(&of_b));
    by_hand(&tmp.copy(1), B);
    let store = tmp.store();

    assert_eq!(record(&store), Some(of_b));
    assert_eq!(
        refused(ready(store.accepted_workflow(&sp(), &wf()))),
        Said::CopyNotText { path: tmp.copy(1) }
    );
}

#[test]
fn case_42_the_hash_of_a_copy_is_checked_before_its_text() {
    let tmp = Tmp::new();
    let of_b = AcceptedWorkflow {
        hash: ContentHash::of(&B),
        ..rec_v1()
    };
    by_hand(&tmp.accepted(), json(&of_b));
    by_hand(&tmp.copy(1), &B[..3]);
    let store = tmp.store();

    assert_eq!(record(&store), Some(of_b));
    assert_eq!(
        refused(ready(store.accepted_workflow(&sp(), &wf()))),
        Said::CopyHash {
            path: tmp.copy(1),
            expected: ContentHash::of(&B),
            found: ContentHash::of(&B[..3]),
        }
    );
}

#[test]
fn case_43_a_record_that_cannot_be_used_is_an_error_of_both_reads_and_its_workflow_is_listed() {
    let tmp = Tmp::new();
    let store = v1(&tmp);
    let path = tmp.accepted();

    for (name, bytes, wrong) in seven_record_contents() {
        fs::write(&path, &bytes).unwrap();
        let before = tmp.tree();
        let expected = wrong.at(&path);

        let of_the_record = refusal(ready(store.accepted_record(&sp(), &wf())));
        let of_the_pair = refusal(ready(store.accepted_workflow(&sp(), &wf())));

        assert_eq!(of_the_record.said(), expected, "{name}");
        assert_eq!(of_the_pair.said(), expected, "{name}");
        for error in [&of_the_record, &of_the_pair] {
            let messages = chain(error);
            match wrong {
                Wrong::Invalid => assert_eq!(
                    messages[..2],
                    [
                        format!("the file {path} cannot be used"),
                        "the accepted workflow is not valid".to_owned(),
                    ],
                    "{name}"
                ),
                Wrong::Unsupported => assert_eq!(
                    messages[..2],
                    [
                        format!("the file {path} cannot be used"),
                        "the accepted workflow has a format that this version of Pero does not \
                         read"
                            .to_owned(),
                    ],
                    "{name}"
                ),
                Wrong::Misplaced => assert_eq!(
                    messages,
                    [format!(
                        "the accepted workflow in the file {path} belongs to another place"
                    )],
                    "{name}"
                ),
            }
        }
        assert_eq!(names(&store, "team"), ["portal-export"], "{name}");
        unchanged(&tmp, &before);
    }

    // A folder in place of the record.
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    assert_eq!(
        refused(ready(store.accepted_record(&sp(), &wf()))),
        storage("Read", &path)
    );
    assert_eq!(
        refused(ready(store.accepted_workflow(&sp(), &wf()))),
        storage("Read", &path)
    );
    assert_eq!(names(&store, "team"), ["portal-export"]);
}

#[test]
fn case_44_the_names_of_a_space_are_its_folders_with_something_at_accepted_json() {
    let tmp = Tmp::new();
    let store = tmp.store();
    for name in ["billing", "portal-export", "a", "zeta-9"] {
        let new = NewVersion {
            workflow: workflow(name),
            ..apply(Y1, 0, alice())
        };
        ready(store.accept_workflow(&new, None)).unwrap();
    }
    assert!(matches!(
        ready(store.remove_workflow(&sp(), &workflow("a"), t(1), &bob())).unwrap(),
        Removal::Removed(_)
    ));
    let team = format!("{}/workflows/team", tmp.root());
    folder_by_hand(&format!("{team}/ghost"));
    by_hand(&format!("{team}/half/v1.yaml"), Y1);
    by_hand(&format!("{team}/plain"), b"a plain file");
    by_hand(&format!("{team}/.billing.tmp"), b"a temporary file");
    by_hand(&format!("{team}/Bad.Name/accepted.json"), json(&rec_v1()));
    by_hand(&format!("{team}/damaged/accepted.json"), b"");
    folder_by_hand(&format!("{team}/dir-record/accepted.json"));
    let before = tmp.tree();

    assert_eq!(
        names(&store, "team"),
        [
            "billing",
            "damaged",
            "dir-record",
            "portal-export",
            "zeta-9"
        ]
    );

    assert_eq!(
        refused(ready(store.accepted_record(&sp(), &workflow("damaged")))),
        invalid(&format!("{team}/damaged/accepted.json"), RECORD_KIND)
    );
    assert_eq!(
        refused(ready(store.accepted_record(&sp(), &workflow("dir-record")))),
        storage("Read", &format!("{team}/dir-record/accepted.json"))
    );
    assert_eq!(
        ready(store.accepted_record(&sp(), &workflow("billing"))).unwrap(),
        Some(AcceptedWorkflow {
            workflow: workflow("billing"),
            ..rec_v1()
        })
    );
    assert_eq!(
        ready(store.accepted_record(&sp(), &workflow("ghost"))).unwrap(),
        None
    );
    assert_eq!(
        ready(store.accepted_record(&sp(), &workflow("a"))).unwrap(),
        None
    );

    unchanged(&tmp, &before);
}
