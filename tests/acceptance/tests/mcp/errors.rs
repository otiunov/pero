//! Cases 53 to 55: an error of the API (specification, TR1, TR2, TR5, D7, D8 and DV3).
//!
//! An error of the daemon of any code is a tool result with `isError` true that holds the
//! body of the answer as it is, never a JSON-RPC error.

use pero_contracts::api::ErrorCode;
use serde_json::{Value, json};

use crate::support::{
    Canned, OTHER, On, REFUSED, bad, call_with, canned, good, m, mcall_with, refused, res,
};

/// Every code but `unknown_command` and `bad_request`, after which the version is asked.
fn codes() -> Vec<ErrorCode> {
    let codes: Vec<ErrorCode> = ErrorCode::ALL
        .into_iter()
        .filter(|code| !matches!(code, ErrorCode::UnknownCommand | ErrorCode::BadRequest))
        .collect();
    // The two are codes of the table, so the loop of the case is not empty by a slip of it.
    assert_eq!(codes.len(), ErrorCode::ALL.len() - 2);
    assert!(!codes.is_empty());
    codes
}

/// The server of case 53 for this code: `run_start` is answered with the error, and
/// `daemon_status` names another version.
fn refusing(code: ErrorCode) -> On {
    canned(
        Canned::new()
            .error("run_start", code, REFUSED)
            .answer("daemon_status", 200, OTHER),
    )
}

/// The arguments of the call of case 53.
fn start() -> Value {
    json!({ "space": "team", "workflow": "hello" })
}

/// `structuredContent` of the result is the error of this code with the message of the case.
#[track_caller]
fn assert_structured(result: &Value, code: ErrorCode) {
    assert_eq!(
        result["structuredContent"],
        json!({ "error": { "code": code.as_str(), "message": REFUSED } }),
        "{code}"
    );
}

#[tokio::test(flavor = "local")]
async fn case_53_form_1_an_error_of_the_api_is_a_tool_result_with_the_body_as_it_is() {
    for code in codes() {
        let on = refusing(code);

        let talked = on.talk(&[call_with(1, "run_start", start())]).await;

        let result = bad(&refused(code));
        assert_structured(&result, code);
        talked.assert_answers(&[res(1, result)]);
        // The one `run_start` and no other: the version is not asked after this code.
        on.assert_requests(&[("run_start", start())]);
        on.stop();
    }
}

#[tokio::test(flavor = "local")]
async fn case_53_form_2_the_same_in_the_modern_form() {
    for code in codes() {
        let on = refusing(code);

        let talked = on.talk(&[mcall_with(1, "run_start", start())]).await;

        let result = bad(&refused(code));
        assert_structured(&result, code);
        talked.assert_answers(&[res(1, m(result))]);
        on.assert_requests(&[("run_start", start())]);
        on.stop();
    }
}

#[tokio::test(flavor = "local")]
async fn case_54_the_status_decides_how_the_body_is_read_and_is_not_compared_with_the_code() {
    let conflict = r#"{"error":{"code":"conflict","message":"m"}}"#;
    let internal = r#"{"error":{"code":"internal","message":"m"}}"#;
    let on = canned(
        Canned::new()
            // The status 404 with the code `conflict`, whose own status is 409.
            .answer("run_show", 404, conflict)
            // The status 200 with a body that has the form of an error.
            .answer("run_list", 200, internal),
    );

    let talked = on
        .talk(&[
            call_with(1, "run_show", json!({})),
            call_with(2, "run_list", json!({})),
        ])
        .await;

    talked.assert_answers(&[res(1, bad(conflict)), res(2, good(internal))]);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_55_the_escapes_of_a_message_of_the_daemon_stay_escapes_in_the_text() {
    // Every one an escape of JSON: the body itself holds no control character.
    let body = r#"{"error":{"code":"not_found","message":"no \u001b[31mspace\nhere \u202e"}}"#;
    let on = canned(Canned::new().answer("space_vars", 404, body));

    let talked = on
        .talk(&[call_with(1, "space_vars", json!({ "space": "team" }))])
        .await;

    talked.assert_answers(&[res(1, bad(body))]);
    let written = talked.messages();
    let result = &written[0]["result"];
    // The text is the body, and the structured message has the real characters.
    assert_eq!(result["content"][0]["text"].as_str(), Some(body));
    assert_eq!(
        result["structuredContent"]["error"]["message"].as_str(),
        Some("no \u{1b}[31mspace\nhere \u{202e}")
    );
    on.stop();
}
