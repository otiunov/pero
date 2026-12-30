//! Cases 12 to 18: the checks of `Host` and `Origin`, which come before the key
//! (specification, G1 to G3, H2, F2).

use crate::support::{
    HOST_TEXT, KEY_TEXT, ORIGIN_TEXT, alone, assert_index, assert_is, assert_ok_empty, described,
    fixed, one_answer, refused, route_err, shown, with_daemon,
};

#[test]
fn case_12_the_host_is_the_loopback_address_or_localhost_with_any_port() {
    let (_sb, ui) = alone(12);
    let p = ui.port;
    let hosts = [
        format!("127.0.0.1:{p}"),
        "127.0.0.1".to_owned(),
        format!("localhost:{p}"),
        "localhost".to_owned(),
        format!("LOCALHOST:{p}"),
        "LocalHost".to_owned(),
        "127.0.0.1:1".to_owned(),
        "localhost:65535".to_owned(),
        "127.0.0.1:99999".to_owned(),
    ];

    for h in &hosts {
        let a = ui.bare("GET", &ui.at(""), &[("Host", h)], b"");

        assert_eq!(a.status, 200, "Host: {h}: {}", described(&a));
        assert_index(&a);
    }
}

#[test]
fn case_13_every_other_host_is_refused() {
    let (_sb, ui) = alone(13);
    let p = ui.port;
    let hosts = [
        "example.com".to_owned(),
        format!("example.com:{p}"),
        "127.0.0.1.example.com".to_owned(),
        format!("localhost.example.com:{p}"),
        format!("127.0.0.2:{p}"),
        format!("0.0.0.0:{p}"),
        format!("[::1]:{p}"),
        format!("[127.0.0.1]:{p}"),
        "localhost.".to_owned(),
        format!("localhost.:{p}"),
        "127.0.0.1:".to_owned(),
        "127.0.0.1:123456".to_owned(),
        "127.0.0.1:80a".to_owned(),
        format!("127.0.0.1:{p}:1"),
        format!("x@127.0.0.1:{p}"),
        "127.0.0.1 x".to_owned(),
        String::new(),
    ];

    for h in &hosts {
        let a = ui.bare("GET", &ui.at(""), &[("Host", h)], b"");

        assert_eq!(a.status, 403, "Host: {h:?}: {}", described(&a));
        refused(&a, HOST_TEXT);
        fixed(&a);
    }
}

#[test]
fn case_14_a_request_without_one_host_or_without_a_target_in_origin_form_is_refused() {
    let (_sb, ui) = alone(14);
    let (h, page) = (&ui.h, ui.at(""));
    let host_text = format!("{HOST_TEXT}\n");
    let rest_of = |request: String| {
        let mut raw = ui.raw();
        raw.send(request.as_bytes());
        raw.rest()
    };

    let a = rest_of(format!("GET {page} HTTP/1.1\r\n\r\n"));
    let b = rest_of(format!("GET {page} HTTP/1.0\r\n\r\n"));
    let c = rest_of(format!(
        "GET {page} HTTP/1.1\r\nHost: {h}\r\nHost: {h}\r\n\r\n"
    ));
    let d = rest_of(format!(
        "GET {page} HTTP/1.1\r\nHost: {h}\r\nHost: example.com\r\n\r\n"
    ));
    let e = rest_of(format!(
        "GET http://{h}{page} HTTP/1.1\r\nHost: {h}\r\n\r\n"
    ));
    let f = rest_of(format!("OPTIONS * HTTP/1.1\r\nHost: {h}\r\n\r\n"));
    let g = rest_of(format!("CONNECT {h} HTTP/1.1\r\nHost: {h}\r\n\r\n"));

    for (what, bytes) in [("a", &a), ("c", &c), ("d", &d), ("e", &e), ("f", &f)] {
        let answer = one_answer(bytes);
        assert_eq!(answer.status, 403, "({what}) {:?}", shown(bytes));
        assert_eq!(answer.body, host_text.as_bytes(), "({what})");
    }
    assert!(
        b.starts_with(b"HTTP/1.0 403") || b.starts_with(b"HTTP/1.1 403"),
        "(b) {:?}",
        shown(&b)
    );
    assert!(b.ends_with(host_text.as_bytes()), "(b) {:?}", shown(&b));
    assert!(g.starts_with(b"HTTP/1.1 403"), "(g) {:?}", shown(&g));
}

#[test]
fn case_15_no_origin_and_the_origin_of_the_host_pass() {
    let (_sb, script, _daemon, ui) = with_daemon(15);
    let p = ui.port;
    let h = ui.h.clone();
    let local = format!("localhost:{p}");
    let cases: [Vec<(&str, String)>; 6] = [
        vec![("Host", h.clone())],
        vec![("Host", h.clone()), ("Origin", format!("http://{h}"))],
        vec![
            ("Host", local.clone()),
            ("Origin", format!("http://{local}")),
        ],
        vec![
            ("Host", local.clone()),
            ("Origin", format!("HTTP://LOCALHOST:{p}")),
        ],
        vec![
            ("Host", "127.0.0.1".to_owned()),
            ("Origin", "http://127.0.0.1".to_owned()),
        ],
        // A browser behind a forwarded port.
        vec![
            ("Host", "127.0.0.1:9000".to_owned()),
            ("Origin", "http://127.0.0.1:9000".to_owned()),
        ],
    ];

    for headers in &cases {
        let headers: Vec<(&str, &str)> = headers
            .iter()
            .map(|(name, value)| (*name, value.as_str()))
            .collect();
        let a = ui.bare("POST", &ui.api_target("daemon_status"), &headers, b"{}");

        assert_eq!(a.status, 200, "{headers:?}: {}", described(&a));
        assert_ok_empty(&a);
    }
    assert_eq!(script.started(), 6);
}

#[test]
fn case_16_every_other_origin_is_refused() {
    let (_sb, script, _daemon, ui) = with_daemon(16);
    let p = ui.port;
    let h = &ui.h;
    let target = ui.api_target("daemon_status");
    let origins = [
        "null".to_owned(),
        "http://example.com".to_owned(),
        format!("http://example.com:{p}"),
        format!("https://{h}"),
        format!("http://localhost:{p}"),
        "http://127.0.0.1:1".to_owned(),
        "http://127.0.0.1".to_owned(),
        format!("http://{h}/"),
        format!("http://{h}.example.com"),
        h.clone(),
        String::new(),
    ];

    for o in &origins {
        let a = ui.req("POST", &target, &[("Origin", o)], b"{}");

        assert_eq!(a.status, 403, "Origin: {o:?}: {}", described(&a));
        refused(&a, ORIGIN_TEXT);
        fixed(&a);
    }

    // The same request with two `Origin` headers, each the origin of the host.
    let mut raw = ui.raw();
    let mut twice = ui.head(
        "POST",
        &target,
        &format!("Origin: http://{h}\r\nOrigin: http://{h}\r\nContent-Length: 2\r\n"),
    );
    twice.extend_from_slice(b"{}");
    raw.send(&twice);
    let two = one_answer(&raw.rest());
    refused(&two, ORIGIN_TEXT);

    // A page is refused as an API request is.
    let page = ui.req("GET", &ui.at(""), &[("Origin", "http://example.com")], b"");
    refused(&page, ORIGIN_TEXT);
    fixed(&page);

    assert_eq!(script.started(), 0);
}

#[test]
fn case_17_the_first_check_that_fails_answers() {
    let (_sb, ui) = alone(17);

    let a = ui.bare(
        "GET",
        "/",
        &[("Host", "example.com"), ("Origin", "http://other.example")],
        b"",
    );
    let b = ui.req("GET", "/", &[("Origin", "http://other.example")], b"");
    let c = ui.req("GET", "/", &[("Origin", &format!("http://{}", ui.h))], b"");

    refused(&a, HOST_TEXT);
    refused(&b, ORIGIN_TEXT);
    refused(&c, KEY_TEXT);
}

#[test]
fn case_18_a_preflight_request_is_a_request_like_every_other() {
    let (_sb, script, _daemon, ui) = with_daemon(18);
    let target = ui.api_target("daemon_status");
    let own = format!("http://{}", ui.h);
    let preflight = |origin: &str| {
        ui.req(
            "OPTIONS",
            &target,
            &[
                ("Origin", origin),
                ("Access-Control-Request-Method", "POST"),
                ("Access-Control-Request-Headers", "content-type"),
            ],
            b"",
        )
    };

    let a = preflight("http://example.com");
    let b = preflight(&own);

    refused(&a, ORIGIN_TEXT);
    let expected = route_err("OPTIONS", "/v1/daemon_status");
    assert_eq!(expected.0, 405);
    assert_is(&b, &expected);
    assert_eq!(b.header("allow"), Some("POST"));
    // So neither has a header whose name starts with `access-control-`.
    fixed(&a);
    fixed(&b);
    assert_eq!(script.started(), 0);
}
