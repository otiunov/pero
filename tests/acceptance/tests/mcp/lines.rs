//! Cases 3 to 14: lines (specification, B3 to B5 and FR1 to FR7).
//!
//! What a message is, which bytes are skipped, what a line that is no JSON or is too long is
//! answered with, the order of the answers, and the three ends of the bridge: the end of the
//! input, an error of the input and an error of the output.

use std::cell::RefCell;
use std::io::{self, BufRead, Read, Write};
use std::rc::Rc;

use pero_api::mcp::{MAX_MESSAGE_BYTES, McpError};
use pero_contracts::api::ErrorCode;
use serde_json::{Value, json};

use crate::support::{
    Canned, E_LONG, E_PARSE, Entry, Out, REFUSED, Steps, bridge_into, call, call_with, canned,
    chain, clean, err0, good, lines, mreq, mreq_with, nobody, note, req, req_with, res, run,
    write_count,
};

/// The text of a message on one line, without a line feed.
fn text(message: &Value) -> String {
    message.to_string()
}

#[tokio::test(flavor = "local")]
async fn case_03_an_input_without_a_byte_ends_the_bridge_and_writes_nothing() {
    let on = nobody();

    let talked = on.talk_bytes(Vec::new()).await;

    talked.assert_nothing_written();
}

#[tokio::test(flavor = "local")]
async fn case_04_empty_lines_and_lines_of_spaces_tabs_and_carriage_returns_are_skipped() {
    let on = nobody();

    // Four messages: an empty line; a line of one space; a line of a tab and a carriage
    // return; and two spaces without a line feed at the end.
    let talked = on.talk_bytes(b"\n \n\t\r\n  ".to_vec()).await;

    talked.assert_nothing_written();
}

#[tokio::test(flavor = "local")]
async fn case_05_a_ping_is_answered_with_one_clean_line() {
    let on = nobody();

    let talked = on.talk(&[req(1, "ping")]).await;

    talked.assert_answers(&[res(1, json!({}))]);
}

#[tokio::test(flavor = "local")]
async fn case_06_form_a_the_bytes_behind_the_last_line_feed_are_a_message() {
    let on = nobody();

    // No line feed behind the message.
    let talked = on.talk_bytes(text(&req(1, "ping")).into_bytes()).await;

    talked.assert_answers(&[res(1, json!({}))]);
}

#[tokio::test(flavor = "local")]
async fn case_06_form_b_a_carriage_return_before_the_line_feed_is_no_part_of_the_message() {
    let on = nobody();
    let input = format!("{}\r\n{}\r\n", text(&req(1, "ping")), text(&req(2, "ping")));

    let talked = on.talk_bytes(input.into_bytes()).await;

    talked.assert_answers(&[res(1, json!({})), res(2, json!({}))]);
}

#[tokio::test(flavor = "local")]
async fn case_07_a_line_that_is_not_one_json_value_is_a_parse_error_without_id() {
    let on = nobody();
    let input = format!(
        "hello\n{}\n{}\n{}\n",
        // Cut before its end.
        r#"{"jsonrpc":"2.0","id":1,"method":"ping""#,
        r#"{"a":1}{"b":2}"#,
        text(&req(2, "ping"))
    );

    let talked = on.talk_bytes(input.into_bytes()).await;

    talked.assert_answers(&[
        err0(E_PARSE),
        err0(E_PARSE),
        err0(E_PARSE),
        res(2, json!({})),
    ]);
}

#[tokio::test(flavor = "local")]
async fn case_08_a_line_that_is_not_utf_8_is_a_parse_error_without_id() {
    let on = nobody();
    let mut input = vec![0xFF, 0xFE, b'\n'];
    // `req(1, "ping")` with the byte 0xC3 inside the text of its method.
    input.extend_from_slice(br#"{"jsonrpc":"2.0","id":1,"method":"pi"#);
    input.push(0xC3);
    input.extend_from_slice(br#"ng"}"#);
    input.push(b'\n');

    let talked = on.talk_bytes(input).await;

    talked.assert_answers(&[err0(E_PARSE), err0(E_PARSE)]);
}

/// `N` of case 9, which every form asserts to be 4 194 304.
fn bound() -> usize {
    assert_eq!(MAX_MESSAGE_BYTES, 4_194_304);
    MAX_MESSAGE_BYTES
}

/// `req(1, "ping")` followed by spaces up to `length` bytes, without a line feed.
fn padded_ping(length: usize) -> Vec<u8> {
    let mut message = text(&req(1, "ping")).into_bytes();
    assert!(message.len() < length);
    message.resize(length, b' ');
    message
}

#[tokio::test(flavor = "local")]
async fn case_09_form_a_a_message_of_exactly_the_bound_is_handled_as_any_other() {
    let on = nobody();
    let mut input = padded_ping(bound());
    input.push(b'\n');

    let talked = on.talk_bytes(input).await;

    talked.assert_answers(&[res(1, json!({}))]);
}

#[tokio::test(flavor = "local")]
async fn case_09_form_b_one_byte_more_is_too_long_and_the_next_message_is_answered() {
    let on = nobody();
    let mut input = padded_ping(bound() + 1);
    input.push(b'\n');
    input.extend_from_slice(&lines(&[req(2, "ping")]));

    let talked = on.talk_bytes(input).await;

    talked.assert_answers(&[err0(E_LONG), res(2, json!({}))]);
}

#[tokio::test(flavor = "local")]
async fn case_09_form_c_a_message_that_is_too_long_and_ends_with_the_input() {
    let on = nobody();
    // No line feed at the end.
    let input = vec![b'a'; bound() + 1];

    let talked = on.talk_bytes(input).await;

    talked.assert_answers(&[err0(E_LONG)]);
}

#[tokio::test(flavor = "local")]
async fn case_09_form_d_the_bridge_goes_on_behind_the_line_feed_of_a_long_line() {
    let on = nobody();
    let mut input = vec![b'a'; 3 * bound() + 7];
    input.push(b'\n');
    input.extend_from_slice(&lines(&[req(3, "ping")]));

    let talked = on.talk_bytes(input).await;

    talked.assert_answers(&[err0(E_LONG), res(3, json!({}))]);
}

#[tokio::test(flavor = "local")]
async fn case_10_three_messages_are_answered_with_three_writes_in_the_order_of_the_input() {
    let on = nobody();

    let talked = on
        .talk(&[req(1, "ping"), req("b", "ping"), req(3, "ping")])
        .await;

    talked.assert_answers(&[res(1, json!({})), res("b", json!({})), res(3, json!({}))]);
}

/// What an action of case 11 finds: the list of the writer and the number of requests so far.
type Found = (Vec<Entry>, usize);

#[tokio::test(flavor = "local")]
async fn case_11_a_message_is_answered_and_flushed_before_the_next_one_is_read() {
    let dispatch = Canned::new().answer("daemon_status", 200, r#"{"ok":1}"#);
    let on = canned(dispatch.clone());
    let out = Out::new();
    // What each of the two actions finds.
    let found: Rc<RefCell<Vec<Found>>> = Rc::default();
    let look = || {
        let (out, dispatch, found) = (out.clone(), dispatch.clone(), Rc::clone(&found));
        move || {
            found
                .borrow_mut()
                .push((out.entries(), dispatch.calls().len()));
        }
    };
    let mut input = Steps::new()
        .line(&call(1, "daemon_status"))
        .action(look())
        .line(&req(2, "ping"))
        .action(look());

    let talked = bridge_into(&on.client, &mut input, &out).await;

    let first = res(1, good(r#"{"ok":1}"#));
    talked.assert_answers(&[first.clone(), res(2, json!({}))]);
    let found = found.borrow();
    assert_eq!(found.len(), 2, "both actions ran");
    // The first action: exactly one write, which is clean and is the answer of the call, and
    // one request at the server.
    let (entries, requests) = &found[0];
    assert_eq!(clean(entries), [first]);
    assert_eq!(*requests, 1);
    // The second action: two writes.
    let (entries, _) = &found[1];
    assert_eq!(clean(entries).len(), 2);
    on.stop();
}

/// A reader that gives one line and then fails.
struct Broken {
    line: Vec<u8>,
    read: usize,
}

impl BufRead for Broken {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        if self.read < self.line.len() {
            Ok(&self.line[self.read..])
        } else {
            Err(io::Error::other("the pipe broke"))
        }
    }

    fn consume(&mut self, count: usize) {
        self.read = (self.read + count).min(self.line.len());
    }
}

impl Read for Broken {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        let rest = self.fill_buf()?;
        let count = rest.len().min(into.len());
        into[..count].copy_from_slice(&rest[..count]);
        self.consume(count);
        Ok(count)
    }
}

#[tokio::test(flavor = "local")]
async fn case_12_an_error_of_the_input_ends_the_bridge_and_what_was_written_stays() {
    let on = nobody();
    let mut input = Broken {
        line: lines(&[req(1, "ping")]),
        read: 0,
    };

    let talked = on.bridge(&mut input).await;

    match &talked.result {
        Err(error @ McpError::Input(_)) => {
            assert_eq!(chain(error), "cannot read the input: the pipe broke");
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(talked.messages(), [res(1, json!({}))]);
}

/// A writer that fails: in its `write`, or in its `flush` after a `write` that took everything.
struct Faulty {
    write_fails: bool,
    flush_fails: bool,
    entries: Vec<Entry>,
    /// The calls of `write`, also those that failed.
    writes: usize,
}

impl Faulty {
    fn new(write_fails: bool, flush_fails: bool) -> Faulty {
        Faulty {
            write_fails,
            flush_fails,
            entries: Vec::new(),
            writes: 0,
        }
    }

    fn gone() -> io::Error {
        io::Error::other("the host is gone")
    }
}

impl Write for Faulty {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.writes += 1;
        if self.write_fails {
            return Err(Faulty::gone());
        }
        self.entries.push(Entry::Write(bytes.to_vec()));
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.entries.push(Entry::Flush);
        if self.flush_fails {
            return Err(Faulty::gone());
        }
        Ok(())
    }
}

/// The lines of case 13, its result and its requests, for this writer.
async fn assert_the_output_fails(mut out: Faulty) -> Faulty {
    let on = canned(Canned::new().answer("daemon_status", 200, "{}"));
    let mut input = io::Cursor::new(lines(&[req(1, "ping"), call(2, "daemon_status")]));

    let result = run(&on.client, &mut input, &mut out).await;

    match &result {
        Err(error @ McpError::Output(_)) => {
            assert_eq!(chain(error), "cannot write the output: the host is gone");
        }
        other => panic!("{other:?}"),
    }
    // Nothing more is written (FR7), and nothing is sent.
    assert_eq!(out.writes, 1, "the calls of write");
    on.assert_requests(&[]);
    on.stop();
    out
}

#[tokio::test(flavor = "local")]
async fn case_13_form_a_a_write_that_fails_ends_the_bridge_at_once() {
    assert_the_output_fails(Faulty::new(true, false)).await;
}

#[tokio::test(flavor = "local")]
async fn case_13_form_b_a_flush_that_fails_ends_the_bridge_at_once() {
    let out = assert_the_output_fails(Faulty::new(false, true)).await;

    // The one write that the writer took is clean: the failed call of flush is in the list.
    assert_eq!(write_count(&out.entries), 1);
    assert_eq!(clean(&out.entries).len(), 1);
}

#[tokio::test(flavor = "local")]
async fn case_14_a_whole_conversation_has_no_byte_outside_a_message() {
    // `é` and U+2028 are raw characters of the body; the other three are escapes of JSON.
    let status = "{\"version\":\"9.9.9-other\",\"note\":\"a\\nb\\r\\u001b[31m \u{e9} \u{2028}\"}";
    let on = canned(
        Canned::new()
            .answer("daemon_status", 200, status)
            .error("run_start", ErrorCode::BadRequest, REFUSED)
            // Two lines, with a real line feed between them.
            .answer("run_show", 200, "not json\nat all"),
    );
    let messages = [
        req(1, "ping"),
        note("notifications/initialized"),
        mreq(2, "server/discover"),
        req_with(
            3,
            "initialize",
            json!({
                "protocolVersion": "2025-11-25",
                "capabilities": {},
                "clientInfo": { "name": "host", "version": "1" },
            }),
        ),
        req(4, "tools/list"),
        mreq(5, "tools/list"),
        call(6, "daemon_status"),
        call_with(7, "run_start", json!({})),
        call(8, "nope"),
        mreq_with(
            9,
            "subscriptions/listen",
            json!({ "notifications": { "toolsListChanged": true } }),
        ),
        call_with(10, "run_show", json!({})),
        mreq(11, "resources/list"),
        res(99, json!({})),
    ];
    // The lines 1 to 3: an empty line, `hello` and `[]`. The last line has no line feed.
    let mut input = b"\nhello\n[]\n".to_vec();
    input.extend_from_slice(&lines(&messages));
    input.extend_from_slice(text(&req(12, "ping")).as_bytes());

    let talked = on.talk_bytes(input).await;

    // Exactly 14 writes, each clean. The lines 1, 5 and 16 have no write.
    let written = talked.written(14);
    let ids: Vec<Option<&Value>> = written.iter().map(|message| message.get("id")).collect();
    let id = |number: i64| Some(json!(number));
    let expected = [
        // `hello` and `[]`.
        None,
        None,
        id(1),
        id(2),
        id(3),
        id(4),
        id(5),
        id(6),
        id(7),
        id(8),
        // The acknowledgement of the subscription with the id 9.
        None,
        id(10),
        id(11),
        id(12),
    ];
    assert_eq!(
        ids,
        expected.iter().map(Option::as_ref).collect::<Vec<_>>(),
        "the ids of the 14 writes"
    );
    assert_eq!(
        written[10].get("method"),
        Some(&json!("notifications/subscriptions/acknowledged"))
    );
    // The case compares no more than this: every message of it is compared whole by another
    // case.
    on.stop();
}
