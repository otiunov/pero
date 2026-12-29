//! The identity of a caller.

use std::collections::BTreeSet;

use pero_contracts::state::Actor;

/// Who is calling: the answer of authentication.
///
/// Two identities are equal when the name, the groups and the owner mark are equal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    name: String,
    groups: BTreeSet<String>,
    owner: bool,
}

impl Identity {
    /// An identity that has its levels from the mapping: not an owner.
    /// Nothing is checked; a group that is named twice is kept once.
    pub fn new(
        name: impl Into<String>,
        groups: impl IntoIterator<Item = impl Into<String>>,
    ) -> Identity {
        Identity {
            name: name.into(),
            groups: groups.into_iter().map(Into::into).collect(),
            owner: false,
        }
    }

    /// An owner of the daemon: the same, with the owner mark.
    pub fn owner(
        name: impl Into<String>,
        groups: impl IntoIterator<Item = impl Into<String>>,
    ) -> Identity {
        Identity {
            owner: true,
            ..Identity::new(name, groups)
        }
    }

    /// The name: what the mapping compares and what the audit records.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The names of the groups, in byte order.
    pub fn groups(&self) -> &BTreeSet<String> {
        &self.groups
    }

    /// True for the user the daemon runs as and for the user id 0.
    pub fn is_owner(&self) -> bool {
        self.owner
    }

    /// What a record of “who started” or “who changed” holds:
    /// `Actor::User { name }` with `name()`.
    pub fn actor(&self) -> Actor {
        Actor::User {
            name: self.name.clone(),
        }
    }
}
