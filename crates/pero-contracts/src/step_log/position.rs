//! The position in a step log.

use std::borrow::Cow;
use std::fmt;
use std::str::FromStr;

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::de::{Deserialize, Deserializer};
use serde::ser::{Serialize, Serializer};

use super::parse_number;
use crate::time::{deserialize_text, string_schema};

const POSITION_PATTERN: &str = "^(0|[1-9][0-9]{0,19})$";

/// A position in the log of one attempt: the number of bytes of all lines of output written
/// to the log before that point, each with its prefix and its line feed, whether or not they
/// are still in the file. Positions of different logs have nothing to do with each other.
///
/// In JSON it is a string of digits, such as `"131"`, so that no reader rounds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct LogPosition(u64);

impl LogPosition {
    /// The position of the first entry of every log: 0.
    pub const START: LogPosition = LogPosition(0);

    /// The position after this many bytes of lines of output.
    pub const fn new(bytes: u64) -> LogPosition {
        LogPosition(bytes)
    }

    /// The number of bytes.
    pub const fn get(self) -> u64 {
        self.0
    }
}

impl fmt::Display for LogPosition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for LogPosition {
    type Err = LogPositionError;

    fn from_str(value: &str) -> Result<LogPosition, LogPositionError> {
        match parse_number(value.as_bytes()) {
            Some(bytes) => Ok(LogPosition(bytes)),
            None => Err(LogPositionError::Malformed {
                value: value.to_owned(),
            }),
        }
    }
}

impl Serialize for LogPosition {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for LogPosition {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<LogPosition, D::Error> {
        deserialize_text(
            deserializer,
            "a log position, a string of digits such as \"131\"",
        )
    }
}

impl JsonSchema for LogPosition {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("LogPosition")
    }

    fn schema_id() -> Cow<'static, str> {
        Cow::Borrowed("pero_contracts::step_log::LogPosition")
    }

    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        string_schema(POSITION_PATTERN)
    }
}

/// Why a text is not a log position.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LogPositionError {
    /// The text is not a whole number in the one form a position has.
    #[error(
        "log position {value:?} is malformed: expected a whole number from 0 to 18446744073709551615, without sign and without leading zeros"
    )]
    Malformed {
        /// The whole text that was given.
        value: String,
    },
}
