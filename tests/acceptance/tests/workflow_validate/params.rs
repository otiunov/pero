//! Test cases, section 9: parameters (cases 99 to 126).
//!
//! A quoted value is written as it stands in the message, in a raw string: `r#""a\0""#` is a
//! quote, `a`, a backslash, `0` and a quote.

use pero_contracts::workflow::{ParamType, ParamValue};
use pero_workflow::ValidationError;

use crate::support::{
    NOC, assert_faults, assert_none, cn, dc, f, nc, nch, nd, p, param, wt, wt_of,
};

#[test]
fn case_099_a_text_as_the_default_of_a_bool() {
    let faults = assert_faults(
        &p("{type: bool, default: eu}"),
        &[wt(r#"the text "eu""#, "bool")],
    );
    assert_eq!(
        faults,
        vec![ValidationError::DefaultWrongType {
            param: param("p"),
            expected: ParamType::Bool,
            default: ParamValue::String("eu".to_string()),
        }]
    );
}

#[test]
fn case_100_what_is_no_boolean() {
    let rows = [
        ("{type: bool, default: yes}", r#"the text "yes""#),
        ("{type: bool, default: 1}", "the number 1"),
        ("{type: bool, default: \"true\"}", r#"the text "true""#),
    ];
    for (def, found) in rows {
        assert_faults(&p(def), &[wt(found, "bool")]);
    }
}

#[test]
fn case_101_what_is_no_text() {
    let rows = [
        ("{type: string, default: 3}", "the number 3"),
        ("{type: string, default: true}", "the boolean true"),
        ("{type: string, default: 1.50}", "the number 1.5"),
        ("{type: string, default: 0x1F}", "the number 31"),
        ("{type: string, default: -7}", "the number -7"),
        ("{type: string, default: 3.0}", "the number 3.0"),
        (
            "{type: string, default: 18446744073709551615}",
            "the number 18446744073709551615",
        ),
    ];
    for (def, found) in rows {
        assert_faults(&p(def), &[wt(found, "string")]);
    }
}

#[test]
fn case_102_what_is_no_number() {
    let rows = [
        ("{type: number, default: \"3\"}", r#"the text "3""#),
        ("{type: number, default: 010}", r#"the text "010""#),
        ("{type: number, default: 1_000}", r#"the text "1_000""#),
        ("{type: number, default: true}", "the boolean true"),
    ];
    for (def, found) in rows {
        assert_faults(&p(def), &[wt(found, "number")]);
    }
}

#[test]
fn case_103_a_number_or_a_boolean_as_the_default_of_a_choice() {
    let rows = [
        (
            "{type: choice, choices: [1, 2], default: 1}",
            "the number 1",
        ),
        (
            "{type: choice, choices: [true, false], default: true}",
            "the boolean true",
        ),
    ];
    for (def, found) in rows {
        assert_faults(&p(def), &[wt(found, "choice")]);
    }
}

#[test]
fn case_104_a_default_that_is_not_one_of_the_choices() {
    let faults = assert_faults(
        &p("{type: choice, choices: [a, b], default: c}"),
        &[nc(r#""c""#)],
    );
    assert_eq!(
        faults,
        vec![ValidationError::DefaultNotAChoice {
            param: param("p"),
            default: "c".to_string(),
        }]
    );
}

#[test]
fn case_105_a_choice_without_choices() {
    for def in [
        "{type: choice, default: a}",
        "{type: choice, choices: [], default: a}",
    ] {
        let faults = assert_faults(&p(def), &[NOC]);
        assert_eq!(
            faults,
            vec![ValidationError::NoChoices { param: param("p") }],
            "{def}"
        );
    }
}

#[test]
fn case_106_a_choice_without_choices_and_with_a_number_as_default() {
    assert_faults(
        &p("{type: choice, default: 1}"),
        &[NOC.to_string(), wt("the number 1", "choice")],
    );
}

#[test]
fn case_107_choices_on_another_type_than_choice() {
    let faults = assert_faults(
        &p("{type: string, choices: [a], default: a}"),
        &[cn("string")],
    );
    assert_eq!(
        faults,
        vec![ValidationError::ChoicesNotAllowed {
            param: param("p"),
            kind: ParamType::String,
        }]
    );
    assert_faults(
        &p("{type: bool, choices: [true], default: true}"),
        &[cn("bool")],
    );
}

#[test]
fn case_108_the_choices_of_another_type_are_not_looked_at_further() {
    assert_faults(
        &p("{type: number, choices: [a, a], default: x}"),
        &[cn("number"), wt(r#"the text "x""#, "number")],
    );
}

#[test]
fn case_109_a_choice_that_stands_twice() {
    let faults = assert_faults(
        &p("{type: choice, choices: [a, a], default: b}"),
        &[dc(r#""a""#), nc(r#""b""#)],
    );
    assert_eq!(
        faults.first(),
        Some(&ValidationError::DuplicateChoice {
            param: param("p"),
            choice: "a".to_string(),
        })
    );
}

#[test]
fn case_110_a_choice_is_reported_once_at_its_second_entry() {
    assert_faults(
        &p("{type: choice, choices: [a, b, a, a, b], default: a}"),
        &[dc(r#""a""#), dc(r#""b""#)],
    );
}

#[test]
fn case_111_choices_that_differ_in_case_or_in_a_blank_are_different() {
    assert_none(&p("{type: choice, choices: [a, A, \" a\"], default: A}"));
}

#[test]
fn case_112_defaults_that_match_their_types() {
    assert_none(&f(
        "params:\n  a: {type: number, default: 0.5}\n  b: {type: number, default: -3}\n  c: {type: number, default: 0x1F}\n  d: {type: bool, default: True}\n  e: {type: string, default: \"2026\"}\n  f: {type: string, default: \"\"}\n  g: {type: choice, choices: [eu, us], default: eu}\n  h: {type: number, default: 1e3}\n  i: {type: choice, choices: [\"\"], default: \"\"}\n",
        "",
    ));
}

#[test]
fn case_113_the_parameters_are_judged_in_the_order_of_their_names() {
    let file = f(
        "params:\n  b: {type: bool, default: x}\n  a: {type: bool, default: y}\n  a_1: {type: bool, default: z}\n  a0: {type: bool, default: q}\n",
        "",
    );
    let expected: Vec<String> = [("a", "y"), ("a0", "q"), ("a_1", "z"), ("b", "x")]
        .iter()
        .map(|(name, value)| {
            format!(
                "the default of the parameter {name} is the text \"{value}\", and its type is bool: a boolean is written true or false, without quotes"
            )
        })
        .collect();
    assert_faults(&file, &expected);
}

#[test]
fn case_114_a_long_default_is_cut_in_the_text_and_whole_in_the_value() {
    let long = "k".repeat(100);
    let faults = assert_faults(
        &p(&format!("{{type: number, default: \"{long}\"}}")),
        &[wt(&format!("the text \"{}\"...", "k".repeat(64)), "number")],
    );
    assert_eq!(
        faults,
        vec![ValidationError::DefaultWrongType {
            param: param("p"),
            expected: ParamType::Number,
            default: ParamValue::String(long),
        }]
    );
}

#[test]
fn case_115_a_quote_a_line_break_and_a_backslash_in_a_default_are_escaped() {
    assert_faults(
        &p("{type: number, default: \"say \\\"hi\\\"\\n\\\\\"}"),
        &[r#"the default of the parameter p is the text "say \"hi\"\n\\", and its type is number"#],
    );
}

#[test]
fn case_116_line_separators_and_control_characters_in_a_default_are_escaped() {
    assert_faults(
        &p("{type: number, default: \"a\\u2028b\\u0085c\\td\\x7fe\\u2029\"}"),
        &[
            r#"the default of the parameter p is the text "a\u{2028}b\u{85}c\td\u{7f}e\u{2029}", and its type is number"#,
        ],
    );
}

#[test]
fn case_117_a_long_choice_is_cut() {
    let c = "c".repeat(70);
    assert_faults(
        &p(&format!(
            "{{type: choice, choices: [{c}, {c}], default: {c}}}"
        )),
        &[dc(&format!("\"{}\"...", "c".repeat(64)))],
    );
}

#[test]
fn case_118_the_cut_counts_characters_and_not_bytes() {
    let default = "é".repeat(65);
    assert_faults(
        &p(&format!(
            "{{type: choice, choices: [a], default: \"{default}\"}}"
        )),
        &[nc(&format!("\"{}\"...", "é".repeat(64)))],
    );
}

#[test]
fn case_119_the_longest_name_and_a_default_of_quotes() {
    let name = "p".repeat(64);
    let file = f(
        &format!(
            "params:\n  {name}: {{type: bool, default: \"{}\"}}\n",
            "\\\"".repeat(40)
        ),
        "",
    );
    let found = format!("the text \"{}\"...", "\\\"".repeat(32));
    assert_faults(&file, &[wt_of(&name, &found, "bool")]);
}

#[test]
fn case_120_a_nul_in_a_default() {
    let faults = assert_faults(&p("{type: string, default: \"a\\0\"}"), &[nd(r#""a\0""#)]);
    assert_eq!(
        faults,
        vec![ValidationError::NulInDefault {
            param: param("p"),
            default: "a\0".to_string(),
        }]
    );
}

#[test]
fn case_121_a_nul_in_a_default_of_the_wrong_type() {
    assert_faults(
        &p("{type: number, default: \"\\0\"}"),
        &[nd(r#""\0""#), wt(r#"the text "\0""#, "number")],
    );
}

#[test]
fn case_122_a_nul_in_choices() {
    let faults = assert_faults(
        &p("{type: choice, choices: [a, \"b\\0c\", \"b\\0c\", \"\\0\"], default: a}"),
        &[nch(r#""b\0c""#), dc(r#""b\0c""#), nch(r#""\0""#)],
    );
    assert_eq!(
        faults.first(),
        Some(&ValidationError::NulInChoice {
            param: param("p"),
            choice: "b\0c".to_string(),
        })
    );
}

#[test]
fn case_123_a_nul_as_the_one_choice_and_as_the_default() {
    assert_faults(
        &p("{type: choice, choices: [\"\\0\"], default: \"\\0\"}"),
        &[nch(r#""\0""#), nd(r#""\0""#)],
    );
}

#[test]
fn case_124_a_nul_in_the_choices_of_another_type() {
    assert_faults(
        &p("{type: string, choices: [\"\\0\"], default: a}"),
        &[cn("string")],
    );
}

#[test]
fn case_125_a_nul_as_a_default_that_is_no_choice() {
    assert_faults(
        &p("{type: choice, choices: [a], default: \"\\0\"}"),
        &[nd(r#""\0""#), nc(r#""\0""#)],
    );
}

#[test]
fn case_126_the_cut_hides_the_nul_and_the_message_still_names_it() {
    assert_faults(
        &p(&format!(
            "{{type: choice, choices: [\"{}\\0\"], default: a}}",
            "c".repeat(70)
        )),
        &[nch(&format!("\"{}\"...", "c".repeat(64))), nc(r#""a""#)],
    );
}
