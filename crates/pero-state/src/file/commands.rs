//! The places of the commands without a run: `<data root>/commands/<command id>`, each with
//! the step result and the log that the wrapper writes.
//!
//! This module writes no file. It creates two kinds of folder, `commands` and a place, each
//! alone and with the mode `0o700`, and the data root when it is missing. It removes exactly
//! one kind of entry: the tree at a parked name `.<command id>.removed` directly in
//! `commands`, where a place was moved by one rename. It removes no single file and no
//! empty folder, never the name of a place, never `commands` and never the data root.
//!
//! Every path is built by the layout module from the data root of the value and a command
//! id. A name that a listing gave is used only when a name function of the layout took it
//! as a place name or as a parked name, and then the path is built from the id it names.
//!
//! No link is followed below the data root: `commands` is looked at before anything is
//! created, listed, read, renamed or removed in it, a place and a parked name are looked at
//! before they are used, and the result file is read only after a look showed a regular
//! file. The removal of a tree follows no link. What lies between a look and the operation
//! after it is the stated limit of the rule (the documentation of `CommandStore`).
//!
//! Which places a value owns is kept in the value, as a set of command ids, and nowhere
//! else. It changes at two points: a creation that succeeded adds the id, and a removal
//! that returned `Ok` takes it away.

#[cfg(test)]
mod tests;

use std::num::NonZeroU32;

use pero_contracts::RunId;
use pero_contracts::state::{StateFile, StepResult};

use crate::command_store::{CommandFiles, CommandStore, CommandSweep};
use crate::error::{CommandError, ReadLogError};
use crate::log_store::{LOG_SCAN_LIMIT, LogRead};

use super::FileStore;
use super::blocking;
use super::io::{Created, Io, Kind};
use super::layout::{self, Layout};
use super::logs::{self, Ask, Search};

/// The attempt that the log of a place is read as: the caller hands the wrapper the
/// attempt 1.
const ATTEMPT: u32 = 1;

/// A look at `commands`: whether a folder is there. Something that is no folder, a link
/// included, ends the call.
fn commands_folder(io: &Io, layout: &Layout) -> Result<bool, CommandError> {
    let path = layout.commands_dir();
    match io.inspect(&path)? {
        None => Ok(false),
        Some(Kind::Folder) => Ok(true),
        Some(Kind::File | Kind::Other) => Err(CommandError::NotAFolder { path }),
    }
}

/// A look at the place of a command: whether a folder is there. Something that is no
/// folder, a link included, ends the call.
fn place_folder(io: &Io, layout: &Layout, command: &RunId) -> Result<bool, CommandError> {
    let path = layout.command_dir(command);
    match io.inspect(&path)? {
        None => Ok(false),
        Some(Kind::Folder) => Ok(true),
        Some(Kind::File | Kind::Other) => Err(CommandError::NotAFolder { path }),
    }
}

/// `create_command` after the check of the ownership: steps 2 to 4 of its order.
fn create(io: &Io, layout: &Layout, command: &RunId) -> Result<CommandFiles, CommandError> {
    // 2. The look at `commands`.
    if !commands_folder(io, layout)? {
        // 3. The data root with the folders above it, then `commands` alone. That the name
        //    exists by now is no failure: the second look says what has it.
        let commands = layout.commands_dir();
        io.create_folders(layout.root())?;
        io.create_private_folder(&commands)?;
        if !commands_folder(io, layout)? {
            return Err(CommandError::NotAFolder { path: commands });
        }
    }
    // 4. The place, alone. What has its name is not looked at.
    let dir = layout.command_dir(command);
    match io.create_private_folder(&dir)? {
        Created::New => {}
        Created::Existed => {
            return Err(CommandError::IdTaken {
                command: command.clone(),
                path: dir,
            });
        }
    }
    Ok(CommandFiles {
        dir,
        result_file: layout.command_result(command),
        log_file: layout.command_log(command),
    })
}

/// `command_result` after the check of the ownership: steps 2 to 8 of its order.
fn result(io: &Io, layout: &Layout, command: &RunId) -> Result<Option<StepResult>, CommandError> {
    if !commands_folder(io, layout)? || !place_folder(io, layout, command)? {
        return Ok(None);
    }
    let path = layout.command_result(command);
    match io.inspect(&path)? {
        None => return Ok(None),
        Some(Kind::File) => {}
        Some(Kind::Folder | Kind::Other) => return Err(CommandError::NotAFile { path }),
    }
    // Gone since the look: no result.
    let Some(bytes) = io.read(&path)? else {
        return Ok(None);
    };
    let result = match StepResult::from_json(&bytes) {
        Ok(result) => result,
        Err(source) => return Err(CommandError::Document { path, source }),
    };
    if result.run_id != *command {
        return Err(CommandError::Misplaced {
            path,
            found: result.run_id,
        });
    }
    Ok(Some(result))
}

/// `command_log` after the check of the ownership: the two looks and the read of the log,
/// by the reader of the step logs, as the log of an attempt that has ended.
fn log(
    io: &Io,
    layout: &Layout,
    command: &RunId,
    limit: Option<NonZeroU32>,
    max_bytes: Option<NonZeroU32>,
) -> Result<LogRead, CommandError> {
    let path = layout.command_log(command);
    if !commands_folder(io, layout)? || !place_folder(io, layout, command)? {
        return Err(ReadLogError::NoLog { path }.into());
    }
    let ask = Ask {
        attempt: ATTEMPT,
        ended: true,
        after: None,
        search: Search::None,
        limit,
        max_bytes,
    };
    Ok(logs::read(io, &path, &ask, LOG_SCAN_LIMIT)?)
}

/// Takes the place of a command away, after a look of the same call showed `commands` to be
/// a folder. `true` when a tree was removed, `false` when nothing was there to remove.
///
/// The parked name comes first: a folder there is what an earlier removal left, and
/// anything else there ends the call before the place is touched.
fn take_away(io: &Io, layout: &Layout, command: &RunId) -> Result<bool, CommandError> {
    let parked = layout.command_parked(command);
    // 1. What an earlier call left at the parked name.
    let mut removed = match io.inspect(&parked)? {
        None => false,
        Some(Kind::Folder) => remove_parked(io, &parked)?,
        Some(Kind::File | Kind::Other) => return Err(CommandError::NotAFolder { path: parked }),
    };
    // 2. The place.
    if !place_folder(io, layout, command)? {
        return Ok(removed);
    }
    // 3. The one step at which the place stops existing under its name.
    let dir = layout.command_dir(command);
    match io.rename_folder(&dir, &parked) {
        Ok(true) => {}
        // Nothing is at the place any more.
        Ok(false) => return Ok(removed),
        Err(source) => {
            return Err(CommandError::Park {
                from: dir,
                to: parked,
                source,
            });
        }
    }
    // 4. The tree. One that is gone already was removed by someone else.
    removed |= remove_parked(io, &parked)?;
    Ok(removed)
}

/// Removes the tree at a parked name, which the layout built from a command id. `false`
/// when nothing was there. It is the only removal of this module.
fn remove_parked(io: &Io, parked: &str) -> Result<bool, CommandError> {
    io.remove_folder_tree(parked)
        .map_err(|source| CommandError::RemoveFolder {
            path: parked.to_owned(),
            source,
        })
}

/// `remove_command` after the check of the ownership: the look at `commands`, and the place
/// taken away.
fn remove(io: &Io, layout: &Layout, command: &RunId) -> Result<bool, CommandError> {
    if !commands_folder(io, layout)? {
        return Ok(false);
    }
    take_away(io, layout, command)
}

/// Counts one removal that failed, and keeps the first failure.
fn went_past(sweep: &mut CommandSweep, error: CommandError) {
    sweep.failed = sweep.failed.saturating_add(1);
    if sweep.first_failure.is_none() {
        sweep.first_failure = Some(error);
    }
}

/// `sweep_commands`: the look, the one listing, and the removals. `owns` says whether the
/// value owns an id.
fn sweep(
    io: &Io,
    layout: &Layout,
    owns: impl Fn(&RunId) -> bool,
) -> Result<CommandSweep, CommandError> {
    let mut sweep = CommandSweep {
        removed: 0,
        in_use: 0,
        foreign: 0,
        failed: 0,
        first_failure: None,
    };
    // 1. The look.
    if !commands_folder(io, layout)? {
        return Ok(sweep);
    }
    // 2 and 3. The listing, with the kind of every entry itself, and the four groups. A
    //    name is kept only as the id that a name function of the layout read from it.
    let mut parked: Vec<RunId> = Vec::new();
    let mut leftover: Vec<RunId> = Vec::new();
    io.each_entry(&layout.commands_dir(), |name, kind| {
        if kind == Kind::Folder {
            if let Some(command) = layout::run_of_parked_name(name) {
                // A parked folder is no place any more, whoever owns its id.
                return parked.push(command);
            }
            if let Some(command) = layout::run_of_folder_name(name) {
                if owns(&command) {
                    sweep.in_use = sweep.in_use.saturating_add(1);
                } else {
                    leftover.push(command);
                }
                return;
            }
        }
        sweep.foreign = sweep.foreign.saturating_add(1);
    })?;
    // The byte order of the names: every id has the same length, so within a group it is
    // the order of the ids.
    parked.sort();
    leftover.sort();
    // 4. The parked folders.
    for command in &parked {
        match remove_parked(io, &layout.command_parked(command)) {
            Ok(true) => sweep.removed = sweep.removed.saturating_add(1),
            Ok(false) => {}
            Err(error) => went_past(&mut sweep, error),
        }
    }
    // 5. The leftover places.
    for command in &leftover {
        match take_away(io, layout, command) {
            Ok(true) => sweep.removed = sweep.removed.saturating_add(1),
            Ok(false) => {}
            Err(error) => went_past(&mut sweep, error),
        }
    }
    Ok(sweep)
}

impl FileStore {
    fn owns_command(&self, command: &RunId) -> bool {
        self.commands.borrow().contains(command)
    }

    /// The error of a method that works only for an id that the value owns.
    fn owned_command(&self, command: &RunId) -> Result<(), CommandError> {
        if self.owns_command(command) {
            Ok(())
        } else {
            Err(CommandError::NotOwned {
                command: command.clone(),
            })
        }
    }
}

/// Four methods do their work in place: their futures are ready at the first poll.
/// `command_log` checks the ownership in place and does all its file operations in one piece
/// of work that it hands to `blocking::off_thread`. No borrow of the set of the owned ids
/// lives longer than one statement.
impl CommandStore for FileStore {
    async fn create_command(&self, command: &RunId) -> Result<CommandFiles, CommandError> {
        // 1. An id that the value owns is taken, whatever is on disk.
        if self.owns_command(command) {
            return Err(CommandError::IdTaken {
                command: command.clone(),
                path: self.layout.command_dir(command),
            });
        }
        let files = create(&self.io, &self.layout, command)?;
        // 5.
        self.commands.borrow_mut().insert(command.clone());
        Ok(files)
    }

    async fn command_result(&self, command: &RunId) -> Result<Option<StepResult>, CommandError> {
        self.owned_command(command)?;
        result(&self.io, &self.layout, command)
    }

    async fn command_log(
        &self,
        command: &RunId,
        limit: Option<NonZeroU32>,
        max_bytes: Option<NonZeroU32>,
    ) -> Result<LogRead, CommandError> {
        self.owned_command(command)?;
        let layout = self.layout.clone();
        let command = command.clone();
        // Everything of the files, the two looks included, in one piece of work that owns
        // what it uses.
        blocking::off_thread(&self.io, move |io| {
            log(io, &layout, &command, limit, max_bytes)
        })
        .await
        .map_err(|source| CommandError::Log(ReadLogError::Worker { source }))?
    }

    async fn remove_command(&self, command: &RunId) -> Result<bool, CommandError> {
        self.owned_command(command)?;
        // An `Err` leaves the id owned, so that the same call can be made again.
        let removed = remove(&self.io, &self.layout, command)?;
        self.commands.borrow_mut().remove(command);
        Ok(removed)
    }

    async fn sweep_commands(&self) -> Result<CommandSweep, CommandError> {
        sweep(&self.io, &self.layout, |command| self.owns_command(command))
    }
}
