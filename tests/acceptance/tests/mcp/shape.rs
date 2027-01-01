//! Cases 15 to 23: the shape of a message (specification, MS1 to MS10).
//!
//! What is a request, a notification and an answer of the client, which `id` is usable, and
//! which members of a request are read.

use serde_json::{Value, json};

use crate::support::{
    CAPABILITIES_KEY, Canned, E_META, E_PARAMS, E_REQUEST, VERSION_KEY, canned, discovered, err,
    err0, initialized, listed, meta, nobody, note, note_with, req, req_with, res,
};

/// The bytes of these lines, each followed by one line feed. The lines are texts, so a case
/// can give a message in the very form that its input has.
fn raw(lines: &[&str]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for line in lines {
        bytes.extend_from_slice(line.as_bytes());
        bytes.push(b'\n');
    }
    bytes
}

#[tokio::test(flavor = "local")]
async fn case_15_a_json_value_that_is_no_object_is_an_invalid_request_without_id() {
    let on = nobody();
    let batch = format!("[{}]", req(1, "ping"));

    let talked = on
        .talk_bytes(raw(&["[]", &batch, r#""ping""#, "7", "null", "true"]))
        .await;

    talked.assert_answers(&vec![err0(E_REQUEST); 6]);
}

#[tokio::test(flavor = "local")]
async fn case_16_an_answer_carries_the_id_of_its_request_as_the_same_json_value() {
    let on = nobody();
    let ids = [
        "0",
        "-7",
        "18446744073709551615",
        "1.5",
        r#""abc""#,
        r#""""#,
        r#""7""#,
    ];
    let lines: Vec<String> = ids
        .iter()
        .map(|id| format!(r#"{{"jsonrpc":"2.0","id":{id},"method":"ping"}}"#))
        .collect();
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();

    let talked = on.talk_bytes(raw(&lines)).await;

    let expected: Vec<Value> = ids
        .iter()
        .map(|id| res(serde_json::from_str::<Value>(id).unwrap(), json!({})))
        .collect();
    talked.assert_answers(&expected);
    // A string stays a string, and a number stays a number.
    let written = talked.messages();
    assert!(written[0]["id"].is_number(), "{}", written[0]);
    assert!(written[6]["id"].is_string(), "{}", written[6]);
}

#[tokio::test(flavor = "local")]
async fn case_17_an_id_that_is_neither_a_string_nor_a_number_is_not_usable() {
    let on = nobody();
    let messages: Vec<Value> = [json!(null), json!(true), json!([1]), json!({})]
        .into_iter()
        .map(|id| json!({ "jsonrpc": "2.0", "id": id, "method": "ping" }))
        .collect();

    let talked = on.talk(&messages).await;

    talked.assert_answers(&vec![err0(E_REQUEST); 4]);
}

#[tokio::test(flavor = "local")]
async fn case_18_form_1_a_notification_is_not_answered_whatever_its_method_is() {
    let on = nobody();

    let talked = on
        .talk(&[
            note("notifications/initialized"),
            note_with(
                "notifications/cancelled",
                json!({ "requestId": 1, "reason": "x" }),
            ),
            note("notifications/never/heard/of"),
            note("ping"),
            note_with("initialize", json!({ "protocolVersion": "2025-11-25" })),
            json!({ "method": "ping" }),
            json!({ "jsonrpc": "1.0", "method": "tools/list" }),
        ])
        .await;

    talked.assert_nothing_written();
}

#[tokio::test(flavor = "local")]
async fn case_18_form_2_a_tools_call_without_id_calls_no_tool() {
    let on = canned(Canned::new().answer("daemon_status", 200, "{}"));

    let talked = on
        .talk(&[
            note_with("tools/call", json!({ "name": "daemon_status" })),
            note_with(
                "tools/call",
                json!({ "name": "daemon_status", "_meta": meta() }),
            ),
        ])
        .await;

    talked.assert_nothing_written();
    on.assert_requests(&[]);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_19_an_answer_of_the_client_is_not_answered() {
    let on = nobody();

    let talked = on
        .talk(&[
            res(1, json!({})),
            json!({ "jsonrpc": "2.0", "id": 1, "error": { "code": -1, "message": "x" } }),
            json!({ "jsonrpc": "2.0", "id": null, "result": {} }),
            json!({ "result": {} }),
        ])
        .await;

    talked.assert_nothing_written();
}

#[tokio::test(flavor = "local")]
async fn case_20_a_request_whose_jsonrpc_is_not_the_string_2_0_is_refused_with_its_id() {
    let on = nobody();

    let talked = on
        .talk_bytes(raw(&[
            r#"{"id":1,"method":"ping"}"#,
            r#"{"jsonrpc":"1.0","id":2,"method":"ping"}"#,
            r#"{"jsonrpc":2.0,"id":"c","method":"ping"}"#,
            r#"{"jsonrpc":null,"id":4,"method":"ping"}"#,
        ]))
        .await;

    talked.assert_answers(&[
        err(1, E_REQUEST),
        err(2, E_REQUEST),
        err("c", E_REQUEST),
        err(4, E_REQUEST),
    ]);
}

#[tokio::test(flavor = "local")]
async fn case_21_every_other_object_is_refused_with_its_id_when_that_is_usable() {
    let on = nobody();

    let talked = on
        .talk(&[
            json!({}),
            json!({ "jsonrpc": "2.0", "id": 5 }),
            json!({ "jsonrpc": "2.0", "id": 6, "method": 7 }),
            json!({ "jsonrpc": "2.0", "method": null }),
            json!({ "jsonrpc": "2.0", "id": [1], "method": 7 }),
        ])
        .await;

    talked.assert_answers(&[
        err0(E_REQUEST),
        err(5, E_REQUEST),
        err(6, E_REQUEST),
        err0(E_REQUEST),
        err0(E_REQUEST),
    ]);
}

#[tokio::test(flavor = "local")]
async fn case_22_form_a_params_that_are_no_object_are_refused_before_the_method_is_looked_at() {
    let on = nobody();

    let talked = on
        .talk(&[
            req_with(1, "ping", json!([])),
            req_with(1, "ping", json!("x")),
            req_with(1, "ping", json!(7)),
            req_with(1, "ping", json!(true)),
            req_with(2, "nope", json!([])),
        ])
        .await;

    talked.assert_answers(&[
        err(1, E_PARAMS),
        err(1, E_PARAMS),
        err(1, E_PARAMS),
        err(1, E_PARAMS),
        err(2, E_PARAMS),
    ]);
}

#[tokio::test(flavor = "local")]
async fn case_22_form_b_params_that_are_null_count_as_not_there() {
    let on = nobody();

    let talked = on
        .talk(&[json!({ "jsonrpc": "2.0", "id": 3, "method": "ping", "params": null })])
        .await;

    talked.assert_answers(&[res(3, json!({}))]);
}

#[tokio::test(flavor = "local")]
async fn case_22_form_c_a_meta_that_is_no_object_is_refused() {
    let on = nobody();

    let talked = on
        .talk(&[
            req_with(4, "tools/list", json!({ "_meta": [] })),
            req_with(4, "tools/list", json!({ "_meta": "x" })),
            req_with(4, "tools/list", json!({ "_meta": 7 })),
        ])
        .await;

    talked.assert_answers(&vec![err(4, E_META); 3]);
}

#[tokio::test(flavor = "local")]
async fn case_22_form_d_a_meta_that_is_null_counts_as_not_there() {
    let on = nobody();

    let talked = on
        .talk(&[req_with(5, "tools/list", json!({ "_meta": null }))])
        .await;

    talked.assert_answers(&[res(5, listed())]);
}

#[tokio::test(flavor = "local")]
async fn case_23_form_a_members_that_the_bridge_does_not_know_are_ignored() {
    let on = nobody();

    let talked = on
        .talk(&[req_with(
            1,
            "ping",
            json!({ "extra": true, "_meta": { "progressToken": "t", "com.example/x": 1 } }),
        )])
        .await;

    talked.assert_answers(&[res(1, json!({}))]);
}

#[tokio::test(flavor = "local")]
async fn case_23_form_b_the_other_members_of_a_modern_meta_are_ignored() {
    let on = nobody();
    // `META` and four more members.
    let m = json!({
        VERSION_KEY: "2026-07-28",
        CAPABILITIES_KEY: {},
        "io.modelcontextprotocol/clientInfo": { "name": "host", "version": "1" },
        "io.modelcontextprotocol/logLevel": "debug",
        "progressToken": 7,
        "traceparent": "00-0af7651916cd43dd8448eb211c80319c-00f067aa0ba902b7-01",
    });

    let talked = on
        .talk(&[req_with(
            2,
            "server/discover",
            json!({ "more": [1], "_meta": m }),
        )])
        .await;

    // The answer of case 24 with the id 2.
    talked.assert_answers(&[res(2, discovered())]);
}

#[tokio::test(flavor = "local")]
async fn case_23_form_c_an_initialize_without_capabilities_and_client_information() {
    let on = nobody();

    let talked = on
        .talk(&[req_with(
            3,
            "initialize",
            json!({ "protocolVersion": "2025-11-25" }),
        )])
        .await;

    // The answer of case 35 for `2025-11-25` with the id 3.
    talked.assert_answers(&[res(3, initialized("2025-11-25"))]);
}
