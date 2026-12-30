//! The answers of the local server (specification, section 5.2 and H1 to H3). Every answer
//! is built here, by one function, so every answer has the same headers in the same order.

use bytes::Bytes;
use http_body_util::Full;
use hyper::header::{
    ALLOW, CACHE_CONTROL, CONTENT_LENGTH, CONTENT_SECURITY_POLICY, CONTENT_TYPE, HeaderValue,
    LOCATION, REFERRER_POLICY, X_CONTENT_TYPE_OPTIONS,
};
use hyper::{Response, StatusCode};
use pero_contracts::api::{API_METHOD, ApiError, ErrorCode, encode_error};

use crate::gate::Refusal;
use crate::pages::PageFile;

/// An answer of the local server.
pub(crate) type Answer = Response<Full<Bytes>>;

pub(crate) const HOST_TEXT: &str = "pero ui answers only requests for 127.0.0.1 or localhost\n";
pub(crate) const ORIGIN_TEXT: &str =
    "pero ui does not answer a request that another origin makes\n";
pub(crate) const KEY_TEXT: &str = "this link is not valid or was already opened: a link of pero ui opens once. If you are opening it for the first time, someone else opened it before you and reads the dashboard with your rights. Stop the running pero ui, then start it again for a new link\n";
pub(crate) const PAGE_TEXT: &str = "the dashboard has no such page\n";
pub(crate) const METHOD_TEXT: &str = "this address is read with GET\n";

const TEXT: &str = "text/plain; charset=utf-8";
const JSON: &str = "application/json";
/// The method of a page and of the link.
const PAGE_METHOD: &str = "GET";

/// The policy of H1: the pages load only what is their own, and nothing may frame them.
const POLICY: &str = "default-src 'self'; img-src 'self' data:; font-src 'self' data:; style-src 'self' 'unsafe-inline'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'";

/// An answer with this status, this content type and this body, and the headers of H1: do
/// not keep, do not guess a type, do not tell another site the address, and the policy.
fn answer(status: StatusCode, content_type: &'static str, body: Bytes) -> Answer {
    let length = HeaderValue::from(body.len());
    let mut response = Response::new(Full::new(body));
    *response.status_mut() = status;
    let headers = response.headers_mut();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static(content_type));
    headers.insert(CONTENT_LENGTH, length);
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    headers.insert(REFERRER_POLICY, HeaderValue::from_static("same-origin"));
    headers.insert(CONTENT_SECURITY_POLICY, HeaderValue::from_static(POLICY));
    response
}

/// An answer with one of the fixed texts.
fn text(status: StatusCode, text: &'static str) -> Answer {
    answer(status, TEXT, Bytes::from_static(text.as_bytes()))
}

/// The 403 of a check of the gate. Every failure of the key check is this one answer (G6).
pub(crate) fn refused(refusal: Refusal) -> Answer {
    let body = match refusal {
        Refusal::Host => HOST_TEXT,
        Refusal::Origin => ORIGIN_TEXT,
        Refusal::Key => KEY_TEXT,
    };
    text(StatusCode::FORBIDDEN, body)
}

/// The answer to the first `GET` of the link (G5): the redirect to the session, as a
/// relative reference with no scheme and no host. This is the one place where the session
/// key leaves the process (K5).
pub(crate) fn entry(session: &str) -> Answer {
    // A key is hexadecimal digits, so the value always reads as a header value. Should it
    // ever not, the request is refused like one without a key, and the key goes nowhere.
    let Ok(location) = HeaderValue::from_str(&format!("/{session}/")) else {
        return refused(Refusal::Key);
    };
    let mut response = text(StatusCode::SEE_OTHER, "");
    response.headers_mut().insert(LOCATION, location);
    response
}

/// The 404 of a path that names no file (P3).
pub(crate) fn no_page() -> Answer {
    text(StatusCode::NOT_FOUND, PAGE_TEXT)
}

/// The 405 of a page or of the link asked for with another method than `GET` (P5, G5).
pub(crate) fn not_get() -> Answer {
    let mut response = text(StatusCode::METHOD_NOT_ALLOWED, METHOD_TEXT);
    response
        .headers_mut()
        .insert(ALLOW, HeaderValue::from_static(PAGE_METHOD));
    response
}

/// A page (P4). The body borrows the bytes of the binary: no byte is copied (E7).
pub(crate) fn page(file: &'static PageFile) -> Answer {
    answer(
        StatusCode::OK,
        file.content_type,
        Bytes::from_static(file.bytes),
    )
}

/// An error that `pero ui` finds for an API request itself (F2 to F4, F7, F8).
pub(crate) fn api_error(error: &ApiError) -> Answer {
    let (status, body) = encode_error(error);
    let mut response = json(status, body);
    if error.code == ErrorCode::MethodNotAllowed {
        response
            .headers_mut()
            .insert(ALLOW, HeaderValue::from_static(API_METHOD));
    }
    response
}

/// An answer of the daemon, with its status and its body unchanged (F6). The caller has
/// checked that the status is from 200 to 599; a status that is none is sent as 500.
pub(crate) fn json(status: u16, body: Vec<u8>) -> Answer {
    let status = StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    answer(status, JSON, Bytes::from(body))
}
