//! Cases 1 to 5: the start of `ui`, the line with the link, the keys and the constants
//! (specification, C1 to C3, C5, K1, K2, sections 5.1 and 5.5).

use std::io::ErrorKind;
use std::net::{Ipv4Addr, TcpListener};

use pero_acceptance::{Sandbox, ServedUi, t0, tcp_request};
use pero_contracts::ManualClock;
use pero_dashboard::{
    ACCEPT_PAUSE, ANSWER_TIMEOUT, ENTROPY_BYTES, KEY_CHARS, Keys, MAX_CONNECTIONS, MAX_HEAD_BYTES,
    MAX_PAGE_FILES, MAX_PAGES_BYTES, REQUEST_TIMEOUT, UiLimits,
};

use crate::support::{alone, described, e, secs};

/// How often case 2 tries a port before it fails.
const TRIES: usize = 20;

#[test]
fn case_1_the_one_line_of_output_is_the_link_and_the_port_serves() {
    let (_sb, ui) = alone(1);

    let o1 = ui.served.output();
    let a = ui.get(&ui.at(""));
    let b = ui.get("/");
    let c = ui.get(&ui.entry());
    let o2 = ui.served.output();

    // Exactly `http://127.0.0.1:<p>/<K>` and one line feed.
    let port = o1
        .strip_prefix("http://127.0.0.1:")
        .and_then(|rest| rest.strip_suffix(&format!("/{}\n", ui.k)));
    let Some(port) = port else {
        panic!("{o1:?} is not the line of the link with the key {}", ui.k);
    };
    assert!(
        !port.is_empty() && port.bytes().all(|byte| byte.is_ascii_digit()),
        "{port:?} is not decimal digits"
    );
    assert!(!port.starts_with('0'), "{port:?} has a leading zero");
    let number: u32 = port.parse().unwrap();
    assert!((1..=65535).contains(&number), "{number}");
    assert_eq!(number, u32::from(ui.port));
    assert_eq!(Some(ui.served.link().as_str()), o1.strip_suffix('\n'));

    assert_eq!(a.status, 200, "{}", described(&a));
    assert_eq!(b.status, 403, "{}", described(&b));
    assert_eq!(c.status, 303, "{}", described(&c));
    // Nothing else was written.
    assert_eq!(o2, o1);
    assert_eq!(ui.served.ended(), None);
}

#[test]
fn case_2_a_named_port_is_the_port_of_the_link_and_serves() {
    let sb = Sandbox::new();
    let clock = ManualClock::new(t0());
    crate::listen();
    let keys = Keys::from_entropy(e(2));

    // The one case that needs a port that is both named and free: it lets go of a port that
    // the system gave it, and another program may take that port before `ui` binds it. A try
    // that lost its port is seen by the error of the bind and repeated with a new port.
    let mut serving = None;
    for _ in 0..TRIES {
        let q = {
            let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
            listener.local_addr().unwrap().port()
        };
        let u = ServedUi::start(sb.socket(), q, e(2), clock.clone(), UiLimits::default());
        match u.ended() {
            None => {
                serving = Some((q, u));
                break;
            }
            Some(Err(text)) if text.starts_with(&format!("cannot listen on 127.0.0.1:{q}: ")) => {}
            Some(other) => panic!("`ui` on the port {q} returned at its start: {other:?}"),
        }
    }
    let Some((q, u)) = serving else {
        panic!("{TRIES} tries in a row lost their port to another program");
    };

    let output = u.output();
    let a = tcp_request(
        q,
        "GET",
        &format!("/{}/", keys.session()),
        &[("Host", &format!("127.0.0.1:{q}"))],
        b"",
    );

    assert_eq!(output, format!("http://127.0.0.1:{q}/{}\n", keys.link()));
    assert_eq!(a.status, 200, "{}", described(&a));
}

#[test]
fn case_3_a_port_that_is_held_gives_the_bind_error_and_no_output() {
    let sb = Sandbox::new();
    let clock = ManualClock::new(t0());
    crate::listen();
    // Held for as long as the case runs, so nothing races for it.
    let held = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let q = held.local_addr().unwrap().port();

    let u = ServedUi::start(sb.socket(), q, e(3), clock.clone(), UiLimits::default());
    let o = u.output();
    let r = u.wait_end();

    assert_eq!(o, "");
    let Err(text) = r else {
        panic!("`ui` returned without an error on the held port {q}");
    };
    assert!(
        text.starts_with(&format!("cannot listen on 127.0.0.1:{q}: ")),
        "{text:?}"
    );
    // No connection was made to the port of the test.
    held.set_nonblocking(true).unwrap();
    match held.accept() {
        Err(error) if error.kind() == ErrorKind::WouldBlock => {}
        other => panic!("the held listener has a connection or failed: {other:?}"),
    }
}

/// What case 4 states of every `Keys`: 32 lower-case hexadecimal digits each, and a `Debug`
/// text that holds neither.
fn assert_keys_are_well_formed(k: &Keys) {
    for key in [k.link(), k.session()] {
        assert_eq!(key.len(), 32, "{key:?}");
        assert!(
            key.bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)),
            "{key:?}"
        );
    }
    let debug = format!("{k:?}");
    assert!(!debug.contains(k.link()), "{debug:?}");
    assert!(!debug.contains(k.session()), "{debug:?}");
}

#[test]
fn case_4_the_keys_are_the_hexadecimal_digits_of_the_two_halves_of_the_entropy() {
    let in_order: [u8; ENTROPY_BYTES] = std::array::from_fn(|i| u8::try_from(i).unwrap());
    let first = Keys::from_entropy(in_order);
    let second = Keys::from_entropy(e(4));
    let mut changed = e(4);
    changed[0] ^= 0xff;
    let third = Keys::from_entropy(changed);

    assert_eq!(first.link(), "000102030405060708090a0b0c0d0e0f");
    assert_eq!(first.session(), "101112131415161718191a1b1c1d1e1f");
    for k in [&first, &second, &third] {
        assert_keys_are_well_formed(k);
    }
    // The link key is the first half of the entropy, the session key the second.
    assert_ne!(second.link(), third.link());
    assert_eq!(second.session(), third.session());
}

#[test]
fn case_5_the_constants_and_the_default_limits() {
    assert_eq!(ENTROPY_BYTES, 32);
    assert_eq!(KEY_CHARS, 32);
    assert_eq!(MAX_CONNECTIONS, 32);
    assert_eq!(MAX_HEAD_BYTES, 16_384);
    assert_eq!(REQUEST_TIMEOUT, secs(30));
    assert_eq!(ANSWER_TIMEOUT, secs(30));
    assert_eq!(ACCEPT_PAUSE, secs(1));
    assert_eq!(MAX_PAGE_FILES, 256);
    assert_eq!(MAX_PAGES_BYTES, 2_097_152);
    assert_eq!(
        UiLimits::default(),
        UiLimits {
            max_connections: MAX_CONNECTIONS,
            request_timeout: REQUEST_TIMEOUT,
            answer_timeout: ANSWER_TIMEOUT,
        }
    );
}
