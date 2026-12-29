//! The check with a space: the cases 31 to 39.

use pero_access::{AccessMap, AuthorizationError, Authorizer, Identity, Scope};
use pero_contracts::api::AccessLevel;

use crate::support::{
    ADMINISTRATOR, LEVELS, MEMBER, READER, SAMPLE_SPACES, alice, bob, carol, dan, eve, forbidden,
    g, hidden, map, none, olga, owner, sample, scope, space, u,
};

/// `map.check(identity, Some(space), needed)`.
fn check(
    map: &AccessMap,
    identity: &Identity,
    name: &str,
    needed: AccessLevel,
) -> Result<Scope, AuthorizationError> {
    map.check(identity, Some(&space(name)), needed)
}

/// The text of a refusal; a scope fails the test.
fn text_of(result: Result<Scope, AuthorizationError>) -> String {
    match result {
        Err(error) => error.to_string(),
        Ok(scope) => panic!("the check does not refuse: {scope:?}"),
    }
}

#[test]
fn case_31_the_scope_holds_the_level_of_the_caller_and_not_the_level_that_was_asked() {
    let sample = sample();

    assert_eq!(
        check(&sample, &alice(), "team", MEMBER),
        Ok(scope(&[("team", MEMBER)]))
    );
    assert_eq!(
        check(&sample, &alice(), "team", READER),
        Ok(scope(&[("team", MEMBER)]))
    );

    assert_eq!(
        check(&sample, &bob(), "team", READER),
        Ok(scope(&[("team", READER)]))
    );
    assert_eq!(
        check(&sample, &bob(), "team", MEMBER),
        forbidden("team", READER, MEMBER)
    );
    assert_eq!(
        text_of(check(&sample, &bob(), "team", MEMBER)),
        "the level reader in the space team is below the level member"
    );
}

#[test]
fn case_32_of_several_grants_the_highest_counts() {
    let m = map(
        &[],
        &[(
            "team",
            &[
                (u("ann"), READER),
                (g("leads"), MEMBER),
                (u("ben"), MEMBER),
                (g("eng"), READER),
            ],
        )],
    );

    let expected = [
        (Identity::new("ann", ["leads"]), MEMBER),
        (Identity::new("ann", ["eng"]), READER),
        (Identity::new("ben", ["eng"]), MEMBER),
        (Identity::new("cy", ["eng", "leads"]), MEMBER),
        (Identity::new("cy", ["eng", "guests"]), READER),
        (dan(), MEMBER),
    ];
    for (identity, level) in expected {
        match check(&m, &identity, "team", READER) {
            Ok(scope) => assert_eq!(scope.level(&space("team")), Some(level), "{identity:?}"),
            Err(error) => panic!("{identity:?} is refused: {error}"),
        }
    }
}

#[test]
fn case_33_a_subject_matches_by_its_kind_and_names_are_compared_exactly() {
    let sample = sample();

    // A user is not matched by a group grant of its name, and a group is not matched by a
    // user grant or by an administrator of its name.
    let mut identities = vec![
        Identity::new("eng", ["alice"]),
        Identity::new("leads", ["carol"]),
    ];
    // Names that differ from `alice` and groups that differ from `eng`, by case or by a space.
    for name in ["Alice", "ALICE", "alice ", " alice", "alic"] {
        identities.push(Identity::new(name, ["Eng", "eng "]));
    }
    assert_eq!(identities.len(), 7);

    for identity in identities {
        assert_eq!(
            check(&sample, &identity, "team", READER),
            hidden("team"),
            "{identity:?}"
        );
    }
}

#[test]
fn case_34_a_space_that_is_not_there_and_one_without_a_level_give_one_value() {
    let sample = sample();

    // (a)
    assert_eq!(
        check(&sample, &bob(), "alice-dev", READER),
        hidden("alice-dev")
    );
    assert_eq!(
        text_of(check(&sample, &bob(), "alice-dev", READER)),
        "no space alice-dev is visible to the caller"
    );
    assert_eq!(check(&sample, &bob(), "nowhere", READER), hidden("nowhere"));
    assert_eq!(
        text_of(check(&sample, &bob(), "nowhere", READER)),
        "no space nowhere is visible to the caller"
    );

    // (b) `with` holds the space `ghost`, `without` does not.
    let with = map(&[], &[("ghost", &[(u("alice"), MEMBER)])]);
    let without = map(&[], &[("team", &[(u("alice"), MEMBER)])]);
    for level in LEVELS {
        let there = check(&with, &bob(), "ghost", level);
        let not_there = check(&without, &bob(), "ghost", level);
        assert_eq!(there, not_there, "{level:?}");
        assert_eq!(there, hidden("ghost"), "{level:?}");
    }

    // (c) A caller without a level is never told `Forbidden`.
    assert_eq!(check(&sample, &eve(), "team", MEMBER), hidden("team"));
    assert_eq!(
        check(&sample, &eve(), "team", ADMINISTRATOR),
        hidden("team")
    );
}

#[test]
fn case_35_a_space_without_grants_is_for_administrators_only() {
    let sample = sample();

    for name in ["system", "empty"] {
        for identity in [alice(), bob(), dan(), eve()] {
            assert_eq!(
                check(&sample, &identity, name, READER),
                hidden(name),
                "{identity:?} in {name}"
            );
        }
        for identity in [carol(), olga(), owner()] {
            assert_eq!(
                check(&sample, &identity, name, MEMBER),
                Ok(scope(&[(name, ADMINISTRATOR)])),
                "{identity:?} in {name}"
            );
        }
    }
}

#[test]
fn case_36_an_administrator_has_that_level_in_every_space_of_the_map_and_in_no_other() {
    let sample = sample();

    // (a)
    let mut passed = 0;
    for identity in [carol(), olga(), owner()] {
        for name in SAMPLE_SPACES {
            for level in LEVELS {
                assert_eq!(
                    check(&sample, &identity, name, level),
                    Ok(scope(&[(name, ADMINISTRATOR)])),
                    "{identity:?} in {name} with {level:?}"
                );
                passed += 1;
            }
        }
        // A space that the map does not hold is invisible to an administrator too.
        assert_eq!(
            check(&sample, &identity, "nowhere", READER),
            hidden("nowhere"),
            "{identity:?}"
        );
    }
    assert_eq!(passed, 45);

    // (b) A grant of its own does not lower an administrator.
    let m = map(&[g("ops")], &[("team", &[(u("olga"), READER)])]);
    assert_eq!(
        check(&m, &olga(), "team", MEMBER),
        Ok(scope(&[("team", ADMINISTRATOR)]))
    );

    // (c) The user `ops` is not the group `ops`, and the group `carol` is not the user
    // `carol`.
    assert_eq!(
        check(&sample, &Identity::new("ops", ["carol"]), "team", READER),
        hidden("team")
    );
}

#[test]
fn case_37_with_no_mapping_at_all_an_owner_is_an_administrator_and_nobody_else_has_a_level() {
    let m = map(&[], &[("demo", &[]), ("system", &[])]);

    // (a)
    assert_eq!(
        check(&m, &owner(), "demo", MEMBER),
        Ok(scope(&[("demo", ADMINISTRATOR)]))
    );
    assert_eq!(
        check(&m, &Identity::owner("root", ["wheel"]), "demo", MEMBER),
        Ok(scope(&[("demo", ADMINISTRATOR)]))
    );

    // (b) The mark makes an owner, not the name.
    assert_eq!(check(&m, &alice(), "demo", READER), hidden("demo"));
    assert_eq!(
        check(&m, &Identity::new("uid:501", none()), "demo", READER),
        hidden("demo")
    );

    // (c)
    assert_eq!(
        m.check(&owner(), None, READER),
        Ok(scope(&[("demo", ADMINISTRATOR), ("system", ADMINISTRATOR)]))
    );
    assert_eq!(m.check(&alice(), None, READER), Ok(scope(&[])));

    // (d) Without a space in the map there is nothing to see.
    let nothing = AccessMap::default();
    assert_eq!(check(&nothing, &owner(), "demo", READER), hidden("demo"));
    assert_eq!(nothing.check(&owner(), None, READER), Ok(scope(&[])));
}

#[test]
fn case_38_a_level_is_not_inherited_and_the_name_of_a_space_gives_nothing() {
    let m = map(
        &[],
        &[
            ("team", &[(u("alice"), MEMBER), (g("eng"), READER)]),
            ("alice-dev", &[]),
            ("bob-dev", &[(u("bob"), MEMBER)]),
        ],
    );

    // (a) A level in `team` gives nothing in another space, whatever names `team` as its
    // parent: the map does not know parents.
    assert_eq!(
        check(&m, &alice(), "alice-dev", READER),
        hidden("alice-dev")
    );
    assert_eq!(check(&m, &alice(), "bob-dev", READER), hidden("bob-dev"));

    // (b)
    assert_eq!(
        m.check(&bob(), None, READER),
        Ok(scope(&[("bob-dev", MEMBER), ("team", READER)]))
    );

    // (c) A space that has the name of a user or of a group gives them nothing.
    let named = map(&[], &[("alice", &[]), ("eng", &[])]);
    assert_eq!(named.check(&alice(), None, READER), Ok(scope(&[])));
}

#[test]
fn case_39_a_level_below_the_one_that_is_needed_is_forbidden() {
    let sample = sample();

    assert_eq!(
        check(&sample, &alice(), "team", ADMINISTRATOR),
        forbidden("team", MEMBER, ADMINISTRATOR)
    );
    assert_eq!(
        text_of(check(&sample, &alice(), "team", ADMINISTRATOR)),
        "the level member in the space team is below the level administrator"
    );

    assert_eq!(
        check(&sample, &bob(), "team", ADMINISTRATOR),
        forbidden("team", READER, ADMINISTRATOR)
    );
}
