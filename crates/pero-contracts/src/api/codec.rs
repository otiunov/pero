//! Reading a request, and writing and reading an answer, as functions on bytes in memory.

use super::command::{Command, MAX_REQUEST_BYTES, STATUS_OK};
use super::error::{ApiError, ErrorBody, ErrorCode, ResponseError};

/// The body that stands for a body of zero bytes.
const EMPTY_OBJECT: &[u8] = b"{}";

/// The body of the answer when even the body of an error could not be written. No value of
/// `ApiError` makes `serde_json` fail, so this is never sent; it keeps `encode_error` total.
const UNWRITTEN_ERROR: &[u8] =
    br#"{"error":{"code":"internal","message":"the answer could not be written"}}"#;

/// The error of a body that is not a request of the command `C`.
fn not_valid<C: Command>(reason: impl std::fmt::Display) -> ApiError {
    ApiError::new(
        ErrorCode::BadRequest,
        format!("the request of {} is not valid: {reason}", C::NAME),
    )
}

/// The request of the command `C` that the body of an HTTP request holds.
///
/// The checks come in this order, and the first failure is returned: the length of the body
/// (`too_large`); that the body is a JSON object, where a body of zero bytes is read as `{}`;
/// that the object reads as `C`; and `C::validate`. The last three give `bad_request`.
pub fn decode_request<C: Command>(body: &[u8]) -> Result<C, ApiError> {
    if body.len() > MAX_REQUEST_BYTES {
        return Err(ApiError::new(
            ErrorCode::TooLarge,
            format!(
                "the request of {} has {} bytes, more than the {MAX_REQUEST_BYTES} that a request may have",
                C::NAME,
                body.len()
            ),
        ));
    }
    let body = if body.is_empty() { EMPTY_OBJECT } else { body };
    let first = body
        .iter()
        .find(|byte| !matches!(byte, b' ' | b'\t' | b'\n' | b'\r'));
    if first != Some(&b'{') {
        return Err(not_valid::<C>("expected a JSON object"));
    }
    let request: C = serde_json::from_slice(body).map_err(not_valid::<C>)?;
    request.validate()?;
    Ok(request)
}

/// The status and the body of the answer to the command `C`.
///
/// When the answer cannot be written as JSON, the result is the status 500 and the body of
/// an error with the code `internal`.
pub fn encode_response<C: Command>(result: &Result<C::Response, ApiError>) -> (u16, Vec<u8>) {
    match result {
        Ok(response) => match serde_json::to_vec(response) {
            Ok(body) => (STATUS_OK, body),
            Err(error) => encode_error(&ApiError::new(
                ErrorCode::Internal,
                format!("the answer of {} could not be written: {error}", C::NAME),
            )),
        },
        Err(error) => encode_error(error),
    }
}

/// The status and the body of an answer that is not a success.
pub fn encode_error(error: &ApiError) -> (u16, Vec<u8>) {
    let body = ErrorBody {
        error: error.clone(),
    };
    match serde_json::to_vec(&body) {
        Ok(bytes) => (error.status(), bytes),
        Err(_) => (ErrorCode::Internal.status(), UNWRITTEN_ERROR.to_vec()),
    }
}

/// What a client makes of the status and the body of the answer to the command `C`.
///
/// With the status `STATUS_OK` the body is read as the answer of the command. With any other
/// status it is read as an `ErrorBody`, and the body decides: the status is not compared
/// with the code.
pub fn decode_response<C: Command>(status: u16, body: &[u8]) -> Result<C::Response, ResponseError> {
    let malformed = |source| ResponseError::Malformed {
        command: C::NAME,
        status,
        source,
    };
    if status == STATUS_OK {
        serde_json::from_slice::<C::Response>(body).map_err(malformed)
    } else {
        match serde_json::from_slice::<ErrorBody>(body) {
            Ok(body) => Err(ResponseError::Api(body.error)),
            Err(source) => Err(malformed(source)),
        }
    }
}
