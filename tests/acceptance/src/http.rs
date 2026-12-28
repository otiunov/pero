//! One HTTP/1.1 request over a Unix socket, written by hand (H12).

use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;

use crate::wait::WATCHDOG;

/// The longest header of an answer that is read.
const MAX_HEADER_BYTES: usize = 65_536;

/// The answer to one HTTP request.
#[derive(Debug, Clone)]
pub struct HttpAnswer {
    pub status: u16,
    /// The headers in the order of the answer, the names in lower case.
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl HttpAnswer {
    /// The value of the first header with this name, given in lower case.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(header, _)| header == name)
            .map(|(_, value)| value.as_str())
    }
}

/// Sends one HTTP/1.1 request over a new connection to the socket and reads one answer:
/// its header and as many bytes of body as its `Content-Length` says, and nothing after that.
pub fn http_request(
    socket: &Path,
    method: &str,
    target: &str,
    headers: &[(&str, &str)],
    body: &[u8],
) -> HttpAnswer {
    match exchange(socket, method, target, headers, body) {
        Ok(answer) => answer,
        Err(failure) => panic!(
            "the request {method} {target} on the socket {} failed: {failure}",
            socket.display()
        ),
    }
}

/// The exchange of `http_request`, with a failure as a text and never a panic: the probe of
/// `Daemon::wait_ready` uses it too.
pub(crate) fn exchange(
    socket: &Path,
    method: &str,
    target: &str,
    headers: &[(&str, &str)],
    body: &[u8],
) -> Result<HttpAnswer, String> {
    let mut stream =
        UnixStream::connect(socket).map_err(|error| format!("cannot connect: {error}"))?;
    stream
        .set_read_timeout(Some(WATCHDOG))
        .and_then(|()| stream.set_write_timeout(Some(WATCHDOG)))
        .map_err(|error| format!("cannot set the timeouts of the connection: {error}"))?;

    // The whole request in one buffer and one write.
    let mut request = format!(
        "{method} {target} HTTP/1.1\r\nHost: pero\r\nConnection: close\r\nContent-Length: {}\r\n",
        body.len()
    )
    .into_bytes();
    for (name, value) in headers {
        request.extend_from_slice(format!("{name}: {value}\r\n").as_bytes());
    }
    request.extend_from_slice(b"\r\n");
    request.extend_from_slice(body);
    // An error of the write is ignored: whether the exchange worked is decided by the answer
    // alone. A peer that answers before it has read the request makes this write fail.
    let _ = stream.write_all(&request);

    read_answer(&mut stream)
    // The connection is closed here. Nothing is read after the answer, so what follows it on
    // the connection never reaches the result: more bytes, the end, or an error of the system.
}

/// Reads one answer: the status line and the headers up to the empty line, then exactly as
/// many bytes of body as the `Content-Length` says. Makes no read after the answer is whole.
fn read_answer(stream: &mut UnixStream) -> Result<HttpAnswer, String> {
    let mut data = Vec::new();
    let header_len = loop {
        if let Some(at) = find(&data, b"\r\n\r\n") {
            break at;
        }
        if data.len() > MAX_HEADER_BYTES {
            return Err(format!(
                "the header of the answer has more than {MAX_HEADER_BYTES} bytes"
            ));
        }
        read_some(stream, &mut data, 4096, "the header of the answer")?;
    };

    let header = std::str::from_utf8(&data[..header_len])
        .map_err(|_| "the header of the answer is not valid UTF-8".to_owned())?;
    let mut lines = header.split("\r\n");
    let status_line = lines.next().unwrap_or_default();
    let status = status_line
        .strip_prefix("HTTP/1.1 ")
        .and_then(|rest| rest.get(..3))
        .and_then(|code| code.parse::<u16>().ok())
        .ok_or_else(|| format!("{status_line:?} is not the status line of an HTTP/1.1 answer"))?;
    let mut headers = Vec::new();
    for line in lines {
        let (name, value) = line
            .split_once(':')
            .ok_or_else(|| format!("{line:?} is not a header of an HTTP/1.1 answer"))?;
        headers.push((name.trim().to_ascii_lowercase(), value.trim().to_owned()));
    }
    let length = headers
        .iter()
        .find(|(name, _)| name == "content-length")
        .and_then(|(_, value)| value.parse::<usize>().ok())
        .ok_or_else(|| "the answer has no Content-Length".to_owned())?;

    // What was read beyond the empty line is the start of the body, and what is beyond the
    // length of the body is not part of the answer.
    let mut body = data.split_off(header_len + 4);
    while body.len() < length {
        let missing = length - body.len();
        read_some(stream, &mut body, missing, "the body of the answer")?;
    }
    body.truncate(length);

    Ok(HttpAnswer {
        status,
        headers,
        body,
    })
}

/// One read of at most `limit` bytes, appended to `into`. The end of the connection, an error
/// and the timeout are failures.
fn read_some(
    stream: &mut UnixStream,
    into: &mut Vec<u8>,
    limit: usize,
    what: &str,
) -> Result<(), String> {
    let mut chunk = vec![0_u8; limit.min(65_536)];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => return Err(format!("the connection ended inside {what}")),
            Ok(count) => {
                into.extend_from_slice(&chunk[..count]);
                return Ok(());
            }
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) => return Err(format!("cannot read {what}: {error}")),
        }
    }
}

/// The index of the first occurrence of `needle` in `data`.
fn find(data: &[u8], needle: &[u8]) -> Option<usize> {
    data.windows(needle.len())
        .position(|window| window == needle)
}
