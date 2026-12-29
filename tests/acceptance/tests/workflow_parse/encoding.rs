//! Cases 11 to 28: the size and the encoding of a file (E1 to E5).

use pero_workflow::{MAX_WORKFLOW_BYTES, ParseError};

use crate::support::{
    HELLO, WF, assert_fault, assert_fault_text, assert_reads_as, assert_syntax, at, unknown,
    unsupported,
};

/// The text in UTF-16, without a byte order mark.
fn utf16(text: &str, high_byte_first: bool) -> Vec<u8> {
    text.encode_utf16()
        .flat_map(|unit| {
            if high_byte_first {
                unit.to_be_bytes()
            } else {
                unit.to_le_bytes()
            }
        })
        .collect()
}

/// The text in UTF-32, without a byte order mark.
fn utf32(text: &str, high_byte_first: bool) -> Vec<u8> {
    text.chars()
        .flat_map(|character| {
            let number = u32::from(character);
            if high_byte_first {
                number.to_be_bytes()
            } else {
                number.to_le_bytes()
            }
        })
        .collect()
}

/// The bytes after a byte order mark.
fn after(mark: &[u8], bytes: &[u8]) -> Vec<u8> {
    [mark, bytes].concat()
}

#[test]
fn case_11_a_file_of_one_byte_more_than_the_limit_is_too_large() {
    let file = vec![b'#'; 262_145];
    assert_fault_text(
        &file,
        &ParseError::TooLarge { bytes: 262_145 },
        "the workflow file has 262145 bytes, and a workflow file has at most 262144",
    );
}

#[test]
fn case_12_the_size_is_judged_before_the_encoding() {
    let file = vec![0xFFu8; 262_145];
    assert_fault(&file, &ParseError::TooLarge { bytes: 262_145 });
}

#[test]
fn case_13_a_file_of_exactly_the_limit_reads() {
    let mut file = HELLO.to_string();
    file.push_str(&"\n".repeat(MAX_WORKFLOW_BYTES - HELLO.len()));
    assert_eq!(file.len(), 262_144);
    assert_reads_as(&file, HELLO);
}

#[test]
fn case_14_a_file_of_exactly_the_limit_that_is_not_utf8_is_not_too_large() {
    let file = vec![0xFFu8; 262_144];
    assert_fault(&file, &ParseError::NotUtf8 { offset: 0 });
}

#[test]
fn case_15_a_byte_that_is_not_utf8_fails_with_its_offset() {
    assert_fault_text(
        b"format: 1\nname: w\ndescription: caf\xe9\nsteps: []\n",
        &ParseError::NotUtf8 { offset: 34 },
        "the workflow file is not UTF-8 text: the first byte that is not valid is at offset 34",
    );
}

#[test]
fn case_16_a_character_cut_off_at_the_end_fails_with_the_offset_of_its_first_byte() {
    assert_fault(
        b"format: 1\nname: w\ndescription: \xd0",
        &ParseError::NotUtf8 { offset: 31 },
    );
}

#[test]
fn case_17_the_encoding_is_judged_before_the_syntax() {
    assert_fault(b"format: [\xff", &ParseError::NotUtf8 { offset: 9 });
}

#[test]
fn case_18_utf16_and_utf32_after_a_byte_order_mark_are_not_utf8_at_offset_0() {
    let files = [
        after(&[0xFF, 0xFE], &utf16(HELLO, false)),
        after(&[0xFE, 0xFF], &utf16(HELLO, true)),
        after(&[0xFF, 0xFE, 0x00, 0x00], &utf32(HELLO, false)),
    ];
    for file in files {
        assert_fault(&file, &ParseError::NotUtf8 { offset: 0 });
    }
}

#[test]
fn case_19_utf32_with_the_high_byte_first_after_its_mark_is_not_utf8_at_offset_2() {
    let file = after(&[0x00, 0x00, 0xFE, 0xFF], &utf32(HELLO, true));
    assert_fault(&file, &ParseError::NotUtf8 { offset: 2 });
}

#[test]
fn case_20_utf16_and_utf32_without_a_mark_low_byte_first_fail_at_the_first_zero_byte() {
    assert_syntax(utf16(HELLO, false), at(1, 2));
    assert_syntax(utf32(HELLO, false), at(1, 2));
}

#[test]
fn case_21_utf16_and_utf32_without_a_mark_high_byte_first_fail_at_the_first_zero_byte() {
    assert_syntax(utf16(HELLO, true), at(1, 1));
    assert_syntax(utf32(HELLO, true), at(1, 1));
}

#[test]
fn case_22_the_byte_order_mark_of_utf8_at_the_start_is_skipped() {
    assert_reads_as(format!("\u{feff}{HELLO}"), HELLO);
}

#[test]
fn case_23_a_column_on_the_first_line_does_not_count_the_byte_order_mark() {
    assert_fault(
        "\u{feff}format: 2\nname: w\nsteps: []\n",
        &unsupported(at(1, 9), 2),
    );
}

#[test]
fn case_24_a_key_after_the_byte_order_mark_stands_in_column_1() {
    assert_fault(
        "\u{feff}color: 1\nformat: 1\nname: w\nsteps: []\n",
        &unknown(at(1, 1), "color", &WF),
    );
}

#[test]
fn case_25_a_byte_order_mark_inside_the_file_is_a_fault_of_the_syntax() {
    assert_syntax("format: 1\n\u{feff}name: w\nsteps: []\n", at(2, 1));
}

#[test]
fn case_26_a_line_ends_at_cr_lf_and_at_a_cr_alone() {
    assert_reads_as(HELLO.replace('\n', "\r\n"), HELLO);
    assert_reads_as(HELLO.replace('\n', "\r"), HELLO);
}

#[test]
fn case_27_lines_are_counted_at_cr_lf_and_at_a_cr_alone() {
    let expected = unknown(at(3, 1), "color", &WF);
    assert_fault(
        "format: 1\r\nname: w\r\ncolor: blue\r\nsteps: []\r\n",
        &expected,
    );
    assert_fault("format: 1\rname: w\rcolor: blue\rsteps: []\r", &expected);
}

#[test]
fn case_28_a_file_need_not_end_with_a_line_break() {
    assert_reads_as(
        "format: 1\nname: w\nsteps: []",
        "format: 1\nname: w\nsteps: []\n",
    );
}
