//! Cases 23 to 27: the standard output of the four commands as a pipe, and as a pipe that
//! nobody reads (specification, SO1 to SO4, CM5, D10, PH2 and PH3).
//!
//! `run_piped` and `run_closed_stdout` of the harness get a command that `Sandbox::command`
//! built, so the process is one of the sandbox. The reading end of `run_closed_stdout` is
//! closed before the start: the first write of the process meets no reader, whatever the
//! order of anything else.
//!
//! A pipe that nobody reads is a failure like any other today: the line of the write and the
//! code 1 (assumption A4). The text of the cause that the system gives for the write is not
//! compared, only the start of the line.

use pero_acceptance::{run_closed_stdout, run_piped};

use crate::support::{
    ONE_REJECTED, assert_line, assert_starts, long, long_server, rejected_lines, rejecting, space,
    stub, team_seed, text, var,
};

/// How the line of a write that failed starts, behind `pero: `.
const CANNOT_WRITE: &str = "cannot write the output: ";

#[test]
fn case_23_an_output_that_is_longer_than_a_pipe_holds_arrives_whole() {
    let on = long_server();

    let out = run_piped(on.sb.command(&["vars", "team"]));

    assert_eq!(out.code, Some(0), "the standard error: {:?}", out.stderr);
    assert_eq!(out.stderr, "");
    // Byte for byte. The texts are a megabyte long, so a difference is not printed whole.
    assert!(
        out.stdout == text(),
        "the standard output has {} bytes and is not the 4 000 lines of the case",
        out.stdout.len()
    );

    on.stop();
}

#[test]
fn case_24_the_long_output_is_the_same_with_json_and_into_a_file() {
    let on = long_server();

    // (a) Through a pipe, with `--json`: the body and a line feed.
    let out = run_piped(on.sb.command(&["vars", "team", "--json"]));
    assert_eq!(out.code, Some(0), "the standard error: {:?}", out.stderr);
    assert_eq!(out.stderr, "");
    assert!(
        out.stdout == format!("{}\n", long()),
        "the standard output has {} bytes and is not the body of the case and a line feed",
        out.stdout.len()
    );

    // (b) Into a file, as `Sandbox::pero` takes it: the same text as through the pipe of
    // case 23.
    let out = on.sb.pero(&["vars", "team"]);
    assert_eq!(out.code, Some(0), "the standard error: {:?}", out.stderr);
    assert!(
        out.stdout == text(),
        "the standard output has {} bytes and is not the 4 000 lines of the case",
        out.stdout.len()
    );

    on.stop();
}

#[test]
fn case_25_a_rejected_reload_writes_its_entries_into_a_pipe_and_exits_with_1() {
    let on = rejecting();

    let out = run_piped(on.sb.command(&["reload", "team"]));

    assert_eq!(out.code, Some(1), "{out:?}");
    assert_eq!(out.stdout, rejected_lines());
    assert_line(&out, ONE_REJECTED);

    on.stop();
}

#[test]
fn case_26_a_command_that_writes_into_a_pipe_that_nobody_reads_fails_with_one_line() {
    // (a) A long output.
    let on = long_server();
    let out = run_closed_stdout(on.sb.command(&["vars", "team"]));
    // The code is 1, so no signal ended the process.
    assert_eq!(out.code, Some(1), "(a): {out:?}");
    assert_eq!(out.stdout, "", "(a)");
    assert_starts(&out, CANNOT_WRITE);
    on.stop();

    // (b), (c) A short output, of `vars` and of `status`.
    let team = space("team");
    let on = stub(team_seed().var(&team, var("REGION"), "eu"));
    let commands: [&[&str]; 2] = [&["vars", "team"], &["status"]];
    for args in commands {
        let out = run_closed_stdout(on.sb.command(args));
        assert_eq!(out.code, Some(1), "{args:?}: {out:?}");
        assert_eq!(out.stdout, "", "{args:?}");
        assert_starts(&out, CANNOT_WRITE);
    }
    on.stop();

    // (d) A reload with a rejected entry: the line is the one of the write.
    let on = rejecting();
    let out = run_closed_stdout(on.sb.command(&["reload", "team"]));
    assert_eq!(out.code, Some(1), "(d): {out:?}");
    assert_eq!(out.stdout, "", "(d)");
    assert_starts(&out, CANNOT_WRITE);
    on.stop();
}

#[test]
fn case_27_a_pipe_that_nobody_reads_does_not_touch_a_command_that_writes_nothing() {
    let on = stub(team_seed());

    // (a), (b) A space without a secret and without a variable: nothing to write.
    let commands: [&[&str]; 2] = [&["secrets", "team"], &["vars", "team"]];
    for args in commands {
        let out = run_closed_stdout(on.sb.command(args));
        assert_eq!(out.code, Some(0), "{args:?}: {out:?}");
        assert_eq!(out.stderr, "", "{args:?}: {out:?}");
    }

    // (c) A command whose request fails writes the line of that failure.
    let out = run_closed_stdout(on.sb.command(&["secrets", "ghost"]));
    assert_eq!(out.code, Some(1), "{out:?}");
    assert_line(&out, &on.msg("secret_names", r#"{"space":"ghost"}"#));

    on.stop();
}
