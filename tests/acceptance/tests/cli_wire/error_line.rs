//! Cases 16 to 20: the error line of the binary through `safe_text` (specification, EL1 to
//! EL4).
//!
//! Three texts of a daemon could reach a terminal raw before this task: the version in the
//! line of another version (case 16), the name of a member that `serde_json` repeats in the
//! error of an answer that does not read (case 17), and the message of an error (case 18).
//! Case 19 is a text that is not of a daemon, the path of the test clock file, for a command
//! that is no client too. Case 20 holds the other side: a text without an unsafe character is
//! the line of before, byte for byte.
//!
//! How the texts are written. In a body that a case sends, a character is written as JSON
//! writes it: `\u001b` is the one character U+001B. In a text that a case expects, every
//! character stands for itself: `\u{1b}` is six characters, the first a backslash, and `\n` is
//! two. The expected texts are raw literals for that reason.

use pero_acceptance::Sandbox;
use pero_api::cli::{VERSION, safe_text};
use pero_contracts::api::{DaemonStatusRequest, ErrorCode, RunStartRequest, SecretNamesRequest};

use crate::support::{
    Canned, assert_line, assert_one_line, assert_quiet, assert_starts, canned, is_unsafe, same,
    unread,
};

#[test]
fn case_16_the_version_of_another_daemon_is_escaped_in_the_line() {
    // `V`: a status that does not read, with a version that holds U+001B, U+202E and a line
    // feed.
    let v = r#"{"version":"9.9\u001b[31m\u202e\n","steps":{"limit":8,"running":0,"waiting":0},"spaces":[],"added_later":true}"#;
    let added_later = r#"{"added_later":true}"#;
    // `T`: what the line has behind the failure of the request.
    let t = [
        r": the daemon has the version 9.9\u{1b}[31m\u{202e}\n and this pero has the version ",
        VERSION,
        ", so the daemon has to be restarted",
    ]
    .concat();

    // (a) Through `pero status`.
    let on = canned(Canned::new().answer("daemon_status", 200, v));
    let out = on.sb.pero(&["status"]);
    assert_eq!(out.code, Some(1), "{out:?}");
    assert_quiet(&out);
    assert_one_line(&out);
    let (text, _) = unread::<DaemonStatusRequest>(200, v.as_bytes());
    assert_line(&out, &format!("{text}{t}"));
    on.stop();

    // (b) Through `pero run`, a command that 152 left as it was.
    let on = canned(Canned::new().answer("run_start", 200, added_later).answer(
        "daemon_status",
        200,
        v,
    ));
    let out = on.sb.pero(&["run", "demo", "hello"]);
    assert_eq!(out.code, Some(1), "{out:?}");
    assert_quiet(&out);
    assert_one_line(&out);
    let (text, _) = unread::<RunStartRequest>(200, added_later.as_bytes());
    assert_line(&out, &format!("{text}{t}"));
    on.stop();
}

#[test]
fn case_17_the_name_of_a_member_that_the_daemon_sent_is_escaped_in_the_line() {
    // `B`: an answer with a member that this version does not know, whose name holds U+001B,
    // U+202E and a line feed.
    let b = r#"{"space":"team","secrets":[],"bad\u001b[2J\u202ename\nx":true}"#;
    let (text, _) = unread::<SecretNamesRequest>(200, b.as_bytes());
    // The premise of the case: the error of the answer repeats the name as it was sent.
    assert!(text.contains('\u{1b}'), "{text:?}");
    let on = canned(Canned::new().answer("secret_names", 200, b).answer(
        "daemon_status",
        200,
        same(),
    ));

    let out = on.sb.pero(&["secrets", "team"]);

    assert_eq!(out.code, Some(1), "{out:?}");
    assert_quiet(&out);
    assert_one_line(&out);
    assert_line(&out, &safe_text(&text));
    assert!(
        out.stderr.contains(r"`bad\u{1b}[2J\u{202e}name\nx`"),
        "{out:?}"
    );
    on.stop();
}

#[test]
fn case_18_the_message_of_an_error_of_the_daemon_is_escaped_in_the_line() {
    // `M`: here the characters are the characters themselves.
    let m = "no space te\u{1b}[2Jam\nsecond \\ line\u{202e}\u{9b}\u{2028}";
    // The line: every unsafe character as its escape, and the backslash in front of ` line`
    // still one backslash.
    let line = r"no space te\u{1b}[2Jam\nsecond \ line\u{202e}\u{9b}\u{2028}";

    let commands: [(&str, &[&str]); 2] = [
        ("space_vars", &["vars", "team"]),
        ("run_start", &["run", "team", "hello"]),
    ];
    for (name, args) in commands {
        let on = canned(Canned::new().error(name, ErrorCode::NotFound, m));

        let out = on.sb.pero(args);

        assert_eq!(out.code, Some(1), "{args:?}: {out:?}");
        assert_quiet(&out);
        assert_one_line(&out);
        assert_line(&out, line);
        on.stop();
    }
}

#[test]
fn case_19_the_path_of_the_test_clock_is_escaped_for_every_command() {
    let sb = Sandbox::new();
    let folder = sb.spaces_root().parent().unwrap().to_str().unwrap();
    // The premise of the case: the folder itself needs no escape.
    assert!(!folder.chars().any(is_unsafe), "{folder:?}");
    // `P`: nothing is at this path.
    let p = format!("{folder}/clock\u{1b}[31m\u{202e}\nmissing");
    assert!(std::fs::symlink_metadata(&p).is_err(), "{p:?}");
    let start = [
        "cannot read the test clock file ",
        folder,
        r"/clock\u{1b}[31m\u{202e}\nmissing: ",
    ]
    .concat();

    // The daemon, a client command of before and one of the four: the line is the line of
    // the binary and not of a command.
    let commands: [&[&str]; 3] = [&["daemon"], &["run", "demo", "hello"], &["status"]];
    for args in commands {
        let mut command = sb.command(args);
        command.env("PERO_TEST_CLOCK", &p);

        let out = sb.run(command);

        assert_eq!(out.code, Some(1), "{args:?}: {out:?}");
        assert_quiet(&out);
        assert_starts(&out, &start);
    }
    assert!(!sb.data_root().exists());
}

#[test]
fn case_20_a_line_without_an_unsafe_character_is_written_as_it_is() {
    // A backslash, both quotes and letters outside ASCII: none of them is unsafe.
    let message = "the space \\ \"team\" 'x' é 日本";
    let on = canned(Canned::new().error("secret_names", ErrorCode::Forbidden, message));

    let out = on.sb.pero(&["secrets", "team"]);

    assert_eq!(out.code, Some(1), "{out:?}");
    assert_quiet(&out);
    // The same characters, nothing added.
    assert_line(&out, r#"the space \ "team" 'x' é 日本"#);
    on.stop();
}
