//! Test cases, section 2: the list of steps (cases 12 to 25).

use pero_workflow::ValidationError;

use crate::support::{
    NO_STEPS, assert_faults, assert_none, br, cy, dup_id, g, id, list_lines, many, nt, sn, tms,
};

#[test]
fn case_012_a_workflow_without_steps() {
    let faults = assert_faults("format: 1\nname: w\nsteps: []\n", &[NO_STEPS]);
    assert_eq!(faults, vec![ValidationError::NoSteps]);
}

#[test]
fn case_013_without_steps_the_lists_are_still_judged() {
    assert_faults(
        "format: 1\nname: w\nsteps: []\non_success:\n  - run: \"\"\n",
        &[NO_STEPS.to_string(), br("on_success.0"), nt("on_success.0")],
    );
}

#[test]
fn case_014_a_thousand_steps_are_allowed() {
    assert_none(&many(1000));
}

#[test]
fn case_015_one_step_more_than_the_limit() {
    let faults = assert_faults(&many(1001), &[tms(1001)]);
    assert_eq!(faults, vec![ValidationError::TooManySteps { count: 1001 }]);
}

#[test]
fn case_016_above_the_limit_the_steps_are_not_judged_one_by_one() {
    let file = many(1001);
    assert_eq!(file.matches("defaults: {timeout: 1m}\n").count(), 1);
    assert_eq!(file.matches("id: s7,").count(), 1);
    let file = file
        .replace("defaults: {timeout: 1m}\n", "")
        .replace("id: s7,", "id: s8,");
    assert_eq!(file.matches("id: s8,").count(), 2);
    let file = format!("{file}on_success:\n  - {{run: x}}\n");
    assert_faults(&file, &[tms(1001), nt("on_success.0")]);
}

#[test]
fn case_017_nine_thousand_steps_give_one_fault() {
    let file = many(9000);
    assert_eq!(file.len(), 241_939);
    assert_faults(&file, &[tms(9000)]);
}

#[test]
fn case_018_a_workflow_at_every_limit_has_no_fault() {
    let mut file = many(1000);
    file.push_str(&list_lines("on_success", 100));
    file.push_str(&list_lines("on_failure", 100));
    file.push_str(&list_lines("always", 100));
    file.push_str("notify:\n  failed:\n");
    file.push_str(&"    - {run: x}\n".repeat(100));
    file.push_str("  recovered:\n");
    file.push_str(&"    - {run: x}\n".repeat(100));
    assert_none(&file);
}

#[test]
fn case_019_two_steps_with_one_id() {
    let faults = assert_faults(&g(&["a", "a"]), &[dup_id("a", 2)]);
    assert_eq!(
        faults,
        vec![ValidationError::DuplicateStepId {
            id: id("a"),
            count: 2,
        }]
    );
}

#[test]
fn case_020_an_id_is_reported_once_with_the_number_of_its_steps() {
    assert_faults(
        &g(&["a", "b", "a", "b", "a"]),
        &[dup_id("a", 3), dup_id("b", 2)],
    );
}

#[test]
fn case_021_the_ids_are_reported_in_the_order_of_their_first_steps() {
    assert_faults(&g(&["b", "a", "a", "b"]), &[dup_id("b", 2), dup_id("a", 2)]);
}

#[test]
fn case_022_a_need_of_a_shared_id_names_a_step() {
    assert_faults(&g(&["a", "a", "b: a"]), &[dup_id("a", 2)]);
}

#[test]
fn case_023_a_shared_id_names_its_first_step_in_the_cycle_search() {
    assert_faults(
        &g(&["a: b", "a", "b: a"]),
        &[dup_id("a", 2), cy(2, "a -> b -> a")],
    );
}

#[test]
fn case_024_the_second_step_of_a_shared_id_needs_itself() {
    assert_faults(&g(&["a", "a: a"]), &[dup_id("a", 2), sn("a")]);
}

#[test]
fn case_025_the_steps_of_a_shared_id_are_judged_one_by_one() {
    assert_faults(
        "format: 1\nname: w\nsteps:\n  - {id: a, run: echo}\n  - {id: a, run: \"\"}\n",
        &[dup_id("a", 2), nt("a"), br("a"), nt("a")],
    );
}
