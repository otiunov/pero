//! Cases 75 to 82: the check of a seed with a folder (specification, 5.3, SC1 to SC4, SF2).
//!
//! `SeedError` has no `PartialEq`: a test names the variant that it expects with its members
//! and treats every other result as a failure with a wildcard arm. No test matches the enum
//! exhaustively, and none looks at the message of a refusal, which is the model's (F2).
//!
//! In the cases 76 to 80 a refused folder is checked twice: in a seed, through `Stub::new` of
//! `BARE` with the folder, and in a stub from `start(GOOD)`, through `set_folder`, after which
//! the snapshot is as before. Each such folder has one fault. A folder that a case calls
//! *accepted* gives `Ok` in both places.

use std::fmt::Debug;

use pero_api::stub::{FolderSeed, Seed, SeedError};

use crate::expect::{accepted, assert_files, assert_words, gone, moved, removed};
use crate::seeds::{
    Lacks, access, bare, eu_on, good, none, plain, plain_with, row_seed, s1_record, team_on,
};
use crate::support::{
    BOB, P, S, assert_no_files, chain, hash, new_stub, path, rec, space, start, t1, workflow,
};
use crate::values::{E1, N2, N3, R1};

const M: &str = "cannot read it";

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

/// A refusal that a case expects: the variant, and its members as texts.
#[derive(Debug, Clone)]
enum Refusal {
    NoSpace(&'static str),
    NotFolderManaged(&'static str),
    FolderPath(&'static str, String),
    FolderEntry(&'static str, String),
    NoWorkflowFile(&'static str, String),
    NoFinding(&'static str, String),
    BelowUnreadable(&'static str, String, String),
    NoSourceFile(&'static str, &'static str),
}

/// The result is the `Err` that the case names: its variant, and every member of it.
#[track_caller]
fn assert_refused<T: Debug>(what: &str, result: Result<T, SeedError>, expected: &Refusal) {
    let error = match result {
        Ok(value) => panic!("{what} is accepted, and the case expects {expected:?}: {value:?}"),
        Err(error) => error,
    };
    let as_expected = match (&error, expected) {
        (SeedError::NoSpace { space: found }, Refusal::NoSpace(name))
        | (SeedError::NotFolderManaged { space: found }, Refusal::NotFolderManaged(name)) => {
            *found == space(name)
        }
        (
            SeedError::FolderPath {
                space: found,
                folder,
            },
            Refusal::FolderPath(name, text),
        ) => *found == space(name) && folder == text,
        (SeedError::FolderEntry { space: found, path }, Refusal::FolderEntry(name, text))
        | (SeedError::NoWorkflowFile { space: found, path }, Refusal::NoWorkflowFile(name, text))
        | (SeedError::NoFinding { space: found, path }, Refusal::NoFinding(name, text)) => {
            *found == space(name) && path == text
        }
        (
            SeedError::BelowUnreadable {
                space: found,
                path,
                unreadable,
            },
            Refusal::BelowUnreadable(name, text, above),
        ) => *found == space(name) && path == text && unreadable == above,
        (
            SeedError::NoSourceFile {
                space: found,
                workflow: of,
            },
            Refusal::NoSourceFile(name, wanted),
        ) => *found == space(name) && *of == workflow(wanted),
        _ => false,
    };
    assert!(
        as_expected,
        "{what}: the refusal is {error:?} ({}), and the case expects {expected:?}",
        chain(&error)
    );
}

/// A refused folder, checked twice: `Stub::new(BARE.folder(team, f), clock)`, and
/// `set_folder(team, f)` on a stub from `start(GOOD)`, after which the snapshot is as before.
#[track_caller]
fn refused_twice(what: &str, folder: &FolderSeed, expected: &Refusal) {
    assert_refused(
        &format!("{what}, in a seed"),
        new_stub(bare().folder(&space("team"), folder.clone())),
        expected,
    );
    let s = start(good());
    let before = s.snapshot();
    let what = format!("{what}, through set_folder");
    assert_refused(
        &what,
        s.stub.set_folder(&space("team"), folder.clone()),
        expected,
    );
    s.assert_state(&what, &before);
}

/// An accepted folder: `Ok` in both places.
#[track_caller]
fn accepted_twice(what: &str, folder: &FolderSeed) {
    if let Err(error) = new_stub(bare().folder(&space("team"), folder.clone())) {
        panic!("{what}, in a seed, is refused: {}", chain(&error));
    }
    let s = start(good());
    if let Err(error) = s.stub.set_folder(&space("team"), folder.clone()) {
        panic!("{what}, through set_folder, is refused: {}", chain(&error));
    }
}

#[test]
fn case_75_a_folder_for_a_space_that_is_not_managed_through_its_folder_is_refused() {
    let sandbox = space("sandbox");
    let folder = || FolderSeed::new("/srv/pero/spaces/sandbox");
    let expected = Refusal::NotFolderManaged("sandbox");

    assert_refused(
        "ACCESS with a folder for sandbox",
        new_stub(access().folder(&sandbox, folder())),
        &expected,
    );
    let s = start(access());
    let before = s.snapshot();
    let what = "set_folder for sandbox";
    assert_refused(what, s.stub.set_folder(&sandbox, folder()), &expected);
    s.assert_state(what, &before);
}

#[test]
fn case_76_the_path_of_a_folder_is_an_absolute_path_of_names_without_a_slash_at_its_end() {
    let mut refused = 0;
    for text in [
        "",
        "/",
        "spaces/team",
        "./team",
        "/srv/pero/spaces/team/",
        "/srv//team",
    ] {
        refused_twice(
            &format!("the folder {text:?}"),
            &FolderSeed::new(text),
            &Refusal::FolderPath("team", text.to_owned()),
        );
        refused += 1;
    }
    assert_eq!(refused, 6);
}

#[test]
fn case_77_every_path_of_a_folder_is_the_folder_followed_by_names() {
    let paths = [
        // The text starts with the text of `S` and goes on with `-`.
        "/srv/pero/spaces/team-eu/main/pero/a.yaml".to_owned(),
        "/srv/pero/other/pero/a.yaml".to_owned(),
        // The folder above `S`.
        "/srv/pero/spaces".to_owned(),
        // A relative path.
        "portal/pero/a.yaml".to_owned(),
        // `S` itself.
        path("S"),
        // An empty name.
        path("S/"),
        path("S/portal/pero/"),
        path("S/portal//pero/a.yaml"),
    ];
    let mut refused = 0;
    for full in &paths {
        let expected = Refusal::FolderEntry("team", full.clone());
        refused_twice(
            &format!("a file at {full:?}"),
            &at_s().file(full.clone(), N2),
            &expected,
        );
        refused_twice(
            &format!("an unreadable path at {full:?}"),
            &at_s().unreadable(full.clone(), [M]),
            &expected,
        );
        refused += 2;
    }
    assert_eq!(refused, 16);
}

#[test]
fn case_78_a_file_lies_in_the_pero_folder_of_a_source() {
    let no_files = [
        path("S/nightly.yaml"),
        path("P/nightly.yaml"),
        path("S/pero"),
        path("P/pero"),
        path("P/pero/sub/nightly.yaml"),
    ];
    for full in &no_files {
        refused_twice(
            &format!("a file at {full}"),
            &at_s().file(full.clone(), N2),
            &Refusal::NoWorkflowFile("team", full.clone()),
        );
    }
    // The names of the folder itself do not count.
    refused_twice(
        "the file /srv/pero/x.yaml in the folder /srv/pero",
        &FolderSeed::new("/srv/pero").file("/srv/pero/x.yaml", N2),
        &Refusal::NoWorkflowFile("team", "/srv/pero/x.yaml".to_owned()),
    );

    accepted_twice(
        "the file /srv/pero/pero/x.yaml in the folder /srv/pero",
        &FolderSeed::new("/srv/pero").file("/srv/pero/pero/x.yaml", N2),
    );
    accepted_twice(
        "a file whose root is the folder",
        &at_s().file(path("S/pero/nightly.yaml"), N2),
    );
    accepted_twice(
        "a file whose root lies three names below the folder",
        &at_s().file(path("S/a/b/c/pero/x.yaml"), N2),
    );
    // An unreadable path need not have the form of a workflow file.
    for full in &no_files {
        accepted_twice(
            &format!("an unreadable path at {full}"),
            &at_s().unreadable(full.clone(), [M]),
        );
    }
}

#[test]
fn case_79_an_unreadable_path_and_a_folder_that_cannot_be_read_have_a_finding() {
    let no_messages = Vec::<String>::new;
    refused_twice(
        "an unreadable path without a message",
        &at_s().unreadable(path("P/pero"), no_messages()),
        &Refusal::NoFinding("team", path("P/pero")),
    );
    refused_twice(
        "a folder that cannot be read, without a message",
        &at_s().cannot_be_read(no_messages()),
        &Refusal::NoFinding("team", S.to_owned()),
    );
    refused_twice(
        "a folder with a file that cannot be read, without a message",
        &at_s().file(a(), N2).cannot_be_read(no_messages()),
        &Refusal::NoFinding("team", S.to_owned()),
    );
}

#[test]
fn case_80_no_path_lies_below_an_unreadable_path() {
    let below = |full: String, above: String| Refusal::BelowUnreadable("team", full, above);
    refused_twice(
        "a file below an unreadable pero folder",
        &at_s().unreadable(path("P/pero"), [M]).file(a(), N2),
        &below(a(), path("P/pero")),
    );
    refused_twice(
        "a file below an unreadable source root",
        &at_s().unreadable(P, [M]).file(a(), N2),
        &below(a(), P.to_owned()),
    );
    refused_twice(
        "an unreadable path below another",
        &at_s().unreadable(P, [M]).unreadable(path("P/pero"), [M]),
        &below(path("P/pero"), P.to_owned()),
    );
    // The paths of a folder that cannot be read are checked like those of every folder.
    refused_twice(
        "a file below an unreadable path, in a folder that cannot be read",
        &at_s().unreadable(P, [M]).file(a(), N2).cannot_be_read([M]),
        &below(a(), P.to_owned()),
    );

    // The text of the file starts with the text of `P` and goes on with `-`.
    accepted_twice(
        "a file in P2 beside an unreadable P",
        &at_s()
            .unreadable(P, [M])
            .file(path("P2/pero/report.yaml"), R1),
    );
    accepted_twice(
        "a file beside an unreadable file",
        &at_s()
            .unreadable(a(), [M])
            .file(path("P/pero/night.yaml"), N2),
    );
    accepted_twice(
        "a file in another source than an unreadable pero folder",
        &at_s().unreadable(path("P/pero"), [M]).file(b(), N2),
    );
    accepted_twice(
        "two unreadable paths, one text starting with the other",
        &at_s()
            .unreadable(path("P/pero/a"), [M])
            .unreadable(path("P/pero/a-b"), [M]),
    );
}

#[test]
fn case_81_a_record_of_a_space_with_a_folder_has_an_absolute_source_file() {
    let team = space("team");
    let expected = Refusal::NoSourceFile("team", "nightly");

    // The record `AW0` has no `source_file`.
    assert_refused(
        "PLAIN with a folder for team",
        new_stub(plain().folder(&team, at_s())),
        &expected,
    );
    // A relative path.
    let mut relative = s1_record();
    relative.source_root = None;
    relative.source_file = Some("portal/pero/nightly.yaml".to_owned());
    assert_refused(
        "PLAIN with a relative source_file and a folder for team",
        new_stub(plain_with(relative).folder(&team, at_s())),
        &expected,
    );

    let s = start(plain());
    let before = s.snapshot();
    let what = "set_folder for team of PLAIN";
    assert_refused(what, s.stub.set_folder(&team, at_s()), &expected);
    s.assert_state(what, &before);
}

#[test]
fn case_82_the_steps_of_154_come_first_and_nothing_else_of_a_folder_is_checked() {
    let (team, eu) = (space("team"), space("team-eu"));

    // A space that only `folder` names is refused by step 1 of 154, before the path of its
    // folder is looked at.
    assert_refused(
        "GOOD with a folder for nowhere",
        new_stub(good().folder(&space("nowhere"), FolderSeed::new("spaces/nowhere"))),
        &Refusal::NoSpace("nowhere"),
    );
    // A fault of 154 is returned before a fault of the folder.
    let mut wrong_hash = s1_record();
    wrong_hash.hash = hash(N3);
    let seed = row_seed(
        Lacks::Nothing,
        &vec![(wrong_hash, N2.to_owned())],
        FolderSeed::new("spaces/team"),
    );
    match new_stub(seed) {
        Err(SeedError::Hash { .. }) => {}
        other => panic!("a record with the hash of another text, and a relative folder: {other:?}"),
    }

    // What the check accepts, and what a reload makes of it.

    // A record without a `source_root`: it has the root `P` afterwards, and nothing else of it
    // changed.
    let mut rootless = s1_record();
    rootless.source_root = None;
    let s = start(row_seed(
        Lacks::Nothing,
        &vec![(rootless, N2.to_owned())],
        at_s().file(a(), N2),
    ));
    let before = s.snapshot();
    let what = "a record without a source_root, reload(bob, team)";
    assert_no_files(what, &s.reload(BOB, Some("team")));
    assert_words(
        what,
        &s,
        &before,
        "team",
        &[moved("nightly", "P/pero/nightly.yaml")],
    );

    // A record whose `source_file` no file of a folder could have.
    let mut odd = s1_record();
    odd.source_file = Some(path("S/nightly.yaml"));
    odd.source_root = Some(S.to_owned());
    let s = start(row_seed(
        Lacks::Nothing,
        &vec![(odd, N2.to_owned())],
        at_s(),
    ));
    let before = s.snapshot();
    let what = "a record with the file S/nightly.yaml, reload(bob, team)";
    assert_files(
        what,
        &s.reload(BOB, Some("team")),
        &[removed("S/nightly.yaml", "nightly", 2)],
    );
    assert_words(what, &s, &before, "team", &[gone("nightly")]);

    // A file has any name.
    let s = start(row_seed(
        Lacks::Nothing,
        &none(),
        at_s()
            .file(path("P/pero/README"), E1)
            .file(path("P/pero/.hidden"), N2),
    ));
    assert_files(
        "files with any name, reload(bob, team)",
        &s.reload(BOB, Some("team")),
        &[
            accepted("P/pero/.hidden", "nightly", 1),
            accepted("P/pero/README", "report-eu", 1),
        ],
    );

    // The folders of two spaces at one path.
    let s = start(
        eu_on(team_on(Seed::new(), Lacks::Nothing))
            .folder(&team, at_s().file(a(), N2))
            .folder(&eu, at_s().file(a(), N2)),
    );
    let what = "two folders at one path, reload(bob)";
    assert_files(
        what,
        &s.reload(BOB, None),
        &[
            accepted("P/pero/nightly.yaml", "nightly", 1),
            accepted("P/pero/nightly.yaml", "nightly", 1).in_space("team-eu"),
        ],
    );
    for space_name in ["team", "team-eu"] {
        assert_eq!(
            s.accepted(space_name, "nightly"),
            Some(rec(
                space_name,
                "nightly",
                1,
                N2,
                t1(),
                "bob",
                "P/pero/nightly.yaml"
            )),
            "{what}: the record of {space_name}"
        );
    }
}
