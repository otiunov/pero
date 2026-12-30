//! Cases 36 and 37: bytes that are no request, and one request per connection
//! (specification, M1 to M4, N1).

use crate::support::{
    alone, assert_index, described, one_answer, one_answer_of_a_version, shown, with_daemon,
};

#[test]
fn case_36_bytes_that_are_no_request_get_no_page_and_do_not_end_the_server() {
    let (_sb, script, _daemon, ui) = with_daemon(36);

    // (a) No HTTP at all.
    let mut x = ui.raw();
    x.send(b"hello\r\n\r\n");
    let a = x.rest();
    // (b) A connection that is closed without a byte.
    drop(ui.raw());
    // (c) A head of more than `MAX_HEAD_BYTES` bytes.
    let mut x = ui.raw();
    let fill = format!("X-Fill: {}\r\n", "a".repeat(20_000));
    x.send(&ui.head("GET", &ui.at(""), &fill));
    let c = x.rest();
    // (d) A body that ends before the length that its head gives.
    let mut x = ui.raw();
    let mut short = ui.head(
        "POST",
        &ui.api_target("daemon_status"),
        "Content-Length: 10\r\n",
    );
    short.extend_from_slice(b"abc");
    x.send(&short);
    x.close_sending();
    let d = x.rest();
    let started = script.started();
    let g = ui.get(&ui.at(""));

    // What `hyper` answers by itself, or no byte, is fine; a page is not.
    assert!(!a.starts_with(b"HTTP/1.1 200"), "(a) {:?}", shown(&a));
    assert!(!c.starts_with(b"HTTP/1.1 200"), "(c) {:?}", shown(&c));
    // No answer, and nothing was forwarded: the connection of (d) has ended.
    assert_eq!(d, b"", "(d) {:?}", shown(&d));
    assert_eq!(started, 0);
    // The server goes on.
    assert_eq!(g.status, 200, "{}", described(&g));
    assert_eq!(ui.served.ended(), None);
}

#[test]
fn case_37_a_connection_carries_one_request() {
    let (_sb, ui) = alone(37);

    // (a) Two requests in one write: the second is not looked at.
    let mut x = ui.raw();
    let one = ui.head("GET", &ui.at(""), "");
    x.send(&[one.as_slice(), one.as_slice()].concat());
    let a = one_answer(&x.rest());
    // (b) A request of HTTP/1.0.
    let mut y = ui.raw();
    y.send(format!("GET {} HTTP/1.0\r\nHost: {}\r\n\r\n", ui.at(""), ui.h).as_bytes());
    let (version, b) = one_answer_of_a_version(&y.rest());

    assert_index(&a);
    assert_eq!(a.header("connection"), Some("close"));
    assert_index(&b);
    assert!(
        matches!(version.as_str(), "HTTP/1.0" | "HTTP/1.1"),
        "{version}"
    );
}
