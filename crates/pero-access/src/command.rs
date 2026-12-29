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

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::{BTreeMap, BTreeSet};

    use pero_contracts::WorkflowName;
    use pero_contracts::api::RunStartRequest;

    use super::*;
    use crate::map::{AccessMap, Grants, Subject};

    use AccessLevel::{Member, Reader};

    fn space(name: &str) -> SpaceName {
        match SpaceName::new(name) {
            Ok(space) => space,
            Err(error) => panic!("{name} is no name of a space: {error}"),
        }
    }

    /// The map SAMPLE of the test cases: the administrators `carol` and the group `ops`, and
    /// the spaces `team`, `alice-dev`, `prod`, `system` and `empty`.
    fn sample() -> AccessMap {
        let grants =
            |grants: &[(Subject, AccessLevel)]| -> Grants { grants.iter().cloned().collect() };
        let spaces: BTreeMap<SpaceName, Grants> = BTreeMap::from([
            (
                space("team"),
                grants(&[
                    (Subject::user("alice"), Member),
                    (Subject::group("eng"), Reader),
                    (Subject::group("leads"), Member),
                ]),
            ),
            (
                space("alice-dev"),
                grants(&[(Subject::user("alice"), Member)]),
            ),
            (space("prod"), grants(&[(Subject::group("eng"), Reader)])),
            (space("system"), grants(&[])),
            (space("empty"), grants(&[])),
        ]);
        let administrators = BTreeSet::from([Subject::user("carol"), Subject::group("ops")]);
        match AccessMap::new(administrators, spaces) {
            Ok(map) => map,
            Err(error) => panic!("the map is refused: {error}"),
        }
    }

    /// `run_start` for the workflow `nightly` of the space, without parameters.
    fn start(name: &str) -> RunStartRequest {
        let workflow = match WorkflowName::new("nightly") {
            Ok(workflow) => workflow,
            Err(error) => panic!("nightly is no name of a workflow: {error}"),
        };
        RunStartRequest {
            space: space(name),
            workflow,
            params: BTreeMap::new(),
        }
    }

    fn alice() -> Identity {
        Identity::new("alice", ["eng"])
    }

    /// An authenticator that answers every caller with the one identity.
    struct Fixed(Identity);

    impl Authenticator for Fixed {
        async fn authenticate(&self, _caller: &Caller) -> Result<Identity, AuthenticationError> {
            Ok(self.0.clone())
        }
    }

    /// One call of the check: the identity, the space and the level.
    type Call = (Identity, Option<SpaceName>, AccessLevel);

    /// An authorizer that returns the answer and records every call.
    struct Recording {
        answer: Result<Scope, AuthorizationError>,
        calls: RefCell<Vec<Call>>,
    }

    impl Recording {
        fn new(answer: Result<Scope, AuthorizationError>) -> Recording {
            Recording {
                answer,
                calls: RefCell::new(Vec::new()),
            }
        }
    }

    impl Authorizer for Recording {
        fn check(
            &self,
            identity: &Identity,
            space: Option<&SpaceName>,
            needed: AccessLevel,
        ) -> Result<Scope, AuthorizationError> {
            self.calls
                .borrow_mut()
                .push((identity.clone(), space.cloned(), needed));
            self.answer.clone()
        }
    }

    const CALLER: Caller = Caller::Local { uid: 1001 };

    /// Code review 1, F1 (D2, D3; B2 of 013): a space in which the caller has no level, and
    /// one that the map does not hold, are not visible, although the caller has the level of
    /// the command in two other spaces.
    #[tokio::test(flavor = "local")]
    async fn the_needed_level_in_another_space_does_not_show_a_space() {
        let map = sample();
        for name in ["system", "empty", "nowhere"] {
            match admit(&Fixed(alice()), &map, &CALLER, &start(name)).await {
                Err(AccessError::NotVisible { space: refused }) => {
                    assert_eq!(refused, space(name));
                }
                other => panic!("alice in {name}: not NotVisible: {other:?}"),
            }
        }
    }

    /// Code review 1, F1 (D2, D4; B3 of 013): a level that is too low in the space of the
    /// request is not made up for by the level of the command in another space.
    #[tokio::test(flavor = "local")]
    async fn the_needed_level_in_another_space_does_not_raise_a_level() {
        match admit(&Fixed(alice()), &sample(), &CALLER, &start("prod")).await {
            Err(AccessError::Forbidden {
                command,
                space: refused,
                level,
                needed,
            }) => {
                assert_eq!(command, "run_start");
                assert_eq!(refused, space("prod"));
                assert_eq!(level, Reader);
                assert_eq!(needed, Member);
            }
            other => panic!("alice in prod: not Forbidden: {other:?}"),
        }
    }

    /// Code review 1, F1 (D2, D3): an owner goes through the check like everybody else, so a
    /// space that the map does not hold is not visible to it either.
    #[tokio::test(flavor = "local")]
    async fn an_owner_is_refused_a_space_that_does_not_exist() {
        let owner = Identity::owner("uid:501", Vec::<String>::new());
        match admit(&Fixed(owner), &sample(), &CALLER, &start("nowhere")).await {
            Err(AccessError::NotVisible { space: refused }) => {
                assert_eq!(refused, space("nowhere"));
            }
            other => panic!("an owner in nowhere: not NotVisible: {other:?}"),
        }
    }

    /// Code review 1, F1 (D2, D5): `admit` asks the check once, with the identity, the space
    /// of the request and the level of the command, and passes its refusal on. The space of
    /// each refusal is another one than the space of the request, so the test also sees that
    /// the refusal is the one of the check.
    #[tokio::test(flavor = "local")]
    async fn a_refusal_of_the_check_is_passed_on_after_one_call() {
        let expected: Vec<Call> = vec![(alice(), Some(space("team")), Member)];

        let hidden = Recording::new(Err(AuthorizationError::NotVisible {
            space: space("elsewhere"),
        }));
        match admit(&Fixed(alice()), &hidden, &CALLER, &start("team")).await {
            Err(AccessError::NotVisible { space: refused }) => {
                assert_eq!(refused, space("elsewhere"));
            }
            other => panic!("not NotVisible: {other:?}"),
        }
        assert_eq!(*hidden.calls.borrow(), expected);

        let forbidden = Recording::new(Err(AuthorizationError::Forbidden {
            space: space("elsewhere"),
            level: Reader,
            needed: AccessLevel::Administrator,
        }));
        match admit(&Fixed(alice()), &forbidden, &CALLER, &start("team")).await {
            Err(AccessError::Forbidden {
                command,
                space: refused,
                level,
                needed,
            }) => {
                assert_eq!(command, "run_start");
                assert_eq!(refused, space("elsewhere"));
                assert_eq!(level, Reader);
                assert_eq!(needed, AccessLevel::Administrator);
            }
            other => panic!("not Forbidden: {other:?}"),
        }
        assert_eq!(*forbidden.calls.borrow(), expected);
    }
}
