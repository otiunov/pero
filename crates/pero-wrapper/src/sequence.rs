//! The wait for the shell of a step, and the stop sequence: the termination signal for the
//! group, the wait, the kill of the group.
//!
//! The code looks at the state after every event and never counts events: one notification
//! of an ended child can stand for several children, or come late. It is written against
//! the interface [`Shell`], so that tests drive every path with a scripted shell and a
//! recorder, without a process and without a signal.
//!
//! Interim, until task 122-wrapper-grace-group: after the termination signal the wait covers
//! the shell alone, not yet every process of its group. Each place that carries the interim
//! is marked below.

use std::process::ExitStatus;

use pero_contracts::state::{StepKey, StopCause};
use pero_contracts::{Clock, Duration, Timestamp};
use pero_platform::Signal;

use crate::shell::{LookError, Shell, To, send_or_log};
use crate::signals::{Listener, has_arrived, notified};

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

    // While the system can describe the shell, its end is seen without collecting it, so
    // that the id of its group stays taken for the signals that follow.
    let mut can_describe = true;
    let mut killed = false;
    loop {
        // Interim (122-wrapper-grace-group): this wait ends when the shell has ended. 122
        // makes it a wait for every process of the group.
        if can_describe {
            match shell.has_ended() {
                Ok(true) => break,
                Ok(false) => {}
                Err(error) => {
                    // Logged once: from now on the end is learned from the collection, the
                    // shell is collected at once, and so there is no sweep.
                    match &error {
                        LookError::System(source) => log::warn!(
                            "cannot see whether the shell of the step {step} has ended: {source}"
                        ),
                        LookError::NoUsableId => log::warn!(
                            "cannot see whether the shell of the step {step} has ended: {error}"
                        ),
                    }
                    can_describe = false;
                }
            }
        }
        if !can_describe && let Some(status) = shell.try_collect()? {
            return Ok(status);
        }

        // The shell was asked first, and only then the clock.
        if !killed && clock.now() >= grace_end {
            // The kill, once: the group, and then the shell itself, for a shell that has
            // left its own group. Interim (122-wrapper-grace-group): the kill is sent when
            // the grace has passed and the shell has not ended; 122 also sends it when the
            // shell has ended and a member of the group is left.
            send_or_log(shell, To::Group, Signal::Kill, step);
            send_or_log(shell, To::Process, Signal::Kill, step);
            killed = true;
            // A new wait begins, without a limit: look at once.
            continue;
        }

        if killed {
            notified(events.child.as_mut()).await;
        } else {
            // Interim (122-wrapper-grace-group): the clock is waited for only for the end of
            // the grace; 122 adds a poll of the group.
            let mut grace_passed = clock.sleep_until(grace_end);
            tokio::select! {
                biased;
                () = notified(events.child.as_mut()) => {}
                () = &mut grace_passed => {}
            }
        }
    }

    // The sweep. Interim (122-wrapper-grace-group): the shell has ended and is still held,
    // so what outlives it in its group is killed at once, whether or not the kill above was
    // sent. 122 moves this kill to the end of the grace. In the usual case the signals of
    // one stop are therefore the termination signal and this kill, which 122 changes too.
    send_or_log(shell, To::Group, Signal::Kill, step);

    // The collection. Interim (122-wrapper-grace-group): it follows the sweep at once. The
    // system can report a shell as ended a moment before the collection finds its status;
    // the next notification of an ended child then tells when to try again. From the
    // collection on nothing is sent.
    loop {
        if let Some(status) = shell.try_collect()? {
            return Ok(status);
        }
        notified(events.child.as_mut()).await;
    }
}
