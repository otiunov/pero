//! The level of the daemon's own log.

use std::fmt;
use std::str::FromStr;

/// A level of the daemon's own log. A record is written when its level is not greater than
/// the configured one: `Error < Warn < Info < Debug < Trace`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LogLevel {
    /// Only errors are written.
    Error,
    /// Errors and warnings are written.
    Warn,
    /// Errors, warnings and information are written. The default.
    Info,
    /// Everything but traces is written.
    Debug,
    /// Everything is written.
    Trace,
}

impl LogLevel {
    /// The text of the level, as the main file writes it.
    pub const fn as_str(self) -> &'static str {
        match self {
            LogLevel::Error => "error",
            LogLevel::Warn => "warn",
            LogLevel::Info => "info",
            LogLevel::Debug => "debug",
            LogLevel::Trace => "trace",
        }
    }
}

impl fmt::Display for LogLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for LogLevel {
    type Err = LogLevelError;

    fn from_str(text: &str) -> Result<LogLevel, LogLevelError> {
        match text {
            "error" => Ok(LogLevel::Error),
            "warn" => Ok(LogLevel::Warn),
            "info" => Ok(LogLevel::Info),
            "debug" => Ok(LogLevel::Debug),
            "trace" => Ok(LogLevel::Trace),
            _ => Err(LogLevelError::Unknown {
                value: text.to_owned(),
            }),
        }
    }
}

/// Why a text is not a log level.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LogLevelError {
    /// The text is none of `error`, `warn`, `info`, `debug` and `trace`.
    #[error("{value:?} is not a log level: expected error, warn, info, debug or trace")]
    Unknown {
        /// The whole text.
        value: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_level_parses_back_from_its_text_and_nothing_else_does() {
        for level in [
            LogLevel::Error,
            LogLevel::Warn,
            LogLevel::Info,
            LogLevel::Debug,
            LogLevel::Trace,
        ] {
            assert_eq!(level.to_string().parse::<LogLevel>(), Ok(level));
        }
        assert_eq!(
            " info".parse::<LogLevel>(),
            Err(LogLevelError::Unknown {
                value: " info".to_owned()
            })
        );
    }
}
