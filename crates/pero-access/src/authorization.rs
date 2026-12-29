//! The authorization interface: the one check function, and its answer.

use std::collections::BTreeMap;

use pero_contracts::SpaceName;
use pero_contracts::api::AccessLevel;

use crate::identity::Identity;

/// The spaces a command may act in, and the level of the caller in each.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scope {
    levels: BTreeMap<SpaceName, AccessLevel>,
}

impl Scope {
    /// A scope of these spaces and levels.
    pub fn new(levels: BTreeMap<SpaceName, AccessLevel>) -> Scope {
        Scope { levels }
    }

    /// The spaces of the scope, each with the level of the caller in it.
    pub fn levels(&self) -> &BTreeMap<SpaceName, AccessLevel> {
        &self.levels
    }

    /// The level of the caller in that space, when the scope holds it.
    pub fn level(&self, space: &SpaceName) -> Option<AccessLevel> {
        self.levels.get(space).copied()
    }

    /// The spaces and levels, by value.
    pub fn into_levels(self) -> BTreeMap<SpaceName, AccessLevel> {
        self.levels
    }
}

/// Why the check refuses.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AuthorizationError {
    /// The caller sees no such space: there is none, or it has no level in it.
    #[error("no space {space} is visible to the caller")]
    NotVisible {
        /// The space that the request named.
        space: SpaceName,
    },

    /// The caller sees the space, and its level there is too low.
    #[error("the level {level} in the space {space} is below the level {needed}")]
    Forbidden {
        /// The space that the request named.
        space: SpaceName,
        /// The level of the caller in that space.
        level: AccessLevel,
        /// The level that was asked for.
        needed: AccessLevel,
    },
}

/// The authorization interface: the one check function. May this subject (the
/// identity) do this action (a command that needs the level `needed`) on this
/// object (the space, or every space when there is none)?
///
/// What every implementation keeps:
///
/// - With `Some(space)`: `Ok` holds exactly that space, with the level of the caller in it,
///   which is at least `needed`. `Err(NotVisible)` when the caller has no level there,
///   whether or not the space exists. `Err(Forbidden)` when the caller has a level there and
///   it is below `needed`.
/// - With `None`: always `Ok`, with exactly the spaces in which the level of the caller is
///   at least `needed`, and that level for each.
pub trait Authorizer {
    /// The spaces in which the identity may do a command of the level `needed`.
    fn check(
        &self,
        identity: &Identity,
        space: Option<&SpaceName>,
        needed: AccessLevel,
    ) -> Result<Scope, AuthorizationError>;
}
