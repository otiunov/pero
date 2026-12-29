//! Cases 20 to 32 and 37: the protocol on the socket of the daemon (specification, Q1 to Q7,
//! M1 to M5, R1, R2, N1, C1, C2, C5, K1, K2).
//!
//! Start of every case: `sb` with `hello`, and `daemon`.

use std::path::Path;
use std::process::Command;

use pero_acceptance::http_request;
use pero_contracts::api::{
    COMMANDS, ErrorCode, WorkflowSchemaRequest, WorkflowSchemaResponse, decode_request,
    encode_error,
};
use pero_contracts::workflow::workflow_schema;

use crate::support::{
    REQ, Raw, assert_empty_or_refusal, assert_is, assert_schema, assert_serves, data, err, head,
    not_an_object, one_answer, post, route_err, started, text_of,
};

#[test]
fn case_20_every_command_reads_its_own_request_before_anything_else() {
    let (sb, _daemon) = started();
    let before = data(&sb);

    for info in COMMANDS {
        let a = post(&sb, info.name, b"[]");

        // The message carries the name of the request type that read the body.
        assert_is(&a, &err(ErrorCode::BadRequest, &not_an_object(info.name)));
        assert_eq!(a.status, 400, "{}", info.name);
    }

    assert_eq!(data(&sb), before);
}

#[test]
fn case_21_workflow_schema_answers_with_the_schema_of_the_contracts() {
    let (sb, _daemon) = started();
    let before = data(&sb);
    let expected = serde_json::to_vec(&WorkflowSchemaResponse {
        schema: workflow_schema(),
    })
    .unwrap();
    let bodies: [&[u8]; 3] = [b"", b"{}", b" {} "];

    for body in bodies {
        let a = post(&sb, "workflow_schema", body);

        assert_schema(&a);
        assert_eq!(a.header("content-type"), Some("application/json"));
        assert_eq!(a.body, expected);
    }

    assert_eq!(data(&sb), before);
}

#[test]
fn case_22_a_body_that_is_no_request_of_workflow_schema_is_answered_with_the_error_of_the_contracts()
 {
    let (sb, _daemon) = started();
    let body = br#"{"space":"demo"}"#;

    let a = post(&sb, "workflow_schema", body);

    let error = decode_request::<WorkflowSchemaRequest>(body).unwrap_err();
    assert_is(&a, &encode_error(&error));
    assert_eq!(a.status, 400);
}

#[test]
fn case_23_every_answer_has_the_headers_of_one_json_answer_on_a_connection_that_closes() {
    let (sb, _daemon) = started();

    let answers = [
        post(&sb, "workflow_schema", b""),
        post(&sb, "nope", b"{}"),
        http_request(sb.socket(), "GET", "/v1/workflow_schema", &[], b""),
        post(&sb, "workflow_schema", b"[]"),
    ];

    let statuses: Vec<u16> = answers.iter().map(|answer| answer.status).collect();
    assert_eq!(statuses, [200, 404, 405, 400]);
    for (index, a) in answers.iter().enumerate() {
        assert_eq!(
            a.header("content-type"),
            Some("application/json"),
            "{index}"
        );
        let length = a.body.len().to_string();
        assert_eq!(a.header("content-length"), Some(length.as_str()), "{index}");
        assert_eq!(a.header("connection"), Some("close"), "{index}");
        assert_eq!(a.header("date"), None, "{index}");
        let allow = if index == 2 { Some("POST") } else { None };
        assert_eq!(a.header("allow"), allow, "{index}");
    }
}

#[test]
fn case_24_a_connection_carries_one_request_and_a_second_one_is_not_answered() {
    let (sb, _daemon) = started();
    let mut two = head("/v1/a", "Content-Length: 0\r\n");
    two.extend_from_slice(&head("/v1/b", "Content-Length: 0\r\n"));
    let mut raw = Raw::connect(sb.socket());

    raw.send(&two);

    // One answer, to the first request, and nothing after it.
    let a = one_answer(&raw.rest());
    assert_is(&a, &route_err("POST", "/v1/a"));
    assert_eq!(a.status, 404);
    assert_serves(&sb);
}

#[test]
fn case_25_the_method_is_taken_byte_for_byte_and_the_path_is_looked_at_first() {
    let (sb, _daemon) = started();

    for method in ["post", "FROB", "DELETE", "PATCH"] {
        let a = http_request(sb.socket(), method, "/v1/workflow_schema", &[], b"");
        let b = http_request(sb.socket(), method, "/v1/nope", &[], b"");

        assert_is(&a, &route_err(method, "/v1/workflow_schema"));
        assert_eq!(a.status, 405, "{method}");
        assert_eq!(a.header("allow"), Some("POST"), "{method}");
        assert_is(&b, &route_err(method, "/v1/nope"));
        assert_eq!(b.status, 404, "{method}");
    }
}

#[test]
fn case_26_the_target_is_what_the_request_line_holds_up_to_a_fragment() {
    let (sb, _daemon) = started();
    let post_to = |target: &str| http_request(sb.socket(), "POST", target, &[], b"");

    // (a) The fragment did not reach the server.
    assert_schema(&post_to("/v1/workflow_schema#x"));

    // (b) and (c): the target without its fragment is no command.
    let b = post_to("/v1/nope#x");
    assert_is(&b, &route_err("POST", "/v1/nope"));
    assert_eq!(b.status, 404);
    let c = post_to("/v1/workflow_schema?x=1#y");
    assert_is(&c, &route_err("POST", "/v1/workflow_schema?x=1"));
    assert_eq!(c.status, 404);

    // (d) and (e): an absolute target and an encoded one are passed on as they were sent.
    for target in ["http://pero/v1/workflow_schema", "/v1/workflow%5Fschema"] {
        let a = post_to(target);
        assert_is(&a, &route_err("POST", target));
        assert_eq!(a.status, 404, "{target}");
    }

    // (f) The target `*`.
    let f = http_request(sb.socket(), "OPTIONS", "*", &[], b"");
    assert_is(&f, &route_err("OPTIONS", "*"));
    assert_eq!(f.status, 404);
}

#[test]
fn case_27_a_chunked_body_is_read_from_its_chunks() {
    let (sb, _daemon) = started();
    let chunked = |chunk: &[u8]| {
        let mut bytes = head("/v1/workflow_schema", "Transfer-Encoding: chunked\r\n");
        bytes.extend_from_slice(chunk);
        bytes.extend_from_slice(b"0\r\n\r\n");
        bytes
    };

    // (a) The body `{}`.
    let mut raw = Raw::connect(sb.socket());
    raw.send(&chunked(b"2\r\n{}\r\n"));
    assert_schema(&one_answer(&raw.rest()));

    // (b) The body `[]`.
    let mut raw = Raw::connect(sb.socket());
    raw.send(&chunked(b"2\r\n[]\r\n"));
    let b = one_answer(&raw.rest());
    assert_is(
        &b,
        &err(ErrorCode::BadRequest, &not_an_object("workflow_schema")),
    );
}

#[test]
fn case_28_a_body_that_is_cut_or_broken_is_no_request_and_gets_no_answer() {
    let (sb, _daemon) = started();
    let before = data(&sb);

    // (a) A body that ends before the length that its head gives.
    let mut raw = Raw::connect(sb.socket());
    let mut cut = head("/v1/run_start", "Content-Length: 40\r\n");
    cut.extend_from_slice(REQ);
    raw.send(&cut);
    raw.close_sending();
    assert_eq!(raw.rest(), b"");

    // (b) A chunk that is no chunk.
    let mut raw = Raw::connect(sb.socket());
    let mut broken = head("/v1/run_start", "Transfer-Encoding: chunked\r\n");
    broken.extend_from_slice(b"zz\r\n");
    broken.extend_from_slice(REQ);
    raw.send(&broken);
    assert_eq!(raw.rest(), b"");

    // No run was started.
    assert_eq!(data(&sb), before);
    assert_serves(&sb);
}

#[test]
fn case_29_a_client_that_closes_its_sending_side_after_a_whole_request_gets_the_answer() {
    let (sb, _daemon) = started();
    let mut whole = head("/v1/workflow_schema", "Content-Length: 2\r\n");
    whole.extend_from_slice(b"{}");
    let mut raw = Raw::connect(sb.socket());

    raw.send(&whole);
    raw.close_sending();

    assert_schema(&one_answer(&raw.rest()));
}

#[test]
fn case_30_bytes_that_are_no_http_request_reach_no_command_and_leave_the_daemon_serving() {
    let (sb, _daemon) = started();
    let before = data(&sb);
    let with_req = |head: Vec<u8>| {
        let mut bytes = head;
        bytes.extend_from_slice(REQ);
        bytes
    };
    let sent: [(&str, Vec<u8>); 5] = [
        ("a", b"this is not http\r\n\r\n".to_vec()),
        (
            "b",
            with_req(
                b"POST v1/run_start HTTP/1.1\r\nHost: pero\r\nContent-Length: 35\r\n\r\n".to_vec(),
            ),
        ),
        ("c", head("/v1/run_start", "Content-Length: abc\r\n")),
        (
            "d",
            with_req(head(
                "/v1/run_start",
                "Content-Length: 35\r\nContent-Length: 36\r\n",
            )),
        ),
        ("e", b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n".to_vec()),
    ];

    for (part, bytes) in sent {
        let mut raw = Raw::connect(sb.socket());
        raw.send(&bytes);
        let answer = raw.rest();

        // No answer, or the answer that `hyper` gives by itself; never one of a command.
        assert_empty_or_refusal(&answer);
        assert_eq!(data(&sb), before, "{part}");
    }

    assert_serves(&sb);
}

/// A request head for `target` of exactly `len` bytes, the empty line included: the request
/// line, `Host`, a `Content-Length` of `body_len` and one header `X-Pad` that fills it up.
fn padded_head(target: &str, body_len: usize, len: usize) -> Vec<u8> {
    let fixed = format!("Content-Length: {body_len}\r\nX-Pad: \r\n");
    let pad = len - head(target, &fixed).len();
    let bytes = head(
        target,
        &format!(
            "Content-Length: {body_len}\r\nX-Pad: {}\r\n",
            "p".repeat(pad)
        ),
    );
    assert_eq!(bytes.len(), len);
    bytes
}

/// A request head for `target` with `count` headers in all: `Host`, a `Content-Length` of
/// `body_len` and short headers with a name of their own each.
fn head_with_headers(target: &str, body_len: usize, count: usize) -> Vec<u8> {
    let mut extra = format!("Content-Length: {body_len}\r\n");
    for number in 0..count - 2 {
        extra.push_str(&format!("X-H{number}: v\r\n"));
    }
    let bytes = head(target, &extra);
    let lines = bytes.windows(2).filter(|pair| pair == b"\r\n").count();
    // The request line, the headers and the empty line.
    assert_eq!(lines, count + 2);
    assert!(bytes.len() <= 8_000);
    bytes
}

#[test]
fn case_31_a_head_within_the_limits_is_served_and_one_beyond_them_reaches_no_command() {
    let (sb, _daemon) = started();
    let before = data(&sb);
    let exchange = |head: Vec<u8>, body: &[u8]| {
        let mut bytes = head;
        bytes.extend_from_slice(body);
        let mut raw = Raw::connect(sb.socket());
        raw.send(&bytes);
        raw.rest()
    };

    // (a) A head of exactly 8 000 bytes, and (b) one with 50 headers: always accepted.
    let a = exchange(padded_head("/v1/workflow_schema", 2, 8_000), b"{}");
    assert_schema(&one_answer(&a));
    let b = exchange(head_with_headers("/v1/workflow_schema", 2, 50), b"{}");
    assert_schema(&one_answer(&b));

    // (c) and (d): a head of more than `MAX_HEAD_BYTES` bytes; (e) more than 100 headers.
    let beyond = [
        ("c", padded_head("/v1/run_start", REQ.len(), 20_000)),
        ("d", padded_head("/v1/run_start", REQ.len(), 100_000)),
        ("e", head_with_headers("/v1/run_start", REQ.len(), 150)),
    ];
    for (part, head) in beyond {
        let answer = exchange(head, REQ);

        assert_empty_or_refusal(&answer);
        assert_eq!(data(&sb), before, "{part}");
    }

    assert_serves(&sb);
}

#[test]
fn case_32_expect_100_continue_gets_the_interim_answer_before_the_body_is_sent() {
    let (sb, _daemon) = started();
    let mut raw = Raw::connect(sb.socket());

    raw.send(&head(
        "/v1/workflow_schema",
        "Expect: 100-continue\r\nContent-Length: 2\r\n",
    ));
    let interim = raw.read_exactly(25);
    raw.send(b"{}");
    let answer = raw.rest();

    assert_eq!(interim, b"HTTP/1.1 100 Continue\r\n\r\n");
    assert_schema(&one_answer(&answer));
}

#[test]
fn case_37_the_api_can_be_called_with_curl() {
    let (sb, _daemon) = started();
    let curl = Path::new("/usr/bin/curl");
    assert!(
        curl.is_file(),
        "this test needs /usr/bin/curl, which Linux and macOS both have"
    );
    // `--disable` comes first, and the environment is cleared, so no `~/.curlrc` and no
    // variable of the person who runs the tests changes the request. The connection goes to
    // the socket of the sandbox, and the `--max-time` is a watchdog only.
    let mut command = Command::new(curl);
    command
        .args(["--disable", "--silent", "--show-error", "--max-time", "60"])
        .args(["--unix-socket", text_of(sb.socket())])
        .args(["--data", "{}", "http://pero/v1/workflow_schema"])
        .env_clear();

    let out = sb.run(command);

    // `curl` sends a `Content-Type` that is not JSON, which the server does not look at.
    assert_eq!(out.code, Some(0), "{out:?}");
    let response = serde_json::from_str::<WorkflowSchemaResponse>(&out.stdout).unwrap();
    assert_eq!(response.schema, workflow_schema());
}
