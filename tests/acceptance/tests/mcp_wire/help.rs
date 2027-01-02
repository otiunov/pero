//! Cases 1 to 4: the help of the command and its wrong usages (specification, MH1 to MH4,
//! MU1, MU2 and MC3).
//!
//! The cases 2 and 3 serve a `Canned` without an answer on the socket of their sandbox, start
//! every process of their lists with `NO_CLOCK`, and end with the assertion that the server
//! got no request. So a help and a wrong usage are seen to be answers of the parser: a
//! process that asked for its clock would exit with 1, and one that asked the daemon would
//! leave a request. Each of the two also starts one process through a conversation and ends
//! it with its input left open: a process that read its standard input would never end.
//!
//! An answer of `clap` is compared by what the specification names of it: the line of the
//! command, its usage, and the first line of a wrong usage. Its other texts are its own.

use pero_acceptance::{Conversation, Output, Sandbox};

use crate::mcp_support::{Canned, canned};
use crate::support::{LINE, USAGE, assert_quiet, first_word, has_line, no_clock};

/// The first line of the wrong usage of the binary for `--config` more than once (MC3).
const TWICE: &str = "error: the argument '--config <FILE>' cannot be used multiple times";

#[test]
fn case_01_the_help_of_pero_lists_mcp_behind_prune_and_in_front_of_help() {
    let sb = Sandbox::new();

    let out = sb.pero(&["--help"]);

    assert_eq!(out.code, Some(0), "{out:?}");
    assert_quiet(&out);
    // A line whose first word is `mcp` and whose rest, without the spaces around it, is
    // `LINE`.
    assert!(
        out.stdout
            .lines()
            .any(|line| first_word(line) == ("mcp", LINE)),
        "no line lists mcp with its help line: {out:?}"
    );

    // The three names are the first words of lines that stand in this order. A later task
    // may put other names between them.
    let order = ["prune", "mcp", "help"];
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

    assert!(!out.stdout.contains("wrapper"), "{out:?}");
}

/// A help of the command: the code 0, nothing on standard error, `LINE` as the first line of
/// the standard output, the line `USAGE`, and no `wrapper`.
#[track_caller]
fn assert_help_of_mcp(args: &[&str], out: &Output) {
    assert_eq!(out.code, Some(0), "{args:?}: {out:?}");
    assert_eq!(out.stderr, "", "{args:?}: {out:?}");
    assert_eq!(out.stdout.lines().next(), Some(LINE), "{args:?}: {out:?}");
    assert!(has_line(&out.stdout, USAGE), "{args:?}: {out:?}");
    assert!(!out.stdout.contains("wrapper"), "{args:?}: {out:?}");
}

#[test]
fn case_02_the_help_of_mcp_in_three_forms_is_an_answer_of_the_parser() {
    let on = canned(Canned::new());

    let forms: [[&str; 2]; 3] = [["mcp", "--help"], ["mcp", "-h"], ["help", "mcp"]];
    let mut first = None;
    for args in forms {
        let out = on.sb.run(no_clock(&on.sb, on.sb.command(&args)));

        assert_help_of_mcp(&args, &out);
        first.get_or_insert(out.stdout);
    }

    // Once more with a standard input that stays open: the process ends without it.
    let conversation = Conversation::start(on.sb.command(&["mcp", "--help"]));
    let out = conversation.end();

    assert_eq!(out.code, Some(0), "{out:?}");
    assert_eq!(Some(&out.stdout), first.as_ref(), "{out:?}");

    on.assert_requests(&[]);
    on.stop();
}

#[test]
fn case_03_an_argument_behind_mcp_is_a_wrong_usage_before_anything_is_done() {
    let on = canned(Canned::new());

    // The arguments, and the one that the first line of the answer names.
    let usages: [(&[&str], &str); 7] = [
        (&["mcp", "extra"], "extra"),
        (&["mcp", "--json"], "--json"),
        (&["mcp", "--socket", "x"], "--socket"),
        (&["mcp", "-x"], "-x"),
        (&["mcp", "help"], "help"),
        (&["mcp", "--version"], "--version"),
        (&["mcp", "--", "x"], "x"),
    ];
    for (args, refused) in usages {
        let out = on.sb.run(no_clock(&on.sb, on.sb.command(args)));

        assert_eq!(out.code, Some(2), "{args:?}: {out:?}");
        assert_eq!(out.stdout, "", "{args:?}: {out:?}");
        assert_eq!(
            out.stderr.lines().next(),
            Some(format!("error: unexpected argument '{refused}' found").as_str()),
            "{args:?}: {out:?}"
        );
        assert!(has_line(&out.stderr, USAGE), "{args:?}: {out:?}");
        assert!(
            !out.stderr.lines().any(|line| line.starts_with("pero: ")),
            "{args:?}: {out:?}"
        );
    }

    // Once more with a standard input that stays open: the process ends without it.
    let conversation = Conversation::start(on.sb.command(&["mcp", "extra"]));
    let out = conversation.end();

    assert_eq!(out.code, Some(2), "{out:?}");
    assert_eq!(out.stdout, "", "{out:?}");

    on.assert_requests(&[]);
    on.stop();
}

#[test]
fn case_04_the_option_config_twice_with_mcp_is_a_wrong_usage() {
    let sb = Sandbox::new();

    let out = sb.pero(&["--config", "a.toml", "mcp", "--config", "b.toml"]);

    assert_eq!(out.code, Some(2), "{out:?}");
    assert_eq!(out.stdout, "", "{out:?}");
    assert_eq!(out.stderr.lines().next(), Some(TWICE), "{out:?}");
    assert!(has_line(&out.stderr, USAGE), "{out:?}");
}
