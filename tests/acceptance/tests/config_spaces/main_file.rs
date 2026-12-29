//! Cases 5 to 22: the five settings that the main file gives to all spaces (`timezone`,
//! `schedules_on`, `vars`, `pools`, `notify`), their two variables, the kinds of their
//! values and the order of the checks (M2 to M7, K1 to K6).

use pero_config::{ClientConfig, Config, ConfigError, LogLevelError, ValueError, ValueOrigin};
use pero_contracts::workflow::{EnvNameError, Hook};
use pero_contracts::{DurationError, NameError};

use crate::support::{
    CaseFolder, HOME, MAIN, assert_file, assert_value, bad_pool_name, bad_secret_name,
    bad_var_name, case_folder, env, env_and, hook, in_file, in_variable, limits, loaded,
    missing_field, os, secret, secs, slack, unknown_field, value_error, vars,
};

/// The values of the five settings of case 5: every default.
fn assert_the_five_defaults(what: &str, config: &Config) {
    assert_eq!(config.timezone(), "UTC", "{what}");
    assert!(config.schedules_on(), "{what}");
    assert!(config.vars().is_empty(), "{what}");
    assert!(config.pools().is_empty(), "{what}");
    assert!(config.notify_failed().is_empty(), "{what}");
    assert!(config.notify_recovered().is_empty(), "{what}");
}

#[test]
fn case_05_without_the_five_settings_every_one_has_its_default() {
    let case = case_folder();

    let without_a_file = Config::load(None, &env(&[HOME])).unwrap();
    assert_the_five_defaults("no main file", &without_a_file);

    let with_an_empty_file = loaded("an empty main file", case.config(&[]));
    assert_the_five_defaults("an empty main file", &with_an_empty_file);
}

/// The values of the five settings of `MAIN`.
fn assert_the_values_of_main(what: &str, config: &Config) {
    assert_eq!(config.timezone(), "Europe/Berlin", "{what}");
    assert!(!config.schedules_on(), "{what}");
    assert_eq!(
        config.vars(),
        &vars(&[("BUCKET", "main"), ("REGION", "eu")]),
        "{what}"
    );
    assert_eq!(config.pools(), &limits(&[("db", 4), ("net", 8)]), "{what}");
    assert_eq!(config.notify_failed(), [slack()], "{what}");
    assert_eq!(
        config.notify_recovered(),
        [hook("echo recovered", 30)],
        "{what}"
    );
}

#[test]
fn case_06_a_main_file_with_the_five_settings_gives_their_values() {
    let case = case_folder();
    case.main(MAIN);
    let config = loaded("MAIN", case.config(&[]));
    assert_the_values_of_main("MAIN", &config);

    // The keys of 130 stand before the first table header.
    case.main(format!("max_steps = 16\nlog_level = \"warn\"\n{MAIN}"));
    let config = loaded("two keys of 130 and MAIN", case.config(&[]));
    assert_the_values_of_main("two keys of 130 and MAIN", &config);
    assert_eq!(config.max_steps(), 16);
    assert_eq!(config.pools().len(), 2);
}

#[test]
fn case_07_the_three_tables_may_be_written_in_every_form_of_toml() {
    let case = case_folder();

    // Inline tables.
    case.main(
        "vars = { REGION = \"eu\" }\npools = { db = 4 }\nnotify = { failed = [{ run = \"a\", timeout = \"1m\" }] }\n",
    );
    let inline = loaded("inline tables", case.config(&[]));
    assert_eq!(inline.vars(), &vars(&[("REGION", "eu")]));
    assert_eq!(inline.pools(), &limits(&[("db", 4)]));
    assert_eq!(inline.notify_failed(), [hook("a", 60)]);
    assert!(inline.notify_recovered().is_empty());

    // Dotted keys, and an event with an empty array.
    case.main("vars.REGION = \"eu\"\npools.db = 4\nnotify.recovered = []\n");
    let dotted = loaded("dotted keys", case.config(&[]));
    assert_eq!(dotted.vars(), &vars(&[("REGION", "eu")]));
    assert_eq!(dotted.pools(), &limits(&[("db", 4)]));
    assert!(dotted.notify_failed().is_empty());
    assert!(dotted.notify_recovered().is_empty());

    // Three table headers with nothing below them.
    case.main("[vars]\n[pools]\n[notify]\n");
    let headers = loaded("empty tables", case.config(&[]));
    assert!(headers.vars().is_empty());
    assert!(headers.pools().is_empty());
    assert!(headers.notify_failed().is_empty());
    assert!(headers.notify_recovered().is_empty());
}

#[test]
fn case_08_the_two_variables_override_the_main_file_and_an_empty_one_overrides_nothing() {
    let case = case_folder();
    case.main("timezone = \"Europe/Berlin\"\nschedules_on = true\n");

    let overridden = loaded(
        "both variables",
        case.config(&[
            ("PERO_DAEMON_TIMEZONE", "America/New_York"),
            ("PERO_DAEMON_SCHEDULES_ON", "false"),
        ]),
    );
    assert_eq!(overridden.timezone(), "America/New_York");
    assert!(!overridden.schedules_on());

    // A variable whose value is empty counts as not set: the values of the file.
    let empty = loaded(
        "both variables, empty",
        case.config(&[
            ("PERO_DAEMON_TIMEZONE", ""),
            ("PERO_DAEMON_SCHEDULES_ON", ""),
        ]),
    );
    assert_eq!(empty.timezone(), "Europe/Berlin");
    assert!(empty.schedules_on());

    // The variables alone, over the defaults.
    case.main("");
    let alone = loaded(
        "both variables and an empty main file",
        case.config(&[
            ("PERO_DAEMON_TIMEZONE", "America/New_York"),
            ("PERO_DAEMON_SCHEDULES_ON", "false"),
        ]),
    );
    assert_eq!(alone.timezone(), "America/New_York");
    assert!(!alone.schedules_on());
}

#[test]
fn case_09_a_switch_in_a_variable_is_exactly_true_or_false() {
    let case = case_folder();

    let on = loaded("true", case.config(&[("PERO_DAEMON_SCHEDULES_ON", "true")]));
    assert!(on.schedules_on());
    let off = loaded(
        "false",
        case.config(&[("PERO_DAEMON_SCHEDULES_ON", "false")]),
    );
    assert!(!off.schedules_on());

    for text in ["TRUE", "False", "1", "0", "yes", "on", "true ", " true"] {
        assert_value(
            &format!("PERO_DAEMON_SCHEDULES_ON={text:?}"),
            case.config(&[("PERO_DAEMON_SCHEDULES_ON", text)]),
            "schedules_on",
            in_variable("PERO_DAEMON_SCHEDULES_ON"),
            ValueError::NotABoolean {
                value: text.to_owned(),
            },
        );
    }

    // The two bytes `t` and 0xff.
    assert_value(
        "PERO_DAEMON_SCHEDULES_ON that is not valid UTF-8",
        Config::load(
            None,
            &env_and(&[HOME], "PERO_DAEMON_SCHEDULES_ON", os(b"t\xff")),
        ),
        "schedules_on",
        in_variable("PERO_DAEMON_SCHEDULES_ON"),
        ValueError::NotUtf8,
    );
}

#[test]
fn case_10_a_switch_in_the_main_file_is_a_toml_boolean() {
    let case = case_folder();
    for text in [
        "schedules_on = \"false\"\n",
        "schedules_on = 0\n",
        "schedules_on = True\n",
    ] {
        case.main(text);
        assert_file(
            &format!("{text:?}"),
            case.config(&[]),
            &case.mf(),
            1,
            Some(16),
            None,
        );
    }
}

#[test]
fn case_11_a_zone_is_refused_by_its_text_in_the_main_file_and_in_the_variable() {
    let case = case_folder();
    let mf = case.mf();

    case.main("timezone = \"\"\n");
    assert_value(
        "the empty text",
        case.config(&[]),
        "timezone",
        in_file(&mf, 1, 12),
        ValueError::Empty,
    );

    // The file holds the escape of TOML, and the value holds the tab.
    case.main("timezone = \"Europe/\\tBerlin\"\n");
    assert_value(
        "a tab",
        case.config(&[]),
        "timezone",
        in_file(&mf, 1, 12),
        ValueError::ControlCharacter {
            value: "Europe/\tBerlin".to_owned(),
        },
    );

    case.main("timezone = 5\n");
    assert_file("an integer", case.config(&[]), &mf, 1, Some(12), None);

    // The two bytes `/` and 0xff.
    assert_value(
        "PERO_DAEMON_TIMEZONE that is not valid UTF-8",
        Config::load(
            None,
            &env_and(&[HOME], "PERO_DAEMON_TIMEZONE", os(b"/\xff")),
        ),
        "timezone",
        in_variable("PERO_DAEMON_TIMEZONE"),
        ValueError::NotUtf8,
    );

    case.main("");
    assert_value(
        "PERO_DAEMON_TIMEZONE with a tab",
        case.config(&[("PERO_DAEMON_TIMEZONE", "a\tb")]),
        "timezone",
        in_variable("PERO_DAEMON_TIMEZONE"),
        ValueError::ControlCharacter {
            value: "a\tb".to_owned(),
        },
    );
}

#[test]
fn case_12_the_two_loads_of_130_do_not_ask_whether_a_zone_exists() {
    let case = case_folder();

    case.main("timezone = \"Mars/Olympus\"\n");
    let daemon = loaded("Config::load, in the file", case.config(&[]));
    assert_eq!(daemon.timezone(), "Mars/Olympus");
    loaded("ClientConfig::load, in the file", case.client(&[]));

    case.main("");
    let by_variable = loaded(
        "Config::load, in the variable",
        case.config(&[("PERO_DAEMON_TIMEZONE", "Mars/Olympus")]),
    );
    assert_eq!(by_variable.timezone(), "Mars/Olympus");

    // The text is kept as it is written, also in other letters than those of the zone.
    case.main("timezone = \"europe/berlin\"\n");
    let lower = loaded("Config::load, in lower case", case.config(&[]));
    assert_eq!(lower.timezone(), "europe/berlin");
}

#[test]
fn case_13_a_variable_is_a_variable_name_and_a_text_without_a_control_character() {
    let case = case_folder();
    let mf = case.mf();
    let long = "A".repeat(65);

    // Four keys that are no variable name, each reported at the key.
    let keys = [
        ("region".to_owned(), bad_var_name("region", 'r', 0)),
        (
            "\"\"".to_owned(),
            EnvNameError::Empty {
                what: "variable name",
            },
        ),
        ("\"MY VAR\"".to_owned(), bad_var_name("MY VAR", ' ', 2)),
        (
            long.clone(),
            EnvNameError::TooLong {
                what: "variable name",
                value: long.clone(),
            },
        ),
    ];
    for (key, error) in keys {
        case.main(format!("[vars]\n{key} = \"x\"\n"));
        assert_value(
            &format!("the key {key}"),
            case.config(&[]),
            "vars",
            in_file(&mf, 2, 1),
            ValueError::EnvName(error),
        );
    }

    // Two values with a control character, each reported at the value.
    case.main("[vars]\nA = \"a\\tb\"\n");
    assert_value(
        "a value with a tab",
        case.config(&[]),
        "vars",
        in_file(&mf, 2, 5),
        ValueError::ControlCharacter {
            value: "a\tb".to_owned(),
        },
    );
    // A TOML string of several lines: the line feed after the opening quotes is no part of
    // the value, the one between the two lines is.
    case.main("[vars]\nA = \"\"\"\nline1\nline2\"\"\"\n");
    assert_value(
        "a value of two lines",
        case.config(&[]),
        "vars",
        in_file(&mf, 2, 5),
        ValueError::ControlCharacter {
            value: "line1\nline2".to_owned(),
        },
    );

    // Three faults of the reader.
    case.main("[vars]\nA = 1\n");
    assert_file("an integer", case.config(&[]), &mf, 2, Some(5), None);
    case.main("vars = \"x\"\n");
    assert_file(
        "a string in the place of the table",
        case.config(&[]),
        &mf,
        1,
        Some(8),
        None,
    );
    case.main("[vars]\nA = \"1\"\nA = \"2\"\n");
    assert_file(
        "a key that comes twice",
        case.config(&[]),
        &mf,
        3,
        None,
        None,
    );

    // Five variables whose values are taken as they are written.
    let longest = "A".repeat(64);
    case.main(format!(
        "[vars]\nEMPTY = \"\"\nSPACED = \" a b \"\nUNI = \"dünï\"\nA1_B = \"x\"\n{longest} = \"y\"\n"
    ));
    let config = loaded("five variables", case.config(&[]));
    assert_eq!(
        config.vars(),
        &vars(&[
            ("EMPTY", ""),
            ("SPACED", " a b "),
            ("UNI", "dünï"),
            ("A1_B", "x"),
            (longest.as_str(), "y"),
        ])
    );
    assert_eq!(config.vars().len(), 5);
}

#[test]
fn case_14_a_pool_is_a_pool_name_and_a_count_written_as_an_integer() {
    let case = case_folder();
    let mf = case.mf();

    case.main("[pools]\nBrowsers = 2\n");
    assert_value(
        "the key Browsers",
        case.config(&[]),
        "pools",
        in_file(&mf, 2, 1),
        ValueError::Name(bad_pool_name("Browsers", 'B', 0)),
    );
    case.main("[pools]\n\"\" = 2\n");
    assert_value(
        "the empty key",
        case.config(&[]),
        "pools",
        in_file(&mf, 2, 1),
        ValueError::Name(NameError::Empty { what: "pool name" }),
    );

    for number in ["0", "-1", "4294967296"] {
        case.main(format!("[pools]\ndb = {number}\n"));
        assert_value(
            &format!("db = {number}"),
            case.config(&[]),
            "pools",
            in_file(&mf, 2, 6),
            ValueError::NotACount {
                value: number.to_owned(),
            },
        );
    }

    for value in ["\"2\"", "2.0", "true"] {
        case.main(format!("[pools]\ndb = {value}\n"));
        assert_file(
            &format!("db = {value}"),
            case.config(&[]),
            &mf,
            2,
            Some(6),
            None,
        );
    }

    case.main("[pools]\ndb = 1\nbig = 4294967295\nhex = 0x10\nunder_score-1 = 1_000\n");
    let config = loaded("four pools", case.config(&[]));
    assert_eq!(
        config.pools(),
        &limits(&[
            ("big", 4_294_967_295),
            ("db", 1),
            ("hex", 16),
            ("under_score-1", 1000),
        ])
    );
}

/// `C` of case 15: one command of `notify.failed` that is valid.
const C: &str = "[[notify.failed]]\nrun = \"a\"\ntimeout = \"1m\"\n";

#[test]
fn case_15_a_default_notification_is_checked_value_by_value_and_read_strictly() {
    let case = case_folder();
    let mf = case.mf();

    // (a) to (g): values that are refused, each with its place.
    let values = [
        (
            "(a)",
            "[[notify.failed]]\nrun = \"\"\ntimeout = \"1m\"\n".to_owned(),
            (2, 7),
            ValueError::Empty,
        ),
        (
            "(b)",
            "[[notify.failed]]\nrun = \"a\"\ntimeout = \"0s\"\n".to_owned(),
            (3, 11),
            ValueError::ZeroTimeout {
                value: "0s".to_owned(),
            },
        ),
        (
            "(c)",
            "[[notify.failed]]\nrun = \"a\"\ntimeout = \"1w\"\n".to_owned(),
            (3, 11),
            ValueError::Duration(DurationError::Malformed {
                value: "1w".to_owned(),
            }),
        ),
        (
            "(d)",
            format!("{C}workdir = \"\"\n"),
            (4, 11),
            ValueError::Empty,
        ),
        (
            "(e)",
            format!("{C}workdir = \"a\\tb\"\n"),
            (4, 11),
            ValueError::ControlCharacter {
                value: "a\tb".to_owned(),
            },
        ),
        (
            "(f)",
            format!("{C}secrets = [\"TOKEN\", \"bad\"]\n"),
            (4, 21),
            ValueError::EnvName(bad_secret_name("bad", 'b', 0)),
        ),
        (
            "(g)",
            format!("{C}\n[[notify.failed]]\nrun = \"\"\ntimeout = \"1m\"\n"),
            (6, 7),
            ValueError::Empty,
        ),
    ];
    for (what, text, (line, column), source) in values {
        case.main(&text);
        assert_value(
            what,
            case.config(&[]),
            "notify",
            in_file(&mf, line, column),
            source,
        );
    }

    // (h) to (k): a command without a required key, reported on the line on which the
    // command starts.
    let missing = [
        (
            "(h)",
            "[[notify.failed]]\ntimeout = \"1m\"\n".to_owned(),
            1,
            "run",
        ),
        (
            "(i)",
            "[[notify.failed]]\nrun = \"a\"\n".to_owned(),
            1,
            "timeout",
        ),
        (
            "(j)",
            "[notify]\nfailed = [{ run = \"a\" }]\n".to_owned(),
            2,
            "timeout",
        ),
        (
            "(k)",
            format!("{C}\n[[notify.failed]]\nrun = \"b\"\n"),
            5,
            "timeout",
        ),
    ];
    for (what, text, line, key) in missing {
        case.main(&text);
        assert_file(
            what,
            case.config(&[]),
            &mf,
            line,
            None,
            Some(&missing_field(key)),
        );
    }

    // (l) and (m): a key that is no key of `notify` or of a command.
    case.main("[notify]\nstalled = []\n");
    assert_file(
        "(l)",
        case.config(&[]),
        &mf,
        2,
        Some(1),
        Some(&unknown_field("stalled")),
    );
    case.main(format!("{C}retries = 2\n"));
    assert_file(
        "(m)",
        case.config(&[]),
        &mf,
        4,
        Some(1),
        Some(&unknown_field("retries")),
    );

    // (n) to (r): a value of the wrong TOML type, reported at the value.
    let wrong_types = [
        ("(n)", "[notify]\nfailed = \"echo\"\n".to_owned(), 2, 10),
        ("(o)", "[notify]\nfailed = [\"echo\"]\n".to_owned(), 2, 11),
        (
            "(p)",
            "[[notify.failed]]\nrun = \"a\"\ntimeout = 60\n".to_owned(),
            3,
            11,
        ),
        ("(q)", format!("{C}secrets = \"TOKEN\"\n"), 4, 11),
        ("(r)", format!("{C}secrets = [1]\n"), 4, 12),
    ];
    for (what, text, line, column) in wrong_types {
        case.main(&text);
        assert_file(what, case.config(&[]), &mf, line, Some(column), None);
    }

    // (s): an empty array in the place of the table.
    case.main("notify = []\n");
    assert_file("(s)", case.config(&[]), &mf, 1, None, None);
}

#[test]
fn case_16_the_values_of_a_command_are_taken_as_they_are_written() {
    let case = case_folder();
    case.main(
        "\
[[notify.failed]]
run = \"\"\"
echo a
echo b
\"\"\"
timeout = \"90m\"
workdir = \"./tools\"
secrets = [\"A\", \"B\", \"A\"]

[[notify.failed]]
run = \" x \"
timeout = \"1d\"
workdir = \"/abs/../x\"
secrets = []
",
    );
    let config = loaded("two commands", case.config(&[]));

    assert_eq!(
        config.notify_failed(),
        [
            Hook {
                workdir: Some("./tools".to_owned()),
                run: "echo a\necho b\n".to_owned(),
                timeout: Some(secs(5400)),
                // A name that comes twice is kept twice.
                secrets: vec![secret("A"), secret("B"), secret("A")],
            },
            Hook {
                // What the working directory leads to is not looked at here.
                workdir: Some("/abs/../x".to_owned()),
                run: " x ".to_owned(),
                timeout: Some(secs(86400)),
                secrets: vec![],
            },
        ]
    );
    assert!(config.notify_recovered().is_empty());
}

/// `X(level, zone, a, b, p, run)` of case 17: a main file of ten lines.
fn x(level: &str, zone: &str, a: &str, b: &str, p: &str, run: &str) -> String {
    format!(
        "log_level = \"{level}\"\ntimezone = \"{zone}\"\n[vars]\n{b} = \"x\"\nA = \"{a}\"\n[pools]\n{p} = 1\n[[notify.failed]]\nrun = \"{run}\"\ntimeout = \"1m\"\n"
    )
}

/// The setting of a `ConfigError::Value` whose origin is the variable of that setting.
fn refused_in_a_variable(what: &str, result: Result<Config, ConfigError>) -> &'static str {
    let (setting, origin, _source) = value_error(what, result);
    match origin {
        ValueOrigin::Variable { .. } => setting,
        other => panic!("{what}: expected the origin of a variable, got {other:?}"),
    }
}

#[test]
fn case_17_the_new_settings_are_checked_after_the_log_level_in_the_order_of_the_table() {
    let case = case_folder();
    let mf = case.mf();
    // `a` with the escape of TOML: the value holds a tab.
    let tab = "a\\tb";

    // (1) Every setting has a fault: the log level is the first.
    case.main(x("loud", "", tab, "b", "P", ""));
    assert_value(
        "(1)",
        case.config(&[]),
        "log_level",
        in_file(&mf, 1, 13),
        ValueError::LogLevel(LogLevelError::Unknown {
            value: "loud".to_owned(),
        }),
    );

    // (2) Then the time zone.
    case.main(x("info", "", tab, "b", "P", ""));
    assert_value(
        "(2)",
        case.config(&[]),
        "timezone",
        in_file(&mf, 2, 12),
        ValueError::Empty,
    );

    // (3) Then the variables: the entry `A` is checked before the entry `b`, by the order
    // of the keys and not by the order of the file.
    case.main(x("info", "UTC", tab, "b", "P", ""));
    assert_value(
        "(3)",
        case.config(&[]),
        "vars",
        in_file(&mf, 5, 5),
        ValueError::ControlCharacter {
            value: "a\tb".to_owned(),
        },
    );

    // (4) Then the entry `b`.
    case.main(x("info", "UTC", "ok", "b", "P", ""));
    assert_value(
        "(4)",
        case.config(&[]),
        "vars",
        in_file(&mf, 4, 1),
        ValueError::EnvName(bad_var_name("b", 'b', 0)),
    );

    // (5) Then the pools.
    case.main(x("info", "UTC", "ok", "B", "P", ""));
    assert_value(
        "(5)",
        case.config(&[]),
        "pools",
        in_file(&mf, 7, 1),
        ValueError::Name(bad_pool_name("P", 'P', 0)),
    );

    // (6) Then the notifications.
    case.main(x("info", "UTC", "ok", "B", "p", ""));
    assert_value(
        "(6)",
        case.config(&[]),
        "notify",
        in_file(&mf, 9, 7),
        ValueError::Empty,
    );

    // (7) Nothing is left.
    case.main(x("info", "UTC", "ok", "B", "p", "x"));
    loaded("(7)", case.config(&[]));

    // (8) Of one entry the key is checked before the value.
    case.main("[vars]\nb = \"a\\tb\"\n");
    assert_value(
        "(8)",
        case.config(&[]),
        "vars",
        in_file(&mf, 2, 1),
        ValueError::EnvName(bad_var_name("b", 'b', 0)),
    );

    // (9) The variables, in the order of the table.
    case.main("");
    let level = ("PERO_DAEMON_LOG_LEVEL", "loud");
    let zone = ("PERO_DAEMON_TIMEZONE", "a\tb");
    let switch = ("PERO_DAEMON_SCHEDULES_ON", "yes");
    assert_eq!(
        refused_in_a_variable("(9), three variables", case.config(&[level, zone, switch])),
        "log_level"
    );
    assert_eq!(
        refused_in_a_variable("(9), two variables", case.config(&[zone, switch])),
        "timezone"
    );
    assert_eq!(
        refused_in_a_variable("(9), one variable", case.config(&[switch])),
        "schedules_on"
    );

    // (10) A value of the file comes before a value of a variable.
    case.main("timezone = \"\"\n");
    assert_value(
        "(10)",
        case.config(&[("PERO_DAEMON_MAX_STEPS", "abc")]),
        "timezone",
        in_file(&mf, 1, 12),
        ValueError::Empty,
    );
}

#[test]
fn case_18_the_tables_and_the_keys_of_a_space_file_have_no_variable() {
    for name in [
        "PERO_DAEMON_VARS",
        "PERO_DAEMON_POOLS",
        "PERO_DAEMON_NOTIFY",
        "PERO_DAEMON_PARENT",
        "PERO_DAEMON_MANAGED_BY",
        "PERO_DAEMON_FOLDER",
    ] {
        match Config::load(None, &env(&[HOME, (name, "x")])) {
            Err(ConfigError::UnknownVariable { variable }) => assert_eq!(variable, name),
            other => panic!("{name}: expected ConfigError::UnknownVariable, got {other:?}"),
        }
    }
}

#[test]
fn case_19_the_keys_that_only_a_space_file_has_are_unknown_in_the_main_file() {
    let case = case_folder();
    for (key, text) in [
        ("parent", "parent = \"prod\"\n"),
        ("managed_by", "managed_by = \"api\"\n"),
        ("folder", "folder = \"/srv/x\"\n"),
    ] {
        case.main(text);
        assert_file(
            key,
            case.config(&[]),
            &case.mf(),
            1,
            Some(1),
            Some(&unknown_field(key)),
        );
    }
}

/// Both loads with these pairs: both must fail, with errors whose `Debug` texts are equal.
fn assert_both_fail_alike(what: &str, case: &CaseFolder, pairs: &[(&str, &str)]) {
    let daemon = match case.config(pairs) {
        Err(error) => error,
        Ok(config) => panic!("{what}: Config::load succeeded with {config:?}"),
    };
    let client: ConfigError = match case.client(pairs) {
        Err(error) => error,
        Ok(config) => panic!("{what}: ClientConfig::load succeeded with {config:?}"),
    };
    assert_eq!(format!("{daemon:?}"), format!("{client:?}"), "{what}");
}

#[test]
fn case_20_a_client_accepts_the_five_settings_and_reports_their_faults_as_the_daemon_does() {
    let case = case_folder();

    case.main(MAIN);
    let client: ClientConfig = loaded("ClientConfig::load with MAIN", case.client(&[]));
    assert_eq!(client.socket(), "/x/pero.sock");

    for text in [
        "timezone = \"\"\n",
        "[vars]\nregion = \"eu\"\n",
        "[pools]\ndb = 0\n",
        "[[notify.failed]]\nrun = \"\"\ntimeout = \"1m\"\n",
        "schedules_on = 1\n",
    ] {
        case.main(text);
        assert_both_fail_alike(&format!("{text:?}"), &case, &[]);
    }

    case.main("");
    assert_both_fail_alike(
        "PERO_DAEMON_SCHEDULES_ON=yes",
        &case,
        &[("PERO_DAEMON_SCHEDULES_ON", "yes")],
    );
    assert_both_fail_alike("PERO_DAEMON_VARS=x", &case, &[("PERO_DAEMON_VARS", "x")]);
}

#[test]
fn case_21_two_configs_are_equal_exactly_when_the_five_settings_are_equal_too() {
    let case = case_folder();
    case.main(MAIN);
    let base = loaded("MAIN", case.config(&[]));

    let again = loaded("MAIN again", case.config(&[]));
    assert_eq!(again, base);

    for (from, to) in [
        ("Europe/Berlin", "America/New_York"),
        ("schedules_on = false", "schedules_on = true"),
        ("REGION = \"eu\"", "REGION = \"us\""),
        ("db = 4", "db = 5"),
        ("./slack.sh failed", "./slack.sh"),
        ("echo recovered", "echo ok"),
    ] {
        // Each text stands once in MAIN, so one setting changes.
        assert_eq!(MAIN.matches(from).count(), 1, "{from:?} in MAIN");
        case.main(MAIN.replace(from, to));
        let changed = loaded(&format!("{from:?} replaced by {to:?}"), case.config(&[]));
        assert_ne!(changed, base, "{from:?} replaced by {to:?}");
    }
}

#[test]
fn case_22_a_line_with_the_path_of_steps_in_front_of_the_tables_changes_no_other_setting() {
    let case = case_folder();
    case.main(MAIN);
    let base = loaded("MAIN", case.config(&[]));

    case.main(format!("path = \"/opt/bin:/usr/bin\"\n{MAIN}"));
    let with_path = loaded("a line path and MAIN", case.config(&[]));

    assert_eq!(with_path.path(), "/opt/bin:/usr/bin");
    assert_eq!(with_path.timezone(), base.timezone());
    assert_eq!(with_path.schedules_on(), base.schedules_on());
    assert_eq!(with_path.vars(), base.vars());
    assert_eq!(with_path.pools(), base.pools());
    assert_eq!(with_path.notify_failed(), base.notify_failed());
    assert_eq!(with_path.notify_recovered(), base.notify_recovered());
    assert_eq!(with_path.max_steps(), base.max_steps());
    assert_ne!(with_path, base);
}
