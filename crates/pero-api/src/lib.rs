//! API, CLI and MCP: the server on the Unix socket, the CLI commands and the `pero mcp` bridge.
//!
//! [`server`] is the server of task 150-api-server: the socket file, one request per
//! connection, the identity of the peer, the limits, the stop, and the dispatch of every
//! command to a backend. [`client`] is the client of that socket, which the tasks 153 and 160
//! use too and which grows by addition. [`cli`] holds the client commands, each as a `clap`
//! arguments type and an async function: the rules that all of them keep and the first of
//! them (`run`, `status`, `reload`, `secrets`, `vars`) are of task 152-cli. [`mcp`] is the
//! bridge of task 153-mcp: the arguments type of `pero mcp` and the function that serves the
//! commands of the API as MCP tools over a reader and a writer it is given. [`stub`] is the
//! stub engine of the tasks 154-api-stub,
//! 156-api-stub-apply, 151-api-runs, 158-api-stub-run-log, 155-api-stub-reload and
//! 159-api-stub-run-changes: a backend in memory for the tests of the clients, which nothing
//! of the daemon names. It serves every command, among them the check, the apply and the
//! delete of a workflow, the reload over folders that a test states and, over runs that never
//! execute, the list of the runs, the view of one run, the log of an attempt, and the start,
//! the rerun, the resume and the cancel of a run, each of which records what a daemon records
//! on accepting it and nothing after. [`queries`] holds the run queries of the daemon of task
//! 303-daemon-run-queries: `run_list`, `run_show` and `run_log` over the state store
//! interfaces, behind the same seam that the stub serves, with the access check of each.

pub mod cli;
pub mod client;
pub mod mcp;
pub mod queries;
pub mod server;
pub mod stub;

#[cfg(test)]
mod tests;
