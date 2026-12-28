//! Cases 1 to 4: what the crate exports, the traits of its types, the exact texts of its
//! errors and the table of the settings (specification, sections 5.4 and 5.5, T1, T2, G5).

use std::collections::BTreeSet;
use std::error::Error;
use std::fmt::Debug;
use std::hash::Hash;
use std::path::Path;

use pero_config::{
    CONFIG_ENV, ClientConfig, Config, ConfigError, DEFAULT_LOG_LEVEL, DEFAULT_MAX_STEPS,
    DEFAULT_PATH, ENV_PREFIX, Environment, HOME_ENV, HOME_FOLDER, LogLevel, LogLevelError,
    MAX_FILE_BYTES, PathOrigin, SETTINGS, SettingInfo, ValueError, ValueOrigin,
};
use pero_contracts::DurationError;

use crate::support::{chain, has_control};

/// The file text of case 3.
const FILE: &str = "/e/pero.toml";

#[test]
fn case_01_the_crate_root_exports_the_interface_and_the_constants_have_their_values() {
    let config_env: &str = CONFIG_ENV;
    let env_prefix: &str = ENV_PREFIX;
    let home_env: &str = HOME_ENV;
    let home_folder: &str = HOME_FOLDER;
    let default_path: &str = DEFAULT_PATH;
    let default_max_steps: u32 = DEFAULT_MAX_STEPS;
    let default_log_level: LogLevel = DEFAULT_LOG_LEVEL;
    let max_file_bytes: u64 = MAX_FILE_BYTES;

    assert_eq!(config_env, "PERO_CONFIG");
    assert_eq!(env_prefix, "PERO_DAEMON_");
    assert_eq!(home_env, "HOME");
    assert_eq!(home_folder, ".pero");
    assert_eq!(default_path, "/usr/local/bin:/usr/bin:/bin");
    assert_eq!(default_max_steps, 8);
    assert_eq!(default_log_level, LogLevel::Info);
    assert_eq!(max_file_bytes, 1_048_576);

    // The table is a slice of rows with two public texts.
    let table: &[SettingInfo] = SETTINGS;
    let first: SettingInfo = table[0];
    let (_name, _variable): (&'static str, &'static str) = (first.name, first.variable);
}

fn is_a_value<T: Debug + Clone + PartialEq + Eq + Send + Sync + 'static>() {}
fn is_an_error<E: Error + Send + Sync + 'static>() {}
fn is_copy_ord_hash<T: Copy + Ord + Hash>() {}
fn is_copy<T: Copy>() {}
fn has_a_default<T: Default>() {}

#[test]
fn case_02_the_types_have_the_traits_and_the_loads_the_signatures_of_the_specification() {
    is_a_value::<Config>();
    is_a_value::<ClientConfig>();
    is_a_value::<Environment>();
    is_a_value::<LogLevel>();
    is_a_value::<SettingInfo>();
    is_a_value::<ValueError>();
    is_a_value::<LogLevelError>();
    is_a_value::<ValueOrigin>();
    is_a_value::<PathOrigin>();

    is_an_error::<ConfigError>();
    is_an_error::<ValueError>();
    is_an_error::<LogLevelError>();

    is_copy_ord_hash::<LogLevel>();
    is_copy::<SettingInfo>();
    is_copy::<PathOrigin>();
    has_a_default::<Environment>();

    let _config_load: fn(Option<&Path>, &Environment) -> Result<Config, ConfigError> = Config::load;
    let _client_load: fn(Option<&Path>, &Environment) -> Result<ClientConfig, ConfigError> =
        ClientConfig::load;
}

/// The origin in the main file that case 3 uses.
fn file_origin() -> ValueOrigin {
    ValueOrigin::File {
        file: FILE.to_owned(),
        line: 2,
        column: 13,
    }
}

fn not_absolute_data() -> ValueError {
    ValueError::NotAbsolute {
        value: "data".to_owned(),
    }
}

#[test]
fn case_03_every_error_prints_the_text_of_the_specification() {
    // `ConfigError`, the variants of iteration 1.
    let by_option = ConfigError::FilePathNotUtf8 {
        given_by: PathOrigin::Option,
        path: "/e/\u{fffd}.toml".to_owned(),
    };
    assert_eq!(
        by_option.to_string(),
        "the path of the configuration file, given by the option --config, is not valid UTF-8: /e/\u{fffd}.toml"
    );
    assert!(by_option.source().is_none());

    let by_variable = ConfigError::FilePathNotUtf8 {
        given_by: PathOrigin::Variable,
        path: "/e/\u{fffd}.toml".to_owned(),
    };
    assert_eq!(
        by_variable.to_string(),
        "the path of the configuration file, given by the environment variable PERO_CONFIG, is not valid UTF-8: /e/\u{fffd}.toml"
    );
    assert!(by_variable.source().is_none());

    let read = ConfigError::Read {
        file: FILE.to_owned(),
        source: std::io::Error::other("cause"),
    };
    assert_eq!(
        read.to_string(),
        "cannot read the configuration file /e/pero.toml"
    );
    assert_eq!(
        chain(&read),
        "cannot read the configuration file /e/pero.toml: cause"
    );
    assert!(read.source().is_some());

    let not_utf8 = ConfigError::FileNotUtf8 {
        file: FILE.to_owned(),
    };
    assert_eq!(
        not_utf8.to_string(),
        "the configuration file /e/pero.toml is not valid UTF-8"
    );
    assert!(not_utf8.source().is_none());

    let invalid = ConfigError::File {
        file: FILE.to_owned(),
        line: 3,
        column: 1,
        message: "unknown field `sockt`".to_owned(),
    };
    assert_eq!(
        invalid.to_string(),
        "the configuration file /e/pero.toml is not valid at line 3, column 1: unknown field `sockt`"
    );
    assert!(invalid.source().is_none());

    let unknown = ConfigError::UnknownVariable {
        variable: "PERO_DAEMON_SOCKT".to_owned(),
    };
    assert_eq!(
        unknown.to_string(),
        "the environment variable PERO_DAEMON_SOCKT names no setting"
    );
    assert!(unknown.source().is_none());

    let in_file = ConfigError::Value {
        setting: "data_root",
        origin: file_origin(),
        source: not_absolute_data(),
    };
    assert_eq!(
        in_file.to_string(),
        "the setting data_root is not valid in the configuration file /e/pero.toml, line 2, column 13"
    );
    assert_eq!(
        chain(&in_file),
        "the setting data_root is not valid in the configuration file /e/pero.toml, line 2, column 13: \"data\" is not an absolute path"
    );
    assert!(in_file.source().is_some());

    let in_variable = ConfigError::Value {
        setting: "data_root",
        origin: ValueOrigin::Variable {
            variable: "PERO_DAEMON_DATA_ROOT",
        },
        source: not_absolute_data(),
    };
    assert_eq!(
        in_variable.to_string(),
        "the setting data_root is not valid in the environment variable PERO_DAEMON_DATA_ROOT"
    );
    assert!(in_variable.source().is_some());

    let no_home = ConfigError::NoHome {
        setting: "socket",
        variable: "PERO_DAEMON_SOCKET",
    };
    assert_eq!(
        no_home.to_string(),
        "the setting socket is not set, and its default is a path in the home folder, which the environment variable HOME does not name: set socket in the configuration file or with the environment variable PERO_DAEMON_SOCKET"
    );
    assert!(no_home.source().is_none());

    let overlap = ConfigError::Overlap {
        data_root: "/srv/pero".to_owned(),
        setting: "spaces_root",
        path: "/srv/pero/spaces".to_owned(),
    };
    assert_eq!(
        overlap.to_string(),
        "the data root /srv/pero and the folder /srv/pero/spaces of the setting spaces_root overlap: neither may be the other or lie inside it"
    );
    assert!(overlap.source().is_none());

    // `ValueError`.
    assert_eq!(
        ValueError::NotUtf8.to_string(),
        "the value is not valid UTF-8"
    );
    assert_eq!(ValueError::Empty.to_string(), "the value is empty");
    assert_eq!(
        ValueError::ControlCharacter {
            value: "/x\ny".to_owned()
        }
        .to_string(),
        // A backslash and the letter n: the line feed is escaped.
        "\"/x\\ny\" holds a control character"
    );
    assert_eq!(
        ValueError::NotAbsolute {
            value: "dü \"q\"".to_owned()
        }
        .to_string(),
        "\"dü \\\"q\\\"\" is not an absolute path"
    );
    assert_eq!(
        ValueError::NotACount {
            value: "+8".to_owned()
        }
        .to_string(),
        "\"+8\" is not a whole number from 1 to 4294967295"
    );
    let malformed = DurationError::Malformed {
        value: "1w".to_owned(),
    };
    let duration = ValueError::Duration(malformed.clone());
    assert_eq!(
        duration.to_string(),
        "duration \"1w\" is malformed: expected a whole number and a unit, such as 30s, 10m, 3h or 1d"
    );
    assert_eq!(duration.to_string(), malformed.to_string());
    assert!(duration.source().is_none());
    assert_eq!(
        ValueError::ZeroDuration {
            value: "0d".to_owned()
        }
        .to_string(),
        "the duration \"0d\" is zero: leave the setting out for no rule"
    );
    let loud = LogLevelError::Unknown {
        value: "loud".to_owned(),
    };
    assert_eq!(
        loud.to_string(),
        "\"loud\" is not a log level: expected error, warn, info, debug or trace"
    );
    let level = ValueError::LogLevel(loud.clone());
    assert_eq!(
        level.to_string(),
        "\"loud\" is not a log level: expected error, warn, info, debug or trace"
    );
    assert!(level.source().is_none());

    // `From` gives the two variants that wrap another error.
    assert_eq!(ValueError::from(malformed.clone()), duration);
    match ValueError::from(malformed) {
        ValueError::Duration(_) => {}
        other => panic!("expected ValueError::Duration, got {other:?}"),
    }
    assert_eq!(ValueError::from(loud.clone()), level);
    match ValueError::from(loud) {
        ValueError::LogLevel(_) => {}
        other => panic!("expected ValueError::LogLevel, got {other:?}"),
    }

    // The origins.
    assert_eq!(
        file_origin().to_string(),
        "the configuration file /e/pero.toml, line 2, column 13"
    );
    assert_eq!(
        ValueOrigin::Variable {
            variable: "PERO_DAEMON_PATH"
        }
        .to_string(),
        "the environment variable PERO_DAEMON_PATH"
    );
    assert_eq!(PathOrigin::Option.to_string(), "the option --config");
    assert_eq!(
        PathOrigin::Variable.to_string(),
        "the environment variable PERO_CONFIG"
    );

    // New in iteration 2.
    let not_a_file = ConfigError::NotAFile {
        file: FILE.to_owned(),
    };
    assert_eq!(
        not_a_file.to_string(),
        "the configuration file /e/pero.toml is not a regular file"
    );
    assert!(not_a_file.source().is_none());

    let too_large = ConfigError::FileTooLarge {
        file: FILE.to_owned(),
    };
    assert_eq!(
        too_large.to_string(),
        "the configuration file /e/pero.toml has more than 1048576 bytes"
    );
    assert!(too_large.source().is_none());

    let socket_overlap = ConfigError::SocketOverlap {
        socket: "/srv/pero/spaces/pero.sock".to_owned(),
        setting: "spaces_root",
        path: "/srv/pero/spaces".to_owned(),
    };
    assert_eq!(
        socket_overlap.to_string(),
        "the socket /srv/pero/spaces/pero.sock and the folder /srv/pero/spaces of the setting spaces_root overlap: the socket may lie inside the data root and in no other root, and it may not be a root or hold one"
    );
    assert!(socket_overlap.source().is_none());

    assert_eq!(
        ValueError::ParentComponent {
            value: "/a/../b".to_owned()
        }
        .to_string(),
        "\"/a/../b\" holds the path component \"..\""
    );

    // A control character in a text that a message writes without quotes is replaced by
    // U+FFFD in the message, and the field keeps it.
    let read_odd = ConfigError::Read {
        file: "/e/a\nb.toml".to_owned(),
        source: std::io::Error::other("cause"),
    };
    let text = read_odd.to_string();
    assert_eq!(
        text,
        "cannot read the configuration file /e/a\u{fffd}b.toml"
    );
    assert!(!has_control(&text));
    match &read_odd {
        ConfigError::Read { file, .. } => assert_eq!(file, "/e/a\nb.toml"),
        other => panic!("expected ConfigError::Read, got {other:?}"),
    }

    let unknown_odd = ConfigError::UnknownVariable {
        variable: "PERO_DAEMON_A\tB".to_owned(),
    };
    let text = unknown_odd.to_string();
    assert_eq!(
        text,
        "the environment variable PERO_DAEMON_A\u{fffd}B names no setting"
    );
    assert!(!has_control(&text));
    match &unknown_odd {
        ConfigError::UnknownVariable { variable } => assert_eq!(variable, "PERO_DAEMON_A\tB"),
        other => panic!("expected ConfigError::UnknownVariable, got {other:?}"),
    }

    let origin_odd = ValueOrigin::File {
        file: "/e/a\r\nb.toml".to_owned(),
        line: 1,
        column: 2,
    };
    let text = origin_odd.to_string();
    assert_eq!(
        text,
        "the configuration file /e/a\u{fffd}\u{fffd}b.toml, line 1, column 2"
    );
    assert!(!has_control(&text));
    match &origin_odd {
        ValueOrigin::File { file, .. } => assert_eq!(file, "/e/a\r\nb.toml"),
        other => panic!("expected ValueOrigin::File, got {other:?}"),
    }
}

#[test]
fn case_04_the_table_starts_with_the_ten_settings_and_every_row_names_its_variable() {
    let expected = [
        ("spaces_root", "PERO_DAEMON_SPACES_ROOT"),
        ("apps_root", "PERO_DAEMON_APPS_ROOT"),
        ("data_root", "PERO_DAEMON_DATA_ROOT"),
        ("socket", "PERO_DAEMON_SOCKET"),
        ("path", "PERO_DAEMON_PATH"),
        ("max_steps", "PERO_DAEMON_MAX_STEPS"),
        ("keep_logs", "PERO_DAEMON_KEEP_LOGS"),
        ("keep_runs", "PERO_DAEMON_KEEP_RUNS"),
        ("max_size_mb", "PERO_DAEMON_MAX_SIZE_MB"),
        ("log_level", "PERO_DAEMON_LOG_LEVEL"),
    ];
    let first: Vec<(&str, &str)> = SETTINGS[..10]
        .iter()
        .map(|row| (row.name, row.variable))
        .collect();
    assert_eq!(first, expected);

    // The whole table, however many rows a later task adds.
    let mut names = BTreeSet::new();
    for row in SETTINGS {
        assert_eq!(
            row.variable,
            format!("PERO_DAEMON_{}", row.name.to_uppercase()),
            "the variable of the setting {}",
            row.name
        );
        assert!(names.insert(row.name), "the name {} comes twice", row.name);
    }
}
