//! Cases 56 to 59: the stub behind the real server, on a socket (specification, G1, V1, V2,
//! W7, G7, X1 to X3 and Q2).
//!
//! `Served` of the harness serves `Commands::new(stub)` on the socket of a `Sandbox`, on a
//! thread of its own, and the test sends HTTP with `http_request`. What a call in the test
//! process cannot show: that the stub crosses to the server thread, that the test reads the
//! state back on its own thread while the server runs, and that the caller is the peer of the
//! connection. So every seed names the user id of the test itself, whatever it is: the user id
//! 0 too, and a user id that the seed already has, whose name the call then replaces.
//!
//! These tests start no process and send no signal. They wait only inside `Served::start`,
//! `Served::stop` and `http_request`, which have the watchdog of the harness.

use pero_acceptance::{Sandbox, Served, http_request};
use pero_api::server::{Commands, Limits, SocketAccess, workflow_schema_response};
use pero_api::stub::Seed;
use pero_contracts::api::{
    AccessLevel, DaemonStatus, DaemonStatusRequest, WorkflowDetail, WorkflowSchemaRequest,
    WorkflowShowRequest, command_path, decode_response, encode_response,
};
use pero_platform::current_uid;

use crate::support::{
    Answer, R, Started, assert_exactly, assert_is, assert_json, base, empty, list_of, low,
    no_space, no_user, recorded, show, space, start, with_schedule, workflow,
};
use crate::values::{S_ADHOC, S_PORTAL, S_PRUNE};

/// A stub that is served on the socket of a sandbox.
struct OnSocket {
    // The server comes first: it is dropped, and with that told to stop, before the folder of
    // its socket goes.
    served: Served,
    started: Started,
    sb: Sandbox,
}

/// `start(seed)`, and `served` of the test cases: the test keeps the stub and the clock, and
/// the server gets a clone of each.
fn serve(seed: Seed) -> OnSocket {
    let sb = Sandbox::new();
    let started = start(seed);
    let served_stub = started.stub.clone();
    let served = Served::start(
        sb.socket(),
        SocketAccess::Owner,
        started.clock.clone(),
        Limits::default(),
        move || Commands::new(served_stub),
    );
    OnSocket {
        served,
        started,
        sb,
    }
}

impl OnSocket {
    /// `post(name, body)` of the test cases.
    fn post(&self, name: &str, body: &str) -> Answer {
        let answer = http_request(
            self.sb.socket(),
            "POST",
            &command_path(name),
            &[],
            body.as_bytes(),
        );
        (answer.status, answer.body)
    }

    /// `served.stop()`: every case ends with it.
    fn stop(self) {
        self.served.stop();
    }
}

/// `BASE` with the user of the test under the name `me`.
fn base_with_me() -> Seed {
    base().user(current_uid(), "me")
}

#[test]
fn case_56_the_stub_is_served_by_the_real_server() {
    let on = serve(base_with_me().administrator("me"));

    assert_exactly(
        "workflow_list on the socket",
        &on.post("workflow_list", "{}"),
        &list_of(&[S_ADHOC, S_PRUNE, S_PORTAL]),
    );
    assert_is(
        "workflow_schema on the socket, with no body",
        &on.post("workflow_schema", ""),
        &encode_response::<WorkflowSchemaRequest>(&Ok(workflow_schema_response())),
    );

    on.started.assert_unchanged();
    on.stop();
}

#[test]
fn case_57_a_resume_on_the_socket_is_read_back_while_the_server_runs() {
    let seed = base_with_me().administrator("me");
    let on = serve(seed.clone());
    on.started.at(42);

    assert_json(
        "workflow_resume on the socket",
        &on.post("workflow_resume", R),
        &with_schedule(
            S_PORTAL,
            r#"{"definition":{"cron":"0 3 * * *","timezone":"Europe/Warsaw"},"paused":false,"changed":{"at":"2026-12-25T03:00:42.000Z","by":{"kind":"user","name":"me"}},"active":true}"#,
        ),
    );

    // On the thread of the test, while the server runs: the time of the clock of the test and
    // the name that the seed gives the peer of the connection.
    let state = recorded("team", "portal-export", false, 42, "me");
    assert_eq!(
        on.started
            .stub
            .snapshot()
            .paused_state(&space("team"), &workflow("portal-export")),
        Some(&state)
    );

    let shown = on.post("workflow_show", R);
    assert_eq!(shown.0, 200, "{}", show(&shown));
    let detail: WorkflowDetail = match decode_response::<WorkflowShowRequest>(shown.0, &shown.1) {
        Ok(detail) => detail,
        Err(error) => panic!("the answer is no detail of a workflow: {error}"),
    };
    assert!(!detail.summary.schedule.paused);

    on.started.assert_state(&seed.paused(state));
    on.stop();
}

#[test]
fn case_58_the_peer_of_a_connection_is_nobody_for_a_seed_without_users() {
    let me = current_uid();
    let on = serve(empty());

    assert_is(
        "daemon_status on the socket, with no body",
        &on.post("daemon_status", ""),
        &no_user(me),
    );
    assert_is(
        "workflow_schema on the socket",
        &on.post("workflow_schema", "{}"),
        &no_user(me),
    );

    on.started.assert_unchanged();
    on.stop();
}

#[test]
fn case_59_the_peer_of_a_connection_has_the_level_that_the_seed_gives_its_name() {
    let on = serve(base_with_me().grant(&space("team"), "me", AccessLevel::Reader));

    assert_is(
        "workflow_pause on the socket by a reader",
        &on.post("workflow_pause", R),
        &low("workflow_pause", "team", "reader"),
    );
    assert_is(
        "workflow_show of a space without a level",
        &on.post(
            "workflow_show",
            r#"{"space":"sandbox","workflow":"adhoc-report"}"#,
        ),
        &no_space("sandbox"),
    );

    let answer = on.post("daemon_status", "{}");
    assert_eq!(answer.0, 200, "{}", show(&answer));
    let status: DaemonStatus = match decode_response::<DaemonStatusRequest>(answer.0, &answer.1) {
        Ok(status) => status,
        Err(error) => panic!("the answer is no status of the daemon: {error}"),
    };
    let found: Vec<(&str, AccessLevel)> = status
        .spaces
        .iter()
        .map(|entry| (entry.space.as_str(), entry.level))
        .collect();
    assert_eq!(found, [("team", AccessLevel::Reader)]);

    on.started.assert_unchanged();
    on.stop();
}
