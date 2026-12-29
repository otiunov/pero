//! The errors of a load.

use std::fmt;

use crate::level::LogLevelError;

/// Why the settings cannot be read.
///
/// In a message, the path of a file or of a folder and the name of an unknown variable are
/// written with every control character replaced by U+FFFD, so the message stays on one
/// line. The fields keep the texts as they were given. The variants `Read`, `NotAFile`,
/// `FileTooLarge`, `FileNotUtf8` and `File` name the main file or a space file.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// The path of the main file is not valid UTF-8. `path` holds it with every invalid
    /// sequence replaced by U+FFFD.
    #[error(
        "the path of the configuration file, given by {given_by}, is not valid UTF-8: {}",
        one_line(.path)
    )]
    FilePathNotUtf8 {
        /// What named the main file.
        given_by: PathOrigin,
        /// The path, with every invalid sequence replaced by U+FFFD.
        path: String,
    },
    /// The main file cannot be read: the question about its kind, the open or the read failed.
    #[error("cannot read the configuration file {}", one_line(.file))]
    Read {
        /// The path of the main file, as it was given.
        file: String,
        /// The error of the system.
        #[source]
        source: std::io::Error,
    },
    /// The path of the main file names something that is not a regular file: a folder, a
    /// device, a named pipe or a socket.
    #[error("the configuration file {} is not a regular file", one_line(.file))]
    NotAFile {
        /// The path of the main file, as it was given.
        file: String,
    },
    /// The main file has more than `MAX_FILE_BYTES` bytes.
    #[error("the configuration file {} has more than 1048576 bytes", one_line(.file))]
    FileTooLarge {
        /// The path of the main file, as it was given.
        file: String,
    },
    /// The bytes of the main file are not valid UTF-8.
    #[error("the configuration file {} is not valid UTF-8", one_line(.file))]
    FileNotUtf8 {
        /// The path of the main file, as it was given.
        file: String,
    },
    /// The main file is not a TOML document, has a key that is no setting, or gives a
    /// setting a value of the wrong TOML type.
    #[error(
        "the configuration file {} is not valid at line {line}, column {column}: {message}",
        one_line(.file)
    )]
    File {
        /// The path of the main file, as it was given.
        file: String,
        /// The line of the fault, counted from 1.
        line: usize,
        /// The column of the fault, counted from 1 in characters.
        column: usize,
        /// The message of the TOML reader, on one line.
        message: String,
    },
    /// A variable with the prefix `PERO_DAEMON_` names no setting. `variable` holds the name
    /// with every invalid sequence replaced by U+FFFD.
    #[error("the environment variable {} names no setting", one_line(.variable))]
    UnknownVariable {
        /// The name of the variable, with every invalid sequence replaced by U+FFFD.
        variable: String,
    },
    /// A setting has a value that it does not accept.
    #[error("the setting {setting} is not valid in {origin}")]
    Value {
        /// The name of the setting.
        setting: &'static str,
        /// Where the refused value stands.
        origin: ValueOrigin,
        /// Why the value is refused.
        #[source]
        source: ValueError,
    },
    /// A setting is set nowhere, and its default cannot be built without the home folder.
    #[error(
        "the setting {setting} is not set, and its default is a path in the home folder, which the environment variable HOME does not name: set {setting} in the configuration file or with the environment variable {variable}"
    )]
    NoHome {
        /// The name of the setting.
        setting: &'static str,
        /// The environment variable that sets it.
        variable: &'static str,
    },
    /// The data root and another root overlap. `setting` is `spaces_root` or `apps_root`,
    /// and `path` its value.
    #[error(
        "the data root {data_root} and the folder {path} of the setting {setting} overlap: neither may be the other or lie inside it"
    )]
    Overlap {
        /// The data root.
        data_root: String,
        /// The name of the setting of the other root.
        setting: &'static str,
        /// The other root.
        path: String,
    },
    /// The socket and a root overlap in a way that is refused: the socket lies in the spaces
    /// root or the apps root, or it is a root or holds one. `setting` is `spaces_root`,
    /// `apps_root` or `data_root`, and `path` its value.
    #[error(
        "the socket {socket} and the folder {path} of the setting {setting} overlap: the socket may lie inside the data root and in no other root, and it may not be a root or hold one"
    )]
    SocketOverlap {
        /// The socket path.
        socket: String,
        /// The name of the setting of the root.
        setting: &'static str,
        /// The root.
        path: String,
    },
    /// The folder of the space files cannot be listed.
    #[error("cannot read the folder of the space files {}", one_line(.folder))]
    ReadSpaceFiles {
        /// The folder of the space files.
        folder: String,
        /// The error of the system.
        #[source]
        source: std::io::Error,
    },
    /// The name of a space file, without `.toml`, is no space name. `file` holds its path with
    /// every sequence that is not UTF-8 replaced by U+FFFD.
    #[error(
        "the name of the space file {} is not the name of a space followed by .toml",
        one_line(.file)
    )]
    SpaceFileName {
        /// The path of the space file.
        file: String,
        /// Why its name is no space name.
        #[source]
        source: pero_contracts::NameError,
    },
    /// A space file for the built-in space.
    #[error(
        "the space file {} is for the space system, which is built in and has no space file",
        one_line(.file)
    )]
    ReservedSpace {
        /// The path of the space file.
        file: String,
    },
    /// The spaces root cannot be listed.
    #[error("cannot read the spaces root {}", one_line(.path))]
    ReadSpacesRoot {
        /// The spaces root.
        path: String,
        /// The error of the system.
        #[source]
        source: std::io::Error,
    },
    /// The setting `timezone` of the daemon names a zone that does not exist.
    #[error(
        "the setting timezone names the time zone {value:?}, which is not in the time zone database of the system"
    )]
    UnknownTimeZone {
        /// The whole value.
        value: String,
    },
}

/// What named the main file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathOrigin {
    /// Writes `the option --config`.
    Option,
    /// Writes `the environment variable PERO_CONFIG`.
    Variable,
}

impl fmt::Display for PathOrigin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            PathOrigin::Option => "the option --config",
            PathOrigin::Variable => "the environment variable PERO_CONFIG",
        })
    }
}

/// Where a refused value stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueOrigin {
    /// In the main file or in a space file. Writes `the configuration file {file}, line {line}, column {column}`,
    /// with every control character of the path replaced by U+FFFD.
    File {
        /// The path of the main file, as it was given.
        file: String,
        /// The line of the first character of the value, counted from 1.
        line: usize,
        /// The column of the first character of the value, counted from 1 in characters.
        column: usize,
    },
    /// In the variable of the setting. Writes `the environment variable {variable}`.
    Variable {
        /// The environment variable of the setting.
        variable: &'static str,
    },
}

impl fmt::Display for ValueOrigin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValueOrigin::File { file, line, column } => write!(
                f,
                "the configuration file {}, line {line}, column {column}",
                one_line(file)
            ),
            ValueOrigin::Variable { variable } => {
                write!(f, "the environment variable {variable}")
            }
        }
    }
}

/// Why a setting does not accept a value.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ValueError {
    /// The value of a variable is not valid UTF-8.
    #[error("the value is not valid UTF-8")]
    NotUtf8,
    /// The value is the empty text.
    #[error("the value is empty")]
    Empty,
    /// The value holds a control character.
    #[error("{value:?} holds a control character")]
    ControlCharacter {
        /// The whole value.
        value: String,
    },
    /// The value of a path does not start with `/`.
    #[error("{value:?} is not an absolute path")]
    NotAbsolute {
        /// The whole value.
        value: String,
    },
    /// The value of a path has a `..` component.
    #[error("{value:?} holds the path component \"..\"")]
    ParentComponent {
        /// The whole value.
        value: String,
    },
    /// The value of a count is not a whole number from 1 to 4 294 967 295.
    #[error("{value:?} is not a whole number from 1 to 4294967295")]
    NotACount {
        /// The whole value; for an integer of the main file, its decimal digits.
        value: String,
    },
    /// The value of a time is not a duration.
    #[error(transparent)]
    Duration(#[from] pero_contracts::DurationError),
    /// The value of a time is a duration of zero.
    #[error("the duration {value:?} is zero: leave the setting out for no rule")]
    ZeroDuration {
        /// The whole value.
        value: String,
    },
    /// The value of a level is not a log level.
    #[error(transparent)]
    LogLevel(#[from] LogLevelError),
    /// A text that is no pool name or no space name.
    #[error(transparent)]
    Name(#[from] pero_contracts::NameError),
    /// A text that is no variable name or no secret name.
    #[error(transparent)]
    EnvName(#[from] pero_contracts::workflow::EnvNameError),
    /// The value of a switch in a variable is not the text `true` or the text `false`.
    #[error("{value:?} is not true or false")]
    NotABoolean {
        /// The whole value.
        value: String,
    },
    /// The time zone of a space file names a zone that does not exist.
    #[error("the time zone {value:?} is not in the time zone database of the system")]
    UnknownTimeZone {
        /// The whole value.
        value: String,
    },
    /// The value of `managed_by` is not `folder` and not `api`.
    #[error("{value:?} is not a management mode: expected folder or api")]
    NotAManagementMode {
        /// The whole value.
        value: String,
    },
    /// A space file names `folder` next to `managed_by = "api"`.
    #[error(
        "a space that is managed through the API has no folder: its workflow files are kept in the data root"
    )]
    FolderOfApiSpace,
    /// The folder or the apps root of a space overlaps the data root.
    #[error(
        "{value:?} and the data root {data_root} overlap: neither may be the other or lie inside it"
    )]
    OverlapsDataRoot {
        /// The whole value.
        value: String,
        /// The data root.
        data_root: String,
    },
    /// The folder or the apps root of a space overlaps the socket.
    #[error(
        "{value:?} and the socket {socket} overlap: the socket may not be this folder, hold it or lie inside it"
    )]
    OverlapsSocket {
        /// The whole value.
        value: String,
        /// The socket path.
        socket: String,
    },
    /// The timeout of a default notification is a duration of zero.
    #[error("the timeout {value:?} is zero")]
    ZeroTimeout {
        /// The whole value.
        value: String,
    },
    /// The parent of a space names no space.
    #[error("there is no space {value:?}")]
    UnknownSpace {
        /// The name that the space file gives as the parent.
        value: String,
    },
    /// A space names itself as its parent.
    #[error("the space {value:?} cannot be its own parent")]
    OwnParent {
        /// The name of the space.
        value: String,
    },
    /// A space names the built-in space as its parent.
    #[error("the built-in space system cannot be the parent of a space")]
    SystemParent,
    /// The parent of a space has a parent itself.
    #[error(
        "the space {value:?} has a parent itself, {parent:?}, and a parent cannot have a parent"
    )]
    ParentHasParent {
        /// The name of the parent.
        value: String,
        /// The name of the parent of the parent.
        parent: String,
    },
}

/// A text for a message that writes it without quotes: every control character is replaced
/// by U+FFFD, so the message stays on one line.
pub(crate) fn one_line(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_control() { '\u{fffd}' } else { c })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_control_character_of_a_path_is_replaced_in_the_message_only() {
        let error = ConfigError::NotAFile {
            file: "/e/a\tb\u{85}c".to_owned(),
        };
        assert_eq!(
            error.to_string(),
            "the configuration file /e/a\u{fffd}b\u{fffd}c is not a regular file"
        );
        match error {
            ConfigError::NotAFile { file } => assert_eq!(file, "/e/a\tb\u{85}c"),
            other => panic!("unexpected error: {other:?}"),
        }
    }
}
