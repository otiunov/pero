//! Cases 88 to 103: the format version (F1 to F5).

use crate::support::{
    HEAD, assert_fault, assert_fault_text, assert_invalid, assert_reads_as, at, duplicate, missing,
    unsupported,
};

/// The message of F3 for a value in quotes or a block scalar.
const WITHOUT_QUOTES: &str =
    "the format version must be a whole number such as 1, written without quotes";

/// The file of case 91: `format` with this value, as it is written.
fn format_file(value: &str) -> String {
    format!("format: {value}\nname: w\nsteps: []\n")
}

#[test]
fn case_88_a_root_without_format_fails_at_its_start() {
    assert_fault_text(
        "name: w\nsteps: []\n",
        &missing(at(1, 1), "format"),
        "line 1, column 1: the field format is missing",
    );
}

#[test]
fn case_89_only_a_key_format_of_the_root_counts() {
    let files = [
        "{name: w, steps: []}\n",
        "{}\n",
        "Format: 1\nname: w\nsteps: []\n",
        "name: w\nsteps: []\ndefaults:\n  format: 1\n",
        "name: format\nsteps: []\n",
    ];
    for file in files {
        assert_fault(file, &missing(at(1, 1), "format"));
    }
}

#[test]
fn case_90_the_place_of_a_missing_format_is_the_start_of_the_root_mapping() {
    assert_fault("---\nname: w\nsteps: []\n", &missing(at(2, 1), "format"));
    assert_fault("  name: w\n  steps: []\n", &missing(at(1, 3), "format"));
}

#[test]
fn case_91_a_plain_value_that_is_no_decimal_number_fails_with_its_text() {
    let values = [
        ("v1", "\"v1\""),
        ("1.0", "\"1.0\""),
        ("-1", "\"-1\""),
        ("+1", "\"+1\""),
        ("01", "\"01\""),
        ("00", "\"00\""),
        ("0x1", "\"0x1\""),
        ("0o1", "\"0o1\""),
        ("1_0", "\"1_0\""),
        ("true", "\"true\""),
        ("~", "\"~\""),
        ("null", "\"null\""),
        ("4294967296", "\"4294967296\""),
        ("1 2", "\"1 2\""),
    ];
    for (value, quoted) in values {
        assert_invalid(
            format_file(value),
            at(1, 9),
            &format!("the format version must be a whole number such as 1, and this is {quoted}"),
        );
    }
}

#[test]
fn case_92_a_value_in_quotes_fails_whatever_its_text() {
    for value in ["\"1\"", "'1'", "\"v1\"", "\"2\""] {
        assert_invalid(format_file(value), at(1, 9), WITHOUT_QUOTES);
    }
}

#[test]
fn case_93_a_block_scalar_fails_at_the_first_character_of_its_text() {
    assert_invalid(
        "format: |\n  1\nname: w\nsteps: []\n",
        at(2, 3),
        WITHOUT_QUOTES,
    );
}

#[test]
fn case_94_a_format_with_nothing_after_the_colon_fails_at_the_colon() {
    assert_invalid(
        "format:\nname: w\nsteps: []\n",
        at(1, 7),
        "the format version must be a whole number such as 1, and this field has no value",
    );
}

#[test]
fn case_95_a_list_and_a_mapping_fail() {
    assert_invalid(
        format_file("[1]"),
        at(1, 9),
        "the format version must be a whole number such as 1, and this is a list",
    );
    assert_invalid(
        format_file("{a: 1}"),
        at(1, 9),
        "the format version must be a whole number such as 1, and this is a mapping",
    );
}

#[test]
fn case_96_a_format_above_1_is_not_supported() {
    assert_fault_text(
        format_file("2"),
        &unsupported(at(1, 9), 2),
        "line 1, column 9: format version 2 is newer than this version of Pero reads (up to 1)",
    );
}

#[test]
fn case_97_the_format_0_is_not_supported() {
    assert_fault_text(
        format_file("0"),
        &unsupported(at(1, 9), 0),
        "line 1, column 9: format version 0 is not valid: versions start at 1",
    );
}

#[test]
fn case_98_the_largest_number_of_a_format_is_not_supported() {
    assert_fault(
        format_file("4294967295"),
        &unsupported(at(1, 9), 4_294_967_295),
    );
}

#[test]
fn case_99_format_1_passes_wherever_it_stands_with_blanks_and_with_a_comment() {
    assert_reads_as("name: w\nsteps: []\nformat: 1\n", HEAD);
    assert_reads_as("format:   1  \nname: w\nsteps: []\n", HEAD);
    assert_reads_as("format: 1 # one\nname: w\nsteps: []\n", HEAD);
}

#[test]
fn case_100_a_key_format_in_quotes_counts() {
    assert_fault(
        "'format': 2\nname: w\nsteps: []\n",
        &unsupported(at(1, 11), 2),
    );
}

#[test]
fn case_101_a_format_inside_another_mapping_does_not_count() {
    assert_fault(
        "name: w\ndefaults: {format: 1}\nsteps: []\nformat: 2\n",
        &unsupported(at(4, 9), 2),
    );
}

#[test]
fn case_102_a_second_format_after_format_1_is_a_duplicate_key_whatever_its_value() {
    let expected = duplicate(at(2, 1), "format");
    let text = "line 2, column 1: the key \"format\" is written twice";
    assert_fault_text(
        "format: 1\nformat: 2\nname: w\nsteps: []\n",
        &expected,
        text,
    );
    assert_fault_text(
        "format: 1\nformat: v1\nname: w\nsteps: []\n",
        &expected,
        text,
    );
}

#[test]
fn case_103_the_first_format_decides_when_it_is_not_1() {
    assert_fault(
        "format: 2\nformat: 1\nname: w\nsteps: []\n",
        &unsupported(at(1, 9), 2),
    );
    assert_invalid(
        "format: v1\nformat: 1\nname: w\nsteps: []\n",
        at(1, 9),
        "the format version must be a whole number such as 1, and this is \"v1\"",
    );
}
