//! Cases 15 and 16: the caller of the two commands and the order of their checks
//! (specification, RC1, RC2, RG2 and 5.6; 013, B1 to B5 and B8; 154, G2, X1 and X3).
//!
//! An error of a request that does not read is compared with what `decode_request` returns
//! for the same body in the test, and never with a text. The errors of the access checks are
//! the texts of `pero_access` (140), which the cases of 140 and of 154 hold whole.

use pero_contracts::api::{Command, MAX_REQUEST_BYTES, RunListRequest, RunShowRequest};

use crate::seeds::{E, pa, pb, q1, runs, s1, xr};
use crate::support::{
    ALICE, Answer, BOB, CAROL, DAVE, ERIN, NOBODY, Started, UID_ZERO, addr, assert_is, checked,
    no_space, no_user, ref_of, refused, shorten, show, start,
};

/// `call(uid, C::NAME, body)`, an answer of one of the two commands.
#[track_caller]
fn sent<C: Command>(started: &Started, uid: u32, body: &str) -> Answer {
    checked(
        &format!(
            "{} with the body {:?} by the user id {uid}",
            C::NAME,
            shorten(body)
        ),
        started.call(uid, C::NAME, body),
    )
}

/// The body is refused as `refused(C, body)` says, with this status, whoever calls: for a
/// user id that the seed does not have and for `alice` alike.
#[track_caller]
fn assert_refused<C: Command>(started: &Started, body: &str, status: u16) {
    let expected = refused::<C>(body, status);
    for uid in [NOBODY, ALICE] {
        assert_is(
            &format!(
                "{} with the body {:?} by the user id {uid}",
                C::NAME,
                shorten(body)
            ),
            &sent::<C>(started, uid, body),
            &expected,
        );
    }
}

#[test]
fn case_15_the_request_is_read_before_the_caller_and_the_space_before_the_run() {
    let started = start(runs());

    // The caller: a user id that the seed does not have, whatever the request names.
    for uid in [NOBODY, UID_ZERO] {
        let expected = no_user(uid);
        assert_is("run_list", &started.list(uid, "{}"), &expected);
        assert_is(
            "run_list of a space that the seed does not have",
            &started.list(uid, r#"{"space":"ghost"}"#),
            &expected,
        );
        assert_is("run_show", &started.show(uid, &xr()), &expected);
        assert_is(
            "run_show in a space that the seed does not have",
            &started.show(uid, &addr("ghost", "x", E)),
            &expected,
        );
    }

    // A request that does not read is answered before the caller is looked at.
    let bad_lists = [
        "[]",
        r#"{"limit":0}"#,
        r#"{"limit":-1}"#,
        r#"{"limit":"3"}"#,
        r#"{"limit":4294967296}"#,
        r#"{"workflow":"portal-export"}"#,
        r#"{"unknown":1}"#,
        r#"{"space":"Bad Name"}"#,
        r#"{"active":"yes"}"#,
        r#"{"after":{"space":"team","workflow":"portal-export"}}"#,
        r#"{"after":{"space":"team","workflow":"portal-export","run_id":"nope"}}"#,
    ];
    for body in bad_lists {
        assert_refused::<RunListRequest>(&started, body, 400);
    }

    let with_extra = {
        let address = ref_of(&pa());
        let Some(members) = address.strip_suffix('}') else {
            panic!("{address} is no JSON object");
        };
        format!(r#"{members},"extra":1}}"#)
    };
    let bad_shows = [
        "",
        "{}",
        "[]",
        r#"{"space":"team","workflow":"portal-export"}"#,
        r#"{"space":"team","workflow":"portal-export","run_id":"2026-12-25"}"#,
        with_extra.as_str(),
    ];
    for body in bad_shows {
        assert_refused::<RunShowRequest>(&started, body, 400);
    }

    // A body that is too large, for both commands and both callers.
    let large = "a".repeat(MAX_REQUEST_BYTES + 1);
    for expected in [
        refused::<RunListRequest>(&large, 413),
        refused::<RunShowRequest>(&large, 413),
    ] {
        let body: serde_json::Value = match serde_json::from_slice(&expected.1) {
            Ok(body) => body,
            Err(error) => panic!("the refusal is no JSON: {error}: {}", show(&expected)),
        };
        assert_eq!(body["error"]["code"], "too_large", "{}", show(&expected));
    }
    assert_refused::<RunListRequest>(&started, &large, 413);
    assert_refused::<RunShowRequest>(&started, &large, 413);

    // Then the space before the run: the same answer whether the run exists or not.
    assert_is(
        "run_show of XR by dave",
        &started.show(DAVE, &xr()),
        &no_space("team"),
    );
    assert_is(
        "run_show of Q1 by alice",
        &started.show(ALICE, &q1()),
        &no_space("sandbox"),
    );
    assert_is(
        "run_show of a workflow that sandbox does not have, by alice",
        &started.show(ALICE, &addr("sandbox", "ghost-wf", E)),
        &no_space("sandbox"),
    );
    assert_is(
        "run_show in a space that the seed does not have, by alice",
        &started.show(ALICE, &addr("ghost", "nightly-sync", xr().run_id.as_str())),
        &no_space("ghost"),
    );

    started.assert_unchanged();
}

#[test]
fn case_16_a_space_that_the_caller_does_not_see_is_not_found_and_any_level_passes() {
    let started = start(runs());

    // No such space, and a space in which the caller has no level: the same message, whatever
    // the rest of the request names.
    assert_is(
        "run_list of sandbox by alice",
        &started.list(ALICE, r#"{"space":"sandbox"}"#),
        &no_space("sandbox"),
    );
    assert_is(
        "run_list of ghost by alice",
        &started.list(ALICE, r#"{"space":"ghost"}"#),
        &no_space("ghost"),
    );
    assert_is(
        "run_list of team by dave",
        &started.list(DAVE, r#"{"space":"team"}"#),
        &no_space("team"),
    );
    assert_is(
        "run_list of team by erin, with every member",
        &started.list(
            ERIN,
            &format!(
                r#"{{"space":"team","workflow":"portal-export","active":true,"limit":1,"after":{}}}"#,
                ref_of(&pb())
            ),
        ),
        &no_space("team"),
    );
    assert_is(
        "run_show of PA by erin",
        &started.show(ERIN, &pa()),
        &no_space("team"),
    );
    assert_is(
        "run_show of S1 by bob",
        &started.show(BOB, &s1()),
        &no_space("system"),
    );

    // Any level passes: both commands need `reader`.
    let passing = [
        ("bob, a reader of team", BOB, pa()),
        ("alice, a member of team", ALICE, pa()),
        ("erin, a reader of sandbox", ERIN, q1()),
        ("carol, an administrator without a grant", CAROL, s1()),
    ];
    for (who, uid, address) in passing {
        let answer = started.show(uid, &address);
        assert_eq!(answer.0, 200, "run_show by {who}: {}", show(&answer));
    }
    for (who, uid, body) in [
        ("bob", BOB, r#"{"space":"team"}"#),
        ("erin", ERIN, r#"{"space":"sandbox"}"#),
    ] {
        let answer = started.list(uid, body);
        assert_eq!(answer.0, 200, "run_list by {who}: {}", show(&answer));
    }

    // No answer of this target has the status 403: `list` and `show` fail a test for every
    // status but 200, 400, 401, 404 and 413.
    started.assert_unchanged();
}
