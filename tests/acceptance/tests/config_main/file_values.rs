//! Cases 27 to 32: the values of the settings in the main file, by their kinds (V1 to V6,
//! F4, R5). Every case loads with `[HOME]`, except case 28.

use pero_config::{Config, LogLevel, LogLevelError, ValueError};
use pero_contracts::DurationError;

use crate::support::{
    HOME, PATH_SETTINGS, chain, env, file, in_file, load, secs, value_column, value_error,
};

fn not_absolute(value: &str) -> ValueError {
    ValueError::NotAbsolute {
        value: value.to_owned(),
    }
}

fn control_character(value: &str) -> ValueError {
    ValueError::ControlCharacter {
        value: value.to_owned(),
    }
}

/// Loads `<setting> = <literal>` and returns the `ValueError`, after it has checked that the
/// error names the setting and the place of the value: line 1 and the column of the value.
fn refused(setting: &'static str, literal: &str) -> ValueError {
    let main_file = file(format!("{setting} = {literal}\n"));
    let (named, origin, source) = value_error(Config::load(Some(main_file.path()), &env(&[HOME])));
    assert_eq!(named, setting, "{setting} = {literal}");
    assert_eq!(
        origin,
        in_file(main_file.text(), 1, value_column(setting)),
        "{setting} = {literal}"
    );
    source
}

#[test]
fn case_27_a_path_in_the_main_file_is_checked_and_reported_with_its_place() {
    let main_file = file("spaces_root = \"/x\"\n  data_root = \"data\"\n");
    let error = Config::load(Some(main_file.path()), &env(&[HOME])).unwrap_err();
    let text = format!(
        "the setting data_root is not valid in the configuration file {}, line 2, column 15",
        main_file.text()
    );
    assert_eq!(error.to_string(), text);
    assert_eq!(
        chain(&error),
        format!("{text}: \"data\" is not an absolute path")
    );
    let (setting, origin, source) = value_error::<Config>(Err(error));
    assert_eq!(setting, "data_root");
    assert_eq!(origin, in_file(main_file.text(), 2, 15));
    assert_eq!(source, not_absolute("data"));

    // The TOML literals, with their escapes written out, and what refuses each value. The
    // control character is reported before the missing `/`.
    let cases = [
        ("\"data\"", not_absolute("data")),
        ("\"~/pero\"", not_absolute("~/pero")),
        ("'./x'", not_absolute("./x")),
        ("\"\"", ValueError::Empty),
        ("\"/x\\ny\"", control_character("/x\ny")),
        ("\"\\u0000\"", control_character("\0")),
        ("\"x\\ty\"", control_character("x\ty")),
        ("\"/a\\u007Fb\"", control_character("/a\u{7f}b")),
        ("\"/a\\u0085b\"", control_character("/a\u{85}b")),
    ];
    for setting in PATH_SETTINGS {
        for (literal, expected) in &cases {
            assert_eq!(
                &refused(setting, literal),
                expected,
                "{setting} = {literal}"
            );
        }
    }
}

#[test]
fn case_28_a_path_and_a_text_are_taken_exactly_as_they_are_written() {
    let text = "spaces_root = \"/x//y/./z/\"\napps_root = \"/ with space \"\ndata_root = \"/dünï\"\nsocket = \"/run//p.sock/\"\npath = \"bin:../x::\"\n";
    let config = load(text, &[]).unwrap();
    assert_eq!(config.spaces_root(), "/x//y/./z/");
    assert_eq!(config.apps_root(), "/ with space ");
    assert_eq!(config.data_root(), "/dünï");
    assert_eq!(config.socket(), "/run//p.sock/");
    // Only a root and the socket refuse a `..`.
    assert_eq!(config.path(), "bin:../x::");
}

#[test]
fn case_29_the_path_of_steps_is_any_text_without_a_control_character() {
    let space = load("path = \" \"\n", &[HOME]).unwrap();
    assert_eq!(space.path(), " ");

    assert_eq!(refused("path", "\"\""), ValueError::Empty);
    assert_eq!(refused("path", "\"/a\\tb\""), control_character("/a\tb"));
}

#[test]
fn case_30_a_count_in_the_main_file_is_an_integer_from_1_that_fits_32_bits() {
    let accepted = [
        ("1", 1_u32),
        ("4294967295", 4_294_967_295),
        ("+7", 7),
        ("0x10", 16),
        ("1_000", 1000),
    ];
    for (number, expected) in accepted {
        let steps = load(&format!("max_steps = {number}\n"), &[HOME]).unwrap();
        assert_eq!(steps.max_steps(), expected, "max_steps = {number}");

        let size = load(&format!("max_size_mb = {number}\n"), &[HOME]).unwrap();
        assert_eq!(size.max_size_mb(), Some(expected), "max_size_mb = {number}");
    }

    for setting in ["max_steps", "max_size_mb"] {
        for number in ["0", "-3", "4294967296"] {
            assert_eq!(
                refused(setting, number),
                ValueError::NotACount {
                    value: number.to_owned()
                },
                "{setting} = {number}"
            );
        }
    }
}

#[test]
fn case_31_a_time_in_the_main_file_is_a_duration_that_is_not_zero() {
    for setting in ["keep_logs", "keep_runs"] {
        let accepted = [
            ("30d", 2_592_000),
            ("36h", 129_600),
            ("90m", 5400),
            ("45s", 45),
            ("1s", 1),
        ];
        for (time, seconds) in accepted {
            let config = load(&format!("{setting} = \"{time}\"\n"), &[HOME]).unwrap();
            let value = match setting {
                "keep_logs" => config.keep_logs(),
                _ => config.keep_runs(),
            };
            assert_eq!(value, Some(secs(seconds)), "{setting} = {time:?}");
        }

        for time in ["0d", "0s", "000m"] {
            assert_eq!(
                refused(setting, &format!("\"{time}\"")),
                ValueError::ZeroDuration {
                    value: time.to_owned()
                },
                "{setting} = {time:?}"
            );
        }

        for time in ["30 days", "1w", "", "1.5h", "30", "d", " 30d"] {
            assert_eq!(
                refused(setting, &format!("\"{time}\"")),
                ValueError::Duration(DurationError::Malformed {
                    value: time.to_owned()
                }),
                "{setting} = {time:?}"
            );
        }

        let huge = "99999999999999999999d";
        assert_eq!(
            refused(setting, &format!("\"{huge}\"")),
            ValueError::Duration(DurationError::TooLarge {
                value: huge.to_owned()
            }),
            "{setting} = {huge:?}"
        );
    }

    let zero = chain(&load("keep_logs = \"0d\"\n", &[HOME]).unwrap_err());
    let end = "line 1, column 13: the duration \"0d\" is zero: leave the setting out for no rule";
    assert!(zero.ends_with(end), "{zero:?} does not end with {end:?}");

    let malformed = chain(&load("keep_logs = \"30 days\"\n", &[HOME]).unwrap_err());
    let end = "line 1, column 13: duration \"30 days\" is malformed: expected a whole number and a unit, such as 30s, 10m, 3h or 1d";
    assert!(
        malformed.ends_with(end),
        "{malformed:?} does not end with {end:?}"
    );
}

#[test]
fn case_32_a_level_in_the_main_file_is_one_of_the_five_texts() {
    let levels = [
        ("error", LogLevel::Error),
        ("warn", LogLevel::Warn),
        ("info", LogLevel::Info),
        ("debug", LogLevel::Debug),
        ("trace", LogLevel::Trace),
    ];
    for (text, level) in levels {
        let config = load(&format!("log_level = \"{text}\"\n"), &[HOME]).unwrap();
        assert_eq!(config.log_level(), level, "log_level = {text:?}");
    }

    for text in ["INFO", "warning", "off", "", " info", "Info"] {
        assert_eq!(
            refused("log_level", &format!("\"{text}\"")),
            ValueError::LogLevel(LogLevelError::Unknown {
                value: text.to_owned()
            }),
            "log_level = {text:?}"
        );
    }
}
