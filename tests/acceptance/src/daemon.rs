//! A `pero daemon` process of a test (H7 to H9, H11, H15).

use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;

use pero_platform::{Pid, Signal, SignalTarget};

use crate::child::HeldChild;
use crate::http::exchange;
use crate::sandbox::{Capture, Output};
use crate::wait::wait_for;

/// What a `Daemon` hands a signal to. It gets a target and a signal only for a child that the
/// `Daemon` still holds.
pub(crate) type Sender = Box<dyn Fn(SignalTarget, Signal) + Send>;

/// The sender of every `Daemon` that a `Sandbox` makes: it sends the signal and does not look
/// at the result. This is the only place of the harness that names `send_signal`.
pub(crate) fn system_sender() -> Sender {
    Box::new(|target, signal| {
        let _ = pero_platform::send_signal(target, signal);
    })
}

/// A `pero daemon` process that the harness started. The harness holds it until it has
/// collected it, and signals it only while it holds it.
pub struct Daemon {
    child: HeldChild,
    capture: Capture,
    socket: PathBuf,
    sender: Sender,
}

impl Daemon {
    /// Starts the command as a daemon, with this sender, and does not wait for it. The child
    /// leads a new process group whose id is its own process id: `std` makes the group in the
    /// child before the program is executed, and `spawn` returns only after that.
    pub(crate) fn start(
        mut command: Command,
        capture: Capture,
        socket: PathBuf,
        sender: Sender,
    ) -> Daemon {
        capture.attach(&mut command);
        command.process_group(0);
        let child = HeldChild::spawn(&mut command);
        Daemon {
            child,
            capture,
            socket,
            sender,
        }
    }

    /// The process id that `std` gave for the child. A test compares it and looks it up;
    /// it never signals it.
    pub fn pid(&self) -> u32 {
        self.child.pid()
    }

    /// Waits until the daemon has answered an HTTP request on the socket. Panics with the
    /// standard error of the daemon when it exits first.
    pub fn wait_ready(&mut self) {
        wait_for("the daemon to answer a request on its socket", || {
            if let Some(code) = self.child.collect_if_ended() {
                panic!(
                    "the daemon has ended before it answered a request, with {}; its standard error:\n{}",
                    shown(code),
                    self.capture.stderr()
                );
            }
            // A whole HTTP answer, whatever its status. A connection alone is not enough: the
            // system takes it from the moment of `bind`.
            exchange(&self.socket, "GET", "/", &[], b"")
                .ok()
                .map(|_| ())
        });
    }

    /// The standard error of the daemon so far.
    pub fn stderr(&self) -> String {
        self.capture.stderr()
    }

    /// Waits until the daemon has exited, and collects it. Sends no signal.
    pub fn wait_exit(mut self) -> Output {
        let code = wait_for("the daemon to exit", || self.child.collect_if_ended());
        self.capture.output(code)
    }

    /// Sends the termination signal to the daemon process, unless the harness has collected
    /// it already, and then waits as `wait_exit` does.
    pub fn terminate(self) -> Output {
        self.signal(SignalTarget::Process, Signal::Terminate);
        self.wait_exit()
    }

    /// The one function that passes a signal to the sender. It does nothing when the child is
    /// collected. The target is built from the id that `std` gave when the child was started,
    /// and from nothing else; between the look at the state and the sender no call is made
    /// that could collect the child.
    fn signal(&self, target: fn(Pid) -> SignalTarget, signal: Signal) {
        if !self.child.is_held() {
            return;
        }
        if let Ok(pid) = Pid::new(self.child.pid()) {
            (self.sender)(target(pid), signal);
        }
    }
}

/// Kills the daemon and its process group, unless the harness has collected it already.
impl Drop for Daemon {
    fn drop(&mut self) {
        if !self.child.is_held() {
            return;
        }
        // The group of a held daemon is the daemon alone (120): never a wrapper, never a step.
        self.signal(SignalTarget::Group, Signal::Kill);
        // `Child::kill` for the daemon itself, in case the signal for the group was not taken,
        // then `Child::wait`, which collects it. No result is looked at, so nothing panics.
        self.child.kill_and_collect();
    }
}

/// How a process ended, for a message.
fn shown(code: Option<i32>) -> String {
    match code {
        Some(code) => format!("the exit code {code}"),
        None => "no exit code".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    //! Test cases 44 to 46 of task 020-skeleton: the rule of H15, checked with a sender that
    //! only records. No signal is sent by the sender of these tests, so a harness that would
    //! signal a collected child fails here without anything being signalled.

    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::process::Command;
    use std::sync::{Arc, Mutex};

    use pero_platform::{Pid, Signal, SignalTarget, process_start};

    use super::{Daemon, Sender};
    use crate::sandbox::Sandbox;

    /// `rec` of the test cases: what the sender was given.
    type Record = Arc<Mutex<Vec<(SignalTarget, Signal)>>>;

    /// A sender that pushes the pair of target and signal to the record and sends nothing.
    fn recording_sender(record: &Record) -> Sender {
        let record = Arc::clone(record);
        Box::new(move |target, signal| record.lock().unwrap().push((target, signal)))
    }

    /// “A recording daemon of `command`”.
    fn recording_daemon(sandbox: &Sandbox, command: Command, record: &Record) -> Daemon {
        sandbox.spawn_daemon_with_sender(command, recording_sender(record))
    }

    /// A process that ends by itself with the code 0 and never listens.
    fn exits_at_once() -> Command {
        let mut command = Command::new("/bin/sh");
        command.args(["-c", "exit 0"]);
        command
    }

    fn recorded(record: &Record) -> Vec<(SignalTarget, Signal)> {
        record.lock().unwrap().clone()
    }

    #[test]
    fn case_44_terminate_sends_nothing_for_a_daemon_that_wait_ready_collected() {
        let sb = Sandbox::new();
        let rec = Record::default();
        let mut d = recording_daemon(&sb, exits_at_once(), &rec);

        // `wait_ready` finds that the process has ended, collects it and panics.
        let r = catch_unwind(AssertUnwindSafe(|| d.wait_ready()));
        assert!(r.is_err());

        // `terminate` returns the code that was collected; it and the drop of `d` at its end
        // send nothing.
        let out = d.terminate();
        assert_eq!(out.code, Some(0));
        assert!(recorded(&rec).is_empty(), "{:?}", recorded(&rec));
    }

    #[test]
    fn case_45_drop_sends_nothing_for_a_daemon_that_wait_ready_collected() {
        let sb = Sandbox::new();
        let rec = Record::default();
        let mut d = recording_daemon(&sb, exits_at_once(), &rec);

        let r = catch_unwind(AssertUnwindSafe(|| d.wait_ready()));
        assert!(r.is_err());

        drop(d);
        assert!(recorded(&rec).is_empty(), "{:?}", recorded(&rec));
    }

    #[test]
    fn case_46_drop_of_a_held_daemon_signals_its_group_and_ends_it() {
        let sb = Sandbox::new();
        let rec = Record::default();
        let mut d = recording_daemon(&sb, sb.command(&["daemon"]), &rec);
        d.wait_ready();
        let pid = Pid::new(d.pid()).unwrap();
        let start = process_start(pid).unwrap().unwrap();

        drop(d);

        // The signal for the group, built from the id that `std` gave. It was only recorded,
        // so it was the `Child::kill` of the drop that ended the daemon.
        assert_eq!(recorded(&rec), [(SignalTarget::Group(pid), Signal::Kill)]);
        // The process is gone, and the drop has waited for it.
        assert!(
            !matches!(process_start(pid), Ok(Some(now)) if now == start),
            "the daemon process {pid} is still running"
        );
    }
}
