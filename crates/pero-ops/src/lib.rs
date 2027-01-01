//! Operations: `pero prune`, the built-in system space and `pero install`.
//!
//! # `pero prune`
//!
//! The cleanup is a short process of the same binary. It is no client of the API: it works
//! on the data root through `pero_state::PruneStore`, the one interface of the state store
//! that removes a run, and this crate knows nothing of the layout below the data root but
//! the name of the log file of the daemon. [`prune`] is the command; the binary turns
//! [`PruneArgs`] into [`PruneSettings`] and calls it with a [`PruneContext`].
//!
//! ## What a cleanup removes
//!
//! - What an earlier cleanup renamed and did not finish removing, and the temporary files
//!   of dead writers of markers: always, whatever the rules.
//! - With `keep_runs`: the folder of every finished run whose run id and whose end both lie
//!   at least that long ago, and every run folder without a usable run state whose run id
//!   does.
//! - With `keep_logs`: the step logs, `attempt-N.log`, of every finished run that is that
//!   old and does not fall under `keep_runs`.
//! - With the size rule: whole runs from the oldest, whatever their age, until what lies
//!   below `runs` is estimated to take no more than the rule. The size is measured once. A
//!   pass that meets a run of its listing that is gone leaves the rule to the cleanup that
//!   removes at the same time.
//!
//! With no rule set no run folder and no log is removed. Never removed, by any rule:
//! anything of a run that has a marker, a run that is not finished or is blocked, a young
//! run folder without a run state, the folders of the spaces and of the workflows, anything
//! below `workflows`, and every other entry at the top of the data root.
//!
//! ## For whom, and the three premises
//!
//! The cleanup works only for the user that owns the data root: [`prune`] compares the owner
//! with the user of its context before anything is touched, and the store asks the system
//! again at every removal. Before that, the data root must pass its checks: an absolute path
//! without `..` and control characters; not the root of the file system; an existing folder;
//! not the home folder of the caller, a folder above it or a folder below which the home
//! folder lies under its own names. The root of the file system and the home folder are
//! compared by device number and file number, not by name. The checks are a look at one
//! moment, and nothing proves that a folder is a data root of Pero.
//!
//! What a process that swaps folders during a call can lead the cleanup to is bounded by the
//! rights of the owner of the data root, under three premises that the code does not check
//! and that whoever sets up the data root has to keep:
//!
//! - the owner of the data root is the user the daemon runs as;
//! - nobody else can write below the data root;
//! - nobody else can write a folder above the data root: who can write there can put a link
//!   to another folder of the daemon's user in the place of the data root after the checks.
//!
//! ## The log of the daemon on macOS
//!
//! On macOS the standard error of the daemon goes to `daemon.log` at the top of the data
//! root ([`daemon_log_path`]). The daemon holds the file open, so the cleanup trims it in
//! place: above 16 MiB the last 4 MiB, from the beginning of a line, are copied to the head
//! of the file and the file is cut there. The trim needs a writer in append mode: such a
//! writer lands every later line at the new end, while a writer that is not in append mode
//! goes on at its old position and the bound does not hold. Lines written between the last
//! look of the trim and the cut are lost, each whole when the writer hands a line to the
//! system in one write. Two trims at once can damage the log, and nothing else. On Linux the
//! system keeps the log, and the cleanup looks at nothing.
//!
//! ## What the crate does not do
//!
//! It removes nothing itself, renames nothing and creates nothing: everything below the data
//! root that goes, goes through the store, and the built-in definition of the system space,
//! too, is written by the store. It reads no clock and no date of a file, starts
//! no process, sends no signal, uses no randomness, and neither logs nor prints: the report
//! goes to the writer that the command is given.
//!
//! # The system space
//!
//! The system space is the built-in, API-managed space named `pero_config::SYSTEM_SPACE`.
//! It holds one built-in workflow, [`PRUNE_WORKFLOW_NAME`], whose definition,
//! [`PRUNE_WORKFLOW_YAML`], is embedded in the binary: once a day, one run at a time, one
//! step that runs `pero prune --step` from the binary of the daemon.
//!
//! ## When the definition is written
//!
//! [`ensure_built_in`] writes the definition only when the store has no such workflow and
//! the check that the caller passes in finds nothing, with both the layer `file` and the
//! layer `environment` run. A version that is there is kept whatever its text is, also the
//! definition of an earlier binary, and the check is not called for it. What cannot be read
//! is not replaced, and a refused check writes nothing, not even a folder: the next start
//! tries again. The crate does not depend on the preflight part; the check is a function.
//!
//! ## The variables and the notifications of the space
//!
//! The step needs two variables of its space, and the daemon sets both: [`PERO_EXE_VAR`],
//! the path of the executable of the daemon, and [`DATA_ROOT_VAR`], the data root. The
//! retention rules that are set follow as the other pairs of [`step_vars`]. [`system_vars`]
//! gives these pairs and, after them, the `[vars]` of the main file, without the key
//! `PERO_EXE` and without every key that begins with `PRUNE_`: those names belong to the
//! daemon there, and the keys that are left out are returned.
//!
//! The system space has no secrets. [`system_notify`] takes, of a default notification list
//! of the main file, the commands that name no secret, and returns the places of the others.
//!
//! ## What the daemon does
//!
//! At its start the daemon calls [`system_vars`] once, [`system_notify`] once for each of
//! the two lists, builds the system space from the answers, and then calls
//! [`ensure_built_in`] with the preflight check of that space, before it accepts its first
//! connection. It logs what the three functions return; none of it refuses the start.

mod prune;
mod system;

pub use prune::{
    ByAge, BySize, CleanupError, DAEMON_LOG_FILE, DAEMON_LOG_KEEP_BYTES, DAEMON_LOG_MAX_BYTES,
    DATA_ROOT_VAR, DaemonLog, DaemonLogError, DaemonLogLimits, FailureError, KEEP_LOGS_VAR,
    KEEP_RUNS_VAR, KeptCounts, KeptRun, MAX_SIZE_MB_VAR, PruneArgs, PruneContext, PruneReport,
    PruneSettings, REPORT_NOTES_MAX, RootError, STEP_VAR_PREFIX, SettingsError, StepVarsError,
    StopError, Swept, daemon_log_path, prune, step_vars,
};
pub use system::{
    EnsureError, Ensured, Kept, PERO_EXE_VAR, PRUNE_WORKFLOW_NAME, PRUNE_WORKFLOW_YAML,
    SystemNotify, SystemVars, SystemVarsError, ensure_built_in, system_notify, system_vars,
};
