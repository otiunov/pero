//! Cases 13 to 15: no answer, a signal, and an output that nobody reads (specification, MD2,
//! MD3, MD5, ME1, ME2, ME5, ME6 and MO5).
//!
//! Case 14, form a, is the one case of the target with a thread that stands in for the
//! daemon. The thread reads the request whole and then keeps the connection open, so the call
//! of the bridge waits for its answer when the termination signal comes, by cause and not by
//! a pause. No test sends that signal: the harness hands it to its sender for the process
//! that the case started and that the harness still holds.

use std::io::{ErrorKind, Read};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::mpsc::{self, TryRecvError};

use pero_acceptance::wait_for;
use serde_json::json;

use crate::mcp_support::{
    Canned, ONE, assert_same, call, fail, good, m, mcall_with, nobody, note, req, res, serve,
};
use crate::support::{Talk, assert_fails, assert_line1, cannot, mcp, one_sentence};

#[test]
fn case_13_a_daemon_that_comes_and_goes_between_the_calls() {
    let on = nobody();
    let start = cannot(&on);
    let mut c = mcp(&on);

    // Nothing is on the socket: the call is a tool result, and the process goes on.
    c.say(&call(1, "daemon_status"));
    let first = c.hear();
    assert_fails(&first, 1, &start);
    c.say(&req(2, "ping"));
    c.hear_as(&res(2, json!({})));

    // A daemon has come: every call opens its own connection.
    let served = serve(
        on.sb.socket(),
        &Canned::new().answer("daemon_status", 200, ONE),
    );
    c.say(&call(3, "daemon_status"));
    c.hear_as(&res(3, good(ONE)));

    // It has gone again.
    served.stop();
    c.say(&call(4, "daemon_status"));
    let fourth = c.hear();
    assert_fails(&fourth, 4, &start);
    c.say(&mcall_with(5, "daemon_status", json!({})));
    let fifth = c.hear();
    // The modern form of the same result, with its own one text.
    let text = one_sentence(&fifth);
    assert!(
        text.starts_with(&start),
        "{text:?} does not start with {start:?}"
    );
    assert_same(
        &fifth,
        &res(5, m(fail(&text))),
        "the modern result of a call without an answer",
    );
    c.say(&req(6, "ping"));
    c.hear_as(&res(6, json!({})));
    c.close_input();
    let ended = c.end();

    ended.assert_code(Some(0));
    ended.assert_only(6);
    ended.assert_quiet();
}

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
/// and reads nothing more. A connection that ends before the request is whole gives what was
/// read until then. The function writes nothing.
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
fn case_14_form_a_a_termination_signal_ends_a_call_that_waits_for_its_answer() {
    let on = nobody();
    let listener = UnixListener::bind(on.sb.socket()).unwrap();
    // The listener does not block, so that `wait_for` can poll it and the look for a second
    // connection at the end returns at once. The clone shares that mode.
    listener.set_nonblocking(true).unwrap();
    let accepting = listener.try_clone().unwrap();
    // What the thread read, for the test; and the word of the test that lets the thread go.
    let (hand_over, handed) = mpsc::channel::<Vec<u8>>();
    let (let_go, released) = mpsc::channel::<()>();

    let thread = std::thread::spawn(move || {
        let connection = wait_for("the bridge to connect to the socket of the case", || {
            // The test has let go before anything connected: it has ended with a failure.
            if !matches!(released.try_recv(), Err(TryRecvError::Empty)) {
                return Some(None);
            }
            match accepting.accept() {
                Ok((connection, _)) => Some(Some(connection)),
                Err(error) if error.kind() == ErrorKind::WouldBlock => None,
                Err(error) => panic!("cannot accept a connection: {error}"),
            }
        });
        let Some(mut connection) = connection else {
            return;
        };
        // On macOS a connection inherits the mode of its listener.
        connection.set_nonblocking(false).unwrap();
        // The whole request first, before anything else.
        let request = read_request(&mut connection);
        // The test is gone only when it has failed: then nobody reads this.
        let _ = hand_over.send(request);
        // The connection stays open, without a byte written to it, until the test lets go:
        // with its word, or by the drop of its end when it ends.
        let _ = released.recv();
        drop(connection);
    });

    let mut c = mcp(&on);
    c.say(&req(1, "ping"));
    c.hear_as(&res(1, json!({})));
    c.say(&call(2, "daemon_status"));
    // The daemon of the case has taken the request, whole, and does not answer: the call
    // waits.
    let request = wait_for(
        "the thread of the case to read the request of the call",
        || match handed.try_recv() {
            Ok(request) => Some(request),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                panic!("the thread of the case has ended before it had read a request")
            }
        },
    );
    c.terminate();
    let ended = c.end();

    drop(let_go);
    if thread.join().is_err() {
        panic!("the thread of the case has ended with a panic");
    }

    // The signal ended the process: it has no exit code of its own.
    ended.assert_code(None);
    // Nothing was written for the call.
    ended.assert_only(1);
    ended.assert_quiet();
    assert!(
        request.starts_with(b"POST /v1/daemon_status HTTP/1.1\r\n"),
        "the thread read {:?}",
        String::from_utf8_lossy(&request)
    );
    // A connection to a Unix socket is in the queue of its listener when `connect` returns,
    // and the process has ended: a second connection would wait here.
    match listener.accept() {
        Err(error) if error.kind() == ErrorKind::WouldBlock => {}
        Ok(_) => panic!("a second connection waits at the listener"),
        Err(error) => panic!("cannot look for a second connection: {error}"),
    }
}

#[test]
fn case_14_form_b_a_termination_signal_ends_a_bridge_that_waits_for_a_line() {
    let on = nobody();
    let mut c = mcp(&on);

    c.say(&req(1, "ping"));
    c.hear_as(&res(1, json!({})));
    c.terminate();
    // The input is left open: it is the signal that ends the process.
    let ended = c.end();

    ended.assert_code(None);
    ended.assert_only(1);
    ended.assert_quiet();
}

#[test]
fn case_15_form_a_an_output_that_nobody_reads_is_one_line_and_the_code_1() {
    let on = nobody();
    let mut c = Talk::start_unread(on.sb.command(&["mcp"]));

    c.say(&req(1, "ping"));
    // The input is left open: the process ends because its answer cannot be written.
    let ended = c.end();

    // The code 1, and not the end by a signal.
    ended.assert_code(Some(1));
    assert_eq!(ended.out.stdout, "", "{:?}", ended.out);
    assert_line1(&ended.out, "pero: cannot write the output: ");
}

#[test]
fn case_15_form_b_an_output_that_nobody_reads_does_not_fail_what_writes_nothing() {
    let on = nobody();
    let mut c = Talk::start_unread(on.sb.command(&["mcp"]));

    // A notification is not answered: the bridge has nothing to write.
    c.say(&note("notifications/initialized"));
    c.close_input();
    let ended = c.end();

    ended.assert_code(Some(0));
    ended.assert_quiet();
}
