//! A step that an earlier daemon started: the wrapper process is known only by the
//! `ProcessRef` of its step state.

use std::str::FromStr;

use pero_contracts::state::ProcessRef;
use pero_platform::{Pid, ProcessError, ProcessStart, Signal, SignalTarget, process_is_alive};

use crate::launcher::{ProcessRefError, StopError, StopRequest, answer};
use crate::signals::Sender;

/// The look "does the process with this id and this start still run", as the stop request
/// receives it. It only reads.
pub(crate) type Look<'a> = dyn Fn(Pid, &ProcessStart) -> Result<bool, ProcessError> + 'a;

/// Whether the wrapper process that the step state names still runs: the same process id
/// with the same start.
///
/// `Ok(false)` covers a process that is gone, one that has ended and is not collected,
/// another process with the same id, and a process of another user. An error means
/// "unknown", never "gone".
pub fn wrapper_is_alive(process: &ProcessRef) -> Result<bool, ProcessRefError> {
    let pid = pid_of(process)?;
    let start = start_of(process)?;
    process_is_alive(pid, &start).map_err(|source| ProcessRefError::Liveness {
        pid: process.pid,
        source,
    })
}

/// Asks the wrapper process that the step state names to stop its command, when that
/// process still runs. It does not wait for the step to end.
///
/// It sends the termination signal to that one process and nothing else. Between the look
/// and the signal the process could end and its id could be given to another process; a
/// `Stopper` has no such window and is the way to stop a step that this daemon started.
pub fn request_stop(process: &ProcessRef) -> Result<StopRequest, StopError> {
    request_stop_with(process, &Sender::system(), &process_is_alive)
}

/// The stop request, with the sender and the liveness look given as values.
pub(crate) fn request_stop_with(
    process: &ProcessRef,
    sender: &Sender,
    is_alive: &Look<'_>,
) -> Result<StopRequest, StopError> {
    // 1. The number is a process id. The id 0 ends here.
    let pid = pid_of(process).map_err(StopError::Process)?;
    // 2. Never process 1, and never this process.
    if pid.get() == 1 || pid == Pid::current() {
        return Err(StopError::Refused { pid: process.pid });
    }
    // 3. The start can be read.
    let start = start_of(process).map_err(StopError::Process)?;
    // 4. The process with this id and this start runs. The look only reads.
    match is_alive(pid, &start) {
        Ok(true) => {}
        Ok(false) => return Ok(StopRequest::NotSent),
        Err(source) => {
            return Err(StopError::Process(ProcessRefError::Liveness {
                pid: process.pid,
                source,
            }));
        }
    }
    // 5. Only now, immediately after the look said that it runs: the termination signal,
    // for that one process.
    answer(
        process.pid,
        sender.send(SignalTarget::Process(pid), Signal::Terminate),
    )
}

fn pid_of(process: &ProcessRef) -> Result<Pid, ProcessRefError> {
    Pid::new(process.pid).map_err(|source| ProcessRefError::Pid {
        pid: process.pid,
        source,
    })
}

fn start_of(process: &ProcessRef) -> Result<ProcessStart, ProcessRefError> {
    ProcessStart::from_str(&process.start).map_err(|source| ProcessRefError::Start {
        start: process.start.clone(),
        source,
    })
}
