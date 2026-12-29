//! Test cases, section 3: needs (cases 26 to 34).

use pero_workflow::ValidationError;

use crate::support::{assert_faults, dn, f, g, id, sn, un};

#[test]
fn case_026_a_need_that_names_no_step() {
    let faults = assert_faults(&f("", "    needs: [b]\n"), &[un("a", "b")]);
    assert_eq!(
        faults,
        vec![ValidationError::UnknownNeed {
            step: id("a"),
            need: id("b"),
        }]
    );
}

#[test]
fn case_027_a_step_that_needs_itself() {
    let faults = assert_faults(&f("", "    needs: [a]\n"), &[sn("a")]);
    assert_eq!(faults, vec![ValidationError::SelfNeed { step: id("a") }]);
}

#[test]
fn case_028_a_need_that_stands_twice() {
    let faults = assert_faults(&g(&["a", "b: a a"]), &[dn("b", "a")]);
    assert_eq!(
        faults,
        vec![ValidationError::DuplicateNeed {
            step: id("b"),
            need: id("a"),
        }]
    );
}

#[test]
fn case_029_the_needs_are_judged_in_the_order_written() {
    assert_faults(
        &g(&["a", "b: x y x x a a"]),
        &[un("b", "x"), un("b", "y"), dn("b", "x"), dn("b", "a")],
    );
}

#[test]
fn case_030_the_step_itself_twice() {
    assert_faults(&g(&["a: a a"]), &[sn("a"), dn("a", "a")]);
}

#[test]
fn case_031_three_needs_that_name_no_step() {
    assert_faults(
        &g(&["a: z y x"]),
        &[un("a", "z"), un("a", "y"), un("a", "x")],
    );
}

#[test]
fn case_032_two_needs_that_stand_twice() {
    assert_faults(&g(&["a", "b", "c: a b a b"]), &[dn("c", "a"), dn("c", "b")]);
}

#[test]
fn case_033_the_name_of_a_list_is_no_step() {
    assert_faults(&g(&["a: on_failure"]), &[un("a", "on_failure")]);
}

#[test]
fn case_034_a_need_that_stands_87355_times_gives_two_faults() {
    let file = f("", &format!("    needs: [b{}]\n", ", b".repeat(87_354)));
    assert_eq!(file.len(), 262_142);
    assert_faults(&file, &[un("a", "b"), dn("a", "b")]);
}
