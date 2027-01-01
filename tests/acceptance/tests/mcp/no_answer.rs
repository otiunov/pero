//! Cases 60 to 63: no answer (specification, TR4, TC6, B6, D14 and DV3).
//!
//! A call that gets no answer of the daemon is a tool result with one sentence, and the
//! bridge goes on: nothing at the socket, a socket file that nobody listens on, a daemon that
//! takes the request and does not answer, and a daemon that comes and goes between two calls.
//!
//! Case 62 is the one case of the target with a thread that stands in for the daemon. It has
//! the form of case 14 of 166: the thread reads the request whole before it closes the
//! connection, so the client has written its request when it meets the end, by cause and not
//! by a pause.

use std::cell::RefCell;
use std::io::{ErrorKind, Read};
use std::os::unix::net::{UnixListener, UnixStream};
use std::rc::Rc;

use pero_acceptance::{Served, wait_for};
use pero_api::cli::safe_text;
use serde_json::{Value, json};

use crate::support::{
    Canned, ONE, Out, Steps, assert_same, bridge_into, call, fail, good, m, mcall_with, nobody,
    req, res, serve,
};

/// How the sentence of a call starts when nothing could be connected to at the socket `P`.
fn cannot_connect(socket: &str) -> String {
    safe_text(&format!(
        "cannot connect to the daemon on the socket {socket}: "
    ))
}

/// The one text of a tool result that is the sentence of a failure: the result has `isError`
/// true, no `structuredContent` and one entry in `content`. Returns the text of that entry.
#[track_caller]
fn one_sentence(message: &Value) -> String {
    let result = &message["result"];
    assert_eq!(result["isError"], json!(true), "{message}");
    assert!(result.get("structuredContent").is_none(), "{message}");
    match result["content"].as_array().map(Vec::as_slice) {
        Some([entry]) => match entry["text"].as_str() {
            Some(text) => text.to_owned(),
            None => panic!("the entry of `content` has no text: {message}"),
        },
        _ => panic!("`content` has not exactly one entry: {message}"),
    }
}

/// The message is the legacy result `FAIL` of a sentence that starts with this text.
#[track_caller]
fn assert_fails(message: &Value, id: i64, start: &str) {
    let text = one_sentence(message);
    assert!(
        text.starts_with(start),
        "{text:?} does not start with {start:?}"
    );
    // The whole message: the result has no other member (5.4).
    assert_same(
        message,
        &res(id, fail(&text)),
        "the result of a call without an answer",
    );
}

#[tokio::test(flavor = "local")]
async fn case_60_a_call_without_a_daemon_is_a_tool_result_and_the_bridge_goes_on() {
    let on = nobody();
    let start = cannot_connect(&on.socket());

    let talked = on
        .talk(&[
            call(1, "daemon_status"),
            req(2, "ping"),
            mcall_with(3, "run_list", json!({})),
        ])
        .await;

    let written = talked.written(3);
    assert_fails(&written[0], 1, &start);
    assert_eq!(written[1], res(2, json!({})));
    // The third has `resultType` and `_meta`: the modern form of the same result.
    let text = one_sentence(&written[2]);
    assert!(text.starts_with(&start), "{text:?}");
    assert_same(
        &written[2],
        &res(3, m(fail(&text))),
        "the modern result of a call without an answer",
    );
}

#[tokio::test(flavor = "local")]
async fn case_61_a_socket_file_that_nobody_listens_on() {
    let on = nobody();
    // The listener is bound and dropped at once: the file stays, and nobody listens.
    drop(UnixListener::bind(on.sb.socket()).unwrap());
    assert!(on.sb.socket().exists(), "the socket file stays");

    let talked = on.talk(&[call(1, "daemon_status")]).await;

    let written = talked.written(1);
    assert_fails(&written[0], 1, &cannot_connect(&on.socket()));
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

#[tokio::test(flavor = "local")]
async fn case_62_a_daemon_that_takes_the_request_and_does_not_answer() {
    let on = nobody();
    let socket = on.socket();
    let listener = UnixListener::bind(on.sb.socket()).unwrap();
    // The listener does not block, so that `wait_for` can poll it and the look for a second
    // connection at the end returns at once. The clone shares that mode.
    listener.set_nonblocking(true).unwrap();
    let accepting = listener.try_clone().unwrap();

    let thread = std::thread::spawn(move || {
        let mut connection =
            wait_for(
                "the bridge to connect to the socket of the case",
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

    let talked = on.talk(&[call(1, "daemon_status"), req(2, "ping")]).await;
    let request = match thread.join() {
        Ok(request) => request,
        Err(_) => panic!("the thread of the case has ended with a panic"),
    };

    let written = talked.written(2);
    assert_fails(
        &written[0],
        1,
        &safe_text(&format!(
            "the daemon on the socket {socket} did not answer the request /v1/daemon_status: "
        )),
    );
    assert_eq!(written[1], res(2, json!({})));
    assert!(
        request.starts_with(b"POST /v1/daemon_status HTTP/1.1\r\n"),
        "the thread read {:?}",
        String::from_utf8_lossy(&request)
    );

    // The bridge has ended, and a connection to a Unix socket is in the queue of its listener
    // when `connect` returns: a second connection would wait here. Nothing was sent again,
    // and the version was not asked.
    match listener.accept() {
        Err(error) if error.kind() == ErrorKind::WouldBlock => {}
        Ok(_) => panic!("a second connection waits at the listener"),
        Err(error) => panic!("cannot look for a second connection: {error}"),
    }
}

#[tokio::test(flavor = "local")]
async fn case_63_a_daemon_that_comes_and_goes_between_two_calls() {
    let on = nobody();
    let start = cannot_connect(&on.socket());
    let dispatch = Canned::new().answer("daemon_status", 200, ONE);
    // The server of the case, from the first action to the second.
    let served: Rc<RefCell<Option<Served>>> = Rc::default();
    let come = {
        let (served, dispatch) = (Rc::clone(&served), dispatch.clone());
        let socket = on.sb.socket().to_path_buf();
        move || {
            let started = serve(&socket, &dispatch);
            served.borrow_mut().replace(started);
        }
    };
    let go = {
        let served = Rc::clone(&served);
        move || match served.borrow_mut().take() {
            Some(served) => served.stop(),
            None => panic!("the server of the case was not started"),
        }
    };
    let mut input = Steps::new()
        .line(&call(1, "daemon_status"))
        .action(come)
        .line(&call(2, "daemon_status"))
        .action(go)
        .line(&call(3, "daemon_status"))
        .line(&req(4, "ping"));

    let talked = bridge_into(&on.client, &mut input, &Out::new()).await;

    let written = talked.written(4);
    assert_fails(&written[0], 1, &start);
    assert_eq!(written[1], res(2, good(ONE)));
    assert_fails(&written[2], 3, &start);
    assert_eq!(written[3], res(4, json!({})));
}
