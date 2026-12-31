//! Cases 41 and 42: `run_log` behind the real server, on a socket (specification, LG1, LG2,
//! LG4, LC1, LC2, LR1, LF1, LF5 and LS6).
//!
//! `Served` of the harness serves `Commands::new(stub)` on the socket of a `Sandbox`, on a
//! thread of its own, and the test sends HTTP with `http_request`. What a call in the test
//! process cannot show: that the stub with its logs crosses to the server thread, that the
//! test lets a log grow and reads the state back on its own thread while the server runs,
//! and that the caller is the peer of the connection. So every seed names the user id of the
//! test itself, whatever it is: the user id 0 too, and a user id that the seed already has,
//! whose name the call then replaces.
//!
//! These tests start no process and send no signal. They wait only inside `Served::start`,
//! `Served::stop` and `http_request`, which have the watchdog of the harness: no step waits
//! for anything but the answer of its own request. The only socket is the Unix socket of the
//! `Sandbox` of the test, in its temporary folder.

use pero_acceptance::{Sandbox, Served, http_request};
use pero_api::server::{Commands, Limits, SocketAccess};
use pero_api::stub::Seed;
use pero_contracts::api::{AccessLevel, RunLogRequest, RunRef, command_path};
use pero_platform::current_uid;

use crate::seeds::{a, held1, held2, none, one, ro, rr, rs, run_done, run_of, steps};
use crate::support::{
    Answer, Members, Started, addr, assert_invalid_naming, assert_is, assert_log,
    assert_not_found_naming, checked, got, items, log_body, m, no_space, no_user, refused, space,
    start,
};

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
    /// `post("run_log", body)` of the test cases: the status of the answer is one that the
    /// command has (specification, 5.7), and an answer with the status 200 keeps the limits
    /// of its request, as `log` holds it.
    fn post(&self, body: &str) -> Answer {
        let answer = http_request(
            self.sb.socket(),
            "POST",
            &command_path("run_log"),
            &[],
            body.as_bytes(),
        );
        checked(
            &format!("run_log with the body {body:?} on the socket"),
            body,
            (answer.status, answer.body),
        )
    }

    /// `plog(a, step; members)` of the test cases: `post("run_log", body)` with the body of
    /// `log`.
    fn plog(&self, address: &RunRef, step_key: &str, members: Members) -> Answer {
        self.post(&log_body(address, step_key, &members))
    }

    /// `served.stop()`: every case ends with it.
    fn stop(self) {
        self.served.stop();
    }
}

#[test]
fn case_41_the_command_answers_the_peer_of_the_connection_on_the_socket() {
    let me = current_uid();
    let on = serve(
        steps()
            .user(me, "me")
            .grant(&space("sandbox"), "me", AccessLevel::Reader),
    );

    assert_log(
        "plog(RS, fetch)",
        &on.plog(&rs(), "fetch", m()),
        &got(items![s1 @ 0], 41),
    );
    assert_log(
        "plog(RS, fetch; attempt 1, after 41)",
        &on.plog(&rs(), "fetch", m().attempt(1).after(41)),
        &got(items![], 41),
    );
    assert_invalid_naming(
        "plog(RS, fetch; attempt 1, after 5)",
        &on.plog(&rs(), "fetch", m().attempt(1).after(5)),
        "5",
    );
    assert_is(
        "plog(RR, transform), in a space that the caller does not see",
        &on.plog(&rr(), "transform", m()),
        &no_space("team"),
    );
    let missing = addr("sandbox", "portal-export", none().run_id.as_str());
    assert_not_found_naming(
        "plog of an address without a run",
        &on.plog(&missing, "fetch", m()),
        missing.run_id.as_str(),
    );
    let body =
        r#"{"space":"sandbox","workflow":"portal-export","run_id":"2026-12-10T03-00-00Z_k7f2"}"#;
    assert_is(
        "run_log without a step",
        &on.post(body),
        &refused::<RunLogRequest>(body, 400),
    );

    on.started.assert_unchanged();
    on.stop();

    // A seed that names no user: the caller is the peer of the connection.
    let on = serve(Seed::new());
    assert_is(
        "plog(RS, fetch) by a user that the seed does not have",
        &on.plog(&rs(), "fetch", m()),
        &no_user(me),
    );
    on.started.assert_unchanged();
    on.stop();
}

#[test]
fn case_42_a_log_that_the_test_lets_grow_is_followed_on_the_socket() {
    let me = current_uid();
    let on = serve(one(held1().on(a())).user(me, "me").administrator("me"));
    let from = |position: u64| m().attempt(1).after(position);

    // On the thread of the test, while the server runs.
    // 1.
    assert_log(
        "1: plog(RO, fetch)",
        &on.plog(&ro(), "fetch", m()),
        &got(items![h1 @ 0], 44),
    );
    // 2.
    assert_log(
        "2: after 44 of HELD1",
        &on.plog(&ro(), "fetch", from(44)),
        &got(items![], 44),
    );
    // 3.
    on.started.set_run(run_of(held2().on(a())));
    assert_log(
        "3: after 44 of HELD2",
        &on.plog(&ro(), "fetch", from(44)),
        &got(items![h2 @ 44, h3 @ 87], 126),
    );
    // 4.
    on.started.set_run(run_done(held2().on(a())));
    assert_log(
        "4: after 126 of HELD2, ended",
        &on.plog(&ro(), "fetch", from(126)),
        &got(items![], 126).ended(),
    );
    // 5.
    assert_eq!(
        on.started.snapshot().run_seed(&ro()),
        Some(&run_done(held2().on(a())))
    );
    on.stop();
}
