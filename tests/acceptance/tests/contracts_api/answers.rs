//! Cases 31 to 37: writing and reading an answer (specification, N1 to N7).

use std::error::Error;
use std::fmt::Debug;

use pero_contracts::api::{
    ApiError, Command, ErrorBody, ErrorCode, ResponseError, RunListRequest, RunLogRequest,
    RunResponse, RunShowRequest, RunStartRequest, STATUS_OK, decode_response, encode_error,
    encode_response,
};
use serde_json::json;

use crate::errors::CODES;
use crate::support::{
    EX11, EX11_MESSAGE, Probe, ProbeAnswer, detail, ex8_empty, ex8_full, ex10, ex11_error, ex12,
    ex12_text, read, set, status_of, summary,
};

/// The body of an answer as text.
fn text_of(body: &[u8]) -> &str {
    match std::str::from_utf8(body) {
        Ok(text) => text,
        Err(error) => panic!("the body is not UTF-8: {error}"),
    }
}

/// The result is `ResponseError::Api`. Returns the error of the daemon.
fn api_error<T: Debug>(result: Result<T, ResponseError>) -> ApiError {
    match result {
        Err(ResponseError::Api(error)) => error,
        other => panic!("expected ResponseError::Api, got {other:?}"),
    }
}

/// The result is `ResponseError::Malformed` with this command and this status. Returns the
/// whole error.
fn malformed<T: Debug>(
    result: Result<T, ResponseError>,
    command: &str,
    status: u16,
) -> ResponseError {
    match result {
        Err(
            error @ ResponseError::Malformed {
                command: found_command,
                status: found_status,
                ..
            },
        ) => {
            assert_eq!(found_command, command);
            assert_eq!(found_status, status);
            error
        }
        other => panic!("expected ResponseError::Malformed, got {other:?}"),
    }
}

#[test]
fn case_31_an_error_is_written_with_the_status_of_its_code() {
    let (status, body) = encode_error(&ex11_error());
    assert_eq!(status, 404);
    assert_eq!(body, EX11.as_bytes());

    for (code, _, expected_status) in CODES {
        let error = ApiError::new(code, "m");
        let (status, body) = encode_error(&error);
        assert_eq!(status, expected_status, "{code:?}");
        assert_eq!(status, code.status(), "{code:?}");

        let read_back: ErrorBody = read(text_of(&body));
        assert_eq!(read_back.error, error);
        assert_eq!(
            body,
            serde_json::to_vec(&ErrorBody { error }).unwrap(),
            "{code:?}"
        );
    }
}

#[test]
fn case_32_an_answer_is_written_as_a_success_or_as_its_error() {
    let answer = RunResponse { run: summary() };
    let (status, body) = encode_response::<RunStartRequest>(&Ok(answer.clone()));
    assert_eq!(status, 200);
    assert_eq!(status, STATUS_OK);
    assert_eq!(body, serde_json::to_vec(&answer).unwrap());
    assert_eq!(text_of(&body), ex12_text());

    let error = ex11_error();
    assert_eq!(
        encode_response::<RunStartRequest>(&Err(error.clone())),
        encode_error(&error)
    );
}

#[test]
fn case_33_an_answer_that_cannot_be_written_is_an_internal_error() {
    let (status, body) = encode_response::<Probe>(&Ok(ProbeAnswer { fail: true }));
    assert_eq!(status, 500);
    let read_back: ErrorBody = read(text_of(&body));
    assert_eq!(read_back.error.code, ErrorCode::Internal);
    assert!(
        read_back
            .error
            .message
            .starts_with("the answer of probe could not be written"),
        "{}",
        read_back.error.message
    );

    let (status, body) = encode_response::<Probe>(&Ok(ProbeAnswer { fail: false }));
    assert_eq!(status, 200);
    assert_eq!(text_of(&body), r#"{"fail":false}"#);
}

#[test]
fn case_34_a_success_is_read_as_the_answer_of_the_command() {
    let text = ex12_text();

    match decode_response::<RunStartRequest>(200, text.as_bytes()) {
        Ok(answer) => assert_eq!(answer, RunResponse { run: summary() }),
        Err(error) => panic!("the answer was not read: {error:?}"),
    }

    let others: [Vec<u8>; 3] = [
        Vec::new(),
        set(&text, "x", json!(1)).into_bytes(),
        EX11.as_bytes().to_vec(),
    ];
    for body in &others {
        malformed(
            decode_response::<RunStartRequest>(200, body),
            "run_start",
            200,
        );
    }
}

#[test]
fn case_35_any_other_status_is_read_as_an_error_body() {
    let success = ex12_text();

    let error = api_error(decode_response::<RunStartRequest>(404, EX11.as_bytes()));
    assert_eq!(error, ex11_error());

    // The body decides: the status is not compared with the code.
    let error = api_error(decode_response::<RunStartRequest>(
        404,
        br#"{"error":{"code":"conflict","message":"m"}}"#,
    ));
    assert_eq!(error.code, ErrorCode::Conflict);
    assert_eq!(error.message, "m");

    let others: [(u16, &[u8]); 6] = [
        (409, success.as_bytes()),
        (409, b""),
        (500, br#"{"error":{"code":"nope","message":"m"}}"#),
        (
            409,
            br#"{"error":{"code":"conflict","message":"m","details":[]}}"#,
        ),
        (204, b""),
        (201, success.as_bytes()),
    ];
    for (status, body) in others {
        malformed(
            decode_response::<RunStartRequest>(status, body),
            "run_start",
            status,
        );
    }
}

/// What `encode_response` writes for an answer, `decode_response` reads as an equal answer.
fn an_answer_comes_back<C: Command>(answer: C::Response)
where
    C::Response: Debug + Clone + PartialEq,
{
    let (status, body) = encode_response::<C>(&Ok(answer.clone()));
    assert_eq!(status, 200, "{}", C::NAME);
    match decode_response::<C>(status, &body) {
        Ok(read_back) => assert_eq!(read_back, answer, "{}", C::NAME),
        Err(error) => panic!("the answer of {} was not read: {error:?}", C::NAME),
    }
}

/// What `encode_response` writes for an error of each code, `decode_response` reads as
/// `ResponseError::Api` with an equal error.
fn every_error_comes_back<C: Command>()
where
    C::Response: Debug,
{
    for code in ErrorCode::ALL {
        let error = ApiError::new(code, "m");
        let (status, body) = encode_response::<C>(&Err(error.clone()));
        assert_eq!(status, status_of(code), "{} {code:?}", C::NAME);
        let read_back = api_error(decode_response::<C>(status, &body));
        assert_eq!(read_back, error, "{} {code:?}", C::NAME);
    }
}

#[test]
fn case_36_what_is_written_reads_back() {
    an_answer_comes_back::<RunStartRequest>(RunResponse { run: summary() });
    an_answer_comes_back::<RunListRequest>(ex8_empty());
    an_answer_comes_back::<RunListRequest>(ex8_full());
    an_answer_comes_back::<RunShowRequest>(detail());
    an_answer_comes_back::<RunLogRequest>(ex10());

    every_error_comes_back::<RunStartRequest>();
    every_error_comes_back::<RunListRequest>();
    every_error_comes_back::<RunShowRequest>();
    every_error_comes_back::<RunLogRequest>();

    assert_eq!(ex12(), RunResponse { run: summary() });
}

#[test]
fn case_37_a_response_error_writes_its_message_and_names_its_source() {
    let api = ResponseError::Api(ex11_error());
    assert_eq!(api.to_string(), EX11_MESSAGE);
    let _ = api.source();

    let not_valid = malformed(
        decode_response::<RunStartRequest>(200, b"{}"),
        "run_start",
        200,
    );
    let text = not_valid.to_string();
    let start = "the answer of run_start with the status 200 is not valid: ";
    assert!(text.starts_with(start), "{text}");
    let Some(source) = not_valid.source() else {
        panic!("the error has no source: {not_valid:?}");
    };
    assert_eq!(&text[start.len()..], source.to_string());
    let ResponseError::Malformed {
        source: serde_error,
        ..
    } = &not_valid
    else {
        panic!("expected ResponseError::Malformed, got {not_valid:?}");
    };
    assert_eq!(source.to_string(), serde_error.to_string());

    let converted = ResponseError::from(ApiError::new(ErrorCode::Invalid, "x"));
    assert_eq!(converted.to_string(), "x");
    let _ = converted.source();
    let error = api_error::<()>(Err(converted));
    assert_eq!(error.code, ErrorCode::Invalid);
    assert_eq!(error.message, "x");
}
