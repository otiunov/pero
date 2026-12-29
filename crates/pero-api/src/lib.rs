//! API, CLI and MCP: the server on the Unix socket, the CLI commands and the `pero mcp` bridge.
//!
//! [`server`] is the server of task 150-api-server: the socket file, one request per
//! connection, the identity of the peer, the limits, the stop, and the dispatch of every
//! command to a backend. [`client`] and [`cli`] are the smallest seams that the end-to-end
//! path of task 020-skeleton needs; task 152 owns them, tasks 153 and 160 use the client
//! too, and each grows by addition.

pub mod cli;
pub mod client;
pub mod server;

#[cfg(test)]
mod tests;
