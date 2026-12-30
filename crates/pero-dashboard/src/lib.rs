//! Dashboard: the `pero ui` command, which serves the embedded read-only pages on
//! `127.0.0.1` and forwards the read-only commands to the socket of the daemon. The React
//! project lives in `ui/`; its build goes to `pages/dist`, and `build.rs` embeds it.
//!
//! The specification is `tasks/160-dashboard-ui-command/spec.md`; the statement names in the
//! comments (C1, G5, T4 and the like) are its statements.
//!
//! - [`ui`] is the command: it binds, prints the link and serves until it is stopped.
//! - [`Keys`] are the two keys of one `ui`: the key of the printed link, which works once,
//!   and the key that every later request carries in its path.
//! - [`page_files`] is the table of the embedded pages.
//!
//! A TCP port on the loopback address says nothing about who connects, so the session key
//! stands in for the identity: without it the port serves nothing. The daemon still sees the
//! user that runs `pero ui`, because every forward is a connection of `pero ui` itself.

mod answer;
mod connection;
mod embed;
mod gate;
mod keys;
mod pages;
mod serving;

#[cfg(test)]
mod tests;

pub use embed::{MAX_PAGE_FILES, MAX_PAGES_BYTES};
pub use keys::{ENTROPY_BYTES, KEY_CHARS, Keys};
pub use pages::{PageFile, page_files, pages_built};
pub use serving::{
    ACCEPT_PAUSE, ANSWER_TIMEOUT, MAX_CONNECTIONS, MAX_HEAD_BYTES, REQUEST_TIMEOUT, UiArgs,
    UiError, UiLimits, ui,
};
