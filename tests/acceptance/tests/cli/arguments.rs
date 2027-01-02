//! Cases 1 to 6: the argument types of the five commands (specification, 5.1, G6 and G7).
//!
//! The arguments are parsed by the wrapper of `support`, a `clap::Parser` that flattens the
//! argument type: the grammar that the binary puts behind `pero <command>`. No process is
//! started and nothing is served.

use pero_api::cli::{OutputArgs, ReloadArgs, RunArgs, SecretsArgs, StatusArgs, VarsArgs};

use crate::support::{assert_refused, parse, parsed, space, workflow};

/// `--json` as the field of an argument type.
fn json(on: bool) -> OutputArgs {
    OutputArgs { json: on }
}

#[test]
fn case_01_status_takes_no_argument_and_the_flag_json() {
    assert_eq!(
        parsed::<StatusArgs>(&[]),
        StatusArgs {
            output: json(false)
        }
    );
    assert_eq!(
        parsed::<StatusArgs>(&["--json"]),
        StatusArgs { output: json(true) }
    );
}

#[test]
fn case_02_status_refuses_an_argument_a_second_json_a_value_and_an_unknown_option() {
    // The last one is not in the list of the case: 5.1 says that `OutputArgs` has no short
    // option, so `-j` is an unknown option as well.
    let usages: [&[&str]; 5] = [
        &["extra"],
        &["--json", "--json"],
        &["--json=true"],
        &["--jsn"],
        &["-j"],
    ];

    for args in usages {
        assert_refused::<StatusArgs>(args);
    }
}

#[test]
fn case_03_reload_takes_an_optional_space_with_json_before_or_after_it() {
    let team = || Some(space("team"));

    assert_eq!(
        parsed::<ReloadArgs>(&[]),
        ReloadArgs {
            space: None,
            output: json(false)
        }
    );
    assert_eq!(
        parsed::<ReloadArgs>(&["team"]),
        ReloadArgs {
            space: team(),
            output: json(false)
        }
    );
    assert_eq!(
        parsed::<ReloadArgs>(&["team", "--json"]),
        ReloadArgs {
            space: team(),
            output: json(true)
        }
    );
    assert_eq!(
        parsed::<ReloadArgs>(&["--json", "team"]),
        ReloadArgs {
            space: team(),
            output: json(true)
        }
    );
}

#[test]
fn case_04_a_surplus_argument_a_name_that_is_no_space_and_a_missing_space_are_refused() {
    assert_refused::<ReloadArgs>(&["team", "other"]);
    assert_refused::<ReloadArgs>(&["Not A Space"]);

    assert_refused::<SecretsArgs>(&[]);
    assert_refused::<SecretsArgs>(&["team", "other"]);

    assert_refused::<VarsArgs>(&[]);
    assert_refused::<VarsArgs>(&["team", "other"]);
}

#[test]
fn case_05_secrets_vars_and_run_take_their_names_and_the_flag_json() {
    assert_eq!(
        parsed::<SecretsArgs>(&["team"]),
        SecretsArgs {
            space: space("team"),
            output: json(false)
        }
    );
    assert_eq!(
        parsed::<SecretsArgs>(&["--json", "team"]),
        SecretsArgs {
            space: space("team"),
            output: json(true)
        }
    );

    assert_eq!(
        parsed::<VarsArgs>(&["team"]),
        VarsArgs {
            space: space("team"),
            output: json(false)
        }
    );
    assert_eq!(
        parsed::<VarsArgs>(&["--json", "team"]),
        VarsArgs {
            space: space("team"),
            output: json(true)
        }
    );

    let run = |on: bool| RunArgs {
        space: space("demo"),
        workflow: workflow("hello"),
        output: json(on),
        params: pero_api::cli::ParamArgs::default(),
    };
    assert_eq!(parsed::<RunArgs>(&["demo", "hello"]), run(false));
    assert_eq!(parsed::<RunArgs>(&["demo", "hello", "--json"]), run(true));
    // G6: the flag may also stand between the positional arguments.
    assert_eq!(parsed::<RunArgs>(&["demo", "--json", "hello"]), run(true));
    assert_refused::<RunArgs>(&["demo"]);
}

/// `parse` of `["--help"]`: an `Err` whose `exit_code()` is 0 and whose rendered text holds
/// `--json`.
#[track_caller]
fn assert_help_names_json<A: clap::Args + std::fmt::Debug>() {
    match parse::<A>(&["--help"]) {
        Ok(parsed) => panic!("--help is accepted as {parsed:?}"),
        Err(error) => {
            assert_eq!(error.exit_code(), 0, "{error}");
            let rendered = error.render().to_string();
            assert!(rendered.contains("--json"), "{rendered}");
        }
    }
}

#[test]
fn case_06_the_help_of_every_argument_type_ends_with_0_and_names_json() {
    assert_help_names_json::<StatusArgs>();
    assert_help_names_json::<ReloadArgs>();
    assert_help_names_json::<SecretsArgs>();
    assert_help_names_json::<VarsArgs>();
    assert_help_names_json::<RunArgs>();
}
