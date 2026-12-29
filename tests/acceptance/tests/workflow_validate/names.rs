//! Test cases, section 8: secrets and variables (cases 93 to 98).

use pero_workflow::ValidationError;

use crate::support::{assert_faults, assert_none, ds, dv, f, key, secret, var};

#[test]
fn case_093_a_secret_that_a_step_names_twice() {
    let faults = assert_faults(&f("", "    secrets: [A, A]\n"), &[ds("a", "A")]);
    assert_eq!(
        faults,
        vec![ValidationError::DuplicateSecret {
            step: key("a"),
            name: secret("A"),
        }]
    );
}

#[test]
fn case_094_a_secret_is_reported_once_at_its_second_entry() {
    assert_faults(
        &f("", "    secrets: [A, B, A, A, B]\n"),
        &[ds("a", "A"), ds("a", "B")],
    );
}

#[test]
fn case_095_a_secret_that_a_hook_command_names_twice() {
    assert_faults(
        &f(
            "on_success:\n  - {run: x, timeout: 1m, secrets: [S, S]}\n",
            "",
        ),
        &[ds("on_success.0", "S")],
    );
}

#[test]
fn case_096_one_secret_in_several_commands_is_no_fault() {
    assert_none(
        "format: 1\nname: w\ndefaults: {timeout: 1m}\nsteps:\n  - {id: a, run: echo, secrets: [A]}\n  - {id: b, run: echo, secrets: [A]}\non_success:\n  - {run: echo, secrets: [A]}\n",
    );
}

#[test]
fn case_097_a_variable_that_vars_names_twice() {
    let faults = assert_faults(&f("vars: [A, A]\n", ""), &[dv("A")]);
    assert_eq!(
        faults,
        vec![ValidationError::DuplicateVar { name: var("A") }]
    );
}

#[test]
fn case_098_a_variable_is_reported_once_at_its_second_entry() {
    assert_faults(&f("vars: [B, A, B, A, B]\n", ""), &[dv("B"), dv("A")]);
}
