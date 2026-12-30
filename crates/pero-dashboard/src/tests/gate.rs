//! Unit tests of the gate as a function of the head of a request (G1 to G4, P2, F1 to F3).
//! The acceptance cases 6 to 18 hold the same rules through a connection.

use hyper::header::{HOST, HeaderMap, HeaderValue, ORIGIN};
use hyper::{Method, Uri};
use pero_contracts::api::ErrorCode;

use crate::gate::{Plan, Refusal, host_allowed, origin_allowed, plan};
use crate::keys::Keys;

use super::entropy;

/// G2.
#[test]
fn a_host_is_the_loopback_address_or_localhost_with_any_port() {
    for host in [
        "127.0.0.1",
        "127.0.0.1:1",
        "127.0.0.1:49200",
        "127.0.0.1:99999",
        "localhost",
        "LocalHost",
        "LOCALHOST:65535",
    ] {
        assert!(host_allowed(host.as_bytes()), "{host}");
    }
    for host in [
        "",
        ":80",
        "example.com",
        // A name that only ends with a name of ours.
        "xlocalhost",
        "x.localhost:80",
        "x127.0.0.1",
        "127.0.0.1.example.com",
        "127.0.0.2",
        "0.0.0.0:80",
        "[::1]:80",
        "[127.0.0.1]:80",
        "localhost.",
        "localhost.:80",
        "127.0.0.1:",
        "127.0.0.1:123456",
        "127.0.0.1:80a",
        "127.0.0.1:80:1",
        "x@127.0.0.1:80",
        "127.0.0.1 x",
    ] {
        assert!(!host_allowed(host.as_bytes()), "{host}");
    }
}

/// G3.
#[test]
fn an_origin_is_http_and_the_host() {
    assert!(origin_allowed(b"http://127.0.0.1:80", b"127.0.0.1:80"));
    assert!(origin_allowed(b"HTTP://LOCALHOST:80", b"localhost:80"));
    assert!(origin_allowed(b"http://127.0.0.1", b"127.0.0.1"));
    for origin in [
        "",
        "null",
        "127.0.0.1:80",
        // A host that only ends with the `Host`, and seven other bytes for the scheme.
        "http://x127.0.0.1:80",
        "http://x.127.0.0.1:80",
        "xttp://127.0.0.1:80",
        "ws://x127.0.0.1:80",
        "https://127.0.0.1:80",
        "http://127.0.0.1",
        "http://127.0.0.1:81",
        "http://127.0.0.1:80/",
        "http://127.0.0.1:80.example.com",
        "http://localhost:80",
    ] {
        assert!(
            !origin_allowed(origin.as_bytes(), b"127.0.0.1:80"),
            "{origin}"
        );
    }
}

fn planned(keys: &Keys, method: Method, target: &str, headers: &[(&str, &str)]) -> Plan {
    let uri: Uri = target.parse().unwrap();
    let mut map = HeaderMap::new();
    for (name, value) in headers {
        let name = match *name {
            "host" => HOST,
            "origin" => ORIGIN,
            other => panic!("the test names only host and origin, not {other}"),
        };
        map.append(name, HeaderValue::from_str(value).unwrap());
    }
    plan(keys, &method, &uri, &map)
}

/// G1 to G4 in their order, and what a path with a key is.
#[test]
fn the_checks_answer_in_the_order_host_origin_key() {
    let keys = Keys::from_entropy(entropy(201));
    let (link, session) = (keys.link(), keys.session());
    let host = [("host", "127.0.0.1:80")];
    let get = |target: &str, headers: &[(&str, &str)]| planned(&keys, Method::GET, target, headers);
    let refused = |plan: Plan, by: Refusal| match plan {
        Plan::Refuse(found) => assert_eq!(found, by),
        other => panic!("not refused: {other:?}"),
    };

    // The form of the target and the `Host`, with a valid key in the path.
    let page = format!("/{session}/");
    refused(get(&page, &[]), Refusal::Host);
    refused(get(&page, &[("host", "example.com")]), Refusal::Host);
    refused(
        get(&page, &[("host", "127.0.0.1:80"), ("host", "127.0.0.1:80")]),
        Refusal::Host,
    );
    refused(
        get(&format!("http://127.0.0.1:80{page}"), &host),
        Refusal::Host,
    );
    refused(get("*", &host), Refusal::Host);
    refused(
        planned(&keys, Method::CONNECT, "127.0.0.1:80", &host),
        Refusal::Host,
    );

    // A wrong `Host` answers before a wrong `Origin` (G1).
    refused(
        get(
            &page,
            &[("host", "example.com"), ("origin", "http://other.example")],
        ),
        Refusal::Host,
    );

    // The `Origin`, before the key.
    let foreign = [("host", "127.0.0.1:80"), ("origin", "http://example.com")];
    refused(get(&page, &foreign), Refusal::Origin);
    refused(get("/", &foreign), Refusal::Origin);
    let twice = [
        ("host", "127.0.0.1:80"),
        ("origin", "http://127.0.0.1:80"),
        ("origin", "http://127.0.0.1:80"),
    ];
    refused(get(&page, &twice), Refusal::Origin);

    // The key.
    for target in [
        "/".to_owned(),
        "/favicon.ico".to_owned(),
        format!("/{session}"),
        format!("/{session}x/"),
        format!("/{}/", &session[..31]),
        format!("/{}/", session.to_ascii_uppercase()),
        format!("/x/{session}/"),
        format!("/{link}/"),
        format!("/{link}?x=1"),
        format!("/{link}?"),
        format!("/{}", &link[..31]),
        format!("/{}", link.to_ascii_uppercase()),
    ] {
        refused(get(&target, &host), Refusal::Key);
    }

    let own = [("host", "127.0.0.1:80"), ("origin", "http://127.0.0.1:80")];
    assert!(matches!(get(&format!("/{link}"), &own), Plan::Entry));
    assert!(matches!(get(&page, &own), Plan::Page(Some(file)) if file.path == "index.html"));
    assert!(matches!(
        get(&format!("/{session}/index.html"), &host),
        Plan::Page(Some(_))
    ));
    for rest in [
        "nope",
        "index.html/",
        "/index.html",
        "?x=1",
        "index.html?v=1",
        "api",
        "api?x=1",
    ] {
        assert!(
            matches!(get(&format!("/{session}/{rest}"), &host), Plan::Page(None)),
            "{rest}"
        );
    }
}

/// F1 to F3: the route sees the target without the key, and only a read-only command is to
/// be forwarded.
#[test]
fn an_api_request_is_routed_without_the_key_and_forwarded_only_when_read_only() {
    let keys = Keys::from_entropy(entropy(202));
    let session = keys.session();
    let host = [("host", "localhost")];
    let post = |rest: &str| planned(&keys, Method::POST, &format!("/{session}/{rest}"), &host);

    match post("api/v1/run_list") {
        Plan::Forward { command, target } => {
            assert_eq!(command.name, "run_list");
            assert_eq!(target, "/v1/run_list");
        }
        other => panic!("not forwarded: {other:?}"),
    }
    match post("api/v1/run_start") {
        Plan::Fail(error) => {
            assert_eq!(error.code, ErrorCode::Forbidden);
            assert_eq!(
                error.message,
                "the dashboard is read-only: it does not call run_start"
            );
        }
        other => panic!("not refused: {other:?}"),
    }
    for rest in [
        "api/",
        "api/v1/nope",
        "api/v1/run_list?x=1",
        "api//v1/run_list",
    ] {
        match post(rest) {
            Plan::Fail(error) => {
                assert_eq!(error.code, ErrorCode::UnknownCommand, "{rest}");
                assert!(!error.message.contains(session), "{rest}");
            }
            other => panic!("{rest} is not an unknown command: {other:?}"),
        }
    }
    // The route decides before the read-only rule.
    let got = planned(
        &keys,
        Method::GET,
        &format!("/{session}/api/v1/run_start"),
        &host,
    );
    assert!(matches!(got, Plan::Fail(error) if error.code == ErrorCode::MethodNotAllowed));
}
