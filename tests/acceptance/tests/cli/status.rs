//! Cases 7 to 14: `pero status` (specification, ST1, ST2, 5.4 and 5.5), and what every command
//! does with a daemon that answers with an error (E2) or cannot be reached (E1). One test is
//! not a case of the list and says so: the version of the daemon goes through `S`.
//!
//! The command runs in the test process, with a `Client` on the socket of a `Sandbox` and a
//! writer of the test. What answers is a server of the harness in the test process: the stub
//! engine, or the `Canned` dispatch of `support`.

use pero_acceptance::Sandbox;
use pero_api::cli::{
    CliError, ReloadArgs, SecretsArgs, StatusArgs, VarsArgs, reload, secrets, status, vars,
};
use pero_api::client::{Client, ClientError};
use pero_api::stub::{DEFAULT_STEPS, DEFAULT_VERSION, Seed};
use pero_contracts::api::{DaemonStatusRequest, ResponseError};
use serde_json::Value;

use crate::support::{
    Called, Canned, On, assert_safe_lines, call, canned, lines, parsed, reads, stub, team_seed,
};

/// The body of case 8: two spaces, one with a parent and one with two pools.
const TWO_SPACES: &str = r#"{"version":"0.9.0-test","steps":{"limit":8,"running":2,"waiting":1},"spaces":[{"space":"sandbox","level":"member","managed_by":"api","parent":"team","timezone":"UTC","schedules_on":false,"pools":{}},{"space":"team","level":"administrator","managed_by":"folder","timezone":"Europe/Berlin","schedules_on":true,"pools":{"db":{"limit":2,"running":1,"waiting":3},"gpu":{"limit":1,"running":0,"waiting":0}}}]}"#;

/// The body of case 9: no space.
const NO_SPACES: &str =
    r#"{"version":"0.9.0-test","steps":{"limit":8,"running":0,"waiting":0},"spaces":[]}"#;

/// The body of case 11: the time zone of `team` holds the character U+001B.
const ESCAPE_IN_A_TIMEZONE: &str = r#"{"version":"0.9.0","steps":{"limit":8,"running":0,"waiting":0},"spaces":[{"space":"team","level":"member","managed_by":"folder","timezone":"Mars/\u001b[31mOlympus","schedules_on":true,"pools":{}},{"space":"zeta","level":"reader","managed_by":"api","timezone":"UTC","schedules_on":true,"pools":{}}]}"#;

/// `canned` with `daemon_status` → 200 and this body, which reads as a `DaemonStatus`.
fn status_of(body: &str) -> On {
    reads::<DaemonStatusRequest>(body);
    canned(Canned::new().answer("daemon_status", 200, body))
}

/// With `--json`: the text is the body followed by one line feed, and read with `serde_json`
/// it equals the body.
#[track_caller]
fn assert_json_of(called: &Called, body: &str) {
    called.assert_ok(&format!("{body}\n"));
    let written: Value = serde_json::from_str(&called.text).unwrap();
    let sent: Value = serde_json::from_str(body).unwrap();
    assert_eq!(written, sent);
}

#[tokio::test(flavor = "local")]
async fn case_07_the_status_of_the_stub_is_two_lines_and_the_table_of_its_space() {
    let on = stub(team_seed());

    let called = on.call(status, parsed::<StatusArgs>(&[])).await;

    // The time zone and the default for schedules of `team` are defaults of the seed and not
    // of the command (design review 1, P3-5): the two cells are taken from the answer that
    // the same server gives to the same request, and the column is as wide as its widest
    // cell, the header included (5.4).
    let answer = on.answer_of::<DaemonStatusRequest>("{}");
    let [team] = answer.spaces.as_slice() else {
        panic!("the stub shows the spaces {:?}", answer.spaces);
    };
    let schedules = if team.schedules_on { "on" } else { "off" };
    let width = "TIMEZONE".len().max(team.timezone.chars().count());
    let expected = lines(&[
        &format!("daemon version {DEFAULT_VERSION}"),
        &format!(
            "steps: limit {}, running {}, waiting {}",
            DEFAULT_STEPS.limit, DEFAULT_STEPS.running, DEFAULT_STEPS.waiting
        ),
        "",
        &format!(
            "SPACE  LEVEL   MANAGED BY  PARENT  {:<width$}  SCHEDULES",
            "TIMEZONE"
        ),
        &format!(
            "team   member  folder      -       {:<width$}  {schedules}",
            team.timezone
        ),
    ]);
    called.assert_ok(&expected);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_08_the_status_has_a_table_of_the_spaces_and_a_table_of_the_pools() {
    let on = status_of(TWO_SPACES);

    let called = on.call(status, parsed::<StatusArgs>(&[])).await;

    called.assert_ok(&lines(&[
        "daemon version 0.9.0-test",
        "steps: limit 8, running 2, waiting 1",
        "",
        "SPACE    LEVEL          MANAGED BY  PARENT  TIMEZONE       SCHEDULES",
        "sandbox  member         api         team    UTC            off",
        "team     administrator  folder      -       Europe/Berlin  on",
        "",
        "SPACE  POOL  LIMIT  RUNNING  WAITING",
        "team   db    2      1        3",
        "team   gpu   1      0        0",
    ]));
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_09_the_status_without_a_space_says_so_and_has_no_table() {
    let on = status_of(NO_SPACES);

    let called = on.call(status, parsed::<StatusArgs>(&[])).await;

    called.assert_ok(&lines(&[
        "daemon version 0.9.0-test",
        "steps: limit 8, running 0, waiting 0",
        "spaces: none",
    ]));
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_10_the_status_with_json_is_the_answer_on_one_line() {
    let on = status_of(TWO_SPACES);

    let called = on.call(status, parsed::<StatusArgs>(&["--json"])).await;

    assert_json_of(&called, TWO_SPACES);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_11_a_control_character_of_a_time_zone_is_written_as_its_escape() {
    let on = status_of(ESCAPE_IN_A_TIMEZONE);

    let called = on.call(status, parsed::<StatusArgs>(&[])).await;

    // The escape counts as the six characters that are written: the column is 22 wide.
    called.assert_ok(&lines(&[
        "daemon version 0.9.0",
        "steps: limit 8, running 0, waiting 0",
        "",
        "SPACE  LEVEL   MANAGED BY  PARENT  TIMEZONE                SCHEDULES",
        r"team   member  folder      -       Mars/\u{1b}[31mOlympus  on",
        "zeta   reader  api         -       UTC                     on",
    ]));
    assert!(!called.text.contains('\u{1b}'), "{:?}", called.text);
    assert_safe_lines(&called.text, 6);

    let called = on.call(status, parsed::<StatusArgs>(&["--json"])).await;

    assert_json_of(&called, ESCAPE_IN_A_TIMEZONE);
    assert_safe_lines(&called.text, 1);
    on.stop();
}

/// Not a case of the list: 5.5 writes line 1 as `daemon version ` and `S(a.version)`, and no
/// case of the list has a version that `S` changes. The body is that of case 9 with the
/// character U+001B in the version.
#[tokio::test(flavor = "local")]
async fn added_5_5_a_control_character_of_the_version_is_written_as_its_escape() {
    let body =
        r#"{"version":"0.9.0\u001b[2J","steps":{"limit":8,"running":0,"waiting":0},"spaces":[]}"#;
    let on = status_of(body);

    let called = on.call(status, parsed::<StatusArgs>(&[])).await;

    called.assert_ok(&lines(&[
        r"daemon version 0.9.0\u{1b}[2J",
        "steps: limit 8, running 0, waiting 0",
        "spaces: none",
    ]));
    assert_safe_lines(&called.text, 3);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_12_an_error_of_the_daemon_fails_the_command_with_its_message_and_writes_nothing() {
    // The seed has no user, so the stub does not know the caller.
    let on = stub(Seed::new());

    let called = on.call(status, parsed::<StatusArgs>(&[])).await;

    let error = called.assert_failed_silently();
    assert!(
        matches!(
            error,
            CliError::Client(ClientError::Response(ResponseError::Api(_)))
        ),
        "{error:?}"
    );
    assert_eq!(called.line(), on.msg("daemon_status", "{}"));
    on.stop();
}

/// Case 13 for one command: `CliError::Client(ClientError::Connect { .. })`, nothing written,
/// and a line that starts with the words of E1, the path of the socket and `: `.
#[track_caller]
fn assert_cannot_connect(called: &Called, sb: &Sandbox) {
    let error = called.assert_failed_silently();
    assert!(
        matches!(error, CliError::Client(ClientError::Connect { .. })),
        "{error:?}"
    );
    let start = format!(
        "cannot connect to the daemon on the socket {}: ",
        sb.socket().display()
    );
    let line = called.line();
    assert!(line.starts_with(&start), "{line}");
}

#[tokio::test(flavor = "local")]
async fn case_13_without_a_daemon_every_command_fails_with_a_line_that_names_the_socket() {
    // Nothing serves the socket of the sandbox.
    let sb = Sandbox::new();
    let client = Client::new(sb.socket());

    let called = call(status, parsed::<StatusArgs>(&[]), &client).await;
    assert_cannot_connect(&called, &sb);

    let called = call(reload, parsed::<ReloadArgs>(&[]), &client).await;
    assert_cannot_connect(&called, &sb);

    let called = call(secrets, parsed::<SecretsArgs>(&["team"]), &client).await;
    assert_cannot_connect(&called, &sb);

    let called = call(vars, parsed::<VarsArgs>(&["team"]), &client).await;
    assert_cannot_connect(&called, &sb);
}

#[tokio::test(flavor = "local")]
async fn case_14_the_status_sends_one_request_with_an_empty_object() {
    let on = status_of(NO_SPACES);

    let called = on.call(status, parsed::<StatusArgs>(&[])).await;

    assert!(called.result.is_ok(), "{:?}", called.result);
    on.assert_requests(&[("daemon_status", "{}")]);
    on.stop();
}
