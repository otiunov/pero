//! Cases 40 to 43 and 55: the stop of the server, in the test process (specification, Z2 to
//! Z6, N3, T3, Q1).
//!
//! `served` is the script served through `Served` with a `ManualClock` at `t0()` and
//! `Limits::default()`; requests go to `/v1/daemon_status`.

use pero_acceptance::{Sandbox, Served, http_request, wait_for};
use pero_contracts::ManualClock;
use pero_contracts::api::ErrorCode;

use crate::support::{
    Raw, Script, assert_is, assert_ok_empty, err, get, is_socket, names_nothing, one_answer,
    route_err, secs, serve, status_request, t,
};

/// The start of the cases 40 to 42: `served`, and a connection `x` whose command waits in
/// the script.
fn with_a_command_in_flight() -> (Sandbox, ManualClock, Script, Served, Raw) {
    let (sb, clock, script, served) = serve();
    let mut x = Raw::connect(sb.socket());
    x.send(&status_request(b"wait"));
    wait_for("the script to be called once", || {
        (script.started() == 1).then_some(())
    });
    (sb, clock, script, served, x)
}

#[test]
fn case_40_a_stop_answers_unavailable_and_waits_for_the_command_in_flight() {
    let (sb, _clock, script, served, mut x) = with_a_command_in_flight();

    served.begin_stop();
    let y = get(&sb, b"{}");

    assert_is(&y, &err(ErrorCode::Unavailable, "the daemon is stopping"));
    assert_eq!(y.status, 503);
    assert_eq!(script.started(), 1);
    // A command is in flight, so the server has not stopped and its socket file is there.
    assert!(!served.stopped());
    assert!(is_socket(sb.socket()));

    script.open();

    assert_ok_empty(&one_answer(&x.rest()));
    wait_for("the server to stop", || served.stopped().then_some(()));
    assert!(names_nothing(sb.socket()));
    assert_eq!(script.finished(), 1);
    assert_eq!(script.dropped(), 0);
}

#[test]
fn case_41_while_the_server_stops_the_route_answers_as_always() {
    let (sb, _clock, script, served, _x) = with_a_command_in_flight();
    served.begin_stop();

    let unknown = http_request(sb.socket(), "POST", "/v1/nope", &[], b"{}");
    let method = http_request(sb.socket(), "GET", "/v1/daemon_status", &[], b"");

    assert_is(&unknown, &route_err("POST", "/v1/nope"));
    assert_eq!(unknown.status, 404);
    assert_is(&method, &route_err("GET", "/v1/daemon_status"));
    assert_eq!(method.status, 405);
    assert_eq!(method.header("allow"), Some("POST"));
    assert_eq!(script.started(), 1);

    script.open();
    served.stop();
}

#[test]
fn case_42_a_stop_drops_a_command_that_is_still_running_after_the_drain_time() {
    let (sb, clock, script, served, mut x) = with_a_command_in_flight();
    served.begin_stop();
    wait_for("the sleep of the stop, until T(10)", || {
        (clock.next_deadline() == Some(t(10))).then_some(())
    });
    // The one sleep is the one of the stop: the command in flight holds none.
    assert_eq!(clock.pending_sleeps(), 1);
    assert!(!served.stopped());

    clock.advance(secs(10));

    wait_for("the server to stop", || served.stopped().then_some(()));
    assert_eq!(x.rest(), b"");
    // The command was dropped where it waited.
    assert_eq!(script.started(), 1);
    assert_eq!(script.finished(), 0);
    assert_eq!(script.dropped(), 1);
    assert!(names_nothing(sb.socket()));
}

#[test]
fn case_43_a_connection_without_a_command_does_not_hold_the_stop() {
    let (sb, clock, script, served) = serve();
    let mut c = Raw::connect(sb.socket());
    c.send(b"POST /v1/daemon_status HTTP/1.1\r\nHost: pe");
    wait_for("the sleep of the request of the connection", || {
        (clock.pending_sleeps() == 1).then_some(())
    });

    served.begin_stop();

    // The clock is not moved: nothing is busy, so nothing is waited for.
    wait_for("the server to stop", || served.stopped().then_some(()));
    assert_eq!(c.rest(), b"");
    assert_eq!(clock.pending_sleeps(), 0);
    assert_eq!(script.started(), 0);
    assert!(names_nothing(sb.socket()));
}

#[test]
fn case_55_a_stop_removes_only_the_socket_file_that_the_server_created() {
    // (a) The socket file is moved away, and another file takes its path.
    let (sb, _clock, _script, served) = serve();
    let moved = sb.socket().with_file_name("moved.sock");
    std::fs::rename(sb.socket(), &moved).unwrap();
    std::fs::write(sb.socket(), b"keep").unwrap();

    served.stop();

    assert_eq!(std::fs::read(sb.socket()).unwrap(), b"keep");
    assert!(is_socket(&moved));

    // (b) The socket file is gone: the test removes it, in the temporary folder of its
    // sandbox. The stop still returns.
    let (sb, _clock, _script, served) = serve();
    std::fs::remove_file(sb.socket()).unwrap();

    served.stop();
}
