//! Cases 9 to 20: the key `secrets_file` of a space file, the checks of its path and their
//! order (specification, K1 to K5, D1 to D4).

use pero_config::{ConfigError, ValueError};

use crate::support::{
    assert_file, assert_value, case_folder, create_folder, in_file, loaded, space, tree,
    unknown_field, value_error,
};

/// A space file with the one line `secrets_file = "<value>"`.
fn double_quoted(value: &str) -> String {
    format!("secrets_file = \"{value}\"\n")
}

#[test]
fn case_09_the_key_is_kept_as_written_and_the_load_does_not_look_at_the_file() {
    let case = case_folder();
    case.space("prod", double_quoted("/etc/pero/secrets//prod.env"));
    case.space("dev", "parent = \"prod\"\n");
    case.space(
        "api",
        "managed_by = \"api\"\nsecrets_file = \"/s/api.env\"\n",
    );
    create_folder(&case.path("spaces/other"));

    let before = tree(case.root());
    let spaces = loaded("case 9", case.spaces(&[]));
    assert_eq!(tree(case.root()), before, "the load changed the tree");

    // As written, with the repeated `/`; also for a space that is managed through the API.
    assert_eq!(
        space(&spaces, "prod").secrets_file(),
        Some("/etc/pero/secrets//prod.env")
    );
    // A child does not get the path of its parent.
    assert_eq!(space(&spaces, "dev").secrets_file(), None);
    assert_eq!(space(&spaces, "api").secrets_file(), Some("/s/api.env"));
    // A space without a space file.
    assert_eq!(space(&spaces, "other").secrets_file(), None);
}

#[test]
fn case_10_two_spaces_that_differ_only_in_the_secrets_file_are_not_equal() {
    let case = case_folder();
    case.space("prod", double_quoted("/etc/pero/secrets//prod.env"));
    case.space("dev", "parent = \"prod\"\n");
    case.space(
        "api",
        "managed_by = \"api\"\nsecrets_file = \"/s/api.env\"\n",
    );
    create_folder(&case.path("spaces/other"));

    let a = loaded("a", case.spaces(&[]));
    let b = loaded("b", case.spaces(&[]));

    case.space("prod", double_quoted("/etc/pero/secrets/prod.env"));
    let c = loaded("c", case.spaces(&[]));

    case.space("prod", "");
    let d = loaded("d", case.spaces(&[]));

    assert_eq!(a, b);
    assert_ne!(a, c, "another path of the secrets file");
    assert_ne!(a, d, "no secrets file");
    assert_ne!(space(&a, "prod"), space(&c, "prod"));
    assert_ne!(space(&a, "prod"), space(&d, "prod"));
}

#[test]
fn case_11_a_value_that_is_no_path_is_refused_at_the_place_of_the_value() {
    let rows: [(&str, ValueError); 5] = [
        ("", ValueError::Empty),
        // The backslash is in the file, as TOML has it, so the value holds a tab.
        (
            "/a\\tb",
            ValueError::ControlCharacter {
                value: "/a\tb".to_owned(),
            },
        ),
        (
            "secrets/prod.env",
            ValueError::NotAbsolute {
                value: "secrets/prod.env".to_owned(),
            },
        ),
        (
            "~/prod.env",
            ValueError::NotAbsolute {
                value: "~/prod.env".to_owned(),
            },
        ),
        (
            "/e/../prod.env",
            ValueError::ParentComponent {
                value: "/e/../prod.env".to_owned(),
            },
        ),
    ];
    for (written, source) in rows {
        let case = case_folder();
        case.space("prod", double_quoted(written));
        assert_value(
            &format!("case 11, the value {written:?}"),
            case.spaces(&[]),
            in_file(&case.sf("prod"), 1, 16),
            source,
        );
    }
}

#[test]
fn case_12_a_value_of_another_toml_type_is_a_fault_of_the_file_at_the_value() {
    for line in [
        "secrets_file = 5\n",
        "secrets_file = [\"/a\"]\n",
        "secrets_file = true\n",
    ] {
        let case = case_folder();
        case.space("prod", line);
        assert_file(
            &format!("case 12, the line {line:?}"),
            case.spaces(&[]),
            &case.sf("prod"),
            1,
            16,
            None,
        );
    }
}

#[test]
fn case_13_the_main_file_and_the_environment_name_no_secrets_file() {
    // (a) The key in the main file, for the load of the daemon.
    let case = case_folder();
    case.main("secrets_file = \"/e/all.env\"\n");
    assert_file(
        "case 13 (a)",
        case.config(&[]),
        &case.mf(),
        1,
        1,
        Some(&unknown_field("secrets_file")),
    );

    // (b) The variable.
    let case = case_folder();
    match case.config(&[("PERO_DAEMON_SECRETS_FILE", "/e/all.env")]) {
        Err(ConfigError::UnknownVariable { variable }) => {
            assert_eq!(variable, "PERO_DAEMON_SECRETS_FILE");
        }
        other => panic!("case 13 (b): expected ConfigError::UnknownVariable, got {other:?}"),
    }

    // (c) The key in the main file, for the load of the clients.
    let case = case_folder();
    case.main("secrets_file = \"/e/all.env\"\n");
    assert_file(
        "case 13 (c)",
        case.client(&[("HOME", "/home/alice")]),
        &case.mf(),
        1,
        1,
        Some(&unknown_field("secrets_file")),
    );
}

#[test]
fn case_14_no_other_spelling_is_a_key_of_a_space_file() {
    for key in ["secret_file", "SECRETS_FILE"] {
        let case = case_folder();
        case.space("prod", format!("{key} = \"/e/x.env\"\n"));
        assert_file(
            &format!("case 14, the key {key}"),
            case.spaces(&[]),
            &case.sf("prod"),
            1,
            1,
            Some(&unknown_field(key)),
        );
    }
}

#[test]
fn case_15_a_secrets_file_may_not_overlap_the_data_root() {
    for value in [
        "/x/data",
        "/x/data/",
        "/x/data/secrets/prod.env",
        "/x",
        "/",
        "/x//data/./prod.env",
    ] {
        let case = case_folder();
        case.space("prod", double_quoted(value));
        assert_value(
            &format!("case 15, the value {value:?}"),
            case.spaces(&[]),
            in_file(&case.sf("prod"), 1, 16),
            ValueError::OverlapsDataRoot {
                value: value.to_owned(),
                data_root: "/x/data".to_owned(),
            },
        );
    }

    for value in [
        "/x/data2/prod.env",
        "/x/dat",
        "/y/x/data/prod.env",
        "/x/apps/prod.env",
        "/x/secrets.env",
    ] {
        let case = case_folder();
        case.space("prod", double_quoted(value));
        let spaces = loaded(&format!("case 15, the value {value:?}"), case.spaces(&[]));
        assert_eq!(space(&spaces, "prod").secrets_file(), Some(value));
    }
}

#[test]
fn case_16_a_secrets_file_may_not_overlap_the_socket() {
    let socket = [("PERO_DAEMON_SOCKET", "/run/pero/pero.sock")];

    for value in [
        "/run/pero/pero.sock",
        "/run/pero/pero.sock/prod.env",
        "/run/pero",
        "/run",
    ] {
        let case = case_folder();
        case.space("prod", double_quoted(value));
        assert_value(
            &format!("case 16, the value {value:?}"),
            case.spaces(&socket),
            in_file(&case.sf("prod"), 1, 16),
            ValueError::SecretsFileOverlapsSocket {
                value: value.to_owned(),
                socket: "/run/pero/pero.sock".to_owned(),
            },
        );
    }

    for value in ["/run/pero/prod.env", "/run/pero2", "/run/pero/pero.sock2"] {
        let case = case_folder();
        case.space("prod", double_quoted(value));
        let spaces = loaded(
            &format!("case 16, the value {value:?}"),
            case.spaces(&socket),
        );
        assert_eq!(space(&spaces, "prod").secrets_file(), Some(value));
    }
}

#[test]
fn case_17_a_secrets_file_lies_outside_the_spaces_root() {
    for below in [
        "/spaces",
        "/spaces/prod/.env",
        "/spaces/secrets.env",
        "",
        "//spaces/./x.env",
    ] {
        let case = case_folder();
        let value = format!("{}{below}", case.t());
        case.names_file("prod", &value, "");
        assert_value(
            &format!("case 17, the value <t>{below}"),
            case.spaces(&[]),
            in_file(&case.sf("prod"), 1, 16),
            ValueError::SecretsFileInSpacesRoot {
                value: value.clone(),
                spaces_root: case.text("spaces"),
            },
        );
    }

    for below in [
        "/spaces2/prod.env",
        "/secrets/prod.env",
        "/spaces.d/prod.env",
    ] {
        let case = case_folder();
        let value = format!("{}{below}", case.t());
        case.names_file("prod", &value, "");
        let spaces = loaded(&format!("case 17, the value <t>{below}"), case.spaces(&[]));
        assert_eq!(space(&spaces, "prod").secrets_file(), Some(value.as_str()));
    }
}

#[test]
fn case_18_a_secrets_file_lies_outside_the_folder_of_its_space() {
    // (a) The folder first.
    for value in [
        "/srv/repos/prod",
        "/srv/repos/prod/.env",
        "/srv/repos/prod/conf/secrets.env",
        "/srv/repos",
        "/srv",
    ] {
        let case = case_folder();
        case.space(
            "prod",
            format!("folder = \"/srv/repos/prod\"\nsecrets_file = \"{value}\"\n"),
        );
        assert_value(
            &format!("case 18 (a), the value {value:?}"),
            case.spaces(&[]),
            in_file(&case.sf("prod"), 2, 16),
            ValueError::SecretsFileInFolder {
                value: value.to_owned(),
                folder: "/srv/repos/prod".to_owned(),
            },
        );
    }

    // (b) The two lines in the other order.
    for value in [
        "/srv/repos/prod2/.env",
        "/srv/repos/other/.env",
        "/srv/secrets/prod.env",
    ] {
        let case = case_folder();
        case.space(
            "prod",
            format!("secrets_file = \"{value}\"\nfolder = \"/srv/repos/prod\"\n"),
        );
        let spaces = loaded(
            &format!("case 18 (b), the value {value:?}"),
            case.spaces(&[]),
        );
        assert_eq!(space(&spaces, "prod").secrets_file(), Some(value));
    }
}

#[test]
fn case_19_the_apps_roots_and_the_folders_of_other_spaces_are_not_compared() {
    let case = case_folder();
    case.space(
        "prod",
        "apps_root = \"/srv/prod/apps\"\nsecrets_file = \"/srv/prod/apps/.env\"\n",
    );
    case.space(
        "dev",
        "folder = \"/srv/repos/dev\"\nsecrets_file = \"/x/apps/dev.env\"\n",
    );
    case.space("other", "secrets_file = \"/srv/repos/dev/.env\"\n");

    let spaces = loaded("case 19", case.spaces(&[]));
    assert_eq!(
        space(&spaces, "prod").secrets_file(),
        Some("/srv/prod/apps/.env")
    );
    assert_eq!(
        space(&spaces, "dev").secrets_file(),
        Some("/x/apps/dev.env")
    );
    assert_eq!(
        space(&spaces, "other").secrets_file(),
        Some("/srv/repos/dev/.env")
    );
}

#[test]
fn case_20_the_faults_of_a_space_file_are_reported_in_the_order_of_the_specification() {
    // (a) to (e): a fault of 131 S7 in the same file comes first.
    let earlier: [(&str, &str, &str); 5] = [
        ("(a)", "folder = \"/x/data/f\"\n", "folder"),
        ("(b)", "apps_root = \"/x/pero.sock\"\n", "apps_root"),
        (
            "(c)",
            "managed_by = \"api\"\nfolder = \"/srv/x\"\n",
            "folder",
        ),
        ("(d)", "timezone = \"Mars/Olympus\"\n", "timezone"),
        ("(e)", "[vars]\nbad = \"x\"\n", "vars"),
    ];
    for (part, more, setting) in earlier {
        let case = case_folder();
        case.space("prod", format!("secrets_file = \"rel\"\n{more}"));
        let (found, _, _) = value_error(&format!("case 20 {part}"), case.spaces(&[]));
        assert_eq!(found, setting, "case 20 {part}: the setting");
    }

    // (f) The checks of the path come before the overlaps.
    let case = case_folder();
    case.space("prod", double_quoted("/x/data/../s.env"));
    assert_value(
        "case 20 (f)",
        case.spaces(&[]),
        in_file(&case.sf("prod"), 1, 16),
        ValueError::ParentComponent {
            value: "/x/data/../s.env".to_owned(),
        },
    );

    // (g) The four overlaps, in their order: the data root, the socket, the spaces root, the
    // folder of the space. The file is the same four times; the roots move away one by one.
    let case = case_folder();
    case.space("prod", "folder = \"/all/repo\"\nsecrets_file = \"/all\"\n");
    let place = in_file(&case.sf("prod"), 2, 16);
    let roots = |data_root: &'static str, socket: &'static str, spaces_root: &'static str| {
        [
            ("PERO_DAEMON_DATA_ROOT", data_root),
            ("PERO_DAEMON_SOCKET", socket),
            ("PERO_DAEMON_SPACES_ROOT", spaces_root),
        ]
    };
    assert_value(
        "case 20 (g) 1",
        case.spaces(&roots("/all/data", "/all/pero.sock", "/all/spaces")),
        place.clone(),
        ValueError::OverlapsDataRoot {
            value: "/all".to_owned(),
            data_root: "/all/data".to_owned(),
        },
    );
    assert_value(
        "case 20 (g) 2",
        case.spaces(&roots("/other/data", "/all/pero.sock", "/all/spaces")),
        place.clone(),
        ValueError::SecretsFileOverlapsSocket {
            value: "/all".to_owned(),
            socket: "/all/pero.sock".to_owned(),
        },
    );
    assert_value(
        "case 20 (g) 3",
        case.spaces(&roots("/other/data", "/other/pero.sock", "/all/spaces")),
        place.clone(),
        ValueError::SecretsFileInSpacesRoot {
            value: "/all".to_owned(),
            spaces_root: "/all/spaces".to_owned(),
        },
    );
    assert_value(
        "case 20 (g) 4",
        case.spaces(&roots("/other/data", "/other/pero.sock", "/other/spaces")),
        place,
        ValueError::SecretsFileInFolder {
            value: "/all".to_owned(),
            folder: "/all/repo".to_owned(),
        },
    );

    // (h) The parents are looked at later.
    let case = case_folder();
    case.space("prod", "parent = \"nope\"\nsecrets_file = \"rel\"\n");
    assert_value(
        "case 20 (h)",
        case.spaces(&[]),
        in_file(&case.sf("prod"), 2, 16),
        ValueError::NotAbsolute {
            value: "rel".to_owned(),
        },
    );
}
