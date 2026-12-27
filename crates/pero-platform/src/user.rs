//! The user and the groups behind a user id.

use crate::sys;

/// A user of the operating system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    /// The user id.
    pub uid: u32,
    /// The name of the user.
    pub name: String,
    /// The names of the user's groups, the primary one included: sorted, each once.
    pub groups: Vec<String>,
}

/// The effective user id of the calling process.
pub fn current_uid() -> u32 {
    sys::effective_uid()
}

/// The user with this id; `None` when the system knows no such user.
///
/// The user database of the system is asked at every call, with whatever sources the system
/// is set up to use, so the call can be slow on a machine that takes its users from the
/// network. A group id that has no name, or whose name is not UTF-8, is left out.
pub fn user_by_uid(uid: u32) -> Result<Option<User>, UserError> {
    let Some(entry) = sys::user_entry(uid).map_err(|source| UserError::Lookup { uid, source })?
    else {
        return Ok(None);
    };
    let name = match std::str::from_utf8(&entry.name) {
        Ok(name) => name.to_owned(),
        Err(_) => {
            return Err(UserError::NameNotUtf8 {
                uid,
                name: String::from_utf8_lossy(&entry.name).into_owned(),
            });
        }
    };

    let groups_error = |source| UserError::Groups {
        name: name.clone(),
        source,
    };
    let mut group_ids = sys::group_ids(&entry.name, entry.gid).map_err(groups_error)?;
    // The group list of the system holds the primary group; this keeps it there in any case.
    group_ids.push(entry.gid);
    group_ids.sort_unstable();
    group_ids.dedup();

    let mut groups = Vec::with_capacity(group_ids.len());
    for gid in group_ids {
        if let Some(bytes) = sys::group_name(gid).map_err(groups_error)?
            && let Ok(group) = String::from_utf8(bytes)
        {
            groups.push(group);
        }
    }
    // Sorted by the bytes of the names, each name once.
    groups.sort_unstable();
    groups.dedup();

    Ok(Some(User { uid, name, groups }))
}

/// Why a user could not be looked up.
#[derive(Debug, thiserror::Error)]
pub enum UserError {
    /// The user database did not answer.
    #[error("cannot look up the user with id {uid}")]
    Lookup {
        /// The user id that was asked for.
        uid: u32,
        /// The answer of the system.
        #[source]
        source: std::io::Error,
    },
    /// The name of the user is not UTF-8.
    #[error("the name {name:?} of the user with id {uid} is not valid UTF-8")]
    NameNotUtf8 {
        /// The user id that was asked for.
        uid: u32,
        /// The name, with every invalid sequence replaced by U+FFFD.
        name: String,
    },
    /// The group list of the user, or the name of one of its groups, could not be read.
    #[error("cannot look up the groups of the user {name:?}")]
    Groups {
        /// The name of the user.
        name: String,
        /// The answer of the system.
        #[source]
        source: std::io::Error,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_groups_of_root_are_sorted_and_hold_no_name_twice() {
        let root = user_by_uid(0).unwrap().unwrap();
        assert_eq!(root.uid, 0);
        assert_eq!(root.name, "root");
        assert!(!root.groups.is_empty());
        assert!(root.groups.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn the_same_user_is_found_at_every_call() {
        let first = user_by_uid(current_uid()).unwrap();
        let second = user_by_uid(current_uid()).unwrap();
        assert_eq!(first, second);
    }
}
