//! The interface for the cleanup, and the values that pass through it.

use pero_contracts::Timestamp;
use pero_contracts::api::RunRef;
use pero_contracts::state::RunStatus;

use crate::error::{ListRunsError, PruneError, StorageError};
use crate::history_store::ForeignEntries;

/// The most runs that one answer of `old_runs` holds.
pub const OLD_RUNS_MAX: u32 = 1_000;

/// How long after its creation time a run folder without a usable run state is left alone.
///
/// It protects a run that the daemon is creating at this moment, whose folder is there and
/// whose marker is not yet. It is a margin of safety and no retention rule.
pub const PRUNE_GRACE: pero_contracts::Duration = pero_contracts::Duration::from_secs(3_600);

/// One page of the run folders is asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OldRunsQuery {
    /// Only runs after this address in the order of `old_runs`. It need not name a run.
    pub after: Option<RunRef>,
    /// The most runs wanted. 0 is taken as 1, more than `OLD_RUNS_MAX` as `OLD_RUNS_MAX`.
    pub limit: u32,
}

/// One page of the run folders of the data root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OldRuns {
    /// Run folders, the oldest first. Nothing is known of their state.
    pub runs: Vec<RunRef>,
    /// The last run of `runs`, present exactly when a run folder follows it.
    pub next: Option<RunRef>,
    /// What lies below `runs` and is not of the layout.
    pub foreign: ForeignEntries,
}

/// How a run stands for a cleanup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunStanding {
    /// Nothing is at the place of the run folder.
    Absent,
    /// The run has a marker. Nothing of it is ever removed.
    Marked,
    /// The run state is finished and there is no marker.
    Finished {
        /// The status of the run state.
        status: RunStatus,
        /// The start time, as the run state holds it.
        started_at: Timestamp,
        /// The end time, as the run state holds it.
        ended_at: Option<Timestamp>,
    },
    /// The run state is not finished and there is no marker.
    Unfinished {
        /// The status of the run state.
        status: RunStatus,
    },
    /// The run folder has no `run.json` and there is no marker.
    Leftover,
    /// `run.json` is not a valid run state and there is no marker. `path` is `run.json`.
    Damaged {
        /// The path of `run.json`.
        path: String,
    },
    /// Something is in the way that a cleanup never touches. `path` is that entry.
    Blocked {
        /// The entry that is in the way.
        path: String,
        /// What is wrong with it.
        reason: BlockReason,
    },
}

/// Why a cleanup does not touch a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlockReason {
    /// A link, a file or another entry lies where a folder belongs.
    NotAFolder,
    /// A folder, a link or another entry lies where `run.json` belongs.
    NotAFile,
    /// `run.json` has a format that this version of Pero does not read.
    NewerFormat,
    /// `run.json` is the run state of another run.
    Misplaced,
}

/// The weight of entries: how many there are, the lengths of the regular files among them,
/// and the space that all of them take on disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TreeSize {
    /// The sum of the lengths of the regular files, in bytes.
    pub bytes: u64,
    /// The space on disk, in bytes: 512 times the blocks that the system reports for every
    /// entry, folders and links included.
    pub on_disk: u64,
    /// The number of entries.
    pub entries: u64,
}

impl TreeSize {
    /// Adds another weight to this one. The sums stop at the largest `u64`.
    pub(crate) fn add(&mut self, other: TreeSize) {
        self.bytes = self.bytes.saturating_add(other.bytes);
        self.on_disk = self.on_disk.saturating_add(other.on_disk);
        self.entries = self.entries.saturating_add(other.entries);
    }
}

/// What `remove_run` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunRemoval {
    /// The run folder is gone. `standing` is what the run was; `freed` is its weight.
    Removed {
        /// How the run stood before it was removed.
        standing: RunStanding,
        /// The weight of the run folder, taken before the removal.
        freed: TreeSize,
    },
    /// Nothing was changed, because the run stands like this.
    Kept(RunStanding),
}

/// What `remove_run_logs` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogsRemoval {
    /// The logs of the run are gone. `freed` is their weight; it is zero when there were none.
    Removed {
        /// The weight of the files that were removed.
        freed: TreeSize,
    },
    /// Nothing was changed, because the run stands like this.
    Kept(RunStanding),
}

/// What `sweep_leftovers` did.
#[derive(Debug)]
pub struct Sweep {
    /// Parked folders that were removed.
    pub parked: u32,
    /// Temporary files of markers that were removed.
    pub temporary: u32,
    /// The weight of everything that was removed.
    pub freed: TreeSize,
    /// Refusals of the storage that the sweep went past.
    pub failed: u32,
    /// The first of them.
    pub first_failure: Option<PruneError>,
}

/// The interface for the cleanup: the only interface of the store that removes a run.
///
/// # For whom the store removes
///
/// `remove_run`, `remove_run_logs` and `sweep_leftovers` work only for the user that owns
/// the data root. Each of them compares the effective user of the process with the owner of
/// the data root before anything else and answers [`PruneError::NotOwner`] when the two
/// differ; the user root is refused like any other. So the cleanup never removes with a
/// right that the owner of the data root lacks. The three reading methods do not ask.
///
/// # What is never removed
///
/// A run that has a marker, a marker, a run that is not finished or is blocked, the folders
/// of the workflows and of the spaces, and everything outside `runs` and `active`. The
/// store takes no retention rule: it decides what is safe to remove, never what is old.
///
/// # Links, and the one limit
///
/// No method goes through a link that lies below the data root: every folder is looked at,
/// without following a link, before it is listed, and every file before it is removed. A
/// look and the operation after it are two steps, and every operation takes a path, whose
/// folders the system resolves through links. While the tree lies still, or changes only as
/// the daemon, the wrapper and the steps change it, nothing outside the data root is
/// listed, weighed, read, renamed or removed. A process that can write below the data root
/// and swaps a folder *above* the entry of an operation for a link, between the look and
/// the operation, can lead that operation into the folder the link leads to; a swap of the
/// entry itself cannot. The looks at `runs`, the space folder and the workflow folder are
/// repeated directly before the rename and before every tree removal, so the time between
/// them and the operation is a few system calls. For a file there are no repeated looks:
/// the time runs from the look or the listing that last showed the folder above it.
///
/// What is left is bounded by the rule on the owner, and only under two premises, which the
/// store does not check:
///
/// - the owner of the data root is the user the daemon runs as;
/// - the folders of the layout keep the modes the daemon gave them, so that nobody but
///   that user can write below the data root.
///
/// Under both, whoever can make such a swap has the rights of the owner of the data root
/// already, and the cleanup removes nothing that this user could not remove with a call of
/// its own. Where one of them fails, the bound does not hold. With a top folder that
/// another user made, a mount point or a folder made as root for example, the three
/// methods refuse the daemon's user and pass for that other user, and a process with the
/// rights of the daemon can then lead a removal that runs with the rights of that other
/// user. Whoever sets up the data root and whoever decides as which user the cleanup runs
/// has to keep the two premises.
///
/// The methods wait; the trait is used through generics and asks for no `Send`
/// (`CLAUDE.md`, "Interfaces that wait").
pub trait PruneStore {
    /// One page of the run folders of the data root, the oldest first.
    async fn old_runs(&self, query: &OldRunsQuery) -> Result<OldRuns, ListRunsError>;

    /// How the run stands for a cleanup. Changes nothing.
    async fn run_standing(&self, run: &RunRef) -> Result<RunStanding, StorageError>;

    /// Removes the folder of the run when the run may go at the time `now`.
    async fn remove_run(&self, run: &RunRef, now: Timestamp) -> Result<RunRemoval, PruneError>;

    /// Removes the step logs of the run when the run is finished.
    async fn remove_run_logs(&self, run: &RunRef) -> Result<LogsRemoval, PruneError>;

    /// Removes what a dead cleanup and a dead writer of a marker left, as of the time `now`.
    async fn sweep_leftovers(&self, now: Timestamp) -> Result<Sweep, PruneError>;

    /// The weight of everything below `runs`.
    async fn runs_size(&self) -> Result<TreeSize, PruneError>;
}
