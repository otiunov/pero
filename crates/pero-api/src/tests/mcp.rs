//! Unit tests of the `pero mcp` bridge of 153-mcp: the unit cases U1 to U9 of its test cases
//! and U10 of the ruling of its design review. Every test is named by the number of its case.
//!
//! The acceptance target `mcp` holds the messages of the bridge. These tests hold what that
//! target leaves to the crate: a reader that gives one byte at a time, one that is interrupted,
//! a line that is far longer than the bound, a writer that takes one byte at a time, and the
//! private texts and places of the module.
//!
//! No reader of a test blocks: each answers at once, from memory.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::io::{BufRead, Cursor, ErrorKind, Read, Write};
use std::rc::Rc;

use pero_contracts::api::{
    ApiError, COMMANDS, Caller, CommandInfo, DaemonStatusRequest, ErrorCode, MAX_REQUEST_BYTES,
    ResponseError, decode_request,
};
use serde_json::{Value, json};

use super::{Served, bounded, err, socket_in_temp, start};
use crate::cli::{CliError, VERSION};
use crate::client::{Client, ClientError};
use crate::mcp::lines::{self, Line};
use crate::mcp::message::{Answer, encode, shown};
use crate::mcp::tools::{large, note};
use crate::mcp::{MAX_MESSAGE_BYTES, McpArgs, McpError, SHOWN_CHARS, mcp};
use crate::server::Dispatch;

/// A `Dispatch` that answers each command with the status and the body that the test gave
/// for it, and records the name of every request.
#[derive(Default)]
struct Canned {
    answers: BTreeMap<&'static str, (u16, Vec<u8>)>,
    calls: RefCell<Vec<&'static str>>,
}

impl Canned {
    fn answer(mut self, name: &'static str, status: u16, body: impl AsRef<[u8]>) -> Canned {
        self.answers.insert(name, (status, body.as_ref().to_vec()));
        self
    }
}

impl Dispatch for Canned {
    async fn dispatch(
        &self,
        command: &'static CommandInfo,
        _caller: &Caller,
        _body: &[u8],
    ) -> (u16, Vec<u8>) {
        self.calls.borrow_mut().push(command.name);
        match self.answers.get(command.name) {
            Some(answer) => answer.clone(),
            None => err(ErrorCode::Internal, "nothing is canned for the command"),
        }
    }
}

/// One call of the writer of a test.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Entry {
    Write(Vec<u8>),
    Flush,
}

/// A writer that keeps every call, in its order.
#[derive(Default)]
struct Recorded {
    entries: Vec<Entry>,
}

impl Write for Recorded {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.entries.push(Entry::Write(bytes.to_vec()));
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.entries.push(Entry::Flush);
        Ok(())
    }
}

/// The messages of the list, which must be a write and one flush for each message and nothing
/// else: the write is one line that is one JSON object.
fn messages(entries: &[Entry]) -> Vec<Value> {
    assert_eq!(entries.len() % 2, 0, "{entries:?}");
    entries
        .chunks(2)
        .map(|pair| {
            let [Entry::Write(bytes), Entry::Flush] = pair else {
                panic!("expected a write and a flush, found {pair:?}");
            };
            let text = std::str::from_utf8(bytes).unwrap();
            let line = text.strip_suffix('\n').unwrap();
            assert!(!line.contains('\n') && !line.contains('\r'), "{line:?}");
            let message: Value = serde_json::from_str(line).unwrap();
            assert!(message.is_object());
            message
        })
        .collect()
}

/// A client of a socket that nothing serves, with the folder that keeps its path.
fn nobody() -> (tempfile::TempDir, Client) {
    let (temp, socket) = socket_in_temp();
    (temp, Client::new(socket))
}

/// Runs the bridge with this reader and returns its result and every call of its writer.
async fn bridge(client: &Client, input: &mut dyn BufRead) -> (Result<(), McpError>, Vec<Entry>) {
    let mut out = Recorded::default();
    let result = bounded("the bridge", mcp(McpArgs {}, client, input, &mut out)).await;
    (result, out.entries)
}

/// The bytes of these messages, each on one line and followed by one line feed.
fn lines_of(messages: &[Value]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for message in messages {
        bytes.extend_from_slice(message.to_string().as_bytes());
        bytes.push(b'\n');
    }
    bytes
}

fn ping(id: u64) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "method": "ping" })
}

fn pong(id: u64) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": {} })
}

fn too_long() -> Value {
    json!({
        "jsonrpc": "2.0",
        "error": {
            "code": -32600,
            "message": "Invalid Request: the message has more than 4194304 bytes",
        },
    })
}

/// A reader that gives one byte for each call of `fill_buf`.
struct ByteByByte {
    bytes: Vec<u8>,
    read: usize,
}

impl Read for ByteByByte {
    fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
        let rest = self.fill_buf()?;
        let count = rest.len().min(into.len());
        into[..count].copy_from_slice(&rest[..count]);
        self.consume(count);
        Ok(count)
    }
}

impl BufRead for ByteByByte {
    fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
        let end = (self.read + 1).min(self.bytes.len());
        Ok(&self.bytes[self.read..end])
    }

    fn consume(&mut self, count: usize) {
        self.read = (self.read + count).min(self.bytes.len());
    }
}

/// The server and the input of case 14 of the test cases: every kind of message in one input,
/// the last without a line feed.
async fn conversation() -> (Served, Vec<u8>) {
    let (refused_status, refused) = err(ErrorCode::BadRequest, "the request was refused");
    let canned = Canned::default()
        .answer(
            "daemon_status",
            200,
            "{\"version\":\"9.9.9-other\",\"note\":\"a\\nb\\r\\u001b[31m \u{e9} \u{2028}\"}",
        )
        .answer("run_start", refused_status, refused)
        .answer("run_show", 200, "not json\nat all");
    let served = start(Rc::new(canned)).await;

    let meta = json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": {},
    });
    let request = |id: u64, method: &str, params: Value| json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
    let mut input = b"\nhello\n[]\n".to_vec();
    input.extend(lines_of(&[
        ping(1),
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
        request(2, "server/discover", json!({ "_meta": meta })),
        request(
            3,
            "initialize",
            json!({
                "protocolVersion": "2025-11-25",
                "capabilities": {},
                "clientInfo": { "name": "host", "version": "1" },
            }),
        ),
        json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/list" }),
        request(5, "tools/list", json!({ "_meta": meta })),
        request(6, "tools/call", json!({ "name": "daemon_status" })),
        request(
            7,
            "tools/call",
            json!({ "name": "run_start", "arguments": {} }),
        ),
        request(8, "tools/call", json!({ "name": "nope" })),
        request(
            9,
            "subscriptions/listen",
            json!({ "notifications": { "toolsListChanged": true }, "_meta": meta }),
        ),
        request(
            10,
            "tools/call",
            json!({ "name": "run_show", "arguments": {} }),
        ),
        request(11, "resources/list", json!({ "_meta": meta })),
        json!({ "jsonrpc": "2.0", "id": 99, "result": {} }),
    ]));
    input.extend_from_slice(ping(12).to_string().as_bytes());
    (served, input)
}

/// U1 (FR1): the conversation of case 14 through a reader that gives one byte for each call
/// of `fill_buf` has the same writes as with all bytes at once.
#[tokio::test(flavor = "local")]
async fn u1_one_byte_for_each_read_gives_the_same_writes() {
    let (served, input) = conversation().await;
    let client = served.client();

    let (result, at_once) = bridge(&client, &mut Cursor::new(input.clone())).await;
    result.unwrap();
    let mut slow = ByteByByte {
        bytes: input,
        read: 0,
    };
    let (result, byte_by_byte) = bridge(&client, &mut slow).await;
    result.unwrap();

    assert_eq!(byte_by_byte, at_once);
    let written = messages(&at_once);
    let ids: Vec<Option<&Value>> = written.iter().map(|message| message.get("id")).collect();
    let expected: Vec<Option<Value>> = [
        None,
        None,
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(5),
        Some(6),
        Some(7),
        Some(8),
        None,
        Some(10),
        Some(11),
        Some(12),
    ]
    .into_iter()
    .map(|id: Option<u64>| id.map(Value::from))
    .collect();
    assert_eq!(
        ids,
        expected.iter().map(Option::as_ref).collect::<Vec<_>>(),
        "{written:?}"
    );
    assert_eq!(
        written[10]["method"],
        "notifications/subscriptions/acknowledged"
    );
    served.stop().await;
}

/// A reader whose `fill_buf` fails once with `ErrorKind::Interrupted` before every line, and
/// once more before the end of the input.
struct Interrupted {
    bytes: Vec<u8>,
    read: usize,
    /// Whether the read at the place `read` was already interrupted.
    interrupted: bool,
    interruptions: usize,
}

impl Read for Interrupted {
    fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
        let rest = self.fill_buf()?;
        let count = rest.len().min(into.len());
        into[..count].copy_from_slice(&rest[..count]);
        self.consume(count);
        Ok(count)
    }
}

impl BufRead for Interrupted {
    fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
        let at_a_start = self.read == 0 || self.bytes[self.read - 1] == b'\n';
        if at_a_start && !self.interrupted {
            self.interrupted = true;
            self.interruptions += 1;
            return Err(std::io::Error::from(ErrorKind::Interrupted));
        }
        Ok(&self.bytes[self.read..])
    }

    fn consume(&mut self, count: usize) {
        if count > 0 {
            self.interrupted = false;
        }
        self.read = (self.read + count).min(self.bytes.len());
    }
}

/// U2 (FR6): a read that was interrupted is made again, so every line is answered.
#[tokio::test(flavor = "local")]
async fn u2_an_interrupted_read_is_made_again() {
    let (_temp, client) = nobody();
    let mut input = Interrupted {
        bytes: lines_of(&[ping(1), ping(2), ping(3)]),
        read: 0,
        interrupted: false,
        interruptions: 0,
    };

    let (result, entries) = bridge(&client, &mut input).await;

    result.unwrap();
    assert_eq!(messages(&entries), [pong(1), pong(2), pong(3)]);
    // Once before each of the three lines and once before the end of the input.
    assert_eq!(input.interruptions, 4);
}

/// A reader that makes a line of `long` bytes on the fly, in pieces of 64 KiB, and then gives
/// `tail`. It holds no line.
struct Endless {
    piece: Vec<u8>,
    long: usize,
    tail: Vec<u8>,
    tail_read: usize,
}

impl Read for Endless {
    fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
        let rest = self.fill_buf()?;
        let count = rest.len().min(into.len());
        into[..count].copy_from_slice(&rest[..count]);
        self.consume(count);
        Ok(count)
    }
}

impl BufRead for Endless {
    fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
        if self.long > 0 {
            let count = self.long.min(self.piece.len());
            Ok(&self.piece[..count])
        } else {
            Ok(&self.tail[self.tail_read..])
        }
    }

    fn consume(&mut self, count: usize) {
        if self.long > 0 {
            self.long -= count.min(self.long);
        } else {
            self.tail_read = (self.tail_read + count).min(self.tail.len());
        }
    }
}

/// U3 (FR3): a line of 64 MiB is answered with the error of a long message, and the message
/// behind its line feed is answered as any other.
#[tokio::test(flavor = "local")]
async fn u3_a_line_of_64_mib_is_refused_and_the_next_message_is_answered() {
    let (_temp, client) = nobody();
    let mut tail = b"\n".to_vec();
    tail.extend(lines_of(&[ping(1)]));
    let mut input = Endless {
        piece: vec![b'a'; 65_536],
        long: 64 * 1_048_576,
        tail,
        tail_read: 0,
    };

    let (result, entries) = bridge(&client, &mut input).await;

    result.unwrap();
    assert_eq!(messages(&entries), [too_long(), pong(1)]);
    assert_eq!(input.long, 0);
}

/// U3 (FR3), the reader of lines alone: of a message over the bound nothing is kept, and a
/// message of exactly the bound is kept whole.
#[test]
fn u3_the_reader_of_lines_keeps_nothing_of_a_message_over_the_bound() {
    let mut input = Endless {
        piece: vec![b'a'; 65_536],
        long: MAX_MESSAGE_BYTES + 1,
        tail: b"\nb".to_vec(),
        tail_read: 0,
    };
    let read = lines::next(&mut input).unwrap().unwrap();
    assert_eq!((read.line, read.ended), (Line::TooLong, false));
    let read = lines::next(&mut input).unwrap().unwrap();
    assert_eq!(
        (read.line, read.ended),
        (Line::Message(b"b".to_vec()), true)
    );

    let mut input = Endless {
        piece: vec![b'a'; 65_536],
        long: MAX_MESSAGE_BYTES,
        tail: b"\n".to_vec(),
        tail_read: 0,
    };
    let read = lines::next(&mut input).unwrap().unwrap();
    let Line::Message(bytes) = read.line else {
        panic!("a message of exactly the bound is a message");
    };
    assert_eq!(bytes.len(), MAX_MESSAGE_BYTES);
    assert!(bytes.capacity() <= MAX_MESSAGE_BYTES);
    assert!(!read.ended);
    assert!(lines::next(&mut input).unwrap().is_none());
}

/// A writer that takes one byte for each call of `write`.
#[derive(Default)]
struct OneByte {
    bytes: Vec<u8>,
    flushes: usize,
}

impl Write for OneByte {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        match bytes.first() {
            Some(byte) => {
                self.bytes.push(*byte);
                Ok(1)
            }
            None => Ok(0),
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.flushes += 1;
        Ok(())
    }
}

/// A writer that takes `room` bytes and then fails.
struct Failing {
    bytes: Vec<u8>,
    room: usize,
    flushes: usize,
}

impl Write for Failing {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if self.room == 0 {
            return Err(std::io::Error::other("the host is gone"));
        }
        let count = bytes.len().min(self.room);
        self.bytes.extend_from_slice(&bytes[..count]);
        self.room -= count;
        Ok(count)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.flushes += 1;
        Ok(())
    }
}

/// U4 (B4, FR7): through a writer that takes one byte for each call every message arrives
/// whole and in order; a writer that fails inside the second message ends the bridge with
/// `McpError::Output` at once, and the first message is whole.
#[tokio::test(flavor = "local")]
async fn u4_a_writer_of_one_byte_and_a_writer_that_fails_inside_a_message() {
    let (_temp, client) = nobody();
    let input = lines_of(&[ping(1), ping(2), ping(3)]);
    let expected = lines_of(&[pong(1), pong(2), pong(3)]);

    let mut out = OneByte::default();
    bounded(
        "the bridge",
        mcp(
            McpArgs {},
            &client,
            &mut Cursor::new(input.clone()),
            &mut out,
        ),
    )
    .await
    .unwrap();
    let text = String::from_utf8(out.bytes).unwrap();
    let written: Vec<Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(written, [pong(1), pong(2), pong(3)]);
    assert_eq!(text.len(), expected.len());
    assert_eq!(out.flushes, 3);

    let first = lines_of(&[pong(1)]).len();
    let mut out = Failing {
        bytes: Vec::new(),
        room: first + 5,
        flushes: 0,
    };
    let mut reader = Cursor::new(input);
    let error = bounded(
        "the bridge",
        mcp(McpArgs {}, &client, &mut reader, &mut out),
    )
    .await
    .unwrap_err();
    assert!(matches!(error, McpError::Output(_)), "{error:?}");
    assert_eq!(
        super::chain(&error),
        "cannot write the output: the host is gone"
    );
    let first_line: Value = serde_json::from_slice(&out.bytes[..first - 1]).unwrap();
    assert_eq!(first_line, pong(1));
    assert_eq!(out.bytes[first - 1], b'\n');
    assert_eq!(out.bytes.len(), first + 5);
    // The failed message was not flushed, and the third message was not read.
    assert_eq!(out.flushes, 1);
    assert_eq!(
        usize::try_from(reader.position()).unwrap(),
        lines_of(&[ping(1), ping(2)]).len()
    );
}

/// B4, beside U4: one write and one flush for each message, and no other call of the writer:
/// none in front of the first message, none for a message that is skipped and none when the
/// input has ended.
#[tokio::test(flavor = "local")]
async fn b4_the_writer_gets_one_write_and_one_flush_for_each_message_and_nothing_else() {
    let (_temp, client) = nobody();

    let (result, entries) = bridge(&client, &mut Cursor::new(Vec::new())).await;
    result.unwrap();
    assert_eq!(entries, []);

    let (result, entries) = bridge(&client, &mut Cursor::new(b"\n \t\r\n  ".to_vec())).await;
    result.unwrap();
    assert_eq!(entries, []);

    let mut input = b"\n".to_vec();
    input.extend(lines_of(&[ping(1)]));
    input.extend_from_slice(b"\r\n");
    input.extend(lines_of(&[ping(2)]));
    let (result, entries) = bridge(&client, &mut Cursor::new(input)).await;
    result.unwrap();
    assert_eq!(entries.len(), 4);
    assert_eq!(messages(&entries), [pong(1), pong(2)]);
}

/// U5 (TL3, TR1): the table of commands as the bridge needs it.
#[test]
fn u5_the_table_of_commands_is_a_list_of_tools() {
    let mut names: Vec<&str> = COMMANDS.iter().map(|info| info.name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), COMMANDS.len());

    for info in COMMANDS {
        let name = info.name;
        assert!((1..=128).contains(&name.len()), "{name}");
        assert!(
            name.chars()
                .all(|character| character.is_ascii_alphanumeric()
                    || matches!(character, '_' | '-' | '.')),
            "{name}"
        );
        let request = serde_json::to_value((info.request_schema)()).unwrap();
        assert_eq!(request["type"], "object", "{name}");
        assert!(
            request["description"]
                .as_str()
                .is_some_and(|text| !text.is_empty()),
            "{name}"
        );
        let response = serde_json::to_value((info.response_schema)()).unwrap();
        assert_eq!(response["type"], "object", "{name}");
    }
}

/// U6 (DV2; 152, V3): the note is the tail of the sentence of the CLI for a daemon of another
/// version.
#[test]
fn u6_the_note_is_the_tail_of_the_sentence_of_the_cli() {
    for daemon in ["9.9.9-other", "", "9\u{1b}[0m\n9"] {
        let error = CliError::OtherVersion {
            daemon: daemon.to_owned(),
            client: VERSION,
            error: Box::new(ClientError::Response(ResponseError::Api(ApiError::new(
                ErrorCode::BadRequest,
                "the request was refused",
            )))),
        };
        let text = error.to_string();
        assert!(text.ends_with(&format!(": {}", note(daemon))), "{text}");
        assert_eq!(
            note(daemon),
            format!(
                "the daemon has the version {daemon} and this pero has the version {VERSION}, so the daemon has to be restarted"
            )
        );
    }
}

/// U7 (TC5; 013): the sentence for arguments that are too large is the one of the daemon.
#[test]
fn u7_the_sentence_of_a_large_request_is_the_one_of_decode_request() {
    let body = vec![b' '; MAX_REQUEST_BYTES + 1];
    let error = decode_request::<DaemonStatusRequest>(&body).unwrap_err();
    assert_eq!(error.code, ErrorCode::TooLarge);
    assert_eq!(large("daemon_status", MAX_REQUEST_BYTES + 1), error.message);
    assert_eq!(
        large("daemon_status", 1_048_577),
        "the request of daemon_status has 1048577 bytes, more than the 1048576 that a request may have"
    );
}

/// U8 (5.2): the first `SHOWN_CHARS` characters of a name, counted in characters.
#[test]
fn u8_a_text_is_shown_by_its_first_128_characters() {
    assert_eq!(SHOWN_CHARS, 128);
    for character in ["x", "\u{e9}", "\u{1f600}"] {
        assert_eq!(character.chars().count(), 1);
        for count in [0, 1, 127, 128] {
            let text = character.repeat(count);
            assert_eq!(shown(&text), text);
        }
        let limit = character.repeat(128);
        assert_eq!(shown(&character.repeat(129)), limit);
        assert_eq!(shown(&character.repeat(400)), limit);
    }
    // Characters of one, two and four bytes in one text: the cut is between two characters.
    let mixed = "a\u{e9}\u{1f600}".repeat(43);
    assert_eq!(mixed.chars().count(), 129);
    assert_eq!(shown(&mixed).chars().count(), 128);
    assert!(mixed.starts_with(shown(&mixed)));
}

/// U9 (B7): the one place that turns an answer that cannot be written as JSON into
/// `Internal error`, given a failure.
#[test]
fn u9_an_answer_that_cannot_be_written_is_the_internal_error() {
    let failure = || serde_json::from_str::<Value>("").unwrap_err();
    let internal = |id: Option<Value>| {
        let mut message = json!({
            "jsonrpc": "2.0",
            "error": { "code": -32603, "message": "Internal error" },
        });
        if let Some(id) = id {
            message["id"] = id;
        }
        message
    };

    for id in [Some(json!(7)), Some(json!("a")), None] {
        let answer = Answer {
            id: id.clone(),
            message: json!({ "jsonrpc": "2.0", "id": 7, "result": { "large": true } }),
        };

        // Without a failure the message is written as it is.
        let bytes = encode(&answer, serde_json::to_vec);
        assert_eq!(
            serde_json::from_slice::<Value>(&bytes).unwrap(),
            answer.message
        );

        // The message fails: the request is answered with the error and its id.
        let calls = Cell::new(0);
        let bytes = encode(&answer, |value| {
            calls.set(calls.get() + 1);
            if calls.get() == 1 {
                Err(failure())
            } else {
                serde_json::to_vec(value)
            }
        });
        assert_eq!(calls.get(), 2);
        assert_eq!(
            serde_json::from_slice::<Value>(&bytes).unwrap(),
            internal(id)
        );

        // The error fails too: the line that is written is the error without an id.
        let bytes = encode(&answer, |_| Err(failure()));
        assert_eq!(
            serde_json::from_slice::<Value>(&bytes).unwrap(),
            internal(None)
        );
        assert!(!bytes.contains(&b'\n'));
    }
}

/// U10 (FR3 in front of FR2; design review 1, F9 and its ruling, section C): a line over the
/// bound that holds nothing but spaces is answered, and not skipped.
#[tokio::test(flavor = "local")]
async fn u10_a_line_of_spaces_over_the_bound_is_answered_and_not_skipped() {
    let (_temp, client) = nobody();
    let mut input = vec![b' '; MAX_MESSAGE_BYTES + 1];
    input.push(b'\n');
    input.extend(lines_of(&[ping(1)]));

    let (result, entries) = bridge(&client, &mut Cursor::new(input)).await;

    result.unwrap();
    assert_eq!(messages(&entries), [too_long(), pong(1)]);

    // A line of exactly the bound that holds nothing but spaces is skipped.
    let mut input = vec![b' '; MAX_MESSAGE_BYTES];
    input.push(b'\n');
    input.extend(lines_of(&[ping(2)]));
    let (result, entries) = bridge(&client, &mut Cursor::new(input)).await;
    result.unwrap();
    assert_eq!(messages(&entries), [pong(2)]);
}
