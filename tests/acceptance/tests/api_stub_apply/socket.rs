//! Cases 37 and 38: the three commands behind the real server, on a socket (specification,
//! GE1, GE2 and GE3, with AP1, AP2, AP5, DL2 and DL3).
//!
//! `Served` of the harness serves `Commands::new(stub)` on the socket of a `Sandbox`, on a
//! thread of its own, and the test sends HTTP with `http_request`. The caller is the peer of
//! the connection, so the seed names the user id of the test itself, whatever it is: the user
//! id 0 too, and a user id that `BASE` gives another name, whose place `me` then takes. The two
//! cases call as `me` only.
//!
//! These tests start no process and send no signal. They wait only inside `Served::start`,
//! `Served::stop` and `http_request`, which have the watchdog of the harness. The body of
//! `MAX_REQUEST_BYTES + 1` bytes of case 2 is not sent here: on a socket the connection
//! answers it, with another message (150, Q4).

use pero_acceptance::{Sandbox, Served, http_request};
use pero_api::server::{Commands, Limits, SocketAccess};
use pero_api::stub::Seed;
use pero_contracts::api::{AccessLevel, command_path};
use pero_platform::current_uid;
use serde_json::json;

use crate::support::{
    Answer, ROOT, Started, THREE_LAYERS, assert_conflict_naming, assert_is,
    assert_not_found_naming, base, file_body, l1, named_body, ok_json, refusal, report_of, show,
    space, start,
};
use crate::values::{NIGHTLY, UNREAD, YM2};

/// A stub that is served on the socket of a sandbox.
struct OnSocket {
    // The server comes first: it is dropped, and with that told to stop, before the folder of
    // its socket goes.
    served: Served,
    started: Started,
    sb: Sandbox,
}

/// `SERVED` of the test cases: `BASE` with the user of the test under the name `me`, a member
/// of `sandbox` and of `team`.
fn served_seed() -> Seed {
    base()
        .user(current_uid(), "me")
        .grant(&space("sandbox"), "me", AccessLevel::Member)
        .grant(&space("team"), "me", AccessLevel::Member)
}

/// `start(SERVED)`, served as the cases 56 to 59 of 154 do: the test keeps the stub and the
/// clock, and the server gets a clone of each.
fn serve() -> OnSocket {
    let sb = Sandbox::new();
    let started = start(served_seed());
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

#[test]
fn case_37_the_three_commands_are_served_by_the_real_server() {
    let on = serve();
    let body = file_body("sandbox", NIGHTLY, Some(ROOT), None);

    let report = report_of(
        "workflow_check on the socket",
        &on.post("workflow_check", &body),
    );
    assert_eq!(report.layers, THREE_LAYERS);
    assert!(report.findings.is_empty(), "{report:?}");

    // The same members: the name that the seed gives the peer of the connection is recorded.
    let answer = on.post("workflow_apply", &body);
    let applied = ok_json("workflow_apply on the socket", &answer);
    assert_eq!(applied["outcome"], "created", "{}", show(&answer));
    assert_eq!(
        applied["accepted"]["accepted_by"],
        json!({"kind": "user", "name": "me"}),
        "{}",
        show(&answer)
    );
    // On the thread of the test, while the server runs.
    assert!(on.started.accepted("sandbox", "nightly-load").is_some());

    let answer = on.post("workflow_delete", &named_body("sandbox", "nightly-load"));
    assert_eq!(answer.0, 200, "workflow_delete: {}", show(&answer));
    assert!(on.started.accepted("sandbox", "nightly-load").is_none());

    on.stop();
}

#[test]
fn case_38_the_errors_of_the_three_commands_on_the_socket_change_nothing() {
    let on = serve();

    assert_conflict_naming(
        "workflow_apply in a folder-managed space, on the socket",
        &on.post("workflow_apply", &file_body("team", YM2, None, None)),
        &["team"],
    );
    // The value of the contract: the status 422 and those bytes.
    assert_is(
        "workflow_apply of a text that does not read, on the socket",
        &on.post("workflow_apply", &file_body("sandbox", UNREAD, None, None)),
        &refusal("L1 of UNREAD", &l1(UNREAD)),
    );
    assert_not_found_naming(
        "workflow_delete of a workflow that does not exist, on the socket",
        &on.post("workflow_delete", &named_body("sandbox", "ghost")),
        &["ghost"],
    );

    on.started.assert_unchanged();
    on.stop();
}
