//! The traits of the public types: case 69.

use std::fmt::Debug;

use crate::{Launcher, StartedStep, Stopper};

fn debug_clone_send_sync<T: Debug + Clone + Send + Sync>() {}
fn debug_send<T: Debug + Send>() {}

/// Case 69 (section 4, Q6).
#[test]
fn the_public_types_keep_their_traits() {
    debug_clone_send_sync::<Launcher>();
    debug_send::<StartedStep>();
    debug_clone_send_sync::<Stopper>();
}
