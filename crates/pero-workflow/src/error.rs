//! The fault of reading a workflow file, the place of a fault and the bounds of a message.

use std::fmt;

use pero_contracts::FormatVersionError;
use pero_contracts::workflow::WORKFLOW_FORMAT;

use crate::MAX_WORKFLOW_BYTES;

/// The most characters of a value that a message repeats between its quotes.
const QUOTED_CHARS: usize = 64;

/// The most characters of a text that a message takes from the parser, from the library or
/// from a contract error.
const CLIPPED_CHARS: usize = 300;

/// What follows a text that was cut.
const CUT: &str = "...";

/// A place in a workflow file. Both numbers start at 1; a column counts characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Place {
    /// The line, from 1.
    pub line: u32,
    /// The column, from 1, in characters.
    pub column: u32,
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}, column {}", self.line, self.column)
    }
}

/// Why the bytes are not a workflow.
///
/// The `Display` text is the whole finding, one sentence of at most 400 characters without a
/// control character. No variant has a source: what the cause held, the place, the field and
/// the value, is in the fields. The fields hold the values as the file has them, uncut; only
/// the `Display` text and the two `message` fields are bounded.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ParseError {
    /// The file has more than [`MAX_WORKFLOW_BYTES`] bytes.
    #[error(
        "the workflow file has {bytes} bytes, and a workflow file has at most {MAX_WORKFLOW_BYTES}"
    )]
    TooLarge {
        /// The length of the file.
        bytes: usize,
    },
    /// The file is not UTF-8. `offset` is the index of the first byte that is not valid.
    #[error(
        "the workflow file is not UTF-8 text: the first byte that is not valid is at offset {offset}"
    )]
    NotUtf8 {
        /// The index, from 0, of the first byte that is not part of valid UTF-8.
        offset: usize,
    },
    /// The file has no content: no document, or a document without a node.
    #[error("the workflow file is empty: it has no fields")]
    Empty,
    /// The file is not YAML. `message` is the description of the parser.
    #[error("{place}: invalid YAML: {message}")]
    Syntax {
        /// Where the parser stopped.
        place: Place,
        /// The description of the parser, one bounded line.
        message: String,
    },
    /// A second document starts at `place`.
    #[error("{place}: a second YAML document starts here, and a workflow file holds one")]
    SeveralDocuments {
        /// Where the second document starts.
        place: Place,
    },
    /// An anchor (`&name`) stands at `place`.
    #[error(
        "{place}: a value that starts with & must be in quotes: a workflow file has no anchors"
    )]
    Anchor {
        /// The `&`.
        place: Place,
    },
    /// An alias (`*name`), or a `*` where a value starts, stands at `place`.
    #[error(
        "{place}: a value that starts with * must be in quotes: a workflow file has no aliases"
    )]
    Alias {
        /// The `*`.
        place: Place,
    },
    /// A tag stands at `place`. `tag` is the tag as written, such as `!!str`.
    #[error(
        "{place}: the tag {} is not allowed: a workflow file has no tags, and a value that starts with ! must be in quotes",
        quoted(.tag)
    )]
    Tag {
        /// The `!` that starts the tag.
        place: Place,
        /// The tag as written.
        tag: String,
    },
    /// A merge key (`<<`) stands at `place`.
    #[error("{place}: the merge key << is not allowed: a workflow file has no merge keys")]
    MergeKey {
        /// The key.
        place: Place,
    },
    /// `format` is a whole number that this build does not read: `0`, or more than 1.
    #[error("{place}: {}", format_fault(*.found))]
    UnsupportedFormat {
        /// The value of `format`.
        place: Place,
        /// The number that was found.
        found: u32,
    },
    /// A field that the mapping does not have. `allowed` holds the fields it has.
    #[error(
        "{place}: unknown field {}: the fields here are {}",
        quoted(.field),
        .allowed.join(", ")
    )]
    UnknownField {
        /// The key.
        place: Place,
        /// The key as written.
        field: String,
        /// The fields of the mapping, in the order of their definition.
        allowed: Vec<&'static str>,
    },
    /// A field of a later wave, at its place. `feature` is what it belongs to.
    #[error(
        "{place}: the field {field} belongs to {feature}, which this version of Pero does not have"
    )]
    LaterField {
        /// The key.
        place: Place,
        /// The name of the field.
        field: &'static str,
        /// The feature the field belongs to.
        feature: &'static str,
    },
    /// A required field is missing in the mapping that starts at `place`.
    #[error("{place}: the field {field} is missing")]
    MissingField {
        /// The start of the mapping.
        place: Place,
        /// The name of the field.
        field: &'static str,
    },
    /// A key is written a second time, at `place`, in one mapping.
    #[error("{place}: the key {} is written twice", quoted(.key))]
    DuplicateKey {
        /// The second key.
        place: Place,
        /// The key.
        key: String,
    },
    /// A value is of the wrong shape or kind, or breaks the rule of its type.
    #[error("{place}: {message}")]
    InvalidValue {
        /// The value, or the key of its field where the library names that.
        place: Place,
        /// What is wrong with the value, one bounded line.
        message: String,
    },
}

impl ParseError {
    /// The place of the fault: `None` for `TooLarge`, `NotUtf8` and `Empty`.
    pub fn place(&self) -> Option<Place> {
        match self {
            ParseError::TooLarge { .. } | ParseError::NotUtf8 { .. } | ParseError::Empty => None,
            ParseError::Syntax { place, .. }
            | ParseError::SeveralDocuments { place }
            | ParseError::Anchor { place }
            | ParseError::Alias { place }
            | ParseError::Tag { place, .. }
            | ParseError::MergeKey { place }
            | ParseError::UnsupportedFormat { place, .. }
            | ParseError::UnknownField { place, .. }
            | ParseError::LaterField { place, .. }
            | ParseError::MissingField { place, .. }
            | ParseError::DuplicateKey { place, .. }
            | ParseError::InvalidValue { place, .. } => Some(*place),
        }
    }
}

/// The contract error whose text an unsupported format version has.
fn format_fault(found: u32) -> FormatVersionError {
    if found == 0 {
        FormatVersionError::Zero
    } else {
        FormatVersionError::Unsupported {
            found,
            newest: WORKFLOW_FORMAT.get(),
        }
    }
}

/// A value in quotes, cut short: the debug form of the longest start of `value` whose form has
/// at most 64 characters between its quotes, followed by `...` when that start is not the
/// whole value. An escape is never cut in two.
pub(crate) fn quoted(value: &str) -> String {
    let mut text = String::with_capacity(QUOTED_CHARS + 2 + CUT.len());
    text.push('"');
    let mut used = 0;
    let mut whole = true;
    let mut buffer = [0u8; 4];
    for character in value.chars() {
        // The debug form of a text of one character is the form that the character has inside
        // the debug form of any text, between two quotes.
        let form = format!("{:?}", character.encode_utf8(&mut buffer));
        let inner = form
            .strip_prefix('"')
            .and_then(|rest| rest.strip_suffix('"'))
            .unwrap_or(&form);
        let length = inner.chars().count();
        if used + length > QUOTED_CHARS {
            whole = false;
            break;
        }
        used += length;
        text.push_str(inner);
    }
    text.push('"');
    if !whole {
        text.push_str(CUT);
    }
    text
}

/// A text of the parser, of the library or of a contract error as a message holds it: without
/// the full stops at its end, with every control character and U+2028 and U+2029 written as
/// `char::escape_default` writes it, cut to its first 300 characters, with `...` after them
/// when it was longer.
pub(crate) fn clipped(text: &str) -> String {
    let mut escaped = text.trim_end_matches('.').chars().flat_map(|character| {
        let escape = character.is_control() || matches!(character, '\u{2028}' | '\u{2029}');
        let (as_escape, as_itself) = if escape {
            (Some(character.escape_default()), None)
        } else {
            (None, Some(character))
        };
        as_escape.into_iter().flatten().chain(as_itself)
    });
    let mut clipped: String = escaped.by_ref().take(CLIPPED_CHARS).collect();
    if escaped.next().is_some() {
        clipped.push_str(CUT);
    }
    clipped
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Case 202 (M3).
    #[test]
    fn a_value_in_quotes_is_cut_at_64_characters_and_never_inside_an_escape() {
        let letters = |count: usize| "k".repeat(count);
        assert_eq!(quoted(&letters(63)), format!("\"{}\"", letters(63)));
        assert_eq!(quoted(&letters(64)), format!("\"{}\"", letters(64)));
        assert_eq!(quoted(&letters(65)), format!("\"{}\"...", letters(64)));
        assert_eq!(quoted(&letters(900)), format!("\"{}\"...", letters(64)));

        // 31 letters leave room for 33 characters: 16 escaped quotes and not half of a 17th.
        let value = format!("{}{}", letters(31), "\"".repeat(17));
        assert_eq!(
            quoted(&value),
            format!("\"{}{}\"...", letters(31), "\\\"".repeat(16))
        );

        assert_eq!(quoted(""), "\"\"");
        assert_eq!(quoted("my field\n"), "\"my field\\n\"");
        assert_eq!(quoted("say 'hi'"), "\"say 'hi'\"");
        assert_eq!(
            quoted(&"\u{2028}".repeat(400)),
            format!("\"{}\"...", "\\u{2028}".repeat(8))
        );
    }

    /// Case 203 (M3, M5).
    #[test]
    fn a_text_that_is_taken_over_is_cut_at_300_characters_and_has_no_control_character() {
        let letters = |count: usize| "a".repeat(count);
        assert_eq!(clipped(&letters(299)), letters(299));
        assert_eq!(clipped(&letters(300)), letters(300));
        assert_eq!(clipped(&letters(301)), format!("{}...", letters(300)));

        assert_eq!(
            clipped("a\nb\tc\u{1b}d\u{2028}e\u{2029}f"),
            "a\\nb\\tc\\u{1b}d\\u{2028}e\\u{2029}f"
        );
        assert_eq!(clipped("the end.."), "the end");
        assert_eq!(clipped("a.b."), "a.b");
        assert_eq!(clipped("..."), "");
        assert_eq!(clipped("привет \u{1f600}"), "привет \u{1f600}");

        // The cut counts the characters of the escaped text.
        let escapes = "\u{1b}".repeat(400);
        let cut = clipped(&escapes);
        assert_eq!(cut.chars().count(), 303);
        assert!(cut.starts_with("\\u{1b}\\u{1b}") && cut.ends_with("..."));
    }

    #[test]
    fn a_place_is_written_as_a_line_and_a_column() {
        let place = Place { line: 4, column: 5 };
        assert_eq!(place.to_string(), "line 4, column 5");
        assert!(Place { line: 1, column: 9 } < Place { line: 2, column: 1 });
    }

    #[test]
    fn the_text_of_an_unsupported_format_is_the_text_of_the_contract_error() {
        let place = Place { line: 1, column: 9 };
        assert_eq!(
            ParseError::UnsupportedFormat { place, found: 0 }.to_string(),
            format!("{place}: {}", FormatVersionError::Zero)
        );
        assert_eq!(
            ParseError::UnsupportedFormat { place, found: 7 }.to_string(),
            format!(
                "{place}: {}",
                FormatVersionError::Unsupported {
                    found: 7,
                    newest: 1
                }
            )
        );
    }

    #[test]
    fn the_fault_is_small_enough_to_be_returned_by_value() {
        assert!(std::mem::size_of::<ParseError>() <= 64);
    }
}
