//! The text rules of the client commands: which characters never reach a terminal, the answer
//! of the daemon as one line of JSON, and the layout of a table.

use std::fmt::Write as _;

use pero_contracts::api::Command;

use super::CliError;

/// Whether a terminal can be changed by the character: a control character (U+0000 to U+001F
/// and U+007F to U+009F), the line separator, the paragraph separator, or a character that
/// reorders text (U+202A to U+202E and U+2066 to U+2069).
fn is_unsafe(character: char) -> bool {
    matches!(
        character,
        '\u{0}'..='\u{1f}'
            | '\u{7f}'..='\u{9f}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2066}'..='\u{2069}'
    )
}

/// `S` of the specification of 152-cli, section 5.4: the text as a terminal may show it.
///
/// Every unsafe character is replaced by its escape: a line feed by `\n`, a carriage return by
/// `\r`, a tab by `\t`, and every other one by `\u{…}` with its code point in lower-case
/// hexadecimal digits. No other character changes; a backslash stays one backslash.
pub fn safe_text(text: &str) -> String {
    let mut safe = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '\n' => safe.push_str("\\n"),
            '\r' => safe.push_str("\\r"),
            '\t' => safe.push_str("\\t"),
            other if is_unsafe(other) => {
                // Writing to a `String` does not fail.
                let _ = write!(safe, "\\u{{{:x}}}", u32::from(other));
            }
            other => safe.push(other),
        }
    }
    safe
}

/// `J` of section 5.4: the answer of the command `C` as one line of JSON.
///
/// `serde_json` escapes U+0000 to U+001F itself. An unsafe character that it leaves can stand
/// only inside a string of the JSON text, where `\u` and four digits mean the same character,
/// so the line reads back as the same value. Every unsafe character is below U+10000.
pub(crate) fn json_line<C: Command>(answer: &C::Response) -> Result<String, CliError> {
    let json = serde_json::to_string(answer).map_err(|source| CliError::Json {
        command: C::NAME,
        source,
    })?;
    let mut line = String::with_capacity(json.len() + 1);
    for character in json.chars() {
        if is_unsafe(character) {
            // Writing to a `String` does not fail.
            let _ = write!(line, "\\u{:04x}", u32::from(character));
        } else {
            line.push(character);
        }
    }
    line.push('\n');
    Ok(line)
}

/// Adds a table to `text`: the header and the rows, each a list of as many cells as the
/// header has. A table without rows adds nothing.
///
/// The width of a column is the largest number of characters among its cells, the header
/// included. Every cell but the last of a line is followed by spaces up to the width of its
/// column and by two more; the last is followed by a line feed. The cells went through
/// [`safe_text`] where they come from an answer.
pub(crate) fn table(text: &mut String, header: &[&str], rows: &[Vec<String>]) {
    if rows.is_empty() {
        return;
    }
    let mut widths: Vec<usize> = header.iter().map(|cell| cell.chars().count()).collect();
    for row in rows {
        for (width, cell) in widths.iter_mut().zip(row) {
            *width = (*width).max(cell.chars().count());
        }
    }
    let lines = std::iter::once(header.to_vec()).chain(
        rows.iter()
            .map(|row| row.iter().map(String::as_str).collect()),
    );
    for line in lines {
        let last = line.len().saturating_sub(1);
        for (index, (cell, width)) in line.iter().zip(&widths).enumerate() {
            text.push_str(cell);
            if index < last {
                let pad = width.saturating_sub(cell.chars().count()) + 2;
                text.extend(std::iter::repeat_n(' ', pad));
            }
        }
        text.push('\n');
    }
}
