//! The termination signal and the kill signal, for one process or for a whole process group.

use std::fmt;

use crate::os::Platform;
use crate::process::{Pid, process_start};
use crate::sys::{self, KillAnswer};

/// A signal that stops a process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Signal {
    /// Asks the process to end; it may catch the signal and finish its work (SIGTERM).
    Terminate,
    /// Ends the process at once (SIGKILL).
    Kill,
}

/// Who a signal is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SignalTarget {
    /// The one process with this id.
    Process(Pid),
    /// Every process of the process group with this id.
    Group(Pid),
}

impl SignalTarget {
    /// The id of the process or of the process group.
    pub const fn pid(self) -> Pid {
        match self {
            SignalTarget::Process(pid) | SignalTarget::Group(pid) => pid,
        }
    }
}

/// Writes `process 4242` or `process group 4242`.
impl fmt::Display for SignalTarget {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SignalTarget::Process(pid) => write!(formatter, "process {pid}"),
            SignalTarget::Group(pid) => write!(formatter, "process group {pid}"),
        }
    }
}

/// What became of a signal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SignalOutcome {
    /// The system took the signal for at least one process.
    Sent,
    /// There is no such process or process group.
    NoSuchProcess,
}

/// Whether a target is one that is never signalled: process 1 and its group. A signal for
/// group 1 would reach the system as "every process the caller may signal".
const fn is_protected(target: SignalTarget) -> bool {
    target.pid().get() <= 1
}

/// Sends the signal to the process, or to every process of the process group.
///
/// Process 1 and its group are never signalled: the answer is [`SignalError::Protected`], and
/// the system is not called. [`SignalOutcome::Sent`] is not proof that a process was running:
/// a process that has ended and waits to be collected takes a signal too. A signal for a
/// group reaches the processes that are in the group when the system handles the call; on
/// macOS a process that a member is creating at that very moment can miss it.
pub fn send_signal(target: SignalTarget, signal: Signal) -> Result<SignalOutcome, SignalError> {
    // The refusal comes before anything else, for both targets and both signals.
    if is_protected(target) {
        return Err(SignalError::Protected { target });
    }
    match sys::kill(target, signal) {
        KillAnswer::Taken => Ok(SignalOutcome::Sent),
        KillAnswer::NoSuchProcess => Ok(SignalOutcome::NoSuchProcess),
        KillAnswer::NotPermitted => {
            if group_has_only_ended_processes(Platform::current(), target) {
                Ok(SignalOutcome::NoSuchProcess)
            } else {
                Err(SignalError::NotPermitted { target })
            }
        }
        // The second guard, next to the call itself, refused the target.
        KillAnswer::Refused => Err(SignalError::Protected { target }),
        KillAnswer::Other(source) => Err(SignalError::Os { target, source }),
    }
}

/// The one exception to "not permitted", on macOS only: that system gives the answer also for
/// a group in which no process took the signal because each has ended and waits to be
/// collected. The group counts as gone when its leader is no longer running.
fn group_has_only_ended_processes(platform: Platform, target: SignalTarget) -> bool {
    match (platform, target) {
        (Platform::Macos, SignalTarget::Group(leader)) => matches!(process_start(leader), Ok(None)),
        (Platform::Macos, SignalTarget::Process(_)) | (Platform::Linux, _) => false,
    }
}

/// Why a signal was not sent.
#[derive(Debug, thiserror::Error)]
pub enum SignalError {
    /// The target is process 1 or its group.
    #[error("refusing to signal {target}: process 1 and its group are never signalled")]
    Protected {
        /// The target that was given.
        target: SignalTarget,
    },
    /// The calling user may not signal the target.
    #[error("not permitted to signal {target}")]
    NotPermitted {
        /// The target that was given.
        target: SignalTarget,
    },
    /// Any other answer of the system.
    #[error("cannot signal {target}")]
    Os {
        /// The target that was given.
        target: SignalTarget,
        /// The answer of the system.
        #[source]
        source: std::io::Error,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    // SG3, checked without a call of `send_signal`: a wrong `is_protected` fails here and
    // nothing reaches the system.
    #[test]
    fn process_one_and_its_group_are_protected() {
        let first = Pid::new(1).unwrap();
        assert!(is_protected(SignalTarget::Process(first)));
        assert!(is_protected(SignalTarget::Group(first)));
        let second = Pid::new(2).unwrap();
        assert!(!is_protected(SignalTarget::Process(second)));
        assert!(!is_protected(SignalTarget::Group(second)));
    }

    #[test]
    fn the_exception_for_a_group_of_ended_processes_is_for_macos_and_for_a_group_only() {
        // An id that no process has: its start is `Ok(None)` on both systems.
        let nobody = Pid::new(2_147_483_647).unwrap();
        assert!(group_has_only_ended_processes(
            Platform::Macos,
            SignalTarget::Group(nobody)
        ));
        assert!(!group_has_only_ended_processes(
            Platform::Macos,
            SignalTarget::Process(nobody)
        ));
        assert!(!group_has_only_ended_processes(
            Platform::Linux,
            SignalTarget::Group(nobody)
        ));
        // A group whose leader is running is not gone.
        assert!(!group_has_only_ended_processes(
            Platform::Macos,
            SignalTarget::Group(Pid::current())
        ));
    }

    #[test]
    fn a_target_prints_its_kind_and_its_id() {
        let pid = Pid::new(4242).unwrap();
        assert_eq!(SignalTarget::Process(pid).to_string(), "process 4242");
        assert_eq!(SignalTarget::Group(pid).to_string(), "process group 4242");
        assert_eq!(SignalTarget::Group(pid).pid(), pid);
    }
}
