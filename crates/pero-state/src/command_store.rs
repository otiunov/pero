//! The interface for a command that belongs to no run, and the values that pass through it.

use std::num::NonZeroU32;

use pero_contracts::RunId;
use pero_contracts::state::StepResult;

use crate::error::CommandError;
use crate::log_store::LogRead;

/// The paths of the place of one command without a run. They are what the caller hands to
/// the wrapper; no other code builds a path of a place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandFiles {
    /// The folder of the place: `<data root>/commands/<command id>`.
    pub dir: String,
    /// `<dir>/result.json`: the result file for `pero_wrapper::StepStart::new`.
    pub result_file: String,
    /// `<dir>/output.log`: the log file for `pero_wrapper::StepStart::log_file`.
    pub log_file: String,
}

/// What one sweep did.
#[derive(Debug)]
pub struct CommandSweep {
    /// The folders that the sweep removed: parked folders, and places that the value does
    /// not own. It stops at `u32::MAX`, as the other three counters do.
    pub removed: u32,
    /// The places that the value owns, which the sweep left.
    pub in_use: u32,
    /// The entries of `commands` that are neither: left, and counted.
    pub foreign: u32,
    /// The removals that failed. The sweep went on after each.
    pub failed: u32,
    /// The first of those failures. `None` exactly when `failed` is 0.
    pub first_failure: Option<CommandError>,
}

/// The interface for a command that belongs to no run: the probe of a check and the
/// notification of the reload gate. Only the daemon calls it.
///
/// Every such command runs through the wrapper, which writes a step result and a log. A
/// place is the folder for these two files of one command, `<data root>/commands/<command
/// id>`, private to the user of the daemon. The store writes nothing into a place.
///
/// What a caller owes:
///
/// - The caller makes the id, at the moment it is about to start the command, from the time
///   of its clock and from new randomness (`RunId::new`), and hands the wrapper the same id
///   with the two paths of the answer. On `IdTaken` it makes a new id and tries again, a
///   few times at most. The paths go to the wrapper and to nobody else.
/// - The caller removes the place: when the wrapper has ended it calls `command_result`,
///   then `command_log` when it wants to quote the output, then `remove_command`, on every
///   path, also when the start or a read failed. After `CommandError::RemoveFolder` it
///   calls `remove_command` once more, which removes what the first call left.
/// - A store value owns a place from `create_command` until its `remove_command` returned
///   `Ok`, in memory and nowhere else. The three methods between them work only for an id
///   that the value owns, and a sweep leaves the places that its value owns.
/// - `sweep_commands` belongs to the start of the daemon, once, after the socket is bound
///   and before a call is accepted: a value that was just built owns nothing, so its sweep
///   removes every place that an earlier daemon process left. No other process calls it,
///   and no command of the cleanup does. One value serves the whole daemon.
///
/// No method goes through a symbolic link below the data root: `commands`, a place and a
/// parked name are looked at without following before anything is listed, read, renamed or
/// removed in them, a place is made by a creation that fails when anything has its name, a
/// file is read only after a look of the same call showed a regular file, and a tree is
/// removed by a removal that follows no link.
///
/// The limit of that rule: a look and the operation that follows it are two steps. When a
/// folder above the last part of a path (the data root, `commands`, or the place for one of
/// its files) is replaced by a link between the two, the system follows that link, and a
/// place is then made, a file read, or an entry with a place name renamed and removed where
/// the link leads. An entry at the last part that is replaced between the look and a read is
/// opened as what it has become. Only a process of the user of the daemon, or of the
/// administrator, can do that; a command that Pero runs is such a process.
///
/// `create_command`, `command_result`, `remove_command` and `sweep_commands` do their work
/// in place: their futures are ready at the first poll. `command_log` reads on a blocking
/// thread when it is called on a Tokio runtime.
pub trait CommandStore {
    /// Makes the place of the command `command` and gives its paths.
    ///
    /// The place is an empty folder with the mode `0o700`; `commands` is made with the same
    /// mode when it is missing, and the data root with the folders above it. A folder that
    /// exists keeps its mode. `IdTaken` when the value owns the id already or when anything
    /// has the name of the place, which is then not looked at and not changed.
    async fn create_command(&self, command: &RunId) -> Result<CommandFiles, CommandError>;

    /// The step result that the wrapper wrote into the place, or `None` when there is none.
    ///
    /// Only the id of the result is compared, with the id of the place: the step key and
    /// the attempt are for the caller to compare with what it gave the wrapper.
    async fn command_result(&self, command: &RunId) -> Result<Option<StepResult>, CommandError>;

    /// The last entries of the log that the wrapper wrote into the place.
    ///
    /// The answer is the one of `LogStore::read_log` for the same bytes as the log of the
    /// attempt 1 of a command that has ended, asked for its last entries with the same
    /// `limit` and `max_bytes`. A log that is missing is `ReadLogError::NoLog`.
    async fn command_log(
        &self,
        command: &RunId,
        limit: Option<NonZeroU32>,
        max_bytes: Option<NonZeroU32>,
    ) -> Result<LogRead, CommandError>;

    /// Removes the place with everything in it. `true` when this call removed a folder.
    ///
    /// The place is renamed to its parked name `.<command id>.removed` in `commands`, and
    /// the tree at that name is removed. A link in the place is removed as a link. After
    /// `Ok` the value does not own the id any more; after an `Err` it still does, and the
    /// same call can be made again.
    async fn remove_command(&self, command: &RunId) -> Result<bool, CommandError>;

    /// Removes what an earlier daemon process left: every parked folder and every place
    /// that this value does not own.
    ///
    /// It looks at `commands`, lists it once and removes; it reads no file. After the
    /// listing nothing ends the call: a removal that fails is counted, and the sweep goes
    /// on. It changes no ownership.
    async fn sweep_commands(&self) -> Result<CommandSweep, CommandError>;
}
