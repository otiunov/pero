//! A `pero wrapper` process that a test starts itself, without a daemon (task
//! 120-wrapper-run, its specification, section 7.3 and the statements WH1 to WH4).
//!
//! Rules for every task that uses it:
//!
//! - [`launcher`] is the only place of this crate and of the tests that names
//!   `Launcher::new`, and [`wait_wrapper`] the only one that names `StartedStep::wait`. A test
//!   starts a wrapper only through the launcher of its sandbox, and it never awaits the end of
//!   a wrapper itself.
//! - Neither function sends a signal, and this module holds no handle that could signal a
//!   wrapper: a `StartedStep` offers none (WH4). The rules H11 and H15 of 020-skeleton stay as
//!   they are: the wrapper process is a child of the test process that nothing has collected
//!   until [`wait_wrapper`] collects it.
//! - When a test fails, its `StartedStep` is dropped, which signals nothing and leaves the
//!   wrapper running. So every command of a test step ends by itself, and a wrapper that
//!   works ends with it.

use std::process::ExitStatus;
use std::str::FromStr;

use pero_platform::{Pid, ProcessStart, process_is_alive};
use pero_wrapper::{Launcher, StartedStep};

use crate::exe::pero_exe;
use crate::sandbox::Sandbox;
use crate::wait::wait_for;

/// The launcher of this sandbox: it starts `pero wrapper` from the executable under test,
/// on the test clock of the sandbox.
///
/// A wrapper that it starts gets an environment built from nothing, so nothing of the
/// environment of the test reaches it.
pub fn launcher(sandbox: &Sandbox) -> Launcher {
    let test_clock = sandbox.clock().path().as_os_str().to_os_string();
    Launcher::new(pero_exe(), Some(test_clock))
}

/// Waits, with the watchdog of `wait_for`, until the wrapper process of this step has
/// ended, then collects it and returns its exit status. Sends no signal.
///
/// The test holds the wrapper process as a child that nothing has collected, so its process
/// id can name no other process, and "not alive" can only mean that it has ended. The wait
/// for an ended child that follows returns its status.
pub async fn wait_wrapper(started: StartedStep) -> ExitStatus {
    let Some(process) = started.process() else {
        panic!(
            "the end of the wrapper process cannot be waited for: StartedStep::process() is None, so the start of the process is not known"
        );
    };
    let pid = match Pid::new(process.pid) {
        Ok(pid) => pid,
        Err(error) => panic!(
            "the id {} of the wrapper process is not a process id: {error}",
            process.pid
        ),
    };
    let start = match ProcessStart::from_str(&process.start) {
        Ok(start) => start,
        Err(error) => panic!(
            "the start {:?} of the wrapper process {pid} is not the start of a process: {error}",
            process.start
        ),
    };

    // An error of the look means "not yet".
    wait_for(&format!("the wrapper process {pid} to end"), || {
        matches!(process_is_alive(pid, &start), Ok(false)).then_some(())
    });

    match started.wait().await {
        Ok(status) => status,
        Err(error) => panic!("the wait for the wrapper process {pid} failed: {error:?}"),
    }
}
