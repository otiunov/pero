//! Cases 3 to 9: writing a run context (specification, W1 to W4).
//!
//! Where a case names a number of bytes, it also compares the bytes.

use pero_contracts::FormatVersion;
use pero_contracts::state::{StateFile, WriteError};

use crate::built::{c3_line_with, c3_text, x3_line, x3_text, x3_text_end};
use crate::examples::{c3, c3_with, e1, x1, x2, x3};
use crate::support::{line, replaced, written};
use crate::values::{
    C3_LINE, E1, MEMBER, X1, X1_LINE, X2, X2_LINE, X2_MEMBER_WITH_COMMA, X3_MEMBER,
    X3_MEMBER_INDENTED,
};

#[test]
fn case_03_a_context_without_the_member_is_written_with_the_bytes_of_before() {
    assert_eq!(E1.len(), 753, "the text of E1 of 012");
    assert!(!E1.contains(MEMBER), "the text of E1 of 012");

    let text = written("E1", &e1());
    assert_eq!(text, E1);
    assert_eq!(text.len(), 753);
    assert!(!text.contains(MEMBER), "{text}");
    assert!(!text.contains("null"), "{text}");
}

#[test]
fn case_04_the_line_and_the_text_of_c3_are_those_of_before() {
    assert_eq!(C3_LINE.len(), 449, "the line of C3 of 012");
    let expected_text = c3_text();
    assert_eq!(expected_text.len(), 546, "the text of C3");

    let c3 = c3();
    let c3_line = line("C3", &c3);
    assert_eq!(c3_line, C3_LINE);
    assert_eq!(c3_line.len(), 449);
    assert!(!c3_line.contains(MEMBER), "{c3_line}");

    let text = written("C3", &c3);
    assert_eq!(text, expected_text);
    assert_eq!(text.len(), 546);
    assert!(!text.contains(MEMBER), "{text}");
    assert!(!text.contains("null"), "{text}");
}

#[test]
fn case_05_the_member_of_x1_is_written_last_after_vars() {
    assert_eq!(X1.len(), 802, "the text of X1 of the specification");
    assert_eq!(X1_LINE.len(), 652, "the line of X1 of the specification");
    // The text of X1 is the text of E1 with one comma after the closing brace of `vars` and
    // one more line.
    assert_eq!(
        replaced(
            E1,
            "api\"\n  }\n}",
            "api\"\n  },\n  \"source_root\": \"/srv/pero/spaces/team/portal\"\n}",
        ),
        X1
    );

    let x1 = x1();
    let text = written("X1", &x1);
    assert_eq!(text, X1);
    assert_eq!(text.len(), 802);

    let x1_line = line("X1", &x1);
    assert_eq!(x1_line, X1_LINE);
    assert_eq!(x1_line.len(), 652);
}

#[test]
fn case_06_the_member_of_x2_is_written_last_after_vars() {
    assert_eq!(X2_LINE.len(), 488, "the line of X2 of the specification");
    assert_eq!(X2.len(), 589, "the text of X2 of the specification");
    // The line of X2 is the line of C3 with the member before its closing brace.
    assert_eq!(
        c3_line_with(r#""source_root":"/home/alice/src/portal""#),
        X2_LINE
    );
    assert_eq!(replaced(X2_LINE, X2_MEMBER_WITH_COMMA, ""), C3_LINE);

    let x2 = x2();
    let x2_line = line("X2", &x2);
    assert_eq!(x2_line, X2_LINE);
    assert_eq!(x2_line.len(), 488);

    let text = written("X2", &x2);
    assert_eq!(text, X2);
    assert_eq!(text.len(), 589);
}

#[test]
fn case_07_a_text_with_control_characters_is_written_as_json_writes_a_string() {
    assert_eq!(X3_MEMBER.len(), 64, "the member of X3 of the specification");
    assert_eq!(X3_MEMBER_INDENTED.len(), 65);
    let expected_line = x3_line();
    assert_eq!(expected_line.len(), 514, "the line of X3");
    let expected_text = x3_text();
    assert_eq!(expected_text.len(), 615, "the text of X3");

    let x3 = x3();
    let x3_line = line("X3", &x3);
    assert_eq!(x3_line, expected_line);
    assert_eq!(x3_line.len(), 514);
    // The format character is written as it is, not as an escape.
    assert!(x3_line.contains('\u{202e}'));
    assert!(!x3_line.contains("\\u202e"));
    assert!(!x3_line.contains("\\u202E"));
    // The five escapes of section 6, and no raw control character.
    for escape in ["\\t", "\\n", "\\u001b", "\\\"", "\\\\"] {
        assert!(x3_line.contains(escape), "the line has no {escape}");
    }
    assert!(!x3_line.chars().any(|c| c < '\u{20}'));

    let text = written("X3", &x3);
    assert_eq!(text, expected_text);
    assert_eq!(text.len(), 615);
    assert!(text.ends_with(&x3_text_end()));
    assert!(text.contains('\u{202e}'));
    assert!(!text.contains("\\u202e"));
}

#[test]
fn case_08_the_character_zero_is_written_as_its_escape() {
    let value = c3_with("\u{0}");
    let written_line = line("C3 with U+0000", &value);

    // `\u0000` is six characters.
    let end = r#""vars":{},"source_root":"\u0000"}"#;
    assert_eq!(end.len(), 33);
    assert!(written_line.ends_with(end), "{written_line:?}");
    assert_eq!(written_line, c3_line_with(r#""source_root":"\u0000""#));
    assert!(!written_line.contains('\u{0}'));
}

#[test]
fn case_09_to_json_refuses_another_format_also_with_the_member() {
    let mut value = x1();
    value.format = FormatVersion::new(2).expect("2 is a format version");
    assert!(value.source_root.is_some());

    match value.to_json() {
        Err(WriteError::WrongFormat {
            kind,
            found: 2,
            expected: 1,
        }) => assert_eq!(kind, "run context"),
        other => panic!("expected WrongFormat with 2 and 1 for the run context, got {other:?}"),
    }
}
