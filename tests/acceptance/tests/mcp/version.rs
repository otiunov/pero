//! Cases 56 to 59: the version of the daemon (specification, DV1 to DV3, TR3, D9 and D10).
//!
//! After an answer that does not read, and after an error with the code `unknown_command` or
//! `bad_request`, the bridge asks the daemon for its version once and says so when it is not
//! its own. Every case serves the `Canned` dispatch of `support`: a daemon of another version
//! is an answer that the case gives, and the record of the requests shows when the version
//! is asked.

use pero_api::cli::{VERSION, safe_text};
use pero_contracts::api::ErrorCode;
use serde_json::{Value, json};

use crate::support::{
    Canned, OTHER, OTHER_VERSION, On, REFUSED, bad, call_with, canned, fail, is_unsafe, note_text,
    noted, refused, res, same, unread,
};

/// `R` of the cases: `call(1, "run_show", {})`.
fn r() -> Value {
    call_with(1, "run_show", json!({}))
}

/// The requests of a call whose failure is checked against the version of the daemon.
fn show_then_status() -> [(&'static str, Value); 2] {
    [("run_show", json!({})), ("daemon_status", json!({}))]
}

/// A server whose `run_show` is answered with the error `bad_request`.
fn refusing() -> Canned {
    Canned::new().error("run_show", ErrorCode::BadRequest, REFUSED)
}

/// The answer of `R` on this server is this result, and the requests are the two of case 56.
async fn assert_answer(on: On, result: Value) {
    let talked = on.talk(&[r()]).await;

    talked.assert_answers(&[res(1, result)]);
    on.assert_requests(&show_then_status());
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_56_bad_request_and_unknown_command_from_another_version_get_the_note() {
    // The second entry of `content`, written out.
    let note = format!(
        "the daemon has the version 9.9.9-other and this pero has the version {VERSION}, so the daemon has to be restarted"
    );
    assert_eq!(note, note_text(OTHER_VERSION));

    for code in [ErrorCode::BadRequest, ErrorCode::UnknownCommand] {
        let on = canned(Canned::new().error("run_show", code, REFUSED).answer(
            "daemon_status",
            200,
            OTHER,
        ));

        assert_answer(on, noted(bad(&refused(code)), &note)).await;
    }
}

#[tokio::test(flavor = "local")]
async fn case_57_form_a_a_daemon_of_this_version_gets_no_note() {
    let on = canned(refusing().answer("daemon_status", 200, same()));

    assert_answer(on, bad(&refused(ErrorCode::BadRequest))).await;
}

#[tokio::test(flavor = "local")]
async fn case_57_form_b_a_daemon_that_does_not_answer_the_status_gets_no_note() {
    // Nothing is canned for `daemon_status`: its answer is an error.
    let on = canned(refusing());

    assert_answer(on, bad(&refused(ErrorCode::BadRequest))).await;
}

#[tokio::test(flavor = "local")]
async fn case_57_form_c_a_daemon_that_names_no_version_gets_no_note() {
    let on = canned(refusing().answer("daemon_status", 200, r#"{"steps":{}}"#));

    assert_answer(on, bad(&refused(ErrorCode::BadRequest))).await;
}

#[tokio::test(flavor = "local")]
async fn case_58_the_version_of_the_daemon_is_written_with_its_escapes() {
    // Both as escapes of JSON: the version holds U+001B and a line feed.
    let status = r#"{"version":"9\u001b[0m\n9"}"#;
    let on = canned(refusing().answer("daemon_status", 200, status));
    // `\u{1b}` is six characters and `\n` is two.
    let note = format!(
        "the daemon has the version 9\\u{{1b}}[0m\\n9 and this pero has the version {VERSION}, so the daemon has to be restarted"
    );
    assert_eq!(note, safe_text(&note_text("9\u{1b}[0m\n9")));

    let talked = on.talk(&[r()]).await;

    let written = talked.written(1);
    assert_eq!(
        written[0]["result"]["content"][1]["text"].as_str(),
        Some(note.as_str())
    );
    // The whole message: the result of case 56 with this note.
    assert_eq!(
        written[0],
        res(1, noted(bad(&refused(ErrorCode::BadRequest)), &note))
    );
    on.stop();
}

/// The pairs of a status and a body of case 59, each an answer that does not read.
fn unreadable() -> Vec<(u16, Vec<u8>)> {
    vec![
        (200, b"[]".to_vec()),
        (200, br#""x""#.to_vec()),
        (200, b"not json".to_vec()),
        (200, Vec::new()),
        (200, vec![0xFF]),
        (500, b"oops".to_vec()),
        (500, br#"{"ok":true}"#.to_vec()),
        (
            500,
            br#"{"error":{"code":"brand_new","message":"m"}}"#.to_vec(),
        ),
        // The name of the unknown member holds U+001B, written as an escape of JSON.
        (
            409,
            br#"{"error":{"code":"conflict","message":"m"},"ex\u001btra":1}"#.to_vec(),
        ),
    ]
}

/// The sentence of an answer of `run_show` that does not read, checked as the case says:
/// it holds no unsafe character and starts with the words of `UNREAD`.
#[track_caller]
fn sentence(status: u16, body: &[u8]) -> String {
    let text = unread("run_show", status, body);
    assert!(
        text.starts_with(&format!(
            "the answer of run_show with the status {status} is not valid: "
        )),
        "{text:?}"
    );
    assert!(!text.chars().any(is_unsafe), "{text:?}");
    text
}

#[tokio::test(flavor = "local")]
async fn case_59_form_1_an_answer_that_does_not_read_is_one_sentence_that_says_why() {
    for (status, body) in unreadable() {
        let on = canned(
            Canned::new()
                .answer("run_show", status, body.clone())
                .answer("daemon_status", 200, same()),
        );

        // One entry, and no member `structuredContent`.
        assert_answer(on, fail(&sentence(status, &body))).await;
    }
}

#[tokio::test(flavor = "local")]
async fn case_59_form_2_from_a_daemon_of_another_version_the_sentence_gets_the_note() {
    let pairs = unreadable();
    let note = note_text(OTHER_VERSION);
    assert!(!note.chars().any(is_unsafe), "{note:?}");

    // The first and the last pair.
    for (status, body) in [&pairs[0], &pairs[pairs.len() - 1]] {
        let on = canned(
            Canned::new()
                .answer("run_show", *status, body.clone())
                .answer("daemon_status", 200, OTHER),
        );

        assert_answer(on, noted(fail(&sentence(*status, body)), &note)).await;
    }
}
