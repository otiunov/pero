//! Cases 1 to 5: the help and the wrong usages of the four commands (specification, HP1 to
//! HP5, WU1 to WU3, CF3, CM1, CM2 and CM6).
//!
//! Every case serves a `Canned` without an answer on the socket of its sandbox, starts every
//! process with `NO_CLOCK`, and ends with the assertion that the server got no request. So a
//! help and a wrong usage are seen to be answers of the parser: a process that asked for its
//! clock would exit with 1, and one that asked the daemon would leave a request (HP5, WU2).
//!
//! An answer of `clap` is compared by what the specification names of it: the lines of the
//! help, the full usages and the two wrong usages of the binary. Its other texts are its own.

use pero_acceptance::Output;

use crate::support::{Canned, FOUR, On, RUN_HELP, canned, has_line, no_clock, wired};

/// The wrong usage of the binary for `--config` more than once (specification, section 5.3).
const TWICE: &str = "error: the argument '--config <FILE>' cannot be used multiple times";

/// What follows `--json` on its line of a help.
const JSON_HELP: &str = "Print the answer of the daemon as one line of JSON, for a script";

/// What follows `[SPACE]` on its line of the help of `reload`.
const RELOAD_SPACE_HELP: &str =
    "Only this space. Without it: every space in which you are a member";

/// The end of the help line of `pero run` as it was before this task.
const OLD_RUN_HELP_END: &str = "and prints its run id";

/// A server that answers nothing and records every request.
fn recording() -> On {
    canned(Canned::new())
}

/// The first word of a line and what stands behind it, both without the spaces around them.
fn first_word(line: &str) -> (&str, &str) {
    let line = line.trim();
    match line.split_once(char::is_whitespace) {
        Some((word, rest)) => (word, rest.trim()),
        None => (line, ""),
    }
}

/// Whether the text has a line whose first word is the name and whose rest is the help line.
fn lists(text: &str, name: &str, help: &str) -> bool {
    text.lines().any(|line| first_word(line) == (name, help))
}

/// Whether a line of the text ends with the old help line of `pero run`.
fn has_old_run_help(text: &str) -> bool {
    text.lines()
        .any(|line| line.trim_end().ends_with(OLD_RUN_HELP_END))
}

/// A help: the code 0 and nothing on standard error.
#[track_caller]
fn assert_help(args: &[&str], out: &Output) {
    assert_eq!(out.code, Some(0), "{args:?}: {out:?}");
    assert_eq!(out.stderr, "", "{args:?}: {out:?}");
}

/// A wrong usage (WU1): the code 2, nothing on standard output, a first line of the standard
/// error that starts with `error: `, a line that starts with `Usage: pero <command>`, and no
/// line of the binary.
#[track_caller]
fn assert_wrong_usage(args: &[&str], name: &str, out: &Output) {
    assert_eq!(out.code, Some(2), "{args:?}: {out:?}");
    assert_eq!(out.stdout, "", "{args:?}: {out:?}");
    let first = out.stderr.lines().next().unwrap_or_default();
    assert!(first.starts_with("error: "), "{args:?}: {out:?}");
    let usage = format!("Usage: pero {name}");
    assert!(
        out.stderr.lines().any(|line| line.starts_with(&usage)),
        "{args:?}: no line starts with {usage:?}: {out:?}"
    );
    assert!(
        !out.stderr.lines().any(|line| line.starts_with("pero: ")),
        "{args:?}: {out:?}"
    );
}

#[test]
fn case_01_the_help_of_pero_lists_the_four_commands_in_their_order() {
    let on = recording();

    let args = ["--help"];
    let out = no_clock(&on.sb, &args);

    assert_help(&args, &out);
    for command in &FOUR {
        assert!(
            lists(&out.stdout, command.name, command.help),
            "no line lists {} with its help line: {out:?}",
            command.name
        );
    }
    assert!(lists(&out.stdout, "run", RUN_HELP), "{out:?}");

    // The seven names are the first words of lines that stand in this order. A later task
    // may put other names between them.
    let order = [
        "daemon", "status", "reload", "secrets", "vars", "run", "prune",
    ];
    let mut found = 0;
    for line in out.stdout.lines() {
        if found < order.len() && first_word(line).0 == order[found] {
            found += 1;
        }
    }
    assert_eq!(
        found,
        order.len(),
        "the commands do not stand in the order {order:?}: the name {:?} is missing behind the others: {out:?}",
        order.get(found)
    );

    assert!(out.stdout.contains("--config <FILE>"), "{out:?}");
    assert!(!out.stdout.contains("wrapper"), "{out:?}");
    assert!(!has_old_run_help(&out.stdout), "{out:?}");

    on.assert_requests(&[]);
    on.stop();
}

#[test]
fn case_02_each_of_the_four_and_run_has_its_help_in_three_forms() {
    let on = recording();

    for command in &FOUR {
        let name = command.name;
        let forms: [[&str; 2]; 3] = [[name, "--help"], [name, "-h"], ["help", name]];
        for args in forms {
            let out = no_clock(&on.sb, &args);

            assert_help(&args, &out);
            assert_eq!(
                out.stdout.lines().next(),
                Some(command.help),
                "{args:?}: {out:?}"
            );
            assert!(has_line(&out.stdout, command.usage), "{args:?}: {out:?}");
            assert!(
                out.stdout
                    .lines()
                    .any(|line| line.contains("--json") && line.contains(JSON_HELP)),
                "{args:?}: {out:?}"
            );
            if name == "reload" {
                assert!(
                    out.stdout
                        .lines()
                        .any(|line| line.contains("[SPACE]") && line.contains(RELOAD_SPACE_HELP)),
                    "{args:?}: {out:?}"
                );
            }
            assert!(!out.stdout.contains("wrapper"), "{args:?}: {out:?}");
        }
    }

    let forms: [[&str; 2]; 3] = [["run", "--help"], ["run", "-h"], ["help", "run"]];
    for args in forms {
        let out = no_clock(&on.sb, &args);

        assert_help(&args, &out);
        assert_eq!(
            out.stdout.lines().next(),
            Some(RUN_HELP),
            "{args:?}: {out:?}"
        );
        assert!(!has_old_run_help(&out.stdout), "{args:?}: {out:?}");
        assert!(!out.stdout.contains("wrapper"), "{args:?}: {out:?}");
    }

    on.assert_requests(&[]);
    on.stop();
}

#[test]
fn case_03_a_wrong_usage_of_the_four_has_the_code_2_and_the_answer_of_the_parser() {
    let on = recording();

    let usages: [&[&str]; 13] = [
        &["status", "extra"],
        &["status", "--json=yes"],
        &["status", "--json", "--json"],
        &["status", "--frob"],
        &["reload", "team", "archive"],
        &["reload", "Team"],
        &["secrets"],
        &["secrets", "Team"],
        &["secrets", "team", "archive"],
        &["vars"],
        &["vars", ""],
        &["vars", "--json"],
        &["vars", "team", "--frob"],
    ];
    for args in usages {
        let out = no_clock(&on.sb, args);

        // The first argument of each is the name of its command.
        assert_wrong_usage(args, args[0], &out);
    }

    on.assert_requests(&[]);
    on.stop();
}

#[test]
fn case_04_a_space_that_is_no_name_is_shown_with_the_full_usage() {
    let on = recording();

    let usages: [(&[&str], &str); 3] = [
        (&["reload", "Team"], "'Team'"),
        (&["secrets", "Team"], "'Team'"),
        (&["vars", ""], "''"),
    ];
    for (args, refused) in usages {
        let out = no_clock(&on.sb, args);

        assert_eq!(out.code, Some(2), "{args:?}: {out:?}");
        assert!(out.stderr.contains(refused), "{args:?}: {out:?}");
        assert!(
            has_line(&out.stderr, wired(args[0]).usage),
            "{args:?}: {out:?}"
        );
    }

    on.assert_requests(&[]);
    on.stop();
}

#[test]
fn case_05_the_option_config_twice_is_a_wrong_usage_with_the_full_usage() {
    let on = recording();

    let usages: [(&[&str], &str); 4] = [
        (&["--config", "a", "status", "--config", "b"], "status"),
        (&["--config", "a", "reload", "team", "--config=b"], "reload"),
        (
            &["--config=a", "secrets", "team", "--config", "b"],
            "secrets",
        ),
        (&["vars", "--config", "a", "team", "--config", "b"], "vars"),
    ];
    for (args, name) in usages {
        let out = no_clock(&on.sb, args);

        assert_eq!(out.code, Some(2), "{args:?}: {out:?}");
        assert_eq!(out.stdout, "", "{args:?}: {out:?}");
        assert!(has_line(&out.stderr, TWICE), "{args:?}: {out:?}");
        assert!(
            has_line(&out.stderr, wired(name).usage),
            "{args:?}: {out:?}"
        );
    }

    on.assert_requests(&[]);
    on.stop();
}
