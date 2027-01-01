//! Cases 35 to 43: the legacy era (specification, ER1, ER4, ER5, DI2, DI3, B2, B6, D1 and D3).
//!
//! A request without the protocol version in `params._meta` is served by the revisions that
//! open with `initialize`: the handshake, `ping`, the plain form of a result, and the two
//! eras side by side in one input, with nothing kept from one message to the next.

use serde_json::{Value, json};

use crate::support::{
    Canned, E_METHOD, E_VERSION_MISSING, E_VERSION_TYPE, ONE, call_with, canned, discovered, err,
    good, initialized, listed, listed_modern, m, mcall_with, mreq, nobody, note, req, req_with,
    res,
};

/// The `initialize` of case 35 for this version, with this id.
fn initialize(id: i64, version: &str) -> Value {
    req_with(
        id,
        "initialize",
        json!({
            "protocolVersion": version,
            "capabilities": {},
            "clientInfo": { "name": "host", "version": "1" },
        }),
    )
}

#[tokio::test(flavor = "local")]
async fn case_35_initialize_answers_a_legacy_version_with_itself_and_any_other_with_2025_11_25() {
    let on = nobody();
    let versions = [
        ("2025-11-25", "2025-11-25"),
        ("2025-06-18", "2025-06-18"),
        ("2025-03-26", "2025-11-25"),
        ("2024-11-05", "2025-11-25"),
        ("2026-07-28", "2025-11-25"),
        ("2099-01-01", "2025-11-25"),
        ("1.0.0", "2025-11-25"),
        ("", "2025-11-25"),
    ];
    let messages: Vec<Value> = versions
        .iter()
        .map(|(asked, _)| initialize(1, asked))
        .collect();

    let talked = on.talk(&messages).await;

    let expected: Vec<Value> = versions
        .iter()
        .map(|(_, negotiated)| res(1, initialized(negotiated)))
        .collect();
    talked.assert_answers(&expected);
}

#[tokio::test(flavor = "local")]
async fn case_36_an_initialize_without_a_version_that_is_a_string_is_refused() {
    let on = nobody();

    let talked = on
        .talk(&[
            req(1, "initialize"),
            req_with(2, "initialize", json!({})),
            req_with(3, "initialize", json!({ "protocolVersion": 7 })),
            req_with(4, "initialize", json!({ "protocolVersion": null })),
        ])
        .await;

    talked.assert_answers(&[
        err(1, E_VERSION_TYPE),
        err(2, E_VERSION_TYPE),
        err(3, E_VERSION_TYPE),
        err(4, E_VERSION_TYPE),
    ]);
}

#[tokio::test(flavor = "local")]
async fn case_37_ping_is_answered_with_the_empty_object() {
    let on = nobody();

    let talked = on
        .talk(&[req(1, "ping"), req_with(2, "ping", json!({}))])
        .await;

    talked.assert_answers(&[res(1, json!({})), res(2, json!({}))]);
}

#[tokio::test(flavor = "local")]
async fn case_38_the_legacy_list_of_tools_has_the_one_member() {
    let on = nobody();

    let talked = on
        .talk(&[
            req(1, "tools/list"),
            req_with(2, "tools/list", json!({})),
            // A `_meta` without the protocol version does not make a request modern (ER1).
            req_with(3, "tools/list", json!({ "_meta": { "progressToken": 5 } })),
        ])
        .await;

    talked.assert_answers(&[res(1, listed()), res(2, listed()), res(3, listed())]);
}

#[tokio::test(flavor = "local")]
async fn case_39_the_other_methods_of_a_legacy_request() {
    let on = nobody();
    let not_found = [
        "resources/list",
        "resources/subscribe",
        "prompts/list",
        "logging/setLevel",
        "completion/complete",
        "tasks/list",
        "nope",
    ];
    let modern_only = ["server/discover", "subscriptions/listen"];
    let mut messages = Vec::new();
    let mut expected = Vec::new();
    for (id, method) in (1..).zip(not_found) {
        messages.push(req(id, method));
        expected.push(err(id, E_METHOD));
    }
    for (id, method) in (8..).zip(modern_only) {
        messages.push(req(id, method));
        expected.push(err(id, E_VERSION_MISSING));
    }

    let talked = on.talk(&messages).await;

    talked.assert_answers(&expected);
}

#[tokio::test(flavor = "local")]
async fn case_40_nothing_is_kept_from_one_message_to_the_next() {
    let on = nobody();

    let talked = on
        .talk(&[
            // A legacy request as the first message, without an `initialize` before it.
            req(1, "tools/list"),
            req_with(2, "initialize", json!({ "protocolVersion": "2025-06-18" })),
            req_with(3, "initialize", json!({ "protocolVersion": "2025-11-25" })),
            req(4, "tools/list"),
            mreq(5, "tools/list"),
            req(6, "tools/list"),
        ])
        .await;

    talked.assert_answers(&[
        res(1, listed()),
        res(2, initialized("2025-06-18")),
        res(3, initialized("2025-11-25")),
        res(4, listed()),
        // The answer of case 31 with the id 5.
        res(5, listed_modern()),
        res(6, listed()),
    ]);
}

#[tokio::test(flavor = "local")]
async fn case_41_a_whole_session_of_a_host_that_opens_with_initialize() {
    let on = canned(Canned::new().answer("daemon_status", 200, ONE));

    let talked = on
        .talk(&[
            initialize(1, "2025-11-25"),
            note("notifications/initialized"),
            req(2, "tools/list"),
            call_with(3, "daemon_status", json!({})),
            req(4, "ping"),
        ])
        .await;

    talked.assert_answers(&[
        res(1, initialized("2025-11-25")),
        res(2, listed()),
        res(3, good(ONE)),
        res(4, json!({})),
    ]);
    on.assert_requests(&[("daemon_status", json!({}))]);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_42_both_eras_in_one_input() {
    // `B` of the case. The name of the secret is made up.
    let b = r#"{"space":"team","secrets":["REPORT_KEY"]}"#;
    let on = canned(Canned::new().answer("secret_names", 200, b));
    let args = json!({ "space": "team" });

    let talked = on
        .talk(&[
            mreq(1, "server/discover"),
            req(2, "tools/list"),
            mcall_with(3, "secret_names", args.clone()),
            call_with(4, "secret_names", args.clone()),
        ])
        .await;

    talked.assert_answers(&[
        res(1, discovered()),
        res(2, listed()),
        res(3, m(good(b))),
        res(4, good(b)),
    ]);
    // The legacy result has exactly the members `content`, `structuredContent` and `isError`.
    let written = talked.messages();
    let members: Vec<&str> = match written[3]["result"].as_object() {
        Some(result) => result.keys().map(String::as_str).collect(),
        None => panic!("{}", written[3]),
    };
    assert_eq!(members.len(), 3, "{members:?}");
    for name in ["content", "structuredContent", "isError"] {
        assert!(members.contains(&name), "{members:?}");
    }
    on.assert_requests(&[("secret_names", args.clone()), ("secret_names", args)]);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_43_no_message_but_a_call_of_a_tool_asks_the_daemon() {
    // `canned` without an answer.
    let on = canned(Canned::new());

    let talked = on
        .talk(&[
            mreq(1, "tools/list"),
            req(2, "tools/list"),
            mreq(3, "server/discover"),
            initialize(4, "2025-11-25"),
            req(5, "ping"),
            mreq(6, "subscriptions/listen"),
        ])
        .await;

    talked.written(6);
    on.assert_requests(&[]);
    on.stop();
}
