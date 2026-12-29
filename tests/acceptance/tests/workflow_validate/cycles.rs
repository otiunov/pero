//! Test cases, section 4: cycles (cases 35 to 54).

use pero_contracts::StepId;
use pero_workflow::ValidationError;

use crate::support::{assert_faults, assert_none, cy, g, id, ring, sn, un};

/// A `Cycle` of these steps.
fn cycle(steps: &[&str]) -> ValidationError {
    ValidationError::Cycle {
        steps: steps.iter().map(|step| id(step)).collect(),
    }
}

#[test]
fn case_035_two_steps_that_need_each_other() {
    let faults = assert_faults(&g(&["a: b", "b: a"]), &[cy(2, "a -> b -> a")]);
    assert_eq!(faults, vec![cycle(&["a", "b"])]);
}

#[test]
fn case_036_a_cycle_of_three_follows_the_needs() {
    let faults = assert_faults(&g(&["a: c", "b: a", "c: b"]), &[cy(3, "a -> c -> b -> a")]);
    assert_eq!(faults, vec![cycle(&["a", "c", "b"])]);
}

#[test]
fn case_037_a_cycle_starts_with_its_first_step_in_the_file() {
    assert_faults(&g(&["c: a", "b: c", "a: b"]), &[cy(3, "c -> a -> b -> c")]);
}

#[test]
fn case_038_a_step_that_leads_into_a_cycle_is_not_part_of_it() {
    assert_faults(&g(&["x: a", "a: b", "b: a"]), &[cy(2, "a -> b -> a")]);
}

#[test]
fn case_039_a_cycle_that_the_walk_meets_in_its_middle_is_turned() {
    assert_faults(
        &g(&["x: c", "a: b", "b: c", "c: a"]),
        &[cy(3, "a -> b -> c -> a")],
    );
}

#[test]
fn case_040_a_walk_of_two_steps_into_a_cycle() {
    assert_faults(&g(&["x: y", "y: z", "z: y"]), &[cy(2, "y -> z -> y")]);
}

#[test]
fn case_041_two_cycles_in_the_order_of_the_search() {
    assert_faults(
        &g(&["a: b", "b: a", "c: d", "d: c"]),
        &[cy(2, "a -> b -> a"), cy(2, "c -> d -> c")],
    );
}

#[test]
fn case_042_a_second_loop_through_a_freed_step_is_not_reported() {
    assert_faults(&g(&["a: b", "b: a c", "c: b"]), &[cy(2, "a -> b -> a")]);
}

#[test]
fn case_043_the_walk_passes_a_free_step() {
    assert_faults(&g(&["a: b c", "b", "c: a"]), &[cy(2, "a -> c -> a")]);
}

#[test]
fn case_044_the_first_edge_decides_the_cycle() {
    assert_faults(&g(&["a: c b", "b: a", "c: a"]), &[cy(2, "a -> c -> a")]);
}

#[test]
fn case_045_a_cycle_of_four_shows_three_ids() {
    let faults = assert_faults(
        &g(&["a: b", "b: c", "c: d", "d: a"]),
        &[cy(4, "a -> b -> c -> ... -> a")],
    );
    assert_eq!(faults, vec![cycle(&["a", "b", "c", "d"])]);
}

#[test]
fn case_046_a_cycle_of_five_shows_three_ids() {
    assert_faults(
        &g(&["a: b", "b: c", "c: d", "d: e", "e: a"]),
        &[cy(5, "a -> b -> c -> ... -> a")],
    );
}

#[test]
fn case_047_a_cycle_stands_before_the_faults_of_its_steps() {
    assert_faults(
        &g(&["a: a b zz", "b: a"]),
        &[cy(2, "a -> b -> a"), sn("a"), un("a", "zz")],
    );
}

#[test]
fn case_048_the_steps_whose_needs_are_met_are_released_first() {
    assert_faults(
        &g(&["a", "b: a c", "c: b", "d: c"]),
        &[cy(2, "b -> c -> b")],
    );
}

#[test]
fn case_049_three_cycles_that_hang_on_each_other() {
    assert_faults(
        &g(&["a: b", "b: a", "c: a d", "d: c", "e: c f", "f: e"]),
        &[
            cy(2, "a -> b -> a"),
            cy(2, "c -> d -> c"),
            cy(2, "e -> f -> e"),
        ],
    );
}

#[test]
fn case_050_a_step_of_a_found_cycle_is_free_for_the_next_walk() {
    assert_faults(
        &g(&["a: b c", "b: a", "c: d", "d: c"]),
        &[cy(2, "a -> b -> a"), cy(2, "c -> d -> c")],
    );
}

#[test]
fn case_051_two_cycles_behind_one_step() {
    assert_faults(
        &g(&["t: a c", "a: b", "b: a", "c: d", "d: c"]),
        &[cy(2, "a -> b -> a"), cy(2, "c -> d -> c")],
    );
}

#[test]
fn case_052_a_ring_of_a_thousand_steps_is_one_cycle() {
    let faults = assert_faults(&ring(1000), &[cy(1000, "s0 -> s1 -> s2 -> ... -> s0")]);
    let steps: Vec<StepId> = (0..1000).map(|index| id(&format!("s{index}"))).collect();
    assert_eq!(faults, vec![ValidationError::Cycle { steps }]);
}

#[test]
fn case_053_a_chain_of_a_thousand_steps_written_backwards_has_no_fault() {
    let items: Vec<String> = (1..1000)
        .rev()
        .map(|index| format!("s{index}: s{}", index - 1))
        .chain(["s0".to_string()])
        .collect();
    assert_eq!(items.len(), 1000);
    assert_none(&g(&items));
}

#[test]
fn case_054_the_longest_ids_in_a_cycle() {
    let a = "a".repeat(64);
    let b = "b".repeat(64);
    let c = "c".repeat(64);
    let d = "d".repeat(64);

    let three = g(&[
        format!("{a}: {b}"),
        format!("{b}: {c}"),
        format!("{c}: {a}"),
    ]);
    let faults = assert_faults(&three, &[cy(3, &format!("{a} -> {b} -> {c} -> {a}"))]);
    assert_eq!(faults.len(), 1);
    assert_eq!(faults[0].to_string().chars().count(), 339);
    assert_eq!(faults, vec![cycle(&[&a, &b, &c])]);

    let four = g(&[
        format!("{a}: {b}"),
        format!("{b}: {c}"),
        format!("{c}: {d}"),
        format!("{d}: {a}"),
    ]);
    let text = format!(
        "the steps need each other in a cycle of 4 steps: {a} -> {b} -> {c} -> ... -> {a} (each needs the next)"
    );
    let faults = assert_faults(&four, &[&text]);
    assert_eq!(faults.len(), 1);
    assert_eq!(faults[0].to_string().chars().count(), 346);
    assert_eq!(faults, vec![cycle(&[&a, &b, &c, &d])]);
}
