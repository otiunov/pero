//! Cases 48 and 49, added in design iteration 2: a WebSocket handshake is a request like
//! every other, and an answer of the daemon with a status that is no HTTP status of an
//! answer (specification, N6, G3, F2, F7, F8, sections 5.2 and 5.3).

use log::Level;
use pero_acceptance::{HttpAnswer, wait_for};
use pero_contracts::api::ErrorCode;

use crate::support::{
    KEY_TEXT, ORIGIN_TEXT, Ui, Upstream, assert_index, assert_is, assert_unavailable, described,
    did_not_answer, err, fixed, logged, refused, route_err, with_daemon, with_upstream,
};

#[test]
fn case_48_a_websocket_handshake_is_a_request_like_every_other() {
    let (_sb, script, _daemon, ui) = with_daemon(48);
    let own = format!("http://{}", ui.h);
    let ws = [
        ("Connection", "Upgrade"),
        ("Upgrade", "websocket"),
        ("Sec-WebSocket-Version", "13"),
        ("Sec-WebSocket-Key", "dGhlIHNhbXBsZSBub25jZQ=="),
    ];
    let with_origin = |origin: &'static str| {
        let mut headers = ws.to_vec();
        headers.push(("Origin", origin));
        headers
    };
    let own_origin = {
        let mut headers = ws.to_vec();
        headers.push(("Origin", own.as_str()));
        headers
    };
    let run_list = ui.api_target("run_list");

    let a = ui.req("GET", &run_list, &with_origin("http://example.com"), b"");
    let b = ui.req("GET", &run_list, &own_origin, b"");
    let c = ui.req("GET", &ui.at(""), &own_origin, b"");
    let d = ui.req("GET", "/", &ws, b"");

    refused(&a, ORIGIN_TEXT);
    let expected = route_err("GET", "/v1/run_list");
    assert_eq!(expected.0, 405);
    assert_is(&b, &expected);
    assert_eq!(b.header("allow"), Some("POST"));
    assert_index(&c);
    refused(&d, KEY_TEXT);
    for answer in [&a, &b, &c, &d] {
        // So its `connection` is `close`.
        fixed(answer);
        assert_ne!(answer.status, 101, "{}", described(answer));
        assert_eq!(answer.header("upgrade"), None, "{}", described(answer));
    }
    assert_eq!(script.started(), 0);
}

/// One request of `daemon_status` through `ui`, answered by `upstream` with these bytes.
fn answered_with(ui: &Ui, upstream: &Upstream, answer: &[u8]) -> HttpAnswer {
    std::thread::scope(|scope| {
        let request = scope.spawn(|| ui.api("daemon_status", b"{}"));
        let mut c = upstream.take();
        c.read_request();
        c.write(answer);
        drop(c);
        request.join().unwrap()
    })
}

#[test]
fn case_49_a_status_of_the_daemon_that_is_not_from_200_to_599_is_not_sent() {
    let (sb, upstream, ui) = with_upstream(49);
    let message_of = |status: u16| {
        format!(
            "the daemon answered daemon_status with the status {status}, which is not from 200 to 599"
        )
    };

    let a = answered_with(
        &ui,
        &upstream,
        b"HTTP/1.1 642 X\r\ncontent-length: 2\r\n\r\n{}",
    );
    let b = answered_with(
        &ui,
        &upstream,
        b"HTTP/1.1 999 X\r\ncontent-length: 2\r\n\r\n{}",
    );
    // A status line that `hyper` does not read: an error of the exchange.
    let c = answered_with(
        &ui,
        &upstream,
        b"HTTP/1.1 1000 X\r\ncontent-length: 2\r\n\r\n{}",
    );

    assert_is(&a, &err(ErrorCode::Internal, &message_of(642)));
    assert_is(&b, &err(ErrorCode::Internal, &message_of(999)));
    assert_unavailable(&c, &did_not_answer(&sb, "daemon_status"));
    // F7 does not order the record and the answer, so the record is waited for. No other
    // case of the target uses the status 642.
    wait_for("the `warn` record of the status 642", || {
        logged(Level::Warn, &message_of(642)).then_some(())
    });
    let g = ui.get(&ui.at(""));
    assert_eq!(g.status, 200, "{}", described(&g));
}
