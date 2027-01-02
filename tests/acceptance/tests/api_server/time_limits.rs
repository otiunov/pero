//! Cases 46, 47, 51 and 53: the time limits and the limit on open connections, in the test
//! process (specification, T1 to T5, N6, L1).
//!
//! Every time of the server comes from the `ManualClock` of the test, and every wait of the
//! server is one sleep of that clock, so the tests count the sleeps, read their deadlines and
//! move the clock. `served` is the script served through `Served` with the clock at `t0()`;
//! requests go to `/v1/daemon_status`.

use pero_acceptance::wait_for;
use pero_api::server::Limits;

use crate::support::{
    BIG_BYTES, Raw, assert_ok_empty, get, one_answer, secs, serve, serve_with, status_request, t,
};

#[test]
fn case_46_a_request_has_30_seconds_from_the_moment_its_connection_is_accepted() {
    let (sb, clock, script, _served) = serve();
    let mut c = Raw::connect(sb.socket());
    wait_for("the sleep of the request of `c`, until T(30)", || {
        (clock.next_deadline() == Some(t(30))).then_some(())
    });

    clock.advance(secs(29));
    let sleeps = clock.pending_sleeps();
    c.send(&status_request(b"{}"));
    let answer = c.rest();

    // 29 seconds are within the limit.
    assert_eq!(sleeps, 1);
    assert_ok_empty(&one_answer(&answer));

    // The connection of `c` has ended and holds no sleep, so the next one is the one of `d`,
    // which was accepted at T(29).
    wait_for("the connection of `c` to drop its sleep", || {
        (clock.pending_sleeps() == 0).then_some(())
    });
    let mut d = Raw::connect(sb.socket());
    wait_for("the sleep of the request of `d`, until T(59)", || {
        (clock.next_deadline() == Some(t(59))).then_some(())
    });

    clock.advance(secs(30));

    // The request of `d` never came: its connection is closed without an answer, and nothing
    // was dispatched for it.
    assert_eq!(d.rest(), b"");
    assert_eq!(script.started(), 1);
}

#[test]
fn case_47_an_idle_server_and_a_running_command_hold_no_sleep() {
    let (sb, clock, script, _served) = serve();

    // At once: an idle server holds no sleep.
    let idle = clock.pending_sleeps();
    let mut x = Raw::connect(sb.socket());
    x.send(&status_request(b"wait"));
    wait_for("the script to be called once", || {
        (script.started() == 1).then_some(())
    });
    // The sleep of the request is dropped before `dispatch` is called, and a running command
    // holds none.
    let running = clock.pending_sleeps();
    script.open();
    let answer = x.rest();

    assert_eq!(idle, 0);
    assert_eq!(running, 0);
    assert_ok_empty(&one_answer(&answer));
    // A connection that has ended holds no sleep.
    wait_for("the connection of `x` to drop its sleep", || {
        (clock.pending_sleeps() == 0).then_some(())
    });
}

#[test]
fn case_51_an_answer_that_its_client_does_not_take_is_cut_after_the_answer_time() {
    let limits = Limits {
        max_connections: 1,
        answer_timeout: secs(20),
        ..Limits::default()
    };
    let (sb, clock, script, _served) = serve_with(limits);
    let mut x = Raw::connect(sb.socket());
    x.send(&status_request(b"big"));
    // Nothing is read. The answer is ready at `t0()`, so its client has until T(20). The case
    // rests on one fact of the system: a Unix socket whose peer reads nothing takes less than
    // the 4 MiB of the answer. Where that does not hold, the connection ends: this wait does
    // not end, or the whole answer is read below, and the case fails; it cannot pass. The
    // fact was measured on macOS and on Linux (174-api-answer-cut-flaky, section 4).
    wait_for("the sleep of the answer, until T(20)", || {
        (clock.next_deadline() == Some(t(20))).then_some(())
    });
    // The answer is ready, so the call of the script has returned.
    let finished = script.finished();

    clock.advance(secs(20));
    // Still nothing is read of `x`: a test that reads here lets the server write on before
    // it has looked at its clock, and the whole answer can arrive (174-api-answer-cut-flaky,
    // section 3). The limit is one open connection, so the request of `g` is accepted only
    // when the connection of `x` is no longer open (N6): the answer of `g` shows that the
    // server has closed the connection of `x`, and what `x` then reads is what the socket
    // took while nobody read.
    let g = get(&sb, b"{}");
    let bytes = x.rest();

    assert_eq!(finished, 1);
    assert_ok_empty(&g);
    // The answer was cut: its body alone has `BIG_BYTES` bytes.
    assert!(bytes.len() < BIG_BYTES, "{} bytes", bytes.len());
}

#[test]
fn case_53_a_connection_beyond_the_limit_is_accepted_only_when_an_open_one_is_no_longer_open() {
    let limits = Limits {
        max_connections: 2,
        answer_timeout: secs(20),
        ..Limits::default()
    };
    let (sb, clock, script, _served) = serve_with(limits);
    let mut x1 = Raw::connect(sb.socket());
    x1.send(&status_request(b"wait"));
    let mut x2 = Raw::connect(sb.socket());
    x2.send(&status_request(b"wait"));
    wait_for("two calls of the script in flight", || {
        (script.in_flight() == 2).then_some(())
    });
    // Both requests are whole and both commands run: no connection holds a sleep.
    assert_eq!(clock.pending_sleeps(), 0);
    // A third connection, which sends nothing. It waits in the queue of the socket.
    let mut x3 = Raw::connect(sb.socket());

    clock.advance(secs(30));
    script.open();
    let first = x1.rest();
    let second = x2.rest();
    // The third connection was accepted only after one of the two was no longer open, at
    // T(30), so its request has until T(60). A server without the limit accepts it at `t0()`
    // and closes it when the clock moves.
    wait_for("the sleep of the request of `x3`, until T(60)", || {
        (clock.next_deadline() == Some(t(60))).then_some(())
    });
    x3.send(&status_request(b"{}"));
    let third = x3.rest();

    assert_ok_empty(&one_answer(&first));
    assert_ok_empty(&one_answer(&second));
    assert_ok_empty(&one_answer(&third));
}
