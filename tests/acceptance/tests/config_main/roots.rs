//! Cases 40 to 43: the data root against the two other roots (O1 to O4, V2). Cases 68 and 69,
//! in `iteration2.rs`, have the socket against the roots.

use std::fs;
use std::os::unix::fs::symlink;

use pero_config::{ClientConfig, Config, ConfigError, ValueError};

use crate::support::{HOME, at, env, in_variable, roots_env, temp, text_of, value_error, with};

/// The parts of a `ConfigError::Overlap`: the data root, the setting and its path. Any other
/// result fails the test.
fn overlap(result: Result<Config, ConfigError>, what: &str) -> (String, &'static str, String) {
    match result {
        Err(ConfigError::Overlap {
            data_root,
            setting,
            path,
        }) => (data_root, setting, path),
        other => panic!("{what}: expected ConfigError::Overlap, got {other:?}"),
    }
}

#[test]
fn case_40_a_data_root_that_overlaps_another_root_is_refused() {
    // The data root, the spaces root, the apps root, and the setting that is reported.
    let cases = [
        ("/srv/pero", "/srv/pero/spaces", "/apps", "spaces_root"),
        ("/srv/pero", "/srv/pero", "/apps", "spaces_root"),
        (
            "/srv/pero/spaces/data",
            "/srv/pero/spaces",
            "/apps",
            "spaces_root",
        ),
        ("/srv/pero", "/spaces", "/srv/pero/apps", "apps_root"),
        ("/srv/pero/", "/spaces", "/srv//pero/.", "apps_root"),
        ("/srv/apps/data", "/spaces", "/srv/apps", "apps_root"),
        (
            "/srv/pero",
            "/srv/pero/spaces",
            "/srv/pero/apps",
            "spaces_root",
        ),
        ("/", "/spaces", "/apps", "spaces_root"),
        ("/data", "/", "/apps", "spaces_root"),
    ];
    for (data, spaces, apps, expected) in cases {
        let what = format!("at({data:?}, {spaces:?}, {apps:?})");
        let (data_root, setting, path) = overlap(at(data, spaces, apps), &what);
        assert_eq!(setting, expected, "{what}");
        // The error keeps both texts as they were given.
        assert_eq!(data_root, data, "{what}");
        let given = match expected {
            "spaces_root" => spaces,
            _ => apps,
        };
        assert_eq!(path, given, "{what}");
    }

    let first = at("/srv/pero", "/srv/pero/spaces", "/apps").unwrap_err();
    assert_eq!(
        first.to_string(),
        "the data root /srv/pero and the folder /srv/pero/spaces of the setting spaces_root overlap: neither may be the other or lie inside it"
    );
    let (data_root, _setting, path) = overlap(Err(first), "the first load");
    assert_eq!(data_root, "/srv/pero");
    assert_eq!(path, "/srv/pero/spaces");

    let (data_root, _setting, path) = overlap(
        at("/srv/pero/", "/spaces", "/srv//pero/."),
        "the fifth load",
    );
    assert_eq!(data_root, "/srv/pero/");
    assert_eq!(path, "/srv//pero/.");

    // With the other roots at their defaults.
    let around = Config::load(
        None,
        &env(&[HOME, ("PERO_DAEMON_DATA_ROOT", "/home/alice/.pero")]),
    );
    let (_data_root, setting, _path) = overlap(around, "the data root /home/alice/.pero");
    assert_eq!(setting, "spaces_root");

    let inside = Config::load(
        None,
        &env(&[
            HOME,
            ("PERO_DAEMON_SPACES_ROOT", "/home/alice/.pero/data/spaces"),
        ]),
    );
    let (_data_root, setting, _path) = overlap(inside, "a spaces root in the default data root");
    assert_eq!(setting, "spaces_root");
}

#[test]
fn case_41_roots_and_sockets_that_do_not_overlap_are_accepted() {
    let roots = [
        // A name that only starts like another is not inside it.
        ("/srv/pero/data2", "/srv/pero/data", "/srv/pero/dat"),
        // The spaces root and the apps root are not compared with each other.
        ("/srv/pero/data", "/srv/pero/spaces", "/srv/pero/spaces"),
        (
            "/srv/pero/data",
            "/srv/pero/spaces",
            "/srv/pero/spaces/apps",
        ),
        ("/srv/pero/data", "/srv/pero/apps/spaces", "/srv/pero/apps"),
    ];
    for (data, spaces, apps) in roots {
        let config = match at(data, spaces, apps) {
            Ok(config) => config,
            Err(error) => panic!("at({data:?}, {spaces:?}, {apps:?}) failed: {error:?}"),
        };
        assert_eq!(config.data_root(), data);
        assert_eq!(config.spaces_root(), spaces);
        assert_eq!(config.apps_root(), apps);
    }

    // A socket inside the data root, at any depth, or outside all three roots.
    for socket in [
        "/d/pero.sock",
        "/d/run/pero.sock",
        "/d/pero.sock/",
        "/d2",
        "/s2",
        "/run/pero.sock",
    ] {
        let config = match with("/d", "/s", "/a", socket) {
            Ok(config) => config,
            Err(error) => panic!("the socket {socket} was refused: {error:?}"),
        };
        assert_eq!(config.socket(), socket);
    }
}

#[test]
fn case_42_a_parent_component_is_refused_and_no_link_is_followed() {
    let (setting, origin, source) =
        value_error(at("/srv/pero/data", "/srv/pero/data/../spaces", "/apps"));
    assert_eq!(setting, "spaces_root");
    assert_eq!(origin, in_variable("PERO_DAEMON_SPACES_ROOT"));
    assert_eq!(
        source,
        ValueError::ParentComponent {
            value: "/srv/pero/data/../spaces".to_owned()
        }
    );

    let (setting, origin, source) = value_error(at("/srv/x/../pero", "/srv/pero/spaces", "/apps"));
    assert_eq!(setting, "data_root");
    assert_eq!(origin, in_variable("PERO_DAEMON_DATA_ROOT"));
    assert_eq!(
        source,
        ValueError::ParentComponent {
            value: "/srv/x/../pero".to_owned()
        }
    );

    // A folder and a link to it: the texts are compared, so the overlap that only the link
    // makes is not found here.
    let folder = temp();
    let real = folder.path().join("real");
    let link = folder.path().join("link");
    fs::create_dir(&real).unwrap();
    symlink(&real, &link).unwrap();
    let real = text_of(&real);
    let data_behind_the_link = format!("{}/data", text_of(&link));
    let socket_behind_the_link = format!("{}/pero.sock", text_of(&link));

    let third = at(&data_behind_the_link, real, "/q/apps").unwrap();
    assert_eq!(third.data_root(), data_behind_the_link);
    assert_eq!(third.spaces_root(), real);
    assert_eq!(third.apps_root(), "/q/apps");
    assert_eq!(third.socket(), "/s");

    let fourth = with("/q/data", real, "/q/apps", &socket_behind_the_link).unwrap();
    assert_eq!(fourth.data_root(), "/q/data");
    assert_eq!(fourth.spaces_root(), real);
    assert_eq!(fourth.apps_root(), "/q/apps");
    assert_eq!(fourth.socket(), socket_behind_the_link);
}

#[test]
fn case_43_a_client_does_not_compare_the_roots() {
    let pairs = roots_env("/a", "/a", "/q", "/s");

    let (_data_root, setting, _path) = overlap(Config::load(None, &pairs), "Config::load");
    assert_eq!(setting, "spaces_root");

    let client = ClientConfig::load(None, &pairs).unwrap();
    assert_eq!(client.socket(), "/s");
}
