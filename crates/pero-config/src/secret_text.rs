//! The text of a secrets file: its lines, the names and the values.
//!
//! Nothing here formats a line, a part of a line or a value, and no type that holds one has a
//! `Debug` form. A fault is reported with the number of its line and, once the line has a
//! name that is a secret name, with that name; with nothing else of the file.

use std::collections::BTreeMap;

use pero_contracts::workflow::SecretName;

use crate::error::SecretLineError;

/// The most bytes that the value of one secret may have: 32 768.
pub const MAX_SECRET_BYTES: usize = 32_768;

/// What one secrets file defines: every name with its value. It has no `Debug` form.
#[derive(Default)]
pub(crate) struct Definitions {
    /// Every name with the line that defines it, counted from 1, and its value.
    secrets: BTreeMap<SecretName, (usize, String)>,
}

impl Definitions {
    /// The names, in their byte order.
    pub(crate) fn names(&self) -> impl Iterator<Item = &SecretName> {
        self.secrets.keys()
    }

    /// Whether the file defines the name.
    pub(crate) fn defines(&self, name: &SecretName) -> bool {
        self.secrets.contains_key(name)
    }

    /// Takes the value of the name out, when the file defines it.
    pub(crate) fn take(&mut self, name: &SecretName) -> Option<String> {
        self.secrets.remove(name).map(|(_, value)| value)
    }
}

/// A line of a secrets file that is refused: its number, counted from 1, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LineFault {
    pub(crate) line: usize,
    pub(crate) why: SecretLineError,
}

/// The line of the first byte that is not valid UTF-8, counted from 1: one more than the
/// number of line feeds in the `valid` bytes in front of it.
pub(crate) fn line_of_invalid_byte(valid: &[u8]) -> usize {
    valid.iter().filter(|byte| **byte == b'\n').count() + 1
}

/// Reads the text of a secrets file. The first line that is refused fails the whole text.
///
/// One byte order mark at the very start is passed over. The text is cut at every line feed,
/// and one carriage return at the end of a line is not part of the line.
pub(crate) fn read(text: &str) -> Result<Definitions, LineFault> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut definitions = Definitions::default();
    for (index, line) in text.split('\n').enumerate() {
        let number = index + 1;
        let line = line.strip_suffix('\r').unwrap_or(line);
        let refuse = |why| LineFault { line: number, why };
        let Some((name, value_text)) = assignment(line).map_err(refuse)? else {
            continue;
        };
        if let Some((first_line, _)) = definitions.secrets.get(&name) {
            return Err(refuse(SecretLineError::Duplicate {
                name,
                first_line: *first_line,
            }));
        }
        match value(value_text) {
            Ok(value) => {
                definitions.secrets.insert(name, (number, value));
            }
            Err(fault) => return Err(refuse(fault.of(name))),
        }
    }
    Ok(definitions)
}

/// Whether the character is one of the two blanks of a line: a space or a tab.
fn blank(character: char) -> bool {
    character == ' ' || character == '\t'
}

/// The name and the value text of a line, or `None` for a line that is blank or a comment.
/// The value text is what follows the first `=`, without the blanks at its two ends.
fn assignment(line: &str) -> Result<Option<(SecretName, &str)>, SecretLineError> {
    let line = line.trim_start_matches(blank);
    if line.is_empty() || line.starts_with('#') {
        return Ok(None);
    }
    let rest = match line.strip_prefix("export") {
        Some(after) if after.starts_with(blank) => after.trim_start_matches(blank),
        _ => line,
    };
    let Some((name, value_text)) = rest.split_once('=') else {
        return Err(SecretLineError::NoEquals);
    };
    // The error of the name repeats the text that it refuses, so it is dropped here.
    let Ok(name) = SecretName::new(name) else {
        return Err(SecretLineError::NotAName);
    };
    Ok(Some((name, value_text.trim_matches(blank))))
}

/// Why a value is refused; the name of the line is added by `of`.
#[derive(Clone, Copy)]
enum ValueFault {
    Space,
    Unclosed,
    AfterQuote,
    Escape,
    ControlCharacter,
    Empty,
    TooLong,
}

impl ValueFault {
    /// The fault of the line that defines `name`.
    fn of(self, name: SecretName) -> SecretLineError {
        match self {
            ValueFault::Space => SecretLineError::Space { name },
            ValueFault::Unclosed => SecretLineError::Unclosed { name },
            ValueFault::AfterQuote => SecretLineError::AfterQuote { name },
            ValueFault::Escape => SecretLineError::Escape { name },
            ValueFault::ControlCharacter => SecretLineError::ControlCharacter { name },
            ValueFault::Empty => SecretLineError::Empty { name },
            ValueFault::TooLong => SecretLineError::TooLong { name },
        }
    }
}

/// The value that a value text stands for, by its form, and then checked: no control
/// character, not empty, at most `MAX_SECRET_BYTES` bytes.
fn value(value_text: &str) -> Result<String, ValueFault> {
    let value = if let Some(quoted) = value_text.strip_prefix('\'') {
        single_quoted(quoted)?
    } else if let Some(quoted) = value_text.strip_prefix('"') {
        double_quoted(quoted)?
    } else if value_text.contains(blank) {
        return Err(ValueFault::Space);
    } else {
        value_text.to_owned()
    };
    if value.chars().any(char::is_control) {
        return Err(ValueFault::ControlCharacter);
    }
    if value.is_empty() {
        return Err(ValueFault::Empty);
    }
    if value.len() > MAX_SECRET_BYTES {
        return Err(ValueFault::TooLong);
    }
    Ok(value)
}

/// A value in single quotes; `quoted` is what follows the opening quote. Every character up
/// to the next quote stands for itself, and that quote ends the value text.
fn single_quoted(quoted: &str) -> Result<String, ValueFault> {
    match quoted.split_once('\'') {
        None => Err(ValueFault::Unclosed),
        Some((value, "")) => Ok(value.to_owned()),
        Some(_) => Err(ValueFault::AfterQuote),
    }
}

/// A value in double quotes; `quoted` is what follows the opening quote. A backslash and a
/// backslash stand for one backslash, a backslash and a double quote for a double quote, and
/// the first quote without a backslash in front ends the value text.
fn double_quoted(quoted: &str) -> Result<String, ValueFault> {
    let mut value = String::new();
    let mut characters = quoted.chars();
    while let Some(character) = characters.next() {
        match character {
            '\\' => match characters.next() {
                Some(escaped @ ('\\' | '"')) => value.push(escaped),
                _ => return Err(ValueFault::Escape),
            },
            '"' if characters.next().is_none() => return Ok(value),
            '"' => return Err(ValueFault::AfterQuote),
            other => value.push(other),
        }
    }
    Err(ValueFault::Unclosed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(text: &str) -> SecretName {
        SecretName::new(text).unwrap()
    }

    /// What a text defines, as pairs of a name and a value; a fault fails the test without
    /// printing anything of the text.
    fn defined(text: &str) -> Vec<(String, String)> {
        match read(text) {
            Ok(definitions) => definitions
                .secrets
                .into_iter()
                .map(|(name, (_, value))| (name.into_string(), value))
                .collect(),
            Err(fault) => panic!("a text that should be read is refused: {fault:?}"),
        }
    }

    /// The fault of a text that must be refused.
    fn fault(text: &str) -> (usize, SecretLineError) {
        match read(text) {
            Ok(_) => panic!("a text that should be refused is read"),
            Err(fault) => (fault.line, fault.why),
        }
    }

    fn pairs(expected: &[(&str, &str)]) -> Vec<(String, String)> {
        expected
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect()
    }

    /// An accepted line as the third line of a file, as the test cases put it: the name and
    /// the value that it gives, with the good lines around it.
    fn line_gives(line: &str, expected_name: &str, expected_value: &str) {
        let text = format!("# c\nGOOD=made-up-0\n{line}\nLATER=made-up-9\n");
        let mut expected = pairs(&[
            ("GOOD", "made-up-0"),
            ("LATER", "made-up-9"),
            (expected_name, expected_value),
        ]);
        expected.sort();
        assert_eq!(defined(&text), expected, "row for the name {expected_name}");
    }

    /// A refused line as the third line of a file: the fault is that of line 3.
    fn line_is(row: usize, line: &str, why: &SecretLineError) {
        let text = format!("# c\nGOOD=made-up-0\n{line}\nLATER=made-up-9\n");
        assert_eq!(fault(&text), (3, why.clone()), "row {row}");
    }

    // Test case 65, with the texts of case 33.
    #[test]
    fn case_65_blank_lines_and_comments_define_nothing() {
        for (row, text) in [
            "",
            "\n",
            "\n\n\n",
            "# only a comment",
            "# a\n\t # b\n   \n\t\n",
            "\u{feff}",
            "\u{feff}# c\n",
            "\r\n\r\n",
            "#A=made-up-1\n",
            "  #A=made-up-1\n",
        ]
        .into_iter()
        .enumerate()
        {
            assert!(defined(text).is_empty(), "row {row}");
        }
    }

    // Test case 65, with the texts of case 34.
    #[test]
    fn case_65_line_ends_and_the_byte_order_mark_change_nothing() {
        for (row, text) in [
            "A=made-up-1\nB=made-up-2\n",
            "A=made-up-1\nB=made-up-2",
            "A=made-up-1\r\nB=made-up-2\r\n",
            "A=made-up-1\r\nB=made-up-2",
            "A=made-up-1\r\nB=made-up-2\r",
            "\u{feff}A=made-up-1\nB=made-up-2\n",
            "\n\nA=made-up-1\n\n# c\nB=made-up-2\n\n",
            "A=made-up-1\n\r\nB='made-up-2'\r\n",
            "# a comment with \0 and \u{7} in it\nA=made-up-1\nB=made-up-2\n",
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(
                defined(text),
                pairs(&[("A", "made-up-1"), ("B", "made-up-2")]),
                "row {row}"
            );
        }
    }

    // Test case 65, with the texts of case 35.
    #[test]
    fn case_65_a_mark_or_a_carriage_return_in_another_place_is_a_character() {
        let control = SecretLineError::ControlCharacter { name: name("A") };
        for (row, (text, expected)) in [
            (
                "A=made-up-1\n\u{feff}B=made-up-2\n",
                (2, SecretLineError::NotAName),
            ),
            (
                "\u{feff}\u{feff}A=made-up-1\n",
                (1, SecretLineError::NotAName),
            ),
            ("A=made\rup\n", (1, control.clone())),
            ("A=made-up-1\r\r\n", (1, control.clone())),
            ("A=made-up-1\rB=made-up-2\n", (1, control.clone())),
            ("\rA=made-up-1\n", (1, SecretLineError::NotAName)),
            ("A=made\0up\n", (1, control.clone())),
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(fault(text), expected, "row {row}");
        }
    }

    // Test case 65, with the lines of the cases 36 to 39.
    #[test]
    fn case_65_the_three_forms_of_a_value_and_the_names() {
        // Bare (case 36).
        for (line, value) in [
            ("A=made-up-1", "made-up-1"),
            ("  A=made-up-1", "made-up-1"),
            ("\t A=made-up-1", "made-up-1"),
            ("A=made-up-1  \t", "made-up-1"),
            ("A= \t made-up-1", "made-up-1"),
            ("A=a=b==", "a=b=="),
            ("A==", "="),
            ("A=a#b", "a#b"),
            ("A=#made-up", "#made-up"),
            ("A=~/made-up", "~/made-up"),
            ("A=$HOME/${USER}/$(id)/`id`", "$HOME/${USER}/$(id)/`id`"),
            ("A=a\\nb\\\\c\\", "a\\nb\\\\c\\"),
            ("A=it's\"made\"up", "it's\"made\"up"),
            ("A=made'", "made'"),
            ("A={\"k\":\"it's\"}", "{\"k\":\"it's\"}"),
            ("A=dünï-\u{a0}-\u{2028}-✓", "dünï-\u{a0}-\u{2028}-✓"),
            // Single quotes (case 37).
            ("A='made up 1'", "made up 1"),
            ("A=' made up '", " made up "),
            ("A='a\"b\\n$X # c'", "a\"b\\n$X # c"),
            ("A= 'x' \t", "x"),
            ("A='\"'", "\""),
            ("export A='x'", "x"),
            // A backslash in single quotes stands for itself (E8): it escapes neither the
            // closing quote nor another backslash.
            ("A='\\'", "\\"),
            ("A='made-up\\'", "made-up\\"),
            ("A='a\\\\b'", "a\\\\b"),
            // Double quotes (case 38).
            ("A=\"made up 1\"", "made up 1"),
            ("A=\" made up \"", " made up "),
            ("A=\"it's $X `y` # c\"", "it's $X `y` # c"),
            ("A=\"a\\\"b\\\\c\"", "a\"b\\c"),
            ("A=\"\\\\\"", "\\"),
            ("A=\"\\\"\"", "\""),
            ("A=\"'\"", "'"),
            // Export (case 39).
            ("export A=made-up-1", "made-up-1"),
            ("export \t  A=made-up-1", "made-up-1"),
            ("export\tA=made-up-1", "made-up-1"),
            ("  export A=made-up-1", "made-up-1"),
        ] {
            line_gives(line, "A", value);
        }
        // Names (cases 36 and 39).
        let longest = "N".repeat(64);
        for name in ["A1_B", longest.as_str(), "EXPORT", "PATH", "PERO_RUN_ID"] {
            line_gives(&format!("{name}=x"), name, "x");
        }
    }

    // Test case 65, with the lines of the cases 40 and 41.
    #[test]
    fn case_65_a_line_without_an_equals_sign_or_without_a_name_is_refused() {
        for (row, line) in [
            "made-up-value-1",
            "A",
            "export A",
            "export",
            "export ",
            "A: made-up-1",
            "-----BEGIN MADE UP KEY-----",
            "; a comment of another format",
        ]
        .into_iter()
        .enumerate()
        {
            line_is(row, line, &SecretLineError::NoEquals);
        }

        let too_long = format!("{}=x", "N".repeat(65));
        for (row, line) in [
            "=made-up-1",
            "a=made-up-1",
            "Token=made-up-1",
            "1A=made-up-1",
            "_A=made-up-1",
            "A B=made-up-1",
            "A =made-up-1",
            "A\t=made-up-1",
            "A-B=made-up-1",
            "A.B=made-up-1",
            "Ä=made-up-1",
            "'A'=made-up-1",
            "\"A\"=made-up-1",
            "export=made-up-1",
            "exportA=made-up-1",
            "export export A=made-up-1",
            "EXPORT A=made-up-1",
            "export =made-up-1",
            "set A=made-up-1",
            "declare -x A=made-up-1",
            "made-up-value-1==",
            too_long.as_str(),
        ]
        .into_iter()
        .enumerate()
        {
            line_is(row, line, &SecretLineError::NotAName);
        }
    }

    // Test case 65, with the lines of the cases 42 to 47.
    #[test]
    fn case_65_every_fault_of_a_value_has_its_variant() {
        let a = || name("A");
        let lists: [(SecretLineError, &[&str]); 6] = [
            (
                SecretLineError::Space { name: a() },
                &[
                    "A=made up 1",
                    "A=made-up-1 # a comment",
                    "A=made\tup",
                    "A=a 'b'",
                ],
            ),
            (
                SecretLineError::Unclosed { name: a() },
                &[
                    "A='made-up-1",
                    "A=\"made-up-1",
                    "A='",
                    "A=\"",
                    "A=\"made-up-1'",
                    "A='made-up-1\"",
                    "A=\"made-up-1\\\"",
                    "A=\"-----BEGIN MADE UP KEY-----",
                ],
            ),
            (
                SecretLineError::AfterQuote { name: a() },
                &[
                    "A='made'up'",
                    "A='made-up-1' # a comment",
                    "A=\"made-up-1\" # a comment",
                    "A=\"made\"up\"",
                    "A='made''up'",
                    // The backslash does not escape the quote, which so ends the value (E8).
                    "A='made\\'up'",
                    "A=''x",
                    "A=\"\"\"",
                ],
            ),
            (
                SecretLineError::Escape { name: a() },
                &[
                    "A=\"line1\\nline2\"",
                    "A=\"made\\tup\"",
                    "A=\"made\\$up\"",
                    "A=\"made\\'up\"",
                    "A=\"made-up\\",
                    "A=\"made\\u0041\"",
                    "A=\"a\\nb",
                ],
            ),
            (
                SecretLineError::ControlCharacter { name: a() },
                &[
                    "A=made\u{7}up",
                    "A='made\tup'",
                    "A=\"made\tup\"",
                    "A=made\u{85}up",
                    "A=made\u{7f}up",
                    "A=\u{1b}[0m",
                ],
            ),
            (
                SecretLineError::Empty { name: a() },
                &["A=", "A=   \t", "A=''", "A=\"\"", "export A="],
            ),
        ];
        for (why, lines) in lists {
            for (row, line) in lines.iter().enumerate() {
                line_is(row, line, &why);
            }
        }
    }

    // Test case 65, with the texts of case 48.
    #[test]
    fn case_65_a_value_has_at_most_32768_bytes_counted_as_what_it_stands_for() {
        let v = "v".repeat(MAX_SECRET_BYTES);
        let w = "v".repeat(MAX_SECRET_BYTES + 1);
        let u = "ü".repeat(MAX_SECRET_BYTES / 2);
        let backslashes = "\\".repeat(2 * MAX_SECRET_BYTES);
        let too_long = (1, SecretLineError::TooLong { name: name("A") });

        for (row, text) in [
            format!("A={v}\n"),
            format!("A='{v}'\n"),
            format!("A=\"{v}\"\n"),
            format!("A=  {v}  \n"),
        ]
        .iter()
        .enumerate()
        {
            assert!(defined(text) == pairs(&[("A", &v)]), "row {row}");
        }
        for (row, text) in [
            format!("A={w}\n"),
            format!("A='{w}'\n"),
            format!("A=\"{w}\"\n"),
            format!("A={u}ü\n"),
        ]
        .iter()
        .enumerate()
        {
            assert_eq!(fault(text), too_long, "row {row}");
        }
        assert!(defined(&format!("A={u}\n")) == pairs(&[("A", &u)]));
        let escaped = defined(&format!("A=\"{backslashes}\"\n"));
        assert!(escaped == pairs(&[("A", &"\\".repeat(MAX_SECRET_BYTES))]));
    }

    // Test case 65, with the texts of the cases 49 and 50.
    #[test]
    fn case_65_a_duplicate_comes_before_the_value_and_the_first_fault_is_reported() {
        let duplicate = |first_line| SecretLineError::Duplicate {
            name: name("A"),
            first_line,
        };
        let long_with_control = format!("A='{}\u{7}'\n", "v".repeat(MAX_SECRET_BYTES));
        for (row, (text, expected)) in [
            (
                "A=made-up-1\nB=made-up-2\n\nA=made-up-1\n",
                (4, duplicate(1)),
            ),
            (
                "# c\nA=made-up-1\nexport A='made-up-3'\nA=x\n",
                (3, duplicate(2)),
            ),
            ("A=made-up-1\nA=\n", (2, duplicate(1))),
            ("A=made-up-1\nA=made up\n", (2, duplicate(1))),
            (
                "A=made-up-1\nB=\nC=made up\n",
                (2, SecretLineError::Empty { name: name("B") }),
            ),
            (
                "A=made-up-1\nC=made up\nB=\n",
                (2, SecretLineError::Space { name: name("C") }),
            ),
            (
                "A=\"made\\nup\" x\n",
                (1, SecretLineError::Escape { name: name("A") }),
            ),
            (
                "A=\"made up\" \\n\n",
                (1, SecretLineError::AfterQuote { name: name("A") }),
            ),
            (
                "A=made up\u{7}\n",
                (1, SecretLineError::Space { name: name("A") }),
            ),
            (
                long_with_control.as_str(),
                (1, SecretLineError::ControlCharacter { name: name("A") }),
            ),
            ("a b\n", (1, SecretLineError::NoEquals)),
            ("a b=\n", (1, SecretLineError::NotAName)),
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(fault(text), expected, "row {row}");
        }
    }

    // Test case 66.
    #[test]
    fn case_66_the_line_of_bytes_that_are_not_utf8_counts_the_line_feeds_in_front() {
        let line = |bytes: &[u8]| match std::str::from_utf8(bytes) {
            Ok(_) => panic!("the bytes are valid"),
            Err(error) => line_of_invalid_byte(&bytes[..error.valid_up_to()]),
        };
        // The first byte.
        assert_eq!(line(b"\xffA=x\n"), 1);
        // After three line feeds.
        assert_eq!(line(b"A=x\n\n\n\xff"), 4);
        // In a last line without a line feed.
        assert_eq!(line(b"# c\nA=x\nB=y\xff"), 3);
        // A carriage return does not count, and an invalid second byte counts where the
        // sequence starts.
        assert_eq!(line(b"A=x\r\n# \xc3\x28\r\n"), 2);
        assert_eq!(line_of_invalid_byte(b""), 1);
    }

    #[test]
    fn a_value_is_taken_out_once_and_the_names_stay_in_their_byte_order() {
        let mut definitions = match read("B=made-up-2\nA=made-up-1\n") {
            Ok(definitions) => definitions,
            Err(fault) => panic!("refused: {fault:?}"),
        };
        let names: Vec<&str> = definitions.names().map(SecretName::as_str).collect();
        assert_eq!(names, ["A", "B"]);
        assert!(definitions.defines(&name("A")));
        assert!(!definitions.defines(&name("C")));
        assert!(definitions.take(&name("A")).as_deref() == Some("made-up-1"));
        assert!(definitions.take(&name("A")).is_none());
        assert!(definitions.take(&name("C")).is_none());
    }
}
