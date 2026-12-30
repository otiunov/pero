//! Cases 6 to 11: without a key the port serves nothing, and the link works once
//! (specification, B1, G1 to G6, K3, K4, D5, M2, H3, section 5.2).

use std::sync::Barrier;

use pero_acceptance::HttpAnswer;
use pero_contracts::api::MAX_REQUEST_BYTES;

use crate::support::{
    HOST_TEXT, KEY_TEXT, METHOD_TEXT, ORIGIN_TEXT, PLAIN, alone, assert_index, described, fixed,
    fixed_head, plain, refused, same_answer, with_daemon,
};

/// The methods of the cases 9 and 23 that are not `GET`.
const OTHER_METHODS: [&str; 5] = ["POST", "PUT", "DELETE", "OPTIONS", "HEAD"];

#[test]
fn case_6_every_address_without_a_valid_key_gets_one_and_the_same_refusal() {
    let (_sb, script, _daemon, ui) = with_daemon(6);
    let (s, k) = (&ui.s, &ui.k);
    // The requests with a key in upper case are requests with another key only then.
    assert!(s.bytes().any(|byte| byte.is_ascii_lowercase()), "{s}");
    assert!(k.bytes().any(|byte| byte.is_ascii_lowercase()), "{k}");
    // The session key with its first character percent-encoded: for `5` that is `%35`.
    let encoded = format!("%{:02X}{}", s.as_bytes()[0], &s[1..]);

    let targets = [
        "/".to_owned(),
        "/favicon.ico".to_owned(),
        "/index.html".to_owned(),
        "/assets/x.js".to_owned(),
        "/api/v1/daemon_status".to_owned(),
        format!("/{s}"),
        format!("/{s}x/"),
        format!("/x/{s}/"),
        format!("/{}/", s.to_ascii_uppercase()),
        format!("/{encoded}/"),
        format!("/{}/", "0".repeat(32)),
        format!("/{k}/"),
        format!("/{k}?x=1"),
        format!("/{k}/index.html"),
        format!("/{}", k.to_ascii_uppercase()),
        // G6 names "a key of another length", and the list of the case holds a longer key
        // only. These two are a key without its last character: a server that compares
        // only the characters it was sent would take them for the key.
        format!("/{}/", &s[..s.len() - 1]),
        format!("/{}", &k[..k.len() - 1]),
    ];
    let mut answers: Vec<(String, HttpAnswer)> = targets
        .iter()
        .map(|target| (format!("GET {target}"), ui.get(target)))
        .collect();
    for target in ["/v1/daemon_status", "/api/v1/daemon_status"] {
        answers.push((format!("POST {target}"), ui.req("POST", target, &[], b"{}")));
    }
    let last = ui.get(&ui.entry());

    for (what, a) in &answers {
        assert_eq!(a.status, 403, "{what}: {}", described(a));
        refused(a, KEY_TEXT);
        fixed(a);
        // G6: one and the same answer, whatever was wrong with the key.
        assert_eq!(
            (a.status, &a.headers, &a.body),
            (
                answers[0].1.status,
                &answers[0].1.headers,
                &answers[0].1.body
            ),
            "{what} is not answered as {} is",
            answers[0].0
        );
    }
    // None of the requests spent the link key.
    assert_eq!(last.status, 303, "{}", described(&last));
    assert_eq!(script.started(), 0);
}

#[test]
fn case_7_a_refusal_comes_after_the_body_was_read() {
    let (_sb, script, _daemon, ui) = with_daemon(7);
    let body = vec![b' '; MAX_REQUEST_BYTES + 1];

    let a = ui.req("POST", "/v1/daemon_status", &[], &body);
    let b = ui.req(
        "POST",
        &format!("/{}x/api/v1/daemon_status", ui.s),
        &[],
        &body,
    );

    // The answer came although the body was beyond the limit, because it was read first.
    refused(&a, KEY_TEXT);
    refused(&b, KEY_TEXT);
    assert_eq!(script.started(), 0);
}

#[test]
fn case_8_the_link_is_answered_once_with_the_redirect_to_the_session() {
    let (_sb, ui) = alone(8);

    let z = ui.get(&ui.at(""));
    let a = ui.get(&ui.entry());
    let b = ui.get(&ui.entry());
    let n = ui.get("/");
    let c = ui.get(&ui.at(""));

    // The session key is valid before the link is opened.
    assert_eq!(z.status, 200, "{}", described(&z));
    assert_eq!(a.status, 303, "{}", described(&a));
    assert_eq!(a.header("location"), Some(ui.at("").as_str()));
    assert_eq!(a.header("content-type"), Some(PLAIN));
    assert_eq!(a.body, b"");
    fixed(&a);
    // The spent link is refused as an address without a key is.
    refused(&b, KEY_TEXT);
    same_answer(&b, &n);
    assert_index(&c);
}

#[test]
fn case_9_only_a_whole_get_spends_the_link() {
    let (_sb, ui) = alone(9);
    let method_text_len = METHOD_TEXT.len() + 1;

    // (a) Another method does not spend the key.
    for method in OTHER_METHODS {
        let a = ui.req(method, &ui.entry(), &[], b"");

        assert_eq!(a.status, 405, "{method}: {}", described(&a));
        assert_eq!(a.header("allow"), Some("GET"), "{method}");
        if method == "HEAD" {
            fixed_head(&a, method_text_len);
        } else {
            plain(&a, 405, METHOD_TEXT);
            fixed(&a);
        }
    }

    // (b) A request that never becomes whole: two bytes of a body of five.
    let mut x = ui.raw();
    let mut partial = ui.head("GET", &ui.entry(), "Content-Length: 5\r\n");
    partial.extend_from_slice(b"ab");
    x.send(&partial);
    drop(x);

    // (c) Neither another method nor a request that never became whole spent the key.
    let c = ui.get(&ui.entry());
    // (d) Once the key is spent, the method no longer matters.
    let d = ui.req("POST", &ui.entry(), &[], b"");

    assert_eq!(c.status, 303, "{}", described(&c));
    refused(&d, KEY_TEXT);
}

#[test]
fn case_10_of_eight_requests_of_the_link_at_once_exactly_one_is_redirected() {
    let (_sb, ui) = alone(10);
    let together = Barrier::new(8);

    let answers: Vec<HttpAnswer> = std::thread::scope(|scope| {
        let threads: Vec<_> = (0..8)
            .map(|_| {
                scope.spawn(|| {
                    together.wait();
                    ui.get(&ui.entry())
                })
            })
            .collect();
        threads
            .into_iter()
            .map(|thread| thread.join().unwrap())
            .collect()
    });

    let (redirected, others): (Vec<&HttpAnswer>, Vec<&HttpAnswer>) =
        answers.iter().partition(|a| a.status == 303);
    assert_eq!(redirected.len(), 1, "{} answers with 303", redirected.len());
    assert_eq!(redirected[0].header("location"), Some(ui.at("").as_str()));
    assert_eq!(others.len(), 7);
    for a in others {
        refused(a, KEY_TEXT);
    }
}

#[test]
fn case_11_a_request_that_host_or_origin_refuses_does_not_spend_the_link() {
    let (_sb, ui) = alone(11);

    let a = ui.bare("GET", &ui.entry(), &[("Host", "example.com")], b"");
    let b = ui.req("GET", &ui.entry(), &[("Origin", "http://example.com")], b"");
    let c = ui.bare(
        "GET",
        &ui.entry(),
        &[("Host", &format!("localhost:{}", ui.port))],
        b"",
    );

    refused(&a, HOST_TEXT);
    refused(&b, ORIGIN_TEXT);
    // Neither refusal spent the key, and the location has no scheme and no host.
    assert_eq!(c.status, 303, "{}", described(&c));
    assert_eq!(c.header("location"), Some(ui.at("").as_str()));
}
