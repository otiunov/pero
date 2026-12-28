//! Cases 173 to 185: the texts, the places and the bounds of a message (M1 to M5).

use pero_contracts::WorkflowName;
use pero_workflow::Place;

use crate::support::{
    ST, WF, assert_fault, assert_fault_text, assert_invalid, at, built_by_hand, check_fault,
    contract_message, fails, tag, unknown, w,
};

/// `{WF}` joined with `, `, written out.
const WF_JOINED: &str = "format, name, description, vars, params, schedule, concurrency, defaults, steps, on_success, on_failure, always, notify";

/// The file of cases 180 and 181: a key of the root that is not a field, written as given.
fn key_file(key: &str) -> String {
    w(&format!("{key}: 1\n"), "")
}

#[test]
fn case_173_the_text_of_every_variant() {
    let texts = [
        "the workflow file has 300000 bytes, and a workflow file has at most 262144",
        "the workflow file is not UTF-8 text: the first byte that is not valid is at offset 7",
        "the workflow file is empty: it has no fields",
        "line 4, column 5: invalid YAML: x y",
        "line 4, column 5: a second YAML document starts here, and a workflow file holds one",
        "line 4, column 5: a value that starts with & must be in quotes: a workflow file has no anchors",
        "line 4, column 5: a value that starts with * must be in quotes: a workflow file has no aliases",
        "line 4, column 5: the tag \"!a\" is not allowed: a workflow file has no tags, and a value that starts with ! must be in quotes",
        "line 4, column 5: the merge key << is not allowed: a workflow file has no merge keys",
        "line 4, column 5: format version 0 is not valid: versions start at 1",
        "line 4, column 5: format version 3 is newer than this version of Pero reads (up to 1)",
        "line 4, column 5: unknown field \"f\": the fields here are a, b",
        "line 4, column 5: the field when belongs to branching, which this version of Pero does not have",
        "line 4, column 5: the field run is missing",
        "line 4, column 5: the key \"k\" is written twice",
        "line 4, column 5: x y",
    ];
    let errors = built_by_hand();
    assert_eq!(errors.len(), texts.len());
    for (error, text) in errors.iter().zip(texts) {
        assert_eq!(error.to_string(), text, "{error:?}");
        check_fault(error);
    }
}

#[test]
fn case_174_the_place_of_every_variant() {
    for (index, error) in built_by_hand().iter().enumerate() {
        let expected = if index < 3 { None } else { Some(at(4, 5)) };
        assert_eq!(error.place(), expected, "{error:?}");
    }
}

#[test]
fn case_175_a_place_is_written_as_a_line_and_a_column_and_is_ordered_so() {
    let place = Place { line: 4, column: 5 };
    assert_eq!(place.to_string(), "line 4, column 5");
    assert!(at(1, 9) < at(2, 1));
    assert!(at(2, 1) < at(2, 3));
    let mut places = [at(2, 3), at(1, 9), at(2, 1)];
    places.sort();
    assert_eq!(places, [at(1, 9), at(2, 1), at(2, 3)]);
}

#[test]
fn case_176_a_column_counts_characters_not_bytes() {
    assert_fault(
        "format: 1\nname: w\nsteps:\n  - {id: a, run: \"echo привет\", color: 1}\n",
        &unknown(at(4, 33), "color", &ST),
    );
    assert_fault(
        "format: 1\nname: w\nsteps:\n  - {id: a, run: \"\u{1f600}\", color: 1}\n",
        &unknown(at(4, 23), "color", &ST),
    );
}

#[test]
fn case_177_a_tab_is_one_column() {
    assert_invalid(
        "format: 1\nname:\tMy W\nsteps: []\n",
        at(2, 7),
        &contract_message::<WorkflowName>("My W"),
    );
}

#[test]
fn case_178_a_key_outside_ascii_is_shown_as_it_is() {
    let error = fails("format: 1\nname: w\ndescription: \"привет\"\nsteps: []\nколір: 1\n");
    assert_eq!(error, unknown(at(5, 1), "колір", &WF));
    assert!(
        error.to_string().contains("unknown field \"колір\""),
        "{error}"
    );
}

#[test]
fn case_179_a_line_far_down_the_file_is_counted() {
    let file = format!(
        "format: 1\nname: w\n{}color: 1\nsteps: []\n",
        "#\n".repeat(120_000)
    );
    assert_fault(file, &unknown(at(120_003, 1), "color", &WF));
}

#[test]
fn case_180_a_long_key_is_cut_to_64_characters_in_the_text_and_kept_whole_in_the_field() {
    let shown = "k".repeat(64);

    let whole = "k".repeat(64);
    assert_fault_text(
        key_file(&whole),
        &unknown(at(3, 1), &whole, &WF),
        &format!("line 3, column 1: unknown field \"{shown}\": the fields here are {WF_JOINED}"),
    );

    for length in [65, 900] {
        let key = "k".repeat(length);
        assert_fault_text(
            key_file(&key),
            &unknown(at(3, 1), &key, &WF),
            &format!(
                "line 3, column 1: unknown field \"{shown}\"...: the fields here are {WF_JOINED}"
            ),
        );
    }
}

#[test]
fn case_181_the_cut_never_splits_an_escape() {
    let keys = [
        ("ж".repeat(400), "ж".repeat(64)),
        ("\u{2028}".repeat(400), "\\u{2028}".repeat(8)),
        ("\u{10ffff}".repeat(400), "\\u{10ffff}".repeat(6)),
        ("\\".repeat(400), "\\\\".repeat(32)),
    ];
    for (key, shown) in keys {
        assert_fault_text(
            key_file(&format!("'{key}'")),
            &unknown(at(3, 1), &key, &WF),
            &format!(
                "line 3, column 1: unknown field \"{shown}\"...: the fields here are {WF_JOINED}"
            ),
        );
    }
}

#[test]
fn case_182_a_line_break_and_a_quote_in_a_key_are_written_as_escapes() {
    assert_fault_text(
        w("\"my field\\n\": 1\n", ""),
        &unknown(at(3, 1), "my field\n", &WF),
        &format!(
            "line 3, column 1: unknown field \"my field\\n\": the fields here are {WF_JOINED}"
        ),
    );
    assert_fault_text(
        w("'say \"hi\"': 1\n", ""),
        &unknown(at(3, 1), "say \"hi\"", &WF),
        &format!(
            "line 3, column 1: unknown field \"say \\\"hi\\\"\": the fields here are {WF_JOINED}"
        ),
    );
}

#[test]
fn case_183_a_message_of_the_contracts_is_cut_to_300_characters() {
    let name = "A".repeat(3_000);
    let message = format!("the workflow name \"{}...", "A".repeat(281));
    assert_eq!(message.chars().count(), 303);
    assert_eq!(contract_message::<WorkflowName>(&name), message);

    let file = format!("format: 1\nname: {name}\nsteps: []\n");
    assert_invalid(&file, at(2, 7), &message);
    assert_eq!(fails(&file).to_string().chars().count(), 321);
}

#[test]
fn case_184_a_control_character_in_a_message_is_written_as_an_escape_before_the_cut() {
    let file = format!("format: 1\nname: \"{}\"\nsteps: []\n", "\\x1b".repeat(400));
    let message = contract_message::<WorkflowName>(&"\u{1b}".repeat(400));
    assert_eq!(message.chars().count(), 303);
    assert!(message.ends_with("..."), "{message}");
    assert_invalid(file, at(2, 7), &message);
}

#[test]
fn case_185_a_long_value_and_a_long_tag_are_cut_in_the_text() {
    assert_invalid(
        w(
            &format!("concurrency:\n  on_overlap: {}\n", "w".repeat(3_000)),
            "",
        ),
        at(4, 15),
        &format!("\"{}\"... is not one of skip, queue", "w".repeat(64)),
    );

    let written = format!("!{}", "t".repeat(500));
    assert_fault_text(
        w("", &format!("    workdir: {written} x\n")),
        &tag(at(6, 14), &written),
        &format!(
            "line 6, column 14: the tag \"!{}\"... is not allowed: a workflow file has no tags, and a value that starts with ! must be in quotes",
            "t".repeat(63)
        ),
    );
}
