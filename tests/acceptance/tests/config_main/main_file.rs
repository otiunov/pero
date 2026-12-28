//! Cases 11 to 15: the main file and the order of precedence (F1, R1, R5, R6, E1).

use pero_config::{Config, Environment, LogLevel};

use crate::support::{FULL, HOME, alice, env, file, full, load, secs, settings};

#[test]
fn case_11_a_main_file_with_every_setting_gives_every_value() {
    let main_file = file(FULL);
    let config = Config::load(Some(main_file.path()), &Environment::default()).unwrap();

    assert_eq!(config.file(), Some(main_file.text()));
    assert_eq!(config.spaces_root(), "/srv/pero/spaces");
    assert_eq!(config.apps_root(), "/srv/pero/apps");
    assert_eq!(config.data_root(), "/var/lib/pero");
    assert_eq!(config.socket(), "/run/pero/pero.sock");
    assert_eq!(
        config.path(),
        "/home/etl/.local/bin:/usr/local/bin:/usr/bin:/bin"
    );
    assert_eq!(config.max_steps(), 16);
    assert_eq!(config.keep_logs(), Some(secs(2_592_000)));
    assert_eq!(config.keep_runs(), Some(secs(7_776_000)));
    assert_eq!(config.max_size_mb(), Some(20480));
    assert_eq!(config.max_size_bytes(), Some(21_474_836_480));
    assert_eq!(config.log_level(), LogLevel::Warn);

    // The helper that other cases compare with says the same.
    assert_eq!(settings(&config), full());
}

#[test]
fn case_12_a_main_file_that_sets_nothing_is_valid() {
    for text in ["", "\n\n", "# only a comment\n\n  # another\n"] {
        let main_file = file(text);
        let config = Config::load(Some(main_file.path()), &env(&[HOME])).unwrap();
        assert_eq!(settings(&config), alice(), "the text {text:?}");
        assert_eq!(config.max_size_bytes(), None, "the text {text:?}");
        assert_eq!(config.file(), Some(main_file.text()), "the text {text:?}");
    }
}

#[test]
fn case_13_a_setting_that_the_main_file_leaves_out_has_its_default() {
    let config = load("max_steps = 2\n", &[HOME]).unwrap();
    assert_eq!(config.max_steps(), 2);
    assert_eq!(config.data_root(), "/home/alice/.pero/data");
    assert_eq!(config.log_level(), LogLevel::Info);
}

#[test]
fn case_14_a_variable_overrides_the_main_file_for_its_setting_only() {
    let pairs = [
        ("PERO_DAEMON_SPACES_ROOT", "/e/spaces"),
        ("PERO_DAEMON_APPS_ROOT", "/e/apps"),
        ("PERO_DAEMON_DATA_ROOT", "/e/data"),
        ("PERO_DAEMON_SOCKET", "/e/pero.sock"),
        ("PERO_DAEMON_PATH", "/e/bin"),
        ("PERO_DAEMON_MAX_STEPS", "3"),
        ("PERO_DAEMON_KEEP_LOGS", "7d"),
        ("PERO_DAEMON_KEEP_RUNS", "36h"),
        ("PERO_DAEMON_MAX_SIZE_MB", "512"),
        ("PERO_DAEMON_LOG_LEVEL", "trace"),
    ];

    // The settings of the file with the value of the pair at `index` in place of its own.
    let overridden = |index: usize, mut expected: crate::support::Settings| {
        match index {
            0 => expected.spaces_root = "/e/spaces".to_owned(),
            1 => expected.apps_root = "/e/apps".to_owned(),
            2 => expected.data_root = "/e/data".to_owned(),
            3 => expected.socket = "/e/pero.sock".to_owned(),
            4 => expected.path = "/e/bin".to_owned(),
            5 => expected.max_steps = 3,
            6 => expected.keep_logs = Some(secs(604_800)),
            7 => expected.keep_runs = Some(secs(129_600)),
            8 => expected.max_size_mb = Some(512),
            9 => expected.log_level = LogLevel::Trace,
            other => panic!("there is no pair {other}"),
        }
        expected
    };

    for (index, pair) in pairs.iter().enumerate() {
        let config = load(FULL, &[*pair]).unwrap();
        assert_eq!(
            settings(&config),
            overridden(index, full()),
            "the pair {}={}",
            pair.0,
            pair.1
        );
    }

    let mut all = full();
    for index in 0..pairs.len() {
        all = overridden(index, all);
    }
    let config = load(FULL, &pairs).unwrap();
    assert_eq!(settings(&config), all);
    assert_eq!(config.spaces_root(), "/e/spaces");
    assert_eq!(config.apps_root(), "/e/apps");
    assert_eq!(config.data_root(), "/e/data");
    assert_eq!(config.socket(), "/e/pero.sock");
    assert_eq!(config.path(), "/e/bin");
    assert_eq!(config.max_steps(), 3);
    assert_eq!(config.keep_logs(), Some(secs(604_800)));
    assert_eq!(config.keep_runs(), Some(secs(129_600)));
    assert_eq!(config.max_size_mb(), Some(512));
    assert_eq!(config.log_level(), LogLevel::Trace);
}

#[test]
fn case_15_a_variable_with_an_empty_value_overrides_nothing() {
    let from_file = load(
        FULL,
        &[("PERO_DAEMON_SOCKET", ""), ("PERO_DAEMON_MAX_STEPS", "")],
    )
    .unwrap();
    assert_eq!(from_file.socket(), "/run/pero/pero.sock");
    assert_eq!(from_file.max_steps(), 16);

    let defaults = Config::load(
        None,
        &env(&[
            HOME,
            ("PERO_DAEMON_SOCKET", ""),
            ("PERO_DAEMON_LOG_LEVEL", ""),
        ]),
    )
    .unwrap();
    assert_eq!(defaults.socket(), "/home/alice/.pero/data/pero.sock");
    assert_eq!(defaults.log_level(), LogLevel::Info);
}
