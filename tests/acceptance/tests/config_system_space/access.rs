//! The system space as the access map sees it: the cases 30 to 32 (specification, X2).
//!
//! `MAP(x)` is the conversion of section 10 of `tasks/133-config-access/spec.md` without the
//! line that inserts the system space by hand (design review 1, finding F1): the
//! administrators of the configuration as subjects, and for every space of `x.all()` its
//! name with the entries of its `access()`. Nothing is looked up in the system: every name
//! is a text.

use std::collections::BTreeMap;

use pero_access::{AccessMap, AuthorizationError, Authorizer, Grants, Identity, Subject};
use pero_config::{AccessSubject, Config, Spaces};
use pero_contracts::SpaceName;
use pero_contracts::api::AccessLevel;

use crate::support::{added, base, space_name, sys, values};

/// One subject of the configuration as a subject of the access map, of the same kind and
/// name.
fn subject(subject: &AccessSubject) -> Subject {
    match subject {
        AccessSubject::User(name) => Subject::user(name.as_str()),
        AccessSubject::Group(name) => Subject::group(name.as_str()),
    }
}

/// `MAP(x)`, which must be `Ok`.
fn map_of(config: &Config, spaces: &Spaces) -> AccessMap {
    let administrators = config.administrators().iter().map(subject).collect();
    let grants: BTreeMap<SpaceName, Grants> = spaces
        .all()
        .iter()
        .map(|space| {
            let levels = space
                .access()
                .iter()
                .map(|(who, level)| (subject(who), *level))
                .collect();
            (space.name().clone(), levels)
        })
        .collect();
    match AccessMap::new(administrators, grants) {
        Ok(map) => map,
        Err(error) => panic!("AccessMap::new refuses the data of the spaces: {error:?}"),
    }
}

/// No group.
fn no_groups() -> Vec<String> {
    Vec::new()
}

#[test]
fn case_30_the_map_of_the_spaces_gives_the_system_space_to_administrators_and_owners() {
    let base = base();
    let a = added(&base.s, &base.c, &values());

    let m = map_of(&base.c, &a);

    // The map of 133, which adds the system space by hand to the spaces of the load.
    let of_the_load = map_of(&base.c, &base.s);
    let mut grants = of_the_load.spaces().clone();
    assert_eq!(grants.insert(sys(), Grants::new()), None);
    let h = match AccessMap::new(of_the_load.administrators().clone(), grants) {
        Ok(map) => map,
        Err(error) => panic!("the map written by hand is refused: {error:?}"),
    };
    assert_eq!(m, h);
    assert_eq!(m.spaces().len(), 4);
    assert_eq!(m.spaces().get(&sys()), Some(&Grants::new()));

    let identities = [
        Identity::new("carol", no_groups()),
        Identity::new("dave", ["ops-admins"]),
        Identity::owner("pero", no_groups()),
    ];
    for identity in &identities {
        match m.check(identity, None, AccessLevel::Reader) {
            Ok(scope) => assert_eq!(
                scope.level(&sys()),
                Some(AccessLevel::Administrator),
                "{identity:?} in every space: {scope:?}"
            ),
            Err(error) => panic!("the check of {identity:?} in every space fails: {error:?}"),
        }
        for needed in [
            AccessLevel::Reader,
            AccessLevel::Member,
            AccessLevel::Administrator,
        ] {
            match m.check(identity, Some(&sys()), needed) {
                Ok(scope) => assert_eq!(
                    scope.level(&sys()),
                    Some(AccessLevel::Administrator),
                    "{identity:?} at the level {needed:?}: {scope:?}"
                ),
                Err(error) => panic!(
                    "the check of {identity:?} in the system space at the level {needed:?} \
                     fails: {error:?}"
                ),
            }
        }
    }
}

#[test]
fn case_31_nobody_else_sees_the_system_space() {
    let base = base();
    let a = added(&base.s, &base.c, &values());
    let m = map_of(&base.c, &a);
    let team = space_name("team");

    let identities = [
        // A member of `team`.
        Identity::new("alice", no_groups()),
        // A reader of `team`, through a group.
        Identity::new("bob", ["eng"]),
        // Nobody.
        Identity::new("mallory", no_groups()),
    ];
    for identity in &identities {
        match m.check(identity, None, AccessLevel::Reader) {
            Ok(scope) => {
                assert_eq!(scope.level(&sys()), None, "{identity:?}: {scope:?}");
                if identity.name() == "alice" {
                    assert_eq!(scope.level(&team), Some(AccessLevel::Member), "{scope:?}");
                }
            }
            Err(error) => panic!("the check of {identity:?} in every space fails: {error:?}"),
        }
        assert_eq!(
            m.check(identity, Some(&sys()), AccessLevel::Reader),
            Err(AuthorizationError::NotVisible { space: sys() }),
            "{identity:?}"
        );
    }
}

#[test]
fn case_32_a_map_built_in_front_of_the_addition_hides_the_space_from_an_administrator() {
    let base = base();

    let early = map_of(&base.c, &base.s);

    assert_eq!(
        early.check(
            &Identity::new("carol", no_groups()),
            Some(&sys()),
            AccessLevel::Reader
        ),
        Err(AuthorizationError::NotVisible { space: sys() })
    );
}
