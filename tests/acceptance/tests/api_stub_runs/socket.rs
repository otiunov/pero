//! Cases 38 and 39: the two commands behind the real server, on a socket (specification, RG1,
//! RG2, RC1 to RC3, RV2 and RV4).
//!
//! `Served` of the harness serves `Commands::new(stub)` on the socket of a `Sandbox`, on a
//! thread of its own, and the test sends HTTP with `http_request`. What a call in the test
//! process cannot show: that the stub with its runs crosses to the server thread, that the
//! test puts a run in place and reads the state back on its own thread while the server runs,
//! and that the caller is the peer of the connection. So every seed names the user id of the
//! test itself, whatever it is: the user id 0 too, and a user id that the seed already has,
//! whose name the call then replaces.
//!
//! These tests start no process and send no signal. They wait only inside `Served::start`,
//! `Served::stop` and `http_request`, which have the watchdog of the harness. The only socket
//! is the Unix socket of the `Sandbox` of the test, in its temporary folder.

use pero_acceptance::{Sandbox, Served, http_request};
use pero_api::server::{Commands, Limits, SocketAccess};
use pero_api::stub::Seed;
use pero_contracts::api::{AccessLevel, RunShowRequest, command_path};
use pero_platform::current_uid;

use crate::seeds::{empty, none, q1, q1_done, q1_run, runs, xr};
use crate::support::{
    Answer, NO_RUNS, Started, addr_of, assert_exactly, assert_is, assert_json,
    assert_not_found_naming, checked, no_space, no_user, ref_of, refused, runs_of, space, start,
};
use crate::values::{D_Q1, D_Q1_DONE, D_Q1_RUN, S_E1, S_E2, S_Q1};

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
    /// `post(name, body)` of the test cases, for the two commands of this task: the status of
    /// the answer is one that they have (specification, 5.6).
    fn post(&self, name: &str, body: &str) -> Answer {
        let answer = http_request(
            self.sb.socket(),
            "POST",
            &command_path(name),
            &[],
            body.as_bytes(),
        );
        checked(
            &format!("{name} with the body {body:?} on the socket"),
            (answer.status, answer.body),
        )
    }

    /// `served.stop()`: every case ends with it.
    fn stop(self) {
        self.served.stop();
    }
}

#[test]
fn case_38_the_two_commands_answer_the_peer_of_the_connection_on_the_socket() {
    let me = current_uid();
    let on = serve(
        runs()
            .seed
            .user(me, "me")
            .grant(&space("sandbox"), "me", AccessLevel::Reader),
    );

    // No body is the request without a member: the runs of the spaces of the caller.
    assert_json(
        "run_list without a body",
        &on.post("run_list", ""),
        &runs_of(&[S_Q1, S_E1, S_E2], None),
    );
    assert_json(
        "run_list, active, limit 1",
        &on.post("run_list", r#"{"active":true,"limit":1}"#),
        &runs_of(&[S_Q1], None),
    );
    assert_json("run_show of Q1", &on.post("run_show", &ref_of(&q1())), D_Q1);
    assert_is(
        "run_show of XR, in a space that the caller does not see",
        &on.post("run_show", &ref_of(&xr())),
        &no_space("team"),
    );
    let body = r#"{"space":"sandbox","workflow":"adhoc-report"}"#;
    assert_is(
        "run_show without a run id",
        &on.post("run_show", body),
        &refused::<RunShowRequest>(body, 400),
    );
    let missing = addr_of("sandbox", "adhoc-report", none().run_id);
    assert_not_found_naming(
        "run_show of an address without a run",
        &on.post("run_show", &ref_of(&missing)),
        missing.run_id.as_str(),
    );

    on.started.assert_unchanged();
    on.stop();
}

#[test]
fn case_39_a_run_that_the_test_puts_in_place_is_answered_by_the_server() {
    let me = current_uid();
    let on = serve(runs().seed.user(me, "me").administrator("me"));

    // On the thread of the test, while the server runs.
    on.started.set_run(q1_run());
    assert_json(
        "run_show of Q1, which runs",
        &on.post("run_show", &ref_of(&q1())),
        D_Q1_RUN,
    );

    on.started.set_run(q1_done());
    assert_exactly(
        "the active runs of sandbox, when Q1 has ended",
        &on.post("run_list", r#"{"space":"sandbox","active":true}"#),
        NO_RUNS,
    );
    assert_json(
        "run_show of Q1, which has ended",
        &on.post("run_show", &ref_of(&q1())),
        D_Q1_DONE,
    );
    assert_eq!(on.started.snapshot().run_seed(&q1()), Some(&q1_done()));
    on.stop();

    // A seed without the user of the test: the caller is the peer of the connection.
    let on = serve(empty());
    assert_is(
        "run_list by a user that the seed does not have",
        &on.post("run_list", ""),
        &no_user(me),
    );
    assert_is(
        "run_show by a user that the seed does not have",
        &on.post("run_show", &ref_of(&q1())),
        &no_user(me),
    );
    on.started.assert_unchanged();
    on.stop();
}
