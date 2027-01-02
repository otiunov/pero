//! Cases 64 to 67: the bridge against the stub engine (specification, TR1, TR2, TR5, TC5, D7,
//! DV1 to DV3, ID1 and ID2).
//!
//! What the bridge passes on is compared with what the same server answers to the same
//! request of the test itself (`On::direct`): no text of the stub is a literal here. Two cases
//! read a member of an answer of the stub: case 66 reads the code of an error where the
//! contracts fix it, and case 67 reads who accepted a version and through what, which 016
//! defines.

use pero_acceptance::t0;
use pero_api::stub::Seed;
use pero_contracts::api::{
    AccessLevel, Command, DaemonStatusRequest, ManagedBy, RunListRequest, RunStartRequest,
    SecretNamesRequest, SpaceVarsRequest, WorkflowApplyRequest, WorkflowListRequest,
    WorkflowSchemaRequest, WorkflowShowRequest, decode_response,
};
use pero_contracts::state::{AcceptedThrough, AcceptedWorkflow, Actor};
use pero_contracts::workflow::{SecretName, VarName};
use pero_contracts::{ContentHash, FormatVersion, SpaceName, WorkflowName};
use pero_platform::current_uid;
use serde_json::{Value, json};

use crate::support::{
    OTHER_VERSION, On, bad, call_with, good, listed, note_text, noted, req, res, stub,
};

/// `HELLO`: the text of 020. It names no working directory, no secret, no variable, no pool
/// and no zone.
const HELLO: &str = "format: 1\nname: hello\nsteps:\n  - id: hello\n    run: echo hello > hello.txt\n    timeout: 1m\n";

/// `F`: the file of the record of `hello`. Every path is a text: the stub reads no file.
const F: &str = "/srv/pero/spaces/team/portal/pero/hello.yaml";

fn space(name: &str) -> SpaceName {
    SpaceName::new(name).unwrap()
}

/// `rec("team", "hello", 1, HELLO, F)` of the test cases: the record of a version that
/// `tester` accepted through a reload, with the file `F` and the root of its source.
fn hello_record() -> AcceptedWorkflow {
    let root = match F.strip_suffix("/pero/hello.yaml") {
        Some(root) => root,
        None => panic!("{F} is no workflow file of a source"),
    };
    AcceptedWorkflow {
        format: FormatVersion::V1,
        space: space("team"),
        workflow: WorkflowName::new("hello").unwrap(),
        version: 1,
        hash: ContentHash::of(HELLO.as_bytes()),
        accepted_at: t0(),
        accepted_by: Actor::User {
            name: "tester".to_owned(),
        },
        through: AcceptedThrough::Reload,
        source_root: Some(root.to_owned()),
        source_file: Some(F.to_owned()),
    }
}

/// `BASE` of the test cases, with this level of `tester` in `team`: the user of the test
/// itself under the name `tester`; `team`, folder-managed; `sandbox`, API-managed, in which
/// `tester` is a member; the workflow `hello` of `team`; one secret name and one variable of
/// `team`. The name of the secret is made up, and no test has a value of it.
fn base_with(team_level: AccessLevel) -> Seed {
    let team = space("team");
    let sandbox = space("sandbox");
    Seed::new()
        .user(current_uid(), "tester")
        .space(&team, ManagedBy::Folder)
        .grant(&team, "tester", team_level)
        .space(&sandbox, ManagedBy::Api)
        .grant(&sandbox, "tester", AccessLevel::Member)
        .workflow(hello_record(), HELLO)
        .secret(&team, SecretName::new("REPORT_KEY").unwrap())
        .var(&team, VarName::new("REGION").unwrap(), "eu")
}

/// `BASE`: `tester` is a member of `team`.
fn base() -> Seed {
    base_with(AccessLevel::Member)
}

/// The body of `direct(name, J)` as a text, whose status is 200.
#[track_caller]
fn direct_success(on: &On, name: &str, args: &Value) -> String {
    let answer = on.direct(name, args);
    let body = String::from_utf8(answer.body).unwrap();
    assert_eq!(answer.status, 200, "{name} is answered with {body}");
    body
}

/// The body of `direct(name, J)` as a text, whose status is not 200.
#[track_caller]
fn direct_failure(on: &On, name: &str, args: &Value) -> String {
    let answer = on.direct(name, args);
    let body = String::from_utf8(answer.body).unwrap();
    assert_ne!(answer.status, 200, "{name} is answered with {body}");
    body
}

/// The text of the first entry of `content` of the result of this message.
#[track_caller]
fn text_of(message: &Value) -> &str {
    match message["result"]["content"][0]["text"].as_str() {
        Some(text) => text,
        None => panic!("the result has no text: {message}"),
    }
}

/// The text reads as the answer of the command `C`, whose name is this one.
#[track_caller]
fn reads<C: Command>(name: &str, text: &str) -> C::Response {
    assert_eq!(C::NAME, name);
    match decode_response::<C>(200, text.as_bytes()) {
        Ok(answer) => answer,
        Err(error) => panic!("the text {text:?} does not read as the answer of {name}: {error}"),
    }
}

/// A pair `(name, J)` of case 64, with the check that a text reads as the answer of the
/// command of that name.
type Pair = (&'static str, Value, fn(&str, &str));

#[tokio::test(flavor = "local")]
async fn case_64_what_a_read_only_tool_passes_on_is_what_the_daemon_answers() {
    let on = stub(base());
    let team = json!({ "space": "team" });
    let pairs: [Pair; 7] = [
        ("daemon_status", json!({}), |name, text| {
            reads::<DaemonStatusRequest>(name, text);
        }),
        ("workflow_list", team.clone(), |name, text| {
            reads::<WorkflowListRequest>(name, text);
        }),
        (
            "workflow_show",
            json!({ "space": "team", "workflow": "hello" }),
            |name, text| {
                reads::<WorkflowShowRequest>(name, text);
            },
        ),
        ("workflow_schema", json!({}), |name, text| {
            reads::<WorkflowSchemaRequest>(name, text);
        }),
        ("secret_names", team.clone(), |name, text| {
            reads::<SecretNamesRequest>(name, text);
        }),
        ("space_vars", team.clone(), |name, text| {
            reads::<SpaceVarsRequest>(name, text);
        }),
        ("run_list", json!({}), |name, text| {
            reads::<RunListRequest>(name, text);
        }),
    ];
    let mut messages = Vec::new();
    let mut expected = Vec::new();
    for (id, (name, args, _)) in (1..).zip(&pairs) {
        let body = direct_success(&on, name, args);
        messages.push(call_with(id, name, args.clone()));
        expected.push(res(id, good(&body)));
    }

    let talked = on.talk(&messages).await;

    talked.assert_answers(&expected);
    for (message, (name, _, reads)) in talked.messages().iter().zip(&pairs) {
        reads(name, text_of(message));
    }
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_65_a_start_and_the_run_behind_it() {
    let on = stub(base());

    let talked = on
        .talk(&[call_with(
            1,
            "run_start",
            json!({ "space": "team", "workflow": "hello" }),
        )])
        .await;

    // One result with `isError` false whose text reads as a `RunResponse`.
    let written = talked.written(1);
    assert_eq!(
        written[0]["result"]["isError"],
        json!(false),
        "{}",
        written[0]
    );
    let text = text_of(&written[0]);
    let started = reads::<RunStartRequest>("run_start", text);
    // The whole message: the structured content is what the text reads as (TR5).
    assert_eq!(written[0], res(1, good(text)));

    // A second bridge on the same daemon shows the run.
    let args = json!({ "space": "team", "workflow": "hello", "run_id": started.run.run_id });
    let shown = direct_success(&on, "run_show", &args);

    let talked = on.talk(&[call_with(2, "run_show", args)]).await;

    talked.assert_answers(&[res(2, good(&shown))]);
    on.stop();
}

/// The call of case 66: `d` is made first, its status is not 200, and the answer of
/// `call(1, name, J)` is `res(1, BAD(the body of d))` with these notes of DV2 behind it.
/// Returns the body of `d` as a value.
async fn assert_passed_on(on: &On, name: &str, args: Value, notes: &[String]) -> Value {
    let body = direct_failure(on, name, &args);
    let mut result = bad(&body);
    for note in notes {
        result = noted(result, note);
    }

    let talked = on.talk(&[call_with(1, name, args)]).await;

    talked.assert_answers(&[res(1, result)]);
    serde_json::from_str(&body).unwrap()
}

#[tokio::test(flavor = "local")]
async fn case_66_form_a_a_start_of_a_workflow_that_does_not_exist() {
    let on = stub(base());

    assert_passed_on(
        &on,
        "run_start",
        json!({ "space": "team", "workflow": "ghost" }),
        &[],
    )
    .await;
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_66_form_b_a_start_by_a_reader_is_forbidden_and_the_tool_is_still_listed() {
    let on = stub(base_with(AccessLevel::Reader));

    let body = assert_passed_on(
        &on,
        "run_start",
        json!({ "space": "team", "workflow": "hello" }),
        &[],
    )
    .await;
    assert_eq!(body["error"]["code"], json!("forbidden"), "{body}");

    // ID2: the list of tools is not cut to the level of the caller.
    let talked = on.talk(&[req(2, "tools/list")]).await;
    talked.assert_answers(&[res(2, listed())]);
    let written = talked.messages();
    let tools = written[0]["result"]["tools"].as_array().unwrap();
    assert!(tools.iter().any(|tool| tool["name"] == "run_start"));
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_66_form_c_a_caller_that_the_daemon_does_not_know() {
    // The seed has no user.
    let on = stub(Seed::new());

    assert_passed_on(&on, "daemon_status", json!({}), &[]).await;
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_66_form_d_a_request_that_does_not_read_from_a_daemon_of_this_version() {
    let on = stub(base());

    // One entry in `content`: the stub names the version of this pero.
    let body = assert_passed_on(&on, "run_show", json!({}), &[]).await;
    assert_eq!(body["error"]["code"], json!("bad_request"), "{body}");
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_66_form_e_a_request_that_does_not_read_from_a_daemon_of_another_version() {
    let on = stub(base().version(OTHER_VERSION));

    // The second entry of case 56.
    assert_passed_on(&on, "run_show", json!({}), &[note_text(OTHER_VERSION)]).await;
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_67_the_record_of_a_change_names_the_user_of_the_process_that_ran_the_bridge() {
    let on = stub(base());
    let tester = Actor::User {
        name: "tester".to_owned(),
    };

    let talked = on
        .talk(&[call_with(
            1,
            "workflow_apply",
            json!({ "space": "sandbox", "yaml": HELLO }),
        )])
        .await;

    // A result with `isError` false whose text reads as a `WorkflowApplyResponse`.
    let written = talked.written(1);
    assert_eq!(
        written[0]["result"]["isError"],
        json!(false),
        "{}",
        written[0]
    );
    let applied = reads::<WorkflowApplyRequest>("workflow_apply", text_of(&written[0]));
    assert_eq!(applied.accepted.accepted_by, tester);
    assert_eq!(applied.accepted.through, AcceptedThrough::Apply);

    // The daemon shows the same to a request of the test itself.
    let shown = direct_success(
        &on,
        "workflow_show",
        &json!({ "space": "sandbox", "workflow": "hello" }),
    );
    let detail = reads::<WorkflowShowRequest>("workflow_show", &shown);
    assert_eq!(detail.summary.accepted.accepted_by, tester);
    on.stop();
}
