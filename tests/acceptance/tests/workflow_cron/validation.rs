//! Test cases, “Validation” (cases 177 to 195): the two faults of `schedule` in `validate`,
//! their place among the faults of 101, the cut, and what `check_bytes` says about the same
//! files.
//!
//! For every file the action is `validate` of the workflow that `parse` gives. The list of
//! the `Display` texts is compared in full and in order, and every file goes through the
//! check of both functions and every fault through the check of an error
//! (`support::assert_faults`).

use pero_contracts::api::CheckLayer;
use pero_workflow::{CronError, CronField, ValidationError, ZoneError};

use crate::support::{assert_faults, check_fault, doc, doc_file, f, zone};
use crate::table_6_6::{
    ORDER_S, ORDER_S_FAULTS, SCHED, SCHED_CRON, SCHED_ZONE, TOO_MANY, ZERO_DEFAULT,
};

/// One of the cases 177 to 189: the file of the row has the faults of the row. `zones` are the
/// zones that the file names and the system must have: they are made by the helper `zone`
/// first, so that a machine without them fails with the text of that helper.
fn check_doc_case(label: &str, zones: &[&str]) {
    for name in zones {
        zone(name);
    }
    assert_faults(&doc_file(label), doc(label).faults);
}

macro_rules! doc_cases {
    ($($name:ident: $label:literal, [$($zone:literal),*];)*) => {
        $(
            #[test]
            fn $name() {
                check_doc_case($label, &[$($zone),*]);
            }
        )*
    };
}

// Cases 177 to 189: DOC-1 to DOC-13 of section 6.6, one case each (V1 to V3, V5, V6, V7, M1,
// M2). A line is the test, the file, and the zones of the database that the file names.
doc_cases! {
    case_177_doc_1_the_schedule_of_the_example_of_the_concept_has_no_fault: "DOC-1", ["Europe/Warsaw"];
    case_178_doc_2_a_schedule_without_a_zone_has_no_fault: "DOC-2", [];
    case_179_doc_3_a_schedule_in_utc_has_no_fault: "DOC-3", [];
    case_180_doc_4_a_zone_in_lower_case_has_no_fault: "DOC-4", ["europe/warsaw"];
    case_181_doc_5_a_tab_between_two_fields_has_no_fault: "DOC-5", [];
    case_182_doc_6_a_broken_expression_and_an_unknown_zone_are_two_faults: "DOC-6", [];
    case_183_doc_7_a_broken_expression_is_a_fault_also_when_the_schedule_is_off: "DOC-7", [];
    case_184_doc_8_a_fixed_offset_is_no_zone: "DOC-8", [];
    case_185_doc_9_an_empty_expression_and_an_empty_zone_are_two_faults: "DOC-9", [];
    case_186_doc_10_numbers_are_read_as_texts_and_are_two_faults: "DOC-10", [];
    case_187_doc_11_a_nul_and_a_line_separator_reach_a_message_only_escaped: "DOC-11", [];
    case_188_doc_12_a_block_text_ends_with_a_line_break_and_is_refused: "DOC-12", [];
    case_189_doc_13_an_expression_that_names_no_date_is_a_fault: "DOC-13", [];
}

/// `u<i>: needs names nope, and the workflow has no step with that id`.
fn unknown_need(index: usize) -> String {
    format!("u{index}: needs names nope, and the workflow has no step with that id")
}

/// `the parameter p<iii> has the type choice and no choices`.
fn no_choices(index: usize) -> String {
    format!("the parameter p{index:03} has the type choice and no choices")
}

/// `CUT-A` of section 6.6: `SCHED` and 101 steps with one fault each.
fn cut_a() -> String {
    let mut file = format!("format: 1\nname: w\n{SCHED}\ndefaults: {{timeout: 1m}}\nsteps:\n");
    for index in 0..=100 {
        file.push_str(&format!("  - {{id: u{index}, run: echo, needs: [nope]}}\n"));
    }
    file
}

/// `CUT-B(n)` of section 6.6: n parameters with one fault each, `SCHED` and a default timeout
/// of `0s`.
fn cut_b(count: usize) -> String {
    let mut file = String::from("format: 1\nname: w\nparams:\n");
    for index in 0..count {
        file.push_str(&format!("  p{index:03}: {{type: choice, default: x}}\n"));
    }
    file.push_str(SCHED);
    file.push_str("\ndefaults: {timeout: 0s}\nsteps:\n  - id: a\n    run: echo\n");
    file
}

/// Case 190: in the order of 101, O1 the two faults stand after the last fault of the
/// parameters and before the fault of the default timeout, the expression first; they hide no
/// other fault and none hides them (V4, V5).
#[test]
fn case_190_order_s_the_two_faults_stand_between_the_parameters_and_the_default_timeout() {
    assert_eq!(ORDER_S_FAULTS.len(), 6, "the faults of ORDER-S");
    assert_faults(ORDER_S, ORDER_S_FAULTS);
}

/// Case 191: the two faults count toward the cut (V4): with 101 faults of commands behind
/// them, 98 of those are listed.
#[test]
fn case_191_cut_a_the_two_faults_count_toward_the_cut() {
    let mut expected = vec![
        SCHED_CRON.to_owned(),
        SCHED_ZONE.to_owned(),
        TOO_MANY.to_owned(),
    ];
    expected.extend((0..=97).map(unknown_need));
    assert_eq!(expected.len(), 101, "the entries of CUT-A");
    assert_faults(&cut_a(), &expected);
}

/// Case 192: the two faults are cut like every other fault (V4): after 100, 99 and 98 faults
/// of the parameters.
#[test]
fn case_192_cut_b_the_two_faults_are_cut_like_every_other_fault() {
    // CUT-B(100): the faults of SCHED are cut.
    let mut expected: Vec<String> = (0..100).map(no_choices).collect();
    expected.push(TOO_MANY.to_owned());
    assert_eq!(expected.len(), 101, "the entries of CUT-B(100)");
    assert_faults(&cut_b(100), &expected);

    // CUT-B(99): the fault of the zone is cut.
    let mut expected: Vec<String> = (0..99).map(no_choices).collect();
    expected.push(SCHED_CRON.to_owned());
    expected.push(TOO_MANY.to_owned());
    assert_eq!(expected.len(), 101, "the entries of CUT-B(99)");
    assert_faults(&cut_b(99), &expected);

    // CUT-B(98): the fault of the default timeout is cut.
    let mut expected: Vec<String> = (0..98).map(no_choices).collect();
    expected.push(SCHED_CRON.to_owned());
    expected.push(SCHED_ZONE.to_owned());
    expected.push(TOO_MANY.to_owned());
    assert_eq!(expected.len(), 101, "the entries of CUT-B(98)");
    let faults = assert_faults(&cut_b(98), &expected);
    assert!(
        faults.iter().all(|fault| fault.to_string() != ZERO_DEFAULT),
        "case 192: the fault of the default timeout is cut in CUT-B(98)"
    );
}

/// Case 193: the faults of DOC-6 as values: the variants and their fields, without a step,
/// with the `Display` text as message, and as findings of the layer `file` (V2 to V4, V7, V8).
#[test]
fn case_193_doc_6_the_two_faults_as_values() {
    let faults = assert_faults(&doc_file("DOC-6"), doc("DOC-6").faults);
    assert_eq!(
        faults,
        [
            ValidationError::InvalidCron {
                error: CronError::FieldCount {
                    cron: "not a cron".to_owned(),
                    found: 3,
                },
            },
            ValidationError::InvalidTimeZone {
                error: ZoneError::Unknown {
                    zone: "Nowhere/None".to_owned(),
                },
            },
        ],
        "case 193"
    );
    for fault in &faults {
        let text = fault.to_string();
        assert_eq!(fault.step(), None, "case 193: step() of {fault:?}");
        assert_eq!(fault.message(), text, "case 193: message() of {fault:?}");
        let finding = fault.finding();
        assert_eq!(finding.layer, CheckLayer::File, "case 193: {fault:?}");
        assert_eq!(finding.step, None, "case 193: {fault:?}");
        assert_eq!(finding.message, text, "case 193: {fault:?}");
    }
}

/// Case 194: a workflow without `schedule` has no fault of this task (V1).
#[test]
fn case_194_a_file_without_a_schedule_has_no_fault() {
    assert_faults::<&str>(&f("", ""), &[]);
}

/// Case 195: the texts and the bounds of the two faults, on values built by hand (M1, M3, V4,
/// V8).
#[test]
fn case_195_the_two_faults_built_by_hand_keep_the_rules_of_a_message() {
    // (a) The fault of a machine without a time zone database.
    let fault = ValidationError::InvalidTimeZone {
        error: ZoneError::NoDatabase {
            zone: "Europe/Kyiv".to_owned(),
        },
    };
    assert_eq!(
        fault.to_string(),
        r#"schedule.timezone is not valid: the time zone "Europe/Kyiv" cannot be looked up, because the system has no time zone database: only UTC is known"#,
        "case 195 (a)"
    );
    check_fault(&fault);
    assert_eq!(fault.step(), None, "case 195 (a): step()");

    // (b) The `Entry` of case 6 (b).
    let fault = ValidationError::InvalidCron {
        error: CronError::Entry {
            cron: "\"".repeat(10_000),
            field: CronField::DayOfMonth,
            entry: "\u{2028}".repeat(10_000),
        },
    };
    let length = fault.to_string().chars().count();
    assert!(length <= 348, "case 195 (b): {length} characters");
    check_fault(&fault);
    assert_eq!(fault.step(), None, "case 195 (b): step()");

    // (c) The error of case 12 (b).
    let fault = ValidationError::InvalidTimeZone {
        error: ZoneError::NoDatabase {
            zone: "\"".repeat(10_000),
        },
    };
    let length = fault.to_string().chars().count();
    assert!(length <= 200, "case 195 (c): {length} characters");
    check_fault(&fault);
    assert_eq!(fault.step(), None, "case 195 (c): step()");
}
