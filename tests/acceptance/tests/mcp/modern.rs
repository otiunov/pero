//! Cases 24 to 34: the modern era (specification, ER1 to ER3, ER5, DI1, DI4, TL1 to TL6 and
//! the sections 5.1 to 5.4).
//!
//! A request that carries the protocol version in `params._meta` is served by the revision
//! `2026-07-28`: discovery, the list of tools, the acknowledgement of a subscription, and the
//! checks of the version and of the capabilities that come before the method.
//!
//! Every case has nothing on its socket: none of these requests asks the daemon.

use std::collections::BTreeSet;

use pero_api::mcp::{
    CACHE_TTL_MS, INSTRUCTIONS, LEGACY_VERSIONS, MODERN_VERSION, SERVER_NAME, SHOWN_CHARS,
    SUPPORTED_VERSIONS,
};
use pero_contracts::api::COMMANDS;
use serde_json::{Value, json};

use crate::support::{
    E_CAPABILITIES, E_CURSOR, E_METHOD, E_VERSION_TYPE, I, ack, err, listed, m, meta_capabilities,
    meta_version, meta_without_capabilities, mreq, mreq_with, nobody, note_with, req, req_with,
    res, tools, unsupported, vers, with_meta,
};

/// The request of this method with this `_meta`. A `tools/call` names `daemon_status`.
fn with(id: i64, method: &str, meta: Value) -> Value {
    let params = if method == "tools/call" {
        json!({ "name": "daemon_status" })
    } else {
        json!({})
    };
    req_with(id, method, with_meta(params, meta))
}

#[tokio::test(flavor = "local")]
async fn case_24_discovery_and_the_constants_of_the_module() {
    let on = nobody();

    let talked = on.talk(&[mreq(1, "server/discover")]).await;

    // The result, written out: `M` of the five members of 5.3.
    talked.assert_answers(&[res(
        1,
        m(json!({
            "supportedVersions": vers(),
            "capabilities": { "tools": {} },
            "instructions": I,
            "ttlMs": 300_000,
            "cacheScope": "public",
        })),
    )]);

    assert_eq!(INSTRUCTIONS, I);
    assert_eq!(MODERN_VERSION, "2026-07-28");
    assert_eq!(LEGACY_VERSIONS, ["2025-11-25", "2025-06-18"]);
    assert_eq!(json!(SUPPORTED_VERSIONS), vers());
    assert_eq!(CACHE_TTL_MS, 300_000);
    assert_eq!(SERVER_NAME, "pero");
    assert_eq!(SHOWN_CHARS, 128);
}

#[tokio::test(flavor = "local")]
async fn case_25_a_version_that_is_not_the_modern_one_is_unsupported_whatever_the_method_is() {
    let on = nobody();
    let versions = ["1900-01-01", "2025-11-25", "2025-06-18", "2026-07-29", ""];
    let methods = [
        "server/discover",
        "tools/list",
        "tools/call",
        "no/such/method",
    ];
    let mut messages = Vec::new();
    let mut expected = Vec::new();
    let mut id = 0;
    for version in versions {
        for method in methods {
            id += 1;
            messages.push(with(id, method, meta_version(json!(version))));
            expected.push(unsupported(id, version));
        }
    }

    let talked = on.talk(&messages).await;

    talked.assert_answers(&expected);
}

#[tokio::test(flavor = "local")]
async fn case_26_an_unsupported_version_is_shown_by_its_first_128_characters() {
    let on = nobody();
    let long = "v".repeat(200);
    let wide = "\u{e9}".repeat(130);

    let talked = on
        .talk(&[
            with(1, "tools/list", meta_version(json!(long))),
            with(2, "tools/list", meta_version(json!(wide))),
        ])
        .await;

    talked.assert_answers(&[
        unsupported(1, &"v".repeat(128)),
        unsupported(2, &"\u{e9}".repeat(128)),
    ]);
}

#[tokio::test(flavor = "local")]
async fn case_27_a_version_that_is_no_string_is_refused_whatever_the_method_is() {
    let on = nobody();
    let versions = [json!(7), json!(null), json!({}), json!(["2026-07-28"])];
    let mut messages = Vec::new();
    let mut expected = Vec::new();
    let mut id = 0;
    for method in ["tools/list", "no/such/method"] {
        for version in &versions {
            id += 1;
            messages.push(with(id, method, meta_version(version.clone())));
            expected.push(err(id, E_VERSION_TYPE));
        }
    }
    assert_eq!(messages.len(), 8);

    let talked = on.talk(&messages).await;

    talked.assert_answers(&expected);
}

#[tokio::test(flavor = "local")]
async fn case_28_form_a_a_modern_request_without_the_capabilities_of_the_client_is_refused() {
    let on = nobody();

    let talked = on
        .talk(&[
            with(
                1,
                "server/discover",
                meta_without_capabilities("2026-07-28"),
            ),
            with(2, "no/such/method", meta_without_capabilities("2026-07-28")),
        ])
        .await;

    talked.assert_answers(&[err(1, E_CAPABILITIES), err(2, E_CAPABILITIES)]);
}

#[tokio::test(flavor = "local")]
async fn case_28_form_b_capabilities_of_the_client_that_are_no_object_are_refused() {
    let on = nobody();
    let mut messages = Vec::new();
    let mut expected = Vec::new();
    let mut id = 0;
    for method in ["server/discover", "no/such/method"] {
        for capabilities in [json!(null), json!([]), json!("x")] {
            id += 1;
            messages.push(with(id, method, meta_capabilities(capabilities)));
            expected.push(err(id, E_CAPABILITIES));
        }
    }

    let talked = on.talk(&messages).await;

    talked.assert_answers(&expected);
}

#[tokio::test(flavor = "local")]
async fn case_28_form_c_the_version_is_checked_before_the_capabilities() {
    let on = nobody();

    let talked = on
        .talk(&[with(
            1,
            "server/discover",
            meta_without_capabilities("1900-01-01"),
        )])
        .await;

    talked.assert_answers(&[unsupported(1, "1900-01-01")]);
}

#[tokio::test(flavor = "local")]
async fn case_29_a_method_that_the_modern_era_does_not_have_is_not_found() {
    let on = nobody();
    let methods = [
        "initialize",
        "ping",
        "resources/list",
        "prompts/list",
        "logging/setLevel",
        "tools/call/x",
        "TOOLS/LIST",
        "",
    ];
    let mut messages = Vec::new();
    let mut expected = Vec::new();
    for (id, method) in (1..).zip(methods) {
        messages.push(mreq(id, method));
        expected.push(err(id, E_METHOD));
    }

    let talked = on.talk(&messages).await;

    talked.assert_answers(&expected);
}

#[tokio::test(flavor = "local")]
async fn case_30_a_subscription_is_acknowledged_and_never_answered_with_a_result() {
    let on = nobody();

    let talked = on
        .talk(&[
            mreq_with(
                7,
                "subscriptions/listen",
                json!({
                    "notifications": {
                        "toolsListChanged": true,
                        "resourceSubscriptions": ["file:///x"],
                    },
                }),
            ),
            mreq("s", "subscriptions/listen"),
            note_with("notifications/cancelled", json!({ "requestId": 7 })),
            req(1, "ping"),
        ])
        .await;

    talked.assert_answers(&[ack(7), ack("s"), res(1, json!({}))]);
    // No write is an answer with the id 7 or `"s"`.
    for message in talked.messages() {
        let id = message.get("id");
        assert!(
            id != Some(&json!(7)) && id != Some(&json!("s")),
            "{message}"
        );
    }
}

#[tokio::test(flavor = "local")]
async fn case_31_the_modern_list_of_tools() {
    let on = nobody();

    let talked = on.talk(&[mreq(1, "tools/list")]).await;

    talked.assert_answers(&[res(
        1,
        m(json!({ "tools": tools(), "ttlMs": 300_000, "cacheScope": "public" })),
    )]);
}

/// The `tools` of case 31, as the bridge wrote them.
async fn written_tools() -> Vec<Value> {
    let on = nobody();
    let talked = on.talk(&[mreq(1, "tools/list")]).await;
    let written = talked.written(1);
    match written[0]["result"]["tools"].as_array() {
        Some(tools) => tools.clone(),
        None => panic!("the result has no list `tools`: {}", written[0]),
    }
}

/// The value of `annotations.readOnlyHint` of the tool with this name.
fn read_only_hint<'a>(tools: &'a [Value], name: &str) -> &'a Value {
    match tools.iter().find(|tool| tool["name"] == name) {
        Some(tool) => &tool["annotations"]["readOnlyHint"],
        None => panic!("the list has no tool {name}"),
    }
}

#[tokio::test(flavor = "local")]
async fn case_32_the_tools_are_the_commands_of_the_table() {
    let tools = written_tools().await;

    // As many tools as `COMMANDS` has entries, in its order of names.
    let names: Vec<&str> = tools
        .iter()
        .map(|tool| match tool["name"].as_str() {
            Some(name) => name,
            None => panic!("a tool has no name that is a text: {tool}"),
        })
        .collect();
    let commands: Vec<&str> = COMMANDS.iter().map(|info| info.name).collect();
    assert_eq!(names, commands);

    // Every name is there once and is a tool name of the protocol.
    let once: BTreeSet<&str> = names.iter().copied().collect();
    assert_eq!(once.len(), names.len(), "{names:?}");
    for name in &names {
        let count = name.chars().count();
        assert!((1..=128).contains(&count), "{name:?}");
        assert!(
            name.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.')),
            "{name:?}"
        );
    }

    for tool in &tools {
        // Exactly the four members.
        let members: Vec<&str> = match tool.as_object() {
            Some(members) => members.keys().map(String::as_str).collect(),
            None => panic!("a tool is no object: {tool}"),
        };
        let members: BTreeSet<&str> = members.into_iter().collect();
        assert_eq!(
            members,
            BTreeSet::from(["annotations", "description", "inputSchema", "name"]),
            "{}",
            tool["name"]
        );
        assert_eq!(tool["inputSchema"]["type"], "object", "{}", tool["name"]);
        // The description is a text that is not empty and is the one of the schema.
        match tool["description"].as_str() {
            Some(description) => assert!(!description.is_empty(), "{}", tool["name"]),
            None => panic!("the description of {} is no text", tool["name"]),
        }
        assert_eq!(
            tool["description"], tool["inputSchema"]["description"],
            "{}",
            tool["name"]
        );
    }

    for name in ["run_start", "workflow_check", "workflow_apply"] {
        assert_eq!(read_only_hint(&tools, name), &json!(false), "{name}");
    }
    for name in ["run_log", "workflow_show", "daemon_status"] {
        assert_eq!(read_only_hint(&tools, name), &json!(true), "{name}");
    }
}

#[tokio::test(flavor = "local")]
async fn case_33_every_input_schema_builds_a_validator() {
    let tools = written_tools().await;

    let validator_of = |name: &str| {
        let Some(tool) = tools.iter().find(|tool| tool["name"] == name) else {
            panic!("the list has no tool {name}");
        };
        match jsonschema::validator_for(&tool["inputSchema"]) {
            Ok(validator) => validator,
            Err(error) => panic!("the input schema of {name} builds no validator: {error}"),
        }
    };
    // A failure here is a finding against the contracts, which the bridge passes on
    // unchanged.
    for info in COMMANDS {
        validator_of(info.name);
    }

    let run_start = validator_of("run_start");
    assert!(run_start.is_valid(&json!({ "space": "team", "workflow": "hello" })));
    assert!(!run_start.is_valid(&json!({})));
    assert!(!run_start.is_valid(&json!({ "space": "team", "workflow": "hello", "extra": 1 })));

    let daemon_status = validator_of("daemon_status");
    assert!(daemon_status.is_valid(&json!({})));
    assert!(!daemon_status.is_valid(&json!({ "x": 1 })));
}

#[tokio::test(flavor = "local")]
async fn case_34_a_cursor_is_never_one_of_this_server() {
    let on = nobody();

    let talked = on
        .talk(&[
            mreq_with(1, "tools/list", json!({ "cursor": "abc" })),
            req_with(2, "tools/list", json!({ "cursor": "" })),
            req_with(3, "tools/list", json!({ "cursor": 7 })),
            req_with(4, "tools/list", json!({ "cursor": null })),
        ])
        .await;

    // A cursor that is `null` counts as not there (MS8), and the result has the one member.
    talked.assert_answers(&[
        err(1, E_CURSOR),
        err(2, E_CURSOR),
        err(3, E_CURSOR),
        res(4, listed()),
    ]);
}
