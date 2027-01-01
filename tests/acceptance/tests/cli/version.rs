//! Cases 40 to 46: the version of the daemon (specification, V1 to V5, E2 and 5.2), and the
//! case that finding P3-3 of design review 1 gives for the second request of a reload (V5,
//! RL5).
//!
//! Every case serves the `Canned` dispatch of `support`: a daemon of another version is an
//! answer that the case gives, and the record of the requests shows when the version is asked.

use pero_api::cli::{
    CliError, ReloadArgs, SecretsArgs, StatusArgs, VERSION, VarsArgs, reload, secrets, status, vars,
};
use pero_api::client::ClientError;
use pero_contracts::api::{
    DaemonReloadRequest, DaemonStatusRequest, ErrorCode, ResponseError, SecretNamesRequest,
    SpaceVarsRequest,
};

use crate::support::{
    BAD, Called, Canned, NONE, OTHER, OTHER_VERSION, On, canned, m, parsed, reads, same, tail,
    unread,
};

/// The message of the errors that the cases 42 to 44 serve.
const REFUSED: &str = "the request was refused";

/// The two requests of a reload whose failure is checked against the version of the daemon.
const RELOAD_THEN_STATUS: [(&str, &str); 2] = [("daemon_reload", "{}"), ("daemon_status", "{}")];

/// “`reload`” of the test cases: `call(reload, parse(&[]))`.
async fn reload_on(on: &On) -> Called {
    on.call(reload, parsed::<ReloadArgs>(&[])).await
}

/// `Err(CliError::OtherVersion { daemon, client, .. })` with the version of `OTHER` and
/// `VERSION`, nothing written, and a line that is this text followed by `TAIL`.
#[track_caller]
fn assert_other_version(called: &Called, failure: &str) {
    let error = called.assert_failed_silently();
    match error {
        CliError::OtherVersion { daemon, client, .. } => {
            assert_eq!(daemon.as_str(), OTHER_VERSION);
            assert_eq!(*client, VERSION);
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(called.line(), format!("{failure}{}", tail()));
}

/// `Err(CliError::Unreadable { .. })`, nothing written, and a line that is this text alone and
/// holds the text of the `serde_json` error once.
#[track_caller]
fn assert_unreadable(called: &Called, failure: &str, cause: &str) {
    let error = called.assert_failed_silently();
    assert!(matches!(error, CliError::Unreadable { .. }), "{error:?}");
    let line = called.line();
    assert_eq!(line, failure);
    assert!(!cause.is_empty());
    assert_eq!(line.matches(cause).count(), 1, "{line}");
}

/// `Err(CliError::Client(ClientError::Response(ResponseError::Api(error))))` with this code,
/// nothing written, and a line that is the message alone.
#[track_caller]
fn assert_api_error(called: &Called, code: ErrorCode) {
    let error = called.assert_failed_silently();
    assert!(
        matches!(
            error,
            CliError::Client(ClientError::Response(ResponseError::Api(api))) if api.code == code
        ),
        "{code}: {error:?}"
    );
    assert_eq!(called.line(), REFUSED, "{code}");
}

#[tokio::test(flavor = "local")]
async fn case_40_an_answer_that_does_not_read_from_a_daemon_of_another_version_says_so() {
    let on = canned(Canned::new().answer("daemon_reload", 200, BAD).answer(
        "daemon_status",
        200,
        OTHER,
    ));

    let called = reload_on(&on).await;

    assert_other_version(&called, &m());
    on.assert_requests(&RELOAD_THEN_STATUS);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_41_an_answer_that_does_not_read_from_a_daemon_of_this_version_is_unreadable() {
    let on = canned(Canned::new().answer("daemon_reload", 200, BAD).answer(
        "daemon_status",
        200,
        same(),
    ));

    let called = reload_on(&on).await;

    let (text, cause) = unread::<DaemonReloadRequest>(200, BAD.as_bytes());
    assert_eq!(text, m());
    assert_unreadable(&called, &text, &cause);
    on.assert_requests(&RELOAD_THEN_STATUS);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_42_unknown_command_and_bad_request_from_another_version_say_so() {
    for code in [ErrorCode::UnknownCommand, ErrorCode::BadRequest] {
        let on = canned(Canned::new().error("daemon_reload", code, REFUSED).answer(
            "daemon_status",
            200,
            OTHER,
        ));

        let called = reload_on(&on).await;

        assert_other_version(&called, REFUSED);
        on.assert_requests(&RELOAD_THEN_STATUS);
        on.stop();
    }
}

#[tokio::test(flavor = "local")]
async fn case_43_unknown_command_and_bad_request_from_this_version_are_the_error_itself() {
    for code in [ErrorCode::UnknownCommand, ErrorCode::BadRequest] {
        let on = canned(Canned::new().error("daemon_reload", code, REFUSED).answer(
            "daemon_status",
            200,
            same(),
        ));

        let called = reload_on(&on).await;

        assert_api_error(&called, code);
        on.assert_requests(&RELOAD_THEN_STATUS);
        on.stop();
    }
}

#[tokio::test(flavor = "local")]
async fn case_44_every_other_code_is_the_error_itself_and_the_version_is_not_asked() {
    let codes = [
        ErrorCode::Unauthenticated,
        ErrorCode::Forbidden,
        ErrorCode::NotFound,
        ErrorCode::MethodNotAllowed,
        ErrorCode::Conflict,
        ErrorCode::TooLarge,
        ErrorCode::Invalid,
        ErrorCode::Internal,
        ErrorCode::Unavailable,
    ];
    // Every code but the two of the cases 42 and 43.
    assert_eq!(codes.len(), ErrorCode::ALL.len() - 2);

    for code in codes {
        let on = canned(Canned::new().error("daemon_reload", code, REFUSED).answer(
            "daemon_status",
            200,
            OTHER,
        ));

        let called = reload_on(&on).await;

        assert_api_error(&called, code);
        on.assert_requests(&[("daemon_reload", "{}")]);
        on.stop();
    }
}

#[tokio::test(flavor = "local")]
async fn case_45_a_daemon_that_names_no_version_leaves_the_answer_unreadable() {
    let (text, cause) = unread::<DaemonReloadRequest>(200, BAD.as_bytes());

    // (a) Nothing is canned for `daemon_status`: its answer is an error.
    let on = canned(Canned::new().answer("daemon_reload", 200, BAD));
    let called = reload_on(&on).await;
    assert_unreadable(&called, &text, &cause);
    on.assert_requests(&RELOAD_THEN_STATUS);
    on.stop();

    // (b) The status is 200 and the body names no version.
    let on = canned(Canned::new().answer("daemon_reload", 200, BAD).answer(
        "daemon_status",
        200,
        r#"{"steps":{}}"#,
    ));
    let called = reload_on(&on).await;
    assert_unreadable(&called, &text, &cause);
    on.assert_requests(&RELOAD_THEN_STATUS);
    on.stop();

    // (c) An answer that is neither a success nor an error body, from a daemon of this
    // version.
    let (text, cause) = unread::<DaemonReloadRequest>(503, b"xyz");
    let on = canned(Canned::new().answer("daemon_reload", 503, "xyz").answer(
        "daemon_status",
        200,
        same(),
    ));
    let called = reload_on(&on).await;
    assert_unreadable(&called, &text, &cause);
    on.assert_requests(&RELOAD_THEN_STATUS);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_46_the_check_of_the_version_holds_for_status_secrets_and_vars() {
    let no_secrets = r#"{"space":"team","secrets":[],"added_later":true}"#;
    let no_vars = r#"{"space":"team","vars":{},"added_later":true}"#;

    // `pero status`: the answer that does not read is the one that names the other version.
    let on = canned(Canned::new().answer("daemon_status", 200, OTHER));
    let called = on.call(status, parsed::<StatusArgs>(&[])).await;
    let (text, _) = unread::<DaemonStatusRequest>(200, OTHER.as_bytes());
    assert_other_version(&called, &text);
    on.assert_requests(&[("daemon_status", "{}"), ("daemon_status", "{}")]);
    on.stop();

    // `pero secrets`.
    let on = canned(Canned::new().answer("daemon_status", 200, OTHER).answer(
        "secret_names",
        200,
        no_secrets,
    ));
    let called = on.call(secrets, parsed::<SecretsArgs>(&["team"])).await;
    let (text, _) = unread::<SecretNamesRequest>(200, no_secrets.as_bytes());
    assert_other_version(&called, &text);
    on.assert_requests(&[
        ("secret_names", r#"{"space":"team"}"#),
        ("daemon_status", "{}"),
    ]);
    on.stop();

    // `pero vars`.
    let on = canned(Canned::new().answer("daemon_status", 200, OTHER).answer(
        "space_vars",
        200,
        no_vars,
    ));
    let called = on.call(vars, parsed::<VarsArgs>(&["team"])).await;
    let (text, _) = unread::<SpaceVarsRequest>(200, no_vars.as_bytes());
    assert_other_version(&called, &text);
    on.assert_requests(&[
        ("space_vars", r#"{"space":"team"}"#),
        ("daemon_status", "{}"),
    ]);
    on.stop();
}

/// Design review 1, P3-3: V5 names the `daemon_status` of RL5 by name, and the cases 38 and 46
/// do not reach the check of the version there. The case follows from V5 and RL5 as the review
/// gives it.
#[tokio::test(flavor = "local")]
async fn review_p3_3_the_status_request_of_a_reload_without_entries_is_checked_for_the_version() {
    reads::<DaemonReloadRequest>(NONE);
    let on = canned(Canned::new().answer("daemon_reload", 200, NONE).answer(
        "daemon_status",
        200,
        OTHER,
    ));

    let called = reload_on(&on).await;

    let (text, _) = unread::<DaemonStatusRequest>(200, OTHER.as_bytes());
    assert_other_version(&called, &text);
    on.assert_requests(&[
        ("daemon_reload", "{}"),
        ("daemon_status", "{}"),
        ("daemon_status", "{}"),
    ]);
    on.stop();
}
