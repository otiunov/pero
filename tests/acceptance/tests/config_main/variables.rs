//! Cases 33 to 38: the variables (E1, E2, V1 to V7). Every case has no main file and has
//! `HOME`, unless it says otherwise.

use pero_config::{Config, ConfigError, Environment, LogLevel, LogLevelError, ValueError};
use pero_contracts::DurationError;

use crate::support::{
    HOME, PATH_SETTINGS, bad, chain, config_of_case_5, env, env_and, in_variable, os, secs,
    value_error, variable_of,
};

/// The name in a `ConfigError::UnknownVariable`; any other result fails the test.
fn unknown_variable(result: Result<Config, ConfigError>) -> String {
    match result {
        Err(ConfigError::UnknownVariable { variable }) => variable,
        other => panic!("expected ConfigError::UnknownVariable, got {other:?}"),
    }
}

/// Loads with `HOME` and the variable of `setting` set to `value`, and returns the
/// `ValueError`, after it has checked that the error names the setting and its variable.
fn refused(setting: &'static str, value: &str) -> ValueError {
    let variable = variable_of(setting);
    let (named, origin, source) = value_error(Config::load(None, &env(&[HOME, (variable, value)])));
    assert_eq!(named, setting, "{variable}={value:?}");
    assert_eq!(origin, in_variable(variable), "{variable}={value:?}");
    source
}

#[test]
fn case_33_a_variable_with_the_prefix_that_names_no_setting_is_an_error() {
    let error = Config::load(None, &env(&[HOME, ("PERO_DAEMON_SOCKT", "/x")])).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the environment variable PERO_DAEMON_SOCKT names no setting"
    );
    assert_eq!(unknown_variable(Err(error)), "PERO_DAEMON_SOCKT");

    for name in [
        "PERO_DAEMON_PORT",
        "PERO_DAEMON_",
        "PERO_DAEMON_socket",
        "PERO_DAEMON_SOCKET_",
        "PERO_DAEMON_TLS_CERT",
        "PERO_DAEMON_HEARTBEAT",
    ] {
        let result = Config::load(None, &env(&[HOME, (name, "1")]));
        assert_eq!(unknown_variable(result), name);
    }

    // Of several, the first in the byte order of the names, not the first that was given.
    let together = Config::load(
        None,
        &env(&[
            HOME,
            ("PERO_DAEMON_ZZZ", "1"),
            ("PERO_DAEMON_PORT", "1"),
            ("PERO_DAEMON_SOCKT", "1"),
        ]),
    );
    assert_eq!(unknown_variable(together), "PERO_DAEMON_PORT");

    let not_utf8 = Config::load(None, &env_and(&[HOME], os(b"PERO_DAEMON_\xff"), "1"));
    assert_eq!(unknown_variable(not_utf8), "PERO_DAEMON_\u{fffd}");
}

#[test]
fn case_34_a_variable_that_is_not_set_or_has_another_prefix_is_never_an_error() {
    let config = Config::load(
        None,
        &env(&[
            HOME,
            ("PERO_DAEMON_SOCKT", ""),
            ("PERO_SOCKET", "x"),
            ("pero_daemon_socket", "x"),
            ("XPERO_DAEMON_SOCKET", "x"),
            ("PERO_TEST_CLOCK", "/c"),
            ("PERO_ACCEPTANCE_CANARY", "1"),
            ("PATH", "/nope"),
            ("PERO_DAEMON", "x"),
        ]),
    )
    .unwrap();
    assert_eq!(config, config_of_case_5());
}

#[test]
fn case_35_a_path_and_a_text_in_a_variable_are_checked_by_the_rule_of_the_main_file() {
    for setting in PATH_SETTINGS {
        assert_eq!(
            refused(setting, "data"),
            ValueError::NotAbsolute {
                value: "data".to_owned()
            }
        );
        assert_eq!(
            refused(setting, "/x\ny"),
            ValueError::ControlCharacter {
                value: "/x\ny".to_owned()
            }
        );
        assert_eq!(
            refused(setting, "~/x"),
            ValueError::NotAbsolute {
                value: "~/x".to_owned()
            }
        );

        let variable = variable_of(setting);
        let (named, origin, source) =
            value_error(Config::load(None, &env_and(&[HOME], variable, bad())));
        assert_eq!(named, setting);
        assert_eq!(origin, in_variable(variable));
        assert_eq!(source, ValueError::NotUtf8);
    }

    let error = Config::load(None, &env(&[HOME, ("PERO_DAEMON_DATA_ROOT", "data")])).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the setting data_root is not valid in the environment variable PERO_DAEMON_DATA_ROOT"
    );
    assert_eq!(
        chain(&error),
        "the setting data_root is not valid in the environment variable PERO_DAEMON_DATA_ROOT: \"data\" is not an absolute path"
    );

    assert_eq!(
        refused("path", "/a\tb"),
        ValueError::ControlCharacter {
            value: "/a\tb".to_owned()
        }
    );
    let relative = Config::load(None, &env(&[HOME, ("PERO_DAEMON_PATH", "bin")])).unwrap();
    assert_eq!(relative.path(), "bin");
}

#[test]
fn case_36_a_count_in_a_variable_is_digits_only_from_1_that_fit_32_bits() {
    let accepted = [
        ("8", 8_u32),
        ("008", 8),
        ("4294967295", 4_294_967_295),
        ("1", 1),
    ];
    for (text, expected) in accepted {
        let steps = Config::load(None, &env(&[HOME, ("PERO_DAEMON_MAX_STEPS", text)])).unwrap();
        assert_eq!(steps.max_steps(), expected, "PERO_DAEMON_MAX_STEPS={text}");

        let size = Config::load(None, &env(&[HOME, ("PERO_DAEMON_MAX_SIZE_MB", text)])).unwrap();
        assert_eq!(
            size.max_size_mb(),
            Some(expected),
            "PERO_DAEMON_MAX_SIZE_MB={text}"
        );
    }

    let refused_texts = [
        "0",
        "000",
        "+8",
        "-1",
        "8 ",
        " 8",
        "1_000",
        "0x10",
        "8.0",
        "eight",
        "4294967296",
        "99999999999999999999",
        // The one character U+0663, a digit that is not one of `0` to `9`.
        "\u{663}",
    ];
    for setting in ["max_steps", "max_size_mb"] {
        for text in refused_texts {
            assert_eq!(
                refused(setting, text),
                ValueError::NotACount {
                    value: text.to_owned()
                },
                "{setting} from the text {text:?}"
            );
        }
    }

    let error = Config::load(None, &env(&[HOME, ("PERO_DAEMON_MAX_STEPS", "+8")])).unwrap_err();
    assert_eq!(
        chain(&error),
        "the setting max_steps is not valid in the environment variable PERO_DAEMON_MAX_STEPS: \"+8\" is not a whole number from 1 to 4294967295"
    );
}

#[test]
fn case_37_a_time_and_a_level_in_a_variable_are_checked_by_the_rule_of_the_main_file() {
    let logs = Config::load(None, &env(&[HOME, ("PERO_DAEMON_KEEP_LOGS", "36h")])).unwrap();
    assert_eq!(logs.keep_logs(), Some(secs(129_600)));
    let runs = Config::load(None, &env(&[HOME, ("PERO_DAEMON_KEEP_RUNS", "36h")])).unwrap();
    assert_eq!(runs.keep_runs(), Some(secs(129_600)));

    for setting in ["keep_logs", "keep_runs"] {
        assert_eq!(
            refused(setting, "0s"),
            ValueError::ZeroDuration {
                value: "0s".to_owned()
            }
        );
        assert_eq!(
            refused(setting, "1w"),
            ValueError::Duration(DurationError::Malformed {
                value: "1w".to_owned()
            })
        );
    }

    let debug = Config::load(None, &env(&[HOME, ("PERO_DAEMON_LOG_LEVEL", "debug")])).unwrap();
    assert_eq!(debug.log_level(), LogLevel::Debug);

    assert_eq!(
        refused("log_level", "loud"),
        ValueError::LogLevel(LogLevelError::Unknown {
            value: "loud".to_owned()
        })
    );
    let error = Config::load(None, &env(&[HOME, ("PERO_DAEMON_LOG_LEVEL", "loud")])).unwrap_err();
    assert_eq!(
        chain(&error),
        "the setting log_level is not valid in the environment variable PERO_DAEMON_LOG_LEVEL: \"loud\" is not a log level: expected error, warn, info, debug or trace"
    );
}

#[test]
fn case_38_an_environment_keeps_what_the_configuration_reads_and_the_last_pair_of_a_name() {
    let a = env(&[
        ("HOME", "/h"),
        ("PERO_DAEMON_SOCKET", "/s"),
        ("PERO_CONFIG", "/c"),
        ("OTHER_NAME", "dropped-value"),
        ("PERO_DAEMON_PATH", ""),
    ]);
    let b = Environment::new([
        (os(b"PERO_CONFIG"), os(b"/c")),
        (os(b"PERO_DAEMON_SOCKET"), os(b"/first")),
        (os(b"PERO_DAEMON_SOCKET"), os(b"/s")),
        (os(b"HOME"), os(b"/h")),
        (os(b"OTHER"), os(b"x")),
        (os(b"X\xff"), os(b"y")),
    ]);
    assert_eq!(a, b);

    let shown = format!("{a:?}");
    assert!(!shown.contains("OTHER_NAME"), "{shown}");
    assert!(!shown.contains("dropped-value"), "{shown}");

    let none = env(&[]);
    assert_eq!(none, Environment::default());

    let emptied = env(&[("PERO_DAEMON_SOCKET", "/s"), ("PERO_DAEMON_SOCKET", "")]);
    assert_eq!(emptied, Environment::default());

    let other = env(&[("PERO_DAEMON_FOO", "1")]);
    assert_ne!(other, Environment::default());
}
