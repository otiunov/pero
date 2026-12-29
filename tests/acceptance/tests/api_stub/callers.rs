//! Cases 15 to 21: who calls, what a caller sees and the order of the checks (specification,
//! X1 to X4 and G2, with G3).

use pero_api::server::workflow_schema_response;
use pero_contracts::api::{WorkflowSchemaRequest, encode_response};

use crate::support::{
    A, ALICE, BOB, CAROL, DAVE, ERIN, NOBODY, R, ROOT, SERVED, assert_exactly, assert_is,
    assert_json, base, json, list_of, low, no_space, no_user, not_an_object, start,
};
use crate::values::{D_PRUNE, S_PRUNE, ST_DAVE};

/// The six commands that can name a space, each with the request of case 17 for the space.
fn requests_for(space: &str) -> [(&'static str, String); 6] {
    let only = format!(r#"{{"space":"{space}"}}"#);
    let with_workflow = format!(r#"{{"space":"{space}","workflow":"portal-export"}}"#);
    [
        ("workflow_list", only.clone()),
        ("workflow_show", with_workflow.clone()),
        ("workflow_pause", with_workflow.clone()),
        ("workflow_resume", with_workflow),
        ("secret_names", only.clone()),
        ("space_vars", only),
    ]
}

#[test]
fn case_15_a_user_id_that_the_seed_does_not_have_is_nobody() {
    let started = start(base());
    for (name, body) in SERVED {
        // 1999 is no user of the seed, and neither is 0: no user id is special.
        for uid in [NOBODY, ROOT] {
            assert_is(
                &format!("{name} by the user id {uid}"),
                &started.call(uid, name, body),
                &no_user(uid),
            );
        }
    }
    started.assert_unchanged();
}

#[test]
fn case_16_the_request_is_read_before_the_caller_is_looked_at() {
    let started = start(base());
    for (name, _) in SERVED {
        assert_is(
            name,
            &started.call(NOBODY, name, "[]"),
            &not_an_object(name),
        );
    }
    started.assert_unchanged();
}

#[test]
fn case_17_a_space_without_a_level_and_a_space_that_does_not_exist_answer_alike() {
    let started = start(base());
    let pairs = [
        // A child of a space in which she is a member.
        (ALICE, "sandbox"),
        (ALICE, "system"),
        // `nowhere` is a space that no seed has.
        (ALICE, "nowhere"),
        (DAVE, "team"),
        (DAVE, "nowhere"),
        // The parent of the space in which she is a reader.
        (ERIN, "team"),
        (BOB, "system"),
        // An administrator has every space of the seed, and no other (design review 1,
        // finding 5; X2 and X3).
        (CAROL, "nowhere"),
    ];
    for (uid, space) in pairs {
        for (name, body) in requests_for(space) {
            assert_is(
                &format!("{name} of {space} by the user id {uid}"),
                &started.call(uid, name, &body),
                &no_space(space),
            );
        }
    }
    started.assert_unchanged();
}

#[test]
fn case_18_a_reader_may_not_pause_and_may_not_resume() {
    let started = start(base());
    for name in ["workflow_pause", "workflow_resume"] {
        assert_is(
            &format!("{name} of team by bob"),
            &started.call(BOB, name, R),
            &low(name, "team", "reader"),
        );
        assert_is(
            &format!("{name} of sandbox by erin"),
            &started.call(ERIN, name, A),
            &low(name, "sandbox", "reader"),
        );
    }
    started.assert_unchanged();
}

#[test]
fn case_19_the_first_failing_check_answers() {
    let started = start(base());

    // The level before the workflow.
    assert_is(
        "workflow_pause of a missing workflow by a reader",
        &started.call(
            BOB,
            "workflow_pause",
            r#"{"space":"team","workflow":"nope"}"#,
        ),
        &low("workflow_pause", "team", "reader"),
    );
    // The space before the workflow.
    assert_is(
        "workflow_show of a missing workflow in a space without a level",
        &started.call(
            DAVE,
            "workflow_show",
            r#"{"space":"team","workflow":"nope"}"#,
        ),
        &no_space("team"),
    );
    // The caller before the space.
    assert_is(
        "workflow_show of a missing space by nobody",
        &started.call(
            NOBODY,
            "workflow_show",
            r#"{"space":"nowhere","workflow":"nope"}"#,
        ),
        &no_user(NOBODY),
    );
    started.assert_unchanged();
}

#[test]
fn case_20_an_administrator_has_every_space_without_a_grant() {
    let started = start(base());
    const SYSTEM: &str = r#"{"space":"system"}"#;

    assert_json(
        "workflow_list of system",
        &started.call(CAROL, "workflow_list", SYSTEM),
        &json(&list_of(&[S_PRUNE])),
    );
    assert_exactly(
        "workflow_show of prune",
        &started.call(
            CAROL,
            "workflow_show",
            r#"{"space":"system","workflow":"prune"}"#,
        ),
        D_PRUNE,
    );
    assert_exactly(
        "secret_names of system",
        &started.call(CAROL, "secret_names", SYSTEM),
        r#"{"space":"system","secrets":[]}"#,
    );
    assert_exactly(
        "space_vars of system",
        &started.call(CAROL, "space_vars", SYSTEM),
        r#"{"space":"system","vars":{}}"#,
    );
    started.assert_unchanged();
}

#[test]
fn case_21_a_caller_with_a_level_in_no_space_gets_what_a_daemon_without_spaces_gives() {
    let started = start(base());

    assert_exactly(
        "workflow_list",
        &started.call(DAVE, "workflow_list", "{}"),
        r#"{"workflows":[]}"#,
    );
    assert_exactly(
        "daemon_status",
        &started.call(DAVE, "daemon_status", "{}"),
        ST_DAVE,
    );
    // The schema belongs to no space, so it is the one of every caller (W6).
    assert_is(
        "workflow_schema",
        &started.call(DAVE, "workflow_schema", "{}"),
        &encode_response::<WorkflowSchemaRequest>(&Ok(workflow_schema_response())),
    );
    started.assert_unchanged();
}
