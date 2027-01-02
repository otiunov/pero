//! Cases 38 to 43: the two time limits and the limit on open connections (specification, L1,
//! N4, T1 to T5, sections 5.1 and 5.3).
//!
//! Every time of `ui` comes from the `ManualClock` of the test, and every wait of `ui` is one
//! sleep of that clock, so the tests count the sleeps, read their deadlines and move the
//! clock. The daemon of a case has a clock of its own, which is never moved.

use log::Level;
use pero_acceptance::{Sandbox, wait_for};
use pero_dashboard::UiLimits;

use crate::support::{
    BIG16_BYTES, Ui, alone, assert_ok_empty, described, logged, one_answer, secs, t, with_daemon,
    with_daemon_and,
};

#[test]
fn case_38_an_idle_server_and_an_ended_connection_hold_no_sleep() {
    let (_sb, ui) = alone(38);

    // At once: an idle server holds no sleep.
    let idle = ui.clock.pending_sleeps();
    let a = ui.get(&ui.at(""));

    assert_eq!(idle, 0);
    assert_eq!(a.status, 200, "{}", described(&a));
    // A connection that has ended holds none.
    wait_for("the connection to drop its sleep", || {
        (ui.clock.pending_sleeps() == 0).then_some(())
    });
}

#[test]
fn case_39_a_request_has_30_seconds_from_the_moment_its_connection_is_accepted() {
    let (_sb, ui) = alone(39);
    let mut c = ui.raw();
    wait_for("the sleep of the request of `c`, until T(30)", || {
        (ui.clock.next_deadline() == Some(t(30))).then_some(())
    });

    ui.clock.advance(secs(29));
    let sleeps = ui.clock.pending_sleeps();
    c.send(&ui.head("GET", &ui.at(""), ""));
    let answer = c.rest();

    // 29 seconds are within the limit.
    assert_eq!(sleeps, 1);
    assert_eq!(one_answer(&answer).status, 200);

    // The connection of `c` has ended and holds no sleep, so the next one is the one of `d`,
    // which was accepted at T(29).
    wait_for("the connection of `c` to drop its sleep", || {
        (ui.clock.pending_sleeps() == 0).then_some(())
    });
    let mut d = ui.raw();
    d.send(format!("GET {} HTTP/1.1\r\nHost: 127", ui.at("")).as_bytes());
    wait_for("the sleep of the request of `d`, until T(59)", || {
        (ui.clock.next_deadline() == Some(t(59))).then_some(())
    });

    ui.clock.advance(secs(30));

    // The request of `d` never became whole: its connection is closed without an answer.
    assert_eq!(d.rest(), b"");
}

#[test]
fn case_40_a_forward_holds_no_sleep_and_has_no_time_limit() {
    let (_sb, script, _daemon, ui) = with_daemon(40);
    let mut x = ui.raw();
    x.send(&ui.wait_request());
    wait_for("the script to be called once", || {
        (script.started() == 1).then_some(())
    });

    // The sleep of the request is dropped before `post` is called, and a forward holds none.
    let forwarding = ui.clock.pending_sleeps();
    ui.clock.advance(secs(86_400));
    script.open();
    let answer = x.rest();

    assert_eq!(forwarding, 0);
    // A day on the clock closed nothing.
    assert_ok_empty(&one_answer(&answer));
    wait_for("the connection of `x` to drop its sleep", || {
        (ui.clock.pending_sleeps() == 0).then_some(())
    });
}

#[test]
fn case_41_an_answer_that_its_client_does_not_take_is_cut_after_the_answer_time() {
    let limits = UiLimits {
        max_connections: 1,
        answer_timeout: secs(20),
        ..UiLimits::default()
    };
    let (_sb, script, _daemon, ui) = with_daemon_and(41, limits);
    let mut x = ui.raw();
    let mut request = ui.head(
        "POST",
        &ui.api_target("daemon_status"),
        "Content-Length: 5\r\n",
    );
    request.extend_from_slice(b"big16");
    x.send(&request);
    // Nothing is read. The answer is ready at `t0()`, so its client has until T(20); the
    // sleep of the request, until T(30), is gone by then. The case rests on one fact of the
    // system: a loopback connection without a reader takes less than the 16 MiB of the
    // answer. Where that does not hold, the connection ends: this wait does not end, or the
    // whole answer is read below, and the case fails; it cannot pass. The fact was measured
    // on macOS and on Linux (174-api-answer-cut-flaky, section 4).
    wait_for("the sleep of the answer, until T(20)", || {
        (ui.clock.next_deadline() == Some(t(20))).then_some(())
    });

    ui.clock.advance(secs(20));
    // Still nothing is read of `x`: a test that reads here lets the server write on before
    // it has looked at its clock, and the whole answer can arrive (174-api-answer-cut-flaky,
    // section 3). The limit is one open connection, so `g` is accepted only when the
    // connection of `x` has ended (N4): the answer of `g` shows that the server has closed
    // the connection of `x`, and what `x` then reads is what the connection took while
    // nobody read.
    let g = ui.get(&ui.at(""));
    let bytes = x.rest();

    assert_eq!(g.status, 200, "{}", described(&g));
    // The answer was cut: its body alone has `BIG16_BYTES` bytes.
    assert!(bytes.len() < BIG16_BYTES, "{} bytes", bytes.len());
    assert_eq!(script.finished(), 1);
}

#[test]
fn case_42_a_connection_beyond_the_limit_is_accepted_only_when_an_open_one_has_ended() {
    let limits = UiLimits {
        max_connections: 2,
        answer_timeout: secs(20),
        ..UiLimits::default()
    };
    let (_sb, script, _daemon, ui) = with_daemon_and(42, limits);
    let mut x1 = ui.raw();
    x1.send(&ui.wait_request());
    let mut x2 = ui.raw();
    x2.send(&ui.wait_request());
    wait_for("two calls of the script in flight", || {
        (script.in_flight() == 2).then_some(())
    });
    // Both requests are whole and both forwards run: no connection holds a sleep.
    assert_eq!(ui.clock.pending_sleeps(), 0);
    // A third connection, which sends nothing. It waits in the queue of the listener.
    let mut x3 = ui.raw();

    ui.clock.advance(secs(30));
    script.open();
    let first = x1.rest();
    let second = x2.rest();
    // The third connection was accepted only after one of the two had ended, at T(30), so
    // its request has until T(60). A server without the limit accepts it at `t0()` and closes
    // it when the clock moves.
    wait_for("the sleep of the request of `x3`, until T(60)", || {
        (ui.clock.next_deadline() == Some(t(60))).then_some(())
    });
    x3.send(&ui.head("GET", &ui.at(""), ""));
    let third = x3.rest();

    assert_ok_empty(&one_answer(&first));
    assert_ok_empty(&one_answer(&second));
    assert_eq!(one_answer(&third).status, 200);
    // No other case of the target uses a limit of 2.
    assert!(
        logged(
            Level::Warn,
            "the limit of 2 open connections is reached, further connections wait"
        ),
        "no record of the reached limit of 2 connections"
    );
}

#[test]
fn case_43_a_limit_of_no_connection_is_taken_as_one() {
    let limits = UiLimits {
        max_connections: 0,
        ..UiLimits::default()
    };
    let sb = Sandbox::new();
    let ui = Ui::start_with(&sb, 43, limits);

    let a = ui.get(&ui.at(""));
    let b = ui.get(&ui.at(""));

    assert_eq!(a.status, 200, "{}", described(&a));
    assert_eq!(b.status, 200, "{}", described(&b));
}
