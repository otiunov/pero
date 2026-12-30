//! The traits of the public types: case 69, and case 99 of 121-wrapper-logs.

use std::fmt::Debug;

use crate::{Launcher, LogFile, LogFileError, StartedStep, StepStart, Stopper};

fn debug_clone_send_sync<T: Debug + Clone + Send + Sync>() {}
fn debug_send<T: Debug + Send>() {}

/// Case 69 (section 4, Q6).
#[test]
fn the_public_types_keep_their_traits() {
    debug_clone_send_sync::<Launcher>();
    debug_send::<StartedStep>();
    debug_clone_send_sync::<Stopper>();
}

fn error_send_sync<T: std::error::Error + Send + Sync + 'static>() {}

/// Case 99 of 121-wrapper-logs (4, 4.5), and case 47 of 123-wrapper-log-cap (4.3): the
/// error with its third variant, and the file with its counts.
#[test]
fn the_types_of_the_log_keep_their_traits() {
    error_send_sync::<LogFileError>();
    debug_clone_send_sync::<StepStart>();
    debug_send::<LogFile>();
}
