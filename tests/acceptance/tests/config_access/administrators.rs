//! Cases 4 to 19: the key `administrators` of the main file. What is accepted (M2, M9 to
//! M11, N1, N3 to N5, R4), what the reader refuses (M3, S1, D20), which values are refused
//! and in which order (M4 to M8, N2), and the chains of the errors (section 5.4, G2).
//!
//! In a text of a file `\n` is a line feed. A text that holds a backslash of its own is
//! written as a raw string, so that the backslash is in the file: `r#"["a\tb"]"#` gives the
//! file a backslash and the letter t, which TOML reads as a tab.

use std::fmt::Debug;

use pero_config::{Config, ConfigError, SETTINGS};

use crate::support::{
    ADMINS, At, admins, assert_file, assert_value, case_folder, chain, control, empty, g,
    has_control, in_file, loaded, refused, set, twice, u, unknown_field,
};

#[test]
fn case_04_a_main_file_without_the_key_or_with_an_empty_one_names_nobody() {
    let case = case_folder();

    let without_a_file = loaded("no main file", Config::load(None, &case.roots()));
    assert!(without_a_file.administrators().is_empty());

    assert!(
        case.loaded_config().administrators().is_empty(),
        "the empty main file"
    );

    let texts = [
        "# nothing\n",
        "max_steps = 4\n[vars]\nA = \"b\"\n",
        "[administrators]\n",
        "administrators = {}\n",
        "[administrators]\nusers = []\ngroups = []\n",
        "[administrators]\nusers = []\n",
        "administrators = { groups = [] }\n",
    ];
    for text in texts {
        case.main(text);
        let config = loaded(&format!("config() of {text:?}"), case.config(&[]));
        assert!(config.administrators().is_empty(), "{text:?}");
        loaded(&format!("client() of {text:?}"), case.client(&[]));
    }
}

#[test]
fn case_05_every_form_of_toml_gives_the_same_administrators() {
    let texts = [
        ADMINS,
        "administrators = { users = [\"carol\"], groups = [\"ops\", \"Domain Admins\"] }\n",
        "administrators.users = [\"carol\"]\nadministrators.groups = [\"ops\", \"Domain Admins\"]\n",
        "[administrators]\ngroups = [\n  \"ops\",\n  'Domain Admins',\n]\nusers = [\"carol\"]\n",
        "max_steps = 4\n\n[vars]\nA = \"b\"\n\n[administrators]\nusers = [\"carol\"]\n\
         groups = [\"ops\", \"Domain Admins\"]\n\n[pools]\ndb = 2\n",
    ];
    for text in texts {
        let case = case_folder();
        case.main(text);

        let config = loaded(&format!("config() of {text:?}"), case.config(&[]));
        assert_eq!(config.administrators(), &admins(), "{text:?}");
        // The users first, then the groups, each in the byte order of the names.
        let in_order: Vec<_> = config.administrators().iter().cloned().collect();
        assert_eq!(
            in_order,
            [u("carol"), g("Domain Admins"), g("ops")],
            "{text:?}"
        );

        let client = loaded(&format!("client() of {text:?}"), case.client(&[]));
        assert_eq!(client.file(), config.file(), "{text:?}");
        assert_eq!(client.socket(), config.socket(), "{text:?}");
        assert_eq!(client.log_level(), config.log_level(), "{text:?}");
    }
}

#[test]
fn case_06_one_of_the_two_keys_may_stand_alone() {
    let case = case_folder();

    case.main("[administrators]\ngroups = [\"ops\"]\n");
    assert_eq!(case.loaded_config().administrators(), &set(&[g("ops")]));

    case.main("[administrators]\nusers = [\"carol\", \"dave\"]\n");
    assert_eq!(
        case.loaded_config().administrators(),
        &set(&[u("carol"), u("dave")])
    );
}

#[test]
fn case_07_a_name_is_taken_as_it_is_written() {
    let case = case_folder();
    // U+00E9 is one character, U+0301 the combining acute accent and U+00A0 a space that
    // does not break: the three are in the file as themselves.
    case.main(concat!(
        "[administrators]\n",
        r#"users = [" carol ", "CORP\\dave", "erin@corp.example", "uid:1000", ""#,
        "\u{e9}",
        r#"", "1001", "Carol", "root", "a\"b", "e"#,
        "\u{301}",
        r#""]"#,
        "\n",
        r#"groups = ['Domain Users', 'a.b', 'x:y', ""#,
        "\u{a0}",
        r#"", " "]"#,
        "\n",
    ));

    // Nothing is trimmed, changed in case or in Unicode form, or looked up.
    let expected = set(&[
        u(" carol "),
        u("CORP\\dave"),
        u("erin@corp.example"),
        u("uid:1000"),
        u("\u{e9}"),
        u("1001"),
        u("Carol"),
        u("root"),
        u("a\"b"),
        u("e\u{301}"),
        g("Domain Users"),
        g("a.b"),
        g("x:y"),
        g("\u{a0}"),
        g(" "),
    ]);
    assert_eq!(expected.len(), 15);
    assert_eq!(case.loaded_config().administrators(), &expected);
}

#[test]
fn case_08_the_same_text_as_a_user_and_as_a_group_names_two_subjects() {
    let case = case_folder();
    case.main("[administrators]\nusers = [\"ops\"]\ngroups = [\"ops\"]\n");
    assert_eq!(
        case.loaded_config().administrators(),
        &set(&[u("ops"), g("ops")])
    );
}

#[test]
fn case_09_a_path_line_in_front_of_the_main_file_changes_the_path_and_nothing_else() {
    let case = case_folder();

    case.main(ADMINS);
    let before = case.loaded_config();

    case.main(format!("path = \"/opt/bin:/usr/bin\"\n{ADMINS}"));
    let after = case.loaded_config();

    assert_eq!(after.path(), "/opt/bin:/usr/bin");
    assert_eq!(after.administrators(), before.administrators());
    assert_eq!(after.administrators(), &admins());
}

/// The seventeen values of a `Config` that case 10 compares: every one but the
/// administrators.
fn other_values(config: &Config) -> impl PartialEq + Debug + '_ {
    (
        (
            config.file(),
            config.spaces_root(),
            config.apps_root(),
            config.data_root(),
            config.socket(),
            config.path(),
        ),
        (
            config.max_steps(),
            config.keep_logs(),
            config.keep_runs(),
            config.max_size_mb(),
            config.log_level(),
        ),
        (
            config.timezone(),
            config.schedules_on(),
            config.vars(),
            config.pools(),
            config.notify_failed(),
            config.notify_recovered(),
        ),
    )
}

#[test]
fn case_10_two_configs_are_equal_only_when_their_administrators_are_equal() {
    let case = case_folder();
    let load = |text: &str| {
        case.main(text);
        loaded(&format!("config() of {text:?}"), case.config(&[]))
    };

    let first = load(ADMINS);
    let second = load("[administrators]\nusers = [\"carol\"]\ngroups = [\"ops\"]\n");
    let third =
        load("[administrators]\ngroups = [\"Domain Admins\", \"ops\"]\nusers = [\"carol\"]\n");
    let fourth = load("");

    assert_ne!(first, second);
    // The order of the elements and the order of the two keys do not show in the value.
    assert_eq!(first, third);
    assert_ne!(first, fourth);
    assert!(fourth.administrators().is_empty());

    // No other value of a `Config` depends on the key.
    let body = "max_steps = 4\nkeep_logs = \"30d\"\ntimezone = \"UTC\"\nschedules_on = false\n\n\
                [vars]\nA = \"b\"\n\n[pools]\ndb = 2\n";
    let without = load(body);
    let with = load(&format!("{body}\n{ADMINS}"));

    assert_eq!(other_values(&without), other_values(&with));
    assert_eq!(with.max_steps(), 4);
    assert_ne!(without, with);
}

#[test]
fn case_11_a_value_of_the_wrong_type_is_refused_by_the_reader() {
    // The third row is the one that a reader without the guard against arrays would accept,
    // by the position of the two lists. For an element that is no string only the line is
    // fixed, and for a value that is written with a table header only the variant.
    let rows = [
        ("administrators = \"carol\"\n", At::Place(1, 18)),
        ("administrators = [\"carol\"]\n", At::Place(1, 18)),
        (
            "administrators = [[\"carol\"], [\"ops\"]]\n",
            At::Place(1, 18),
        ),
        ("administrators = 1\n", At::Place(1, 18)),
        ("administrators = true\n", At::Place(1, 18)),
        ("[administrators]\nusers = \"carol\"\n", At::Place(2, 9)),
        (
            "[administrators]\nusers = { carol = true }\n",
            At::Place(2, 9),
        ),
        ("[administrators]\ngroups = 7\n", At::Place(2, 10)),
        ("[administrators]\nusers = [\"carol\", 7]\n", At::Line(2)),
        (
            "[administrators]\nusers = [{ name = \"carol\" }]\n",
            At::Line(2),
        ),
        ("[administrators]\nusers = [[\"carol\"]]\n", At::Line(2)),
        ("[administrators.users]\ncarol = \"x\"\n", At::Anywhere),
        ("[[administrators]]\nusers = [\"carol\"]\n", At::Anywhere),
    ];
    for (text, at) in rows {
        let case = case_folder();
        case.main(text);
        for (load, result) in case.both_loads(&[]) {
            assert_file(
                &format!("case 11, {load} of {text:?}"),
                result,
                &case.mf(),
                at,
                None,
            );
        }
    }
}

#[test]
fn case_12_an_unknown_key_of_the_table_is_refused_at_the_key() {
    // `tokens` is a key of a later wave: nothing of it is accepted and ignored.
    let rows = [
        (
            "[administrators]\nusers = [\"carol\"]\ntokens = [\"x\"]\n",
            (3, 1),
            "tokens",
        ),
        ("[administrators]\nuser = [\"carol\"]\n", (2, 1), "user"),
        ("[administrators]\nUsers = [\"carol\"]\n", (2, 1), "Users"),
        ("administrators = { group = [\"ops\"] }\n", (1, 20), "group"),
        ("[administrators.tokens]\na = 1\n", (1, 17), "tokens"),
        ("[administrators]\nreader = [\"carol\"]\n", (2, 1), "reader"),
    ];
    for (text, (line, column), key) in rows {
        let case = case_folder();
        case.main(text);
        for (load, result) in case.both_loads(&[]) {
            assert_file(
                &format!("case 12, {load} of {text:?}"),
                result,
                &case.mf(),
                At::Place(line, column),
                Some(&unknown_field(key)),
            );
        }
    }
}

#[test]
fn case_13_a_key_or_a_table_that_comes_twice_is_refused_at_the_line_of_the_second() {
    let texts = [
        "[administrators]\nusers = [\"a\"]\n[administrators]\ngroups = [\"b\"]\n",
        "[administrators]\nusers = [\"a\"]\nusers = [\"b\"]\n",
    ];
    for text in texts {
        let case = case_folder();
        case.main(text);
        for (load, result) in case.both_loads(&[]) {
            assert_file(
                &format!("case 13, {load} of {text:?}"),
                result,
                &case.mf(),
                At::Line(3),
                None,
            );
        }
    }
}

#[test]
fn case_14_access_and_the_other_spellings_are_no_keys_of_the_main_file() {
    let rows = [
        ("[access.users]\nalice = \"member\"\n", (1, 2), "access"),
        (
            "access = { users = { alice = \"member\" } }\n",
            (1, 1),
            "access",
        ),
        ("admins = [\"carol\"]\n", (1, 1), "admins"),
        ("administrator = [\"carol\"]\n", (1, 1), "administrator"),
        (
            "Administrators = { users = [\"carol\"] }\n",
            (1, 1),
            "Administrators",
        ),
    ];
    for (text, (line, column), key) in rows {
        let case = case_folder();
        case.main(text);
        for (load, result) in case.both_loads(&[]) {
            assert_file(
                &format!("case 14, {load} of {text:?}"),
                result,
                &case.mf(),
                At::Place(line, column),
                Some(&unknown_field(key)),
            );
        }
    }
}

#[test]
fn case_15_an_empty_name_and_a_name_with_a_control_character_are_refused_at_the_element() {
    // In the fourth row and in the sixth to the ninth the file holds an escape of TOML: a
    // backslash and what follows it. In the fifth row the file holds the tab itself.
    let rows = [
        (
            "[administrators]\nusers = [\"carol\", \"\"]\n".to_owned(),
            (2, 19),
            empty(),
        ),
        (
            "[administrators]\ngroups = [\"\"]\n".to_owned(),
            (2, 11),
            empty(),
        ),
        (
            "[administrators]\ngroups = ['']\n".to_owned(),
            (2, 11),
            empty(),
        ),
        (
            concat!("[administrators]\n", r#"groups = ["a\tb"]"#, "\n").to_owned(),
            (2, 11),
            control("a\tb"),
        ),
        (
            "[administrators]\ngroups = [\"a\tb\"]\n".to_owned(),
            (2, 11),
            control("a\tb"),
        ),
        (
            concat!(
                "[administrators]\nusers = [\n  \"ok\",\n",
                r#"  "a\u0085b","#,
                "\n]\n"
            )
            .to_owned(),
            (4, 3),
            control("a\u{85}b"),
        ),
        (
            concat!("[administrators]\n", r#"users = ["\u007F"]"#, "\n").to_owned(),
            (2, 10),
            control("\u{7f}"),
        ),
        (
            concat!("[administrators]\n", r#"users = ["\u0000"]"#, "\n").to_owned(),
            (2, 10),
            control("\0"),
        ),
        (
            concat!("[administrators]\n", r#"users = ["a\nb"]"#, "\n").to_owned(),
            (2, 10),
            control("a\nb"),
        ),
        (
            "administrators = { users = [\"x\"], groups = [\"\"] }\n".to_owned(),
            (1, 45),
            empty(),
        ),
    ];
    for (text, (line, column), source) in rows {
        let case = case_folder();
        case.main(&text);
        for (load, result) in case.both_loads(&[]) {
            assert_value(
                &format!("case 15, {load} of {text:?}"),
                result,
                "administrators",
                in_file(&case.mf(), line, column),
                source.clone(),
            );
        }

        // The chain is one line, whatever the name holds.
        let error = refused(&format!("case 15, config() of {text:?}"), case.config(&[]));
        let chain = chain(&error);
        assert!(
            !has_control(&chain),
            "case 15, {text:?}: the chain {chain:?} holds a control character"
        );
    }
}

#[test]
fn case_16_a_name_twice_in_one_list_is_refused_at_the_later_element() {
    let rows = [
        (
            "[administrators]\nusers = [\"carol\", \"dave\", \"carol\"]\n",
            (2, 27),
            "carol",
        ),
        (
            "[administrators]\nusers = [\"ops\"]\ngroups = [\"ops\",\n  \"ops\"]\n",
            (4, 3),
            "ops",
        ),
        ("[administrators]\nusers = [\"a\", 'a']\n", (2, 15), "a"),
        (
            "[administrators]\ngroups = [\"x\", \"y\", \"x\", \"y\"]\n",
            (2, 21),
            "x",
        ),
    ];
    for (text, (line, column), name) in rows {
        let case = case_folder();
        case.main(text);
        for (load, result) in case.both_loads(&[]) {
            assert_value(
                &format!("case 16, {load} of {text:?}"),
                result,
                "administrators",
                in_file(&case.mf(), line, column),
                twice(name),
            );
        }
    }

    // Another case, one more space and the other kind are not twice.
    let case = case_folder();
    case.main(
        "[administrators]\nusers = [\"carol\", \"Carol\", \"carol \"]\ngroups = [\"carol\"]\n",
    );
    let config = case.loaded_config();
    assert_eq!(config.administrators().len(), 4);
    assert_eq!(
        config.administrators(),
        &set(&[u("carol"), u("Carol"), u("carol "), g("carol")])
    );
}

#[test]
fn case_17_the_order_of_the_checks_in_the_main_file() {
    let case = case_folder();
    let mf = case.mf();

    // (a) Users before groups, whatever the order of the file.
    case.main("[administrators]\ngroups = [\"\"]\nusers = [\"a\", \"a\"]\n");
    assert_value(
        "case 17 (a)",
        case.config(&[]),
        "administrators",
        in_file(&mf, 3, 15),
        twice("a"),
    );

    // (b) The first element that is refused.
    case.main("[administrators]\nusers = [\"b\", \"b\", \"\"]\n");
    assert_value(
        "case 17 (b)",
        case.config(&[]),
        "administrators",
        in_file(&mf, 2, 15),
        twice("b"),
    );

    // (c) The text of a name before its repetition.
    case.main("[administrators]\nusers = [\"\", \"\"]\n");
    assert_value(
        "case 17 (c)",
        case.config(&[]),
        "administrators",
        in_file(&mf, 2, 10),
        empty(),
    );

    // (d) `notify` stands before `administrators`.
    case.main(
        "[administrators]\nusers = [\"\"]\n[[notify.failed]]\nrun = \"\"\ntimeout = \"1m\"\n",
    );
    for (load, result) in case.both_loads(&[]) {
        assert_value(
            &format!("case 17 (d), {load}"),
            result,
            "notify",
            in_file(&mf, 4, 7),
            empty(),
        );
    }

    // (e) So does every other value of the main file.
    case.main("log_level = \"loud\"\n[administrators]\nusers = [\"\"]\n");
    match case.config(&[]) {
        Err(ConfigError::Value { setting, .. }) => assert_eq!(setting, "log_level", "case 17 (e)"),
        other => panic!("case 17 (e): expected ConfigError::Value, got {other:?}"),
    }

    // (f) Before an unknown variable and before a variable with a refused value.
    case.main("[administrators]\nusers = [\"\"]\n");
    let pairs = [("PERO_DAEMON_ZZZ", "1"), ("PERO_DAEMON_MAX_STEPS", "0")];
    for (load, result) in case.both_loads(&pairs) {
        assert_value(
            &format!("case 17 (f), {load}"),
            result,
            "administrators",
            in_file(&mf, 2, 10),
            empty(),
        );
    }

    // (g) A fault of the document before every value.
    case.main("[administrators]\nusers = [\"\"]\ngroups = 1\n");
    assert_file("case 17 (g)", case.config(&[]), &mf, At::Place(3, 10), None);
}

#[test]
fn case_18_no_variable_sets_the_key_and_the_table_of_settings_has_no_row_for_it() {
    let case = case_folder();
    case.main(ADMINS);

    let variables = [
        "PERO_DAEMON_ADMINISTRATORS",
        "PERO_DAEMON_ACCESS",
        "PERO_DAEMON_ADMINISTRATORS_USERS",
    ];
    for expected in variables {
        for (load, result) in case.both_loads(&[(expected, "carol")]) {
            match result {
                Err(ConfigError::UnknownVariable { variable }) => {
                    assert_eq!(variable, expected, "case 18, {load}");
                }
                other => panic!(
                    "case 18, {load} with {expected}: expected ConfigError::UnknownVariable, got \
                     {other:?}"
                ),
            }
        }
    }

    // A walk over the rows, which are not counted.
    for row in SETTINGS {
        assert_ne!(row.name, "administrators");
        assert_ne!(row.name, "access");
        assert_ne!(row.variable, "PERO_DAEMON_ADMINISTRATORS");
        assert_ne!(row.variable, "PERO_DAEMON_ACCESS");
    }
}

#[test]
fn case_19_the_chains_of_the_errors_of_the_main_file() {
    let case = case_folder();
    let mf = case.mf();

    case.main("[administrators]\nusers = [\"carol\", \"dave\", \"carol\"]\n");
    assert_eq!(
        chain(&refused("case 19, the first", case.config(&[]))),
        format!(
            "the setting administrators is not valid in the configuration file {mf}, line 2, \
             column 27: \"carol\" is named twice"
        )
    );

    case.main("[administrators]\ngroups = [\"\"]\n");
    assert_eq!(
        chain(&refused("case 19, the second", case.client(&[]))),
        format!(
            "the setting administrators is not valid in the configuration file {mf}, line 2, \
             column 11: the value is empty"
        )
    );

    // The file holds the escape of TOML for a tab, and the chain a backslash and the letter
    // t: the text of the name as `{:?}` writes it.
    case.main(concat!("[administrators]\n", r#"groups = ["a\tb"]"#, "\n"));
    assert_eq!(
        chain(&refused("case 19, the third", case.config(&[]))),
        format!(
            "the setting administrators is not valid in the configuration file {mf}, line 2, \
             column 11: {} holds a control character",
            r#""a\tb""#
        )
    );
}
