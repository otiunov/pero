//! Cases 48 to 57: the spaces root, which of its entries are spaces, which are passed over
//! and which are reported as ignored (N1 to N6, Q4, Z1).

use std::io::ErrorKind;

use pero_config::{ConfigError, IgnoredReason};
use pero_contracts::api::ManagedBy;

use crate::support::{
    bare_case_folder, case_folder, create_folder, link, loaded, names, space, space_name,
    value_error, write,
};

#[test]
fn case_48_a_folder_of_the_spaces_root_is_a_space_and_other_entries_are_passed_over() {
    let case = case_folder();
    case.folders(&["prod", "dev", ".git", ".hidden"]);
    write(&case.path("spaces/README.md"), "x");
    write(&case.path("spaces/notes"), "x");

    let spaces = loaded("two folders", case.spaces(&[]));
    assert_eq!(names(&spaces), ["dev", "prod"]);
    assert!(spaces.ignored().is_empty());
}

#[test]
fn case_49_a_folder_that_cannot_be_a_space_is_ignored_and_listed_with_its_reason() {
    let case = case_folder();
    case.folders(&["Docs", "my team", "a.b", "prod", "system"]);

    let spaces = loaded("five folders", case.spaces(&[]));
    assert_eq!(names(&spaces), ["prod"]);
    // In the byte order of the paths: a capital letter before every small one.
    assert_eq!(
        spaces.ignored(),
        [
            case.ignored("Docs", IgnoredReason::InvalidName),
            case.ignored("a.b", IgnoredReason::InvalidName),
            case.ignored("my team", IgnoredReason::InvalidName),
            case.ignored("system", IgnoredReason::Reserved),
        ]
    );
}

#[test]
fn case_50_a_folder_named_system_makes_no_space() {
    let case = case_folder();
    case.folders(&["system"]);

    let spaces = loaded("the folder system", case.spaces(&[]));
    assert!(spaces.all().is_empty());
    assert_eq!(
        spaces.ignored(),
        [case.ignored("system", IgnoredReason::Reserved)]
    );
    assert!(spaces.get(&space_name("system")).is_none());
}

#[test]
fn case_51_a_link_is_followed_and_one_that_leads_nowhere_is_ignored() {
    let case = case_folder();
    create_folder(&case.path("elsewhere/repo"));
    write(&case.path("elsewhere/file.txt"), "x");
    link(&case.path("elsewhere/repo"), &case.path("spaces/linked"));
    link(&case.path("nowhere"), &case.path("spaces/broken"));
    link(
        &case.path("elsewhere/file.txt"),
        &case.path("spaces/filelink"),
    );

    let spaces = loaded("three links", case.spaces(&[]));
    assert_eq!(names(&spaces), ["linked"]);
    // The folder of the space is the path of the link: nothing is resolved.
    assert_eq!(
        space(&spaces, "linked").folder(),
        Some(case.text("spaces/linked").as_str())
    );
    // The link to a file is passed over, as a file is.
    assert_eq!(
        spaces.ignored(),
        [case.ignored("broken", IgnoredReason::Unreadable)]
    );
}

#[test]
fn case_52_a_space_with_a_file_and_a_folder_is_one_space() {
    let case = case_folder();
    case.space("prod", "schedules_on = false\n");
    case.folders(&["prod"]);

    let spaces = loaded("a file and a folder", case.spaces(&[]));
    assert_eq!(names(&spaces), ["prod"]);
    assert_eq!(spaces.all().len(), 1);
    let prod = space(&spaces, "prod");
    assert_eq!(prod.file(), Some(case.sf("prod").as_str()));
    assert_eq!(prod.folder(), Some(case.text("spaces/prod").as_str()));
    assert!(spaces.ignored().is_empty());
}

#[test]
fn case_53_a_folder_with_the_name_of_an_api_managed_space_is_ignored() {
    let case = case_folder();
    case.space("dev", "managed_by = \"api\"\n");
    case.folders(&["dev", "prod"]);

    let spaces = loaded("an API-managed space with a folder", case.spaces(&[]));
    assert_eq!(names(&spaces), ["dev", "prod"]);
    assert_eq!(space(&spaces, "dev").folder(), None);
    assert_eq!(
        spaces.ignored(),
        [case.ignored("dev", IgnoredReason::ApiManaged)]
    );
}

#[test]
fn case_54_a_folder_with_the_name_of_a_space_that_names_another_folder_is_ignored() {
    // A folder outside the spaces root.
    let case = case_folder();
    case.folders(&["prod"]);
    case.space("prod", "folder = \"/srv/repos/prod\"\n");
    let spaces = loaded("/srv/repos/prod", case.spaces(&[]));
    assert_eq!(space(&spaces, "prod").folder(), Some("/srv/repos/prod"));
    assert_eq!(
        spaces.ignored(),
        [case.ignored("prod", IgnoredReason::ExplicitFolder)]
    );

    // Four spellings of the path of the entry, whose components are those of the entry:
    // the folder is the folder of the space.
    for spelling in [
        "{t}/spaces/prod/",
        "{t}/spaces/./prod",
        "{t}//spaces/prod",
        "{t}/spaces/prod//",
    ] {
        let case = case_folder();
        case.folders(&["prod"]);
        let value = spelling.replace("{t}", case.t());
        case.space("prod", format!("folder = '{value}'\n"));
        let spaces = loaded(spelling, case.spaces(&[]));
        assert_eq!(
            space(&spaces, "prod").folder(),
            Some(value.as_str()),
            "{spelling}"
        );
        assert!(spaces.ignored().is_empty(), "{spelling}");
    }

    // Three paths with other components: a folder below the entry, the spaces root, and a
    // name in other letters, which is another text whatever the volume does with it.
    for spelling in ["{t}/spaces/prod/x", "{t}/spaces", "{t}/spaces/Prod"] {
        let case = case_folder();
        case.folders(&["prod"]);
        let value = spelling.replace("{t}", case.t());
        case.space("prod", format!("folder = '{value}'\n"));
        let spaces = loaded(spelling, case.spaces(&[]));
        assert_eq!(
            space(&spaces, "prod").folder(),
            Some(value.as_str()),
            "{spelling}"
        );
        assert_eq!(
            spaces.ignored(),
            [case.ignored("prod", IgnoredReason::ExplicitFolder)],
            "{spelling}"
        );
    }
}

#[test]
fn case_55_the_path_of_a_folder_is_the_spaces_root_without_the_slashes_at_its_end() {
    let case = case_folder();
    case.folders(&["prod", "Docs"]);
    case.space("solo", "");
    let root = format!("{}/spaces//", case.t());

    let spaces = loaded(
        "a spaces root with two slashes at its end",
        case.spaces(&[("PERO_DAEMON_SPACES_ROOT", root.as_str())]),
    );
    assert_eq!(
        space(&spaces, "prod").folder(),
        Some(case.text("spaces/prod").as_str())
    );
    assert_eq!(
        space(&spaces, "solo").folder(),
        Some(case.text("spaces/solo").as_str())
    );
    assert_eq!(
        spaces.ignored(),
        [case.ignored("Docs", IgnoredReason::InvalidName)]
    );
    assert_eq!(spaces.ignored()[0].path, case.text("spaces/Docs"));
}

#[test]
fn case_56_a_spaces_root_that_does_not_exist_gives_no_folder_and_is_no_error() {
    let case = bare_case_folder();
    assert!(!case.path("spaces").exists());

    let none = loaded("no spaces root", case.spaces(&[]));
    assert!(none.all().is_empty());
    assert!(none.ignored().is_empty());

    // The spaces of the space files exist without it.
    case.space("dev", "managed_by = \"api\"\n");
    case.space("f", "");
    let spaces = loaded("no spaces root and two space files", case.spaces(&[]));
    assert_eq!(names(&spaces), ["dev", "f"]);
    let f = space(&spaces, "f");
    assert_eq!(f.folder(), Some(case.text("spaces/f").as_str()));
    assert_eq!(f.managed_by(), ManagedBy::Folder);
}

#[test]
fn case_57_a_spaces_root_that_is_a_file_cannot_be_listed() {
    let case = bare_case_folder();
    write(&case.path("spaces"), "");

    match case.spaces(&[]) {
        Err(ConfigError::ReadSpacesRoot { path, source }) => {
            assert_eq!(path, case.text("spaces"));
            assert_eq!(source.kind(), ErrorKind::NotADirectory);
        }
        other => panic!("expected ConfigError::ReadSpacesRoot, got {other:?}"),
    }

    // Step 4 before step 5: the parent of `dev` names no space.
    case.space("dev", "parent = \"nope\"\n");
    match case.spaces(&[]) {
        Err(ConfigError::ReadSpacesRoot { path, .. }) => assert_eq!(path, case.text("spaces")),
        other => panic!(
            "with a parent that names no space: expected ConfigError::ReadSpacesRoot, got {other:?}"
        ),
    }

    // Step 3 before step 4: a value of a space file.
    case.space("zz", "managed_by = \"git\"\n");
    let (setting, _origin, _source) = value_error("with a value that is refused", case.spaces(&[]));
    assert_eq!(setting, "managed_by");
}
