//! Who calls: what the server knows about a caller, and the levels of access.

use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// What the server knows about the caller of a request: the input of authentication.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Caller {
    /// A process on the Unix socket. `uid` is the user id of the peer of the connection, as
    /// the operating system reports it.
    Local {
        /// The user id of the peer of the connection.
        uid: u32,
    },
}

/// The level of an identity in a space. The order is the order of the levels: a higher level
/// may do everything a lower one may.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum AccessLevel {
    /// Sees the space, its history and its logs.
    Reader,
    /// Everything inside the space: run, apply, check, pause, cancel.
    Member,
    /// All spaces and the daemon settings.
    Administrator,
}

impl AccessLevel {
    /// The text of the level, as JSON writes it.
    pub const fn as_str(self) -> &'static str {
        match self {
            AccessLevel::Reader => "reader",
            AccessLevel::Member => "member",
            AccessLevel::Administrator => "administrator",
        }
    }
}

impl fmt::Display for AccessLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
