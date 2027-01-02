//! Cases 61 to 65: `pero run --param` through the binary (specification, BIN1 to BIN5, 5.2,
//! 5.5 and 5.6; 166, EL1, EL2, HP3, HP4 and WU3).
//!
//! The binary is started only through `Sandbox::pero`, which gives the process the socket and
//! the clock file of the sandbox; the case serves the stub on that socket in the test process,
//! and asks the same server afterwards what the process did. Nothing but the command `run` is
//! started, and no daemon process. The only waits are those of `Served`, of `http_request` and
//! of `Sandbox::run`, which have the watchdog of the harness.
//!
//! What a case may not rest on (159, design review 1, F2): no case looks at the status of the
//! started run or at its interval, and a message of the stub is the message that the same
//! server gives to the same request.

use pero_acceptance::Sandbox;
use pero_contracts::api::AccessLevel;

use crate::kit::{
    JSON_HELP, PARAM_HELP, USAGE_RUN, demo, has_line, json, line_with, listed, names, params_of,
    shown, start, the_one_listed,
};
use crate::support::stub;

#[test]
fn case_61_run_with_two_params_starts_a_run_with_the_typed_values() {
    let on = stub(demo(AccessLevel::Member));

    let out = on.sb.pero(&[
        "run",
        "demo",
        "export",
        "--param",
        "limit=250",
        "--param",
        "full_refresh=true",
    ]);

    assert_eq!(out.code, Some(0), "{out:?}");
    assert_eq!(out.stderr, "", "{out:?}");
    let new = the_one_listed(&on);
    assert_eq!(out.stdout, format!("{new}\n"), "{out:?}");
    let detail = shown(&on, new.as_str());
    assert_eq!(
        params_of(&detail),
        json(r#"{"full_refresh":true,"label":"plain","limit":250,"region":"eu"}"#)
    );
    assert_eq!(detail.overridden, names(&["full_refresh", "limit"]));
    on.stop();
}

#[test]
fn case_62_a_param_given_twice_is_a_wrong_usage_with_the_usage_of_run_and_no_value() {
    let on = stub(demo(AccessLevel::Member));

    let out = on.sb.pero(&[
        "run", "demo", "export", "--param", "limit=1", "--param", "limit=2",
    ]);

    assert_eq!(out.code, Some(2), "{out:?}");
    assert_eq!(out.stdout, "", "{out:?}");
    assert!(
        has_line(
            &out.stderr,
            "error: the argument '--param limit=<VALUE>' cannot be used multiple times"
        ),
        "{out:?}"
    );
    assert!(has_line(&out.stderr, USAGE_RUN), "{out:?}");
    // The answer holds no value of the parameter.
    assert!(!out.stderr.contains("limit=1"), "{out:?}");
    assert!(!out.stderr.contains("limit=2"), "{out:?}");
    // No request was sent.
    assert!(listed(&on).is_empty());
    on.stop();
}

#[test]
fn case_63_an_argument_of_param_without_an_equals_sign_is_a_wrong_usage_with_its_reason() {
    let on = stub(demo(AccessLevel::Member));

    let out = on.sb.pero(&["run", "demo", "export", "--param", "limit"]);

    assert_eq!(out.code, Some(2), "{out:?}");
    assert_eq!(out.stdout, "", "{out:?}");
    // The line of `clap` with the reason of the specification, 5.2, for the argument.
    let line = "error: invalid value 'limit' for '--param <NAME=VALUE>': the parameter \"limit\" has no '=': a parameter is given as NAME=VALUE";
    assert!(has_line(&out.stderr, line), "{out:?}");
    assert!(has_line(&out.stderr, USAGE_RUN), "{out:?}");
    // No request was sent.
    assert!(listed(&on).is_empty());
    on.stop();
}

#[test]
fn case_64_a_value_that_the_daemon_refuses_is_one_line_with_its_message_and_the_code_1() {
    let on = stub(demo(AccessLevel::Member));

    let out = on
        .sb
        .pero(&["run", "demo", "export", "--param", "limit=abc"]);

    assert_eq!(out.code, Some(1), "{out:?}");
    assert_eq!(out.stdout, "", "{out:?}");
    let message = on.msg("run_start", &start(r#"{"limit":"abc"}"#));
    assert_eq!(out.stderr, format!("pero: {message}\n"));
    assert!(listed(&on).is_empty());
    on.stop();
}

#[test]
fn case_65_the_help_of_run_has_the_line_of_param_behind_the_line_of_json() {
    // Nothing serves the socket: the help asks no daemon.
    let sb = Sandbox::new();

    let out = sb.pero(&["run", "--help"]);

    assert_eq!(out.code, Some(0), "{out:?}");
    assert_eq!(out.stderr, "", "{out:?}");
    assert_eq!(
        out.stdout.lines().next(),
        Some(
            "Starts a run of a workflow and prints its run id, or with --json the answer of the daemon"
        ),
        "{out:?}"
    );
    assert!(has_line(&out.stdout, USAGE_RUN), "{out:?}");
    let Some(json_line) = line_with(&out.stdout, "--json", JSON_HELP) else {
        panic!("no line holds --json and ends with its help: {out:?}");
    };
    // A later line holds `--param <NAME=VALUE>` and ends with its help.
    let Some(param_line) = line_with(&out.stdout, "--param <NAME=VALUE>", PARAM_HELP) else {
        panic!("no line holds --param <NAME=VALUE> and ends with its help: {out:?}");
    };
    assert!(json_line < param_line, "{out:?}");
    assert!(
        !out.stdout.lines().any(|line| line.contains("wrapper")),
        "{out:?}"
    );
}
