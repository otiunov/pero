//! Test cases, section 7: the NUL character (cases 81 to 92). In the files a NUL is written as
//! an escape of YAML inside double quotes: `\0`, `\x00` or `\u0000`.

use pero_contracts::state::CommandList;
use pero_workflow::{TextField, ValidationError};

use crate::support::{assert_faults, assert_none, entry, f, key, nul, p};

#[test]
fn case_081_a_nul_in_run() {
    let faults = assert_faults(
        "format: 1\nname: w\nsteps:\n  - id: a\n    run: \"a\\0b\"\n    timeout: 1m\n",
        &[nul("a", "run")],
    );
    assert_eq!(
        faults,
        vec![ValidationError::NulCharacter {
            step: key("a"),
            field: TextField::Run,
        }]
    );
}

#[test]
fn case_082_a_nul_in_probe() {
    assert_faults(&f("", "    probe: \"\\0\"\n"), &[nul("a", "probe")]);
}

#[test]
fn case_083_a_nul_in_workdir() {
    assert_faults(&f("", "    workdir: \"x\\0\"\n"), &[nul("a", "workdir")]);
}

#[test]
fn case_084_a_nul_in_both_paths_of_check() {
    assert_faults(
        &f(
            "",
            "    check: {file: \"r\\0.json\", schema: \"s.json\\0\"}\n",
        ),
        &[nul("a", "check.file"), nul("a", "check.schema")],
    );
}

#[test]
fn case_085_a_nul_written_with_the_other_escapes() {
    assert_faults(
        &f("", "    workdir: \"a\\x00\"\n    probe: \"ab\\u0000\"\n"),
        &[nul("a", "workdir"), nul("a", "probe")],
    );
}

#[test]
fn case_086_a_text_that_is_only_a_nul_is_not_blank() {
    assert_faults(
        "format: 1\nname: w\nsteps:\n  - id: a\n    workdir: \"\\0\"\n    run: \"\\0\"\n    timeout: 1m\n    probe: \"\\0\"\n    check: {file: \"\\0\", schema: \"\\0\"}\n",
        &[
            nul("a", "workdir"),
            nul("a", "run"),
            nul("a", "probe"),
            nul("a", "check.file"),
            nul("a", "check.schema"),
        ],
    );
}

#[test]
fn case_087_a_blank_and_a_nul_in_probe_are_not_blank() {
    assert_faults(&f("", "    probe: \" \\0\"\n"), &[nul("a", "probe")]);
}

#[test]
fn case_088_a_nul_in_both_texts_of_a_hook_command() {
    assert_faults(
        &f(
            "on_success:\n  - {run: \"x\\0\", workdir: \"\\0\", timeout: 1m}\n",
            "",
        ),
        &[nul("on_success.0", "workdir"), nul("on_success.0", "run")],
    );
}

#[test]
fn case_089_a_nul_in_run_of_a_notification_command() {
    let faults = assert_faults(
        &f(
            "notify:\n  failed:\n    - {run: \"\\0\", timeout: 1m}\n",
            "",
        ),
        &[nul("notify_failed.0", "run")],
    );
    assert_eq!(
        faults,
        vec![ValidationError::NulCharacter {
            step: entry(CommandList::NotifyFailed, 0),
            field: TextField::Run,
        }]
    );
}

#[test]
fn case_090_every_other_control_character_may_stand_in_the_texts_of_a_command() {
    assert_none(&f(
        "",
        "    probe: \"printf '\\e[0m\\a'\"\n    workdir: \"a\\tb\\nc\"\n    check: {file: \"\\x7f\", schema: \"\\x01\"}\n",
    ));
}

#[test]
fn case_091_a_nul_in_a_description_is_no_fault() {
    assert_none(&f(
        "description: \"a\\0b\"\nparams:\n  p: {type: string, default: x, description: \"\\0\"}\n",
        "",
    ));
}

#[test]
fn case_092_a_line_break_and_an_escape_character_in_a_default() {
    assert_none(&p("{type: string, default: \"line 1\\nline 2\\e\"}"));
}
