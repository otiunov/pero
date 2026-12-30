//! The texts of a message: the bound `B`, the quoted form `Q`, the rest of a path, the join
//! of a folder and a path, and the chain of an error.

use std::error::Error;

use crate::MESSAGE_CHARS;

/// What stands after a text that was cut.
const CUT: &str = "...";

/// The most characters between the quotes of a quoted value.
const QUOTED_CHARS: usize = 64;

/// What takes the place of a character that a message does not hold.
const REPLACEMENT: char = '\u{FFFD}';

/// True for a character that no message holds: a control character, the separators U+2028
/// and U+2029, and the format characters that reorder text.
fn is_replaced(character: char) -> bool {
    character.is_control()
        || matches!(
            character,
            '\u{2028}' | '\u{2029}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
        )
}

/// `B` of the specification: a text as a message holds it. The characters that no message
/// holds are replaced by U+FFFD, and the text is cut to its first `MESSAGE_CHARS` characters,
/// with `...` after them when it was longer.
pub(crate) fn bounded(text: &str) -> String {
    let mut out = String::with_capacity(text.len().min(MESSAGE_CHARS * 4 + CUT.len()));
    let mut characters = text.chars();
    for character in characters.by_ref().take(MESSAGE_CHARS) {
        out.push(if is_replaced(character) {
            REPLACEMENT
        } else {
            character
        });
    }
    if characters.next().is_some() {
        out.push_str(CUT);
    }
    out
}

/// `Q` of the specification: the debug form of the longest start of `value` whose form has at
/// most 64 characters between its quotes, followed by `...` when that start is not the whole
/// value. An escape is never cut in two.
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

/// The parts of a path between its `/` characters, without the empty parts and without the
/// parts that are `.`, joined by `/`.
pub(crate) fn rest(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for part in text.split('/') {
        if part.is_empty() || part == "." {
            continue;
        }
        if !out.is_empty() {
            out.push('/');
        }
        out.push_str(part);
    }
    out
}

/// `J` of the specification: the folder when the text is empty; otherwise the folder, a `/`
/// unless the folder ends with one, and the text.
pub(crate) fn join(folder: &str, text: &str) -> String {
    if text.is_empty() {
        return folder.to_owned();
    }
    let mut out = String::with_capacity(folder.len() + 1 + text.len());
    out.push_str(folder);
    if !folder.ends_with('/') {
        out.push('/');
    }
    out.push_str(text);
    out
}

/// True when one of the parts of a path between its `/` characters is `..`.
pub(crate) fn has_parent_component(text: &str) -> bool {
    text.split('/').any(|part| part == "..")
}

/// The chain of an error: its text, followed by the text of every cause in turn, joined by a
/// colon and a blank.
pub(crate) fn chain(error: &dyn Error) -> String {
    let mut out = error.to_string();
    let mut cause = error.source();
    while let Some(error) = cause {
        out.push_str(": ");
        out.push_str(&error.to_string());
        cause = error.source();
    }
    out
}

#[cfg(test)]
mod tests {
    use std::fmt;

    use super::*;

    /// Case 107.
    #[test]
    fn bounded_cuts_after_300_characters_and_replaces_what_no_message_holds() {
        let exact = "a".repeat(300);
        assert_eq!(bounded(&exact), exact);

        let longer = "a".repeat(301);
        assert_eq!(bounded(&longer), format!("{exact}..."));

        let wide = "\u{20AC}".repeat(301);
        assert_eq!("\u{20AC}".len(), 3);
        assert_eq!(bounded(&wide), format!("{}...", "\u{20AC}".repeat(300)));

        let replaced = "a\nb\u{7F}c\u{85}d\u{2028}e\u{2029}f\u{202A}g\u{202E}h\u{2066}i\u{2069}j";
        assert_eq!(
            bounded(replaced),
            "a\u{FFFD}b\u{FFFD}c\u{FFFD}d\u{FFFD}e\u{FFFD}f\u{FFFD}g\u{FFFD}h\u{FFFD}i\u{FFFD}j"
        );

        let kept = "a\u{200B}b\u{2027}c\u{202F}d\u{2065}e\u{206A}f";
        assert_eq!(bounded(kept), kept);
    }

    #[test]
    fn bounded_has_at_most_303_characters() {
        let text = "\n".repeat(5_000);
        let out = bounded(&text);
        assert_eq!(out.chars().count(), 303);
        assert!(out.ends_with("\u{FFFD}..."));
        assert_eq!(bounded(""), "");
    }

    /// Case 108.
    #[test]
    fn quoted_is_the_debug_form_cut_after_64_characters() {
        assert_eq!(quoted("a\"b\\c"), "\"a\\\"b\\\\c\"");

        let exact = "x".repeat(64);
        assert_eq!(quoted(&exact), format!("\"{exact}\""));

        let longer = "x".repeat(65);
        assert_eq!(quoted(&longer), format!("\"{exact}\"..."));

        // One escape is `\u{2028}`, eight characters: eight of them fill the 64.
        let separators = "\u{2028}".repeat(400);
        assert_eq!(
            quoted(&separators),
            format!("\"{}\"...", "\\u{2028}".repeat(8))
        );
        assert_eq!(quoted(""), "\"\"");
    }

    /// Case 109.
    #[test]
    fn rest_and_join() {
        assert_eq!(rest("./a//b/."), "a/b");
        assert_eq!(rest("."), "");
        assert_eq!(rest("./"), "");
        assert_eq!(rest(""), "");
        assert_eq!(rest("a/../b"), "a/../b");

        assert_eq!(join("/x", ""), "/x");
        assert_eq!(join("/x", "y"), "/x/y");
        assert_eq!(join("/x/", "y"), "/x/y");
        assert_eq!(join("/", "y"), "/y");
    }

    #[test]
    fn a_parent_component_is_a_whole_part() {
        assert!(has_parent_component(".."));
        assert!(has_parent_component("a/../b"));
        assert!(has_parent_component("a/.."));
        assert!(!has_parent_component("a..b/..c/d.."));
        assert!(!has_parent_component("..."));
        assert!(!has_parent_component(""));
    }

    #[derive(Debug)]
    struct Link {
        text: &'static str,
        cause: Option<Box<Link>>,
    }

    impl fmt::Display for Link {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str(self.text)
        }
    }

    impl Error for Link {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            self.cause.as_deref().map(|cause| cause as _)
        }
    }

    /// Case 110.
    #[test]
    fn the_chain_joins_an_error_and_its_causes_in_their_order() {
        let error = Link {
            text: "first",
            cause: Some(Box::new(Link {
                text: "second",
                cause: Some(Box::new(Link {
                    text: "third",
                    cause: None,
                })),
            })),
        };
        assert_eq!(chain(&error), "first: second: third");

        let alone = Link {
            text: "alone",
            cause: None,
        };
        assert_eq!(chain(&alone), "alone");
    }
}
