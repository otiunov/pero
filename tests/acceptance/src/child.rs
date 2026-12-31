//! A child process of a test and whether the harness still holds it (H15).
//!
//! Every child that the harness starts for a test is in one of two states. It is *held* from
//! the moment `spawn` returns. It is *collected* from the moment a call of `Child::try_wait`
//! or `Child::wait` on it returns, with a status or with an error, and it never becomes held
//! again. While a child is held, the system keeps its process id and gives it to no other
//! process and to no other process group. Once it is collected the id is free and may name
//! anything of the user's account, so **a signal is sent for a child only while it is held**.
//!
//! This module is the only place of the harness that calls `try_wait`, `wait` and
//! `Child::kill`, and each call of the first two writes the state in the statement that makes
//! the call. It installs no signal handler and changes no signal disposition.

use std::process::{Child, Command};

/// The two states of a child. `Collected` keeps the exit code: `None` when a signal ended the
/// process or when the wait ended with an error.
#[derive(Debug, Clone, Copy)]
enum State {
    Held,
    Collected(Option<i32>),
}

/// A child process that the harness started, with its state.
pub(crate) struct HeldChild {
    child: Child,
    /// `Child::id()` of the child, read once when it was started.
    pid: u32,
    state: State,
}

impl HeldChild {
    /// Starts the command. The child is held from here on.
    pub(crate) fn spawn(command: &mut Command) -> HeldChild {
        if crate::prune::is_cleanup(command) {
            panic!("the harness starts pero prune only through PruneSandbox: {command:?}");
        }
        HeldChild::start(command)
    }

    /// Starts a command of `pero prune` whose call has passed the checks of `PruneSandbox`.
    pub(crate) fn spawn_checked(
        command: &mut Command,
        _checked: &crate::prune::Checked,
    ) -> HeldChild {
        HeldChild::start(command)
    }

    /// Starts the command. The child is held from here on.
    fn start(command: &mut Command) -> HeldChild {
        let child = match command.spawn() {
            Ok(child) => child,
            Err(error) => panic!(
                "cannot start {}: {error}",
                command.get_program().to_string_lossy()
            ),
        };
        let pid = child.id();
        HeldChild {
            child,
            pid,
            state: State::Held,
        }
    }

    /// The process id that `std` gave for the child when it was started.
    pub(crate) fn pid(&self) -> u32 {
        self.pid
    }

    /// Whether the harness still holds the child. Makes no call that could collect it.
    pub(crate) fn is_held(&self) -> bool {
        matches!(self.state, State::Held)
    }

    /// One poll: collects the child if it has ended. Returns the exit code of a collected
    /// child, in an outer `Some`, and `None` for a child that is still held. For a child that
    /// is collected already nothing is called.
    pub(crate) fn collect_if_ended(&mut self) -> Option<Option<i32>> {
        if self.is_held() {
            // An error counts as collected: the harness then no longer knows that the id is
            // still the child's.
            self.state = match self.child.try_wait() {
                Ok(None) => State::Held,
                Ok(Some(status)) => State::Collected(status.code()),
                Err(_) => State::Collected(None),
            };
        }
        match self.state {
            State::Held => None,
            State::Collected(code) => Some(code),
        }
    }

    /// Ends a held child with `Child::kill`, which signals that one process, and collects it
    /// with `Child::wait`. Does nothing for a child that is collected already. Never panics:
    /// the result of the kill is not looked at, and an error of the wait counts as collected.
    pub(crate) fn kill_and_collect(&mut self) {
        if self.is_held() {
            let _ = self.child.kill();
            self.state = match self.child.wait() {
                Ok(status) => State::Collected(status.code()),
                Err(_) => State::Collected(None),
            };
        }
    }
}
