//! Cases 23 to 27: `pero reload` with a `Dispatch` of the case (specification, RL2 to RL4, RL6,
//! RL8, 5.4 and 5.7).
//!
//! The stub refuses a record without a file until 165, so an entry without `file` is an answer
//! that the `Canned` dispatch of `support` gives. Every body is one line; where a case has
//! more than one entry, the body is put together from its entries.

use pero_api::cli::{ReloadArgs, reload};
use pero_contracts::api::{DaemonReloadRequest, DaemonReloadResponse};
use serde_json::Value;

use crate::support::{Canned, On, assert_safe_lines, canned, lines, parsed, reads};

/// The answer of `daemon_reload` with these entries, as one line.
fn files(entries: &[&str]) -> String {
    format!(r#"{{"files":[{}]}}"#, entries.join(","))
}

/// `canned` with `daemon_reload` → 200 and this body, which reads as an answer of the command.
fn reload_of(body: &str) -> On {
    reads::<DaemonReloadRequest>(body);
    canned(Canned::new().answer("daemon_reload", 200, body))
}

/// The body of case 23: five entries in the order of the contract, the entry without `file`
/// first.
fn board_line_body() -> String {
    files(&[
        r#"{"space":"team","workflow":"legacy","outcome":"removed","version":2,"findings":[]}"#,
        r#"{"space":"team","file":"/srv/pero/spaces/team/portal/pero/nightly.yaml","workflow":"nightly","outcome":"accepted","version":3,"findings":[]}"#,
        r#"{"space":"team","file":"/srv/pero/spaces/team/portal/pero/old.yaml","workflow":"old","outcome":"removed","version":7,"findings":[]}"#,
        r#"{"space":"team","file":"/srv/pero/spaces/team/portal/pero/report.yaml","workflow":"report","outcome":"rejected","version":5,"findings":[{"layer":"environment","step":"report","message":"the secret REPORT_KEY is not defined in the space team"},{"layer":"environment","message":"the pool db is not defined in the space team"}]}"#,
        r#"{"space":"team","file":"/srv/pero/spaces/team/vendor","outcome":"rejected","findings":[{"layer":"file","message":"cannot read /srv/pero/spaces/team/vendor: permission denied"}]}"#,
    ])
}

#[tokio::test(flavor = "local")]
async fn case_23_an_entry_without_a_file_has_no_file_in_the_place_of_the_path() {
    let body = board_line_body();
    // An answer in the order of the contract: `DaemonReloadResponse::new` of its entries is
    // the answer itself.
    let answer = reads::<DaemonReloadRequest>(&body);
    assert_eq!(DaemonReloadResponse::new(answer.files.clone()), answer);
    assert_eq!(answer.files[0].file, None);
    let on = reload_of(&body);

    let called = on.call(reload, parsed::<ReloadArgs>(&[])).await;

    called.assert_rejected(2, 5);
    called.assert_text(&lines(&[
        "removed   team  (no file)  workflow legacy, last version 2",
        "accepted  team  /srv/pero/spaces/team/portal/pero/nightly.yaml  workflow nightly, version 3",
        "removed   team  /srv/pero/spaces/team/portal/pero/old.yaml  workflow old, last version 7",
        "rejected  team  /srv/pero/spaces/team/portal/pero/report.yaml  workflow report, version 5 stays",
        "    report: the secret REPORT_KEY is not defined in the space team",
        "    the pool db is not defined in the space team",
        "rejected  team  /srv/pero/spaces/team/vendor",
        "    cannot read /srv/pero/spaces/team/vendor: permission denied",
        "1 accepted, 2 rejected, 2 removed",
    ]));
    on.assert_requests(&[("daemon_reload", "{}")]);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_24_an_entry_without_a_file_of_the_other_outcomes() {
    let on = reload_of(&files(&[
        r#"{"space":"team","workflow":"alpha","outcome":"accepted","version":1,"findings":[]}"#,
        r#"{"space":"team","outcome":"rejected","findings":[{"layer":"file","message":"the record of a workflow names no file"}]}"#,
        r#"{"space":"team","workflow":"beta","outcome":"rejected","findings":[]}"#,
        r#"{"space":"team","outcome":"removed","findings":[]}"#,
    ]));

    let called = on.call(reload, parsed::<ReloadArgs>(&[])).await;

    called.assert_rejected(2, 4);
    // No line has an empty place, and the last entry line ends after `(no file)`.
    called.assert_text(&lines(&[
        "accepted  team  (no file)  workflow alpha, version 1",
        "rejected  team  (no file)",
        "    the record of a workflow names no file",
        "rejected  team  (no file)  workflow beta, no accepted version",
        "removed   team  (no file)",
        "1 accepted, 2 rejected, 1 removed",
    ]));
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_25_a_reload_with_json_writes_the_answer_and_still_fails_for_a_rejected_entry() {
    let body = board_line_body();
    let on = reload_of(&body);

    let called = on.call(reload, parsed::<ReloadArgs>(&["--json"])).await;

    called.assert_rejected(2, 5);
    // The body on one line, followed by one line feed, with one write.
    called.assert_text(&format!("{body}\n"));
    on.assert_requests(&[("daemon_reload", "{}")]);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_26_no_unsafe_character_of_a_path_or_of_a_finding_reaches_the_output() {
    // The path holds U+001B, and the message a line feed, U+009B and U+202E.
    let body = r#"{"files":[{"space":"team","file":"/srv/pero/spaces/team/a\u001b[2Jb/pero/x.yaml","outcome":"rejected","findings":[{"layer":"file","message":"cannot read: first line\nsecond line \u009b31m\u202e"}]}]}"#;
    let on = reload_of(body);

    let called = on.call(reload, parsed::<ReloadArgs>(&[])).await;

    called.assert_rejected(1, 1);
    called.assert_text(&lines(&[
        r"rejected  team  /srv/pero/spaces/team/a\u{1b}[2Jb/pero/x.yaml",
        r"    cannot read: first line\nsecond line \u{9b}31m\u{202e}",
        "0 accepted, 1 rejected, 0 removed",
    ]));
    assert_safe_lines(&called.text, 3);

    let called = on.call(reload, parsed::<ReloadArgs>(&["--json"])).await;

    called.assert_rejected(1, 1);
    // The body, character for character as the case writes it, and one line feed.
    called.assert_text(&format!("{body}\n"));
    assert_safe_lines(&called.text, 1);
    let written: Value = serde_json::from_str(&called.text).unwrap();
    let sent: Value = serde_json::from_str(body).unwrap();
    assert_eq!(written, sent);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_27_two_entries_of_one_file_are_two_lines_in_the_order_of_the_answer() {
    let accepted = r#"{"space":"team","file":"/srv/pero/spaces/team/portal/pero/nightly.yaml","workflow":"nightly","outcome":"accepted","version":3,"findings":[]}"#;
    let removed = r#"{"space":"team","file":"/srv/pero/spaces/team/portal/pero/nightly.yaml","workflow":"report-eu","outcome":"removed","version":1,"findings":[]}"#;
    let accepted_line = "accepted  team  /srv/pero/spaces/team/portal/pero/nightly.yaml  workflow nightly, version 3";
    let removed_line = "removed   team  /srv/pero/spaces/team/portal/pero/nightly.yaml  workflow report-eu, last version 1";
    let counts = "1 accepted, 0 rejected, 1 removed";

    let on = reload_of(&files(&[accepted, removed]));
    let called = on.call(reload, parsed::<ReloadArgs>(&[])).await;
    called.assert_ok(&lines(&[accepted_line, removed_line, counts]));
    on.stop();

    // A second server with the two entries in the other order: nothing is sorted.
    let on = reload_of(&files(&[removed, accepted]));
    let called = on.call(reload, parsed::<ReloadArgs>(&[])).await;
    called.assert_ok(&lines(&[removed_line, accepted_line, counts]));
    on.stop();
}
