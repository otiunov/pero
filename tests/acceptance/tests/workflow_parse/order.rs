//! Cases 29 to 48: the stages and the order of faults (O1 to O4).

use pero_contracts::StepId;
use pero_workflow::{ParseError, parse_bytes};

use crate::support::{
    A_SINGLE_VALUE, WF, assert_fault, assert_invalid, assert_syntax, at, contract_message,
    duplicate, fails, missing, tag, unknown, unsupported, w,
};

/// The file of cases 29 and 48: an unknown field on line 2 and a quote that is not closed on
/// line 3.
const UNCLOSED_AFTER_UNKNOWN: &str = "format: 1\ncolor: blue\nname: \"w\nsteps: []\n";

#[test]
fn case_29_a_fault_of_the_syntax_comes_before_an_unknown_field_above_it() {
    assert_syntax(UNCLOSED_AFTER_UNKNOWN, at(3, 7));
}

#[test]
fn case_30_a_newer_format_comes_before_an_unknown_field_above_it() {
    assert_fault(
        "color: blue\nname: w\nsteps: []\nformat: 2\n",
        &unsupported(at(4, 9), 2),
    );
}

#[test]
fn case_31_a_tag_comes_before_a_newer_format() {
    assert_fault(
        "format: 2\nname: !!str w\nsteps: []\n",
        &tag(at(2, 7), "!!str"),
    );
}

#[test]
fn case_32_a_node_with_a_tag_and_an_anchor_fails_with_the_tag() {
    assert_fault(
        "format: 1\nname: w\nsteps:\n  - id: a\n    run: &x !!str echo\n",
        &tag(at(5, 13), "!!str"),
    );
}

#[test]
fn case_33_an_alias_comes_before_a_quote_that_is_not_closed_below_it() {
    assert_fault(
        w("schedule:\n  cron: *x\n", "    workdir: \"x\n"),
        &ParseError::Alias { place: at(4, 9) },
    );
}

#[test]
fn case_34_an_anchor_comes_before_a_tag_below_it() {
    assert_fault(
        w("defaults: &d\n  timeout: 1m\n", "    workdir: !!str x\n"),
        &ParseError::Anchor { place: at(3, 11) },
    );
}

#[test]
fn case_35_an_anchor_comes_before_the_alias_to_it() {
    assert_fault(
        w("description: &d x\n", "    workdir: *d\n"),
        &ParseError::Anchor { place: at(3, 14) },
    );
}

#[test]
fn case_36_an_unknown_field_written_twice_is_an_unknown_field() {
    assert_fault(
        w("color: 1\ncolor: 2\n", ""),
        &unknown(at(3, 1), "color", &WF),
    );
}

#[test]
fn case_37_a_key_written_twice_fails_before_its_value_is_looked_at() {
    assert_fault(w("name: {a: b}\n", ""), &duplicate(at(3, 1), "name"));
    assert_fault(
        "format: 1\nname: w\nsteps: []\nsteps: none\n",
        &duplicate(at(4, 1), "steps"),
    );
}

#[test]
fn case_38_a_value_is_read_to_its_end_before_the_next_key() {
    assert_invalid(
        w("description: [a]\ncolor: 1\n", ""),
        at(3, 14),
        A_SINGLE_VALUE,
    );
}

#[test]
fn case_39_an_unknown_field_fails_before_the_value_of_a_later_key() {
    assert_fault(
        w("color: 1\ndescription: [a]\n", ""),
        &unknown(at(3, 1), "color", &WF),
    );
}

#[test]
fn case_40_a_missing_field_is_found_when_its_mapping_ends() {
    assert_fault(
        "format: 1\nname: w\nsteps:\n  - id: a\n  - id: b\n    run: echo\n    color: 1\n",
        &missing(at(4, 5), "run"),
    );
}

#[test]
fn case_41_a_missing_field_comes_before_what_follows_its_mapping() {
    assert_fault(
        "format: 1\nname: w\nsteps:\n  - id: a\ncolor: 1\n",
        &missing(at(4, 5), "run"),
    );
}

#[test]
fn case_42_an_unknown_field_comes_before_a_missing_field_below_it() {
    assert_fault(
        "format: 1\nname: w\ncolor: 1\nsteps:\n  - id: a\n",
        &unknown(at(3, 1), "color", &WF),
    );
}

#[test]
fn case_43_a_fault_of_a_value_comes_before_a_missing_field_of_its_mapping() {
    assert_invalid(
        "format: 1\nname: w\nsteps:\n  - id: A B\n",
        at(4, 9),
        &contract_message::<StepId>("A B"),
    );
}

#[test]
fn case_44_of_several_missing_fields_of_the_workflow_the_first_is_reported() {
    assert_fault("format: 1\n", &missing(at(1, 1), "name"));
    assert_fault("format: 1\nname: w\n", &missing(at(1, 1), "steps"));
}

#[test]
fn case_45_of_several_missing_fields_of_a_step_the_first_is_reported() {
    let expected = missing(at(4, 5), "id");
    assert_fault("format: 1\nname: w\nsteps:\n  - {}\n", &expected);
    assert_fault("format: 1\nname: w\nsteps:\n  - run: echo\n", &expected);
}

#[test]
fn case_46_of_several_missing_fields_of_a_check_the_first_is_reported() {
    let expected = missing(at(6, 12), "file");
    assert_fault(w("", "    check: {}\n"), &expected);
    assert_fault(w("", "    check: {schema: s.json}\n"), &expected);
}

#[test]
fn case_47_of_several_missing_fields_of_a_parameter_the_first_is_reported() {
    assert_fault(w("params:\n  a: {}\n", ""), &missing(at(4, 6), "type"));
    assert_fault(
        w("params:\n  a: {default: x}\n", ""),
        &missing(at(4, 6), "type"),
    );
    assert_fault(
        w("params:\n  a: {type: string}\n", ""),
        &missing(at(4, 6), "default"),
    );
}

#[test]
fn case_48_a_file_has_one_fault_and_the_same_one_on_every_call() {
    let first = fails(UNCLOSED_AFTER_UNKNOWN);
    assert_eq!(parse_bytes(UNCLOSED_AFTER_UNKNOWN.as_bytes()), Err(first));
}
