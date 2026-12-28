//! Cases 5 to 10: the defaults and the home folder (R1 to R6, C2, E3).

use pero_config::{ClientConfig, Config, ConfigError, Environment, LogLevel};

use crate::support::{FIVE, HOME, alice, bad, config_of_case_5, env, env_and, settings};

/// The `NoHome` that a `Config::load` without any root and without a home folder reports.
fn assert_no_home_for_the_spaces_root(result: Result<Config, ConfigError>, what: &str) {
    match result {
        Err(ConfigError::NoHome { setting, variable }) => {
            assert_eq!(setting, "spaces_root", "{what}");
            assert_eq!(variable, "PERO_DAEMON_SPACES_ROOT", "{what}");
        }
        other => panic!("{what}: expected ConfigError::NoHome, got {other:?}"),
    }
}

#[test]
fn case_05_with_only_a_home_folder_every_setting_has_its_default() {
    let config = Config::load(None, &env(&[HOME])).unwrap();

    assert_eq!(config.file(), None);
    assert_eq!(config.spaces_root(), "/home/alice/.pero/spaces");
    assert_eq!(config.apps_root(), "/home/alice/.pero/apps");
    assert_eq!(config.data_root(), "/home/alice/.pero/data");
    assert_eq!(config.socket(), "/home/alice/.pero/data/pero.sock");
    assert_eq!(config.path(), "/usr/local/bin:/usr/bin:/bin");
    assert_eq!(config.max_steps(), 8);
    assert_eq!(config.keep_logs(), None);
    assert_eq!(config.keep_runs(), None);
    assert_eq!(config.max_size_mb(), None);
    assert_eq!(config.max_size_bytes(), None);
    assert_eq!(config.log_level(), LogLevel::Info);

    // The helper that other cases compare with says the same.
    assert_eq!(settings(&config), alice());
}

#[test]
fn case_06_the_home_folder_is_taken_without_the_slashes_at_its_end() {
    let case_5 = config_of_case_5();
    for home in ["/home/alice/", "/home/alice//"] {
        let config = Config::load(None, &env(&[("HOME", home)])).unwrap();
        assert_eq!(config, case_5, "HOME={home}");
    }

    let root = Config::load(None, &env(&[("HOME", "/")])).unwrap();
    assert_eq!(root.spaces_root(), "/.pero/spaces");
    assert_eq!(root.apps_root(), "/.pero/apps");
    assert_eq!(root.data_root(), "/.pero/data");
    assert_eq!(root.socket(), "/.pero/data/pero.sock");

    let odd = Config::load(None, &env(&[("HOME", "/h/./x y")])).unwrap();
    assert_eq!(odd.data_root(), "/h/./x y/.pero/data");
}

#[test]
fn case_07_without_a_usable_home_folder_the_roots_have_no_default() {
    // The test process may have a `HOME` of its own: a load must not read it.
    let nothing = Config::load(None, &Environment::default());
    match &nothing {
        Err(error) => assert_eq!(
            error.to_string(),
            "the setting spaces_root is not set, and its default is a path in the home folder, which the environment variable HOME does not name: set spaces_root in the configuration file or with the environment variable PERO_DAEMON_SPACES_ROOT"
        ),
        Ok(config) => panic!("expected ConfigError::NoHome, got {config:?}"),
    }
    assert_no_home_for_the_spaces_root(nothing, "no variable at all");

    for home in ["alice", "./x", "/a\nb", "/h/../x", ""] {
        assert_no_home_for_the_spaces_root(
            Config::load(None, &env(&[("HOME", home)])),
            &format!("HOME={home:?}"),
        );
    }

    assert_no_home_for_the_spaces_root(
        Config::load(None, &env_and(&[], "HOME", bad())),
        "a HOME that is not valid UTF-8",
    );
}

#[test]
fn case_08_the_first_root_without_a_default_is_reported_and_a_home_not_needed_is_ignored() {
    let expected = [
        ("spaces_root", "PERO_DAEMON_SPACES_ROOT"),
        ("apps_root", "PERO_DAEMON_APPS_ROOT"),
        ("data_root", "PERO_DAEMON_DATA_ROOT"),
    ];
    for (n, expected) in expected.into_iter().enumerate() {
        match Config::load(None, &env(&FIVE[..n])) {
            Err(ConfigError::NoHome { setting, variable }) => {
                assert_eq!((setting, variable), expected, "the first {n} pairs of FIVE");
            }
            other => {
                panic!("the first {n} pairs of FIVE: expected ConfigError::NoHome, got {other:?}")
            }
        }
    }

    let three = Config::load(None, &env(&FIVE[..3])).unwrap();
    assert_eq!(three.socket(), "/x/data/pero.sock");

    let mut with_home = FIVE[..3].to_vec();
    with_home.push(("HOME", "relative"));
    let three_and_home = Config::load(None, &env(&with_home)).unwrap();
    assert_eq!(three_and_home.socket(), "/x/data/pero.sock");
}

#[test]
fn case_09_the_default_socket_is_in_the_data_root_without_the_slashes_at_its_end() {
    let cases = [
        ("/srv/pero/", "/srv/pero/pero.sock"),
        ("/srv/pero//", "/srv/pero/pero.sock"),
        ("/a/./b", "/a/./b/pero.sock"),
    ];
    for (data_root, socket) in cases {
        let config = Config::load(
            None,
            &env(&[
                ("PERO_DAEMON_SPACES_ROOT", "/q/s"),
                ("PERO_DAEMON_APPS_ROOT", "/q/a"),
                ("PERO_DAEMON_DATA_ROOT", data_root),
            ]),
        )
        .unwrap();
        assert_eq!(config.socket(), socket, "the data root {data_root}");
        assert_eq!(config.data_root(), data_root);
    }

    let client = ClientConfig::load(None, &env(&[("PERO_DAEMON_DATA_ROOT", "/")])).unwrap();
    assert_eq!(client.socket(), "/pero.sock");
}

#[test]
fn case_10_the_five_variables_of_a_sandbox_are_enough_for_the_daemon_and_for_a_client() {
    let config = Config::load(None, &env(&FIVE)).unwrap();
    assert_eq!(config.spaces_root(), "/x/spaces");
    assert_eq!(config.apps_root(), "/x/apps");
    assert_eq!(config.data_root(), "/x/data");
    assert_eq!(config.socket(), "/x/pero.sock");
    assert_eq!(config.path(), "/usr/bin:/bin");
    assert_eq!(config.max_steps(), 8);
    assert_eq!(config.keep_logs(), None);
    assert_eq!(config.keep_runs(), None);
    assert_eq!(config.max_size_mb(), None);
    assert_eq!(config.log_level(), LogLevel::Info);
    assert_eq!(config.file(), None);

    let only_the_socket = ClientConfig::load(None, &env(&[FIVE[3]])).unwrap();
    let all_five = ClientConfig::load(None, &env(&FIVE)).unwrap();
    for client in [only_the_socket, all_five] {
        assert_eq!(client.socket(), "/x/pero.sock");
        assert_eq!(client.log_level(), LogLevel::Info);
        assert_eq!(client.file(), None);
    }
}
