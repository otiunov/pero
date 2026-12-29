//! Four tests that are not numbered cases of `test-cases.md`. Design review 1, finding 1, found
//! that parts of the statements O1, H1, S2 and S3 are fixed by no numbered case, and gives
//! these four files with their expected lists. They test the statements as the specification
//! words them. None of the files holds a `schedule` block.

use crate::support::{NO_STEPS, ZD, assert_faults, br, dup_id, dv, g, list_lines, nt, tmc, tms};

/// O1 and H1: `TooManyCommands` stands among the faults about no single command, after `vars`
/// and before the first command, in the order `on_success`, `on_failure`, `always`, whatever
/// the order of the lists in the file. The commands of a list that is not too long are still
/// judged, and those of a long list are not.
#[test]
fn review_1_finding_1_a_long_lists_stand_before_the_commands_in_the_order_of_o1() {
    let file = format!(
        "format: 1\nname: w\nvars: [A, A]\nsteps:\n  - {{id: a, run: echo}}\n{}{}on_failure:\n  - {{run: \"\"}}\n",
        list_lines("always", 101),
        list_lines("on_success", 101),
    );
    assert_faults(
        &file,
        &[
            dv("A"),
            tmc("on_success"),
            tmc("always"),
            nt("a"),
            br("on_failure.0"),
            nt("on_failure.0"),
        ],
    );
}

/// S2: above the limit no rule looks at the steps one by one. The 1,001 steps are a ring, and
/// the first of them has a need that names no step: there is no `Cycle` and no fault of a
/// need.
#[test]
fn review_1_finding_1_b_above_the_limit_there_is_no_cycle_and_no_fault_of_a_need() {
    let mut items = vec!["s0: s1 nope".to_string()];
    items.extend((1..=1000).map(|index| format!("s{index}: s{}", (index + 1) % 1001)));
    assert_eq!(items.len(), 1001);
    assert_faults(&g(&items), &[tms(1001)]);
}

/// O1: `ZeroDefaultTimeout` stands before `NoSteps`.
#[test]
fn review_1_finding_1_c_a_zero_default_stands_before_no_steps() {
    assert_faults(
        "format: 1\nname: w\ndefaults: {timeout: 0s}\nsteps: []\n",
        &[ZD, NO_STEPS],
    );
}

/// S3: twelve ids that two steps share are reported in the order of their first steps.
#[test]
fn review_1_finding_1_d_twelve_shared_ids_in_the_order_of_their_first_steps() {
    let first = ["k", "c", "x", "a", "m", "q", "b", "z", "e", "t", "h", "d"];
    let items: Vec<&str> = first.iter().chain(first.iter().rev()).copied().collect();
    assert_eq!(
        items,
        [
            "k", "c", "x", "a", "m", "q", "b", "z", "e", "t", "h", "d", "d", "h", "t", "e", "z",
            "b", "q", "m", "a", "x", "c", "k",
        ]
    );
    let expected: Vec<String> = first.iter().map(|id| dup_id(id, 2)).collect();
    assert_faults(&g(&items), &expected);
}
