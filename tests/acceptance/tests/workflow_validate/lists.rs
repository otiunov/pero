//! Test cases, section 10: the five lists (cases 127 to 130).

use pero_workflow::ValidationError;

use crate::support::{assert_faults, list, nt, tmc};
use crate::values::LISTS;

#[test]
fn case_127_the_commands_of_the_five_lists_in_their_order() {
    assert_faults(
        "format: 1\nname: w\nsteps:\n  - {id: a, run: echo, timeout: 1m}\non_success:\n  - {run: x}\non_failure:\n  - {run: x, timeout: 1m}\n  - {run: x}\nalways:\n  - {run: x}\nnotify:\n  failed:\n    - {run: x}\n  recovered:\n    - {run: x, timeout: 1m}\n    - {run: x, timeout: 1m}\n    - {run: x}\n",
        &[
            nt("on_success.0"),
            nt("on_failure.1"),
            nt("always.0"),
            nt("notify_failed.0"),
            nt("notify_recovered.2"),
        ],
    );
}

#[test]
fn case_128_a_list_of_101_commands_is_one_fault_and_its_commands_are_not_judged() {
    for (command_list, path) in LISTS {
        let faults = assert_faults(&list(path, 101), &[tmc(path)]);
        assert_eq!(
            faults,
            vec![ValidationError::TooManyCommands {
                list: command_list,
                count: 101,
            }],
            "{path}"
        );
    }
}

#[test]
fn case_129_a_list_of_100_commands_is_judged_command_by_command() {
    let expected: Vec<String> = (0..100)
        .map(|index| nt(&format!("on_success.{index}")))
        .collect();
    assert_faults(&list("on_success", 100), &expected);
}

#[test]
fn case_130_the_commands_of_one_list_by_position() {
    assert_faults(
        &list("on_success", 3),
        &[nt("on_success.0"), nt("on_success.1"), nt("on_success.2")],
    );
}
