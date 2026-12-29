//! Cases 44, 45, 48 to 50, 52, 54, 56 and 57: what the server does with a request and with
//! the call of `dispatch`, in the test process (specification, I1, Q1, Q3, Q4, R3, R4, N2 to
//! N5, M4, F2).
//!
//! `served` is the script served through `Served` with a `ManualClock` at `t0()` and
//! `Limits::default()`; requests go to `/v1/daemon_status` unless the case names another
//! path.

use pero_acceptance::{Sandbox, http_request, t0, wait_for};
use pero_api::server::{Limits, SocketAccess};
use pero_contracts::ManualClock;
use pero_contracts::api::{ErrorCode, MAX_REQUEST_BYTES};

use crate::support::{
    BIG_BYTES, Raw, Script, assert_is, assert_ok_empty, err, get, me, mode_of, one_answer,
    route_err, serve, serve_script, status_request,
};

#[test]
fn case_44_a_command_runs_to_its_end_without_its_client() {
    let (sb, _clock, script, _served) = serve();
    let mut x = Raw::connect(sb.socket());
    x.send(&status_request(b"wait"));
    wait_for("the script to be called once", || {
        (script.started() == 1).then_some(())
    });

    drop(x);
    script.open();

    wait_for("the call of the script to return", || {
        (script.finished() == 1).then_some(())
    });
    assert_eq!(script.dropped(), 0);
    assert_ok_empty(&get(&sb, b"{}"));
}

#[test]
fn case_45_connections_do_not_wait_for_each_other_and_commands_are_not_put_in_an_order() {
    let (sb, _clock, script, _served) = serve();
    let mut x = Raw::connect(sb.socket());
    x.send(&status_request(b"wait"));
    wait_for("the script to be called once", || {
        (script.started() == 1).then_some(())
    });

    // Answered while `x` waits.
    let y = get(&sb, b"{}");
    let mut z = Raw::connect(sb.socket());
    z.send(&status_request(b"wait"));
    wait_for("the script to be called a third time", || {
        (script.started() == 3).then_some(())
    });

    assert_ok_empty(&y);
    // `dispatch` was called while an earlier call had not returned, for the same command and
    // the same caller.
    assert_eq!(script.in_flight(), 2);

    script.open();

    assert_ok_empty(&one_answer(&x.rest()));
    assert_ok_empty(&one_answer(&z.rest()));
}

#[test]
fn case_48_a_status_from_200_to_599_is_sent_unchanged_and_any_other_is_internal() {
    let (sb, _clock, script, _served) = serve();

    for n in [200_u16, 201, 418, 599] {
        let a = get(&sb, format!("status {n}").as_bytes());

        assert_is(&a, &(n, b"xyz".to_vec()));
        assert_eq!(a.header("content-type"), Some("application/json"), "{n}");
    }
    for n in [0_u16, 99, 100, 199, 600, 999, 1000, 65535] {
        let b = get(&sb, format!("status {n}").as_bytes());

        let message = format!(
            "the dispatch answered daemon_status with the status {n}, which is not from 200 to 599"
        );
        assert_is(&b, &err(ErrorCode::Internal, &message));
        assert_eq!(b.status, 500, "{n}");
    }

    assert_eq!(script.started(), 12);
}

#[test]
fn case_49_a_dispatch_that_panics_is_answered_internal_and_the_server_goes_on() {
    let (sb, _clock, _script, served) = serve();

    let a = get(&sb, b"panic");
    let b = get(&sb, b"{}");

    assert_is(
        &a,
        &err(
            ErrorCode::Internal,
            "the command daemon_status failed inside the daemon",
        ),
    );
    assert_eq!(a.status, 500);
    assert_ok_empty(&b);
    assert!(!served.stopped());
}

#[test]
fn case_50_the_dispatch_gets_the_routed_command_the_caller_of_the_peer_and_the_whole_body() {
    let (sb, _clock, script, _served) = serve();
    let odd: &[u8] = b"any\x00\xff";
    let full = vec![b' '; MAX_REQUEST_BYTES];
    let beyond = vec![b' '; MAX_REQUEST_BYTES + 1];

    // (a) Headers that the server does not look at, and a body that is no text.
    let a = http_request(
        sb.socket(),
        "POST",
        "/v1/workflow_list",
        &[("Content-Type", "text/plain"), ("X-Pero-User", "root")],
        odd,
    );
    // (b) No body.
    let b = http_request(sb.socket(), "POST", "/v1/run_start", &[], b"");
    // (c) A body of exactly the limit, and (d) one byte more.
    let c = get(&sb, &full);
    let d = get(&sb, &beyond);

    assert_ok_empty(&a);
    assert_ok_empty(&b);
    assert_ok_empty(&c);
    let message = "the request of daemon_status has more than 1048576 bytes";
    assert_is(&d, &err(ErrorCode::TooLarge, message));
    assert_eq!(d.status, 413);
    // The caller is the user of the test in every record, whatever the request said, and the
    // request beyond the limit was not dispatched.
    let record = script.record();
    assert_eq!(record.len(), 3, "{:?}", names_of(&record));
    assert_eq!(record[0], ("workflow_list".to_owned(), me(), odd.to_vec()));
    assert_eq!(record[1], ("run_start".to_owned(), me(), Vec::new()));
    assert_eq!(record[2].0, "daemon_status");
    assert_eq!(record[2].1, me());
    assert!(record[2].2 == full, "{} bytes", record[2].2.len());
}

/// The command names of a record, for a message.
fn names_of(record: &[crate::support::Call]) -> Vec<&str> {
    record.iter().map(|(name, _, _)| name.as_str()).collect()
}

#[test]
fn case_52_the_server_does_not_limit_the_size_of_an_answer() {
    let (sb, _clock, _script, _served) = serve();

    let a = get(&sb, b"big");

    assert_eq!(a.status, 200);
    assert_eq!(a.body.len(), BIG_BYTES);
    assert!(a.body.iter().all(|byte| *byte == b'x'));
}

#[test]
fn case_54_the_socket_file_has_the_mode_of_its_access() {
    // Two servers, one after the other, on the socket of a sandbox each.
    for (access, mode) in [
        (SocketAccess::Everyone, 0o666),
        (SocketAccess::Owner, 0o600),
    ] {
        let sb = Sandbox::new();
        let clock = ManualClock::new(t0());
        let script = Script::new();

        let served = serve_script(&sb, access, &clock, Limits::default(), &script);

        assert_eq!(mode_of(sb.socket()), mode, "{access:?}");
        assert_ok_empty(&get(&sb, b"{}"));
        served.stop();
    }
}

#[test]
fn case_56_a_connection_without_a_byte_is_nothing() {
    let (sb, _clock, script, _served) = serve();

    drop(Raw::connect(sb.socket()));
    let mut c = Raw::connect(sb.socket());
    c.close_sending();
    let rest = c.rest();
    let last = get(&sb, b"{}");

    assert_eq!(rest, b"");
    assert_ok_empty(&last);
    assert_eq!(script.started(), 1);
}

#[test]
fn case_57_the_route_decides_before_the_body_does_and_the_body_is_read_first() {
    let (sb, _clock, script, _served) = serve();
    let beyond = vec![b' '; MAX_REQUEST_BYTES + 1];

    // Both answers come although the body is beyond the limit: it was read before the answer
    // was sent.
    let a = http_request(sb.socket(), "GET", "/v1/daemon_status", &[], &beyond);
    let b = http_request(sb.socket(), "POST", "/v1/nope", &[], &beyond);

    assert_is(&a, &route_err("GET", "/v1/daemon_status"));
    assert_eq!(a.status, 405);
    assert_is(&b, &route_err("POST", "/v1/nope"));
    assert_eq!(b.status, 404);
    assert_eq!(script.started(), 0);
}
