//! The texts that the specification describes by a rule and does not print: each is put
//! together from the texts of `values`, never from what the code writes.

use crate::support::replaced;
use crate::values::{C3_LINE, X2, X2_MEMBER_LINE_WITH_COMMA, X3_MEMBER, X3_MEMBER_INDENTED};

/// The text of C3, 546 bytes: the text of X2 without the comma after `"vars": {}`, the line
/// feed and the line of the member (case 4).
pub fn c3_text() -> String {
    replaced(X2, X2_MEMBER_LINE_WITH_COMMA, "")
}

/// The line of C3 without its closing brace, a comma, this member and a closing brace: how
/// section 6 puts the lines of X3 and of X3A together.
#[track_caller]
pub fn c3_line_with(member: &str) -> String {
    let Some(open) = C3_LINE.strip_suffix('}') else {
        panic!("the line of C3 has no closing brace");
    };
    format!("{open},{member}}}")
}

/// The line of X3, 514 bytes (section 6).
pub fn x3_line() -> String {
    c3_line_with(X3_MEMBER)
}

/// The end of the text of X3: `  "vars": {},`, a line feed, two spaces, the member with one
/// space after its colon, a line feed, `}`, a line feed (case 7).
pub fn x3_text_end() -> String {
    format!("  \"vars\": {{}},\n  {X3_MEMBER_INDENTED}\n}}\n")
}

/// The text of X3, 615 bytes: the text of C3 with that end in the place of its own.
pub fn x3_text() -> String {
    replaced(&c3_text(), "  \"vars\": {}\n}\n", &x3_text_end())
}
