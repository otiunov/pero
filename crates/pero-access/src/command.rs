//! The way of one command through both interfaces.

use pero_contracts::SpaceName;
use pero_contracts::api::{AccessLevel, ApiError, Caller, Command, ErrorCode};

use crate::authentication::{AuthenticationError, Authenticator};
use crate::authorization::{AuthorizationError, Authorizer, Scope};
use crate::identity::Identity;

/// A caller that passed the rules B1 to B3 of 013, or B21 of 016.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Admitted {
    /// Who is calling. `identity.actor()` is what a record of the command holds.
    pub identity: Identity,
    /// Where the command may act.
    pub scope: Scope,
}

/// Why a command is refused before its own code runs.
#[derive(Debug, thiserror::Error)]
pub enum AccessError {
    /// B1. The text and the source are those of the inner error.
    #[error(transparent)]
    Authentication(#[from] AuthenticationError),

    /// B2.
    #[error("no space {space} is visible to the caller")]
    NotVisible {
        /// The space that the request named.
        space: SpaceName,
    },

    /// B3.
    #[error(
        "{command} needs the level {needed} in the space {space}, and the caller has the level {level}"
    )]
    Forbidden {
        /// The name of the command.
        command: &'static str,
        /// The space that the request named.
        space: SpaceName,
        /// The level of the caller in that space.
        level: AccessLevel,
        /// The level that the command needs.
        needed: AccessLevel,
    },
}

impl AccessError {
    /// The error kind of the API for this refusal.
    pub fn code(&self) -> ErrorCode {
        match self {
            AccessError::Authentication(AuthenticationError::UnknownUser { .. }) => {
                ErrorCode::Unauthenticated
            }
            AccessError::Authentication(
                AuthenticationError::Lookup { .. } | AuthenticationError::LookupStopped { .. },
            ) => ErrorCode::Internal,
            AccessError::NotVisible { .. } => ErrorCode::NotFound,
            AccessError::Forbidden { .. } => ErrorCode::Forbidden,
        }
    }
}

/// `ApiError::new(error.code(), error.to_string())`: the cause of a failed lookup stays
/// behind, in the source of the error.
impl From<AccessError> for ApiError {
    fn from(error: AccessError) -> ApiError {
        ApiError::new(error.code(), error.to_string())
    }
}

/// The rules B1, B2 and B3 for one request, in this order, or B21 when the
/// request names no space.
pub async fn admit<C, N, Z>(
    authenticator: &N,
    authorizer: &Z,
    caller: &Caller,
    request: &C,
) -> Result<Admitted, AccessError>
where
    C: Command,
    N: Authenticator,
    Z: Authorizer,
{
    let identity = authenticator.authenticate(caller).await?;
    match authorizer.check(&identity, request.space(), C::LEVEL) {
        Ok(scope) => Ok(Admitted { identity, scope }),
        Err(AuthorizationError::NotVisible { space }) => Err(AccessError::NotVisible { space }),
        Err(AuthorizationError::Forbidden {
            space,
            level,
            needed,
        }) => Err(AccessError::Forbidden {
            command: C::NAME,
            space,
            level,
            needed,
        }),
    }
}
