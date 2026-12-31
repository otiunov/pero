//! Cases 61 to 65: callers, spaces and requests (specification, RL1 to RL3, RL12, RL14 and
//! RL15; 013, B1 to B6; 016, B21 and B38).
//!
//! The answers for a caller and for a space are those of `pero_access::admit` with the texts
//! of 140. A body that is no request of the command is compared with what `decode_request`
//! returns for the same body in the test, never with a text.

use crate::expect::{accepted, assert_files, assert_words, new};
use crate::seeds::{access, ar, s1_record};
use crate::support::{
    ALICE, Answer, BOB, CAROL, DAVE, ERIN, NOBODY, UID_ZERO, assert_is, assert_no_files, low,
    no_space, no_user, rec, refused_request, start, t1, t2,
};
use crate::values::{N3, R1};

const NIGHTLY: &str = "P/pero/nightly.yaml";
const REPORT: &str = "A/pero/report.yaml";

#[test]
fn case_61_a_caller_that_the_seed_does_not_have_is_unauthenticated_whatever_it_asks() {
    let s = start(access());
    let before = s.snapshot();
    for uid in [NOBODY, UID_ZERO] {
        for body in [
            "{}",
            r#"{"space":"team"}"#,
            r#"{"space":"sandbox"}"#,
            r#"{"space":"nowhere"}"#,
        ] {
            let what = format!("daemon_reload with the body {body} by the user id {uid}");
            assert_is(&what, &s.call(uid, "daemon_reload", body), &no_user(uid));
            s.assert_state(&what, &before);
        }
    }
}

#[test]
fn case_62_the_space_and_the_level_are_decided_before_anything_is_read() {
    let s = start(access());
    let before = s.snapshot();
    let is = |what: &str, got: Answer, expected: Answer| {
        assert_is(what, &got, &expected);
        s.assert_state(what, &before);
    };

    // No level in the space, and a space that the seed does not have.
    is(
        "reload(dave, team)",
        s.reload(DAVE, Some("team")),
        no_space("team"),
    );
    is(
        "reload(alice, archive)",
        s.reload(ALICE, Some("archive")),
        no_space("archive"),
    );
    // A member of the parent has no level in the child.
    is(
        "reload(alice, sandbox)",
        s.reload(ALICE, Some("sandbox")),
        no_space("sandbox"),
    );
    is(
        "reload(dave, sandbox)",
        s.reload(DAVE, Some("sandbox")),
        no_space("sandbox"),
    );
    is(
        "reload(carol, nowhere)",
        s.reload(CAROL, Some("nowhere")),
        no_space("nowhere"),
    );

    // A reader.
    is(
        "reload(erin, team)",
        s.reload(ERIN, Some("team")),
        low("daemon_reload", "team", "reader"),
    );
    is(
        "reload(bob, archive)",
        s.reload(BOB, Some("archive")),
        low("daemon_reload", "archive", "reader"),
    );
    is(
        "reload(erin, archive)",
        s.reload(ERIN, Some("archive")),
        low("daemon_reload", "archive", "reader"),
    );

    // Without a space: a caller who is a member of no space is answered with no files. `erin`
    // is a reader of two spaces whose folders each hold a file that a reload would accept:
    // nothing is read.
    for (who, uid) in [("dave", DAVE), ("erin", ERIN)] {
        let what = format!("reload({who})");
        assert_no_files(&what, &s.reload(uid, None));
        s.assert_state(&what, &before);
    }
}

#[test]
fn case_63_an_api_managed_space_is_neither_read_nor_changed() {
    let s = start(access());
    let before = s.snapshot();

    // The record of `sandbox` has no `source_file`, and nothing becomes of it.
    for (who, uid) in [("bob", BOB), ("carol", CAROL)] {
        let what = format!("reload({who}, sandbox)");
        assert_no_files(&what, &s.reload(uid, Some("sandbox")));
        s.assert_state(&what, &before);
    }

    // `bob` is a member of `team` and of `sandbox`, and a reader of `archive`.
    let what = "reload(bob)";
    assert_files(
        what,
        &s.reload(BOB, None),
        &[accepted(NIGHTLY, "nightly", 3)],
    );
    assert_words(what, &s, &before, "team", &[new("nightly", 3, N3, NIGHTLY)]);
    // The file of `archive` was not read.
    assert_eq!(s.accepted("archive", "report"), None, "{what}");
    assert_eq!(s.accepted("sandbox", "report"), Some(ar()), "{what}");
    assert_eq!(s.yaml("sandbox", "report").as_deref(), Some(R1), "{what}");
}

#[test]
fn case_64_a_reload_is_about_the_spaces_of_its_caller_and_records_the_caller_and_the_time() {
    // The administrator: both folder-managed spaces, the entry of `archive` first.
    let s = start(access());
    let what = "reload(carol)";
    assert_files(
        what,
        &s.reload(CAROL, None),
        &[
            accepted(REPORT, "report", 1),
            accepted(NIGHTLY, "nightly", 3),
        ],
    );
    // The root of the file of `archive` is `A`, the folder of the space.
    assert_eq!(
        s.accepted("archive", "report"),
        Some(rec("archive", "report", 1, R1, t1(), "carol", REPORT)),
        "{what}"
    );
    assert_eq!(s.yaml("archive", "report").as_deref(), Some(R1), "{what}");
    assert_eq!(
        s.accepted("team", "nightly"),
        Some(rec("team", "nightly", 3, N3, t1(), "carol", NIGHTLY)),
        "{what}"
    );
    assert_eq!(s.accepted("sandbox", "report"), Some(ar()), "{what}");

    // A request that names one space reads no other.
    let s = start(access());
    s.at(t2());
    let what = "reload(carol, archive) at T2";
    assert_files(
        what,
        &s.reload(CAROL, Some("archive")),
        &[accepted(REPORT, "report", 1)],
    );
    assert_eq!(
        s.accepted("archive", "report"),
        Some(rec("archive", "report", 1, R1, t2(), "carol", REPORT)),
        "{what}"
    );
    assert_eq!(s.accepted("team", "nightly"), Some(s1_record()), "{what}");

    // A member of one space.
    let s = start(access());
    let what = "reload(alice)";
    assert_files(
        what,
        &s.reload(ALICE, None),
        &[accepted(NIGHTLY, "nightly", 3)],
    );
    assert_eq!(
        s.accepted("team", "nightly"),
        Some(rec("team", "nightly", 3, N3, t1(), "alice", NIGHTLY)),
        "{what}"
    );
    assert_eq!(s.accepted("archive", "report"), None, "{what}");
}

#[test]
fn case_65_a_body_that_is_no_request_is_refused_and_three_bodies_read_as_one_request() {
    let s = start(access());
    let before = s.snapshot();
    for body in [
        "[]",
        "null",
        r#"{"space":"team","x":1}"#,
        r#"{"spaces":"team"}"#,
        r#"{"space":"Team"}"#,
        r#"{"space":7}"#,
    ] {
        // The error of `decode_request` in the test, which has the code `bad_request`: the
        // status is 400, whoever calls.
        let expected = refused_request(body);
        for uid in [BOB, NOBODY] {
            let what = format!("daemon_reload with the body {body} by the user id {uid}");
            assert_is(&what, &s.call(uid, "daemon_reload", body), &expected);
            s.assert_state(&what, &before);
        }
    }

    // `{}`, no body at all and `{"space":null}` read as the same value: each on a stub of its
    // own, and the three answers have the same bytes.
    let answers: Vec<Answer> = ["{}", "", r#"{"space":null}"#]
        .into_iter()
        .map(|body| {
            let s = start(access());
            let answer = s.call(BOB, "daemon_reload", body);
            assert_files(
                &format!("daemon_reload with the body {body:?} by bob"),
                &answer,
                &[accepted(NIGHTLY, "nightly", 3)],
            );
            answer
        })
        .collect();
    assert_is("no body at all, against {}", &answers[1], &answers[0]);
    assert_is(r#"{"space":null}, against {}"#, &answers[2], &answers[0]);
}
