//! The gate (specification, G1 to G4): what a request is, decided from its head alone. The
//! checks of `Host` and `Origin` come before a key is compared, so nothing that a page of
//! another site can measure depends on a key (D6).

use hyper::header::{HOST, HeaderMap, ORIGIN};
use hyper::{Method, Uri};
use pero_contracts::api::{ApiError, CommandInfo, ErrorCode, route};

use crate::keys::{KEY_CHARS, Keys, key_matches};
use crate::pages::{PageFile, page};

/// The scheme of the one origin that may make a request.
const ORIGIN_SCHEME: &[u8] = b"http://";
/// What the rest of an API path starts with, below the session key.
const API_REST: &str = "api/";
/// The bytes of `/<session key>/`.
const SESSION_BYTES: usize = KEY_CHARS + 2;
/// The bytes of `/<session key>/api`, which a forwarded target leaves out (F1).
const API_BYTES: usize = SESSION_BYTES + 3;

/// The check that refused a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// The target is not in origin form, or `Host` is not ours (G1, G2).
    Host,
    /// Another origin makes the request (G3).
    Origin,
    /// The path holds no valid key (G4).
    Key,
}

impl Refusal {
    /// The name of the check, for the log.
    pub(crate) fn check(self) -> &'static str {
        match self {
            Refusal::Host => "Host",
            Refusal::Origin => "Origin",
            Refusal::Key => "key",
        }
    }
}

/// What a request is, decided before its body is read. Nothing is spent and nothing is sent
/// yet: that waits for the whole request.
#[derive(Debug)]
pub(crate) enum Plan {
    /// A check of the gate refuses it.
    Refuse(Refusal),
    /// It asks for the link (G5).
    Entry,
    /// It asks for a page; `None` when it names no file (P1, P2).
    Page(Option<&'static PageFile>),
    /// An API request that `pero ui` answers with an error itself (F2, F3).
    Fail(ApiError),
    /// An API request to forward (F5), with the target that the daemon gets.
    Forward {
        command: &'static CommandInfo,
        target: String,
    },
}

/// Whether a `Host` value is ours (G2): `127.0.0.1` or `localhost`, without regard to ASCII
/// case, optionally followed by `:` and one to five ASCII digits. The port is not compared
/// with the port of the listener.
pub(crate) fn host_allowed(value: &[u8]) -> bool {
    let (name, port) = match value.iter().position(|byte| *byte == b':') {
        Some(colon) => {
            let (name, port) = value.split_at(colon);
            (name, port.get(1..))
        }
        None => (value, None),
    };
    let named = name.eq_ignore_ascii_case(b"127.0.0.1") || name.eq_ignore_ascii_case(b"localhost");
    let ported = port
        .is_none_or(|port| (1..=5).contains(&port.len()) && port.iter().all(u8::is_ascii_digit));
    named && ported
}

/// Whether an `Origin` value is the origin of this `Host` value (G3): `http://` followed by
/// the host, without regard to ASCII case.
pub(crate) fn origin_allowed(origin: &[u8], host: &[u8]) -> bool {
    origin
        .split_at_checked(ORIGIN_SCHEME.len())
        .is_some_and(|(scheme, rest)| {
            scheme.eq_ignore_ascii_case(ORIGIN_SCHEME) && rest.eq_ignore_ascii_case(host)
        })
}

/// The one value of a header; `Err` when the request has the header twice or more.
fn one<'a>(
    headers: &'a HeaderMap,
    name: &hyper::header::HeaderName,
) -> Result<Option<&'a [u8]>, ()> {
    let mut values = headers.get_all(name).iter();
    let first = values.next();
    match values.next() {
        Some(_) => Err(()),
        None => Ok(first.map(|value| value.as_bytes())),
    }
}

/// Decides what a request is from its method, its target and its headers (G1 to G4, P1, P2,
/// F1 to F3), in the order in which a failure answers. Of the headers only `Host` and
/// `Origin` are looked at (F10).
pub(crate) fn plan(keys: &Keys, method: &Method, uri: &Uri, headers: &HeaderMap) -> Plan {
    // G1: the target of the request line starts with `/`. Anything else, an absolute
    // address, `*` or the authority of `CONNECT`, is refused like a wrong `Host`.
    let target = match uri.path_and_query() {
        Some(target) if uri.scheme().is_none() && uri.authority().is_none() => target.as_str(),
        _ => return Plan::Refuse(Refusal::Host),
    };
    if !target.starts_with('/') {
        return Plan::Refuse(Refusal::Host);
    }

    // G2: exactly one `Host`, and it is ours.
    let host = match one(headers, &HOST) {
        Ok(Some(host)) if host_allowed(host) => host,
        _ => return Plan::Refuse(Refusal::Host),
    };

    // G3: no `Origin`, or exactly one, and it is the origin of the `Host`.
    match one(headers, &ORIGIN) {
        Ok(None) => {}
        Ok(Some(origin)) if origin_allowed(origin, host) => {}
        _ => return Plan::Refuse(Refusal::Origin),
    }

    // G4: the key in the path.
    let (path, query) = match target.split_once('?') {
        Some((path, _)) => (path, true),
        None => (target, false),
    };
    let bytes = path.as_bytes();
    if !query
        && bytes
            .split_first()
            .is_some_and(|(slash, key)| *slash == b'/' && key_matches(keys.link(), key))
    {
        return Plan::Entry;
    }
    let in_session = bytes.len() >= SESSION_BYTES
        && bytes.first() == Some(&b'/')
        && bytes.get(SESSION_BYTES - 1) == Some(&b'/')
        && bytes
            .get(1..SESSION_BYTES - 1)
            .is_some_and(|key| key_matches(keys.session(), key));
    let (Some(rest), true) = (path.get(SESSION_BYTES..), in_session) else {
        return Plan::Refuse(Refusal::Key);
    };

    if !rest.starts_with(API_REST) {
        // P2: a page request with a query names no file.
        return Plan::Page(if query { None } else { page(rest) });
    }

    // F1: the target of the command is the target of the request, its path and its query,
    // without `/<session key>/api`. It holds no key.
    let Some(api_target) = target.get(API_BYTES..) else {
        return Plan::Refuse(Refusal::Key);
    };
    match route(method.as_str(), api_target) {
        Err(error) => Plan::Fail(error),
        // F3: whatever level the user of `pero ui` has, the dashboard is read-only.
        Ok(command) if !command.read_only => Plan::Fail(ApiError::new(
            ErrorCode::Forbidden,
            format!(
                "the dashboard is read-only: it does not call {}",
                command.name
            ),
        )),
        Ok(command) => Plan::Forward {
            command,
            target: api_target.to_owned(),
        },
    }
}
