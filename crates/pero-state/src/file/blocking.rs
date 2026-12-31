//! The one place of the crate that hands work to another thread. Beside the type of the
//! cause in `ListRunsError::Worker`, in `ReadLogError::Worker` and in `PruneError::Worker`,
//! it is the only code of the crate that names Tokio. The read of the log of a command
//! without a run comes through here too, and reports a task that did not finish as
//! `ReadLogError::Worker` inside `CommandError::Log`.

#[cfg(test)]
mod tests;

use tokio::runtime::Handle;
use tokio::task::JoinError;

use super::io::Io;

/// Runs `work` and gives what it returns.
///
/// On a Tokio runtime the work runs in one task that is started with `spawn_blocking` on
/// that runtime and waited for, with file operations of its own: the ones of a store value
/// stay on the thread of the store. Outside every runtime there is no thread to block: the
/// work runs in place, with the file operations `local`, and the future is ready at its
/// first poll.
///
/// The error is the one of a task that did not finish: it panicked, or the runtime is
/// shutting down. A future that is dropped leaves the task to end on its thread.
pub(crate) async fn off_thread<T, F>(local: &Io, work: F) -> Result<T, JoinError>
where
    T: Send + 'static,
    F: FnOnce(&Io) -> T + Send + 'static,
{
    match Handle::try_current() {
        Ok(runtime) => runtime.spawn_blocking(move || work(&Io::default())).await,
        Err(_) => Ok(work(local)),
    }
}
