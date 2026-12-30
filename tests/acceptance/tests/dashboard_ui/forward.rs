//! Cases 25 to 35: the forwarding of the read-only commands to the socket of the daemon
//! (specification, B1, C6, D7 to D9, F1 to F10, N2 to N4).

use std::sync::Arc;

use pero_acceptance::{Sandbox, Served, http_request, t0, wait_for};
use pero_api::server::{Commands, Limits, SocketAccess};
use pero_api::stub::{Seed, Stub};
use pero_contracts::ManualClock;
use pero_contracts::api::{COMMANDS, ErrorCode, MAX_REQUEST_BYTES};
use pero_dashboard::UiLimits;
use pero_platform::current_uid;

use crate::support::{
    BIG_BYTES, Call, JSON, Ui, alone, assert_is, assert_ok_empty, assert_unavailable,
    cannot_connect, daemon, described, did_not_answer, err, holds, me, one_answer, read_only_err,
    route_err, with_daemon, with_upstream, with_upstream_and,
};

/// The ten commands that change state today. Case 25 names them: each must be refused.
const STATE_CHANGING: [&str; 10] = [
    "run_start",
    "run_rerun",
    "run_resume",
    "run_cancel",
    "workflow_check",
    "workflow_apply",
    "workflow_delete",
    "workflow_pause",
    "workflow_resume",
    "daemon_reload",
];

#[test]
fn case_25_only_the_read_only_commands_reach_the_daemon() {
    let (_sb, script, _daemon, ui) = with_daemon(25);
    let body = b"{\"case\":25}";
    let mut expected: Vec<Call> = Vec::new();
    let mut refused: Vec<&str> = Vec::new();

    for info in COMMANDS {
        let a = ui.api(info.name, body);

        if info.read_only {
            assert_eq!(a.status, 200, "{}: {}", info.name, described(&a));
            assert_ok_empty(&a);
            expected.push((info.name.to_owned(), me(), body.to_vec()));
        } else {
            assert_is(&a, &read_only_err(info.name));
            refused.push(info.name);
        }
    }

    // Exactly the read-only commands, in the order of `COMMANDS`, each with the caller that
    // runs `ui` and the bytes that were sent.
    assert_eq!(script.record(), expected);
    for name in STATE_CHANGING {
        assert!(
            refused.contains(&name),
            "{name} was not refused: {refused:?}"
        );
    }
}

#[test]
fn case_26_the_route_decides_first_and_sees_the_target_without_the_key() {
    let (_sb, script, _daemon, ui) = with_daemon(26);
    let s = &ui.s;
    // The method, the target below `/<S>/api`, the body, and whether the answer is a 405.
    let requests: [(&str, &str, &[u8], bool); 8] = [
        ("GET", "/v1/daemon_status", b"", true),
        ("POST", "/v1/nope", b"{}", false),
        ("POST", "/v1/daemon_status?x=1", b"{}", false),
        ("POST", "/", b"{}", false),
        ("POST", "/v2/daemon_status", b"{}", false),
        ("POST", "//v1/daemon_status", b"{}", false),
        // The route decides before the read-only rule.
        ("GET", "/v1/run_start", b"", true),
        ("PUT", "/v1/run_start", b"{}", true),
    ];

    for (method, target, body, not_allowed) in requests {
        let a = ui.req(method, &format!("/{s}/api{target}"), &[], body);

        let expected = route_err(method, target);
        assert_eq!(expected.0 == 405, not_allowed, "{method} {target}");
        assert_is(&a, &expected);
        if not_allowed {
            assert_eq!(a.header("allow"), Some("POST"), "{method} {target}");
        }
        assert!(!holds(&a.body, s), "{method} {target}: {}", described(&a));
    }
    assert_eq!(script.started(), 0);
}

#[test]
fn case_27_the_daemon_receives_the_target_and_the_body_and_nothing_else_of_the_request() {
    let (_sb, upstream, ui) = with_upstream(27);
    let mut b = br#"{"space":"demo"}"#.to_vec();
    b.extend_from_slice(&[0x00, 0xff]);
    let origin = format!("http://{}", ui.h);
    let referer = format!("http://{}{}", ui.h, ui.at(""));
    let extra = [
        ("Origin", origin.as_str()),
        ("Cookie", "a=b"),
        ("Authorization", "Bearer case27"),
        ("X-Forwarded-For", "10.0.0.1"),
        ("X-Pero-User", "root"),
        ("User-Agent", "case27"),
        ("Content-Type", "text/plain"),
        ("Referer", referer.as_str()),
    ];

    let (a, r, received) = std::thread::scope(|scope| {
        let request = scope.spawn(|| ui.req("POST", &ui.api_target("run_list"), &extra, &b));
        let mut c = upstream.take();
        let r = c.read_request();
        c.write(
            b"HTTP/1.1 200 OK\r\ncontent-type: text/html\r\ncontent-length: 7\r\n\r\n{\"a\":1}",
        );
        let received = c.received().to_vec();
        drop(c);
        (request.join().unwrap(), r, received)
    });

    assert_eq!(r.line, "POST /v1/run_list HTTP/1.1");
    let mut headers = r.headers.clone();
    headers.sort();
    assert_eq!(
        headers,
        [
            ("content-length".to_owned(), "18".to_owned()),
            ("content-type".to_owned(), "application/json".to_owned()),
            ("host".to_owned(), "pero".to_owned()),
        ]
    );
    assert_eq!(r.body, b);
    for text in [
        ui.s.as_str(),
        ui.k.as_str(),
        "case27",
        "10.0.0.1",
        "a=b",
        "root",
    ] {
        assert!(
            !holds(&received, text),
            "the daemon received {text:?}: {:?}",
            String::from_utf8_lossy(&received)
        );
    }
    assert_eq!(a.status, 200, "{}", described(&a));
    assert_eq!(a.body, br#"{"a":1}"#);
    assert_eq!(a.header("content-type"), Some(JSON));
    // One connection was made.
    upstream.assert_idle();
}

#[test]
fn case_28_a_body_up_to_the_limit_is_forwarded_whole_and_a_longer_one_is_not() {
    let (_sb, script, _daemon, ui) = with_daemon(28);
    let at_limit = vec![b' '; MAX_REQUEST_BYTES];
    let beyond = vec![b' '; MAX_REQUEST_BYTES + 1];

    let a = ui.api("daemon_status", b"");
    let b = ui.api("daemon_status", &at_limit);
    let c = ui.api("daemon_status", &beyond);
    let d = ui.api("run_start", &beyond);
    let e = ui.req("POST", &ui.api_target("nope"), &[], &beyond);
    let mut raw = ui.raw();
    let mut chunked = ui.head(
        "POST",
        &ui.api_target("daemon_status"),
        "Transfer-Encoding: chunked\r\n",
    );
    chunked.extend_from_slice(b"5\r\nhello\r\n0\r\n\r\n");
    raw.send(&chunked);
    let f = one_answer(&raw.rest());

    assert_ok_empty(&a);
    assert_ok_empty(&b);
    assert_is(
        &c,
        &err(
            ErrorCode::TooLarge,
            "the request of daemon_status has more than 1048576 bytes",
        ),
    );
    // F9: the read-only rule and the route come before the size.
    assert_is(&d, &read_only_err("run_start"));
    assert_is(&e, &route_err("POST", "/v1/nope"));
    assert_ok_empty(&f);

    let record = script.record();
    let names: Vec<(&str, usize)> = record
        .iter()
        .map(|(name, _, body)| (name.as_str(), body.len()))
        .collect();
    assert_eq!(
        names,
        [
            ("daemon_status", 0),
            ("daemon_status", MAX_REQUEST_BYTES),
            ("daemon_status", 5),
        ]
    );
    assert!(
        record[1].2 == at_limit,
        "the body at the limit arrived changed"
    );
    assert_eq!(record[2].2, b"hello");
}

#[test]
fn case_29_an_answer_of_the_daemon_passes_with_its_status_and_its_body() {
    let (_sb, _script, _daemon, ui) = with_daemon(29);

    for n in [200_u16, 201, 400, 401, 403, 404, 409, 422, 500, 503, 599] {
        let a = ui.api("daemon_status", format!("status {n}").as_bytes());

        assert_eq!(a.status, n, "{}", described(&a));
        assert_eq!(a.body, b"xyz", "{n}");
        assert_eq!(a.header("content-type"), Some(JSON), "{n}");
    }
}

#[test]
fn case_30_the_dashboard_answers_as_the_socket_does_and_changes_nothing() {
    let sb = Sandbox::new();
    // A seed in which the user of the test, whoever it is, is an administrator.
    let seed = Seed::new().user(current_uid(), "me").administrator("me");
    let stub = match Stub::new(seed, Arc::new(ManualClock::new(t0()))) {
        Ok(stub) => stub,
        Err(error) => panic!("the seed of case 30 is refused: {error}"),
    };
    let _daemon = {
        let stub = stub.clone();
        Served::start(
            sb.socket(),
            SocketAccess::Owner,
            ManualClock::new(t0()),
            Limits::default(),
            move || Commands::new(stub),
        )
    };
    let ui = Ui::start(&sb, 30);
    let before = stub.snapshot();

    for name in ["daemon_status", "workflow_list", "run_list"] {
        let d = http_request(sb.socket(), "POST", &format!("/v1/{name}"), &[], b"{}");
        let t = ui.api(name, b"{}");

        assert_eq!(t.status, d.status, "{name}: {}", described(&t));
        assert_eq!(t.body, d.body, "{name}");
        if name == "daemon_status" {
            assert_eq!(d.status, 200, "{}", described(&d));
        }
    }
    let w = ui.api("workflow_pause", br#"{"space":"demo","workflow":"hello"}"#);

    assert_is(&w, &read_only_err("workflow_pause"));
    assert!(stub.snapshot() == before, "the state of the stub changed");
}

#[test]
fn case_31_a_large_answer_of_the_daemon_passes_whole() {
    let (_sb, _script, _daemon, ui) = with_daemon(31);

    let a = ui.api("daemon_status", b"big");

    assert_eq!(a.status, 200);
    assert_eq!(a.body.len(), BIG_BYTES);
    assert!(a.body.iter().all(|byte| *byte == b'x'));
}

#[test]
fn case_32_without_a_daemon_a_command_is_unavailable_and_the_rest_works() {
    let (sb, ui) = alone(32);

    // (a) Nothing at the socket.
    let a = ui.api("daemon_status", b"{}");
    let g = ui.get(&ui.at(""));
    let f = ui.api("run_start", b"{}");
    // (b) The daemon is there.
    let (_script, daemon) = daemon(&sb);
    let b = ui.api("daemon_status", b"{}");
    // (c) The daemon is gone again.
    daemon.stop();
    let c = ui.api("daemon_status", b"{}");

    for answer in [&a, &c] {
        assert_unavailable(answer, &cannot_connect(&sb));
        assert_eq!(answer.header("content-type"), Some(JSON));
    }
    assert_eq!(g.status, 200, "{}", described(&g));
    // The read-only rule needs no daemon.
    assert_is(&f, &read_only_err("run_start"));
    assert_ok_empty(&b);
    assert_eq!(ui.served.ended(), None);
}

#[test]
fn case_33_a_daemon_that_closes_without_an_answer_is_unavailable() {
    let (sb, upstream, ui) = with_upstream(33);
    let start = did_not_answer(&sb, "daemon_status");

    // (a) The connection is closed after the request was read.
    let a = std::thread::scope(|scope| {
        let request = scope.spawn(|| ui.api("daemon_status", b"{}"));
        let mut c = upstream.take();
        c.read_request();
        drop(c);
        request.join().unwrap()
    });
    // (b) The same, after bytes that are no answer.
    let b = std::thread::scope(|scope| {
        let request = scope.spawn(|| ui.api("daemon_status", b"{}"));
        let mut c = upstream.take();
        c.read_request();
        c.write(b"hello\r\n\r\n");
        drop(c);
        request.join().unwrap()
    });
    let g = ui.get(&ui.at(""));

    assert_unavailable(&a, &start);
    assert_unavailable(&b, &start);
    assert_eq!(g.status, 200, "{}", described(&g));
}

#[test]
fn case_34_connections_do_not_wait_for_each_other() {
    let (_sb, script, _daemon, ui) = with_daemon(34);
    let mut x = ui.raw();
    x.send(&ui.wait_request());
    wait_for("the script to be called once", || {
        (script.started() == 1).then_some(())
    });

    // Answered while `x` waits.
    let y = ui.api("daemon_status", b"{}");
    let g = ui.get(&ui.at(""));
    let mut z = ui.raw();
    z.send(&ui.wait_request());
    wait_for("the script to be called a third time", || {
        (script.started() == 3).then_some(())
    });

    assert_ok_empty(&y);
    assert_eq!(g.status, 200, "{}", described(&g));
    assert_eq!(script.in_flight(), 2);

    script.open();

    assert_ok_empty(&one_answer(&x.rest()));
    assert_ok_empty(&one_answer(&z.rest()));
}

#[test]
fn case_35_a_client_that_goes_frees_its_connection_and_drops_its_forward() {
    let limits = UiLimits {
        max_connections: 1,
        ..UiLimits::default()
    };
    let (_sb, upstream, ui) = with_upstream_and(35, limits);
    let mut whole = ui.head(
        "POST",
        &ui.api_target("daemon_status"),
        "Content-Length: 2\r\n",
    );
    whole.extend_from_slice(b"{}");

    // (a) The client closes its connection.
    let mut x = ui.raw();
    x.send(&whole);
    let mut c = upstream.take();
    c.read_request();
    drop(x);
    wait_for("`ui` to close its connection to the socket, (a)", || {
        c.closed()
    });
    // With a limit of one connection this request is served only because the first
    // connection is no longer open.
    let g = ui.get(&ui.at(""));
    assert_eq!(g.status, 200, "(a) {}", described(&g));

    // (b) The client closes only its sending side.
    let mut x = ui.raw();
    x.send(&whole);
    let mut c = upstream.take();
    c.read_request();
    x.close_sending();
    wait_for("`ui` to close its connection to the socket, (b)", || {
        c.closed()
    });
    let rest = x.rest();
    let g = ui.get(&ui.at(""));

    // The connection ended without an answer.
    assert_eq!(rest, b"");
    assert_eq!(g.status, 200, "(b) {}", described(&g));
}
