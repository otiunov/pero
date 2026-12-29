//! Cases 44 to 47: the paths that a space file names, against the management mode, the data
//! root and the socket, and what is not compared (X1 to X4, Q4, Q5, Z2).

use pero_config::ValueError;

use crate::support::{assert_value, case_folder, in_file, loaded, space};

/// The column of the value of a key in a text of the form `<key> = "<value>"`.
fn column_of(key: &str) -> usize {
    key.len() + 4
}

#[test]
fn case_44_a_space_that_is_managed_through_the_api_has_no_folder_and_may_have_an_apps_root() {
    let case = case_folder();
    let sf = case.sf("dev");

    case.space("dev", "managed_by = \"api\"\nfolder = \"/srv/x\"\n");
    assert_value(
        "the mode before the folder",
        case.spaces(&[]),
        "folder",
        in_file(&sf, 2, 10),
        ValueError::FolderOfApiSpace,
    );

    case.space("dev", "folder = \"/srv/x\"\nmanaged_by = \"api\"\n");
    assert_value(
        "the folder before the mode",
        case.spaces(&[]),
        "folder",
        in_file(&sf, 1, 10),
        ValueError::FolderOfApiSpace,
    );

    case.space(
        "dev",
        "managed_by = \"api\"\napps_root = \"/srv/dev/apps\"\n",
    );
    let spaces = loaded("an apps root", case.spaces(&[]));
    let dev = space(&spaces, "dev");
    assert_eq!(dev.folder(), None);
    assert_eq!(dev.apps_roots(), ["/srv/dev/apps", "/x/apps"]);
}

#[test]
fn case_45_the_folder_and_the_apps_root_of_a_space_may_not_overlap_the_data_root() {
    // The data root of every load is `/x/data`.
    let case = case_folder();
    let sf = case.sf("prod");

    for key in ["folder", "apps_root"] {
        // The data root itself, a folder inside it and a folder around it, compared by
        // their components.
        for value in [
            "/x/data",
            "/x/data/",
            "/x/data/sub",
            "/x",
            "/",
            "/x//data/./sub",
        ] {
            case.space("prod", format!("{key} = \"{value}\"\n"));
            assert_value(
                &format!("{key} = {value:?}"),
                case.spaces(&[]),
                key,
                in_file(&sf, 1, column_of(key)),
                ValueError::OverlapsDataRoot {
                    value: value.to_owned(),
                    data_root: "/x/data".to_owned(),
                },
            );
        }

        // A name that only starts like the data root, and a path that only ends like it.
        for value in ["/x/data2", "/x/dat", "/y/x/data"] {
            case.space("prod", format!("{key} = \"{value}\"\n"));
            loaded(&format!("{key} = {value:?}"), case.spaces(&[]));
        }
    }

    // Both overlap: the folder is reported, although the apps root stands first.
    case.space(
        "prod",
        "apps_root = \"/x/data/a\"\nfolder = \"/x/data/f\"\n",
    );
    assert_value(
        "both overlap",
        case.spaces(&[]),
        "folder",
        in_file(&sf, 2, 10),
        ValueError::OverlapsDataRoot {
            value: "/x/data/f".to_owned(),
            data_root: "/x/data".to_owned(),
        },
    );
}

#[test]
fn case_46_the_socket_may_not_be_the_folder_or_the_apps_root_of_a_space_hold_it_or_lie_in_it() {
    let case = case_folder();
    let sf = case.sf("prod");
    let socket = [("PERO_DAEMON_SOCKET", "/run/pero/pero.sock")];

    for key in ["folder", "apps_root"] {
        // The socket itself, a path that the socket holds, and two folders around it.
        for value in [
            "/run/pero/pero.sock",
            "/run/pero/pero.sock/in",
            "/run/pero",
            "/run",
        ] {
            case.space("prod", format!("{key} = \"{value}\"\n"));
            assert_value(
                &format!("{key} = {value:?}"),
                case.spaces(&socket),
                key,
                in_file(&sf, 1, column_of(key)),
                ValueError::OverlapsSocket {
                    value: value.to_owned(),
                    socket: "/run/pero/pero.sock".to_owned(),
                },
            );
        }

        for value in ["/run/pero2", "/run/pero/other"] {
            case.space("prod", format!("{key} = \"{value}\"\n"));
            loaded(&format!("{key} = {value:?}"), case.spaces(&socket));
        }
    }

    // X2 before X3: the data root for the apps root comes before the socket for the folder.
    case.space(
        "prod",
        "folder = \"/run/pero\"\napps_root = \"/x/data/a\"\n",
    );
    assert_value(
        "the folder and the socket, the apps root and the data root",
        case.spaces(&socket),
        "apps_root",
        in_file(&sf, 2, 13),
        ValueError::OverlapsDataRoot {
            value: "/x/data/a".to_owned(),
            data_root: "/x/data".to_owned(),
        },
    );

    // Both overlap the socket: the folder is reported, although the apps root stands first.
    case.space("prod", "apps_root = \"/run\"\nfolder = \"/run/pero\"\n");
    assert_value(
        "both overlap the socket",
        case.spaces(&socket),
        "folder",
        in_file(&sf, 2, 10),
        ValueError::OverlapsSocket {
            value: "/run/pero".to_owned(),
            socket: "/run/pero/pero.sock".to_owned(),
        },
    );
}

#[test]
fn case_47_the_paths_of_a_space_file_are_compared_with_nothing_else() {
    let case = case_folder();
    let t = case.t();

    // The spaces root itself, and an apps root inside it.
    case.space(
        "a",
        format!("folder = '{t}/spaces'\napps_root = '{t}/spaces/apps'\n"),
    );
    // A folder two levels below the spaces root, and the main apps root.
    case.space(
        "b",
        format!("folder = '{t}/spaces/teams/b'\napps_root = '/x/apps'\n"),
    );
    // Two spaces with one folder, which is also the apps root of both and the main one.
    for name in ["c", "d"] {
        case.space(name, "folder = '/x/apps'\napps_root = '/x/apps'\n");
    }

    let spaces = loaded("four spaces", case.spaces(&[]));
    assert!(spaces.ignored().is_empty());
    assert_eq!(
        space(&spaces, "a").folder(),
        Some(format!("{t}/spaces").as_str())
    );
    assert_eq!(
        space(&spaces, "b").folder(),
        Some(format!("{t}/spaces/teams/b").as_str())
    );
    assert_eq!(space(&spaces, "c").folder(), Some("/x/apps"));
    assert_eq!(space(&spaces, "c").folder(), space(&spaces, "d").folder());
}
