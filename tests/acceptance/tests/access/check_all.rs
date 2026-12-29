//! The check without a space, which 016 asks of this task, and the scope: the cases 40 to 44.

use std::collections::BTreeMap;

use pero_access::{Authorizer, Identity, Scope};

use crate::support::{
    ADMINISTRATOR, LEVELS, MEMBER, READER, SAMPLE_SPACES, alice, bob, carol, dan, eve, hidden,
    levels, map, none, olga, owner, sample, scope, space, u,
};

#[test]
fn case_40_without_a_space_the_scope_holds_the_spaces_with_at_least_the_level() {
    let sample = sample();

    let expected = [
        (
            alice(),
            READER,
            scope(&[("alice-dev", MEMBER), ("prod", READER), ("team", MEMBER)]),
        ),
        (
            alice(),
            MEMBER,
            scope(&[("alice-dev", MEMBER), ("team", MEMBER)]),
        ),
        (alice(), ADMINISTRATOR, scope(&[])),
        (bob(), READER, scope(&[("prod", READER), ("team", READER)])),
        (bob(), MEMBER, scope(&[])),
        (dan(), MEMBER, scope(&[("team", MEMBER)])),
    ];
    for (identity, needed, scope) in expected {
        // Every call is made twice: the check keeps nothing between calls.
        for call in ["the first call", "the second call"] {
            assert_eq!(
                sample.check(&identity, None, needed),
                Ok(scope.clone()),
                "{identity:?} with {needed:?}, {call}"
            );
        }
    }
}

#[test]
fn case_41_a_caller_with_a_level_nowhere_is_not_refused() {
    let sample = sample();

    for level in LEVELS {
        assert_eq!(
            sample.check(&eve(), None, level),
            Ok(scope(&[])),
            "{level:?}"
        );
    }
    assert_eq!(
        sample.check(&Identity::new("", none()), None, READER),
        Ok(scope(&[]))
    );
}

#[test]
fn case_42_an_administrator_has_every_space_of_the_map() {
    let sample = sample();
    let every_space: Vec<_> = SAMPLE_SPACES
        .iter()
        .map(|name| (*name, ADMINISTRATOR))
        .collect();

    let mut passed = 0;
    for identity in [carol(), olga(), owner()] {
        for level in LEVELS {
            assert_eq!(
                sample.check(&identity, None, level),
                Ok(scope(&every_space)),
                "{identity:?} with {level:?}"
            );
            passed += 1;
        }
    }
    assert_eq!(passed, 9);
}

#[test]
fn case_43_a_member_of_every_other_space_does_not_get_the_system_space() {
    let m = map(
        &[u("carol")],
        &[
            ("a", &[(u("max"), MEMBER)]),
            ("b", &[(u("max"), MEMBER)]),
            ("system", &[]),
        ],
    );
    let max = Identity::new("max", none());

    assert_eq!(
        m.check(&max, None, READER),
        Ok(scope(&[("a", MEMBER), ("b", MEMBER)]))
    );
    assert_eq!(
        m.check(&max, Some(&space("system")), READER),
        hidden("system")
    );

    match m.check(&carol(), None, READER) {
        Ok(scope) => assert_eq!(scope.level(&space("system")), Some(ADMINISTRATOR)),
        Err(error) => panic!("carol, an administrator, is refused: {error}"),
    }
}

#[test]
fn case_44_a_scope_holds_its_entries() {
    let s = scope(&[("team", MEMBER), ("prod", READER)]);

    assert_eq!(s.level(&space("team")), Some(MEMBER));
    assert_eq!(s.level(&space("prod")), Some(READER));
    assert_eq!(s.level(&space("nowhere")), None);

    let keys: Vec<&str> = s.levels().keys().map(|name| name.as_str()).collect();
    assert_eq!(keys, ["prod", "team"]);

    assert_eq!(
        s.clone().into_levels(),
        levels(&[("team", MEMBER), ("prod", READER)])
    );
    assert_eq!(Scope::new(s.levels().clone()), s);

    let empty = Scope::default();
    assert!(empty.levels().is_empty());
    assert_eq!(empty, Scope::new(BTreeMap::new()));
    assert_ne!(empty, s);
}
