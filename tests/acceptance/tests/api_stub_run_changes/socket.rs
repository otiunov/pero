//! Cases 38 and 39: the four commands behind the real server, on a socket (specification,
//! CG1 to CG3, CG7, CC1 and CC3).
//!
//! `Served` of the harness serves `Commands::new(stub)` on the socket of a `Sandbox`, on a
//! thread of its own, and the test sends HTTP with `http_request`. What a call in the test
//! process cannot show: that the stub with its commands crosses to the server thread, that
//! the test reads the state back on its own thread while the server runs, and that the caller
//! is the peer of the connection. So every seed names the user id of the test itself,
//! whatever it is: the user id 0 too, and a user id that the seed already has, whose name the
//! call then replaces.
//!
//! These tests start no process and send no signal. They wait only inside `Served::start`,
//! `Served::stop` and `http_request`, which have the watchdog of the harness. The only socket
//! is the Unix socket of the `Sandbox` of the test, in its temporary folder.

use pero_acceptance::{Sandbox, Served, http_request};
use pero_api::server::{Commands, Limits, SocketAccess};
use pero_api::stub::Seed;
use pero_contracts::api::{
    AccessLevel, RunCancelRequest, RunRerunRequest, RunResumeRequest, RunStartRequest, command_path,
};
use pero_contracts::state::RunRequestKind::Resume;
use pero_platform::current_uid;

use crate::seeds::{b, e, l, n4, p, r_l, rq};
use crate::support::{
    Answer, Started, assert_conflict_naming, assert_invalid_naming, assert_is, assert_json,
    assert_not_found_naming, assert_ok, assert_reads, json, low, named_body, no_user, ok_json,
    ref_of, refused, rerun_body, show, space, start, start_body, t,
};
use crate::values::{BY_ME, run_of, s_n4, with};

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
    /// `post(name, body)` of the test cases. No answer has the status 503: the stub serves
    /// every command (CG1).
    fn post(&self, name: &str, body: &str) -> Answer {
        let answer = http_request(
            self.sb.socket(),
            "POST",
            &command_path(name),
            &[],
            body.as_bytes(),
        );
        let answer = (answer.status, answer.body);
        assert_ne!(
            answer.0,
            503,
            "{name} with the body {body:?} on the socket: {}",
            show(&answer)
        );
        answer
    }

    /// `served.stop()`: every case ends with it.
    fn stop(self) {
        self.served.stop();
    }
}

#[test]
fn case_38_the_four_commands_are_served_to_the_peer_of_the_connection() {
    let me = current_uid();
    let on = serve(
        rq().user(me, "me")
            .grant(&space("sandbox"), "me", AccessLevel::Member),
    );
    let created = n4().run_ref();
    // `S_N4` but for the one who started the run: the user of the test.
    let summary = with(&s_n4(), &[("started_by", BY_ME)]);

    assert_json(
        "run_start of typed",
        &on.post("run_start", &named_body("sandbox", "typed")),
        &run_of(&summary),
    );
    // The created run is shown at once.
    let shown = ok_json(
        "run_show of the created run",
        &on.post("run_show", &ref_of(&created)),
    );
    assert!(
        shown.get("run") == Some(&json(&summary)),
        "run_show of the created run is answered with {shown}, and its run is not {summary}"
    );
    assert_json(
        "run_cancel of the created run",
        &on.post("run_cancel", &ref_of(&created)),
        &run_of(&with(&summary, &[("cancel_requested", "true")])),
    );
    assert_ok("run_resume of L", &on.post("run_resume", &ref_of(&l())));
    // Read on the thread of the test, while the server runs: the request has the name of the
    // peer of the connection, and the time of the clock.
    on.started.assert_run(&r_l().request(Resume, "me", t(0)));
    on.stop();
}

#[test]
fn case_39_the_errors_of_the_four_commands_cross_the_socket() {
    let me = current_uid();

    // A reader, and a body that is no request.
    let on = serve(
        rq().user(me, "me")
            .grant(&space("sandbox"), "me", AccessLevel::Reader),
    );
    assert_is(
        "run_start of typed by a reader",
        &on.post("run_start", &named_body("sandbox", "typed")),
        &low("run_start", "sandbox"),
    );
    let body = r#"{"space":"sandbox"}"#;
    assert_is(
        "run_cancel without a workflow and a run id",
        &on.post("run_cancel", body),
        &refused::<RunCancelRequest>(body),
    );
    on.started.assert_unchanged();
    on.stop();

    // An administrator: the checks of the commands themselves.
    let on = serve(rq().user(me, "me").administrator("me"));
    assert_not_found_naming(
        "run_start of ghost",
        &on.post("run_start", &named_body("sandbox", "ghost")),
        "ghost",
    );
    assert_invalid_naming(
        "run_start of typed with a text for count",
        &on.post(
            "run_start",
            &start_body("sandbox", "typed", r#"{"count":"250"}"#),
        ),
        "count",
    );
    // A run that is running does not need attention.
    assert_conflict_naming(
        "run_resume of P",
        &on.post("run_resume", &ref_of(&p())),
        p().run_id.as_str(),
    );
    // A finished run.
    assert_conflict_naming(
        "run_cancel of E",
        &on.post("run_cancel", &ref_of(&e())),
        e().run_id.as_str(),
    );
    on.started.assert_unchanged();
    on.stop();

    // A seed without the user of the test: the caller is the peer of the connection.
    let on = serve(Seed::new());
    let start_of_typed = named_body("sandbox", "typed");
    let rerun_of_b = rerun_body(&b(), "report");
    let resume_of_l = ref_of(&l());
    let cancel_of_p = ref_of(&p());
    assert_reads::<RunStartRequest>(&start_of_typed);
    assert_reads::<RunRerunRequest>(&rerun_of_b);
    assert_reads::<RunResumeRequest>(&resume_of_l);
    assert_reads::<RunCancelRequest>(&cancel_of_p);
    for (name, body) in [
        ("run_start", &start_of_typed),
        ("run_rerun", &rerun_of_b),
        ("run_resume", &resume_of_l),
        ("run_cancel", &cancel_of_p),
    ] {
        assert_is(
            &format!("{name} by a user that the seed does not have"),
            &on.post(name, body),
            &no_user(me),
        );
    }
    on.started.assert_unchanged();
    on.stop();
}
