//! The shell of a step: the one child of the wrapper, held until it is collected.
//!
//! This module is the only place that calls `try_wait` on the shell, the only place that
//! builds a target that is a process group, and the only place that asks the system whether
//! the process group of the shell has a member. The wrapper holds the shell as a child it has not
//! collected for as long as it may signal: until then the system keeps the process id of the
//! shell, and with it the id of its process group, away from every other process. So the
//! `Child` value is never dropped before the shell is collected, nothing waits for "any
//! child", and from the collection on nothing is sent and nothing is asked about the group,
//! whoever asks.

use std::process::{ExitStatus, Stdio};

use pero_contracts::state::StepKey;
use pero_platform::{
    Pid, ProcessError, ProcessGroupError, Signal, SignalError, SignalTarget, process_start,
};
use tokio::process::{Child, ChildStderr, ChildStdout, Command};

use crate::document::Document;
use crate::signals::Sender;

/// The shell that runs the command of a step, by this fixed path.
const SHELL: &str = "/bin/sh";

/// Which of the two targets of a shell a signal is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum To {
    /// Every process of the process group that the shell leads.
    Group,
    /// The shell process alone.
    Process,
}

/// Why a signal for a shell was not sent.
#[derive(Debug, thiserror::Error)]
pub(crate) enum NotSent {
    /// The start of the shell gave no id that is a process id.
    #[error("the shell has no usable process id")]
    NoUsableId,
    /// The shell is collected: its id is free and may name any process.
    #[error("the shell is collected")]
    Collected,
    /// The sender did not take the signal.
    #[error("the signal was refused")]
    Refused(#[source] SignalError),
}

/// Why the system could not say whether the shell has ended.
#[derive(Debug, thiserror::Error)]
pub(crate) enum LookError {
    /// The start of the shell gave no id that is a process id.
    #[error("the shell has no usable process id")]
    NoUsableId,
    /// The system cannot describe the process.
    #[error("the system cannot describe the shell")]
    System(#[source] ProcessError),
}

/// Why the group of a shell was not looked at, or what the system answered in the place of
/// an answer. Each of them means "cannot tell", and never "no member".
#[derive(Debug, thiserror::Error)]
pub(crate) enum GroupLookError {
    /// The start of the shell gave no id that is a process id.
    #[error("the shell has no usable process id")]
    NoUsableId,
    /// The shell is collected: its id is free and may name any process group.
    #[error("the shell is collected")]
    Collected,
    /// The system cannot tell whether the group has a member.
    #[error("the system cannot tell whether the process group of the shell has a member")]
    System(#[source] ProcessGroupError),
}

/// The decision "may a signal be sent for this shell, and may its group be looked at": it
/// has a usable id and it is not collected. It is built over the id that the start of the
/// shell gave, once, and is the only way a signal for a shell reaches the sender and the
/// only source of the id of a look at its group.
#[derive(Debug)]
pub(crate) struct SignalGate {
    pid: Option<Pid>,
    collected: bool,
    sender: Sender,
}

impl SignalGate {
    /// `raw` is the id that the `Child` value of the shell gave, when it gave one.
    pub(crate) fn new(raw: Option<u32>, sender: Sender) -> SignalGate {
        SignalGate {
            pid: raw.and_then(|raw| Pid::new(raw).ok()),
            collected: false,
            sender,
        }
    }

    /// The id of the shell, when it is usable.
    pub(crate) fn pid(&self) -> Option<Pid> {
        self.pid
    }

    /// Called by the collection: from now on nothing is sent.
    pub(crate) fn mark_collected(&mut self) {
        self.collected = true;
    }

    /// The process group that may be looked at: the group that the shell leads, while the
    /// shell has a usable id and is not collected. Nothing is asked of the system here.
    pub(crate) fn group_to_look_at(&self) -> Result<Pid, GroupLookError> {
        if self.collected {
            return Err(GroupLookError::Collected);
        }
        self.pid.ok_or(GroupLookError::NoUsableId)
    }

    /// Sends the signal when it may be sent. The outcome of a signal that was sent is not
    /// passed on: nothing is decided by it.
    pub(crate) fn send(&self, to: To, signal: Signal) -> Result<(), NotSent> {
        if self.collected {
            return Err(NotSent::Collected);
        }
        let Some(pid) = self.pid else {
            return Err(NotSent::NoUsableId);
        };
        let target = match to {
            To::Group => SignalTarget::Group(pid),
            To::Process => SignalTarget::Process(pid),
        };
        match self.sender.send(target, signal) {
            Ok(_outcome) => Ok(()),
            Err(error) => Err(NotSent::Refused(error)),
        }
    }
}

/// The four abilities the wait and the stop sequence need of a shell. The sequence is
/// written against this interface, so tests drive it with a scripted shell.
pub(crate) trait Shell {
    /// Whether the shell has ended, without collecting it.
    fn has_ended(&mut self) -> Result<bool, LookError>;

    /// Whether the process group that the shell leads has a member: a process that has not
    /// ended. The ended shell itself is none. An error means "cannot tell", never "no".
    fn group_has_member(&mut self) -> Result<bool, GroupLookError>;

    /// Collects the shell when it has ended: `Ok(None)` means that it has not ended yet.
    /// A status or an error means that the shell is collected.
    fn try_collect(&mut self) -> std::io::Result<Option<ExitStatus>>;

    /// Sends a signal for the shell, when one may be sent.
    fn signal(&mut self, to: To, signal: Signal) -> Result<(), NotSent>;
}

/// The shell of a step as the wrapper holds it.
#[derive(Debug)]
pub(crate) struct HeldShell {
    child: Child,
    gate: SignalGate,
}

impl HeldShell {
    /// Starts the shell for the command of the step: in the working directory of the step,
    /// with an environment that holds exactly the variables of the step, as the leader of a
    /// new process group whose id is its own process id, and with `/dev/null` as its standard
    /// input.
    ///
    /// For a step without a log file the standard output and the standard error are
    /// `/dev/null` too. For a step with one they are two pipes, one each, whose reading ends
    /// [`HeldShell::take_outputs`] gives. The pipes are opened by the standard library, which
    /// keeps the writing ends out of this process once the shell is started and marks the
    /// reading ends so that no started program inherits them.
    pub(crate) fn start(document: &Document, sender: Sender) -> std::io::Result<HeldShell> {
        let output = || {
            if document.log_file.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            }
        };
        let mut command = Command::new(SHELL);
        command
            .arg("-c")
            .arg(&document.command)
            .current_dir(&document.workdir)
            .env_clear()
            .envs(&document.env)
            .process_group(0)
            .stdin(Stdio::null())
            .stdout(output())
            .stderr(output());
        let child = command.spawn()?;
        let gate = SignalGate::new(child.id(), sender);
        if gate.pid().is_none() {
            log::warn!(
                "the shell of the step {} has no usable process id: no signal is sent for this step",
                document.step
            );
        }
        Ok(HeldShell { child, gate })
    }

    /// The reading ends of the two pipes of a step with a log file: the standard output and
    /// the standard error of the command. Each is given once; a step without a log file has
    /// none.
    pub(crate) fn take_outputs(&mut self) -> (Option<ChildStdout>, Option<ChildStderr>) {
        (self.child.stdout.take(), self.child.stderr.take())
    }
}

impl Shell for HeldShell {
    fn has_ended(&mut self) -> Result<bool, LookError> {
        let pid = self.gate.pid().ok_or(LookError::NoUsableId)?;
        // A child that has ended and is not collected is "not running" for the platform
        // module, and nothing else can have this id while the shell is held.
        match process_start(pid) {
            Ok(None) => Ok(true),
            Ok(Some(_)) => Ok(false),
            Err(error) => Err(LookError::System(error)),
        }
    }

    fn group_has_member(&mut self) -> Result<bool, GroupLookError> {
        // The gate refuses for a collected shell and for a shell without a usable id, so the
        // system is asked only about the group of the shell that is held: while it is held,
        // its id names no other group. The look only reads.
        let group = self.gate.group_to_look_at()?;
        pero_platform::process_group_has_members(group).map_err(GroupLookError::System)
    }

    fn try_collect(&mut self) -> std::io::Result<Option<ExitStatus>> {
        match self.child.try_wait() {
            Ok(None) => Ok(None),
            collected => {
                self.gate.mark_collected();
                collected
            }
        }
    }

    fn signal(&mut self, to: To, signal: Signal) -> Result<(), NotSent> {
        self.gate.send(to, signal)
    }
}

/// Sends a signal of the stop sequence and passes over a failure: a signal that was not sent
/// is logged, and the sequence goes on as if it had been sent.
pub(crate) fn send_or_log<S: Shell>(shell: &mut S, to: To, signal: Signal, step: &StepKey) {
    if let Err(error) = shell.signal(to, signal) {
        let target = match to {
            To::Group => "process group",
            To::Process => "process",
        };
        let cause = match &error {
            NotSent::Refused(source) => format!("{error}: {source}"),
            NotSent::NoUsableId | NotSent::Collected => error.to_string(),
        };
        log::warn!(
            "{signal:?} was not sent to the {target} of the shell of the step {step}: {cause}"
        );
    }
}
