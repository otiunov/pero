//! Cases 35 to 37: the order of the checks, the callers, and the requests that do not read
//! (specification, LG2, LC1 to LC3 and LR5; 5.7; 013, B1 to B5 and B8; 154, G2 and X1 to X5).
//!
//! An error of a request that does not read is compared with what `decode_request` returns
//! for the same body in the test, and never with a text. The messages of `pero_access` for a
//! caller and for a space are those of 140, which 154 holds whole.

use pero_contracts::api::{MAX_REQUEST_BYTES, RunLogRequest, RunRef};

use crate::seeds::{none, ord, ro, rr, rs, steps};
use crate::support::{
    ALICE, Answer, BOB, CAROL, DAVE, ERIN, NOBODY, Outcome, UID_ZERO, addr, assert_invalid_naming,
    assert_is, assert_log, assert_not_found_naming, got, invalid, items, log_body, m, no_space,
    no_user, not_found, ref_of, refused, start,
};

#[test]
fn case_35_a_request_with_two_faults_is_answered_for_the_first() {
    let s = start(ord());
    let ghost = addr("ghost", "portal-export", none().run_id.as_str());

    // A body that is no request, before the caller.
    let body = log_body(&rr(), "transform", &m().limit(0));
    for uid in [NOBODY, ALICE] {
        assert_is(
            &format!("a limit of 0 by the user id {uid}"),
            &s.call(uid, "run_log", &body),
            &refused::<RunLogRequest>(&body, 400),
        );
    }

    // The caller, before the space.
    s.rows(
        NOBODY,
        &ghost,
        "fetch",
        vec![(m(), Outcome::Is(no_user(NOBODY)))],
    );
    // The space, before the run and before the attempt.
    s.rows(
        DAVE,
        &none(),
        "fetch",
        vec![(m(), Outcome::Is(no_space("team")))],
    );
    s.rows(
        ERIN,
        &rr(),
        "transform",
        vec![(m().attempt(3), Outcome::Is(no_space("team")))],
    );
    // The run, before the step.
    s.rows(
        ALICE,
        &none(),
        "nosuch",
        vec![(m().attempt(9).after(7), not_found(none().run_id.as_str()))],
    );
    // The step, before the attempt.
    s.rows(
        ALICE,
        &rr(),
        "load",
        vec![(m().attempt(9).after(7), not_found("load"))],
    );
    // The attempt, before the position: not found, and not invalid.
    s.rows(
        ALICE,
        &rr(),
        "transform",
        vec![(m().attempt(3).after(7), not_found("transform"))],
    );
    // A missing log of an attempt that has ended, before the position.
    s.rows(
        ALICE,
        &ro(),
        "fetch",
        vec![(m().attempt(1).after(7), not_found("fetch"))],
    );
    // The position, last: the search and the limits change nothing of it.
    s.rows(
        ALICE,
        &rr(),
        "transform",
        vec![
            (m().attempt(1).after(7), invalid(7)),
            (m().attempt(1).after(7).search("x").limit(2), invalid(7)),
        ],
    );
    s.assert_unchanged();
}

#[test]
fn case_36_the_caller_and_the_space_are_decided_by_the_access_map() {
    let s = start(steps());
    let ghost_none = addr("ghost", "portal-export", none().run_id.as_str());
    let ghost_rr = addr("ghost", "portal-export", rr().run_id.as_str());
    let second = || got(items![t3 @ 0], 47).attempt(2);
    let is = |uid: u32, address: &RunRef, step_key: &str, expected: Answer| {
        s.rows(uid, address, step_key, vec![(m(), Outcome::Is(expected))]);
    };

    // A caller that the seed does not have, whatever the request names.
    for uid in [NOBODY, UID_ZERO] {
        is(uid, &rr(), "transform", no_user(uid));
        is(uid, &ghost_none, "fetch", no_user(uid));
    }

    // Every level passes: a member, a reader and an administrator. None is answered
    // `forbidden`.
    for uid in [ALICE, BOB, CAROL] {
        assert_log(
            &format!("log({uid}, RR, transform)"),
            &s.log(uid, &rr(), "transform", m()),
            &second(),
        );
    }

    // No level in the space.
    is(DAVE, &rr(), "transform", no_space("team"));
    is(DAVE, &rs(), "fetch", no_space("sandbox"));
    is(ERIN, &rr(), "transform", no_space("team"));
    is(ALICE, &rs(), "fetch", no_space("sandbox"));
    is(BOB, &rs(), "fetch", no_space("sandbox"));

    // A space that the seed does not have, with the message of a space that the caller does
    // not see: for a member of another space and for the administrator alike.
    is(ALICE, &ghost_rr, "transform", no_space("ghost"));
    is(CAROL, &ghost_rr, "transform", no_space("ghost"));

    // The reader of `sandbox` and the administrator read its run.
    for uid in [ERIN, CAROL] {
        assert_log(
            &format!("log({uid}, RS, fetch)"),
            &s.log(uid, &rs(), "fetch", m()),
            &got(items![s1 @ 0], 41),
        );
    }
    s.assert_unchanged();
}

/// `B` of case 37: the address of `RR`, as the members of a body.
const B: &str = r#""space":"team","workflow":"portal-export","run_id":"2026-12-10T04-00-00Z_r2r2""#;

/// `{B,<rest>}`.
fn with_b(rest: &str) -> String {
    format!("{{{B},{rest}}}")
}

#[test]
fn case_37_a_body_that_is_no_request_is_refused_before_the_caller_is_looked_at() {
    let s = start(steps());
    assert_eq!(format!("{{{B}}}"), ref_of(&rr()), "B is the address of RR");

    let mut bodies: Vec<String> = vec![
        // No body, and a body that is no object.
        String::new(),
        "[]".to_owned(),
        // Without a step, and without a run id.
        format!("{{{B}}}"),
        r#"{"space":"team","workflow":"portal-export","step":"transform"}"#.to_owned(),
        // A step key that is none.
        with_b(r#""step":"Bad Step""#),
        with_b(r#""step":"""#),
        with_b(r#""step":"on_nothing.0""#),
        // A name and a run id that are none.
        r#"{"space":"Bad Name","workflow":"portal-export","run_id":"2026-12-10T04-00-00Z_r2r2","step":"transform"}"#.to_owned(),
        r#"{"space":"team","workflow":"portal-export","run_id":"yesterday","step":"transform"}"#.to_owned(),
        // A member that is unknown.
        with_b(r#""step":"transform","unknown":1"#),
        with_b(r#""step":"transform","max_bytes":0"#),
        // An `after` without `attempt`.
        with_b(r#""step":"transform","after":"0""#),
        // An empty search, and a search that is no text.
        with_b(r#""step":"transform","search":"""#),
        with_b(r#""step":"transform","search":5"#),
        with_b(r#""step":"transform","attempt":1,"after":"0","search":"""#),
    ];
    for limit in ["0", "-1", r#""3""#, "4294967296"] {
        bodies.push(with_b(&format!(r#""step":"transform","limit":{limit}"#)));
    }
    for attempt in ["-1", r#""1""#, "4294967296"] {
        bodies.push(with_b(&format!(
            r#""step":"transform","attempt":{attempt}"#
        )));
    }
    // An `after` that is no text of digits.
    for after in [
        "0",
        r#""-1""#,
        r#""01""#,
        r#""""#,
        r#""18446744073709551616""#,
    ] {
        bodies.push(with_b(&format!(
            r#""step":"transform","attempt":1,"after":{after}"#
        )));
    }
    assert_eq!(bodies.len(), 27, "the bodies of the case");
    for body in &bodies {
        let expected = refused::<RunLogRequest>(body, 400);
        for uid in [NOBODY, ALICE] {
            assert_is(
                &format!("the body {body:?} by the user id {uid}"),
                &s.call(uid, "run_log", body),
                &expected,
            );
        }
    }

    // A body that is too large.
    let large = "a".repeat(MAX_REQUEST_BYTES + 1);
    let expected = refused::<RunLogRequest>(&large, 413);
    for uid in [NOBODY, ALICE] {
        assert_is(
            &format!("a body of MAX_REQUEST_BYTES + 1 bytes by the user id {uid}"),
            &s.call(uid, "run_log", &large),
            &expected,
        );
    }

    // Requests that read, as `alice`.
    let body = with_b(r#""step":"transform","limit":4294967295,"max_bytes":4294967295"#);
    assert_log(
        "the largest limits",
        &s.sent(ALICE, &body),
        &got(items![t3 @ 0], 47).attempt(2),
    );
    // `null` reads as no `after`: the tail.
    let body = with_b(r#""step":"transform","attempt":1,"after":null"#);
    assert_log(
        "an after that is null",
        &s.sent(ALICE, &body),
        &got(items![t1 @ 0, t2 @ 47], 100).ended(),
    );
    let body = with_b(r#""step":"transform","attempt":0"#);
    assert_not_found_naming("the attempt 0", &s.sent(ALICE, &body), "transform");
    let body = with_b(r#""step":"transform","attempt":1,"after":"18446744073709551615""#);
    assert_invalid_naming(
        "the largest position",
        &s.sent(ALICE, &body),
        "18446744073709551615",
    );
    // A step id that looks like the name of a list.
    let body = with_b(r#""step":"on_failure""#);
    assert_not_found_naming("the step on_failure", &s.sent(ALICE, &body), "on_failure");

    s.assert_unchanged();
}
