//! Retries: the wait between two attempts of a step, and the decision that is written with
//! the end of an attempt.
//!
//! Both are functions of what is on disk, the step state and the settings of the step, so a
//! daemon that finds an ended attempt later takes the same decision.

use std::num::NonZeroU32;

use pero_contracts::state::{FailureReason, StepState};
use pero_contracts::workflow::StepSettings;
use pero_contracts::{Duration, Timestamp};

/// The wait between the end of the attempt number `ended` of a step and its next attempt:
/// `delay` × `backoff`^(`ended` − 1) seconds, and `u64::MAX` seconds when the product is
/// larger. `ended` counts from 1; 0 is read as 1.
pub fn retry_delay(delay: Duration, backoff: NonZeroU32, ended: u32) -> Duration {
    let delay = delay.as_secs();
    if delay == 0 {
        return Duration::from_secs(0);
    }
    // A power that does not fit makes the product too large, because the delay is not zero.
    let growth = u64::from(backoff.get()).checked_pow(ended.saturating_sub(1));
    let secs = growth
        .and_then(|growth| delay.checked_mul(growth))
        .unwrap_or(u64::MAX);
    Duration::from_secs(secs)
}

/// Whether an attempt that ended with this reason is followed by another one while the
/// step has an attempt left.
fn is_retried(reason: FailureReason) -> bool {
    match reason {
        FailureReason::ExitCode
        | FailureReason::Signal
        | FailureReason::Timeout
        | FailureReason::CheckFailed
        | FailureReason::StartFailed => true,
        FailureReason::Lost | FailureReason::Stopped => false,
    }
}

/// The retry decision for a step whose last attempt has just ended with a reason: the
/// moment at which its next attempt is due, or `None` when the step has failed for good.
///
/// The attempt is retried when its reason is a retried one and the number of attempts in
/// the state, this one included, is below `attempts` of the settings. The moment counts
/// from the end that the attempt names, not from any clock, and stops at `Timestamp::MAX`.
/// Nothing but the step state and the settings of the step enters.
pub(crate) fn retry_at(state: &StepState, settings: &StepSettings) -> Option<Timestamp> {
    let last = state.attempts.last()?;
    let ended_at = last.ended_at?;
    if !is_retried(last.reason?) {
        return None;
    }
    let had = u32::try_from(state.attempts.len()).unwrap_or(u32::MAX);
    if had >= settings.attempts.get() {
        return None;
    }
    let wait = retry_delay(settings.delay, settings.backoff, last.number);
    Some(ended_at.saturating_add(wait))
}
