//! Cases 35 to 43: the values of a space file, each with its kind and its place, the order
//! in which the values of one file are checked, and the order of the files (K1, K2, K4 to
//! K8, S7, Q2, Q4, Q5, Z1).

use pero_config::{ConfigError, ValueError, ValueOrigin};
use pero_contracts::NameError;
use pero_contracts::api::ManagedBy;

use crate::support::{
    assert_value, bad_pool_name, bad_secret_name, bad_space_name, bad_var_name, bare_case_folder,
    case_folder, create_folder, faulty_paths, in_file, loaded, names, require_the_zone_database,
    space, write,
};

#[test]
fn case_35_a_mode_is_exactly_folder_or_api() {
    let case = case_folder();

    case.space("dev", "managed_by = \"folder\"\n");
    let spaces = loaded("folder", case.spaces(&[]));
    assert_eq!(space(&spaces, "dev").managed_by(), ManagedBy::Folder);

    case.space("dev", "managed_by = \"api\"\n");
    let spaces = loaded("api", case.spaces(&[]));
    assert_eq!(space(&spaces, "dev").managed_by(), ManagedBy::Api);

    for text in ["API", "git", "", "folder "] {
        case.space("dev", format!("managed_by = \"{text}\"\n"));
        assert_value(
            &format!("managed_by = {text:?}"),
            case.spaces(&[]),
            "managed_by",
            in_file(&case.sf("dev"), 1, 14),
            ValueError::NotAManagementMode {
                value: text.to_owned(),
            },
        );
    }
}

#[test]
fn case_36_a_parent_is_a_space_name_other_than_system_and_the_name_of_the_space_itself() {
    let case = case_folder();
    case.folders(&["prod"]);

    let refused = [
        ("Prod", ValueError::Name(bad_space_name("Prod", 'P', 0))),
        (
            "",
            ValueError::Name(NameError::Empty { what: "space name" }),
        ),
        ("system", ValueError::SystemParent),
        (
            "dev",
            ValueError::OwnParent {
                value: "dev".to_owned(),
            },
        ),
    ];
    for (text, source) in refused {
        case.space("dev", format!("parent = \"{text}\"\n"));
        assert_value(
            &format!("parent = {text:?}"),
            case.spaces(&[]),
            "parent",
            in_file(&case.sf("dev"), 1, 10),
            source,
        );
    }
}

#[test]
fn case_37_the_folder_of_a_space_is_a_path_and_is_kept_as_it_is_written() {
    let case = case_folder();

    for (text, source) in faulty_paths() {
        case.space("prod", format!("folder = \"{text}\"\n"));
        assert_value(
            &format!("folder = \"{text}\""),
            case.spaces(&[]),
            "folder",
            in_file(&case.sf("prod"), 1, 10),
            source,
        );
    }

    // Nothing is resolved, and the folders do not exist.
    for text in ["/srv/repos/prod/", "/srv/./a//b"] {
        case.space("prod", format!("folder = \"{text}\"\n"));
        let spaces = loaded(text, case.spaces(&[]));
        assert_eq!(space(&spaces, "prod").folder(), Some(text));
    }
}

#[test]
fn case_38_the_apps_root_of_a_space_is_a_path_and_is_searched_before_the_main_one() {
    let case = case_folder();

    for (text, source) in faulty_paths() {
        case.space("prod", format!("apps_root = \"{text}\"\n"));
        assert_value(
            &format!("apps_root = \"{text}\""),
            case.spaces(&[]),
            "apps_root",
            in_file(&case.sf("prod"), 1, 13),
            source,
        );
    }

    case.space("prod", "apps_root = \"/srv/prod/apps/\"\n");
    let spaces = loaded("/srv/prod/apps/", case.spaces(&[]));
    assert_eq!(
        space(&spaces, "prod").apps_roots(),
        ["/srv/prod/apps/", "/x/apps"]
    );

    // The main apps root, named by the space too: both entries stay.
    case.space("prod", "apps_root = \"/x/apps\"\n");
    let spaces = loaded("/x/apps", case.spaces(&[]));
    assert_eq!(space(&spaces, "prod").apps_roots(), ["/x/apps", "/x/apps"]);
}

#[test]
fn case_39_the_zone_of_a_space_is_checked_by_its_text_and_must_exist() {
    require_the_zone_database();
    let case = case_folder();
    let place = in_file(&case.sf("prod"), 1, 12);

    case.space("prod", "timezone = \"\"\n");
    assert_value(
        "the empty text",
        case.spaces(&[]),
        "timezone",
        place.clone(),
        ValueError::Empty,
    );

    // The file holds the escape of TOML, and the value holds the tab.
    case.space("prod", "timezone = \"a\\tb\"\n");
    assert_value(
        "a tab",
        case.spaces(&[]),
        "timezone",
        place.clone(),
        ValueError::ControlCharacter {
            value: "a\tb".to_owned(),
        },
    );

    for text in ["Mars/Olympus", "Europe/Berlin ", "+02:00", "Etc/Unknown"] {
        case.space("prod", format!("timezone = \"{text}\"\n"));
        assert_value(
            &format!("timezone = {text:?}"),
            case.spaces(&[]),
            "timezone",
            place.clone(),
            ValueError::UnknownTimeZone {
                value: text.to_owned(),
            },
        );
    }

    for text in ["Europe/Berlin", "UTC", "America/New_York"] {
        case.space("prod", format!("timezone = \"{text}\"\n"));
        let spaces = loaded(text, case.spaces(&[]));
        assert_eq!(space(&spaces, "prod").timezone(), text);
    }
}

/// The value of a `ConfigError::UnknownTimeZone`; any other result fails the test.
fn unknown_daemon_zone<T: std::fmt::Debug>(what: &str, result: Result<T, ConfigError>) -> String {
    match result {
        Err(ConfigError::UnknownTimeZone { value }) => value,
        other => panic!("{what}: expected ConfigError::UnknownTimeZone, got {other:?}"),
    }
}

#[test]
fn case_40_the_zone_of_the_daemon_must_exist_and_is_asked_before_anything_is_listed() {
    require_the_zone_database();
    let case = bare_case_folder();

    case.main("timezone = \"Mars/Olympus\"\n");
    assert_eq!(
        unknown_daemon_zone("Mars/Olympus in the file", case.spaces(&[])),
        "Mars/Olympus"
    );

    case.main("timezone = \"Etc/Unknown\"\n");
    assert_eq!(
        unknown_daemon_zone("Etc/Unknown in the file", case.spaces(&[])),
        "Etc/Unknown"
    );

    case.main("");
    assert_eq!(
        unknown_daemon_zone(
            "Mars/Olympus in the variable",
            case.spaces(&[("PERO_DAEMON_TIMEZONE", "Mars/Olympus")])
        ),
        "Mars/Olympus"
    );

    // With a folder of the space files that cannot be listed: step 1 before step 2.
    write(&case.path("spaces.d"), "");
    case.main("timezone = \"Mars/Olympus\"\n");
    assert_eq!(
        unknown_daemon_zone("Mars/Olympus and a file spaces.d", case.spaces(&[])),
        "Mars/Olympus"
    );
    case.main("timezone = \"Europe/Berlin\"\n");
    match case.spaces(&[]) {
        Err(ConfigError::ReadSpaceFiles { folder, .. }) => {
            assert_eq!(folder, case.text("spaces.d"));
        }
        other => panic!(
            "Europe/Berlin and a file spaces.d: expected ConfigError::ReadSpaceFiles, got {other:?}"
        ),
    }

    // A zone that exists, and nothing else: no space file and no spaces root.
    let case = bare_case_folder();
    case.main("timezone = \"Europe/Berlin\"\n");
    let spaces = loaded("Europe/Berlin", case.spaces(&[]));
    assert!(spaces.all().is_empty());
    assert!(spaces.ignored().is_empty());
}

#[test]
fn case_41_the_three_tables_of_a_space_file_are_checked_as_those_of_the_main_file() {
    let case = case_folder();
    let zero = || ValueError::ZeroTimeout {
        value: "0s".to_owned(),
    };

    // The text, the setting, the line and the column, and the fault.
    let texts = [
        (
            "(a)",
            "[vars]\nregion = \"eu\"\n",
            "vars",
            (2, 1),
            ValueError::EnvName(bad_var_name("region", 'r', 0)),
        ),
        (
            "(b)",
            "[pools]\ndb = 0\n",
            "pools",
            (2, 6),
            ValueError::NotACount {
                value: "0".to_owned(),
            },
        ),
        (
            "(c)",
            "[[notify.recovered]]\nrun = \"a\"\ntimeout = \"0s\"\n",
            "notify",
            (3, 11),
            zero(),
        ),
        // (d) The commands of `failed` are checked before those of `recovered`, which
        // stand first in the file.
        (
            "(d)",
            "[[notify.recovered]]\nrun = \"\"\ntimeout = \"1m\"\n[[notify.failed]]\nrun = \"a\"\ntimeout = \"0s\"\n",
            "notify",
            (6, 11),
            zero(),
        ),
        // (e) `run` before `timeout`.
        (
            "(e)",
            "[[notify.failed]]\ntimeout = \"0s\"\nrun = \"\"\n",
            "notify",
            (3, 7),
            ValueError::Empty,
        ),
        // (f) `workdir` before `timeout`.
        (
            "(f)",
            "[[notify.failed]]\nsecrets = [\"bad\"]\ntimeout = \"0s\"\nworkdir = \"\"\nrun = \"a\"\n",
            "notify",
            (4, 11),
            ValueError::Empty,
        ),
        // (g) `timeout` before `secrets`.
        (
            "(g)",
            "[[notify.failed]]\nsecrets = [\"bad\"]\ntimeout = \"0s\"\nworkdir = \"w\"\nrun = \"a\"\n",
            "notify",
            (3, 11),
            zero(),
        ),
        // (h) `secrets` is the last.
        (
            "(h)",
            "[[notify.failed]]\nsecrets = [\"bad\"]\ntimeout = \"1m\"\nworkdir = \"w\"\nrun = \"a\"\n",
            "notify",
            (2, 12),
            ValueError::EnvName(bad_secret_name("bad", 'b', 0)),
        ),
    ];
    for (what, text, setting, (line, column), source) in texts {
        case.space("prod", text);
        assert_value(
            what,
            case.spaces(&[]),
            setting,
            in_file(&case.sf("prod"), line, column),
            source,
        );
    }
}

/// `Y(run, p, a, zone, apps, folder, parent, mode)` of case 42: a space file of eight
/// lines, whose keys stand in the reverse of the order in which they are checked.
#[allow(
    clippy::too_many_arguments,
    reason = "the eight values of the text Y of test case 42, in its order"
)]
fn y(
    run: &str,
    p: &str,
    a: &str,
    zone: &str,
    apps: &str,
    folder: &str,
    parent: &str,
    mode: &str,
) -> String {
    format!(
        "notify = {{ failed = [{{ run = \"{run}\", timeout = \"1m\" }}] }}\npools = {{ {p} = 1 }}\nvars = {{ {a} = \"x\" }}\ntimezone = \"{zone}\"\napps_root = \"{apps}\"\nfolder = \"{folder}\"\nparent = \"{parent}\"\nmanaged_by = \"{mode}\"\n"
    )
}

#[test]
fn case_42_the_values_of_one_space_file_are_checked_in_the_order_of_the_specification() {
    let case = case_folder();
    case.folders(&["prod"]);
    let sf = case.sf("dev");
    let not_absolute = || ValueError::NotAbsolute {
        value: "rel".to_owned(),
    };

    // The text, the setting, the line and the column, and the fault. From one load to the
    // next the first fault is taken away, so the next one in the order is reported.
    let loads = [
        (
            "(1)",
            y("", "P", "a", "", "rel", "rel", "Prod", "git"),
            "managed_by",
            (8, 14),
            ValueError::NotAManagementMode {
                value: "git".to_owned(),
            },
        ),
        (
            "(2)",
            y("", "P", "a", "", "rel", "rel", "Prod", "folder"),
            "parent",
            (7, 10),
            ValueError::Name(bad_space_name("Prod", 'P', 0)),
        ),
        (
            "(3)",
            y("", "P", "a", "", "rel", "rel", "prod", "folder"),
            "folder",
            (6, 10),
            not_absolute(),
        ),
        (
            "(4)",
            y("", "P", "a", "", "rel", "/srv/a", "prod", "folder"),
            "apps_root",
            (5, 13),
            not_absolute(),
        ),
        (
            "(5)",
            y("", "P", "a", "", "/srv/b", "/srv/a", "prod", "folder"),
            "timezone",
            (4, 12),
            ValueError::Empty,
        ),
        // (6) The text of the zone is accepted, and the zone does not exist.
        (
            "(6)",
            y(
                "",
                "P",
                "a",
                "Mars/Olympus",
                "/srv/b",
                "/srv/a",
                "prod",
                "folder",
            ),
            "timezone",
            (4, 12),
            ValueError::UnknownTimeZone {
                value: "Mars/Olympus".to_owned(),
            },
        ),
        (
            "(7)",
            y("", "P", "a", "UTC", "/srv/b", "/srv/a", "prod", "folder"),
            "vars",
            (3, 10),
            ValueError::EnvName(bad_var_name("a", 'a', 0)),
        ),
        (
            "(8)",
            y("", "P", "A", "UTC", "/srv/b", "/srv/a", "prod", "folder"),
            "pools",
            (2, 11),
            ValueError::Name(bad_pool_name("P", 'P', 0)),
        ),
        (
            "(9)",
            y("", "p", "A", "UTC", "/srv/b", "/srv/a", "prod", "folder"),
            "notify",
            (1, 30),
            ValueError::Empty,
        ),
        // (10) The values are checked before X1: a folder next to the mode `api`.
        (
            "(10)",
            y("", "p", "A", "UTC", "/srv/b", "/srv/a", "prod", "api"),
            "notify",
            (1, 30),
            ValueError::Empty,
        ),
        // (11) X1 before X2: the folder also overlaps the data root.
        (
            "(11)",
            y("x", "p", "A", "UTC", "/srv/b", "/x/data/in", "prod", "api"),
            "folder",
            (6, 10),
            ValueError::FolderOfApiSpace,
        ),
        // (12) X2 before X3: the folder overlaps the socket, and the apps root the data
        // root.
        (
            "(12)",
            y(
                "x",
                "p",
                "A",
                "UTC",
                "/x/data/in",
                "/x/pero.sock/in",
                "prod",
                "folder",
            ),
            "apps_root",
            (5, 13),
            ValueError::OverlapsDataRoot {
                value: "/x/data/in".to_owned(),
                data_root: "/x/data".to_owned(),
            },
        ),
    ];
    for (what, text, setting, (line, column), source) in loads {
        case.space("dev", &text);
        assert_value(
            what,
            case.spaces(&[]),
            setting,
            in_file(&sf, line, column),
            source,
        );
    }

    // (13) Nothing is left.
    case.space(
        "dev",
        y("x", "p", "A", "UTC", "/srv/b", "/srv/a", "prod", "folder"),
    );
    let spaces = loaded("(13)", case.spaces(&[]));
    assert_eq!(names(&spaces), ["dev", "prod"]);
}

/// `BAD` of case 43: a space file with one value that is refused, at line 1, column 14.
const BAD: &str = "managed_by = \"git\"\n";

/// The file of a `ConfigError::Value` whose place is line 1, column 14 of a file; any
/// other result fails the test.
fn refused_mode<T: std::fmt::Debug>(what: &str, result: Result<T, ConfigError>) -> String {
    match result {
        Err(ConfigError::Value {
            setting: "managed_by",
            origin:
                ValueOrigin::File {
                    file,
                    line: 1,
                    column: 14,
                },
            ..
        }) => file,
        other => panic!(
            "{what}: expected ConfigError::Value for managed_by at line 1, column 14, got {other:?}"
        ),
    }
}

#[test]
fn case_43_the_space_files_are_read_in_the_byte_order_of_their_names() {
    // (a) The name is the name without `.toml`: `a` comes before `a-b`, although the file
    // name `a-b.toml` comes before `a.toml`.
    let case = case_folder();
    case.space("a-b", "timezon = 1\n");
    case.space("a", BAD);
    assert_eq!(refused_mode("(a)", case.spaces(&[])), case.sf("a"));

    // (b) A capital letter comes before every small one.
    let case = case_folder();
    case.space("Zeta", "");
    case.space("alpha", BAD);
    match case.spaces(&[]) {
        Err(ConfigError::SpaceFileName { file, .. }) => assert_eq!(file, case.sf("Zeta")),
        other => panic!("(b): expected ConfigError::SpaceFileName, got {other:?}"),
    }

    // (c) The value of the first file comes before the kind of the second.
    let case = case_folder();
    create_folder(&case.path("spaces.d/b.toml"));
    case.space("a", BAD);
    assert_eq!(refused_mode("(c), first", case.spaces(&[])), case.sf("a"));
    case.space("a", "");
    match case.spaces(&[]) {
        Err(ConfigError::NotAFile { file }) => assert_eq!(file, case.sf("b")),
        other => panic!("(c), second: expected ConfigError::NotAFile, got {other:?}"),
    }

    // (d) The name of the first file comes before the value of the second, and the value
    // of a file before the name of a later one.
    let case = case_folder();
    case.space("system", "");
    case.space("zz", BAD);
    match case.spaces(&[]) {
        Err(ConfigError::ReservedSpace { file }) => assert_eq!(file, case.sf("system")),
        other => panic!("(d), first: expected ConfigError::ReservedSpace, got {other:?}"),
    }
    case.space("a", BAD);
    assert_eq!(refused_mode("(d), second", case.spaces(&[])), case.sf("a"));
}
