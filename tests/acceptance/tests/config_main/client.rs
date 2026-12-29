//! Cases 44 to 47: the settings of a client command (C1 to C3, R1, R4, R6, V1).

use std::path::Path;

use pero_config::{ClientConfig, Config, ConfigError, Environment, LogLevel};

use crate::support::{FIVE, FULL, HOME, env, file, temp, text_of};

#[test]
fn case_44_a_client_reads_the_socket_and_the_log_level_from_the_same_sources() {
    let main_file = file("socket = \"/f/pero.sock\"\nlog_level = \"warn\"\n");

    let from_file = ClientConfig::load(Some(main_file.path()), &Environment::default()).unwrap();
    assert_eq!(from_file.socket(), "/f/pero.sock");
    assert_eq!(from_file.log_level(), LogLevel::Warn);
    assert_eq!(from_file.file(), Some(main_file.text()));

    let overridden = ClientConfig::load(
        Some(main_file.path()),
        &env(&[
            ("PERO_DAEMON_SOCKET", "/e/pero.sock"),
            ("PERO_DAEMON_LOG_LEVEL", "error"),
        ]),
    )
    .unwrap();
    assert_eq!(overridden.socket(), "/e/pero.sock");
    assert_eq!(overridden.log_level(), LogLevel::Error);

    let by_variable = ClientConfig::load(None, &env(&[("PERO_CONFIG", main_file.text())])).unwrap();
    assert_eq!(by_variable.socket(), "/f/pero.sock");

    let defaults = ClientConfig::load(None, &env(&[HOME])).unwrap();
    assert_eq!(defaults.socket(), "/home/alice/.pero/data/pero.sock");
    assert_eq!(defaults.log_level(), LogLevel::Info);
    assert_eq!(defaults.file(), None);
}

#[test]
fn case_45_the_socket_of_a_client_needs_the_home_folder_only_as_the_last_default() {
    match ClientConfig::load(None, &Environment::default()) {
        Err(ConfigError::NoHome { setting, variable }) => {
            assert_eq!(setting, "socket");
            assert_eq!(variable, "PERO_DAEMON_SOCKET");
        }
        other => panic!("expected ConfigError::NoHome, got {other:?}"),
    }

    // A socket that is set never needs the home folder, usable or not.
    let set =
        ClientConfig::load(None, &env(&[("HOME", "rel"), ("PERO_DAEMON_SOCKET", "/s")])).unwrap();
    assert_eq!(set.socket(), "/s");

    let in_the_data_root =
        ClientConfig::load(None, &env(&[("PERO_DAEMON_DATA_ROOT", "/d")])).unwrap();
    assert_eq!(in_the_data_root.socket(), "/d/pero.sock");

    let without_the_slash =
        ClientConfig::load(None, &env(&[HOME, ("PERO_DAEMON_DATA_ROOT", "/d/")])).unwrap();
    assert_eq!(without_the_slash.socket(), "/d/pero.sock");

    let main_file = file("data_root = \"/fd\"\n");
    let from_file = ClientConfig::load(Some(main_file.path()), &Environment::default()).unwrap();
    assert_eq!(from_file.socket(), "/fd/pero.sock");

    let overridden = ClientConfig::load(
        Some(main_file.path()),
        &env(&[("PERO_DAEMON_DATA_ROOT", "/ed")]),
    )
    .unwrap();
    assert_eq!(overridden.socket(), "/ed/pero.sock");

    let config = Config::load(Some(main_file.path()), &env(&[HOME])).unwrap();
    assert_eq!(config.socket(), "/fd/pero.sock");
}

/// Calls both loads with the same arguments, checks that both fail and that the `{:?}` texts
/// of their two errors are equal, and returns the error of `Config::load`.
fn both_fail(option: Option<&Path>, environment: &Environment, what: &str) -> ConfigError {
    let daemon = match Config::load(option, environment) {
        Err(error) => error,
        Ok(config) => panic!("{what}: Config::load succeeded with {config:?}"),
    };
    let client = match ClientConfig::load(option, environment) {
        Err(error) => error,
        Ok(config) => panic!("{what}: ClientConfig::load succeeded with {config:?}"),
    };
    assert_eq!(format!("{daemon:?}"), format!("{client:?}"), "{what}");
    daemon
}

#[test]
fn case_46_a_client_reports_every_fault_that_the_daemon_reports_before_the_defaults() {
    let five = env(&FIVE);

    let relative = file("spaces_root = \"rel\"\n");
    match both_fail(Some(relative.path()), &five, "a relative root in the file") {
        ConfigError::Value { .. } => {}
        other => panic!("expected ConfigError::Value, got {other:?}"),
    }

    let unknown_key = file("sockt = 1\n");
    match both_fail(Some(unknown_key.path()), &five, "an unknown key") {
        ConfigError::File { .. } => {}
        other => panic!("expected ConfigError::File, got {other:?}"),
    }

    let folder = temp();
    let missing = folder.path().join("missing.toml");
    match both_fail(Some(&missing), &five, "a missing file") {
        ConfigError::Read { .. } => {}
        other => panic!("expected ConfigError::Read, got {other:?}"),
    }

    let one_more = |pair: (&'static str, &'static str)| {
        let mut pairs = FIVE.to_vec();
        pairs.push(pair);
        env(&pairs)
    };

    match both_fail(
        None,
        &one_more(("PERO_DAEMON_MAX_STEPS", "abc")),
        "PERO_DAEMON_MAX_STEPS=abc",
    ) {
        ConfigError::Value { .. } => {}
        other => panic!("expected ConfigError::Value, got {other:?}"),
    }

    match both_fail(
        None,
        &one_more(("PERO_DAEMON_SOCKT", "x")),
        "PERO_DAEMON_SOCKT=x",
    ) {
        ConfigError::UnknownVariable { .. } => {}
        other => panic!("expected ConfigError::UnknownVariable, got {other:?}"),
    }

    match both_fail(
        None,
        &one_more(("PERO_DAEMON_KEEP_LOGS", "0d")),
        "PERO_DAEMON_KEEP_LOGS=0d",
    ) {
        ConfigError::Value { .. } => {}
        other => panic!("expected ConfigError::Value, got {other:?}"),
    }

    // `FIVE` in which the data root is `rel`: a setting that a client does not use.
    let mut pairs = FIVE;
    pairs[2] = ("PERO_DAEMON_DATA_ROOT", "rel");
    match both_fail(None, &env(&pairs), "PERO_DAEMON_DATA_ROOT=rel") {
        ConfigError::Value { .. } => {}
        other => panic!("expected ConfigError::Value, got {other:?}"),
    }
}

/// Calls both loads with the same arguments and checks that both succeed with the same file,
/// socket and log level.
fn both_agree(option: Option<&Path>, environment: &Environment, what: &str) {
    let daemon = match Config::load(option, environment) {
        Ok(config) => config,
        Err(error) => panic!("{what}: Config::load failed: {error:?}"),
    };
    let client = match ClientConfig::load(option, environment) {
        Ok(config) => config,
        Err(error) => panic!("{what}: ClientConfig::load failed: {error:?}"),
    };
    assert_eq!(client.file(), daemon.file(), "{what}");
    assert_eq!(client.socket(), daemon.socket(), "{what}");
    assert_eq!(client.log_level(), daemon.log_level(), "{what}");
    assert_eq!(client.file(), option.map(text_of), "{what}");
}

#[test]
fn case_47_where_the_daemon_succeeds_a_client_succeeds_with_the_same_values() {
    let full = file(FULL);
    both_agree(Some(full.path()), &Environment::default(), "FULL");
    both_agree(
        Some(full.path()),
        &env(&[
            ("PERO_DAEMON_SOCKET", "/e/s"),
            ("PERO_DAEMON_LOG_LEVEL", "trace"),
        ]),
        "FULL with two variables",
    );

    let empty = file("");
    both_agree(Some(empty.path()), &env(&[HOME]), "an empty file");
}
