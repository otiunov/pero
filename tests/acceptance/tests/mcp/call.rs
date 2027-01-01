//! Cases 44 to 52: the call of a tool (specification, TC1 to TC6, TR1, TR5, D4 and D11).
//!
//! Every command of the table is a tool, the arguments of a call are the body of one request,
//! and the answer of the daemon is passed on as it is. One test is not a case of the list:
//! the form that finding F9 of design review 1 gives for case 47, a modern call that fails
//! one of the three checks.

use pero_contracts::api::{COMMANDS, MAX_REQUEST_BYTES};
use serde_json::{Value, json};

use crate::support::{
    Canned, E_ARGUMENTS, E_NAME, On, call, call_with, canned, err, fail, good, mcall_with,
    mreq_with, req, req_with, res, unknown_tool,
};

/// The server of case 45.
fn status_server() -> On {
    canned(Canned::new().answer("daemon_status", 200, "{}"))
}

#[tokio::test(flavor = "local")]
async fn case_44_every_command_of_the_table_is_a_tool_that_sends_its_arguments() {
    let body_of = |name: &str| format!(r#"{{"tool":"{name}","n":1}}"#);
    let args_of = |name: &str| {
        json!({
            "k": name,
            "nested": { "a": [1, 2.5, "x", null, true] },
            "z": "\u{e9}",
        })
    };
    let mut dispatch = Canned::new();
    for info in COMMANDS {
        dispatch = dispatch.answer(info.name, 200, body_of(info.name));
    }
    let on = canned(dispatch);
    let mut messages = Vec::new();
    let mut expected = Vec::new();
    let mut requests = Vec::new();
    for (id, info) in (1..).zip(COMMANDS) {
        messages.push(call_with(id, info.name, args_of(info.name)));
        expected.push(res(id, good(&body_of(info.name))));
        requests.push((info.name, args_of(info.name)));
    }

    let talked = on.talk(&messages).await;

    talked.assert_answers(&expected);
    on.assert_requests(&requests);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_45_arguments_that_are_not_there_are_the_empty_object() {
    let on = status_server();

    let talked = on
        .talk(&[
            call(1, "daemon_status"),
            req_with(
                2,
                "tools/call",
                json!({ "name": "daemon_status", "arguments": null }),
            ),
            call_with(3, "daemon_status", json!({})),
        ])
        .await;

    talked.assert_answers(&[res(1, good("{}")), res(2, good("{}")), res(3, good("{}"))]);
    on.assert_requests(&[
        ("daemon_status", json!({})),
        ("daemon_status", json!({})),
        ("daemon_status", json!({})),
    ]);
    // TC3 and TC5: the body of each request is the empty object as `serde_json` writes it,
    // the two bytes `{}`, and not a body without a byte.
    let calls = on.calls();
    assert_eq!(calls.len(), 3, "the requests that the server got");
    for (name, body) in &calls {
        assert_eq!(body.as_slice(), b"{}".as_slice(), "the body of {name}");
    }
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_46_arguments_that_are_no_object_are_refused_and_nothing_is_sent() {
    let on = status_server();
    let mut messages = Vec::new();
    let mut expected = Vec::new();
    for (id, arguments) in (1..).zip([json!([]), json!("x"), json!(7), json!(true)]) {
        messages.push(call_with(id, "daemon_status", arguments));
        expected.push(err(id, E_ARGUMENTS));
    }

    let talked = on.talk(&messages).await;

    talked.assert_answers(&expected);
    on.assert_requests(&[]);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_47_form_a_a_name_that_is_no_string_or_is_not_there() {
    let on = status_server();

    let talked = on
        .talk(&[
            req(1, "tools/call"),
            req_with(2, "tools/call", json!({})),
            req_with(3, "tools/call", json!({ "name": 7 })),
            req_with(4, "tools/call", json!({ "name": null })),
            req_with(5, "tools/call", json!({ "name": ["run_start"] })),
        ])
        .await;

    talked.assert_answers(&[
        err(1, E_NAME),
        err(2, E_NAME),
        err(3, E_NAME),
        err(4, E_NAME),
        err(5, E_NAME),
    ]);
    on.assert_requests(&[]);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_47_form_b_a_name_that_is_not_exactly_the_name_of_a_command() {
    let on = status_server();
    let names = [
        "nope",
        "Run_Start",
        "run_start ",
        "../run_start",
        "v1/run_start",
        "",
    ];
    let mut messages = Vec::new();
    let mut expected = Vec::new();
    for (id, name) in (1..).zip(names) {
        messages.push(call(id, name));
        expected.push(unknown_tool(id, name));
    }

    let talked = on.talk(&messages).await;

    talked.assert_answers(&expected);
    on.assert_requests(&[]);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_47_form_c_an_unknown_name_is_shown_by_its_first_128_characters() {
    let on = status_server();

    let talked = on
        .talk(&[call(1, &"x".repeat(200)), call(2, &"\u{e9}".repeat(130))])
        .await;

    talked.assert_answers(&[
        unknown_tool(1, &"x".repeat(128)),
        unknown_tool(2, &"\u{e9}".repeat(128)),
    ]);
    on.assert_requests(&[]);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_47_form_d_the_name_is_checked_before_the_arguments() {
    let on = status_server();

    let talked = on
        .talk(&[
            req_with(1, "tools/call", json!({ "name": "nope", "arguments": [] })),
            req_with(2, "tools/call", json!({ "name": 7, "arguments": [] })),
        ])
        .await;

    talked.assert_answers(&[unknown_tool(1, "nope"), err(2, E_NAME)]);
    on.assert_requests(&[]);
    on.stop();
}

/// Design review 1, F9: “No case sends a modern `tools/call` that ends in `E_NAME`, `E_TOOL`
/// or `E_ARGUMENTS`; case 47 is legacy throughout. The form of an error is the same in both
/// eras, so one line in case 47 is enough.” The form follows from ER2, ER3 and TC1 to TC4.
#[tokio::test(flavor = "local")]
async fn case_47_form_e_review_f9_a_modern_call_fails_the_same_three_checks() {
    let on = status_server();

    let talked = on
        .talk(&[
            mreq_with(1, "tools/call", json!({ "name": 7 })),
            mcall_with(2, "nope", json!({})),
            mcall_with(3, "daemon_status", json!([])),
        ])
        .await;

    talked.assert_answers(&[err(1, E_NAME), unknown_tool(2, "nope"), err(3, E_ARGUMENTS)]);
    on.assert_requests(&[]);
    on.stop();
}

/// `RAW` of case 48. The body has spaces that a writer would leave out, members that are not
/// in the order of the alphabet, a real line feed between two members, two escapes inside a
/// text, the raw characters U+00E9 and U+2028 in it, and two numbers that another writer
/// would write differently.
const RAW: &str = "{ \"b\" : 1.50,\n \"a\" : \"x\\u001b[31m\\nlin\u{e9}\u{2028}\" , \"c\":1e2 }";

#[tokio::test(flavor = "local")]
async fn case_48_the_text_of_an_answer_is_the_body_character_for_character() {
    let on = canned(Canned::new().answer("run_show", 200, RAW));

    let talked = on.talk(&[call_with(1, "run_show", json!({}))]).await;

    let written = talked.written(1);
    let result = &written[0]["result"];
    let content = match result["content"].as_array() {
        Some(content) => content,
        None => panic!("the result has no list `content`: {result}"),
    };
    assert_eq!(content.len(), 1, "{result}");
    assert_eq!(content[0]["text"].as_str(), Some(RAW));
    assert_eq!(
        result["structuredContent"],
        serde_json::from_str::<Value>(RAW).unwrap()
    );
    assert_eq!(result["isError"], json!(false));
    // The whole message: the result has no other member (5.4).
    assert_eq!(written[0], res(1, good(RAW)));
    on.stop();
}

/// `ENDS` of the second form of case 48: one space, the object and one line feed, ten bytes.
const ENDS: &str = " {\"ok\":1}\n";

/// The ruling on the acceptance tests in design review 1, section D: TR5 says byte for byte,
/// and no body of a case begins or ends with white space. This one has white space at both
/// ends, so a bridge that trims one end fails too.
#[tokio::test(flavor = "local")]
async fn case_48_form_b_the_white_space_at_the_ends_of_a_body_stays_in_the_text() {
    let on = canned(Canned::new().answer("run_show", 200, ENDS));

    let talked = on.talk(&[call_with(1, "run_show", json!({}))]).await;

    let written = talked.written(1);
    let result = &written[0]["result"];
    let content = match result["content"].as_array() {
        Some(content) => content,
        None => panic!("the result has no list `content`: {result}"),
    };
    assert_eq!(content.len(), 1, "{result}");
    assert_eq!(content[0]["text"].as_str(), Some(ENDS));
    assert_eq!(written[0], res(1, good(ENDS)));
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_49_an_entry_without_a_file_has_no_such_member() {
    let body = r#"{"files":[{"space":"team","outcome":"rejected","findings":[]}]}"#;
    let on = canned(Canned::new().answer("daemon_reload", 200, body));

    let talked = on.talk(&[call_with(1, "daemon_reload", json!({}))]).await;

    talked.assert_answers(&[res(1, good(body))]);
    let written = talked.messages();
    let entry = &written[0]["result"]["structuredContent"]["files"][0];
    let mut members: Vec<&str> = match entry.as_object() {
        Some(entry) => entry.keys().map(String::as_str).collect(),
        None => panic!("the entry is no object: {entry}"),
    };
    members.sort_unstable();
    assert_eq!(members, ["findings", "outcome", "space"]);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_50_an_answer_of_three_mebibytes_is_one_write() {
    let body = format!(r#"{{"text":"{}"}}"#, "a".repeat(3_145_728));
    let on = canned(Canned::new().answer("run_log", 200, body.clone()));

    let talked = on.talk(&[call_with(1, "run_log", json!({}))]).await;

    talked.assert_answers(&[res(1, good(&body))]);
    on.stop();
}

/// `A(k)` of case 51.
fn check_arguments(k: usize) -> Value {
    json!({ "space": "team", "yaml": "a".repeat(k) })
}

#[tokio::test(flavor = "local")]
async fn case_51_arguments_of_the_largest_request_are_sent_and_one_byte_more_is_not() {
    let max = MAX_REQUEST_BYTES;
    assert_eq!(max, 1_048_576);
    // `k0`: the `k` for which `serde_json::to_vec(&A(k))` has exactly `MAX` bytes.
    let k0 = max - serde_json::to_vec(&check_arguments(0)).unwrap().len();
    assert_eq!(serde_json::to_vec(&check_arguments(k0)).unwrap().len(), max);
    assert_eq!(
        serde_json::to_vec(&check_arguments(k0 + 1)).unwrap().len(),
        max + 1
    );
    let on = canned(Canned::new().answer("workflow_check", 200, r#"{"ok":true}"#));

    let talked = on
        .talk(&[
            call_with(1, "workflow_check", check_arguments(k0)),
            call_with(2, "workflow_check", check_arguments(k0 + 1)),
        ])
        .await;

    talked.assert_answers(&[
        res(1, good(r#"{"ok":true}"#)),
        res(
            2,
            fail(
                "the request of workflow_check has 1048577 bytes, more than the 1048576 that a request may have",
            ),
        ),
    ]);
    let calls = on.calls();
    assert_eq!(calls.len(), 1, "the requests that the server got");
    assert_eq!(calls[0].0, "workflow_check");
    assert_eq!(calls[0].1.len(), max);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_52_the_bridge_does_not_follow_a_log_by_itself() {
    let body = r#"{"attempt":1,"entries":[],"next":"120","more":false,"ended":false}"#;
    let on = canned(Canned::new().answer("run_log", 200, body));
    let args = json!({
        "space": "team",
        "workflow": "hello",
        "run_id": "2026-12-25T03-00-00Z_k7f2",
        "step": "hello",
        "attempt": 1,
        "after": "100",
    });

    let talked = on.talk(&[call_with(1, "run_log", args.clone())]).await;

    talked.assert_answers(&[res(1, good(body))]);
    on.assert_requests(&[("run_log", args)]);
    on.stop();
}
