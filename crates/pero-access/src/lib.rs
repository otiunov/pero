//! Access: the authentication and authorization interfaces and the local-user implementation.
//!
//! A command of the API passes two interfaces before its own code runs, and [`admit`] is the
//! one way through both:
//!
//! - [`Authenticator`] says who is calling: from what the transport knows of a caller, a
//!   `pero_contracts::api::Caller`, to an [`Identity`]. [`LocalUsers`] is the implementation
//!   of the first version: the user id of the socket peer becomes a name and groups through
//!   the user database, on a blocking thread, with the answers kept for [`IDENTITY_TTL`].
//! - [`Authorizer`] is the one check function: may this identity do a command of this level
//!   in this space, or in which spaces. [`AccessMap`], the mapping of the daemon
//!   configuration as a value, implements it.
//!
//! Two callers are owners of the daemon, and an owner is an administrator whatever the
//! mapping says: the user the daemon runs as, and the user id [`ROOT_UID`].
//!
//! The crate reads no file, writes no log record and starts nothing of its own. Whoever calls
//! [`admit`] logs an [`AccessError`] with its chain of sources; the answer of the API is
//! `ApiError::from` of it, which holds no cause.

mod authentication;
mod authorization;
mod command;
mod identity;
mod local;
mod map;

pub use authentication::{AuthenticationError, Authenticator};
pub use authorization::{AuthorizationError, Authorizer, Scope};
pub use command::{AccessError, Admitted, admit};
pub use identity::Identity;
pub use local::{IDENTITY_TTL, LocalUsers, ROOT_UID, SystemUsers, UserLookup};
pub use map::{AccessMap, AccessMapError, Grants, Subject};
