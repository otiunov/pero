//! Test cases, section 5: blank commands (cases 56 to 66).

use pero_contracts::state::CommandList;
use pero_workflow::ValidationError;

use crate::support::{assert_faults, assert_none, bp, br, entry, f, id, key, s};

#[test]
fn case_056_an_empty_run() {
    let faults = assert_faults(&s("{id: a, run: \"\", timeout: 1m}"), &[br("a")]);
    assert_eq!(faults, vec![ValidationError::BlankRun { step: key("a") }]);
}

#[test]
fn case_057_a_run_of_blanks() {
    assert_faults(&s("{id: a, run: \"  \", timeout: 1m}"), &[br("a")]);
}

#[test]
fn case_058_a_run_of_a_tab_and_a_line_break() {
    assert_faults(&s("{id: a, run: \"\\t\\n\", timeout: 1m}"), &[br("a")]);
}

#[test]
fn case_059_a_run_of_a_no_break_space() {
    assert_faults(&s("{id: a, run: \"\\u00a0\", timeout: 1m}"), &[br("a")]);
}

#[test]
fn case_060_a_run_that_is_an_empty_block_scalar() {
    assert_faults(
        "format: 1\nname: w\nsteps:\n  - id: a\n    timeout: 1m\n    run: |\n\n",
        &[br("a")],
    );
}

#[test]
fn case_061_a_zero_width_space_is_not_white_space() {
    assert_none(&s("{id: a, run: \"\\u200b\", timeout: 1m}"));
}

#[test]
fn case_062_a_run_that_is_only_a_comment_is_not_blank() {
    assert_none(&s("{id: a, run: \"# nothing\", timeout: 1m}"));
}

#[test]
fn case_063_a_run_of_several_lines() {
    assert_none(
        "format: 1\nname: w\nsteps:\n  - id: a\n    timeout: 1m\n    run: |\n      set -e\n      uv run a.py\n",
    );
}

#[test]
fn case_064_an_empty_run_of_a_hook_command() {
    let faults = assert_faults(
        &f("on_success:\n  - {run: \"\", timeout: 1m}\n", ""),
        &[br("on_success.0")],
    );
    assert_eq!(
        faults,
        vec![ValidationError::BlankRun {
            step: entry(CommandList::OnSuccess, 0),
        }]
    );
}

#[test]
fn case_065_an_empty_probe() {
    let faults = assert_faults(&f("", "    probe: \"\"\n"), &[bp("a")]);
    assert_eq!(faults, vec![ValidationError::BlankProbe { step: id("a") }]);
}

#[test]
fn case_066_a_probe_of_blanks() {
    assert_faults(&f("", "    probe: \"   \"\n"), &[bp("a")]);
}
