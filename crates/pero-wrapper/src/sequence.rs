//! The wait for the shell of a step, and the stop sequence: the termination signal for the
//! group, the wait, the kill of the group.
//!
//! The code looks at the state after every event and never counts events: one notification
//! of an ended child can stand for several children, or come late. It is written against
//! the interface [`Shell`], so that tests drive every path with a scripted shell and a
//! recorder, without a process and without a signal.
//!
//! After the termination signal the wait covers every process of the group of the step, not
//! the shell alone. The system reports only the end of the shell, the one child of the
//! wrapper, so the wrapper asks: at a look it asks first whether the shell has ended, and
//! only when it has, whether its group still has a member. A look is made right after the
//! termination signal, after a notification of an ended child, and when a wait on the clock
//! that the previous look set has passed. The wait ends when the group is empty or when the
//! grace has passed. While the shell runs the only wait on the clock is for the end of the
//! grace; once the shell has ended, or cannot be described, and the group is not known to
//! be empty, the wrapper also looks again every [`GROUP_POLL`]. An answer "cannot tell" is
//! no answer: the question is asked again at the next look, and the grace bounds the wait.
//!
//! Every stop ends with a kill of the group, sent while the shell is still held, right
//! before the shell is collected. The group is asked only before any kill is sent, and from
//! the collection on nothing is sent and nothing is asked.

use std::process::ExitStatus;

use pero_contracts::state::{StepKey, StopCause};
use pero_contracts::{Clock, Duration, Timestamp};
use pero_platform::Signal;

use crate::shell::{GroupLookError, LookError, Shell, To, send_or_log};
use crate::signals::{Listener, has_arrived, notified};

/// How long the wrapper waits between two looks at the process group of a step that it is
/// stopping, while the shell of the step has ended and the group may still have a member.
pub const GROUP_POLL: Duration = Duration::from_secs(1);

/// The two listeners of the wrapper, installed before the shell is started.
pub(crate) struct Events {
    /// Notifies of a stop request.
    pub(crate) terminate: Box<dyn Listener>,
    /// Notifies of a child that has ended.
    pub(crate) child: Box<dyn Listener>,
}

/// The limits of one step.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Limits {
    /// When the timeout of the step passes; `None` without a timeout.
    pub(crate) deadline: Option<Timestamp>,
    /// The wait after the termination signal.
    pub(crate) grace: Duration,
}

/// How the shell ended.
#[derive(Debug)]
pub(crate) struct Ended {
    /// The collected status.
    pub(crate) status: ExitStatus,
    /// Why the stop sequence was carried out; `None` when the shell ended by itself.
    pub(crate) stop: Option<StopCause>,
}

/// Waits for the shell and stops it when its deadline passes or a stop request arrives.
/// Returns when the shell is collected: with its status, or with the error of the collection.
pub(crate) async fn run<S: Shell>(
    shell: &mut S,
    clock: &dyn Clock,
    events: &mut Events,
    limits: Limits,
    step: &StepKey,
) -> std::io::Result<Ended> {
    // One turn of the runtime before the first look. A listener of the system shows a signal
    // only after the runtime has turned its driver, and nothing between the installation of
    // the listeners and this place waits. Without the turn a stop request that arrived
    // before the shell was started would be found one look late, after a deadline that has
    // passed already. This waits for nothing: no timer and no clock are involved.
    tokio::task::yield_now().await;

    let mut requested = false;
    let cause = loop {
        // (a) A shell that has ended, ended by itself, whatever else is true at this look.
        // Nothing has been sent and nothing is sent.
        if let Some(status) = shell.try_collect()? {
            return Ok(Ended { status, stop: None });
        }
        // (b) A stop request comes before the deadline when both are found at one look.
        if requested || has_arrived(events.terminate.as_mut()).await {
            break StopCause::Requested;
        }
        // (c) A time equal to the deadline is enough.
        if limits
            .deadline
            .is_some_and(|deadline| clock.now() >= deadline)
        {
            break StopCause::Timeout;
        }
        // (d) The next event: the end of a child, a stop request, or the deadline. The clock
        // is the only timer.
        let mut deadline = limits.deadline.map(|deadline| clock.sleep_until(deadline));
        tokio::select! {
            biased;
            () = notified(events.terminate.as_mut()) => requested = true,
            () = notified(events.child.as_mut()) => {}
            () = async {
                match deadline.as_mut() {
                    Some(sleep) => sleep.await,
                    None => std::future::pending().await,
                }
            } => {}
        }
    };
    let status = stop(shell, clock, events, limits.grace, step).await?;
    Ok(Ended {
        status,
        stop: Some(cause),
    })
}

/// How the wait after the termination signal ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WaitEnd {
    /// The shell has ended and a look at its group found no member.
    GroupEmpty,
    /// The grace has passed, and the look that found it so saw the shell as ended.
    GraceWithEndedShell,
    /// The grace has passed while the shell had not ended or could not be described.
    GraceWithShell,
}

/// The lines that one stop logs at most once each.
#[derive(Debug, Default)]
struct Logged {
    shell: bool,
    group: bool,
}

impl Logged {
    /// The first time in one stop that the system cannot say whether the shell has ended.
    fn shell_look_failed(&mut self, step: &StepKey, error: &LookError) {
        if self.shell {
            return;
        }
        self.shell = true;
        match error {
            LookError::System(source) => {
                log::warn!("cannot see whether the shell of the step {step} has ended: {source}");
            }
            LookError::NoUsableId => {
                log::warn!("cannot see whether the shell of the step {step} has ended: {error}");
            }
        }
    }

    /// The first time in one stop that the group could not be looked at.
    fn group_look_failed(&mut self, step: &StepKey, error: &GroupLookError) {
        if self.group {
            return;
        }
        self.group = true;
        match error {
            GroupLookError::System(cause) => match std::error::Error::source(cause) {
                Some(source) => log::warn!(
                    "cannot see whether the process group of the step {step} has a member: {cause}: {source}"
                ),
                None => log::warn!(
                    "cannot see whether the process group of the step {step} has a member: {cause}"
                ),
            },
            GroupLookError::NoUsableId | GroupLookError::Collected => log::warn!(
                "cannot see whether the process group of the step {step} has a member: {error}"
            ),
        }
    }
}

/// The stop sequence. From its first statement on a stop request changes nothing: the
/// listener for it is not looked at any more.
async fn stop<S: Shell>(
    shell: &mut S,
    clock: &dyn Clock,
    events: &mut Events,
    grace: Duration,
    step: &StepKey,
) -> std::io::Result<ExitStatus> {
    // The termination signal, for the whole group. The grace counts from this moment.
    let begun = clock.now();
    send_or_log(shell, To::Group, Signal::Terminate, step);
    let grace_end = begun.saturating_add(grace);

    let mut logged = Logged::default();

    // The wait for the group. Nothing in it collects a shell that has a usable id, and no
    // kill is sent in it: the shell stays held, so its id names its group and nothing else
    // for every look here and for the kills that follow.
    let wait_end = loop {
        // (a) Has the shell ended? `None` stands for "cannot tell".
        let ended = match shell.has_ended() {
            Ok(ended) => Some(ended),
            Err(error @ LookError::NoUsableId) => {
                // Nothing can be sent and nothing can be asked for such a shell, so its end
                // is learned from the collection, and the sequence comes down to waiting
                // for the shell.
                logged.shell_look_failed(step, &error);
                if let Some(status) = shell.try_collect()? {
                    return Ok(status);
                }
                Some(false)
            }
            Err(error @ LookError::System(_)) => {
                logged.shell_look_failed(step, &error);
                None
            }
        };
        // (b) Only for a shell that has ended: has its group a member? While the shell runs
        // it is a member itself, and the system reports its end.
        if ended == Some(true) {
            match shell.group_has_member() {
                // The group is empty: nothing stands between this look and the last kill.
                Ok(false) => break WaitEnd::GroupEmpty,
                Ok(true) => {}
                // No answer: the same question is asked again at the next look.
                Err(error) => logged.group_look_failed(step, &error),
            }
        }
        // (c) The clock is read last. A time equal to the end of the grace is enough.
        let now = clock.now();
        if now >= grace_end {
            break if ended == Some(true) {
                WaitEnd::GraceWithEndedShell
            } else {
                WaitEnd::GraceWithShell
            };
        }

        // The next look: after a notification of an ended child, or when the clock reaches
        // `wake`. While the shell runs that is the end of the grace; in every other case the
        // group is polled.
        let wake = if ended == Some(false) {
            grace_end
        } else {
            now.saturating_add(GROUP_POLL).min(grace_end)
        };
        let mut woken = clock.sleep_until(wake);
        tokio::select! {
            biased;
            () = notified(events.child.as_mut()) => {}
            () = &mut woken => {}
        }
    };

    if wait_end == WaitEnd::GraceWithShell {
        // The kill, once: the group, and then the shell itself, for a shell that has left
        // its own group. The line is written after the signals, so that nothing holds them
        // back.
        send_or_log(shell, To::Group, Signal::Kill, step);
        send_or_log(shell, To::Process, Signal::Kill, step);
        log::warn!("the grace of the step {step} has passed: its process group is killed");

        // The wait for the end of the shell, without a limit: no clock, and no look at the
        // group after a kill.
        loop {
            match shell.has_ended() {
                Ok(true) => break,
                Ok(false) => {}
                Err(error) => {
                    // The system cannot describe the shell, so its end is learned from the
                    // collection. A status or an error collects it: nothing more is sent.
                    logged.shell_look_failed(step, &error);
                    if let Some(status) = shell.try_collect()? {
                        return Ok(status);
                    }
                }
            }
            notified(events.child.as_mut()).await;
        }
    }

    // The last kill. A look has seen the shell as ended, and it is still held, so its id
    // names its group and nothing else. After a look that found the group empty this
    // reaches at most a process that the look could not see; after a grace that has passed
    // it is the kill of what outlived the shell. Nothing stands between the look that
    // decided it and this signal.
    send_or_log(shell, To::Group, Signal::Kill, step);
    if wait_end == WaitEnd::GraceWithEndedShell {
        log::warn!("the grace of the step {step} has passed: its process group is killed");
    }

    // The collection. The system can report a shell as ended a moment before the collection
    // finds its status; the next notification of an ended child then tells when to try
    // again. From the collection on nothing is sent and nothing is asked.
    loop {
        if let Some(status) = shell.try_collect()? {
            return Ok(status);
        }
        notified(events.child.as_mut()).await;
    }
}
