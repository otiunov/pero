//! The command `prune` of the binary: what joins the arguments, the configuration and the
//! variables of the process to the cleanup of `pero-ops`.
//!
//! The binary removes nothing, creates nothing and writes no file for this command. It takes
//! the settings, builds the context and calls the cleanup once; what is removed is decided
//! there, behind its checks of the data root.
//!
//! The first three functions, `settings`, `home` and `context`, read nothing themselves: no
//! variable of the process, no clock and no argument. They are given values, so the unit
//! tests call them with values of their own.
//!
//! `run` is the one function of the crate that reads the variables of the process for this
//! command and the one that calls the cleanup. It is not compiled into a test build: a unit
//! test that reached it would be the bare command in the account of whoever runs the tests,
//! on that account's own data root. A test build has a function of the same name and
//! signature in its place, which reads nothing and refuses. The two share one name, so the
//! gate cannot be taken off the real one alone: the test build would not compile.

use std::ffi::OsString;
use std::path::Path;

use pero_contracts::Timestamp;

use crate::CommandError;

/// The settings of a cleanup: those of the step variables with `step`, those of the
/// configuration otherwise. `vars` are the variables of the process.
///
/// There is no fallback: with `step` nothing of the configuration is looked at, and without
/// it the step variables change nothing. A refusal of either side is the error.
pub(crate) fn settings(
    step: bool,
    config: Option<&Path>,
    vars: &[(OsString, OsString)],
) -> Result<pero_ops::PruneSettings, CommandError> {
    if step {
        return Ok(pero_ops::PruneSettings::from_step(vars.iter().cloned())?);
    }
    let environment = pero_config::Environment::new(vars.iter().cloned());
    let config = pero_config::Config::load(config, &environment)?;
    Ok(pero_ops::PruneSettings::from_config(&config))
}

/// The home folder that these variables name: the value of the last pair named `HOME`,
/// when it is valid UTF-8 and not empty.
pub(crate) fn home(vars: &[(OsString, OsString)]) -> Option<String> {
    let (_, value) = vars
        .iter()
        .rev()
        .find(|(name, _)| name.as_encoded_bytes() == b"HOME")?;
    let value = value.to_str()?;
    if value.is_empty() {
        None
    } else {
        Some(value.to_owned())
    }
}

/// What the binary knows and the cleanup must not read itself.
pub(crate) fn context(now: Timestamp, home: Option<String>) -> pero_ops::PruneContext {
    pero_ops::PruneContext {
        now,
        platform: pero_platform::Platform::current(),
        user: pero_platform::current_uid(),
        home,
        daemon_log: pero_ops::DaemonLogLimits::default(),
    }
}

/// Runs the command: the variables of the process, the settings, the context, the cleanup.
/// It is not compiled into a test build: it is the one function that reads the variables
/// of the process and calls the cleanup, and a unit test must not be able to reach it.
///
/// The report goes to the locked standard output with no buffer in front of it, so the
/// cleanup stops at the first line it cannot write. The report that comes back is dropped:
/// it is on standard output already.
#[cfg(not(test))]
pub(crate) async fn run(
    args: pero_ops::PruneArgs,
    config: Option<&Path>,
    now: Timestamp,
) -> Result<(), CommandError> {
    let vars: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    let settings = settings(args.step, config, &vars)?;
    let context = context(now, home(&vars));
    let mut out = std::io::stdout().lock();
    pero_ops::prune(&settings, &context, &mut out).await?;
    Ok(())
}

/// What stands in the place of `run` in a test build. It reads nothing and refuses.
#[cfg(test)]
pub(crate) async fn run(
    _args: pero_ops::PruneArgs,
    _config: Option<&Path>,
    _now: Timestamp,
) -> Result<(), CommandError> {
    Err(CommandError::TestBuild)
}
