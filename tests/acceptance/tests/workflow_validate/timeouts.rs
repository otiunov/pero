//! Test cases, section 6: timeouts (cases 67 to 79).

use pero_workflow::ValidationError;

use crate::support::{ZD, assert_faults, assert_none, f, key, nt, s, zt};

#[test]
fn case_067_a_step_without_a_timeout() {
    let faults = assert_faults(
        "format: 1\nname: w\nsteps:\n  - id: a\n    run: echo\n",
        &[nt("a")],
    );
    assert_eq!(
        faults,
        vec![ValidationError::MissingTimeout { step: key("a") }]
    );
}

#[test]
fn case_068_empty_defaults_set_no_timeout() {
    assert_faults(
        "format: 1\nname: w\ndefaults: {}\nsteps:\n  - id: a\n    run: echo\n",
        &[nt("a")],
    );
}

#[test]
fn case_069_defaults_with_retries_only_set_no_timeout() {
    assert_faults(
        "format: 1\nname: w\ndefaults: {retries: {attempts: 2}}\nsteps:\n  - id: a\n    run: echo\n",
        &[nt("a")],
    );
}

#[test]
fn case_070_a_timeout_of_zero_in_every_unit() {
    for zero in ["0s", "0m", "0h", "0d"] {
        let faults = assert_faults(
            &s(&format!("{{id: a, run: echo, timeout: {zero}}}")),
            &[zt("a")],
        );
        assert_eq!(
            faults,
            vec![ValidationError::ZeroTimeout { step: key("a") }],
            "timeout: {zero}"
        );
    }
}

#[test]
fn case_071_a_zero_default_is_one_fault_and_none_of_the_step_that_uses_it() {
    let faults = assert_faults(
        "format: 1\nname: w\ndefaults: {timeout: 0s}\nsteps:\n  - {id: a, run: echo}\n",
        &[ZD],
    );
    assert_eq!(faults, vec![ValidationError::ZeroDefaultTimeout]);
}

#[test]
fn case_072_a_zero_default_is_a_fault_also_when_no_command_uses_it() {
    assert_faults(
        "format: 1\nname: w\ndefaults: {timeout: 0s}\nsteps:\n  - {id: a, run: echo, timeout: 1m}\n",
        &[ZD],
    );
}

#[test]
fn case_073_a_zero_default_and_a_zero_timeout_of_a_step() {
    assert_faults(
        "format: 1\nname: w\ndefaults: {timeout: 0s}\nsteps:\n  - {id: a, run: echo, timeout: 0s}\n",
        &[ZD.to_string(), zt("a")],
    );
}

#[test]
fn case_074_a_zero_timeout_of_a_step_whatever_the_default_is() {
    assert_faults(
        "format: 1\nname: w\ndefaults: {timeout: 1m}\nsteps:\n  - {id: a, run: echo, timeout: 0s}\n",
        &[zt("a")],
    );
}

#[test]
fn case_075_a_hook_command_without_a_timeout() {
    assert_faults(&f("on_failure:\n  - run: x\n", ""), &[nt("on_failure.0")]);
}

#[test]
fn case_076_the_default_timeout_serves_every_command() {
    assert_none(
        "format: 1\nname: w\ndefaults: {timeout: 5m}\nsteps:\n  - {id: a, run: echo}\non_failure:\n  - run: x\nnotify:\n  failed:\n    - run: y\n",
    );
}

#[test]
fn case_077_a_zero_timeout_of_a_hook_command() {
    assert_faults(
        &f("always:\n  - {run: x, timeout: 0s}\n", ""),
        &[zt("always.0")],
    );
}

#[test]
fn case_078_the_timeouts_of_notification_commands() {
    assert_faults(
        &f(
            "notify:\n  failed:\n    - run: x\n  recovered:\n    - {run: y, timeout: 0s}\n",
            "",
        ),
        &[nt("notify_failed.0"), zt("notify_recovered.0")],
    );
}

#[test]
fn case_079_the_steps_without_a_timeout_in_the_order_of_the_file() {
    assert_faults(
        "format: 1\nname: w\nsteps:\n  - {id: a, run: echo}\n  - {id: b, run: echo, timeout: 1m}\n  - {id: c, run: echo}\n",
        &[nt("a"), nt("c")],
    );
}
