//! Cases 1 to 10: the arguments types of the four commands (specification, 5.1, 5.2, 5.6,
//! ARG1 to ARG7 and PAR1 to PAR6).
//!
//! Every case is a `parse` through the wrapper of `support` and sends nothing: an arguments
//! type that is not built cannot be given to a function, which is PAR6 for the cases 2 to 4.
//! No process is started and nothing is served.

use clap::error::ErrorKind;
use pero_api::cli::{CancelArgs, OutputArgs, ParamArgs, RerunArgs, ResumeArgs, RunArgs};
use pero_contracts::RunId;
use pero_contracts::workflow::ParamName;

use crate::kit::{
    DONE, JSON_HELP, LIVE, LOST, PARAM_HELP, has_line, line_with, no_equals, refused_as, rendered,
    run_id, step, values,
};
use crate::support::{assert_refused, parse, parsed, space, workflow};

/// `--json` as the field of an arguments type.
fn json(on: bool) -> OutputArgs {
    OutputArgs { json: on }
}

/// The text of the error of `clap` for a parameter that is given twice.
fn twice(name: &str) -> String {
    format!("the argument '--param {name}=<VALUE>' cannot be used multiple times")
}

/// Whether a line of the text starts with `Usage: `.
fn has_a_usage(text: &str) -> bool {
    text.lines().any(|line| line.starts_with("Usage: "))
}

#[test]
fn case_01_run_takes_its_two_names_the_flag_json_and_any_number_of_params() {
    let plain = parsed::<RunArgs>(&["demo", "export"]);
    assert_eq!(
        plain,
        RunArgs {
            space: space("demo"),
            workflow: workflow("export"),
            output: OutputArgs { json: false },
            params: ParamArgs::default(),
        }
    );
    assert!(plain.params.values.is_empty(), "{plain:?}");

    // Before, between and behind the positional arguments, as `--param NAME=VALUE` and as
    // `--param=NAME=VALUE`; the value is the text behind the first `=`, and it may be empty.
    let mixed = parsed::<RunArgs>(&[
        "demo",
        "--param",
        "limit=250",
        "export",
        "--param=label=a=b",
        "--json",
        "--param",
        "region=",
    ]);
    assert_eq!(mixed.space, space("demo"));
    assert_eq!(mixed.workflow, workflow("export"));
    assert_eq!(mixed.output, json(true));
    assert_eq!(
        mixed.params.values,
        values(&[("label", "a=b"), ("limit", "250"), ("region", "")])
    );

    // A value is not split at a comma.
    let comma = parsed::<RunArgs>(&["demo", "export", "--param", "label=a,limit=2"]);
    assert_eq!(comma.params.values, values(&[("label", "a,limit=2")]));

    // Nothing is trimmed: the value of `label` is the five characters with their spaces.
    let spaces = parsed::<RunArgs>(&[
        "demo",
        "export",
        "--param",
        "limit=-3",
        "--param",
        "label= a b ",
    ]);
    assert_eq!(
        spaces.params.values,
        values(&[("label", " a b "), ("limit", "-3")])
    );
    assert_eq!(
        spaces.params.values[&ParamName::new("label").unwrap()]
            .chars()
            .count(),
        5
    );
}

#[test]
fn case_02_an_argument_of_param_without_an_equals_sign_is_refused_with_its_reason() {
    assert_eq!(
        no_equals("limit"),
        "the parameter \"limit\" has no '=': a parameter is given as NAME=VALUE"
    );

    for argument in ["limit", "a b", ""] {
        let text = refused_as::<RunArgs>(
            &["demo", "export", "--param", argument],
            ErrorKind::ValueValidation,
        );
        assert!(text.contains(&no_equals(argument)), "{argument:?}: {text}");
        assert!(
            text.contains("'--param <NAME=VALUE>'"),
            "{argument:?}: {text}"
        );
    }

    // `--param=` gives the empty argument too.
    let text = refused_as::<RunArgs>(&["demo", "export", "--param="], ErrorKind::ValueValidation);
    assert!(text.contains(&no_equals("")), "{text}");
    assert!(text.contains("'--param <NAME=VALUE>'"), "{text}");
}

#[test]
fn case_03_a_name_that_is_no_parameter_name_is_refused_with_the_error_of_the_name() {
    let long = "a".repeat(65);
    let names = ["", "Limit", "1x", "a b", " limit", "limit ", long.as_str()];

    // The name is not trimmed: the two arguments with a space are eight characters each.
    assert_eq!(format!("{}=5", names[4]), " limit=5");
    assert_eq!(format!("{}=5", names[5]), "limit =5");
    assert_eq!(" limit=5".chars().count(), 8);
    assert_eq!("limit =5".chars().count(), 8);

    for name in names {
        let argument = format!("{name}=5");
        let text = refused_as::<RunArgs>(
            &["demo", "export", "--param", &argument],
            ErrorKind::ValueValidation,
        );
        let reason = ParamName::new(name).unwrap_err().to_string();
        assert!(text.contains(&reason), "{argument:?}: {text}");
    }
}

#[test]
fn case_04_a_name_that_is_given_twice_is_refused_after_what_clap_refuses_itself() {
    // Different values, and equal ones.
    for args in [
        ["demo", "export", "--param", "limit=1", "--param", "limit=2"],
        ["demo", "export", "--param", "limit=1", "--param", "limit=1"],
    ] {
        let text = refused_as::<RunArgs>(&args, ErrorKind::ArgumentConflict);
        assert!(text.contains(&twice("limit")), "{args:?}: {text}");
        assert!(!has_a_usage(&text), "{args:?}: {text}");
    }

    // The two occurrences need not be neighbours.
    let args = [
        "demo", "export", "--param", "a=1", "--param", "b=2", "--param", "a=3",
    ];
    let text = refused_as::<RunArgs>(&args, ErrorKind::ArgumentConflict);
    assert!(text.contains(&twice("a")), "{text}");
    assert!(!has_a_usage(&text), "{text}");

    // Nor stand in one form, or at one place.
    let args = [
        "--param=b=1",
        "demo",
        "--param",
        "a=1",
        "export",
        "--param",
        "b=",
    ];
    let text = refused_as::<RunArgs>(&args, ErrorKind::ArgumentConflict);
    assert!(text.contains(&twice("b")), "{text}");
    assert!(!has_a_usage(&text), "{text}");

    // What `clap` refuses itself comes first: a missing argument,
    refused_as::<RunArgs>(
        &["demo", "--param", "a=1", "--param", "a=2"],
        ErrorKind::MissingRequiredArgument,
    );
    // a value that the parser of `--param` refuses,
    let args = [
        "demo", "export", "--param", "a=1", "--param", "a=2", "--param", "b",
    ];
    let text = refused_as::<RunArgs>(&args, ErrorKind::ValueValidation);
    assert!(text.contains(&no_equals("b")), "{text}");
    // and `--json` twice.
    let args = [
        "demo", "export", "--param", "a=1", "--param", "a=2", "--json", "--json",
    ];
    let text = refused_as::<RunArgs>(&args, ErrorKind::ArgumentConflict);
    assert!(
        text.contains("the argument '--json' cannot be used multiple times"),
        "{text}"
    );
}

#[test]
fn case_05_the_other_command_lines_that_run_refuses() {
    refused_as::<RunArgs>(&["demo", "export", "--param"], ErrorKind::InvalidValue);

    let unknown: [&[&str]; 10] = [
        &["demo", "export", "--params", "a=2"],
        &["demo", "export", "-p", "a=2"],
        &["demo", "export", "--param", "a=1", "b=2"],
        &["demo", "export", "extra"],
        // No option for a feature outside the first version (ARG6).
        &[
            "demo",
            "export",
            "--from",
            "2026-12-01",
            "--to",
            "2026-12-02",
        ],
        &["demo", "export", "--to", "2026-12-02"],
        &["demo", "export", "--interval", "x"],
        &["demo", "export", "--run-after", "other"],
        &["demo", "export", "--with-dependents"],
        &["demo", "export", "--token", "x"],
    ];
    for args in unknown {
        refused_as::<RunArgs>(args, ErrorKind::UnknownArgument);
    }

    let missing: [&[&str]; 3] = [&["demo"], &[], &["demo", "--param", "a=1"]];
    for args in missing {
        refused_as::<RunArgs>(args, ErrorKind::MissingRequiredArgument);
    }

    refused_as::<RunArgs>(
        &["demo", "export", "--json", "--json"],
        ErrorKind::ArgumentConflict,
    );
    // The kind is not compared.
    assert_refused::<RunArgs>(&["demo", "export", "--json=true"]);

    refused_as::<RunArgs>(
        &["Demo", "export", "--param", "a=1"],
        ErrorKind::ValueValidation,
    );
    refused_as::<RunArgs>(
        &["demo", "Export", "--param", "a=1"],
        ErrorKind::ValueValidation,
    );
}

#[test]
fn case_06_rerun_takes_three_names_the_option_from_and_the_flag_json() {
    let rerun = |on: bool| RerunArgs {
        space: space("demo"),
        workflow: workflow("export"),
        run_id: run_id(DONE),
        from: step("load"),
        output: OutputArgs { json: on },
    };

    assert_eq!(
        parsed::<RerunArgs>(&["demo", "export", DONE, "--from", "load"]),
        rerun(false)
    );
    assert_eq!(
        parsed::<RerunArgs>(&["--from=load", "demo", "--json", "export", DONE]),
        rerun(true)
    );
}

#[test]
fn case_07_the_command_lines_that_rerun_refuses() {
    let missing: [&[&str]; 3] = [
        &["demo", "export", DONE],
        &["demo", "export", "--from", "load"],
        &[],
    ];
    for args in missing {
        refused_as::<RerunArgs>(args, ErrorKind::MissingRequiredArgument);
    }

    refused_as::<RerunArgs>(&["demo", "export", DONE, "--from"], ErrorKind::InvalidValue);
    refused_as::<RerunArgs>(
        &["demo", "export", DONE, "--from", "load", "--from", "fetch"],
        ErrorKind::ArgumentConflict,
    );

    let no_values: [&[&str]; 5] = [
        &["demo", "export", DONE, "--from", "Load"],
        &["demo", "export", DONE, "--from", ""],
        &["Demo", "export", DONE, "--from", "load"],
        &["demo", "Export", DONE, "--from", "load"],
        // A run id is written without colons.
        &[
            "demo",
            "export",
            "2026-12-24T03:00:00Z_done",
            "--from",
            "load",
        ],
    ];
    for args in no_values {
        refused_as::<RerunArgs>(args, ErrorKind::ValueValidation);
    }
    // A run is named by its whole run id and by nothing else.
    let text = refused_as::<RerunArgs>(
        &["demo", "export", "latest", "--from", "load"],
        ErrorKind::ValueValidation,
    );
    let reason = "latest".parse::<RunId>().unwrap_err().to_string();
    assert!(text.contains(&reason), "{text}");

    let unknown: [&[&str]; 4] = [
        &["demo", "export", DONE, "extra", "--from", "load"],
        &["demo", "export", DONE, "--from", "load", "--param", "a=1"],
        &["demo", "export", DONE, "--step", "load"],
        &["demo", "export", DONE, "-f", "load"],
    ];
    for args in unknown {
        refused_as::<RerunArgs>(args, ErrorKind::UnknownArgument);
    }

    // The kind is not compared.
    assert_refused::<RerunArgs>(&["demo", "export", DONE, "--from=load", "--json=true"]);
}

#[test]
fn case_08_resume_and_cancel_take_three_names_and_the_flag_json() {
    let resume = |on: bool| ResumeArgs {
        space: space("demo"),
        workflow: workflow("export"),
        run_id: run_id(LOST),
        output: OutputArgs { json: on },
    };
    assert_eq!(
        parsed::<ResumeArgs>(&["demo", "export", LOST]),
        resume(false)
    );
    assert_eq!(
        parsed::<ResumeArgs>(&["--json", "demo", "export", LOST]),
        resume(true)
    );

    let cancel = |on: bool| CancelArgs {
        space: space("demo"),
        workflow: workflow("export"),
        run_id: run_id(LIVE),
        output: OutputArgs { json: on },
    };
    assert_eq!(
        parsed::<CancelArgs>(&["demo", "export", LIVE]),
        cancel(false)
    );
    assert_eq!(
        parsed::<CancelArgs>(&["--json", "demo", "export", LIVE]),
        cancel(true)
    );
}

/// Case 9 for one of the two types: every row of its table.
fn assert_the_refusals_of_a_run_address<A: clap::Args + std::fmt::Debug>() {
    let missing: [&[&str]; 2] = [&["demo", "export"], &[]];
    for args in missing {
        refused_as::<A>(args, ErrorKind::MissingRequiredArgument);
    }

    let no_values: [&[&str]; 2] = [&["demo", "export", "latest"], &[LOST]];
    for args in no_values {
        refused_as::<A>(args, ErrorKind::ValueValidation);
    }

    let unknown: [&[&str]; 5] = [
        &["demo", "export", LOST, "extra"],
        &["demo", "export", LOST, "--from", "load"],
        &["demo", "export", LOST, "--force"],
        &["demo", "export", LOST, "--param", "a=1"],
        &["demo", "export", LOST, "-f"],
    ];
    for args in unknown {
        refused_as::<A>(args, ErrorKind::UnknownArgument);
    }

    refused_as::<A>(
        &["demo", "export", LOST, "--json", "--json"],
        ErrorKind::ArgumentConflict,
    );
    // The kind is not compared.
    assert_refused::<A>(&["demo", "export", LOST, "--json=true"]);
}

#[test]
fn case_09_the_command_lines_that_resume_and_cancel_refuse() {
    assert_the_refusals_of_a_run_address::<ResumeArgs>();
    assert_the_refusals_of_a_run_address::<CancelArgs>();
}

/// The help of an arguments type: `parse` of `["--help"]` is an `Err` whose `exit_code()` is 0
/// and whose `use_stderr()` is false. Returns `T` of it, after the checks that the case names
/// for every type: one line equals the usage; for each pair, one line holds the first text and
/// ends with the second; the text holds `--json`; and no line but the first, which is the
/// sentence of the wrapper of `support` itself, holds the word `wrapper`.
#[track_caller]
fn help_of<A: clap::Args + std::fmt::Debug>(usage: &str, lines: &[(&str, &str)]) -> String {
    let error = match parse::<A>(&["--help"]) {
        Ok(parsed) => panic!("--help is accepted as {parsed:?}"),
        Err(error) => error,
    };
    assert_eq!(error.exit_code(), 0, "{error}");
    assert!(!error.use_stderr(), "{error}");
    let text = rendered(&error);

    assert!(has_line(&text, usage), "no line equals {usage:?}: {text}");
    for (holds, ends) in lines {
        assert!(
            line_with(&text, holds, ends).is_some(),
            "no line holds {holds:?} and ends with {ends:?}: {text}"
        );
    }
    assert!(text.contains("--json"), "{text}");
    assert!(
        !text.lines().skip(1).any(|line| line.contains("wrapper")),
        "{text}"
    );
    text
}

#[test]
fn case_10_the_help_of_each_type_has_its_usage_and_the_line_of_every_argument() {
    const SPACE: (&str, &str) = ("<SPACE>", "The space of the workflow");
    const WORKFLOW: (&str, &str) = ("<WORKFLOW>", "The name of the workflow");
    const FROM_HELP: &str = "The first step that runs again. The steps before it are not run: the new run reuses their results";

    let text = help_of::<RunArgs>(
        "Usage: pero [OPTIONS] <SPACE> <WORKFLOW>",
        &[
            SPACE,
            WORKFLOW,
            ("--json", JSON_HELP),
            ("--param <NAME=VALUE>", PARAM_HELP),
        ],
    );
    // The line of `--json` stands in front of the line of `--param`.
    let json_line = line_with(&text, "--json", JSON_HELP).unwrap();
    let param_line = text
        .lines()
        .position(|line| line.contains("--param <NAME=VALUE>"))
        .unwrap();
    assert!(json_line < param_line, "{text}");

    let text = help_of::<RerunArgs>(
        "Usage: pero [OPTIONS] --from <STEP> <SPACE> <WORKFLOW> <RUN_ID>",
        &[
            SPACE,
            WORKFLOW,
            ("<RUN_ID>", "The run id of the earlier run"),
            ("--from <STEP>", FROM_HELP),
        ],
    );
    assert!(!text.contains("--param"), "{text}");

    let text = help_of::<ResumeArgs>(
        "Usage: pero [OPTIONS] <SPACE> <WORKFLOW> <RUN_ID>",
        &[
            SPACE,
            WORKFLOW,
            ("<RUN_ID>", "The run id of the run that needs attention"),
        ],
    );
    assert!(!text.contains("--param"), "{text}");

    let text = help_of::<CancelArgs>(
        "Usage: pero [OPTIONS] <SPACE> <WORKFLOW> <RUN_ID>",
        &[
            SPACE,
            WORKFLOW,
            ("<RUN_ID>", "The run id of the run to stop"),
        ],
    );
    assert!(!text.contains("--param"), "{text}");
}
