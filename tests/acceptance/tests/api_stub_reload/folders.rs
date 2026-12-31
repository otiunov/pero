//! Cases 66 to 71: folders that are not stated or cannot be read, files of every kind, and
//! the fourteen other commands (specification, RL4, RL5, RL6, RL9, RL10, RL14, RL16, SC3, SC4,
//! FO3 and FO7).
//!
//! Case 66 rests on the one statement tagged *default* (RL4), in its form only: the path and
//! the message of the entry of an unstated folder are the model's and are compared with no
//! text. Two answers of the stub are compared with each other in case 66 (the `rejected`
//! entries of two reloads between which nothing changed: 016, B41) and in case 71 (a command
//! other than the reload, on a stub and on the stub of the same seed with a folder: FO7).

use pero_api::stub::FolderSeed;
use pero_contracts::api::CheckLayer;

use crate::expect::{
    Expected, Want, accepted, assert_files, assert_unstated, assert_words, file_findings, fu_at,
    gone, l1, new, rejected, removed,
};
use crate::seeds::{
    Lacks, Records, access, access_folders, access_without_folders, plain, row_seed, s1, s2,
};
use crate::support::{
    ALICE, Answer, BOB, CAROL, P, S, assert_is, assert_no_files, check_body, files_of, fu,
    named_body, path, rec, report_of, show, space, space_body, start, step, t0, t2, workflow,
};
use crate::values::{E1, N3, NP, R2, w, w_name};

#[test]
fn case_66_a_folder_managed_space_without_a_stated_folder_is_a_space_that_cannot_be_read() {
    // The seed is accepted although the record of `team` has no `source_file`: no folder is
    // stated (SC4).
    let s = start(plain());
    let before = s.snapshot();

    let what = "reload(alice, team)";
    let first = files_of(what, &s.reload(ALICE, Some("team")));
    assert_eq!(first.len(), 1, "{what}: {first:?}");
    assert_unstated(what, &first[0], "team");
    s.assert_state(what, &before);

    // The space is listed by every reload.
    s.at(t2());
    let what = "reload(alice, team) at T2";
    let again = files_of(what, &s.reload(ALICE, Some("team")));
    assert!(
        again == first,
        "{what}: the entries of the first answer again:\n  the answer has {again:?}\n  the first had  {first:?}"
    );

    let what = "reload(alice)";
    let again = files_of(what, &s.reload(ALICE, None));
    assert!(
        again == first,
        "{what}: the entries of the first answer:\n  the answer has {again:?}\n  the first had  {first:?}"
    );

    // The administrator: `archive`, then `team`, and none for `sandbox`.
    let what = "reload(carol)";
    let both = files_of(what, &s.reload(CAROL, None));
    assert_eq!(both.len(), 2, "{what}: {both:?}");
    assert_unstated(what, &both[0], "archive");
    assert_unstated(what, &both[1], "team");
    s.assert_state(what, &before);
}

#[test]
fn case_67_a_folder_that_cannot_be_read_is_one_entry_and_nothing_of_it_is_looked_at() {
    // `M3`: three messages, in an order that is not the order of their texts.
    let m3 = [
        "zeta: the folder of the space is not there".to_owned(),
        "alpha: its sources cannot be found".to_owned(),
        "mid: nothing of it was read".to_owned(),
    ];
    let other = path("P/pero/other.yaml");
    let readable = FolderSeed::new(S)
        .file(path("P/pero/nightly.yaml"), N3)
        .file(path("Q/pero/report.yaml"), R2)
        .unreadable(other.clone(), fu(&other));
    let s = start(row_seed(
        Lacks::Nothing,
        &s2(),
        readable.clone().cannot_be_read(m3.clone()),
    ));
    let before = s.snapshot();

    // One entry and no other, with the three findings in the seeded order. Nothing of the
    // value was read, although both of its files would be accepted as new versions and its
    // unreadable path would have an entry.
    let what = "reload(bob, team) of a folder that cannot be read";
    assert_files(
        what,
        &s.reload(BOB, Some("team")),
        &[rejected("S", None, None, Want::Whole(file_findings(&m3)))],
    );
    s.assert_state(what, &before);

    // The same value without the call of `cannot_be_read`.
    s.set_folder("team", readable);
    let what = "reload(bob, team) of the same folder, readable";
    assert_files(
        what,
        &s.reload(BOB, Some("team")),
        &[
            accepted("Q/pero/report.yaml", "report", 6),
            accepted("P/pero/nightly.yaml", "nightly", 3),
            rejected("P/pero/other.yaml", None, None, fu_at("P/pero/other.yaml")),
        ],
    );
    assert_words(
        what,
        &s,
        &before,
        "team",
        &[
            new("report", 6, R2, "Q/pero/report.yaml"),
            new("nightly", 3, N3, "P/pero/nightly.yaml"),
        ],
    );
}

#[test]
fn case_68_a_file_of_any_bytes_is_accepted_by_the_seed_and_rejected_by_layer_1() {
    // Bytes that are not UTF-8, no bytes, and one byte more than a workflow file may have.
    let not_utf8: [u8; 3] = [0xff, 0xfe, 0x00];
    let big = vec![b'a'; pero_workflow::MAX_WORKFLOW_BYTES + 1];
    let folder = FolderSeed::new(S)
        .file(path("P/pero/nightly.yaml"), not_utf8)
        .file(path("P/pero/empty.yaml"), Vec::<u8>::new())
        .file(path("P/pero/big.yaml"), big.clone());
    let s = start(row_seed(Lacks::Nothing, &s1(), folder));
    let before = s.snapshot();

    // The file of the record is a rejected path, so `nightly` stays, and its entry has the
    // workflow and the version of that record.
    let what = "reload(bob, team)";
    assert_files(
        what,
        &s.reload(BOB, Some("team")),
        &[
            rejected("P/pero/big.yaml", None, None, l1(&big)),
            rejected("P/pero/empty.yaml", None, None, l1(&[])),
            rejected(
                "P/pero/nightly.yaml",
                Some("nightly"),
                Some(2),
                l1(&not_utf8),
            ),
        ],
    );
    s.assert_state(what, &before);
}

#[test]
fn case_69_the_entry_of_a_file_stands_before_25_removed_entries_in_the_order_of_their_workflows() {
    // 25 records with one `source_file`, which the check of a seed accepts (SC3).
    let records: Records = (1..=25)
        .map(|n| {
            let text = w(n);
            (
                rec(
                    "team",
                    &w_name(n),
                    n,
                    &text,
                    t0(),
                    "alice",
                    "P/pero/all.yaml",
                ),
                text,
            )
        })
        .collect();
    let folder = FolderSeed::new(S).file(path("P/pero/all.yaml"), E1);
    let s = start(row_seed(Lacks::Nothing, &records, folder));
    let before = s.snapshot();

    let mut expected: Vec<Expected> = vec![accepted("P/pero/all.yaml", "report-eu", 1)];
    expected.extend((1..=25).map(|n| removed("P/pero/all.yaml", &w_name(n), n)));
    assert_eq!(expected.len(), 26);
    let what = "reload(bob, team)";
    assert_files(what, &s.reload(BOB, Some("team")), &expected);

    let mut words = vec![new("report-eu", 1, E1, "P/pero/all.yaml")];
    words.extend((1..=25).map(|n| gone(&w_name(n))));
    assert_words(what, &s, &before, "team", &words);

    s.at(t2());
    assert_no_files("reload(carol, team) at T2", &s.reload(CAROL, Some("team")));
}

#[test]
fn case_70_a_reload_runs_two_layers_and_looks_at_no_probe() {
    let (team, nightly) = (space("team"), workflow("nightly"));
    let folder = FolderSeed::new(S).file(path("P/pero/nightly.yaml"), NP);
    let s = start(row_seed(Lacks::Nothing, &s1(), folder).probe_exit(
        &team,
        &nightly,
        &step("load"),
        3,
    ));
    let before = s.snapshot();

    // The probe of the step fails in this seed.
    let what = "check(bob, team, NP, P)";
    let answer = s.check(BOB, "team", NP, P);
    let report = report_of(what, &answer);
    assert_eq!(
        report.layers,
        [CheckLayer::File, CheckLayer::Environment, CheckLayer::Probe],
        "{what}: {}",
        show(&answer)
    );
    assert!(!report.findings.is_empty(), "{what}: {}", show(&answer));
    for finding in &report.findings {
        assert_eq!(finding.layer, CheckLayer::Probe, "{what}: {finding:?}");
    }

    let what = "reload(bob, team)";
    assert_files(
        what,
        &s.reload(BOB, Some("team")),
        &[accepted("P/pero/nightly.yaml", "nightly", 3)],
    );
    assert_words(
        what,
        &s,
        &before,
        "team",
        &[new("nightly", 3, NP, "P/pero/nightly.yaml")],
    );
}

#[test]
fn case_71_a_folder_changes_no_answer_of_the_fourteen_other_commands() {
    let with = start(access());
    let without = start(access_without_folders());

    let team = space_body("team");
    let nightly = named_body("team", "nightly");
    let check = check_body("team", N3, P);
    // The pause is the last call: it changes both stubs alike.
    let calls: [(u32, &str, &str); 10] = [
        (CAROL, "workflow_list", "{}"),
        (BOB, "workflow_list", "{}"),
        (ALICE, "workflow_show", &nightly),
        (CAROL, "daemon_status", "{}"),
        (ALICE, "space_vars", &team),
        (ALICE, "secret_names", &team),
        (ALICE, "workflow_schema", "{}"),
        (BOB, "workflow_check", &check),
        (CAROL, "run_list", "{}"),
        (ALICE, "workflow_pause", &nightly),
    ];
    for (uid, name, body) in calls {
        let what = format!("{name} with the body {body} by the user id {uid}");
        let of_with: Answer = with.call(uid, name, body);
        let of_without: Answer = without.call(uid, name, body);
        assert_eq!(of_with.0, 200, "{what}: {}", show(&of_with));
        assert_is(
            &format!("{what}, with the folders against without"),
            &of_with,
            &of_without,
        );
    }

    with.assert_state(
        "the stub with the folders, against the other with the two calls of folder applied",
        &access_folders(without.snapshot()),
    );
}
