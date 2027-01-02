//! The `pero mcp` bridge of task 153-mcp: the Model Context Protocol over standard input and
//! output, in front of the API of the daemon.
//!
//! The bridge reads one JSON object per line, answers it, and reads the next. It keeps nothing
//! from one message to the next, and it has no thread, no task, no timer and no log. A request
//! that carries its protocol version in `params._meta` is served by the revision
//! [`MODERN_VERSION`]; every other request is served as the revisions of [`LEGACY_VERSIONS`]
//! have it. Every entry of `pero_contracts::api::COMMANDS` is one tool, through one code path
//! that names no command, and the answer of the daemon is passed on as it is.
//!
//! The private modules: `lines` takes one message from the input, `message` sorts it and
//! answers everything that needs no daemon, and `tools` lists the tools and calls one.

pub(crate) mod lines;
pub(crate) mod message;
pub(crate) mod tools;

use std::io::{BufRead, Write};

use pero_contracts::api::MAX_REQUEST_BYTES;

use crate::client::Client;
use lines::Line;
use message::Answer;

/// The arguments of `pero mcp`: none.
#[derive(Debug, Clone, clap::Args)]
pub struct McpArgs {}

/// The revision that a request with the modern `_meta` is served by.
pub const MODERN_VERSION: &str = "2026-07-28";

/// The revisions that an `initialize` request is answered with, the newest first.
pub const LEGACY_VERSIONS: [&str; 2] = ["2025-11-25", "2025-06-18"];

/// Every revision of the two lists, the newest first.
pub const SUPPORTED_VERSIONS: [&str; 3] = ["2026-07-28", "2025-11-25", "2025-06-18"];

/// The most bytes of one message, without its line feed: 4 194 304.
pub const MAX_MESSAGE_BYTES: usize = 4 * MAX_REQUEST_BYTES;

/// How long a client may keep an answer of `server/discover` and of `tools/list`, in
/// milliseconds.
pub const CACHE_TTL_MS: u64 = 300_000;

/// The name that the server gives itself.
pub const SERVER_NAME: &str = "pero";

/// The most characters of a tool name and of a protocol version that an error shows.
pub const SHOWN_CHARS: usize = 128;

/// What the server tells an agent about itself.
pub const INSTRUCTIONS: &str = "Pero runs workflows: YAML files whose steps are shell commands. Every tool is one command of the API of the local Pero daemon, and the daemon sees you as the operating system user that started this server. Call daemon_status first: it lists the spaces you may use, your level in each and how each is managed. workflow_apply and workflow_delete work only in a space that is managed through the API. Before you change a workflow, read it with workflow_show and send summary.accepted.version as base_version of workflow_apply, so that a change of somebody else is not overwritten unseen. A command that fails is a tool result with isError true that holds the answer of the daemon, an object with error.code and error.message; when no answer could be read, it holds one sentence that says why.";

/// Why the bridge ended before its input did.
#[derive(Debug, thiserror::Error)]
pub enum McpError {
    /// The input could not be read.
    #[error("cannot read the input")]
    Input(#[source] std::io::Error),

    /// A message could not be written.
    #[error("cannot write the output")]
    Output(#[source] std::io::Error),
}

/// Runs the bridge until `input` ends.
///
/// One message at a time, in the order of the input: between the line feed that ends a message
/// and the flush of what the message is answered with, no method of `input` is called. Every
/// answer is one call of `write_all`, with the object and its one line feed, and one call of
/// `flush`; `out` gets no other call. The input is read in place, on the thread of the runtime:
/// the process of `pero mcp` has no other task that a blocked read could hold up.
pub async fn mcp(
    args: McpArgs,
    client: &Client,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
) -> Result<(), McpError> {
    let McpArgs {} = args;
    loop {
        let Some(read) = lines::next(input).map_err(McpError::Input)? else {
            return Ok(());
        };
        // The size decides before the content: a line over the bound is answered also when it
        // holds nothing but white space.
        let answer = match read.line {
            Line::TooLong => Some(Answer::too_long()),
            Line::Message(bytes) if lines::is_blank(&bytes) => None,
            Line::Message(bytes) => message::answer(client, &bytes).await,
        };
        if let Some(answer) = answer {
            let mut line = message::encode(&answer, serde_json::to_vec);
            line.push(b'\n');
            out.write_all(&line).map_err(McpError::Output)?;
            out.flush().map_err(McpError::Output)?;
        }
        if read.ended {
            return Ok(());
        }
    }
}
