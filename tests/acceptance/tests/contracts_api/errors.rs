//! Cases 15 to 19: the error codes, the error and its body (specification, E1 to E5).

use std::error::Error;

use pero_contracts::api::{ApiError, ErrorBody, ErrorCode};
use serde_json::{Value, json};

use crate::support::{
    EX11, EX11_MESSAGE, ex11_error, read, rejected, set, status_of, value, without, written,
};

/// The eleven codes with their texts and statuses, in the order of the table of section 5.3.
pub const CODES: [(ErrorCode, &str, u16); 11] = [
    (ErrorCode::BadRequest, "bad_request", 400),
    (ErrorCode::Unauthenticated, "unauthenticated", 401),
    (ErrorCode::Forbidden, "forbidden", 403),
    (ErrorCode::NotFound, "not_found", 404),
    (ErrorCode::UnknownCommand, "unknown_command", 404),
    (ErrorCode::MethodNotAllowed, "method_not_allowed", 405),
    (ErrorCode::Conflict, "conflict", 409),
    (ErrorCode::TooLarge, "too_large", 413),
    (ErrorCode::Invalid, "invalid", 422),
    (ErrorCode::Internal, "internal", 500),
    (ErrorCode::Unavailable, "unavailable", 503),
];

#[test]
fn case_15_the_eleven_codes_have_their_texts_and_their_statuses() {
    let all: [ErrorCode; 11] = ErrorCode::ALL;
    let expected: Vec<ErrorCode> = CODES.iter().map(|(code, _, _)| *code).collect();
    assert_eq!(all.to_vec(), expected);

    for (code, text, status) in CODES {
        assert_eq!(code.as_str(), text);
        assert_eq!(code.to_string(), text);
        assert_eq!(written(&code), format!("\"{text}\""));
        assert_eq!(code.status(), status, "{text}");
        assert_eq!(status_of(code), status, "{text}");
    }
}

#[test]
fn case_16_reading_a_code_accepts_exactly_the_eleven_texts() {
    for (code, text, _) in CODES {
        assert_eq!(read::<ErrorCode>(&format!("\"{text}\"")), code);
    }

    let others = [
        r#""NotFound""#,
        r#""NOT_FOUND""#,
        r#""not-found""#,
        r#""notfound""#,
        r#""""#,
        "404",
        "true",
        "null",
        r#"["not_found"]"#,
    ];
    for text in others {
        rejected::<ErrorCode>(text);
    }
}

#[test]
fn case_17_a_new_error_keeps_at_most_512_characters_of_its_message() {
    for count in [0, 1, 512] {
        let message = "é".repeat(count);
        let error = ApiError::new(ErrorCode::Conflict, message.clone());
        assert_eq!(error.code, ErrorCode::Conflict);
        assert_eq!(error.status(), 409);
        assert_eq!(error.message, message, "{count} characters");
    }

    for count in [513, 600] {
        let error = ApiError::new(ErrorCode::Conflict, "é".repeat(count));
        assert_eq!(error.code, ErrorCode::Conflict);
        assert_eq!(error.status(), 409);
        assert_eq!(error.message, "é".repeat(512), "{count} characters");
        // Characters are counted, not bytes.
        assert_eq!(error.message.len(), 1024);
    }

    let error = ApiError::new(ErrorCode::Conflict, "the run x is finished");
    assert_eq!(error.code, ErrorCode::Conflict);
    assert_eq!(error.status(), 409);
    assert_eq!(error.message, "the run x is finished");
    assert_eq!(error.to_string(), "the run x is finished");
    assert!(error.source().is_none());
}

#[test]
fn case_18_an_error_body_is_written_and_read_strictly() {
    let body = ErrorBody {
        error: ApiError::new(ErrorCode::NotFound, EX11_MESSAGE),
    };
    assert_eq!(body.error, ex11_error());

    assert_eq!(written(&body), EX11);
    assert_eq!(read::<ErrorBody>(EX11), body);

    let error_text = r#"{"code":"not_found","message":"the workflow portal-export does not exist in the space team"}"#;
    assert_eq!(written(&body.error), error_text);
    assert_eq!(read::<ApiError>(error_text), body.error);

    // The changes inside `error`: the body is rejected, and so is the error read alone.
    let inside = [
        set(EX11, "error.details", json!([])),
        without(EX11, "error.code"),
        without(EX11, "error.message"),
        set(EX11, "error.message", json!(5)),
        set(EX11, "error.code", json!("nope")),
    ];
    for changed in &inside {
        rejected::<ErrorBody>(changed);
        rejected::<ApiError>(&value(changed)["error"].to_string());
    }

    rejected::<ErrorBody>(&set(EX11, "x", json!(1)));
    rejected::<ErrorBody>(&set(EX11, "error", Value::Null));
    rejected::<ErrorBody>("[]");
    rejected::<ErrorBody>("null");
}

#[test]
fn case_19_the_error_types_are_plain_data() {
    let long = "a".repeat(600);

    let read_long: ApiError = read(&format!(r#"{{"code":"invalid","message":"{long}"}}"#));
    assert_eq!(read_long.code, ErrorCode::Invalid);
    assert_eq!(read_long.message, long);
    assert_eq!(read_long.message.chars().count(), 600);

    let read_empty: ApiError = read(r#"{"code":"invalid","message":""}"#);
    assert_eq!(read_empty.code, ErrorCode::Invalid);
    assert_eq!(read_empty.message, "");

    // Built from its fields, the struct is written as it is: only `ApiError::new` cuts.
    let built = ApiError {
        code: ErrorCode::Invalid,
        message: long.clone(),
    };
    assert_eq!(
        written(&built),
        format!(r#"{{"code":"invalid","message":"{long}"}}"#)
    );
    assert_eq!(built, read_long);
}
