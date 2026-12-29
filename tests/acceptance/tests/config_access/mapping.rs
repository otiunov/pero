//! Cases 37 to 39: the data of this task builds the mapping of 140 (R1 to R3, D9, section 7
//! of the specification).
//!
//! `build` of the helpers is what 300 does, as section 10 of the specification writes it.
//! These tests call the public items of `pero-access`: `AccessMap::new`, the check of the
//! map through `Authorizer`, and identities that the tests build. Nothing is looked up in
//! the system: `root`, `staff` and the other names are texts.

use std::collections::{BTreeMap, BTreeSet};

use pero_access::{AccessMap, Authorizer, Grants, Identity, Subject};
use pero_contracts::api::AccessLevel;

use crate::support::{
    ADMINISTRATOR, MEMBER, READER, SYSTEM, build, built_map, case_folder, has_control, levels,
    levels_in, none, space_name,
};

#[test]
fn case_37_the_example_of_the_specification_builds_the_sample_map_of_140() {
    let case = case_folder();
    case.main("[administrators]\nusers = [\"carol\"]\ngroups = [\"ops\"]\n");
    case.space(
        "team",
        "[access.users]\nalice = \"member\"\n\n[access.groups]\neng = \"reader\"\n\
         leads = \"member\"\n",
    );
    case.space(
        "alice-dev",
        "managed_by = \"api\"\nparent = \"team\"\nschedules_on = false\n\n[access.users]\n\
         alice = \"member\"\n",
    );
    case.space("prod", "[access.groups]\neng = \"reader\"\n");
    case.folder("empty");

    let built = built_map(&case.loaded_config(), &case.loaded_spaces(), &[SYSTEM]);

    let by_hand = AccessMap::new(
        BTreeSet::from([Subject::user("carol"), Subject::group("ops")]),
        BTreeMap::from([
            (
                space_name("team"),
                Grants::from([
                    (Subject::user("alice"), MEMBER),
                    (Subject::group("eng"), READER),
                    (Subject::group("leads"), MEMBER),
                ]),
            ),
            (
                space_name("alice-dev"),
                Grants::from([(Subject::user("alice"), MEMBER)]),
            ),
            (
                space_name("prod"),
                Grants::from([(Subject::group("eng"), READER)]),
            ),
            (space_name("system"), Grants::new()),
            (space_name("empty"), Grants::new()),
        ]),
    );
    match by_hand {
        Ok(by_hand) => assert_eq!(built, by_hand),
        Err(error) => panic!("the map written by hand is refused: {error:?}"),
    }

    // `alice` is a member by her name and a reader through `eng`: the highest counts, and
    // the parent of `alice-dev` gives nobody anything there.
    assert_eq!(
        levels(&built, &Identity::new("alice", ["eng"])),
        levels_in(&[("alice-dev", MEMBER), ("prod", READER), ("team", MEMBER)])
    );
    // An administrator reaches every space, the folder-only one and the system space too.
    assert_eq!(levels(&built, &Identity::new("carol", none())).len(), 5);
    assert!(built.names_other_than("carol"));
}

#[test]
fn case_38_what_a_load_returns_always_builds_a_map() {
    let case = case_folder();
    case.main(concat!(
        "[administrators]\n",
        r#"users = [" carol ", "CORP\\dave", "uid:1000", "root"]"#,
        "\n",
        r#"groups = ['Domain Users', " "]"#,
        "\n",
    ));
    case.space(
        "team",
        concat!(
            "[access.users]\n",
            r#"" alice" = "reader""#,
            "\n",
            r#""first.last" = "member""#,
            "\n",
            "[access.groups]\n",
            r#"'Domain Users' = "reader""#,
            "\n",
            r#"" " = "member""#,
            "\n",
        ),
    );
    case.space("none", "");

    let config = case.loaded_config();
    let spaces = case.loaded_spaces();

    // A walk over every subject and every level of both.
    let mut walked = Vec::new();
    for space in spaces.all() {
        for (subject, level) in space.access() {
            assert!(
                matches!(level, AccessLevel::Reader | AccessLevel::Member),
                "{subject:?} has the level {level:?}"
            );
            walked.push(subject);
        }
    }
    walked.extend(config.administrators());
    for subject in &walked {
        assert!(!subject.name().is_empty(), "{subject:?}");
        assert!(!has_control(subject.name()), "{subject:?}");
    }
    assert_eq!(
        walked.len(),
        10,
        "the four entries of team and the six administrators"
    );

    let built = match build(&config, &spaces, &[SYSTEM]) {
        Ok(built) => built,
        Err(error) => panic!("AccessMap::new refuses the data of a successful load: {error:?}"),
    };
    assert_eq!(built.administrators().len(), 6);
    assert_eq!(built.spaces().len(), 3);

    let system = space_name("system");
    let team = space_name("team");

    // A name with a backslash is an administrator, by its name.
    let dave = levels(&built, &Identity::new("CORP\\dave", none()));
    assert_eq!(dave.get(&system), Some(&ADMINISTRATOR));

    // A group of the administrators counts above the level that a space gives the group.
    let erin = levels(&built, &Identity::new("erin", ["Domain Users"]));
    assert_eq!(erin.get(&team), Some(&ADMINISTRATOR));

    // A group whose name is a single space.
    let fred = levels(&built, &Identity::new("fred", [" "]));
    assert_eq!(fred.len(), 3);

    let first_last = levels(&built, &Identity::new("first.last", none()));
    assert_eq!(first_last.get(&team), Some(&MEMBER));
}

#[test]
fn case_39_a_configuration_that_names_nobody_and_one_that_names_somebody() {
    let case = case_folder();
    case.folder("demo");
    case.space("team", "timezone = \"UTC\"\n");

    // First: neither key.
    let config = case.loaded_config();
    let spaces = case.loaded_spaces();
    assert!(config.administrators().is_empty());
    assert!(spaces.all().iter().all(|space| space.access().is_empty()));

    let built = built_map(&config, &spaces, &[SYSTEM]);
    assert_eq!(built.spaces().len(), 3);
    assert!(!built.names_other_than(""));
    assert!(!built.names_other_than("etl"));

    // The owner of the daemon reaches a space that names nobody, as an administrator.
    let demo = space_name("demo");
    match built.check(&Identity::owner("etl", none()), Some(&demo), MEMBER) {
        Ok(scope) => assert_eq!(scope.level(&demo), Some(ADMINISTRATOR)),
        Err(error) => panic!("the owner is refused in demo: {error:?}"),
    }
    // Nobody else does.
    assert!(levels(&built, &Identity::new("bob", ["staff"])).is_empty());

    // Second: one space names a group.
    case.space("team", "[access.groups]\nstaff = \"reader\"\n");
    let config = case.loaded_config();
    let spaces = case.loaded_spaces();
    assert!(spaces.all().iter().any(|space| !space.access().is_empty()));
    let built = built_map(&config, &spaces, &[]);
    assert!(built.names_other_than(""));

    // Third: the main file names one user, and no space names anybody.
    case.space("team", "");
    case.main("[administrators]\nusers = [\"etl\"]\n");
    let config = case.loaded_config();
    let spaces = case.loaded_spaces();
    assert!(!config.administrators().is_empty());
    let built = built_map(&config, &spaces, &[]);
    assert!(built.names_other_than(""));
    assert!(!built.names_other_than("etl"));
}
