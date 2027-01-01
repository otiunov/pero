//! Cases 37 to 39: the requests of `pero reload`, and an answer without entries (specification,
//! RL1, RL5, RL6 and 5.7).
//!
//! Every case serves the `Canned` dispatch of `support`, which records the requests.

use pero_api::cli::{CliError, ReloadArgs, reload};
use pero_api::client::ClientError;
use pero_contracts::api::{DaemonReloadRequest, DaemonStatusRequest, ErrorCode, ResponseError};

use crate::support::{
    Canned, NO_SPACE_OF_THE_CALLER, NONE, NOTHING_CHANGED, ONE, On, canned, lines, parsed, reads,
};

/// `canned` with `daemon_reload` → 200 `NONE` and `daemon_status` → 200 and this body.
fn empty_reload_with_status(status: &str) -> On {
    reads::<DaemonReloadRequest>(NONE);
    reads::<DaemonStatusRequest>(status);
    canned(
        Canned::new()
            .answer("daemon_reload", 200, NONE)
            .answer("daemon_status", 200, status),
    )
}

#[tokio::test(flavor = "local")]
async fn case_37_a_reload_without_entries_asks_the_status_unless_json_is_given() {
    // (a) No space is named.
    let on = empty_reload_with_status(ONE);
    let called = on.call(reload, parsed::<ReloadArgs>(&[])).await;
    called.assert_ok(NOTHING_CHANGED);
    on.assert_requests(&[("daemon_reload", "{}"), ("daemon_status", "{}")]);
    on.stop();

    // (b) The space `team` is named.
    let on = empty_reload_with_status(ONE);
    let called = on.call(reload, parsed::<ReloadArgs>(&["team"])).await;
    called.assert_ok(NOTHING_CHANGED);
    on.assert_requests(&[
        ("daemon_reload", r#"{"space":"team"}"#),
        ("daemon_status", "{}"),
    ]);
    on.stop();

    // (c) With `--json` the answer is written, and no second request is sent.
    let on = empty_reload_with_status(ONE);
    let called = on.call(reload, parsed::<ReloadArgs>(&["--json"])).await;
    called.assert_ok(&lines(&[r#"{"files":[]}"#]));
    on.assert_requests(&[("daemon_reload", "{}")]);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_38_a_status_that_fails_after_a_reload_without_entries_fails_the_command() {
    reads::<DaemonReloadRequest>(NONE);
    let on = canned(Canned::new().answer("daemon_reload", 200, NONE).error(
        "daemon_status",
        ErrorCode::Internal,
        "the status cannot be read",
    ));

    let called = on.call(reload, parsed::<ReloadArgs>(&[])).await;

    let error = called.assert_failed_silently();
    assert!(
        matches!(
            error,
            CliError::Client(ClientError::Response(ResponseError::Api(api)))
                if api.code == ErrorCode::Internal
        ),
        "{error:?}"
    );
    assert_eq!(called.line(), "the status cannot be read");
    on.assert_requests(&[("daemon_reload", "{}"), ("daemon_status", "{}")]);
    on.stop();
}

#[tokio::test(flavor = "local")]
async fn case_39_a_reload_that_reloaded_no_space_says_why() {
    // `ONE` changed in two ways: the level of `team` is `reader`, and a second space,
    // `sandbox`, is API-managed with the caller as a member. So no space of the answer is
    // folder-managed with the caller as a member or an administrator.
    let status = r#"{"version":"0.9.0-test","steps":{"limit":8,"running":0,"waiting":0},"spaces":[{"space":"sandbox","level":"member","managed_by":"api","timezone":"UTC","schedules_on":true,"pools":{}},{"space":"team","level":"reader","managed_by":"folder","timezone":"UTC","schedules_on":true,"pools":{}}]}"#;

    // (a) No space is named.
    let on = empty_reload_with_status(status);
    let called = on.call(reload, parsed::<ReloadArgs>(&[])).await;
    called.assert_ok(NO_SPACE_OF_THE_CALLER);
    on.stop();

    // (b) The space `team` is named. No daemon gives this answer, since a reader is refused a
    // reload of the space; the case holds the rule of 5.7 as it is written.
    let on = empty_reload_with_status(status);
    let called = on.call(reload, parsed::<ReloadArgs>(&["team"])).await;
    called.assert_ok(&lines(&[
        "no space was reloaded: the space team is not managed through its folder",
    ]));
    on.stop();

    // (c) is not in the list of the case. 5.7: when the command named a space, only that space
    // can be in `R`. Here `team` is folder-managed with the caller as a member, and the named
    // space `sandbox` is API-managed: the other space does not make the reload one that
    // reloaded something.
    let status = r#"{"version":"0.9.0-test","steps":{"limit":8,"running":0,"waiting":0},"spaces":[{"space":"sandbox","level":"member","managed_by":"api","timezone":"UTC","schedules_on":true,"pools":{}},{"space":"team","level":"member","managed_by":"folder","timezone":"UTC","schedules_on":true,"pools":{}}]}"#;
    let on = empty_reload_with_status(status);
    let called = on.call(reload, parsed::<ReloadArgs>(&["sandbox"])).await;
    called.assert_ok(&lines(&[
        "no space was reloaded: the space sandbox is not managed through its folder",
    ]));
    on.stop();
}
