//! The authentication interface.

use pero_contracts::api::Caller;

use crate::identity::Identity;

/// The authentication interface: who is calling.
pub trait Authenticator {
    /// The identity of the caller of one request.
    async fn authenticate(&self, caller: &Caller) -> Result<Identity, AuthenticationError>;
}

/// Why a caller has no identity.
#[derive(Debug, thiserror::Error)]
pub enum AuthenticationError {
    /// The caller is nobody: `unauthenticated`.
    #[error("no user has the user id {uid}")]
    UnknownUser {
        /// The user id of the caller.
        uid: u32,
    },

    /// The user database failed: `internal`.
    #[error("the user id {uid} could not be looked up")]
    Lookup {
        /// The user id of the caller.
        uid: u32,
        /// The failure of the user database.
        #[source]
        source: pero_platform::UserError,
    },

    /// The lookup did not come back: it panicked, the runtime is shutting down,
    /// or there is no runtime. `internal`.
    #[error("the lookup of the user id {uid} did not finish")]
    LookupStopped {
        /// The user id of the caller.
        uid: u32,
        /// What Tokio reports for the lookup: that it panicked, or that the runtime
        /// shut down before it ran. `None` when no lookup was started, because
        /// `authenticate` was called outside a runtime.
        #[source]
        source: Option<tokio::task::JoinError>,
    },
}
