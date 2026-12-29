//! The main file and the reading that a space file shares with it: reading the bytes of a
//! file, reading its text as TOML, and the place of a fault.

use std::fs::{self, File};
use std::io::Read;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use toml::Spanned;

use crate::access::RawAdministrators;
use crate::error::ConfigError;
use crate::settings::MAX_FILE_BYTES;
use crate::tables::{RawNotify, RawPools, RawVars, TableOnly};

/// The main file as the TOML reader gives it: every key is the name of a setting, every key
/// is optional, and a value keeps its place in the text. The values are not checked yet.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FileSettings {
    pub(crate) spaces_root: Option<Spanned<String>>,
    pub(crate) apps_root: Option<Spanned<String>>,
    pub(crate) data_root: Option<Spanned<String>>,
    pub(crate) socket: Option<Spanned<String>>,
    pub(crate) path: Option<Spanned<String>>,
    pub(crate) max_steps: Option<Spanned<i64>>,
    pub(crate) keep_logs: Option<Spanned<String>>,
    pub(crate) keep_runs: Option<Spanned<String>>,
    pub(crate) max_size_mb: Option<Spanned<i64>>,
    pub(crate) log_level: Option<Spanned<String>>,
    pub(crate) timezone: Option<Spanned<String>>,
    pub(crate) schedules_on: Option<bool>,
    pub(crate) vars: Option<RawVars>,
    pub(crate) pools: Option<RawPools>,
    pub(crate) notify: Option<TableOnly<RawNotify>>,
    pub(crate) administrators: Option<TableOnly<RawAdministrators>>,
}

/// Reads the text of the main file or of a space file.
///
/// The kind of the file is asked once, with links followed, before the file is opened: the
/// open itself would wait on a named pipe that nobody writes to. The read is bounded whatever
/// the path names, so a path that is swapped for a device after the question cannot fill the
/// memory.
pub(crate) fn read(file: &str) -> Result<String, ConfigError> {
    let read_error = |source| ConfigError::Read {
        file: file.to_owned(),
        source,
    };
    let kind = fs::metadata(file).map_err(read_error)?;
    if !kind.is_file() {
        return Err(ConfigError::NotAFile {
            file: file.to_owned(),
        });
    }
    let opened = File::open(file).map_err(read_error)?;
    let mut bytes = Vec::new();
    opened
        .take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(read_error)?;
    if u64::try_from(bytes.len()).map_or(true, |length| length > MAX_FILE_BYTES) {
        return Err(ConfigError::FileTooLarge {
            file: file.to_owned(),
        });
    }
    String::from_utf8(bytes).map_err(|_| ConfigError::FileNotUtf8 {
        file: file.to_owned(),
    })
}

/// Reads the text of the main file or of a space file as one TOML document, into the type
/// that names its keys.
pub(crate) fn parse<T: DeserializeOwned>(file: &str, text: &str) -> Result<T, ConfigError> {
    toml::from_str(text).map_err(|error| {
        let (line, column) = match error.span() {
            Some(span) => place(text, span.start),
            None => (1, 1),
        };
        // The message and the place, never the `Display` of the reader's error, which draws
        // the line on several lines.
        let message = error
            .message()
            .chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect();
        ConfigError::File {
            file: file.to_owned(),
            line,
            column,
            message,
        }
    })
}

/// The line and the column of a byte offset of a text, both counted from 1. A line ends with
/// a line feed, and a column counts characters. An offset past the end counts as the end.
pub(crate) fn place(text: &str, offset: usize) -> (usize, usize) {
    let mut line = 1;
    let mut column = 1;
    for (index, character) in text.char_indices() {
        if index >= offset {
            break;
        }
        if character == '\n' {
            line += 1;
            column = 1;
        } else {
            column += 1;
        }
    }
    (line, column)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Test case 56.
    #[test]
    fn place_counts_lines_from_line_feeds_and_columns_in_characters() {
        // Offset 0.
        assert_eq!(place("a = 1\n", 0), (1, 1));
        assert_eq!(place("", 0), (1, 1));

        // The second line, after a line with the two-byte character `ü`: the column counts
        // from 1 again.
        let text = "ü = 1\nb = 2\n";
        let second = text.find('b').unwrap();
        assert_eq!(place(text, second), (2, 1));
        assert_eq!(place(text, second + 4), (2, 5));

        // After `ü` on the same line: one column more than before it, not two.
        let text = "a = \"ü\" # c\n";
        let before = text.find('ü').unwrap();
        let after = before + 'ü'.len_utf8();
        assert_eq!(place(text, before), (1, 6));
        assert_eq!(place(text, after), (1, 7));

        // With `\r\n` line ends the line numbers are those of the line feeds.
        let text = "a = 1\r\nb = 2\r\nc = 3\r\n";
        assert_eq!(place(text, text.find('b').unwrap()), (2, 1));
        assert_eq!(place(text, text.find('c').unwrap()), (3, 1));
        assert_eq!(place(text, text.find('3').unwrap()), (3, 5));

        // The length of the text, and offsets past it, give a place and no panic.
        let text = "a = 1\nbü";
        assert_eq!(place(text, text.len()), (2, 3));
        assert_eq!(place(text, text.len() + 10), (2, 3));
        assert_eq!(place(text, usize::MAX), (2, 3));
        assert_eq!(place("a\n", 2), (2, 1));
        // An offset inside a character counts the character as passed.
        assert_eq!(place("ü", 1), (1, 2));
    }

    #[test]
    fn parse_reports_an_unknown_key_at_its_first_character() {
        let error = match parse::<FileSettings>("/e/pero.toml", "# c\n\nsockt = \"/x\"\n") {
            Err(error) => error,
            Ok(settings) => panic!("unexpected success: {settings:?}"),
        };
        match error {
            ConfigError::File {
                file,
                line,
                column,
                message,
            } => {
                assert_eq!(file, "/e/pero.toml");
                assert_eq!((line, column), (3, 1));
                assert!(message.starts_with("unknown field `sockt`"), "{message}");
                assert!(!message.contains('\n'), "{message}");
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn read_refuses_a_folder_without_opening_it_and_bounds_the_size() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().to_str().unwrap().to_owned();
        assert!(matches!(read(&path), Err(ConfigError::NotAFile { .. })));

        let file = format!("{path}/pero.toml");
        assert!(matches!(
            read(&file),
            Err(ConfigError::Read { source, .. }) if source.kind() == std::io::ErrorKind::NotFound
        ));

        let limit = usize::try_from(MAX_FILE_BYTES).unwrap();
        fs::write(&file, vec![b'#'; limit]).unwrap();
        assert_eq!(read(&file).unwrap().len(), limit);
        fs::write(&file, vec![0xff; limit + 1]).unwrap();
        assert!(matches!(read(&file), Err(ConfigError::FileTooLarge { .. })));
        fs::write(&file, [0x66, 0xff, 0x0a]).unwrap();
        assert!(matches!(read(&file), Err(ConfigError::FileNotUtf8 { .. })));
    }
}
