//! The mapping: the cases 27 to 30.

use std::collections::{BTreeMap, BTreeSet};

use pero_access::{AccessMap, AccessMapError, Grants, Subject};

use crate::support::{
    ADMINISTRATOR, MEMBER, READER, SAMPLE_SPACES, g, map, sample, space, try_map, u,
};

#[test]
fn case_27_a_map_holds_what_it_was_given() {
    let sample_map = sample();

    assert_eq!(
        sample_map.administrators(),
        &BTreeSet::from([u("carol"), g("ops")])
    );

    let spaces = sample_map.spaces();
    assert_eq!(spaces.len(), 5);
    let names: Vec<&str> = spaces.keys().map(|name| name.as_str()).collect();
    assert_eq!(names, SAMPLE_SPACES);
    assert_eq!(
        spaces.get(&space("team")),
        Some(&Grants::from([
            (u("alice"), MEMBER),
            (g("eng"), READER),
            (g("leads"), MEMBER),
        ]))
    );
    assert_eq!(spaces.get(&space("system")), Some(&Grants::new()));

    assert_eq!(sample_map, sample());
    assert_ne!(sample_map, AccessMap::default());

    let of_nothing = match AccessMap::new(BTreeSet::new(), BTreeMap::new()) {
        Ok(map) => map,
        Err(error) => panic!("the map of two empty collections is refused: {error}"),
    };
    assert_eq!(AccessMap::default(), of_nothing);
    assert!(AccessMap::default().administrators().is_empty());
    assert!(AccessMap::default().spaces().is_empty());

    // A user and a group of one name are two subjects, and both may have a grant.
    let both = try_map(&[], &[("team", &[(u("a"), READER), (g("a"), MEMBER)])]);
    match both {
        Ok(map) => assert_eq!(
            map.spaces().get(&space("team")),
            Some(&Grants::from([(u("a"), READER), (g("a"), MEMBER)]))
        ),
        Err(error) => panic!("a user and a group of one name are refused: {error}"),
    }
}

#[test]
fn case_28_a_map_with_an_empty_name_or_an_administrator_grant_is_refused() {
    // (a)
    for nameless in [u(""), g("")] {
        match try_map(&[u("carol"), nameless.clone()], &[]) {
            Err(error @ AccessMapError::EmptyAdministrator) => {
                assert_eq!(error.to_string(), "an administrator has an empty name");
            }
            other => panic!("not EmptyAdministrator for {nameless:?}: {other:?}"),
        }
    }

    // (b)
    for nameless in [u(""), g("")] {
        let refused = try_map(
            &[],
            &[
                ("prod", &[(g("eng"), READER)]),
                ("team", &[(nameless.clone(), READER)]),
            ],
        );
        match refused {
            Err(error @ AccessMapError::EmptySubject { .. }) => {
                assert_eq!(
                    error,
                    AccessMapError::EmptySubject {
                        space: space("team")
                    }
                );
                assert_eq!(
                    error.to_string(),
                    "the space team gives a level to an empty name"
                );
            }
            other => panic!("not EmptySubject for {nameless:?}: {other:?}"),
        }
    }

    // (c) and (d)
    let texts = [
        (
            g("eng"),
            "the space team gives the group eng the level administrator, which no single space gives",
        ),
        (
            u("alice"),
            "the space team gives the user alice the level administrator, which no single space gives",
        ),
    ];
    for (subject, text) in texts {
        match try_map(&[], &[("team", &[(subject.clone(), ADMINISTRATOR)])]) {
            Err(error @ AccessMapError::AdministratorGrant { .. }) => {
                assert_eq!(
                    error,
                    AccessMapError::AdministratorGrant {
                        space: space("team"),
                        subject: subject.clone(),
                    }
                );
                assert_eq!(error.to_string(), text);
            }
            other => panic!("not AdministratorGrant for {subject:?}: {other:?}"),
        }
    }
}

#[test]
fn case_29_whether_a_map_names_somebody_other_than_one_user() {
    // (a) Nobody is named.
    assert!(!AccessMap::default().names_other_than("pero"));
    assert!(!map(&[], &[("demo", &[]), ("system", &[])]).names_other_than("pero"));

    // (b) Only the user itself is named, however often.
    assert!(!map(&[u("pero")], &[]).names_other_than("pero"));
    assert!(!map(&[], &[("demo", &[(u("pero"), MEMBER)])]).names_other_than("pero"));
    assert!(
        !map(
            &[u("pero")],
            &[("demo", &[(u("pero"), READER)]), ("system", &[])]
        )
        .names_other_than("pero")
    );

    // (c) Another user is named. SAMPLE names the group `ops` and other users, so naming
    // `carol` changes nothing.
    assert!(sample().names_other_than("pero"));
    assert!(sample().names_other_than("carol"));
    assert!(map(&[u("a")], &[]).names_other_than("pero"));
    assert!(map(&[u("pero")], &[("demo", &[(u("alice"), READER)])]).names_other_than("pero"));
    // Names are compared exactly.
    assert!(map(&[u("Pero")], &[]).names_other_than("pero"));
    // Another name is asked.
    assert!(map(&[u("pero")], &[]).names_other_than(""));
    assert!(map(&[u("pero")], &[]).names_other_than("uid:501"));
    // `uid:501` is a name like any other.
    assert!(!map(&[u("uid:501")], &[]).names_other_than("uid:501"));

    // (d) A group is somebody else, also one that has the name of the user.
    assert!(map(&[g("pero")], &[]).names_other_than("pero"));
    assert!(map(&[g("a")], &[("demo", &[])]).names_other_than("pero"));
    assert!(map(&[], &[("demo", &[]), ("team", &[(g("eng"), READER)])]).names_other_than("pero"));
    assert!(
        map(
            &[u("pero")],
            &[("demo", &[(u("pero"), MEMBER), (g("pero"), READER)])]
        )
        .names_other_than("pero")
    );
}

#[test]
fn case_30_a_subject_is_a_user_or_a_group_by_name() {
    assert_eq!(Subject::user("alice"), Subject::User("alice".to_owned()));
    assert_eq!(Subject::group("eng"), Subject::Group("eng".to_owned()));

    assert_eq!(Subject::user(String::from("alice")).name(), "alice");
    assert_eq!(Subject::group("eng").name(), "eng");

    assert_eq!(Subject::user("alice").to_string(), "the user alice");
    assert_eq!(Subject::group("eng").to_string(), "the group eng");

    // A user and a group of the same name are different subjects.
    assert_ne!(u("eng"), g("eng"));
    assert_eq!(BTreeSet::from([u("a"), g("a"), u("a")]).len(), 2);
}
