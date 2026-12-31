//! Cases 72 to 74: the folder as a value, in a seed and in a stub (specification, 5.2, FO1 to
//! FO5, SF1 to SF3 and RL15; 154, V2 to V4 and S2 to S5).
//!
//! In these cases `a` is `P/pero/nightly.yaml`, `b` is `Q/pero/nightly.yaml`, `m` is the
//! message `cannot read it` and `m2` is `it is not there`. Case 73 compares a stub with the
//! stub made from its snapshot, which is one of the rules under which two answers of the stub
//! are compared with each other (F2; 154, V4).

use std::fmt::Debug;
use std::sync::Arc;

use pero_api::stub::{FolderSeed, Seed, SeedError, Stub};

use crate::expect::{accepted, assert_files, assert_unstated, assert_words, l1, new, rejected};
use crate::seeds::{Lacks, bare, good, good_folder, row_seed, s1, team_on, with_records};
use crate::support::{
    BOB, CAROL, P, S, Started, assert_is, assert_no_files, chain, files_of, path, space, start, t2,
};
use crate::values::{N2, N3, X};

const M: &str = "cannot read it";
const M2: &str = "it is not there";

/// `a` of the cases 72 to 82.
fn a() -> String {
    path("P/pero/nightly.yaml")
}

/// `b` of the cases 72 to 82.
fn b() -> String {
    path("Q/pero/nightly.yaml")
}

/// `FolderSeed::new(S)`.
fn at_s() -> FolderSeed {
    FolderSeed::new(S)
}

/// `F2` of the cases 73 and 74.
fn f2() -> FolderSeed {
    at_s().file(b(), N3)
}

/// The bounds that 5.2 gives the type, shown at compile time.
fn bounds<T: Clone + Debug + PartialEq + Eq + Send + Sync + 'static>() {}

#[track_caller]
fn equal(what: &str, left: &FolderSeed, right: &FolderSeed) {
    assert!(
        left == right,
        "{what}: the two values are equal:\n  {left:?}\n  {right:?}"
    );
}

#[track_caller]
fn differ(what: &str, left: &FolderSeed, right: &FolderSeed) {
    assert!(
        left != right,
        "{what}: the two values are not equal:\n  {left:?}\n  {right:?}"
    );
}

#[test]
fn case_72_two_folders_are_equal_exactly_when_they_state_the_same() {
    bounds::<FolderSeed>();

    // Equal.
    equal(
        "the order of the calls",
        &at_s().file(a(), N2).unreadable(b(), [M]),
        &at_s().unreadable(b(), [M]).file(a(), N2),
    );
    equal(
        "a later file takes the place of an earlier one",
        &at_s().file(a(), N2).file(a(), N3),
        &at_s().file(a(), N3),
    );
    equal(
        "an unreadable path takes the place of a file",
        &at_s().file(a(), N2).unreadable(a(), [M]),
        &at_s().unreadable(a(), [M]),
    );
    equal(
        "a file takes the place of an unreadable path",
        &at_s().unreadable(a(), [M]).file(a(), N2),
        &at_s().file(a(), N2),
    );
    equal(
        "a later unreadable path takes the place of an earlier one",
        &at_s().unreadable(a(), [M]).unreadable(a(), [M2]),
        &at_s().unreadable(a(), [M2]),
    );
    equal(
        "a later cannot_be_read takes the place of an earlier one",
        &at_s().cannot_be_read([M]).cannot_be_read([M2, M]),
        &at_s().cannot_be_read([M2, M]),
    );
    equal(
        "cannot_be_read before and after a file",
        &at_s().cannot_be_read([M]).file(a(), N2),
        &at_s().file(a(), N2).cannot_be_read([M]),
    );

    // The forms of the arguments: the path as a `&str` and as a `String`, and the bytes as a
    // `&str`, a `String`, a `Vec<u8>` and a `&[u8]`.
    let plain = at_s().file(a(), N2);
    equal("the path as a &str", &at_s().file(a().as_str(), N2), &plain);
    equal(
        "the bytes as a String",
        &at_s().file(a(), String::from(N2)),
        &plain,
    );
    equal(
        "the bytes as a Vec<u8>",
        &at_s().file(a(), N2.as_bytes().to_vec()),
        &plain,
    );
    equal(
        "the bytes as a &[u8]",
        &at_s().file(a(), N2.as_bytes()),
        &plain,
    );
    equal(
        "the bytes as an array and as a Vec",
        &at_s().file(a(), [0xff_u8, 0xfe, 0x00]),
        &at_s().file(a(), vec![0xff_u8, 0xfe, 0x00]),
    );
    // The findings as an array and as a `Vec`, of `&str` and of `String`.
    let x = at_s().unreadable(b(), ["x"]);
    equal(
        "the findings as a Vec of &str",
        &at_s().unreadable(b(), vec!["x"]),
        &x,
    );
    equal(
        "the findings as a Vec of String",
        &at_s().unreadable(b(), vec![String::from("x")]),
        &x,
    );
    let value = at_s()
        .file(a(), N2)
        .unreadable(b(), [M, M2])
        .cannot_be_read([M2]);
    equal("a value and its clone", &value.clone(), &value);

    // Not equal.
    differ("another folder", &at_s(), &FolderSeed::new(P));
    for (what, other) in [
        ("a file", at_s().file(a(), N2)),
        ("an unreadable path", at_s().unreadable(a(), [M])),
        (
            "an unreadable path without a message",
            at_s().unreadable(a(), Vec::<String>::new()),
        ),
        ("a folder that cannot be read", at_s().cannot_be_read([M])),
    ] {
        differ(&format!("an empty folder and {what}"), &at_s(), &other);
    }
    for (what, other) in [
        ("other bytes", at_s().file(a(), N3)),
        ("another path", at_s().file(b(), N2)),
        ("an unreadable path there", at_s().unreadable(a(), [M])),
    ] {
        differ(&format!("a file and {what}"), &at_s().file(a(), N2), &other);
    }
    for (what, other) in [
        ("the opposite order", at_s().unreadable(a(), [M2, M])),
        ("one of them", at_s().unreadable(a(), [M])),
    ] {
        differ(
            &format!("two messages of an unreadable path and {what}"),
            &at_s().unreadable(a(), [M, M2]),
            &other,
        );
    }
    differ(
        "the messages of a folder in the opposite order",
        &at_s().cannot_be_read([M, M2]),
        &at_s().cannot_be_read([M2, M]),
    );
    // The files stay in a value that cannot be read.
    differ(
        "a folder that cannot be read, with and without a file",
        &at_s().file(a(), N2).cannot_be_read([M]),
        &at_s().cannot_be_read([M]),
    );
}

#[test]
fn case_73_a_seed_and_a_snapshot_hold_the_folder_of_a_space() {
    let (team, archive) = (space("team"), space("archive"));
    let f1 = good_folder();

    assert_eq!(Seed::new().folder_seed(&team), None);
    assert_eq!(good().folder_seed(&team), Some(&f1));
    // A space that the seed does not have.
    assert_eq!(good().folder_seed(&archive), None);

    // A later call for the same space takes the place of the earlier one.
    let replaced = good().folder(&team, f2());
    assert_eq!(replaced.folder_seed(&team), Some(&f2()));
    let built_with_f2 =
        with_records(team_on(Seed::new(), Lacks::Nothing), &s1()).folder(&team, f2());
    assert!(
        replaced == built_with_f2,
        "GOOD.folder(team, F2) and the seed built with F2"
    );
    assert!(replaced != good(), "GOOD.folder(team, F2) and GOOD");
    // The order of the calls does not matter: `folder` before every other call.
    let folder_first = with_records(
        team_on(Seed::new().folder(&team, f1.clone()), Lacks::Nothing),
        &s1(),
    );
    assert!(folder_first == good(), "GOOD with its call of folder first");

    let s = start(good());
    assert!(s.snapshot() == good(), "the snapshot of start(GOOD)");

    // `ROW` of row 9, whose answer has one `accepted` and one `rejected` entry.
    let folder = at_s()
        .file(a(), N3)
        .file(path("P/pero/nightly-copy.yaml"), X);
    let s = start(row_seed(Lacks::Nothing, &s1(), folder.clone()));
    let broken = || rejected("P/pero/nightly-copy.yaml", None, None, l1(X.as_bytes()));
    assert_files(
        "reload(bob, team) of row 9",
        &s.reload(BOB, Some("team")),
        &[broken(), accepted("P/pero/nightly.yaml", "nightly", 3)],
    );
    let copy = match Stub::new(s.snapshot(), Arc::new(s.clock.clone())) {
        Ok(stub) => stub,
        Err(error) => panic!("the snapshot is refused as a seed: {}", chain(&error)),
    };
    assert!(
        copy.snapshot() == s.snapshot(),
        "the snapshot of the copy is not the snapshot of the stub"
    );
    assert_eq!(s.snapshot().folder_seed(&team), Some(&folder));
    assert_eq!(copy.snapshot().folder_seed(&team), Some(&folder));

    // The copy has the clock of the stub: the clones of a `ManualClock` share one time.
    s.at(t2());
    let copy = Started {
        clock: s.clock.clone(),
        stub: copy,
    };
    let expected = [broken()];
    let of_stub = s.reload(CAROL, Some("team"));
    let of_copy = copy.reload(CAROL, Some("team"));
    assert_files("reload(carol, team) on the stub", &of_stub, &expected);
    assert_files("reload(carol, team) on the copy", &of_copy, &expected);
    assert_is("reload(carol, team) on the copy", &of_copy, &of_stub);
    let of_stub = s.list(CAROL, "team");
    assert_eq!(of_stub.0, 200);
    assert_is(
        "list(carol, team) on the copy",
        &copy.list(CAROL, "team"),
        &of_stub,
    );
}

#[test]
fn case_74_set_folder_puts_a_folder_in_place_and_runs_no_reload() {
    let team = space("team");

    // The snapshot follows the call, and a clone of the stub sees it. The record is the
    // seeded one, so no reload was run.
    let s = start(good());
    let before = s.snapshot();
    let other = Started {
        clock: s.clock.clone(),
        stub: s.stub.clone(),
    };
    s.set_folder("team", f2());
    s.assert_state("after set_folder(team, F2)", &good().folder(&team, f2()));
    other.assert_state("the clone after set_folder(team, F2)", &s.snapshot());
    let what = "reload(bob, team) on the clone";
    assert_files(
        what,
        &other.reload(BOB, Some("team")),
        &[accepted("Q/pero/nightly.yaml", "nightly", 3)],
    );
    assert_words(
        what,
        &other,
        &before,
        "team",
        &[new("nightly", 3, N3, "Q/pero/nightly.yaml")],
    );

    // A space without a folder gets one.
    let s = start(bare());
    let what = "reload(bob, team) of BARE";
    let files = files_of(what, &s.reload(BOB, Some("team")));
    assert_eq!(files.len(), 1, "{what}: {files:?}");
    assert_unstated(what, &files[0], "team");
    // An empty folder and a space without workflows agree.
    s.set_folder("team", at_s());
    assert_no_files(
        "reload(bob, team) of an empty folder",
        &s.reload(BOB, Some("team")),
    );
    s.set_folder("team", at_s().file(path("S/pero/nightly.yaml"), N2));
    assert_files(
        "reload(bob, team) of a folder with one file",
        &s.reload(BOB, Some("team")),
        &[accepted("S/pero/nightly.yaml", "nightly", 1)],
    );

    // Refused calls: nothing changes, and the reload answers as in row 1.
    let s = start(good());
    let before = s.snapshot();
    let nowhere = space("nowhere");
    match s
        .stub
        .set_folder(&nowhere, FolderSeed::new("/srv/pero/spaces/nowhere"))
    {
        Err(SeedError::NoSpace { space }) => assert_eq!(space, nowhere),
        other => panic!("set_folder for a space that the state does not have: {other:?}"),
    }
    s.assert_state("after a set_folder for nowhere", &before);
    assert_no_files(
        "reload(bob, team) after a set_folder for nowhere",
        &s.reload(BOB, Some("team")),
    );

    let s = start(good());
    let before = s.snapshot();
    match s.stub.set_folder(&team, FolderSeed::new("spaces/team")) {
        Err(SeedError::FolderPath { space, folder }) => {
            assert_eq!(space, team);
            assert_eq!(folder, "spaces/team");
        }
        other => panic!("set_folder with a relative folder: {other:?}"),
    }
    s.assert_state("after a set_folder with a relative folder", &before);
    assert_no_files(
        "reload(bob, team) after a set_folder with a relative folder",
        &s.reload(BOB, Some("team")),
    );
}
