//! Acceptance tests for Pero. Helpers shared by the tests live here; the tests
//! themselves live in `tests/` next to this folder. Developers do not edit
//! this crate.
//!
//! The library is the acceptance test harness of task 020-skeleton (its specification,
//! section 5.8 and the statements H1 to H15): a [`Sandbox`] with everything one daemon needs,
//! the [`Daemon`] it starts, the [`TestClock`] that gives every `pero` process its time,
//! [`wait_for`], [`http_request`], and [`StateDocs`] and [`tree`] to look at what a daemon
//! wrote.
//!
//! Rules for every task that uses it:
//!
//! - Start `pero` only through [`Sandbox`], and `pero wrapper` also through [`launcher`]. Wait
//!   only through [`wait_for`] and [`wait_wrapper`], or, in a test whose product code runs on
//!   the thread of the test, through [`within`] and [`poll_until`].
//! - No test sends a signal. The harness sends one only for a child process that it started
//!   and still holds (H11, H15); the module `child` holds that state and the module `daemon`
//!   the one function that sends.
//! - A later task puts its helpers into a file of its own in this folder and touches this
//!   file only by the lines that declare and export that file.
//!
//! A failure of a harness function is a panic with a message that names what failed.

mod child;
mod clock;
mod conversation;
mod daemon;
mod exe;
mod http;
mod piped;
mod prune;
mod sandbox;
mod served;
mod state;
mod ui;
mod wait;
mod within;
mod wrapper;

pub use clock::{TestClock, t0};
pub use conversation::Conversation;
pub use daemon::Daemon;
pub use http::{HttpAnswer, http_request};
pub use piped::{run_closed_stdout, run_piped};
pub use prune::{PruneCall, PruneSandbox, Pruned};
pub use sandbox::{CANARY_ENV, Output, STEP_PATH, Sandbox};
pub use served::Served;
pub use state::{StateDocs, tree};
pub use ui::{ServedUi, tcp_connect, tcp_request};
pub use wait::{POLL_PAUSE, WATCHDOG, wait_for};
pub use within::{poll_until, within};
pub use wrapper::{launcher, wait_wrapper};
