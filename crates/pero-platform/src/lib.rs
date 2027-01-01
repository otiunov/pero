//! The platform module of Pero: the differences between Linux and macOS, and the clocks.
//!
//! This crate is the one place of the workspace that calls the operating system beyond what
//! `std` and Tokio offer. Other crates ask it and get plain values: which system they run on
//! ([`Platform`]), the time ([`SystemClock`], [`FileClock`], [`clock_from_env`]), the identity
//! of a process and whether it is still alive ([`Pid`], [`ProcessStart`], [`process_start`],
//! [`process_is_alive`]), whether a process group still has members
//! ([`process_group_has_members`]), the two signals that stop a step ([`send_signal`]), the user behind
//! a user id ([`user_by_uid`], [`current_uid`]), the host name ([`host_name`]), a file
//! write through a temporary file and a rename ([`write_atomic`]), an open for reading that
//! never waits and hands out only a regular file ([`open_regular`]), a walk of a path that reads
//! every symbolic link itself, with the open behind it ([`open_walked`], [`walk_path`],
//! [`WalkedPath`], [`WalkError`]), one attempt to read many paths as they were together at one
//! moment ([`WalkAttempt`], [`Place`], [`Found`], [`Listing`], [`AttemptError`]), and a change
//! of the mode of a socket file that follows no symbolic link ([`set_socket_mode`]).
//!
//! `unsafe` and every choice by system live only in the private folder `src/sys/`. What that
//! folder gives to the rest of the crate is safe, and everything public is at the crate root.

#![deny(clippy::undocumented_unsafe_blocks)]

mod attempt;
mod clock;
mod fs;
mod group;
mod host;
mod mode;
mod open;
mod os;
mod process;
mod signal;
mod sys;
mod user;
mod walk;

pub use attempt::{AttemptError, Found, Listing, Place, WalkAttempt};
pub use clock::{ClockError, FileClock, SystemClock, TEST_CLOCK_ENV, clock_from_env};
pub use fs::{AtomicWriteError, write_atomic};
pub use group::{ProcessGroupError, process_group_has_members};
pub use host::{HostNameError, host_name};
pub use mode::{SocketModeError, set_socket_mode};
pub use open::{EntryKind, LastLink, OpenError, OpenedFile, open_regular};
pub use os::Platform;
pub use process::{
    Pid, PidError, ProcessError, ProcessStart, ProcessStartError, process_is_alive, process_start,
};
pub use signal::{Signal, SignalError, SignalOutcome, SignalTarget, send_signal};
pub use user::{User, UserError, current_uid, user_by_uid};
pub use walk::{WalkError, WalkedPath, open_walked, walk_path};
