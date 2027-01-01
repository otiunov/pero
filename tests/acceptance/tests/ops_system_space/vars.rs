//! What the daemon gives the system space: the cases 7 to 13 and 51 to 53 (specification,
//! sections 5.2, 5.3 and 6.2, V1 to V5, V7, N1 and N2). No process is started and no file is
//! looked at but the main file of a case, which lies in the temporary folder of the test.
//! The executable that `system_vars` is given is a text: the function asks nothing of the
//! file system.

use std::collections::BTreeSet;

use pero_config::Config;
use pero_contracts::workflow::VarName;
use pero_ops::{
    PERO_EXE_VAR, PruneSettings, SystemNotify, SystemVars, SystemVarsError, step_vars,
    system_notify, system_vars,
};

use crate::support::{
    NOTIFY_TEXT, RULES, Tmp, VARS_TEXT, cfg, chat, hook, main_cfg, pairs_of, prefixed, tell, var,
};

/// `system_vars(config, executable)`, which must not refuse.
#[track_caller]
fn vars_of(config: &Config, executable: &str) -> SystemVars {
    match system_vars(config, executable) {
        Ok(vars) => vars,
        Err(error) => panic!("system_vars refused {executable:?}: {error:?}"),
    }
}

#[test]
fn case_07_the_key_of_the_executable() {
    assert_eq!(PERO_EXE_VAR, "PERO_EXE");
    assert!(
        VarName::new(PERO_EXE_VAR).is_ok(),
        "PERO_EXE_VAR is no name of a variable of a space"
    );
    assert!(!PERO_EXE_VAR.starts_with("PRUNE_"));
}

#[test]
fn case_08_without_rules_the_pairs_are_the_executable_and_the_data_root() {
    let tmp = Tmp::new();
    let config = cfg(&tmp, &[]);

    let found = vars_of(&config, "/opt/pero/bin/pero");

    assert_eq!(config.data_root(), tmp.root());
    assert_eq!(
        found.pairs,
        pairs_of(&[
            ("PERO_EXE", "/opt/pero/bin/pero"),
            ("PRUNE_DATA_ROOT", &tmp.root()),
        ])
    );
    assert_eq!(found.reserved, Vec::<VarName>::new());
}

#[test]
fn case_09_with_rules_the_pairs_of_step_vars_follow_the_executable() {
    let tmp = Tmp::new();
    let config = cfg(&tmp, &RULES);

    let found = vars_of(&config, "/opt/pero/bin/pero");

    assert_eq!(
        found.pairs,
        pairs_of(&[
            ("PERO_EXE", "/opt/pero/bin/pero"),
            ("PRUNE_DATA_ROOT", &tmp.root()),
            ("PRUNE_KEEP_LOGS", "30d"),
            ("PRUNE_KEEP_RUNS", "90d"),
            ("PRUNE_MAX_SIZE_MB", "100"),
        ])
    );
    // The pairs after the first are those of `step_vars`, key for key and value for value.
    let of_the_step: Vec<(String, String)> = step_vars(&config)
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value))
        .collect();
    assert_eq!(found.pairs[1..], of_the_step[..]);
    assert_eq!(found.reserved, Vec::<VarName>::new());
}

#[test]
fn case_10_a_text_that_is_no_path_of_an_executable_is_refused() {
    let tmp = Tmp::new();
    let config = cfg(&tmp, &[]);
    let control = |text: &str| {
        Err(SystemVarsError::ControlCharacter {
            value: text.to_owned(),
        })
    };
    let relative = |text: &str| {
        Err(SystemVarsError::NotAbsolute {
            value: text.to_owned(),
        })
    };

    // (a)
    let found = system_vars(&config, "");
    assert_eq!(found, Err(SystemVarsError::Empty), "(a)");
    assert_eq!(
        SystemVarsError::Empty.to_string(),
        "the path of the executable is empty"
    );

    // (b)
    let found = system_vars(&config, "/a\nb");
    assert_eq!(found, control("/a\nb"), "(b)");
    match found {
        Err(error) => assert_eq!(
            error.to_string(),
            r#"the path of the executable "/a\nb" holds a control character"#
        ),
        Ok(vars) => panic!("(b): expected an error, got {vars:?}"),
    }

    // (c)
    assert_eq!(system_vars(&config, "/a\u{7f}"), control("/a\u{7f}"), "(c)");

    // (d)
    let found = system_vars(&config, "pero");
    assert_eq!(found, relative("pero"), "(d)");
    match found {
        Err(error) => assert_eq!(
            error.to_string(),
            r#"the path of the executable "pero" is not absolute"#
        ),
        Ok(vars) => panic!("(d): expected an error, got {vars:?}"),
    }

    // (e)
    assert_eq!(system_vars(&config, "./pero"), relative("./pero"), "(e)");

    // (f) The order of V3: a control character is looked for before the first character.
    assert_eq!(system_vars(&config, "a\tb"), control("a\tb"), "(f)");
}

#[test]
fn case_11_a_path_is_taken_as_it_is_written() {
    let tmp = Tmp::new();
    let config = cfg(&tmp, &[]);
    // (b) Nothing is at `TMP/no/such`.
    let nowhere = tmp.at("no/such");

    for executable in ["/opt/a b/$x/../pe'ro*", nowhere.as_str()] {
        let found = vars_of(&config, executable);
        assert_eq!(
            found.pairs.first(),
            Some(&("PERO_EXE".to_owned(), executable.to_owned())),
            "{executable:?}"
        );
    }
}

#[test]
fn case_12_every_pair_is_a_variable_that_a_space_may_have() {
    let tmp = Tmp::new();
    let config = main_cfg(&tmp, VARS_TEXT, &RULES);

    let found = vars_of(&config, "/opt/pero");

    assert!(!found.pairs.is_empty());
    let mut seen = BTreeSet::new();
    for (key, value) in &found.pairs {
        assert!(
            VarName::new(key.as_str()).is_ok(),
            "{key:?} is no name of a variable of a space"
        );
        assert!(seen.insert(key.as_str()), "the key {key:?} comes twice");
        assert!(
            !value.chars().any(char::is_control),
            "the value {value:?} of {key} holds a control character"
        );
    }
}

#[test]
fn case_13_the_step_reads_the_pairs_as_the_settings_of_the_configuration() {
    let (a, b, c, d) = (Tmp::new(), Tmp::new(), Tmp::new(), Tmp::new());
    let configs = [
        ("(a)", cfg(&a, &[])),
        ("(b)", cfg(&b, &RULES)),
        ("(c)", main_cfg(&c, VARS_TEXT, &[])),
        ("(d)", main_cfg(&d, VARS_TEXT, &RULES)),
    ];

    for (part, config) in &configs {
        let pairs = vars_of(config, "/opt/a b/pero").pairs;
        let of_the_configuration = PruneSettings::from_config(config);
        assert_eq!(
            PruneSettings::from_step(prefixed(&pairs)),
            Ok(of_the_configuration.clone()),
            "{part}"
        );
        if *part == "(a)" || *part == "(c)" {
            // No rule: the `PRUNE_KEEP_RUNS` of the main file of (c) did not become one.
            assert_eq!(of_the_configuration.keep_logs, None, "{part}");
            assert_eq!(of_the_configuration.keep_runs, None, "{part}");
            assert_eq!(of_the_configuration.max_size_bytes, None, "{part}");
        } else {
            assert!(of_the_configuration.keep_logs.is_some(), "{part}");
            assert!(of_the_configuration.keep_runs.is_some(), "{part}");
            assert!(of_the_configuration.max_size_bytes.is_some(), "{part}");
        }
    }
}

#[test]
fn case_51_the_variables_of_the_main_file_follow_in_the_order_of_their_keys() {
    let tmp = Tmp::new();
    // The value with `/` stays in the test process: it is handed to no call of a sandbox.
    let config = main_cfg(&tmp, "[vars]\nREGION = \"eu\"\nBUCKET = \"s3://b\"\n", &[]);

    let found = vars_of(&config, "/opt/pero");

    assert_eq!(
        found.pairs,
        pairs_of(&[
            ("PERO_EXE", "/opt/pero"),
            ("PRUNE_DATA_ROOT", &tmp.root()),
            ("BUCKET", "s3://b"),
            ("REGION", "eu"),
        ])
    );
    assert_eq!(found.reserved, Vec::<VarName>::new());
}

#[test]
fn case_52_the_names_of_the_daemon_are_not_taken_from_the_main_file() {
    let tmp = Tmp::new();
    let config = main_cfg(&tmp, VARS_TEXT, &[]);

    let found = vars_of(&config, "/opt/pero");

    assert_eq!(
        found.pairs,
        pairs_of(&[
            ("PERO_EXE", "/opt/pero"),
            ("PRUNE_DATA_ROOT", &tmp.root()),
            ("BUCKET", "backups"),
            ("MY_PRUNE_X", "m"),
            ("PRUNES", "kept"),
            ("REGION", "eu"),
        ])
    );
    assert_eq!(
        found.reserved,
        vec![
            var("PERO_EXE"),
            var("PRUNE_DATA_ROOT"),
            var("PRUNE_EXTRA"),
            var("PRUNE_KEEP_RUNS"),
        ]
    );
}

#[test]
fn case_53_the_system_space_takes_the_commands_that_name_no_secret() {
    // (a)
    assert_eq!(
        system_notify(&[]),
        SystemNotify {
            commands: Vec::new(),
            with_secrets: Vec::new(),
        },
        "(a)"
    );

    // (b) Nothing but the secrets of an entry is looked at: not its working directory.
    let in_tools = hook("tell failed", Some("tools"), &[]);
    let two_secrets = hook("tell chat", None, &["CHAT_TOKEN", "CHAT_ROOM"]);
    let list = [tell(), chat(), in_tools.clone(), two_secrets];
    assert_eq!(
        system_notify(&list),
        SystemNotify {
            commands: vec![tell(), in_tools],
            with_secrets: vec![1, 3],
        },
        "(b)"
    );

    // (c)
    assert_eq!(
        system_notify(&[chat(), chat()]),
        SystemNotify {
            commands: Vec::new(),
            with_secrets: vec![0, 1],
        },
        "(c)"
    );

    // (d) The two lists of a main file.
    let tmp = Tmp::new();
    let config = main_cfg(&tmp, NOTIFY_TEXT, &[]);
    assert_eq!(config.notify_failed().len(), 2, "(d): notify.failed");
    assert_eq!(config.notify_recovered().len(), 1, "(d): notify.recovered");

    let failed = system_notify(config.notify_failed());
    assert_eq!(failed.commands.len(), 1, "(d): failed");
    assert_eq!(failed.commands[0].run, "tell mail", "(d): failed");
    assert_eq!(failed.commands[0], config.notify_failed()[1], "(d): failed");
    assert_eq!(failed.with_secrets, vec![0], "(d): failed");

    let recovered = system_notify(config.notify_recovered());
    assert_eq!(recovered.commands, Vec::new(), "(d): recovered");
    assert_eq!(recovered.with_secrets, vec![0], "(d): recovered");
}
