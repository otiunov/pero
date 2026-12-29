//! Cases 22 to 33: `workflow_list`, `workflow_show` and `workflow_schema` in every cell of
//! their rows of the workflow table of 016 (specification, W1 to W6 and W10, with X3, X4
//! and G4).

use pero_api::server::workflow_schema_response;
use pero_contracts::ContentHash;
use pero_contracts::api::{
    WorkflowDetail, WorkflowListRequest, WorkflowSchemaRequest, WorkflowShowRequest,
    WorkflowSummary, decode_response, encode_response,
};

use crate::support::{
    A, ALICE, Answer, BOB, CAROL, DAVE, ERIN, FRANK, R, SPACES, USERS, assert_exactly, assert_is,
    base, base_level, inherit, list_of, more, no_space, no_workflow, only_dave, plain, recorded,
    show, space, start,
};
use crate::values::{
    D_ADHOC, D_PORTAL, D_PRUNE, D_TIDY, S_ADHOC, S_ADHOC_TEAM, S_PORTAL, S_PRUNE, S_TIDY, YM2, YM4,
    YML,
};

/// The detail that an answer with the status 200 holds.
#[track_caller]
fn detail_of(what: &str, answer: &Answer) -> WorkflowDetail {
    assert_eq!(answer.0, 200, "{what}: {}", show(answer));
    match decode_response::<WorkflowShowRequest>(answer.0, &answer.1) {
        Ok(detail) => detail,
        Err(error) => panic!("{what}: the answer is no detail of a workflow: {error}"),
    }
}

/// The three properties of 016, B23 that case 28 names: the hash of the text is the accepted
/// hash, the definition is what reading the text gives, and the summary names the workflow of
/// the file.
#[track_caller]
fn assert_fits_its_text(what: &str, detail: &WorkflowDetail) {
    assert_eq!(
        ContentHash::of(detail.yaml.as_bytes()),
        detail.summary.accepted.hash,
        "{what}"
    );
    let read = match pero_workflow::parse(&detail.yaml) {
        Ok(read) => read,
        Err(error) => panic!("{what}: the text of the answer does not read: {error}"),
    };
    assert_eq!(detail.definition, read, "{what}");
    assert_eq!(detail.summary.workflow, detail.definition.name, "{what}");
}

/// A summary of the test cases as a value.
fn summary(text: &str) -> WorkflowSummary {
    match serde_json::from_str(text) {
        Ok(summary) => summary,
        Err(error) => panic!("{text} is no summary of a workflow: {error}"),
    }
}

// ---------------------------------------------------------------------------------------
// workflow_list
// ---------------------------------------------------------------------------------------

#[test]
fn case_22_workflow_list_without_a_space_lists_every_space_of_the_caller() {
    let started = start(base());
    // The second text of 016, Ex18: by space and then by name.
    let expected = list_of(&[S_ADHOC, S_PRUNE, S_PORTAL]);

    let with_object = started.call(CAROL, "workflow_list", "{}");
    assert_exactly("workflow_list with {}", &with_object, &expected);
    let without_body = started.call(CAROL, "workflow_list", "");
    assert_is("workflow_list with no body", &without_body, &with_object);
    started.assert_unchanged();
}

#[test]
fn case_23_workflow_list_without_a_space_holds_nothing_of_another_space() {
    let started = start(base());
    let lists = [
        (BOB, list_of(&[S_ADHOC, S_PORTAL])),
        (ALICE, list_of(&[S_PORTAL])),
        (ERIN, list_of(&[S_ADHOC])),
    ];
    for (uid, expected) in lists {
        assert_exactly(
            &format!("workflow_list by the user id {uid}"),
            &started.call(uid, "workflow_list", "{}"),
            &expected,
        );
    }
    started.assert_unchanged();
}

#[test]
fn case_24_workflow_list_with_a_space_lists_that_space() {
    let started = start(base());
    let lists = [
        (ALICE, "team", list_of(&[S_PORTAL])),
        (BOB, "sandbox", list_of(&[S_ADHOC])),
        (CAROL, "team", list_of(&[S_PORTAL])),
    ];
    for (uid, name, expected) in lists {
        assert_exactly(
            &format!("workflow_list of {name} by the user id {uid}"),
            &started.call(uid, "workflow_list", &format!(r#"{{"space":"{name}"}}"#)),
            &expected,
        );
    }
    started.assert_unchanged();
}

#[test]
fn case_25_a_space_without_workflows_is_an_empty_list_and_never_not_found() {
    const NONE: &str = r#"{"workflows":[]}"#;

    let started = start(base());
    assert_exactly(
        "workflow_list of archive",
        &started.call(BOB, "workflow_list", r#"{"space":"archive"}"#),
        NONE,
    );
    started.assert_unchanged();

    let started = start(plain());
    assert_exactly(
        "workflow_list of plain",
        &started.call(CAROL, "workflow_list", r#"{"space":"plain"}"#),
        NONE,
    );
    assert_exactly(
        "workflow_list of a seed without workflows",
        &started.call(CAROL, "workflow_list", "{}"),
        NONE,
    );
    started.assert_unchanged();
}

#[test]
fn case_26_the_list_is_ordered_by_space_and_then_by_name() {
    let started = start(more());
    // A workflow of the same name in two spaces is listed twice.
    assert_exactly(
        "workflow_list of every space",
        &started.call(CAROL, "workflow_list", "{}"),
        &list_of(&[S_ADHOC, S_PRUNE, S_ADHOC_TEAM, S_PORTAL, S_TIDY]),
    );
    assert_exactly(
        "workflow_list of team",
        &started.call(ALICE, "workflow_list", r#"{"space":"team"}"#),
        &list_of(&[S_ADHOC_TEAM, S_PORTAL, S_TIDY]),
    );
    assert_exactly(
        "workflow_list of sandbox",
        &started.call(BOB, "workflow_list", r#"{"space":"sandbox"}"#),
        &list_of(&[S_ADHOC]),
    );
    started.assert_unchanged();
}

#[test]
fn case_27_workflow_list_is_a_success_or_a_hidden_space_for_every_caller() {
    let started = start(more());
    for (uid, user) in USERS {
        let mut requests = vec![(None, "{}".to_owned())];
        for name in SPACES {
            requests.push((Some(name), format!(r#"{{"space":"{name}"}}"#)));
        }
        for (named, body) in requests {
            let what = format!("workflow_list with {body} by {user}");
            let answer = started.call(uid, "workflow_list", &body);
            assert!(
                answer.0 != 409 && answer.0 != 422,
                "{what}: {}",
                show(&answer)
            );
            if let Some(name) = named
                && base_level(uid, name).is_none()
            {
                assert_is(&what, &answer, &no_space(name));
                continue;
            }
            assert_eq!(answer.0, 200, "{what}: {}", show(&answer));
            let list = match decode_response::<WorkflowListRequest>(answer.0, &answer.1) {
                Ok(list) => list,
                Err(error) => panic!("{what}: the answer is no list of workflows: {error}"),
            };
            for entry in &list.workflows {
                assert!(
                    base_level(uid, entry.space.as_str()).is_some(),
                    "{what}: the answer holds a workflow of the space {}",
                    entry.space
                );
            }
        }
    }
    started.assert_unchanged();
}

// ---------------------------------------------------------------------------------------
// workflow_show
// ---------------------------------------------------------------------------------------

#[test]
fn case_28_workflow_show_answers_the_record_the_definition_and_the_text() {
    let started = start(base());
    // The first value of 016, Ex16.
    let answer = started.call(BOB, "workflow_show", R);
    assert_exactly("workflow_show of portal-export by bob", &answer, D_PORTAL);

    let detail = detail_of("workflow_show of portal-export", &answer);
    assert_fits_its_text("portal-export", &detail);
    assert_eq!(detail.yaml, YML);

    for uid in [ALICE, CAROL] {
        assert_is(
            &format!("workflow_show of portal-export by the user id {uid}"),
            &started.call(uid, "workflow_show", R),
            &answer,
        );
    }
    started.assert_unchanged();
}

#[test]
fn case_29_workflow_show_of_an_applied_and_of_a_built_in_workflow() {
    let started = start(base());
    let answer = started.call(BOB, "workflow_show", A);
    assert_exactly("workflow_show of adhoc-report by bob", &answer, D_ADHOC);
    assert_is(
        "workflow_show of adhoc-report by erin",
        &started.call(ERIN, "workflow_show", A),
        &answer,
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
    started.assert_unchanged();
}

#[test]
fn case_30_the_text_is_kept_byte_for_byte_and_the_workflow_is_the_one_of_the_space() {
    let started = start(more());

    let answer = started.call(
        BOB,
        "workflow_show",
        r#"{"space":"team","workflow":"tidy"}"#,
    );
    assert_exactly("workflow_show of tidy", &answer, D_TIDY);
    let detail = detail_of("workflow_show of tidy", &answer);
    // The text keeps its comments and its characters outside ASCII; the definition is what
    // was read, without the comment of the line.
    assert_eq!(detail.yaml, YM4);
    assert_eq!(
        detail.definition.steps[0].run,
        "find /srv/share -mtime +30 -delete"
    );

    // The workflow of `team`, not the one of the same name in `sandbox`.
    let answer = started.call(
        BOB,
        "workflow_show",
        r#"{"space":"team","workflow":"adhoc-report"}"#,
    );
    let detail = detail_of("workflow_show of adhoc-report in team", &answer);
    assert_eq!(detail.summary, summary(S_ADHOC_TEAM));
    assert_eq!(detail.yaml, YM2);
    started.assert_unchanged();
}

#[test]
fn case_31_workflow_show_of_a_workflow_that_the_space_does_not_have_is_not_found() {
    let started = start(base());
    let missing = [
        (ALICE, "team", "nope"),
        // The workflow exists in `sandbox` only.
        (ALICE, "team", "adhoc-report"),
        (BOB, "archive", "portal-export"),
    ];
    for (uid, name, workflow) in missing {
        assert_is(
            &format!("workflow_show of {workflow} in {name}"),
            &started.call(
                uid,
                "workflow_show",
                &format!(r#"{{"space":"{name}","workflow":"{workflow}"}}"#),
            ),
            &no_workflow(workflow, name),
        );
    }
    started.assert_unchanged();
}

#[test]
fn case_32_workflow_show_answers_alike_for_every_state_of_a_workflow() {
    const TIDY: &str = r#"{"space":"team","workflow":"tidy"}"#;

    let started = start(more());
    // A paused workflow, one without a schedule, one whose schedule is switched off, a
    // folder-managed and an API-managed space.
    let all = [
        ("sandbox", "adhoc-report"),
        ("system", "prune"),
        ("team", "adhoc-report"),
        ("team", "portal-export"),
        ("team", "tidy"),
    ];
    for (name, workflow) in all {
        let what = format!("workflow_show of {workflow} in {name}");
        let answer = started.call(
            CAROL,
            "workflow_show",
            &format!(r#"{{"space":"{name}","workflow":"{workflow}"}}"#),
        );
        let detail = detail_of(&what, &answer);
        assert_fits_its_text(&what, &detail);
        assert_eq!(detail.summary.space, space(name), "{what}");
    }
    started.assert_unchanged();

    let before = detail_of(
        "workflow_show of tidy before the pause",
        &started.call(CAROL, "workflow_show", TIDY),
    );
    assert!(!before.summary.schedule.paused);

    started.at(3);
    let paused = started.call(CAROL, "workflow_pause", TIDY);
    assert_eq!(paused.0, 200, "{}", show(&paused));

    let after = detail_of(
        "workflow_show of tidy after the pause",
        &started.call(CAROL, "workflow_show", TIDY),
    );
    assert!(after.summary.schedule.paused);
    assert_eq!(after.definition, before.definition);
    assert_eq!(after.yaml, before.yaml);

    started.assert_state(&more().paused(recorded("team", "tidy", true, 3, "carol")));
}

// ---------------------------------------------------------------------------------------
// workflow_schema
// ---------------------------------------------------------------------------------------

#[test]
fn case_33_workflow_schema_is_the_same_answer_for_every_caller_and_every_seed() {
    // The status 200 and the bytes of `{"schema":…}`: never 404, 409 or 422.
    let expected = encode_response::<WorkflowSchemaRequest>(&Ok(workflow_schema_response()));
    assert_eq!(expected.0, 200);

    let started = start(base());
    for (uid, user) in USERS {
        for body in ["{}", ""] {
            assert_is(
                &format!("workflow_schema with the body {body:?} by {user}"),
                &started.call(uid, "workflow_schema", body),
                &expected,
            );
        }
    }
    started.assert_unchanged();

    let started = start(only_dave());
    assert_is(
        "workflow_schema of a seed with one user",
        &started.call(DAVE, "workflow_schema", "{}"),
        &expected,
    );
    started.assert_unchanged();

    let started = start(inherit());
    assert_is(
        "workflow_schema of INHERIT by frank",
        &started.call(FRANK, "workflow_schema", "{}"),
        &expected,
    );
    started.assert_unchanged();
}
