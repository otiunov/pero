//! The identity of a process, which is its id and its start, and whether it is still alive.

use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;

use crate::sys;

/// The largest process id: 2 147 483 647.
const PID_MAX: u32 = 2_147_483_647;

/// The id of a process, or of the process group that this process leads: 1 to 2 147 483 647.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Pid(u32);

impl Pid {
    /// The process id with this number, which is from 1 to 2 147 483 647.
    pub const fn new(raw: u32) -> Result<Pid, PidError> {
        if raw == 0 || raw > PID_MAX {
            Err(PidError::OutOfRange { raw })
        } else {
            Ok(Pid(raw))
        }
    }

    /// The number.
    pub const fn get(self) -> u32 {
        self.0
    }

    /// The id of the calling process.
    pub fn current() -> Pid {
        // The system gives its own processes only ids of the range.
        Pid(std::process::id())
    }
}

impl fmt::Display for Pid {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// Why a number is not a process id.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PidError {
    /// The number is 0 or above the largest id.
    #[error("process id {raw} is not valid: a process id is a number from 1 to 2147483647")]
    OutOfRange {
        /// The number that was given.
        raw: u32,
    },
}

/// The start of a process as the system records it. Opaque: it is compared for equality and
/// stored as text, nothing else.
///
/// On Linux the text is `linux:` + the boot id + `:` + the start time in clock ticks since
/// boot, as `/proc` shows them; on macOS it is `macos:` + the start time in microseconds since
/// 1970, as the kernel recorded it. It stays the same for as long as the process lives and
/// does not depend on the system clock.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProcessStart(String);

impl ProcessStart {
    /// The longest text, in characters.
    pub const MAX_LEN: usize = 80;

    /// The text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ProcessStart {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl FromStr for ProcessStart {
    type Err = ProcessStartError;

    fn from_str(value: &str) -> Result<ProcessStart, ProcessStartError> {
        // Every allowed character is one byte, so the length in bytes is the one in characters.
        let is_valid = (1..=ProcessStart::MAX_LEN).contains(&value.len())
            && value
                .bytes()
                .all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b':' | b'-'));
        if is_valid {
            Ok(ProcessStart(value.to_owned()))
        } else {
            Err(ProcessStartError::Malformed {
                value: value.to_owned(),
            })
        }
    }
}

/// Why a text is not the start of a process.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ProcessStartError {
    /// The text is empty, too long or holds another character.
    #[error(
        "process start {value:?} is malformed: expected 1 to 80 characters from a to z, 0 to 9, ':' and '-'"
    )]
    Malformed {
        /// The whole text that was given.
        value: String,
    },
}

/// The start of the process with this id; `None` when no such process is running.
///
/// A process that has ended and only waits to be collected by its parent is not running. The
/// system is asked at every call. A failure is an error and never `None`, so that a system
/// that cannot answer is not taken for a dead process.
pub fn process_start(pid: Pid) -> Result<Option<ProcessStart>, ProcessError> {
    sys::process_start(pid)
}

/// Whether the process that had this id and this start is still running.
///
/// A process that the calling user may not inspect is not the recorded one, so the answer is
/// then `false`. Every other error means "unknown", not "dead", and is returned as it is.
pub fn process_is_alive(pid: Pid, start: &ProcessStart) -> Result<bool, ProcessError> {
    match process_start(pid) {
        Ok(Some(current)) => Ok(current == *start),
        Ok(None) | Err(ProcessError::NotPermitted { .. }) => Ok(false),
        Err(error) => Err(error),
    }
}

/// Why the system could not say when a process started.
#[derive(Debug, thiserror::Error)]
pub enum ProcessError {
    /// The system does not show the process to the calling user.
    #[error("not permitted to look at process {pid}")]
    NotPermitted {
        /// The process that was asked for.
        pid: Pid,
    },
    /// A file of `/proc` could not be read (Linux).
    #[error("cannot read {} to look at process {pid}", path.display())]
    Read {
        /// The process that was asked for.
        pid: Pid,
        /// The file that could not be read.
        path: PathBuf,
        /// The answer of the system.
        #[source]
        source: std::io::Error,
    },
    /// A file of `/proc` does not hold what is expected (Linux).
    #[error("cannot parse {} to look at process {pid}", path.display())]
    Malformed {
        /// The process that was asked for.
        pid: Pid,
        /// The file with the unexpected content.
        path: PathBuf,
    },
    /// Any other failure of the system (macOS).
    #[error("the system cannot describe process {pid}")]
    Os {
        /// The process that was asked for.
        pid: Pid,
        /// The answer of the system.
        #[source]
        source: std::io::Error,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_process_id_is_a_number_from_one_to_the_largest_id() {
        assert_eq!(Pid::new(0), Err(PidError::OutOfRange { raw: 0 }));
        assert_eq!(Pid::new(1).unwrap().get(), 1);
        assert_eq!(Pid::new(PID_MAX).unwrap().get(), PID_MAX);
        assert_eq!(
            Pid::new(PID_MAX + 1),
            Err(PidError::OutOfRange { raw: PID_MAX + 1 })
        );
        assert_eq!(Pid::current().get(), std::process::id());
        assert_eq!(Pid::new(4242).unwrap().to_string(), "4242");
    }

    #[test]
    fn the_text_of_a_process_start_follows_the_pattern() {
        for text in ["a", "macos:1798167600123456", &"a".repeat(80)] {
            let start: ProcessStart = text.parse().unwrap();
            assert_eq!(start.as_str(), text);
            assert_eq!(start.to_string(), text);
        }
        for text in ["", &"a".repeat(81), "Linux:1", "linux 1", "é", "macos:1\n"] {
            assert_eq!(
                text.parse::<ProcessStart>(),
                Err(ProcessStartError::Malformed {
                    value: text.to_owned()
                })
            );
        }
    }

    #[test]
    fn the_own_process_is_alive_with_its_start_and_with_no_other() {
        let me = Pid::current();
        let start = process_start(me).unwrap().unwrap();
        assert_eq!(process_start(me).unwrap(), Some(start.clone()));
        assert!(process_is_alive(me, &start).unwrap());
        let other: ProcessStart = format!("{start}0").parse().unwrap();
        assert!(!process_is_alive(me, &other).unwrap());
    }

    #[test]
    fn an_id_that_no_process_has_is_not_running() {
        let huge = Pid::new(PID_MAX).unwrap();
        assert_eq!(process_start(huge).unwrap(), None);
        let start: ProcessStart = "a".parse().unwrap();
        assert!(!process_is_alive(huge, &start).unwrap());
    }
}
