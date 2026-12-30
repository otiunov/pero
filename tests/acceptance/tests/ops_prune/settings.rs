//! Cases 4 to 13: where a cleanup takes its settings from (specification, section 5.3, OV1
//! to OV10).
//!
//! The variables of a step are pairs that the test builds and hands to `from_step`: no test
//! reads or sets a variable of its own process.

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;

use pero_config::{Config, Environment};
use pero_contracts::workflow::VarName;
use pero_contracts::{Duration, DurationError};
use pero_ops::{PruneSettings, SettingsError, StepVarsError, step_vars};

use crate::support::{Proof, Tmp, exists, rules_for};

/// The names of the four variables in the environment of a step.
const DATA_ROOT: &str = "PERO_VAR_PRUNE_DATA_ROOT";
const KEEP_LOGS: &str = "PERO_VAR_PRUNE_KEEP_LOGS";
const KEEP_RUNS: &str = "PERO_VAR_PRUNE_KEEP_RUNS";
const MAX_SIZE_MB: &str = "PERO_VAR_PRUNE_MAX_SIZE_MB";

/// The four, in the order in which a fault is reported.
const FOUR: [&str; 4] = [DATA_ROOT, KEEP_LOGS, KEEP_RUNS, MAX_SIZE_MB];

/// A data root that is valid for `from_step`: the text is checked by `prune` alone.
const ROOT: &str = "/srv/pero/data";

/// `from_step` of pairs of texts.
fn from_step(pairs: &[(&str, &str)]) -> Result<PruneSettings, StepVarsError> {
    PruneSettings::from_step(pairs.iter().copied())
}

/// `from_step` of a valid data root and one more pair.
fn with_root(name: &str, value: &str) -> Result<PruneSettings, StepVarsError> {
    from_step(&[(DATA_ROOT, ROOT), (name, value)])
}

/// The settings with this data root and these rules in seconds and bytes.
fn settings(
    data_root: &str,
    logs: Option<u64>,
    runs: Option<u64>,
    size: Option<u64>,
) -> PruneSettings {
    PruneSettings {
        data_root: data_root.to_owned(),
        keep_logs: logs.map(Duration::from_secs),
        keep_runs: runs.map(Duration::from_secs),
        max_size_bytes: size,
    }
}

/// A configuration that is read from variables alone, with these retention rules beside the
/// three roots. No file is touched: no main file is named, and the load looks at no path.
fn config(rules: &[(&str, &str)]) -> Config {
    let mut vars = vec![
        ("PERO_DAEMON_SPACES_ROOT", "/srv/pero/spaces"),
        ("PERO_DAEMON_APPS_ROOT", "/srv/pero/apps"),
        ("PERO_DAEMON_DATA_ROOT", "/srv/pero/data/"),
    ];
    vars.extend_from_slice(rules);
    match Config::load(None, &Environment::new(vars)) {
        Ok(config) => config,
        Err(error) => panic!("the configuration of the test was refused: {error:?}"),
    }
}

/// The first configuration of case 4: all three rules.
fn config_with_rules() -> Config {
    config(&[
        ("PERO_DAEMON_KEEP_LOGS", "30d"),
        ("PERO_DAEMON_KEEP_RUNS", "36h"),
        ("PERO_DAEMON_MAX_SIZE_MB", "100"),
    ])
}

#[test]
fn case_04_from_config_gives_the_data_root_and_the_three_rules_of_the_configuration() {
    assert_eq!(
        PruneSettings::from_config(&config_with_rules()),
        settings(
            "/srv/pero/data/",
            Some(2_592_000),
            Some(129_600),
            Some(104_857_600)
        )
    );
    assert_eq!(
        PruneSettings::from_config(&config(&[])),
        settings("/srv/pero/data/", None, None, None)
    );
}

#[test]
fn case_05_from_step_reads_the_four_variables_and_passes_every_other_pair_over() {
    // (a) The four, and beside them pairs that are none of them.
    let found = from_step(&[
        (DATA_ROOT, ROOT),
        (KEEP_LOGS, "30d"),
        (KEEP_RUNS, "36h"),
        (MAX_SIZE_MB, "100"),
        ("PERO_VAR_REGION", "eu"),
        ("PATH", "/bin"),
        ("PERO_DAEMON_KEEP_LOGS", "1s"),
        ("PERO_VAR_PRUNE", "x"),
        ("PERO_VAR_PRUNEX", "x"),
        ("HOME", "/h"),
    ]);
    assert_eq!(
        found,
        Ok(settings(
            ROOT,
            Some(2_592_000),
            Some(129_600),
            Some(104_857_600)
        ))
    );

    // (b) The data root alone.
    assert_eq!(
        from_step(&[(DATA_ROOT, ROOT)]),
        Ok(settings(ROOT, None, None, None))
    );

    // (c) A name that comes twice: the last pair counts.
    let found = from_step(&[
        (DATA_ROOT, "/first"),
        (KEEP_LOGS, "1d"),
        (DATA_ROOT, "/second"),
        (KEEP_LOGS, "2d"),
    ]);
    assert_eq!(found, Ok(settings("/second", Some(172_800), None, None)));

    // (d) The text of the data root is not checked here.
    assert_eq!(
        from_step(&[(DATA_ROOT, "relative")]),
        Ok(settings("relative", None, None, None))
    );
}

#[test]
fn case_06_the_data_root_must_be_set() {
    let missing = Err(StepVarsError::Missing {
        variable: DATA_ROOT,
    });
    assert_eq!(from_step(&[]), missing);
    assert_eq!(
        from_step(&[(KEEP_LOGS, "30d"), (KEEP_RUNS, "36h"), (MAX_SIZE_MB, "100")]),
        missing
    );
}

#[test]
fn case_07_a_value_that_is_not_utf_8_and_an_empty_value_are_faults() {
    for variable in FOUR {
        // A valid data root first; for the data root itself the later pair counts.
        let pairs = |value: OsString| {
            vec![
                (OsString::from(DATA_ROOT), OsString::from(ROOT)),
                (OsString::from(variable), value),
            ]
        };
        assert_eq!(
            PruneSettings::from_step(pairs(OsString::from_vec(vec![0xFF]))),
            Err(StepVarsError::NotUtf8 { variable }),
            "{variable}"
        );
        assert_eq!(
            PruneSettings::from_step(pairs(OsString::new())),
            Err(StepVarsError::Empty { variable }),
            "{variable}"
        );
    }
    // The data root as the one pair, too.
    assert_eq!(
        PruneSettings::from_step([(OsString::from(DATA_ROOT), OsString::from_vec(vec![0xFF]))]),
        Err(StepVarsError::NotUtf8 {
            variable: DATA_ROOT
        })
    );
    assert_eq!(
        from_step(&[(DATA_ROOT, "")]),
        Err(StepVarsError::Empty {
            variable: DATA_ROOT
        })
    );
}

#[test]
fn case_08_a_time_rule_is_a_duration_that_is_not_zero() {
    let too_large = format!("{}d", "9".repeat(30));
    for variable in [KEEP_LOGS, KEEP_RUNS] {
        let rule = |found: PruneSettings| {
            let (set, other) = if variable == KEEP_LOGS {
                (found.keep_logs, found.keep_runs)
            } else {
                (found.keep_runs, found.keep_logs)
            };
            assert_eq!(other, None, "{variable}");
            assert_eq!(found.max_size_bytes, None, "{variable}");
            assert_eq!(found.data_root, ROOT, "{variable}");
            set
        };

        for (text, secs) in [
            ("30d", 2_592_000),
            ("36h", 129_600),
            ("10m", 600),
            ("45s", 45),
        ] {
            match with_root(variable, text) {
                Ok(found) => assert_eq!(
                    rule(found),
                    Some(Duration::from_secs(secs)),
                    "{variable}={text}"
                ),
                Err(error) => panic!("{variable}={text} was refused: {error:?}"),
            }
        }

        for text in ["0s", "0d", "000m"] {
            assert_eq!(
                with_root(variable, text),
                Err(StepVarsError::ZeroDuration {
                    variable,
                    value: text.to_owned()
                }),
                "{variable}={text}"
            );
        }

        for text in ["30", "d", "30 d", " 30d", "-1d", "1.5h", "30D", "1w"] {
            match with_root(variable, text) {
                Err(StepVarsError::NotADuration {
                    variable: named,
                    source: DurationError::Malformed { .. },
                }) => assert_eq!(named, variable, "{variable}={text:?}"),
                other => panic!("{variable}={text:?} gave {other:?}"),
            }
        }

        match with_root(variable, &too_large) {
            Err(StepVarsError::NotADuration {
                variable: named,
                source: DurationError::TooLarge { .. },
            }) => assert_eq!(named, variable),
            other => panic!("{variable}={too_large} gave {other:?}"),
        }
    }
}

#[test]
fn case_09_the_size_rule_is_a_whole_number_of_mebibytes_from_1_to_4294967295() {
    for (text, bytes) in [
        ("1", 1_048_576_u64),
        ("100", 104_857_600),
        ("007", 7_340_032),
        ("4294967295", 4_503_599_626_321_920),
    ] {
        assert_eq!(
            with_root(MAX_SIZE_MB, text),
            Ok(settings(ROOT, None, None, Some(bytes))),
            "{text}"
        );
    }
    for text in [
        "0",
        "000",
        "4294967296",
        "+5",
        "-1",
        "5.0",
        " 5",
        "5 ",
        "5MB",
        "0x10",
    ] {
        assert_eq!(
            with_root(MAX_SIZE_MB, text),
            Err(StepVarsError::NotASize {
                variable: MAX_SIZE_MB,
                value: text.to_owned()
            }),
            "{text:?}"
        );
    }
}

#[test]
fn case_10_a_name_with_the_prefix_that_is_none_of_the_four_is_unknown() {
    for (name, value) in [
        ("PERO_VAR_PRUNE_KEEP_LOG", "30d"),
        ("PERO_VAR_PRUNE_", "any"),
        ("PERO_VAR_PRUNE_DATA_ROOT_2", "/x"),
        ("PERO_VAR_PRUNE_max_size_mb", "5"),
    ] {
        assert_eq!(
            with_root(name, value),
            Err(StepVarsError::Unknown {
                variable: name.to_owned()
            }),
            "{name}"
        );
    }
}

#[test]
fn case_11_of_several_faults_the_first_in_the_order_is_reported() {
    // (a) Two unknown names and no data root: the least name in the order of its bytes.
    assert_eq!(
        from_step(&[("PERO_VAR_PRUNE_ZZZ", "1"), ("PERO_VAR_PRUNE_AAA", "1")]),
        Err(StepVarsError::Unknown {
            variable: "PERO_VAR_PRUNE_AAA".to_owned()
        })
    );

    // (b) No data root and a rule that is no duration: the data root comes first.
    assert_eq!(
        from_step(&[(KEEP_LOGS, "x")]),
        Err(StepVarsError::Missing {
            variable: DATA_ROOT
        })
    );

    // (c) Three faulty rules: `keep_logs` comes first.
    let found = from_step(&[
        (DATA_ROOT, ROOT),
        (KEEP_LOGS, "x"),
        (KEEP_RUNS, "0s"),
        (MAX_SIZE_MB, "0"),
    ]);
    assert!(
        matches!(
            found,
            Err(StepVarsError::NotADuration {
                variable: KEEP_LOGS,
                ..
            })
        ),
        "{found:?}"
    );

    // (d) With a valid `keep_logs`: `keep_runs`.
    let found = from_step(&[
        (DATA_ROOT, ROOT),
        (KEEP_LOGS, "1d"),
        (KEEP_RUNS, "0s"),
        (MAX_SIZE_MB, "0"),
    ]);
    assert_eq!(
        found,
        Err(StepVarsError::ZeroDuration {
            variable: KEEP_RUNS,
            value: "0s".to_owned()
        })
    );

    // (e) With a valid `keep_runs` as well: the size.
    let found = from_step(&[
        (DATA_ROOT, ROOT),
        (KEEP_LOGS, "1d"),
        (KEEP_RUNS, "1d"),
        (MAX_SIZE_MB, "0"),
    ]);
    assert_eq!(
        found,
        Err(StepVarsError::NotASize {
            variable: MAX_SIZE_MB,
            value: "0".to_owned()
        })
    );
}

#[test]
fn case_12_step_vars_gives_the_pairs_that_from_step_reads_back() {
    let pair = |key: &'static str, value: &str| (key, value.to_owned());
    let cases = [
        (
            config_with_rules(),
            vec![
                pair("PRUNE_DATA_ROOT", "/srv/pero/data/"),
                pair("PRUNE_KEEP_LOGS", "30d"),
                pair("PRUNE_KEEP_RUNS", "36h"),
                pair("PRUNE_MAX_SIZE_MB", "100"),
            ],
        ),
        (
            config(&[]),
            vec![pair("PRUNE_DATA_ROOT", "/srv/pero/data/")],
        ),
        (
            config(&[("PERO_DAEMON_KEEP_RUNS", "90m")]),
            vec![
                pair("PRUNE_DATA_ROOT", "/srv/pero/data/"),
                pair("PRUNE_KEEP_RUNS", "90m"),
            ],
        ),
    ];
    for (config, expected) in cases {
        let pairs = step_vars(&config);
        assert_eq!(pairs, expected);
        for (key, _) in &pairs {
            assert!(
                VarName::new(*key).is_ok(),
                "{key} is no name of a variable of a space"
            );
        }
        let in_a_step = pairs
            .iter()
            .map(|(key, value)| (format!("PERO_VAR_{key}"), value.clone()));
        assert_eq!(
            PruneSettings::from_step(in_a_step),
            Ok(PruneSettings::from_config(&config))
        );
    }
}

#[test]
fn case_13_a_rule_of_zero_is_refused_before_anything_is_looked_at() {
    let tmp = Tmp::new();
    assert!(!exists(tmp.root()));
    for (logs, runs, rule) in [
        (Some("0s"), Some("0s"), "keep_logs"),
        (None, Some("0s"), "keep_runs"),
        (None, None, "max_size_bytes"),
    ] {
        let settings = rules_for(tmp.root(), logs, runs, Some(0));
        // `settings()` asserts that no line was written.
        let refused = tmp.call(Proof::NoFolder, &settings, &tmp.ctx()).settings();
        assert_eq!(refused, SettingsError::ZeroRule { rule });
        assert!(!exists(tmp.root()), "the data root was created");
    }
}
