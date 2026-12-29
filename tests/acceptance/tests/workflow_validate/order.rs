//! Test cases, section 11: the order of the faults and the cut (cases 131 to 139).

use pero_workflow::ValidationError;

use crate::support::{ORDER, TMF, assert_faults, dv, f, un, unk, vars};

/// The faults of `ORDER`, by their `Display` texts: the specification, section 6.2.
const ORDER_FAULTS: [&str; 28] = [
    "vars names the variable B more than once",
    "vars names the variable A more than once",
    "the parameter count has choices, and its type is number: only a parameter of the type choice has choices",
    r#"the default of the parameter count is the text "many", and its type is number"#,
    r#"the parameter zone lists the choice "eu" more than once"#,
    r#"the default of the parameter zone is the text "us", which is not one of its choices"#,
    "defaults.timeout is 0s, and a timeout is at least 1s",
    "the step id a is used by 2 steps, and a step id is unique in a workflow",
    "the steps need each other in a cycle of 2 steps: b -> a -> b (each needs the next)",
    "b: needs names nope, and the workflow has no step with that id",
    "b: needs names the step itself",
    "b: needs names the step a more than once",
    "b: workdir holds a NUL character (U+0000), which cannot be passed to the operating system",
    "b: run has no command: it is empty or holds only white space",
    "b: timeout is 0s, and a timeout is at least 1s",
    "b: secrets names the secret S more than once",
    "b: probe has no command: it is empty or holds only white space",
    "b: check.file holds a NUL character (U+0000), which cannot be passed to the operating system",
    "b: check.schema holds a NUL character (U+0000), which cannot be passed to the operating system",
    "a: run holds a NUL character (U+0000), which cannot be passed to the operating system",
    "a: timeout is 0s, and a timeout is at least 1s",
    "on_success.0: workdir holds a NUL character (U+0000), which cannot be passed to the operating system",
    "on_success.0: run has no command: it is empty or holds only white space",
    "on_success.0: secrets names the secret K more than once",
    "on_failure.0: timeout is 0s, and a timeout is at least 1s",
    "always.0: run holds a NUL character (U+0000), which cannot be passed to the operating system",
    "notify_failed.0: run has no command: it is empty or holds only white space",
    "notify_recovered.0: secrets names the secret R more than once",
];

/// UN(a, x{from}) to UN(a, x{to - 1}).
fn unknown(from: usize, to: usize) -> Vec<String> {
    (from..to)
        .map(|index| un("a", &format!("x{index}")))
        .collect()
}

/// DV(V{from}) to DV(V{to - 1}).
fn doubled(from: usize, to: usize) -> Vec<String> {
    (from..to).map(|index| dv(&format!("V{index}"))).collect()
}

#[test]
fn case_131_the_faults_of_order() {
    assert_faults(ORDER, &ORDER_FAULTS);
}

#[test]
fn case_132_a_hundred_faults_are_listed_without_a_cut() {
    let faults = assert_faults(&f("", &unk(100)), &unknown(0, 100));
    assert_eq!(faults.len(), 100);
}

#[test]
fn case_133_the_entry_about_the_cut_stands_first_when_every_fault_is_about_a_command() {
    let mut expected = vec![TMF.to_string()];
    expected.extend(unknown(0, 100));
    let faults = assert_faults(&f("", &unk(101)), &expected);
    assert_eq!(faults.len(), 101);
    assert_eq!(faults.first(), Some(&ValidationError::TooManyFaults));
}

#[test]
fn case_134_a_hundred_faults_of_both_groups_are_listed_without_a_cut() {
    let mut expected = vec![dv("A")];
    expected.extend(unknown(0, 99));
    let faults = assert_faults(&f("vars: [A, A]\n", &unk(99)), &expected);
    assert_eq!(faults.len(), 100);
}

#[test]
fn case_135_the_entry_about_the_cut_stands_after_the_faults_about_no_command() {
    let mut expected = vec![dv("A"), TMF.to_string()];
    expected.extend(unknown(0, 99));
    let faults = assert_faults(&f("vars: [A, A]\n", &unk(100)), &expected);
    assert_eq!(faults.len(), 101);
}

#[test]
fn case_136_a_hundred_faults_about_no_command_are_listed_without_a_cut() {
    let faults = assert_faults(&f(&vars(100), ""), &doubled(0, 100));
    assert_eq!(faults.len(), 100);
}

#[test]
fn case_137_the_cut_leaves_no_room_for_the_fault_of_a_command() {
    let mut expected = doubled(0, 100);
    expected.push(TMF.to_string());
    let faults = assert_faults(&f(&vars(100), &unk(1)), &expected);
    assert_eq!(faults.len(), 101);
}

#[test]
fn case_138_the_cut_among_the_faults_about_no_command() {
    let mut expected = doubled(0, 100);
    expected.push(TMF.to_string());
    let faults = assert_faults(&f(&vars(150), &unk(5)), &expected);
    assert_eq!(faults.len(), 101);
}

#[test]
fn case_139_the_cut_among_the_faults_of_the_commands() {
    let mut expected = doubled(0, 60);
    expected.push(TMF.to_string());
    expected.extend(unknown(0, 40));
    let faults = assert_faults(&f(&vars(60), &unk(60)), &expected);
    assert_eq!(faults.len(), 101);
}
