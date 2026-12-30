//! Which texts name a program: the cases 37 to 42 (P2, P3, section 5.3).
//!
//! In the cases 37 to 41, `BIN` and `BIN2` are empty, so a program word of a text without
//! `/` gives the finding `NOPATH(word)`, and a text that names no program gives no finding.
//! The action is `check` of `W` with `run` set to the text.

use crate::support::{Scene, assert_no_finding, nopath, w_run};

/// Every text gives the one finding `NOPATH(word)`.
fn names_the_program(case: &str, rows: &[(&str, &str)]) {
    let scene = Scene::new();
    for (text, word) in rows {
        let what = format!("{case}, the text {text:?}");
        let answer = scene.check(&w_run(text));
        scene.assert_findings(&what, &answer.findings, &[&nopath(word)]);
    }
}

/// No text gives a finding.
fn names_no_program(case: &str, scene: &Scene, texts: &[&str]) {
    for text in texts {
        let what = format!("{case}, the text {text:?}");
        let answer = scene.check(&w_run(text));
        assert_no_finding(&what, &answer.findings);
    }
}

#[test]
fn case_37_the_first_word_is_the_program() {
    names_the_program(
        "case 37",
        &[
            ("nope", "nope"),
            ("nope --x", "nope"),
            ("nope\n", "nope"),
            ("nope\targ", "nope"),
            ("\n\n \t nope", "nope"),
            ("nope ; echo", "nope"),
            ("nope | cat", "nope"),
            ("nope a\nother b\n", "nope"),
        ],
    );
}

#[test]
fn case_38_plain_words_that_are_no_shell_words() {
    // The test process itself has a `sh` in its own `PATH`: it is not used.
    names_the_program(
        "case 38",
        &[
            ("2 >x", "2"),
            ("g++ x", "g++"),
            ("a.b-c_d+e", "a.b-c_d+e"),
            ("env A=1 nope", "env"),
            ("sh -c true", "sh"),
            ("Echo hi", "Echo"),
            ("EXEC nope", "EXEC"),
            ("echo2", "echo2"),
            ("exec.sh", "exec.sh"),
        ],
    );
}

#[test]
fn case_39_texts_whose_first_word_does_not_stand_alone() {
    names_no_program(
        "case 39",
        &Scene::new(),
        &[
            "A=1 nope",
            "nope=1",
            "\"nope\" x",
            "'nope' x",
            "$TOOL x",
            "nope$X y",
            "nope;echo",
            "nope|cat",
            "nope&&tool",
            "nope>out",
            "nope () { :; }; nope",
            "nope() { :; }; nope",
            "nope\t(",
            "# c\nnope",
            "(nope)",
            "{ nope; }",
            "! nope",
            "~/bin/nope",
            "nope*",
            "no\\pe",
            ": nope",
            "a:b",
        ],
    );
}

#[test]
fn case_40_words_that_are_no_program_and_characters_that_are_not_plain() {
    names_no_program(
        "case 40",
        &Scene::new(),
        &[
            "-x",
            "+x",
            "-x nope",
            "..",
            "../x/run",
            "x/../run",
            "nope\r",
            "nope\r\nother",
            "n\u{e9}pe",
            "\u{a0}nope",
            "\u{c}nope",
            "nope\u{b}x",
            "to\0ol",
            "",
            "  ",
        ],
    );
}

/// The 78 words of section 5.3 of the specification, in its order.
const SHELL_WORDS: [&str; 78] = [
    ".",
    "alias",
    "bg",
    "bind",
    "break",
    "builtin",
    "caller",
    "case",
    "cd",
    "chdir",
    "command",
    "compgen",
    "complete",
    "compopt",
    "continue",
    "coproc",
    "declare",
    "dirs",
    "disown",
    "do",
    "done",
    "echo",
    "elif",
    "else",
    "enable",
    "esac",
    "eval",
    "exec",
    "exit",
    "export",
    "false",
    "fc",
    "fg",
    "fi",
    "for",
    "function",
    "getopts",
    "hash",
    "help",
    "history",
    "if",
    "in",
    "jobs",
    "kill",
    "let",
    "local",
    "logout",
    "mapfile",
    "popd",
    "printf",
    "pushd",
    "pwd",
    "read",
    "readarray",
    "readonly",
    "return",
    "select",
    "set",
    "shift",
    "shopt",
    "sleep",
    "source",
    "suspend",
    "test",
    "then",
    "time",
    "times",
    "trap",
    "true",
    "type",
    "typeset",
    "ulimit",
    "umask",
    "unalias",
    "unset",
    "until",
    "wait",
    "while",
];

#[test]
fn case_41_the_shell_words_are_never_looked_up() {
    let scene = Scene::new();
    let mut texts = Vec::new();
    for word in SHELL_WORDS {
        texts.push(word.to_owned());
        texts.push(format!("{word} x"));
    }
    assert_eq!(texts.len(), 156, "case 41: the texts");
    let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
    names_no_program("case 41", &scene, &texts);
}

#[test]
fn case_42_a_shell_word_is_the_whole_word_only() {
    let scene = Scene::new();

    let answer = scene.check(&w_run("./echo"));
    scene.assert_findings(
        "case 42, ./echo",
        &answer.findings,
        &["a: run starts with the program \"./echo\", and nothing is at <t>/own/echo"],
    );

    let answer = scene.check(&w_run("bin/exec x"));
    scene.assert_findings(
        "case 42, bin/exec x",
        &answer.findings,
        &["a: run starts with the program \"bin/exec\", and nothing is at <t>/own/bin/exec"],
    );
}
