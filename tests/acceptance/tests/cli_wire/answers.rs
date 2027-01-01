//! Cases 6 to 11: the four commands as processes against a server of the test (specification,
//! CM2 to CM5 and SO1).
//!
//! The standard output of a process is taken into a file by `Sandbox::pero`; the cases of a
//! pipe are in `pipe`. A text that a command writes for a person is compared byte for byte.
//! The answers come from the stub engine, whose seed the case states, or from a `Canned`.

use pero_api::stub::FolderSeed;
use pero_contracts::api::{
    DaemonReloadRequest, DaemonReloadResponse, DaemonStatusRequest, ReloadOutcome,
    SecretNamesRequest, SpaceVarsRequest,
};

use crate::support::{
    Canned, E1, NONE, ONE, ONE_REJECTED, S, UNSAFE_VARS, VENDOR, VENDOR_FINDING, assert_line,
    assert_safe_lines, canned, lines, reads, rejected_lines, rejecting, secret, space, stub,
    team_seed, var,
};

/// The file of `report-eu` in the folder of `team`.
const TEAM_FILE: &str = "/srv/pero/spaces/team/portal/pero/report-eu.yaml";

#[test]
fn case_06_status_writes_the_daemon_and_its_spaces_and_with_json_the_answer() {
    reads::<DaemonStatusRequest>(ONE);
    let on = canned(Canned::new().answer("daemon_status", 200, ONE));

    // (a)
    let out = on.sb.pero(&["status"]);
    assert_eq!(out.code, Some(0), "{out:?}");
    assert_eq!(out.stderr, "", "{out:?}");
    assert_eq!(
        out.stdout,
        lines(&[
            "daemon version 0.9.0-test",
            "steps: limit 8, running 0, waiting 0",
            "",
            "SPACE  LEVEL   MANAGED BY  PARENT  TIMEZONE  SCHEDULES",
            "team   member  folder      -       UTC       on",
        ])
    );

    // (b)
    let out = on.sb.pero(&["status", "--json"]);
    assert_eq!(out.code, Some(0), "{out:?}");
    assert_eq!(out.stderr, "", "{out:?}");
    assert_eq!(out.stdout, format!("{ONE}\n"));

    on.stop();
}

#[test]
fn case_07_secrets_writes_one_name_on_a_line_and_with_json_the_answer() {
    // (a) to (c): the two secrets are seeded in the opposite order of their names.
    let team = space("team");
    let on = stub(
        team_seed()
            .secret(&team, secret("REPORT_KEY"))
            .secret(&team, secret("API_TOKEN")),
    );

    let out = on.sb.pero(&["secrets", "team"]);
    assert_eq!(out.code, Some(0), "{out:?}");
    assert_eq!(out.stderr, "", "{out:?}");
    assert_eq!(out.stdout, lines(&["API_TOKEN", "REPORT_KEY"]));

    // `--json` behind the space and in front of it.
    let with_json: [&[&str]; 2] = [
        &["secrets", "team", "--json"],
        &["secrets", "--json", "team"],
    ];
    for args in with_json {
        let out = on.sb.pero(args);
        assert_eq!(out.code, Some(0), "{args:?}: {out:?}");
        assert_eq!(out.stderr, "", "{args:?}: {out:?}");
        assert_eq!(
            out.stdout,
            lines(&[r#"{"space":"team","secrets":["API_TOKEN","REPORT_KEY"]}"#]),
            "{args:?}"
        );
    }
    on.stop();

    // (d), (e): a space without a secret.
    let on = stub(team_seed());

    let out = on.sb.pero(&["secrets", "team"]);
    assert_eq!(out.code, Some(0), "{out:?}");
    assert_eq!(out.stderr, "", "{out:?}");
    assert_eq!(out.stdout, "");

    let out = on.sb.pero(&["secrets", "team", "--json"]);
    assert_eq!(out.code, Some(0), "{out:?}");
    assert_eq!(out.stderr, "", "{out:?}");
    assert_eq!(out.stdout, lines(&[r#"{"space":"team","secrets":[]}"#]));
    on.stop();
}

#[test]
fn case_08_vars_writes_one_name_and_value_on_a_line_and_no_unsafe_character() {
    // (a), (b)
    let team = space("team");
    let on = stub(
        team_seed()
            .var(&team, var("NIGHTLY_BUCKET"), "nightly-exports")
            .var(&team, var("REGION"), "eu"),
    );

    let out = on.sb.pero(&["vars", "team"]);
    assert_eq!(out.code, Some(0), "{out:?}");
    assert_eq!(out.stderr, "", "{out:?}");
    assert_eq!(
        out.stdout,
        lines(&["NIGHTLY_BUCKET=nightly-exports", "REGION=eu"])
    );

    let out = on.sb.pero(&["vars", "team", "--json"]);
    assert_eq!(out.code, Some(0), "{out:?}");
    assert_eq!(out.stderr, "", "{out:?}");
    assert_eq!(
        out.stdout,
        lines(&[r#"{"space":"team","vars":{"NIGHTLY_BUCKET":"nightly-exports","REGION":"eu"}}"#])
    );
    on.stop();

    // (c): a space without a variable.
    let on = stub(team_seed());

    let out = on.sb.pero(&["vars", "team"]);
    assert_eq!(out.code, Some(0), "{out:?}");
    assert_eq!(out.stderr, "", "{out:?}");
    assert_eq!(out.stdout, "");

    let out = on.sb.pero(&["vars", "team", "--json"]);
    assert_eq!(out.code, Some(0), "{out:?}");
    assert_eq!(out.stderr, "", "{out:?}");
    assert_eq!(out.stdout, lines(&[r#"{"space":"team","vars":{}}"#]));
    on.stop();

    // (d): values with unsafe characters. Inside an expected text every character is itself:
    // `\u{1b}` is six characters, the first a backslash, and the backslash of `PLAIN` stays
    // one backslash.
    reads::<SpaceVarsRequest>(UNSAFE_VARS);
    let on = canned(Canned::new().answer("space_vars", 200, UNSAFE_VARS));

    let out = on.sb.pero(&["vars", "team"]);
    assert_eq!(out.code, Some(0), "{out:?}");
    assert_eq!(out.stderr, "", "{out:?}");
    assert_eq!(
        out.stdout,
        lines(&[
            r"BANNER=line one\nline two\u{1b}[0m",
            r"EDGE=a\u{9b}b\u{2028}c\u{202e}d",
            r"PLAIN=a=b \ c",
        ])
    );
    assert_safe_lines(&out.stdout, 3);
    on.stop();
}

#[test]
fn case_09_reload_accepts_a_new_file_and_a_second_reload_says_that_nothing_changed() {
    let on = stub(team_seed().folder(&space("team"), FolderSeed::new(S).file(TEAM_FILE, E1)));

    let out = on.sb.pero(&["reload"]);
    assert_eq!(out.code, Some(0), "{out:?}");
    assert_eq!(out.stderr, "", "{out:?}");
    assert_eq!(
        out.stdout,
        lines(&[
            "accepted  team  /srv/pero/spaces/team/portal/pero/report-eu.yaml  workflow report-eu, version 1",
            "1 accepted, 0 rejected, 0 removed",
        ])
    );

    let out = on.sb.pero(&["reload"]);
    assert_eq!(out.code, Some(0), "{out:?}");
    assert_eq!(out.stderr, "", "{out:?}");
    assert_eq!(
        out.stdout,
        lines(&[
            "nothing changed: every workflow file of the reloaded spaces is accepted as it is"
        ])
    );

    on.stop();
}

#[test]
fn case_10_a_reload_with_a_rejected_entry_writes_its_entries_and_exits_with_1() {
    let on = rejecting();

    // (a) The entries and the line of the counts on standard output, the one line on
    // standard error, and the code 1.
    let out = on.sb.pero(&["reload", "team"]);
    assert_eq!(out.code, Some(1), "{out:?}");
    assert_line(&out, ONE_REJECTED);
    assert_eq!(out.stdout, rejected_lines());

    // (b) With `--json` the answer on standard output, and the same line and code.
    let out = on.sb.pero(&["reload", "--json"]);
    assert_eq!(out.code, Some(1), "{out:?}");
    assert_line(&out, ONE_REJECTED);
    let Some(line) = out.stdout.strip_suffix('\n') else {
        panic!("the standard output does not end with a line feed: {out:?}");
    };
    assert!(!line.contains('\n'), "{out:?}");
    // Read strictly: the type rejects an unknown member.
    let answer: DaemonReloadResponse = match serde_json::from_str(line) {
        Ok(answer) => answer,
        Err(error) => panic!("the standard output is no answer of daemon_reload: {error}: {out:?}"),
    };
    assert_eq!(answer.files.len(), 1, "{answer:?}");
    let entry = &answer.files[0];
    assert_eq!(entry.space, space("team"), "{entry:?}");
    assert_eq!(entry.file.as_deref(), Some(VENDOR), "{entry:?}");
    assert_eq!(entry.outcome, ReloadOutcome::Rejected, "{entry:?}");
    assert_eq!(entry.findings.len(), 1, "{entry:?}");
    assert_eq!(entry.findings[0].message, VENDOR_FINDING, "{entry:?}");

    on.stop();
}

#[test]
fn case_11_each_command_sends_the_requests_of_its_function() {
    let no_secrets = r#"{"space":"team","secrets":[]}"#;
    let no_vars = r#"{"space":"team","vars":{}}"#;
    reads::<DaemonStatusRequest>(ONE);
    reads::<DaemonReloadRequest>(NONE);
    reads::<SecretNamesRequest>(no_secrets);
    reads::<SpaceVarsRequest>(no_vars);
    let on = canned(
        Canned::new()
            .answer("daemon_status", 200, ONE)
            .answer("daemon_reload", 200, NONE)
            .answer("secret_names", 200, no_secrets)
            .answer("space_vars", 200, no_vars),
    );

    let commands: [&[&str]; 5] = [
        &["status"],
        &["secrets", "team"],
        &["vars", "--json", "team"],
        &["reload"],
        &["reload", "team", "--json"],
    ];
    for args in commands {
        let out = on.sb.pero(args);
        assert_eq!(out.code, Some(0), "{args:?}: {out:?}");
    }

    // A reload whose answer has no entry asks for the status, to say which line it writes
    // (152, RL5); with `--json` it sends no second request (152, RL6).
    on.assert_requests(&[
        ("daemon_status", "{}"),
        ("secret_names", r#"{"space":"team"}"#),
        ("space_vars", r#"{"space":"team"}"#),
        ("daemon_reload", "{}"),
        ("daemon_status", "{}"),
        ("daemon_reload", r#"{"space":"team"}"#),
    ]);
    on.stop();
}
