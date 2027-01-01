//! Cases 2 to 5: the callers of the four commands, and the requests that do not read
//! (specification, CC1 to CC3, CG2 and CG3; 013, B1 to B5; 140; 154, G2 and X1 to X5).
//!
//! The messages of `pero_access` for a caller, for a space and for a level are those of 140
//! and are compared whole. An error of a request that does not read is compared with what
//! `decode_request` returns for the same body in the test, and never with a text.

use pero_contracts::api::{
    Command, RunCancelRequest, RunRerunRequest, RunResumeRequest, RunStartRequest,
};

use crate::seeds::{all, b, dead, none, p, r_p, st};
use crate::support::{
    ALICE, BOB, CAROL, DAVE, ERIN, NOBODY, Started, UID_ZERO, addr_of, assert_is, assert_json,
    assert_ok, low, named_body, no_space, no_user, ref_of, refused, rerun_body, start, start_body,
};
use crate::values::{BY_CAROL, run_of, s_n4, with};

/// The four requests `F1` to `F4` of the test cases, with this space in the place of
/// `sandbox`: the name of each command, and its body.
fn four(space_name: &str) -> [(&'static str, String); 4] {
    let b = addr_of(space_name, "adhoc-report", b().run_id);
    let needs_attention = addr_of(space_name, "wide", st(2).run_ref().run_id);
    let running = addr_of(space_name, "wide", st(1).run_ref().run_id);
    [
        ("run_start", named_body(space_name, "typed")),
        ("run_rerun", rerun_body(&b, "report")),
        ("run_resume", ref_of(&needs_attention)),
        ("run_cancel", ref_of(&running)),
    ]
}

#[test]
fn case_02_a_caller_without_the_level_member_is_answered_by_the_access_map() {
    let s = start(all());
    for (name, body) in four("sandbox") {
        // A user id that the seed does not have.
        for uid in [NOBODY, UID_ZERO] {
            assert_is(
                &format!("{name} by the user id {uid}"),
                &s.call(uid, name, &body),
                &no_user(uid),
            );
        }
        // No level in the space: `dave` has none anywhere, and `alice` none in `sandbox`.
        for uid in [DAVE, ALICE] {
            assert_is(
                &format!("{name} by the user id {uid}, which has no level in sandbox"),
                &s.call(uid, name, &body),
                &no_space("sandbox"),
            );
        }
        // A reader.
        assert_is(
            &format!("{name} by erin, a reader of sandbox"),
            &s.call(ERIN, name, &body),
            &low(name, "sandbox"),
        );
    }
    // A space that the seed does not have, with the message of a space that the caller does
    // not see: for a member of another space and for the administrator alike.
    for (name, body) in four("ghost") {
        for uid in [BOB, CAROL] {
            assert_is(
                &format!("{name} in the space ghost by the user id {uid}"),
                &s.call(uid, name, &body),
                &no_space("ghost"),
            );
        }
    }
    s.assert_unchanged();

    // A reader of a folder-managed space.
    let s = start(all().run(r_p()));
    assert_is(
        "run_cancel(bob, P), by a reader of team",
        &s.run_cancel(BOB, &p()),
        &low("run_cancel", "team"),
    );
    s.assert_unchanged();
}

#[test]
fn case_03_a_member_and_an_administrator_pass() {
    // A member of the space. The states are not compared in this case: the cases 6, 20, 26
    // and 30 compare them.
    let s = start(all());
    for (name, body) in four("sandbox") {
        assert_ok(&format!("{name} by bob"), &s.call(BOB, name, &body));
    }

    // The administrator, who has no grant in the space, and whose name is recorded.
    let s = start(all());
    let mut answers = Vec::new();
    for (name, body) in four("sandbox") {
        let answer = s.call(CAROL, name, &body);
        assert_ok(&format!("{name} by carol"), &answer);
        answers.push(answer);
    }
    assert_json(
        "run_start(carol, sandbox, typed)",
        &answers[0],
        &run_of(&with(&s_n4(), &[("started_by", BY_CAROL)])),
    );

    // A member of a folder-managed space.
    let s = start(all().run(r_p()));
    assert_ok("run_cancel(alice, P)", &s.run_cancel(ALICE, &p()));
}

#[test]
fn case_04_the_caller_is_decided_before_every_check_of_the_command() {
    let s = start(all());
    let finished = st(3).run_ref();
    let cancelled = st(5).run_ref();
    // Each of these names something that a check of the command itself would turn down.
    let requests: [(&str, String); 7] = [
        // A workflow that the space does not have.
        ("run_start", named_body("sandbox", "ghost")),
        // A parameter that the workflow does not declare.
        (
            "run_start",
            start_body("sandbox", "typed", r#"{"ghost":1}"#),
        ),
        // An address without a run.
        ("run_rerun", rerun_body(&none(), "only")),
        // A step that the workflow does not have.
        ("run_rerun", rerun_body(&b(), "ghost")),
        // A run that does not need attention.
        ("run_resume", ref_of(&finished)),
        // The unusable address.
        ("run_cancel", ref_of(&dead())),
        // A finished run.
        ("run_cancel", ref_of(&cancelled)),
    ];
    for (name, body) in &requests {
        assert_is(
            &format!("{name} with the body {body} by erin, a reader"),
            &s.call(ERIN, name, body),
            &low(name, "sandbox"),
        );
        assert_is(
            &format!("{name} with the body {body} by dave, who has no level"),
            &s.call(DAVE, name, body),
            &no_space("sandbox"),
        );
    }
    s.assert_unchanged();
}

/// Each body is answered with what `decode_request::<C>` says of it, with the status 400, to
/// a member of the space and to a user id that the seed does not have alike.
fn turned_down<C: Command>(s: &Started, bodies: &[&str]) {
    for body in bodies {
        let expected = refused::<C>(body);
        for uid in [BOB, NOBODY] {
            assert_is(
                &format!("{} with the body {body:?} by the user id {uid}", C::NAME),
                &s.call(uid, C::NAME, body),
                &expected,
            );
        }
    }
}

#[test]
fn case_05_a_body_that_is_no_request_is_answered_before_the_caller_is_looked_at() {
    let s = start(all());

    turned_down::<RunStartRequest>(
        &s,
        &[
            "[]",
            // Without a workflow.
            r#"{"space":"team"}"#,
            // Members of later features, and a member of another command.
            r#"{"space":"team","workflow":"portal-export","interval":{"start":"2026-12-24T02:00:00.000Z","end":"2026-12-25T02:00:00.000Z"}}"#,
            r#"{"space":"team","workflow":"portal-export","run_id":"2026-12-25T03-00-00Z_0000"}"#,
            r#"{"space":"team","workflow":"portal-export","from_step":"fetch"}"#,
            // Parameters that are no object of scalars by parameter name.
            r#"{"space":"team","workflow":"portal-export","params":null}"#,
            r#"{"space":"team","workflow":"portal-export","params":{"region":null}}"#,
            r#"{"space":"team","workflow":"portal-export","params":{"region":["us"]}}"#,
            r#"{"space":"team","workflow":"portal-export","params":{"region":{"is":"us"}}}"#,
            r#"{"space":"team","workflow":"portal-export","params":{"Region":"us"}}"#,
            r#"{"space":"team","workflow":"portal-export","params":{"":"us"}}"#,
            // A number that is none.
            r#"{"space":"sandbox","workflow":"typed","params":{"count":1e400}}"#,
        ],
    );
    turned_down::<RunRerunRequest>(
        &s,
        &[
            "[]",
            // Without a step.
            r#"{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-05T00-00-00Z_base"}"#,
            // A rerun carries no parameters.
            r#"{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-05T00-00-00Z_base","from_step":"report","params":{}}"#,
            // The key of a hook command is no step id.
            r#"{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-05T00-00-00Z_base","from_step":"on_failure.0"}"#,
            r#"{"space":"sandbox","workflow":"adhoc-report","run_id":"yesterday","from_step":"report"}"#,
        ],
    );
    let of_a_run = [
        "[]",
        // Without a run id.
        r#"{"space":"sandbox","workflow":"adhoc-report"}"#,
        // A member of another command.
        r#"{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-24T22-00-00Z_lost","step":"report"}"#,
        // A run id with colons.
        r#"{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-24T22:00:00Z_lost"}"#,
    ];
    turned_down::<RunResumeRequest>(&s, &of_a_run);
    turned_down::<RunCancelRequest>(&s, &of_a_run);

    s.assert_unchanged();
}
