//! Cases 15 to 22: `pero secrets` and `pero vars` (specification, SE1, VA1, 5.4 and 5.6).
//!
//! Every name of a secret is made up, and no case has a value of a secret: the answer of
//! `secret_names` holds names only.

use std::collections::BTreeMap;

use pero_api::cli::{SecretsArgs, VarsArgs, safe_text, secrets, vars};
use pero_api::stub::Seed;
use pero_contracts::api::{SecretNamesRequest, SpaceVarsRequest};
use serde_json::Value;

use crate::support::{
    Canned, assert_safe_lines, canned, lines, parsed, reads, secret, space, stub, team_seed, var,
};

/// The seed of case 15: `TEAM` with two secrets, seeded in the opposite order of their names.
fn two_secrets() -> Seed {
    let team = space("team");
    team_seed()
        .secret(&team, secret("REPORT_KEY"))
        .secret(&team, secret("API_TOKEN"))
}

/// The body of case 20: the values hold a line feed, U+001B, U+009B, U+2028, U+202E and a
/// backslash, each as its escape of JSON.
const UNSAFE_VARS: &str = r#"{"space":"team","vars":{"BANNER":"line one\nline two\u001b[0m","EDGE":"a\u009bb\u2028c\u202ed","PLAIN":"a=b \\ c"}}"#;

#[tokio::test(flavor = "local")]
async fn case_15_the_secrets_are_one_name_on_a_line_in_the_order_of_the_answer() {
    let on = stub(two_secrets());

    let called = on.call(secrets, parsed::<SecretsArgs>(&["team"])).await;

    called.assert_ok(&lines(&["API_TOKEN", "REPORT_KEY"]));
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_16_a_space_without_a_secret_or_a_variable_writes_nothing() {
    let on = stub(team_seed());

    let called = on.call(secrets, parsed::<SecretsArgs>(&["team"])).await;
    called.assert_ok("");

    let called = on.call(vars, parsed::<VarsArgs>(&["team"])).await;
    called.assert_ok("");
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_17_the_secrets_with_json_are_the_answer_on_one_line() {
    let on = stub(two_secrets());
    let called = on
        .call(secrets, parsed::<SecretsArgs>(&["team", "--json"]))
        .await;
    called.assert_ok(&lines(&[
        r#"{"space":"team","secrets":["API_TOKEN","REPORT_KEY"]}"#,
    ]));
    on.stop();

    let on = stub(team_seed());
    let called = on
        .call(secrets, parsed::<SecretsArgs>(&["team", "--json"]))
        .await;
    called.assert_ok(&lines(&[r#"{"space":"team","secrets":[]}"#]));
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_18_a_space_that_the_caller_does_not_see_fails_with_the_message_of_the_daemon() {
    let on = stub(team_seed());

    let called = on.call(secrets, parsed::<SecretsArgs>(&["ghost"])).await;
    called.assert_failed_silently();
    assert_eq!(
        called.line(),
        on.msg("secret_names", r#"{"space":"ghost"}"#)
    );

    let called = on.call(vars, parsed::<VarsArgs>(&["ghost"])).await;
    called.assert_failed_silently();
    assert_eq!(called.line(), on.msg("space_vars", r#"{"space":"ghost"}"#));
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_19_the_variables_are_one_name_and_value_on_a_line_and_the_answer_with_json() {
    let team = space("team");
    let on = stub(
        team_seed()
            .var(&team, var("NIGHTLY_BUCKET"), "nightly-exports")
            .var(&team, var("REGION"), "eu"),
    );

    let called = on.call(vars, parsed::<VarsArgs>(&["team"])).await;
    called.assert_ok(&lines(&["NIGHTLY_BUCKET=nightly-exports", "REGION=eu"]));

    let called = on.call(vars, parsed::<VarsArgs>(&["team", "--json"])).await;
    called.assert_ok(&lines(&[
        r#"{"space":"team","vars":{"NIGHTLY_BUCKET":"nightly-exports","REGION":"eu"}}"#,
    ]));
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_20_no_unsafe_character_of_a_variable_reaches_the_output() {
    let answer = reads::<SpaceVarsRequest>(UNSAFE_VARS);
    let on = canned(Canned::new().answer("space_vars", 200, UNSAFE_VARS));

    let called = on.call(vars, parsed::<VarsArgs>(&["team"])).await;

    // Inside a text every character is itself: `\u{1b}` is six characters, the first a
    // backslash, and the backslash of `PLAIN` stays one backslash.
    let expected = [
        r"BANNER=line one\nline two\u{1b}[0m",
        r"EDGE=a\u{9b}b\u{2028}c\u{202e}d",
        r"PLAIN=a=b \ c",
    ];
    called.assert_ok(&lines(&expected));
    assert_safe_lines(&called.text, 3);

    // `safe_text` of each value, as `serde_json` reads it, is the part of its line behind the
    // first `=`.
    let values: BTreeMap<&str, &str> = answer
        .vars
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    assert_eq!(values.len(), 3);
    for line in expected {
        let (name, written) = line.split_once('=').unwrap();
        assert_eq!(safe_text(values[name]), written, "the value of {name}");
    }

    let called = on.call(vars, parsed::<VarsArgs>(&["team", "--json"])).await;

    // The body, character for character as the case writes it, and one line feed.
    called.assert_ok(&format!("{UNSAFE_VARS}\n"));
    assert_safe_lines(&called.text, 1);
    let written: Value = serde_json::from_str(&called.text).unwrap();
    let sent: Value = serde_json::from_str(UNSAFE_VARS).unwrap();
    assert_eq!(written, sent);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_21_the_variables_of_a_space_without_one_are_an_empty_object_with_json() {
    let on = stub(team_seed());

    let called = on.call(vars, parsed::<VarsArgs>(&["team", "--json"])).await;

    called.assert_ok(&lines(&[r#"{"space":"team","vars":{}}"#]));
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_22_secrets_and_vars_send_one_request_each_for_their_space() {
    let no_secrets = r#"{"space":"team","secrets":[]}"#;
    let no_vars = r#"{"space":"team","vars":{}}"#;
    reads::<SecretNamesRequest>(no_secrets);
    reads::<SpaceVarsRequest>(no_vars);
    let on = canned(
        Canned::new()
            .answer("secret_names", 200, no_secrets)
            .answer("space_vars", 200, no_vars),
    );

    let called = on.call(secrets, parsed::<SecretsArgs>(&["team"])).await;
    called.assert_ok("");
    let called = on.call(vars, parsed::<VarsArgs>(&["team"])).await;
    called.assert_ok("");

    on.assert_requests(&[
        ("secret_names", r#"{"space":"team"}"#),
        ("space_vars", r#"{"space":"team"}"#),
    ]);
    on.stop();
}
