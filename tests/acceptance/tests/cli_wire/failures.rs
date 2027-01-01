//! Cases 12 to 15: a command of the four that fails (specification, CM4, EL2 and EL3).
//!
//! A failed command exits with 1, has written nothing to standard output, and leaves one line
//! on standard error. The cases are the failures that a client meets: nothing at the socket,
//! an error of the daemon, a daemon that takes the request and does not answer, and an answer
//! that does not read.
//!
//! Case 14 is the one case of the target with a thread that stands in for the daemon. It
//! follows the rule of the test cases: the thread reads the request whole before it closes
//! the connection, so the client has written its request when it meets the end, by cause and
//! not by a pause (design review 1, P2-1).

use std::io::{ErrorKind, Read};
use std::os::unix::net::{UnixListener, UnixStream};

use pero_acceptance::{Sandbox, wait_for};
use pero_contracts::api::{DaemonStatusRequest, ErrorCode, SecretNamesRequest, SpaceVarsRequest};

use crate::support::{
    Canned, OTHER, assert_line, assert_quiet, assert_starts, canned, same, tail, unread,
};

/// The end of the head of an HTTP request: the empty line.
const HEAD_END: &[u8] = b"\r\n\r\n";

/// The index of the first occurrence of `needle` in `data`.
fn find(data: &[u8], needle: &[u8]) -> Option<usize> {
    data.windows(needle.len())
        .position(|window| window == needle)
}

/// The length of the body that the head of a request names: the value of its header
/// `content-length`, whose name is compared without regard to the case of its letters.
/// `None` when the head names no such header, or a value that is no number.
fn named_length(head: &[u8]) -> Option<usize> {
    let head = String::from_utf8_lossy(head);
    // The first line is the request line.
    head.split("\r\n").skip(1).find_map(|line| {
        let (name, value) = line.split_once(':')?;
        if name.trim().eq_ignore_ascii_case("content-length") {
            value.trim().parse::<usize>().ok()
        } else {
            None
        }
    })
}

/// One read from the connection, appended to `data`. False when the connection has ended,
/// with its end or with an error.
fn read_more(connection: &mut UnixStream, data: &mut Vec<u8>) -> bool {
    let mut chunk = [0_u8; 4096];
    loop {
        match connection.read(&mut chunk) {
            Ok(0) => return false,
            Ok(count) => {
                data.extend_from_slice(&chunk[..count]);
                return true;
            }
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(_) => return false,
        }
    }
}

/// Reads one whole request from the connection and returns every byte that was read: the head
/// up to the empty line, then as many bytes of body as the `content-length` of the head names.
///
/// A head that names no `content-length` has no body: the function returns at the empty line
/// and reads nothing more, so it cannot wait for bytes that no header promised. A connection
/// that ends before the request is whole gives what was read until then.
///
/// The function writes nothing, and it returns only when the request is whole or the
/// connection has ended. The reads block without a limit of their own: what bounds them is the
/// watchdog of `Sandbox::run`, which ends the process on the other side of the connection.
fn read_request(connection: &mut UnixStream) -> Vec<u8> {
    let mut data = Vec::new();
    let head_len = loop {
        if let Some(at) = find(&data, HEAD_END) {
            break at + HEAD_END.len();
        }
        if !read_more(connection, &mut data) {
            return data;
        }
    };
    let whole = head_len + named_length(&data[..head_len]).unwrap_or(0);
    while data.len() < whole {
        if !read_more(connection, &mut data) {
            return data;
        }
    }
    data
}

#[test]
fn case_12_without_a_daemon_each_command_fails_with_one_line_that_names_the_socket() {
    // Nothing is at the socket of the sandbox.
    let sb = Sandbox::new();
    let socket = sb.socket().to_str().unwrap();

    let commands: [&[&str]; 5] = [
        &["status"],
        &["reload"],
        &["reload", "team"],
        &["secrets", "team"],
        &["vars", "team", "--json"],
    ];
    for args in commands {
        let out = sb.pero(args);

        assert_eq!(out.code, Some(1), "{args:?}: {out:?}");
        assert_quiet(&out);
        assert_starts(
            &out,
            &format!("cannot connect to the daemon on the socket {socket}: "),
        );
    }
}

#[test]
fn case_13_an_error_of_the_daemon_is_the_one_line_also_with_json() {
    let message = "the caller may not ask the daemon";
    let on = canned(Canned::new().error("daemon_status", ErrorCode::Forbidden, message));

    let commands: [&[&str]; 2] = [&["status"], &["status", "--json"]];
    for args in commands {
        let out = on.sb.pero(args);

        assert_eq!(out.code, Some(1), "{args:?}: {out:?}");
        assert_quiet(&out);
        assert_line(&out, message);
    }

    // One request for each process: no question about the version follows this code.
    on.assert_requests(&[("daemon_status", "{}"), ("daemon_status", "{}")]);
    on.stop();
}

#[test]
fn case_14_a_daemon_that_takes_the_request_and_does_not_answer_is_one_line() {
    let sb = Sandbox::new();
    let socket = sb.socket().to_str().unwrap();
    let listener = UnixListener::bind(sb.socket()).unwrap();
    // The listener does not block, so that `wait_for` can poll it and the look for a second
    // connection at the end returns at once. The clone shares that mode.
    listener.set_nonblocking(true).unwrap();
    let accepting = listener.try_clone().unwrap();

    let thread = std::thread::spawn(move || {
        let mut connection =
            wait_for(
                "pero to connect to the socket of the case",
                || match accepting.accept() {
                    Ok((connection, _)) => Some(connection),
                    Err(error) if error.kind() == ErrorKind::WouldBlock => None,
                    Err(error) => panic!("cannot accept a connection: {error}"),
                },
            );
        // On macOS a connection inherits the mode of its listener.
        connection.set_nonblocking(false).unwrap();
        // The whole request first. Only then is the connection closed, by the drop at the end
        // of this closure, without a byte written to it.
        read_request(&mut connection)
    });

    let out = sb.pero(&["status"]);
    let request = match thread.join() {
        Ok(request) => request,
        Err(_) => panic!("the thread of the case has ended with a panic: {out:?}"),
    };

    assert_eq!(out.code, Some(1), "{out:?}");
    assert_quiet(&out);
    assert_starts(
        &out,
        &format!(
            "the daemon on the socket {socket} did not answer the request /v1/daemon_status: "
        ),
    );
    assert!(
        request.starts_with(b"POST /v1/daemon_status HTTP/1.1\r\n"),
        "the thread read {:?}",
        String::from_utf8_lossy(&request)
    );

    // The process has ended, and a connection to a Unix socket is in the queue of its
    // listener when `connect` returns: a second connection of that process would wait here.
    match listener.accept() {
        Err(error) if error.kind() == ErrorKind::WouldBlock => {}
        Ok(_) => panic!("a second connection waits at the listener: {out:?}"),
        Err(error) => panic!("cannot look for a second connection: {error}"),
    }
}

#[test]
fn case_15_an_answer_that_does_not_read_is_checked_against_the_version_of_the_daemon() {
    // (a) The status itself does not read and names another version: the line says so.
    let on = canned(Canned::new().answer("daemon_status", 200, OTHER));
    let out = on.sb.pero(&["status"]);
    assert_eq!(out.code, Some(1), "{out:?}");
    assert_quiet(&out);
    let (text, _) = unread::<DaemonStatusRequest>(200, OTHER.as_bytes());
    assert_line(&out, &format!("{text}{}", tail()));
    on.assert_requests(&[("daemon_status", "{}"), ("daemon_status", "{}")]);
    on.stop();

    // (b) A daemon of this version: the line is the failure alone, without a word about a
    // version.
    let body = r#"{"space":"team","secrets":[],"added_later":true}"#;
    let on = canned(Canned::new().answer("secret_names", 200, body).answer(
        "daemon_status",
        200,
        same(),
    ));
    let out = on.sb.pero(&["secrets", "team"]);
    assert_eq!(out.code, Some(1), "{out:?}");
    assert_quiet(&out);
    let (text, _) = unread::<SecretNamesRequest>(200, body.as_bytes());
    assert_line(&out, &text);
    on.assert_requests(&[
        ("secret_names", r#"{"space":"team"}"#),
        ("daemon_status", "{}"),
    ]);
    on.stop();

    // (c) A daemon that names no version: nothing is canned for `daemon_status`.
    let body = r#"{"space":"team","vars":{},"added_later":true}"#;
    let on = canned(Canned::new().answer("space_vars", 200, body));
    let out = on.sb.pero(&["vars", "team"]);
    assert_eq!(out.code, Some(1), "{out:?}");
    assert_quiet(&out);
    let (text, _) = unread::<SpaceVarsRequest>(200, body.as_bytes());
    assert_line(&out, &text);
    on.assert_requests(&[
        ("space_vars", r#"{"space":"team"}"#),
        ("daemon_status", "{}"),
    ]);
    on.stop();
}
