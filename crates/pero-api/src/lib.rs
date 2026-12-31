//! API, CLI and MCP: the server on the Unix socket, the CLI commands and the `pero mcp` bridge.
//!
//! [`server`] is the server of task 150-api-server: the socket file, one request per
//! connection, the identity of the peer, the limits, the stop, and the dispatch of every
//! command to a backend. [`client`] and [`cli`] are the smallest seams that the end-to-end
//! path of task 020-skeleton needs; task 152 owns them, tasks 153 and 160 use the client
//! too, and each grows by addition. [`stub`] is the stub engine of the tasks 154-api-stub,
//! 156-api-stub-apply, 151-api-runs, 158-api-stub-run-log and 155-api-stub-reload: a backend in
//! memory for the tests of the clients, which nothing of the daemon names. It serves fifteen
//! commands, among them the check, the apply and the delete of a workflow, the reload over
//! folders that a test states and, over runs that a test states and that never execute, the
//! list of the runs, the view of one run and the log of an attempt.

pub mod cli;
pub mod client;
pub mod server;
pub mod stub;

#[cfg(test)]
mod tests;
