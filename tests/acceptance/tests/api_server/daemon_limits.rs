//! Cases 33 to 36: the time limit of a request and the limit on open connections, seen
//! through the daemon (specification, T1, T2, N6).
//!
//! The daemon takes its time from the test clock file of the sandbox. A limit is seen by
//! replacing that file, never by waiting.
//!
//! Start of every case: `sb` with `hello`, and `daemon`.

use std::sync::{Mutex, MutexGuard, PoisonError};

use pero_acceptance::{Daemon, Sandbox, wait_for};

use crate::support::{
    Raw, assert_is, assert_schema, assert_serves, data, has_line, head, one_answer, route_err,
    secs, started, t,
};

/// The 25 bytes of the interim answer to `Expect: 100-continue`.
const CONTINUE: &[u8] = b"HTTP/1.1 100 Continue\r\n\r\n";

/// Cases 35 and 36 hold 65 connections each, and the tests of a target run side by side. The
/// default limit of macOS is 256 descriptors for a process, so the two share this lock and
/// never run at the same time.
static MANY_DESCRIPTORS: Mutex<()> = Mutex::new(());

fn many_descriptors() -> MutexGuard<'static, ()> {
    // A failure of the other case must not fail this one too.
    MANY_DESCRIPTORS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

#[test]
fn case_33_a_request_that_is_whole_29_seconds_after_its_connection_is_served() {
    let (sb, _daemon) = started();
    let mut raw = Raw::connect(sb.socket());
    raw.send(&head(
        "/v1/workflow_schema",
        "Expect: 100-continue\r\nContent-Length: 2\r\n",
    ));
    // The interim answer shows that the daemon accepted the connection, and it did so while
    // its clock stood at `t0()`.
    assert_eq!(raw.read_exactly(25), CONTINUE);

    sb.clock().set(t(29));
    raw.send(b"{}");

    assert_schema(&one_answer(&raw.rest()));
}

#[test]
fn case_34_a_connection_whose_request_is_not_whole_after_30_seconds_is_closed_without_an_answer() {
    let (sb, _daemon) = started();
    let before = data(&sb);

    // (a) A head without its body. The daemon accepted the connection at `t0()`.
    let mut raw = Raw::connect(sb.socket());
    raw.send(&head(
        "/v1/run_start",
        "Expect: 100-continue\r\nContent-Length: 35\r\n",
    ));
    assert_eq!(raw.read_exactly(25), CONTINUE);
    sb.clock().set(t(30));
    assert_eq!(raw.rest(), b"");
    assert_eq!(data(&sb), before);
    assert_serves(&sb);

    // (b) A connection without a byte, and (c) one with a part of a head. The test cannot
    // know at which time the daemon accepted the connection, so the probe moves the clock on
    // by 30 seconds at every poll.
    let parts: [(&str, &[u8]); 2] = [
        ("b", b""),
        ("c", b"POST /v1/run_start HTTP/1.1\r\nHost: pe"),
    ];
    for (part, sent) in parts {
        let mut raw = Raw::connect(sb.socket());
        raw.send(sent);

        wait_for(
            &format!("the daemon to close the connection of part ({part})"),
            || {
                sb.clock().advance(secs(30));
                raw.closed()
            },
        );

        assert_serves(&sb);
    }
}

/// The start of the cases 35 and 36: 64 connections that send nothing, the warning of the
/// daemon about its limit, and a 65th connection with a whole request, which waits in the
/// queue of the socket.
fn at_the_limit(sb: &Sandbox, daemon: &Daemon) -> (Vec<Raw>, Raw) {
    let held: Vec<Raw> = (0..64).map(|_| Raw::connect(sb.socket())).collect();
    wait_for("the warning about the limit of 64 open connections", || {
        has_line(
            &daemon.stderr(),
            &[
                "WARN",
                "the limit of 64 open connections is reached, further connections wait",
            ],
        )
        .then_some(())
    });
    let mut late = Raw::connect(sb.socket());
    late.send(&head("/v1/nope", "Content-Length: 0\r\n"));
    (held, late)
}

#[test]
fn case_35_a_connection_beyond_the_limit_waits_until_an_open_one_has_ended() {
    let _lock = many_descriptors();
    let (sb, daemon) = started();
    let (mut held, mut late) = at_the_limit(&sb, &daemon);

    // One of the 64 ends.
    drop(held.pop());

    let a = one_answer(&late.rest());
    assert_is(&a, &route_err("POST", "/v1/nope"));
    drop(held);
    assert_serves(&sb);
}

#[test]
fn case_36_the_time_limit_closes_idle_connections_and_makes_room() {
    let _lock = many_descriptors();
    let (sb, daemon) = started();
    // The warning shows that the daemon accepted all 64 while its clock stood at `t0()`.
    let (held, mut late) = at_the_limit(&sb, &daemon);

    sb.clock().set(t(30));

    let a = one_answer(&late.rest());
    assert_is(&a, &route_err("POST", "/v1/nope"));
    for mut raw in held {
        assert_eq!(raw.rest(), b"");
    }
}
