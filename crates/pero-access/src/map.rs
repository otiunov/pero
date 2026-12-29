//! The mapping of identities and groups to spaces and levels, and its check.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use pero_contracts::SpaceName;
use pero_contracts::api::AccessLevel;

use crate::authorization::{AuthorizationError, Authorizer, Scope};
use crate::identity::Identity;

/// Whom the mapping names: a user or a group, by the name the user database gives.
/// `Display` writes `the user alice` and `the group eng`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Subject {
    /// The user of this name.
    User(String),
    /// Every user in the group of this name.
    Group(String),
}

impl Subject {
    /// The user of this name.
    pub fn user(name: impl Into<String>) -> Subject {
        Subject::User(name.into())
    }

    /// The group of this name.
    pub fn group(name: impl Into<String>) -> Subject {
        Subject::Group(name.into())
    }

    /// The name, of either kind.
    pub fn name(&self) -> &str {
        match self {
            Subject::User(name) | Subject::Group(name) => name,
        }
    }

    /// True when the subject names this identity: a user by the name of the identity, a
    /// group by one of its groups. The texts are compared byte for byte.
    fn matches(&self, identity: &Identity) -> bool {
        match self {
            Subject::User(name) => identity.name() == name,
            Subject::Group(name) => identity.groups().contains(name),
        }
    }
}

impl fmt::Display for Subject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Subject::User(name) => write!(f, "the user {name}"),
            Subject::Group(name) => write!(f, "the group {name}"),
        }
    }
}

/// The levels that one space gives.
pub type Grants = BTreeMap<Subject, AccessLevel>;

/// The mapping of the daemon configuration: the administrators, and for every
/// space that exists, who has a level in it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AccessMap {
    administrators: BTreeSet<Subject>,
    spaces: BTreeMap<SpaceName, Grants>,
}

impl AccessMap {
    /// `spaces` names every space that exists, also one that gives nobody a level.
    pub fn new(
        administrators: BTreeSet<Subject>,
        spaces: BTreeMap<SpaceName, Grants>,
    ) -> Result<AccessMap, AccessMapError> {
        if administrators
            .iter()
            .any(|subject| subject.name().is_empty())
        {
            return Err(AccessMapError::EmptyAdministrator);
        }
        for (space, grants) in &spaces {
            for (subject, level) in grants {
                if subject.name().is_empty() {
                    return Err(AccessMapError::EmptySubject {
                        space: space.clone(),
                    });
                }
                if *level == AccessLevel::Administrator {
                    return Err(AccessMapError::AdministratorGrant {
                        space: space.clone(),
                        subject: subject.clone(),
                    });
                }
            }
        }
        Ok(AccessMap {
            administrators,
            spaces,
        })
    }

    /// The subjects that are administrators.
    pub fn administrators(&self) -> &BTreeSet<Subject> {
        &self.administrators
    }

    /// Every space that exists, with the levels it gives.
    pub fn spaces(&self) -> &BTreeMap<SpaceName, Grants> {
        &self.spaces
    }

    /// True when the map names somebody other than the user `user`: a group, whatever
    /// its name, or a user of another name. False for a map that names nobody.
    pub fn names_other_than(&self, user: &str) -> bool {
        self.administrators
            .iter()
            .chain(self.spaces.values().flat_map(BTreeMap::keys))
            .any(|subject| match subject {
                Subject::User(name) => name != user,
                Subject::Group(_) => true,
            })
    }

    /// True for an owner and for an identity that an administrator subject names.
    fn is_administrator(&self, identity: &Identity) -> bool {
        identity.is_owner()
            || self
                .administrators
                .iter()
                .any(|subject| subject.matches(identity))
    }

    /// The level that these grants, the grants of one space of the map, give the identity.
    fn level_in(grants: &Grants, identity: &Identity, administrator: bool) -> Option<AccessLevel> {
        if administrator {
            return Some(AccessLevel::Administrator);
        }
        grants
            .iter()
            .filter(|(subject, _)| subject.matches(identity))
            .map(|(_, level)| *level)
            .max()
    }
}

impl Authorizer for AccessMap {
    fn check(
        &self,
        identity: &Identity,
        space: Option<&SpaceName>,
        needed: AccessLevel,
    ) -> Result<Scope, AuthorizationError> {
        let administrator = self.is_administrator(identity);
        let Some(space) = space else {
            let levels = self
                .spaces
                .iter()
                .filter_map(|(space, grants)| {
                    AccessMap::level_in(grants, identity, administrator)
                        .filter(|level| *level >= needed)
                        .map(|level| (space.clone(), level))
                })
                .collect();
            return Ok(Scope::new(levels));
        };
        // A space that the map does not hold and one without a level give one value.
        let level = self
            .spaces
            .get(space)
            .and_then(|grants| AccessMap::level_in(grants, identity, administrator));
        match level {
            None => Err(AuthorizationError::NotVisible {
                space: space.clone(),
            }),
            Some(level) if level < needed => Err(AuthorizationError::Forbidden {
                space: space.clone(),
                level,
                needed,
            }),
            Some(level) => Ok(Scope::new(BTreeMap::from([(space.clone(), level)]))),
        }
    }
}

/// Why a mapping is refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AccessMapError {
    /// A subject of the administrators has an empty name.
    #[error("an administrator has an empty name")]
    EmptyAdministrator,

    /// A subject of the grants of a space has an empty name.
    #[error("the space {space} gives a level to an empty name")]
    EmptySubject {
        /// The space with that grant.
        space: SpaceName,
    },

    /// A space gives the level `administrator`, which is no level of one space.
    #[error(
        "the space {space} gives {subject} the level administrator, which no single space gives"
    )]
    AdministratorGrant {
        /// The space with that grant.
        space: SpaceName,
        /// Whom the grant names.
        subject: Subject,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    fn space(name: &str) -> SpaceName {
        match SpaceName::new(name) {
            Ok(space) => space,
            Err(error) => panic!("{name} is no name of a space: {error}"),
        }
    }

    /// A map without administrators, of these spaces and grants.
    fn map(spaces: &[(&str, &[(Subject, AccessLevel)])]) -> AccessMap {
        let spaces = spaces
            .iter()
            .map(|(name, grants)| (space(name), grants.iter().cloned().collect()))
            .collect();
        match AccessMap::new(BTreeSet::new(), spaces) {
            Ok(map) => map,
            Err(error) => panic!("the map is refused: {error}"),
        }
    }

    fn hidden(name: &str) -> Result<Scope, AuthorizationError> {
        Err(AuthorizationError::NotVisible { space: space(name) })
    }

    fn scope(entries: &[(&str, AccessLevel)]) -> Result<Scope, AuthorizationError> {
        Ok(Scope::new(
            entries
                .iter()
                .map(|(name, level)| (space(name), *level))
                .collect(),
        ))
    }

    /// M6, D16. Not a case of the test cases: owed by the developer, because no frozen case
    /// has two spaces of which one name begins with the other.
    #[test]
    fn a_level_is_not_inherited_through_the_name_of_a_space() {
        use AccessLevel::{Member, Reader};

        let alice = Identity::new("alice", ["eng"]);
        let grant: &[(Subject, AccessLevel)] = &[(Subject::user("alice"), Member)];

        // The grant is in the space with the shorter name only.
        let upper = map(&[("team", grant), ("team-dev", &[])]);
        assert_eq!(
            upper.check(&alice, Some(&space("team")), Reader),
            scope(&[("team", Member)])
        );
        for needed in [Reader, Member, AccessLevel::Administrator] {
            assert_eq!(
                upper.check(&alice, Some(&space("team-dev")), needed),
                hidden("team-dev")
            );
        }
        assert_eq!(
            upper.check(&alice, None, Reader),
            scope(&[("team", Member)])
        );

        // The grant is in the space with the longer name only.
        let lower = map(&[("team", &[]), ("team-dev", grant)]);
        assert_eq!(
            lower.check(&alice, Some(&space("team-dev")), Reader),
            scope(&[("team-dev", Member)])
        );
        for needed in [Reader, Member, AccessLevel::Administrator] {
            assert_eq!(
                lower.check(&alice, Some(&space("team")), needed),
                hidden("team")
            );
        }
        assert_eq!(
            lower.check(&alice, None, Reader),
            scope(&[("team-dev", Member)])
        );

        // The same for a grant that names a group.
        let by_group = map(&[
            ("team", &[(Subject::group("eng"), Reader)]),
            ("team-dev", &[]),
        ]);
        assert_eq!(
            by_group.check(&alice, Some(&space("team-dev")), Reader),
            hidden("team-dev")
        );
        assert_eq!(
            by_group.check(&alice, None, Reader),
            scope(&[("team", Reader)])
        );
    }
}
