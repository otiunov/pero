//! API, CLI and MCP: the server on the Unix socket, the CLI commands and the `pero mcp` bridge.
//!
//! Task 020-skeleton added the three modules as the smallest seams that the end-to-end path
//! needs: [`server`] (owned by task 150 from here), and [`client`] and [`cli`] (owned by task
//! 152; tasks 153 and 160 use the client too). Each grows by addition.

pub mod cli;
pub mod client;
pub mod server;

#[cfg(test)]
mod tests;
