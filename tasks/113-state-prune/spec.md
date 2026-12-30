# 113-state-prune: specification

Design pass 1, iteration 2; `notes.md`, “Design 2”, lists what changed after design review 1. Board line: “Removal of run folders and logs behind the state store interface, for `pero prune`, which runs as a second process beside the daemon. It inherits findings 4 and 5 of 110 design review 1: temporary files of a dead process in `active` and in leftover run folders; `take_run` is not a read, and a second process never calls it.” Part: State store, crate `pero-state`. Depends on 110, 111 and 114; 112 is merged too. `230-ops-prune` depends on this task.

## 1. Scope

In scope, all in `crates/pero-state/`:

- One more interface on `FileStore`, `PruneStore`, beside `RunStore`, `WorkflowStore`, `HistoryStore` and `LogStore`:
  - the run folders of the whole data root, the oldest first, in pages (`old_runs`);
  - how one run stands for a cleanup: active, finished, left by an interrupted creation, damaged, or not to be touched (`run_standing`);
  - the removal of one run folder (`remove_run`);
  - the removal of the step logs of one run (`remove_run_logs`);
  - the removal of what a dead cleanup or a dead writer left behind (`sweep_leftovers`);
  - the size of everything below `runs` (`runs_size`).
- The rules that make these safe beside a running daemon, without a lock: what is never removed, the order of the steps of one removal, and what every reader of 110, 111, 112 and 114 sees when the cleanup dies at any point.
- The rule on links for the cleanup, and the section “Removal safety” for the code and for every test.
- Who may remove: the user that owns the data root, and no other (D21).

Out of scope:

- **230-ops-prune** (`pero-ops`): the retention rules `keep_logs`, `keep_runs` and `max_size_mb` (130, D13) and what each deletes; which time of a run a rule compares; the order of the rules; the command `pero prune`, its arguments, its output and its exit codes; the report of what a cleanup freed; the log file of the daemon on macOS. Section 12 says what 230 gets.
- **231**: the system space and the built-in workflow that runs `pero prune`.
- Any removal below `workflows`: accepted copies, records, the paused state, the last interval and the audit trail (111 owns them; assumption A1).
- Bringing the methods of 110, 111 and 112 to the rule on links: proposed as `116-state-links` (section 12).
- Doing the rename and the removals relative to an opened folder, so that a folder that is swapped during a call cannot lead outside the data root: that needs a function of `pero-platform`, and is proposed only for the case that the person wants another user than the owner to run the cleanup (section 12; A16).
- The archive, backup and other storages (`docs/later.md`): nothing is built; D17 says why the interface does not stand in their way.
- A change of the layout: run folders stay where 110 put them (D18).
- A change of `pero-contracts`: none is needed.

## 2. Decisions

Each names what it follows from. “Concept” is `docs/concept.md`; a rule in quotes is from `CLAUDE.md`.

- **D1. One trait, `PruneStore`, used through generics, with typed errors.** Reason: “All state access goes through the state store interface”; “Interfaces that wait”; “Errors”. The cleanup of 230 bounds its code by `S: PruneStore` alone, so no method of `RunStore` is reachable from it. That closes finding 5 of 110 design review 1: `take_run` removes a marker and is not a read, and the cleanup has no way to call it.
- **D2. The store decides what is safe, never what is old.** It takes no retention rule and no length of time from the configuration. Its one constant of time, `PRUNE_GRACE`, protects a run that the daemon is creating (D7) and is no retention. Reason: the board line of 230 owns the retention rules; concept, “Cleanup and retention”.
- **D3. A run is named by its address, `RunRef`, and the candidates come from the names of the folders alone.** `old_runs` reads no file; the state of a run is read when 230 asks for its standing or its removal. Reason: “no whole-history read”; the lightness budget. A listing that read every run state would read the history once a night.
- **D4. The oldest first, over the whole data root, with no scope.** Retention is one set of rules for the whole daemon (130, D13), and every rule works from the old end. The order is by run id, then space, then workflow, all rising; a run id starts with its creation time (“Everything inside is UTC”).
- **D5. A run with a marker is never removed, and the marker is the only sign that is asked.** The cleanup looks at the marker before it reads the run state and once more after it, whatever the state says. It does not ask whether the processes of a run are alive, sends no signal and reads no process table. Reason: concept, “Cleanup never touches active runs” and “Process tracking”. The marker is the daemon’s own statement that a run is not over: it is written once, before `run.json` (110, N5), the daemon removes it only after it wrote a finished state (110, W4), and a finished state is the last write of a run (111, D9). So when a run state was read and no marker is there afterwards, there will never be one again, and a second process needs neither a lock nor a liveness check to know that the run is over.
- **D6. The cleanup never writes or removes a marker and never calls `take_run`.** A marker without a run is removed by the daemon with `take_run`; a second process cannot tell it from a `create_run` that is under way (114, design review 1, finding 2; design review 2, finding 9). An old temporary file of a marker is no marker and is removed (D9).
- **D7. What an interrupted creation left is recognised by the age of its run id against a `now` argument.** `create_run` makes the run folder, then the marker, and writes `run.json` last (110, N5). A folder without `run.json` and without a marker is either that creation one moment before its marker, or what a death of the daemon left (110, K1). The cleanup removes it only when the creation time in its run id lies at least `PRUNE_GRACE`, one hour, before `now`. Reason: no lock (“No locks”), and time only from the caller (“a function that only needs the current time takes a `Timestamp` argument”). A run id is made from the clock when the run is created, and the daemon and `pero prune` read the same clock, the test clock included. The value of the constant is assumption A6. The decision rests on a rule that the run engine keeps and that section 12 notes for it: a run id is made from the clock at the moment `create_run` is called.
- **D8. The removal of a run is one rename, then the removal of the renamed folder.** The run folder gets the *parked name* `.<run id>.removed` in its own workflow folder. Every reader of the merged stores passes over a name that starts with a dot or finds nothing at the path of the run, so the rename is the one step at which the run stops existing, and a death of the cleanup at any later point leaves only a folder that no reader sees (section 9; 114, section 12, note for 113). The prototype confirmed it against every reading method (`notes.md`).
- **D9. A temporary file is a leftover by the age of the run id in its name, never by a file date.** In `active`, a file `.<marker name>.tmp` whose run id is older than the grace period is removed: a marker is written once, when its run is created. That answers finding 4 of 110 design review 1 without a lock and without a clock. Temporary files inside a run folder go with the folder; a temporary log goes with the logs. They are not swept on their own (A12).
- **D10. A log is removed as a whole file, and only of a finished run.** Reason: 112, N12; 015, F7.5. State files, step results and output folders are not logs and stay.
- **D11. The cleanup goes through no link that lies below the data root.** It looks, without following, at every folder it descends into and at every file it removes, lists only what a look showed to be a real folder, and removes a link inside a removed run folder as a link. A link in the place of a folder makes a run *blocked* or an entry foreign. Reason: 111, code review 1, finding 1; 114, D11. The data root itself is taken as given (110, F2). A look and the operation after it are two steps, and the standard library of the pinned toolchain has no stable call that works relative to an opened folder: PK5 says what a folder that is swapped in between can do and against whom the promise holds, and D21 bounds it. The rule for the whole crate is assumption A5.
- **D12. Foreign entries are counted, never removed.** What is not of the layout below `runs` is reported as 114 reports it (`ForeignEntries`), and no name that the cleanup does not recognise is ever removed: recognised are a run id, the parked name, a log name and the temporary names of a marker and of a log.
- **D13. No mode is changed.** A folder that the cleanup may not write to makes a removal fail; the store reports the path and repairs nothing (110, K5: “the store repairs nothing”). Assumption A4.
- **D14. Everything that walks or removes a tree runs on a blocking thread; the standing of one run runs in place.** Reason: “Work that blocks for long … goes to `tokio::task::spawn_blocking`; reading and writing small state files is done in place”.
- **D15. Every removal answers what it freed, and the store leaves no trace of a removed run.** “Every cleanup is visible in history: when it ran and how much space it freed” (concept): the cleanup is a run of the workflow `system/prune`, its history is the run list of that workflow, and its step log holds what the command prints. So the trace is 230’s; 113 returns the numbers. No tombstone and no record is written (A11).
- **D16. The weight of a tree is three numbers: its entries, the lengths of its regular files, and the space it takes on disk.** The space is what the system reports as the blocks of every entry, folders and links included, in bytes. Reason: the concept asks for “a maximum size on disk” and for “how much space it freed”, and in a data root of small runs the lengths are many times less than that (design review 1, finding 2: one run folder with 1 184 bytes of length takes 20 480 bytes on APFS). The entries and the lengths stay beside the space because they are exact and the same on every file system, which the space is not (A9). The blocks are read with `std::os::unix::fs::MetadataExt`, which is `std` on both systems: no dependency and no platform code (“Platform module” reserves calls beyond `std` and Tokio; the crate already uses `std::os::unix::fs::FileExt`).
- **D17. Compatible with the later waves.** The archive compacts a finished run before it is deleted: it reads the run through the reading methods of 110 and then calls `remove_run`. Backup copies finished runs, which never change until they go as a whole. Another storage implements the same trait: the interface names runs and sizes and no path.
- **D18. The layout is not changed, and the removal does not make a later grouping of run folders by month harder** (114, design review 1, A1). The interface names runs by `RunRef`; only the private layout module and the walks would gain a level, and the parked name lies in whatever folder holds the run folders.
- **D19. `StorageError` keeps its six variants.** A frozen helper of 110 matches it without a wildcard. The rename and the tree removal get variants of the new `PruneError`.
- **D20. Two cleanups at once are not supported and do no harm to what is kept.** Nothing detects them. One of them may get an error or `Kept(Absent)` for a run that the other removed first, and both may count the same removal in what they freed. Nothing is removed that one cleanup alone would keep (A13).
- **D21. Only the owner of the data root removes.** The three methods that remove compare the effective user of the process with the owner of the data root before anything else, and refuse with `NotOwner` when they differ; the user root is no exception. Reason: “The daemon writes only into the data root”, and design review 1, finding 1 (a). Whoever can swap a folder below the data root can write there, and whoever can write there already has the rights of the user of the daemon: every step is such a process, and such a process can replace the accepted copy of a workflow and its record, after which the daemon runs a command of its choice. With this rule the cleanup has no right that such a process lacks, so a swap gains nobody anything: whatever the cleanup could be led to remove, the one who made the swap can remove with a call of its own. The current user comes from `pero_platform::current_uid`, which the crate may call as it calls `write_atomic`; the owner is read with `std::os::unix::fs::MetadataExt`. Whether another user should be able to run the cleanup is assumption A16, for the person.
- **D22. The store does not look for runs that a rerun reuses.** A step of a run with a marker can name an earlier run in `reused_from`, and its output then lies in the step folder of that earlier run (012; concept, “Rerun from a step”). The earlier run is finished and has no marker, so it is removed when 230 asks, also while the later run works. The data root does say which runs are in use that way: the step states of the runs that have a marker name them. Reading them is left out as the simplest decision that the concept allows; the consequence and the three choices are assumption A10, for the person.

## 3. Changes outside the crate

None. No contract changes, no dependency is added, and `tests/acceptance/Cargo.toml` needs no line for the new target. `pero-state` already depends on `pero-platform`.

**Sentences of merged specifications that change.** No statement of section 7 of 110, 111, 112 or 114 changes, and no frozen test. Three descriptive passages read differently from the merge of 113 on. The specifications of 110 and 112 get no mark of their own, as 114 and 112 left none; this section is the record.

1. The crate documentation in `src/lib.rs` (110, L1, as 112 last worded it). Today: “The removal of runs is a task of its own.” From the merge of 113: “[`PruneStore`] is the interface for the cleanup: the runs with the oldest first, how one run stands, the removal of one run folder, of the logs of one run and of what a dead cleanup or a dead writer left, and the size of everything below `runs`. It is the only interface that removes a run, it never removes a run that has a marker, and it removes only for the user that owns the data root.” In the paragraph on threads, “with two exceptions” becomes “with three exceptions”, and the third is added: “and every method of the cleanup but `run_standing` does its work on a blocking thread when it is called on a Tokio runtime”.
2. L2 of 110, as 112 restates it in its section 4, in two of its sentences. Today: “The crate has no `unsafe`, no `cfg(target_os)` and no call to the operating system beyond `std::fs` and `pero_platform::write_atomic`.” From the merge of 113: “… beyond `std::fs`, `pero_platform::write_atomic` and `pero_platform::current_uid`. The cleanup reads the owner and the blocks of an entry with `std::os::unix::fs::MetadataExt`: that is the standard library’s reading of what `std::fs` returned and counts as `std::fs` for this rule, as `FileExt` does.” And today: “The crate uses Tokio in the one private function `blocking::off_thread` and in the type of the field `source` of two errors, `ListRunsError::Worker` and `ReadLogError::Worker`, and for nothing else.” From the merge of 113: “… of three errors, `ListRunsError::Worker`, `ReadLogError::Worker` and `PruneError::Worker`, and for nothing else.” The comment at the head of `src/file/blocking.rs` names the third field. The rest of L2 holds as written: `std::fs::rename` and `std::fs::remove_dir_all` are `std::fs`.
3. L4 of 110, as 112 extends it in its section 4. Today: “Every file operation of the store goes through a private helper of `src/file/io.rs`. The task adds two: *open*, … and *read at*, …. … A failure of the switch is reported as the system’s: `StorageError::Read` with the path of the file, for both.” From the merge of 113, added after these sentences: “113 adds five: *rename*, *remove tree*, *weigh*, *look with length* and *owner*. Each call of one of them is one file operation for the count and for the failure switch, also when it walks a tree. A failure of the switch is reported as the system’s: `PruneError::Park` for the rename, `PruneError::RemoveFolder` for the tree removal, and `StorageError::Inspect` with the path of the call for the other three. Under `cfg(test)`, and only there, an `Io` can also be told which user id it answers as the user of the process.” Section 4 says what each helper does.

G5 of 110, “The only thing it ever removes is a marker; it never removes a run folder or anything in one”, speaks of `RunStore`, as GN10 of 111 already reads it. Statement PN7 is the one for `PruneStore`. The last sentence of note 4 of section 12 of 114, “A cleanup never writes or removes anything in `active`”, was corrected by design review 2 of 114, finding 9: the rule is about markers (D6, D9).

## 4. The crate

The task owns `crates/pero-state/`. Section 11 lists the files.

New, all private but the names of section 5:

- `src/prune_store.rs`: the trait and the values of section 5.
- `src/file/prune.rs`, with `src/file/prune/tests.rs`: the implementation and its unit tests.
- `src/error.rs` gets `PruneError`.
- `src/file/layout.rs` gets the names of section 7.
- `src/file/io.rs` gets five helpers.

The rules L1, L3 and L5 of 110 hold for the new code as written; L2 reads as section 3 says. **L4, as this task extends it:** every file operation of the cleanup goes through a private helper of `src/file/io.rs`. The task adds five:

- *rename*: gives a folder another name with `std::fs::rename`, and says when nothing was at the old name;
- *remove tree*: removes a folder and everything below it with `std::fs::remove_dir_all`, which follows no link, and says when nothing was at the path;
- *weigh*: the weight (section 7) of the entry at a path, following no link and taking every name as the system gives it, or that nothing is there;
- *look with length*: what a look says, and for a regular file its length and its blocks;
- *owner*: the user id of the owner of what is at a path, following links at it, or that nothing is there. It is asked of the data root alone.

Each call of a helper is one file operation for the count and for the failure switch, also when it walks a tree. A failure of the switch is reported as the system’s: for the rename `PruneError::Park`, for the tree removal `PruneError::RemoveFolder`, for the other three `StorageError::Inspect` with the path of the call. The user of the process is `pero_platform::current_uid()`, asked through one private function of the same module; it is no file operation. Under `cfg(test)`, and only there, an `Io` can be told to answer another user id there. Nothing of the switch or of that answer exists in a build without `cfg(test)`.

No other code of the crate renames or removes a folder, and the cleanup calls no method of `RunStore`, `WorkflowStore`, `HistoryStore` or `LogStore`. It may use private items of the listing of 114 as they are; the selection of 114 is bound to the order of the run list, so the cleanup has its own. The documentation of `PruneStore` in `src/prune_store.rs` says for whom the store removes (PG7) and names the limit of PK5. The documentation of `PruneStore` in `src/prune_store.rs` says for whom the store removes (PG7) and names the limit of PK5.

## 5. Interface

All names are exported from the crate root. `RunRef` is `pero_contracts::api::RunRef`; `RunStatus` is `pero_contracts::state::RunStatus`; `Timestamp` and `Duration` are those of `pero_contracts`; `ForeignEntries`, `ListRunsError` and `StorageError` are those of this crate.

### 5.1 Values

```rust
/// The most runs that one answer of `old_runs` holds.
pub const OLD_RUNS_MAX: u32 = 1_000;

/// How long after its creation time a run folder without a usable run state is left alone.
pub const PRUNE_GRACE: pero_contracts::Duration = pero_contracts::Duration::from_secs(3_600);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OldRunsQuery {
    /// Only runs after this address in the order of `old_runs`. It need not name a run.
    pub after: Option<RunRef>,
    /// The most runs wanted. 0 is taken as 1, more than `OLD_RUNS_MAX` as `OLD_RUNS_MAX`.
    pub limit: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OldRuns {
    /// Run folders, the oldest first. Nothing is known of their state.
    pub runs: Vec<RunRef>,
    /// The last run of `runs`, present exactly when a run folder follows it.
    pub next: Option<RunRef>,
    /// What lies below `runs` and is not of the layout.
    pub foreign: ForeignEntries,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunStanding {
    /// Nothing is at the place of the run folder.
    Absent,
    /// The run has a marker. Nothing of it is ever removed.
    Marked,
    /// The run state is finished and there is no marker.
    Finished {
        status: RunStatus,
        started_at: Timestamp,
        ended_at: Option<Timestamp>,
    },
    /// The run state is not finished and there is no marker.
    Unfinished { status: RunStatus },
    /// The run folder has no `run.json` and there is no marker.
    Leftover,
    /// `run.json` is not a valid run state and there is no marker. `path` is `run.json`.
    Damaged { path: String },
    /// Something is in the way that a cleanup never touches. `path` is that entry.
    Blocked { path: String, reason: BlockReason },
}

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunRemoval {
    /// The run folder is gone. `standing` is what the run was; `freed` is its weight.
    Removed { standing: RunStanding, freed: TreeSize },
    /// Nothing was changed, because the run stands like this.
    Kept(RunStanding),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogsRemoval {
    /// The logs of the run are gone. `freed` is their weight; it is zero when there were none.
    Removed { freed: TreeSize },
    /// Nothing was changed, because the run stands like this.
    Kept(RunStanding),
}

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
```

### 5.2 The interface for the cleanup

```rust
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

impl PruneStore for FileStore { /* … */ }
```

### 5.3 Errors

```rust
#[derive(Debug, thiserror::Error)]
pub enum PruneError {
    #[error("the data root {path} belongs to the user {owner}, and the cleanup runs as the user {user}")]
    NotOwner { path: String, owner: u32, user: u32 },

    #[error("the entry {path} is not a folder")]
    NotAFolder { path: String },

    #[error("cannot move the folder {from} to {to}")]
    Park {
        from: String,
        to: String,
        #[source]
        source: std::io::Error,
    },

    #[error("cannot remove the folder {path}")]
    RemoveFolder {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("the cleanup did not finish")]
    Worker {
        #[source]
        source: tokio::task::JoinError,
    },

    #[error(transparent)]
    Storage(#[from] StorageError),
}
```

`old_runs` returns `ListRunsError` of 114 as it is: `NotAFolder`, `Worker` and `Storage`. `run_standing` returns `StorageError`. No error enum of 110, 111, 112 or 114 gets a variant.

## 6. Removal safety

The product code of this task removes files. This section is for the code, for the prototype of the design, and for every test of this task: the acceptance tests, the unit tests, and anything the reviewers or the integration tester run.

### The code

- S1. The cleanup renames and removes only paths that the layout module builds from the data root of the store, from a space name, a workflow name, a run id and a step key that their contract types accepted, and from names that a listing of such a path returned. No path comes from the content of a file: the cleanup reads only `run.json`, and uses of it only the status, the two times and the three names that it compares with the address.
- S2. A rename gives a run folder the parked name in the same workflow folder, and nothing else is renamed.
- S3. A tree is removed only at a parked name directly inside a workflow folder below `runs`: by `remove_run` after its own rename, and by `sweep_leftovers` after a look showed a real folder.
- S4. A single file is removed only when it is a regular file with a log name or a temporary log name directly inside a step folder of a finished run, or a regular file with the temporary name of a marker directly inside `active`, older than the grace period.
- S5. Nothing else is removed, nothing is written, no folder is created, and no mode, owner or date is changed. A data root that does not exist is not created.
- S6. The cleanup goes through no link that lies below the data root (PK1 to PK4). Nothing outside the data root is listed, weighed, read, renamed or removed by it, with the one limit that PK5 names, a folder that is swapped for a link during a call, and that S8 bounds.
- S7. The cleanup sends no signal, starts no process, reads no process table and reads no clock.
- S8. The three methods that remove do nothing for a user that is not the owner of the data root (PG7). So the cleanup never removes with a right that the owner of the data root lacks.

### The prototype and every test

- T1. A test removes, and lets the product remove, only inside a temporary folder that the same test created itself with `tempfile::TempDir`. The data root of every store that a test builds is `<that folder>/data`.
- T2. No path of a test comes from an argument, an environment variable or the working directory. No test builds a path from `$HOME`, from `/`, from the repository or from `target/`, and no test names the data root of anything real.
- T3. Before a test hands a data root to a store, its helper checks that the canonical path of the parent of that root is the canonical path of the `TempDir` it holds, and fails the test otherwise. The prototype made the same check before every rename and every removal.
- T4. A case with a link “that leads beside the data root” leads into a second `TempDir` of the same test, never to a real path. The case takes a picture of the second folder before the call, every name with its kind and its bytes, and asserts after the call that the picture is the same.
- T5. No test sends a signal, and none starts a process. A test that changes a mode changes it only on an entry inside its own `TempDir`, and holds a guard that sets the mode back when it is dropped, at the path that the entry has then, so that the folder can be removed by its owner also when the test fails or panics.
- T6. Nobody runs `rm` for this task, and nothing is deleted by a script. A temporary folder is removed by the `TempDir` that made it. What a failed test leaves in the system temp directory stays there and is recorded in `notes.md`.

## 7. The layout and the terms

The cleanup adds no file and no folder to the layout of 110. It gives three names a meaning.

- `RUNS` is `<root>/runs` and `ACTIVE` is `<root>/active`. For a run `r`: `SPACE(r)` is `RUNS/<space>`, `WF(r)` is `SPACE(r)/<workflow>`, `DIR(r)` is `WF(r)/<run id>`, `RUN(r)` is `DIR(r)/run.json`, `STEPS(r)` is `DIR(r)/steps`, and `MARKER(r)` is `ACTIVE/<space>.<workflow>.<run id>.json`.
- The **parked name** of a run is `.` + its run id + `.removed`, for example `.2026-12-10T03-00-00Z_0000.removed`. `PARKED(r)` is `WF(r)/<parked name>`. A name is a parked name exactly when it is `.` + a text that `RunId` accepts + `.removed`.
- A **log name** is `attempt-` + the decimal digits of a `u32` from 1 on, with no leading zero + `.log`: the names that `AttemptFiles::log_file` gives. A **temporary log name** is `.` + a log name + `.tmp` (121, G1).
- A **temporary marker name** is `.` + a marker name + `.tmp`, where a marker name is `<space>.<workflow>.<run id>.json` with three parts that their types accept (110, M1; 014, the temporary name of `write_atomic`). Its run id is the run id in it.
- A **look** at a path asks the system what is there without following a link at the path: nothing, a folder, a regular file, or something else. A link is something else, also when it leads to a folder. A **real folder** is what a look calls a folder. A mount point is a real folder, and the weight and the tree removal do not stop at one: what is mounted inside a run folder is weighed and removed with it, as far as the system lets it.
- A **space folder** is an entry of `RUNS` that is a real folder and whose name `SpaceName` accepts. A **workflow folder** is an entry of a space folder that is a real folder and whose name `WorkflowName` accepts. A **run folder** is an entry of a workflow folder that is a real folder and whose name `RunId` accepts; its address is given by the three names. A **parked folder** is an entry of a workflow folder that is a real folder and has a parked name. A **step folder** of a run is an entry of `STEPS(r)` that is a real folder and whose name `StepKey` accepts.
- The **weight** of an entry is a `TreeSize`. Every entry, whatever its kind, weighs 1 in `entries`, and in `on_disk` 512 bytes times the blocks that a look at it reports (`std::os::unix::fs::MetadataExt::blocks`). A regular file also weighs its length in `bytes`; nothing else has `bytes`. A folder weighs itself and the weights of all its entries. No link is followed, and names are taken as the system gives them, also when they are not UTF-8. A file with several names is weighed once for each name. Sums saturate at the largest `u64`. `entries` and `bytes` of a tree that does not change are the same at every moment and on every file system. `on_disk` is what the system says at the moment of the look: it differs between file systems, and some report the blocks of a file that was just written only later.
- The **oldest-first order** of two addresses compares the run ids, then the spaces, then the workflows, each rising in the order of its type.
- A run id is **old at `now`** when `run_id.start().checked_add(PRUNE_GRACE)` is `Some(t)` and `t <= now`. Otherwise it is **young**.

## 8. Behaviour

Statements are numbered; `test-cases.md` names them.

### General

- PG1. Every name of section 5 can be imported from the crate root, and the crate has no public module. `OLD_RUNS_MAX` is 1 000 and `PRUNE_GRACE` is 3 600 seconds.
- PG2. `PruneStore` has no supertrait and no `Send` or `Sync` bound. A function `async fn f<S: PruneStore>(store: &S)` can call the six methods, and an `Rc<FileStore>` can be moved into a task started with `tokio::task::spawn_local` on `#[tokio::test(flavor = "local")]` and used there.
- PG3. No method reads a clock, starts a process, sends a signal, reads a process table, opens a network connection, uses randomness, logs or prints. The only time a method knows is its `now` argument and the run ids in the names.
- PG4. `old_runs`, `run_standing` and `runs_size` create nothing, write nothing and remove nothing. No method creates a folder or writes a file: a data root that did not exist before a call does not exist after it.
- PG5. The store keeps nothing between two calls: no list, no cursor, no count. Every call works from what the folders and the files hold at that moment, needs no ownership (110, Q2), and a second `FileStore` over the same data root gives the same answers.
- PG6. With no data root, or with nothing at `RUNS` and nothing at `ACTIVE`: `old_runs` gives no runs, no `next` and `ForeignEntries::default()`; `run_standing` gives `Absent`; `remove_run` and `remove_run_logs` give `Kept(Absent)`; `sweep_leftovers` gives a `Sweep` of zeros with no failure; `runs_size` gives `TreeSize::default()`.
- PG7. `remove_run`, `remove_run_logs` and `sweep_leftovers` begin, before the operations that PR1, PL1 and PW1 name, with one look at the data root, following links at it, that gives its owner. When the owner is not the effective user of the process, as `pero_platform::current_uid` gives it, the call ends with `PruneError::NotOwner { path, owner, user }`, with the data root as the path: nothing below the data root was looked at and nothing was changed. The user root gets the same answer when it is not the owner. When nothing is at the data root there is nothing to compare, and the call goes on to the answers of PG6. A look that the storage refuses ends the call with `PruneError::Storage`. `old_runs`, `run_standing` and `runs_size`, which change nothing, do not ask.

### The runs, the oldest first: `old_runs`

- PO1. `RUNS` is looked at first. Nothing there gives the empty answer of PG6. Something there that is not a real folder, a link to a folder included, ends the call with `ListRunsError::NotAFolder { path: RUNS }`.
- PO2. The call lists `RUNS`, every space folder and every workflow folder, each once. The *candidates* are the run folders (section 7). An entry of one of the listed folders that is none of space folder, workflow folder and run folder at its level is *foreign*, unless its name starts with a dot: such an entry is passed over in every folder, is not counted and is never opened. A parked folder is therefore no candidate and not foreign.
- PO3. The answer is in the oldest-first order. With `L` the limit, 0 taken as 1 and anything above `OLD_RUNS_MAX` as `OLD_RUNS_MAX`, `runs` holds the first `L` candidates that come after `after` in that order, or all of them when there are fewer. `after` is compared by the order alone and need not be the address of a run.
- PO4. `next` is the last address of `runs` when at least one more candidate follows it, and absent otherwise. A call with `after` set to that `next` continues without a gap and without a repeat: in a data root that does not change, following `next` until it is absent gives every candidate exactly once.
- PO5. The call reads no file and looks at nothing outside `RUNS`: it works the same whatever is at `ACTIVE` and at `<root>/workflows`. A candidate is listed whatever its folder holds: an active run, a finished run and an empty folder alike.
- PO6. `foreign.count` is the number of foreign entries the call met, whatever `after` and the limit are, and `foreign.first` is the path of the one whose path is the least in the order of its bytes; a name that is not UTF-8 is foreign unless its first byte is a dot, and is written with U+FFFD (114, HF1, HF2, HF4). A foreign entry is never opened, followed or changed.
- PO7. A folder that is gone when it is listed, after the look or the listing that found it, gives no entries and is no error. An entry that is gone when its kind is asked is passed over.
- PO8. A run that was removed between two pages is simply not in the later page; removing runs of an earlier page never makes a later page skip or repeat a run that is still there.

### How a run stands: `run_standing`

The call makes the following looks in this order and answers at the first that decides.

- PS1. `RUNS`, `SPACE(r)`, `WF(r)`, `DIR(r)`: where nothing is, the answer is `Absent`. Where something is that is not a real folder, the answer is `Blocked { path, reason: NotAFolder }` with the path of that entry.
- PS2. `ACTIVE`: something there that is not a real folder gives `Blocked { path: ACTIVE, reason: NotAFolder }`. Nothing there means that there is no marker.
- PS3. `MARKER(r)`, when `ACTIVE` is a real folder: anything there, a regular file of any content, an empty file, a folder or a link, gives `Marked`. The content of a marker is never read (110, M3).
- PS4. `RUN(r)`: nothing there makes the run a *leftover*. Something there that is not a regular file gives `Blocked { path: RUN(r), reason: NotAFile }`.
- PS5. The file is read with `RunState::from_json`. A file that is gone at the read makes the call look at `DIR(r)` once more: nothing there gives `Absent`, anything makes the run a leftover.
- PS6. `ReadError::Invalid`, which is a file that is empty, cut short, not JSON, not a run state or holds an unknown member, makes the run *damaged*. `ReadError::Unsupported` gives `Blocked { path: RUN(r), reason: NewerFormat }`. A run state that is whole and whose space, workflow or run id differs from the address gives `Blocked { path: RUN(r), reason: Misplaced }`.
- PS7. A run state that is whole and names its place makes the run *finished* when its status is finished, and *unfinished* otherwise.
- PS8. Before the call answers for a run that is a leftover, damaged, finished or unfinished, it looks at `MARKER(r)` once more, also when nothing was at `ACTIVE` before: anything there gives `Marked`. Nothing there gives `Leftover`, `Damaged { path: RUN(r) }`, `Finished` with the `status`, `started_at` and `ended_at` as they are written, an absent `ended_at` staying absent, or `Unfinished { status }`. So only `Absent` and `Blocked` are answered without a look at the marker after the last look at the run.
- PS9. When the storage refuses a look or the read, the call ends with `StorageError::Inspect { path }` or `StorageError::Read { path }`.
- PS10. Nothing else is read or compared: not the context, not the workflow copy, not a step state, not the times against the run id. For a finished run without a marker, with a real folder at `ACTIVE`, the call makes exactly 8 looks and 1 read, in the order `RUNS`, `SPACE(r)`, `WF(r)`, `DIR(r)`, `ACTIVE`, `MARKER(r)`, `RUN(r)`, the read, `MARKER(r)`; with nothing at `ACTIVE`, 7 looks and 1 read.

### Removing a run: `remove_run`

- PR1. The call first examines the run exactly as `run_standing` does, with the same looks in the same order. An error of the examination ends the call with `PruneError::Storage`.
- PR2. The run is removed when it stands as `Finished`, whatever `now` is, and when it stands as `Leftover` or `Damaged` and its run id is old at `now`. In every other case the answer is `Kept(standing)` and nothing was changed: `Absent`, `Marked`, `Unfinished`, `Blocked`, and `Leftover` and `Damaged` with a young run id.
- PR3. The removal is six file operations after the examination, in this order: the weight of `DIR(r)` is taken; `RUNS`, `SPACE(r)` and `WF(r)` are looked at once more; `DIR(r)` is renamed to `PARKED(r)`; the tree at `PARKED(r)` is removed. Nothing else lies between the three looks, the rename and the tree removal: the long part of the call, the weighing, comes before them. The answer is `Removed { standing, freed }` with the standing of PR1 and the weight taken.
- PR4. When the weight cannot be taken, the call ends with `PruneError::Storage` and nothing was changed. When nothing is at `DIR(r)` when the weight is taken, the answer is `Kept(Absent)`. When one of the three looks of PR3 finds nothing, the answer is `Kept(Absent)`; when it finds something that is not a real folder, the answer is `Kept(Blocked { path, reason: NotAFolder })` with the path of that entry; when the storage refuses it, the call ends with `PruneError::Storage`. Nothing was changed in any of these.
- PR5. When nothing is at `DIR(r)` at the rename, the answer is `Kept(Absent)`. When the system refuses the rename for another reason, the call ends with `PruneError::Park { from: DIR(r), to: PARKED(r), source }` and nothing was changed. The system decides what a rename onto an existing entry does: an empty folder at the parked name is replaced; a folder with content, a file or a link there refuses the rename.
- PR6. When the tree cannot be removed, or not all of it, the call ends with `PruneError::RemoveFolder { path: PARKED(r), source }`. The run is gone for every reader (section 9); what is left of the parked folder is removed by a later `sweep_leftovers`. The call says nothing of what it freed. When nothing is at `PARKED(r)` at the tree removal, which another cleanup or a person can bring about (D20), the answer is `Removed` as PR3 says: the run is gone, and the weight was taken.
- PR7. The tree removal follows no link: a link inside the folder is removed as a link, and what it leads to is not touched. Entries whose names are not UTF-8 or not of the layout go with the tree. No mode is changed.
- PR8. After `Removed`, nothing is at `DIR(r)` and nothing at `PARKED(r)`. `WF(r)` and `SPACE(r)` stay, also when they are empty, and no other entry of the data root has changed.
- PR9. For a finished run without a marker, with a real folder at `ACTIVE`, the call makes exactly 16 file operations: the look of PG7, the 9 of PS10 and the 6 of PR3.

### Removing the logs of a run: `remove_run_logs`

- PL1. The call first examines the run as `run_standing` does. Any standing but `Finished` gives `Kept(standing)` and nothing was changed.
- PL2. It looks at `STEPS(r)`. Nothing there gives `Removed` with a weight of zero. Something that is not a real folder gives `Kept(Blocked { path: STEPS(r), reason: NotAFolder })`.
- PL3. It lists `STEPS(r)` and then every step folder. In a step folder it removes every entry that is a regular file and has a log name or a temporary log name: one look, which gives the length, and one removal of the file; an entry that the look does not show as a regular file is left. Nothing else is removed: not `state.json`, not a step result, not the output folder or anything in it, not a link or a folder with a log name, and no file with another name.
- PL4. An entry of `STEPS(r)` that is no step folder is passed over with everything in it: a link, a file, a folder with another name.
- PL5. The answer is `Removed { freed }`, where `freed` is the sum of the weights of the files removed. A file that is gone at its look or at its removal is not counted and is no error.
- PL6. When the storage refuses a listing, a look or a removal, the call ends with `PruneError::Storage` holding `ListFolder`, `Inspect` or `Remove` with the path. The logs removed before stay removed, and the call can be repeated.
- PL7. The step folders and the files in them are visited in no defined order.

### Sweeping leftovers: `sweep_leftovers`

- PW1. The call first looks at `RUNS` and at `ACTIVE`. Something at either that is not a real folder ends the call with `PruneError::NotAFolder { path }`, `RUNS` asked first, before anything is removed. A look that the storage refuses ends the call with `PruneError::Storage`.
- PW2. When `RUNS` is a real folder, the call lists it, every space folder and every workflow folder, and removes every parked folder: the weight is taken, then `RUNS`, the space folder and the workflow folder are looked at once more, then the tree is removed, as PR7 says. Each adds 1 to `parked` and its weight to `freed`. When one of the three looks finds nothing, the parked folder is gone with the folder above it and is passed over. When it finds something that is not a real folder, the parked folder is left and is a failure of PW5, with `NotAFolder` and the path of that entry.
- PW3. When `ACTIVE` is a real folder, the call lists it and removes every entry that is a regular file, has a temporary marker name and whose run id is old at `now`: one look with the length, one removal. Each adds 1 to `temporary` and its weight to `freed`.
- PW4. Nothing else is removed. In `ACTIVE`: no marker, whatever its age and whether its run exists; no temporary file with a young run id; no other name; no link and no folder. Below `RUNS`: no run folder; no other name that starts with a dot; nothing with a parked name that is not a real folder or does not lie directly in a workflow folder.
- PW5. After the looks of PW1 nothing ends the call. When the storage refuses a listing, a look, a weight or a removal, `failed` grows by 1, `first_failure` keeps the first such error in the order they were met, as `Storage`, as `NotAFolder` (PW2), or as `RemoveFolder` with the path of the parked folder, and the sweep goes on with the next entry. An entry that is gone when it is looked at, listed or weighed is passed over and is no failure, and so is a parked folder or a temporary file at which its removal finds nothing; none of them is counted.
- PW6. A parked folder has no age: it is removed whenever a sweep finds it.

### The size: `runs_size`

- PZ1. `RUNS` is looked at. Nothing there gives `TreeSize::default()`. Something that is not a real folder ends the call with `PruneError::NotAFolder { path: RUNS }`.
- PZ2. The answer is the sum of the weights of the entries of `RUNS`; `RUNS` itself is not counted. Everything below it counts, whatever its name: run folders, parked folders, foreign entries and names that start with a dot.
- PZ3. An entry that is gone when it is looked at or listed is passed over. Any other refusal of the storage ends the call with `PruneError::Storage`.
- PZ4. In a data root that only the cleanup changes, `entries` and `bytes` of the size before a `remove_run` or a `remove_run_logs`, minus those of what the call answered as `freed`, are those of the size after it. For `on_disk` that holds only about: the folder that held what was removed can keep or give back blocks of its own. The `freed` of a sweep also holds the temporary files of `ACTIVE`, which the size does not count. A parked folder that could not be removed stays in the size until a sweep removes it.

### Links

- PK1. No method follows a link below the data root. A folder is listed only when a look or a listing of the same call showed it to be a real folder; a file is read or removed only when a look of the same call showed a regular file. The data root itself may be reached through a link (110, F2).
- PK2. A link in the place of `RUNS`, of a space folder, of a workflow folder, of a run folder or of `ACTIVE` is never gone through: it gives `NotAFolder` as an error (PO1, PW1, PZ1), `Blocked` as a standing (PS1, PS2), or a foreign entry (PO2). Nothing behind it is listed, weighed, renamed or removed.
- PK3. A link inside a run folder that is removed is removed as a link (PR7) and weighs 1 entry and no bytes.
- PK4. A link with a log name, a temporary marker name or a parked name is not removed.
- PK5. A look and the operation after it are two steps, and every operation takes a path, whose folders the system resolves through links. What holds depends on who changes the data root during a call:
  - *Nobody: the tree lies still.* PK1 to PK4 hold at every level. Nothing outside the data root is listed, weighed, read, renamed or removed.
  - *The daemon, the wrapper and the steps, writing as the concept lets them.* The daemon and the wrapper replace files by a rename and create and remove what 110 and 121 say; a step writes below its own step folder. None of them puts a link in the place of `RUNS`, of a space folder, of a workflow folder, of a run folder, of `STEPS(r)`, of a step folder or of `ACTIVE`. A link that a step leaves in its output folder lies inside a run folder and is removed as a link. The same holds as for a tree that lies still.
  - *A process that can write below the data root and swaps an entry for a link between a look and the operation after it.* When the entry is the last part of the path of the operation, nothing outside is touched: a rename moves the link and not what it leads to, and the tree removal of the standard library removes a link at its path and goes through none below it. When the entry is a folder above the last part, the promise does not hold: that is `RUNS`, a space folder or a workflow folder for every operation, and for a log also the run folder, `STEPS(r)` and the step folder, and `ACTIVE` for a temporary marker file. The system follows the link, and the cleanup then looks, lists, reads, renames or removes inside the folder that the link leads to. What it can remove there is a folder whose name is a run id or a parked name, a file with a log name in a folder `steps/<step key>`, or a file with a temporary marker name. PG7 bounds what that is worth: the cleanup removes only as the owner of the data root, and a process that can write below the data root has the rights of that user already (D21), so the cleanup removes nothing there that the one who made the swap could not remove itself, with one call and without the cleanup. The looks of PR3 and PW2 keep the time between the last looks and the operation to a few system calls, never a walk of a tree.

### What is never removed

- PN1. A marker: no method writes, removes or renames anything that a look at `ACTIVE` shows, except a regular file with a temporary marker name (PW3).
- PN2. Anything of a run that has a marker, whatever its run state says and however old it is.
- PN3. A run that stands as `Unfinished` or `Blocked`, however old it is.
- PN4. A workflow folder, a space folder, `RUNS` and `ACTIVE`, also when they are empty.
- PN5. Anything below `<root>/workflows`, and any entry of the data root other than `runs` and `active`: no method looks at them.
- PN6. Anything outside the data root, as PK5 says for its three cases: without a limit while the tree lies still or changes only as the concept lets it, and with the one limit of a folder swapped during a call, which PG7 bounds.
- PN7. What `PruneStore` removes is exactly: run folders, through the parked name (PR3); parked folders (PW2); regular files with a log name or a temporary log name in the step folders of a finished run (PL3); regular files with a temporary marker name in `ACTIVE` (PW3). It writes nothing.

### The thread

- PT1. `run_standing` does its work on the thread that polls it, and its future is ready at its first poll, on a runtime and outside one.
- PT2. When one of the other five methods is called on a Tokio runtime, that is, when `tokio::runtime::Handle::try_current()` succeeds, all its file operations run in one task that the call starts with `spawn_blocking` and waits for: the examination of the run too, so that no change of thread lies between the examination and the rename. Outside a runtime the work runs on the calling thread and the future is ready at its first poll.
- PT3. When that task does not finish, because it panicked or the runtime is shutting down, the call ends with `Worker { source }`: `ListRunsError::Worker` for `old_runs`, `PruneError::Worker` for the others.
- PT4. A future that is dropped while its task runs does not stop the task: a removal that has begun goes on to its end on its thread, and its answer is dropped.
- PT5. The answer of a call does not depend on whether it was made on a runtime or outside one.

### Bounds and cost

- PB1. `old_runs` makes 1 look and lists every folder of PO2 once. Beside its answer it holds at most `L + 1` addresses, the names of the space folders, and the names of the workflow folders of one space at a time; never the names of the runs of a workflow.
- PB2. `run_standing` makes at most 9 looks and 1 read, of one small file.
- PB3. `remove_run_logs` makes, after the examination, 1 look, 1 listing of `STEPS(r)`, 1 listing for every step folder, and 1 look and 1 removal for every log.
- PB4. `sweep_leftovers` and `runs_size` hold nothing but their counters and the open folders of one path from the top to the entry they are at.
- PB5. The store gives no bound for the length of a folder or the size of a tree. A pass is linear in the number of entries of the folders it lists, and every page of a walk pays it again; the size is linear in the number of entries below `RUNS`. Section 10 has the measurements.

### Workspace

- PX1. No public item of 110, 111, 112 and 114 changes, and no statement of their specifications; three descriptive passages read differently, as section 3 records. The frozen acceptance targets `state_runs`, `state_workflows`, `state_history` and `state_logs` pass unchanged.
- PX2. `crates/pero-state/Cargo.toml` and `Cargo.lock` do not change.

## 9. A death of the cleanup, and the daemon beside it

### What the readers see

`pero prune` can die at any file operation. The points for `remove_run`:

| Point of death | On disk |
| --- | --- |
| R0: during the examination, the weighing or the three looks after it, before the rename | Nothing changed |
| R1: after the rename, before the tree removal began | `PARKED(r)` with the whole content of the run |
| R2: inside the tree removal | `PARKED(r)` with a part of the content, possibly empty |
| R3: after the tree removal | Nothing of the run |

What each reader answers for the run at R1, R2 and R3, the same at all three, as the prototype observed it against the merged code (R3 follows from the others):

| Reader | Answer for the run |
| --- | --- |
| 110 `run_state`, `run_context`, `step_state`, `step_result` | `Ok(None)` |
| 110 `step_states` | `Ok` with no states |
| 110 `workflow_copy` with the context of the run | `ReadStateError::CopyMissing` |
| 110 `active_runs` | Unchanged: the run had no marker |
| 110 `take_run` | `Take::NotActive` |
| 110 `create_run` of another run of the workflow | Works: the workflow folder is there. The id of the removed run is free again |
| 110 `write_run_state`, `write_step_state` | Not called for the run: a finished run has no owner (W4), and a leftover never had a run state |
| 111, every method | Unchanged: nothing of `WorkflowStore` reads or writes below `runs` |
| 112 `read_log` | `ReadLogError::NoStepState`. A call that opened the log before the rename finishes with the bytes of the file it opened (N12) |
| 114 `list_runs`, both scopes, with and without `active_only` | The other runs, without the run: no unlisted run, no foreign entry, not cut. The parked name starts with a dot and is passed over (HD5). A call whose pass saw the run folder before the rename passes the run over at the examination (HE2, HC2) |

At R0 every reader sees the run whole. A call that reads one file of a run therefore sees the run whole or not at all. A call that reads two files can read the first before the rename and miss the second after it: `list_runs` then reports the run once as unlisted with `NoRunContext` (114, HE5; design review 1 saw it in one page of 36 beside 3 000 removals), and `run_state` followed by `workflow_copy` can give the state and then `CopyMissing`. Both pass with the next call, and nothing is damaged. What cannot come from this removal is a run that has lost a part and stays so: the lasting report `NoRunState` of 114, HC3.

`remove_run_logs`, at any point: every log is whole or gone. For an attempt that has an end time and whose log is gone, `read_log` answers `NoLog`, for the tail and for a follow. An attempt without an end time in a finished run is not what 012 leaves behind; where a step state holds one all the same, a tail of its removed log gives an empty answer and a follow from an old position gives `NotAPosition` (observed by design review 1). That edge of 112 exists without this task. The step state and every other reader are unchanged.

`sweep_leftovers`, at any point: a parked folder has lost a part of its content, or a temporary file is there or gone. No reader sees either (HD5; 110, K4).

Whatever a dead cleanup left is removed by the next `sweep_leftovers`, or stays unseen.

### The daemon acts while the cleanup looks

The order of the looks of one examination is: `RUNS`, the space folder, the workflow folder, `DIR(r)`, `ACTIVE`, `MARKER(r)`, `RUN(r)`, the read of `run.json`, and `MARKER(r)` once more (PS1 to PS8). The writers of the daemon, as 110 has them: `create_run` makes the workflow folder, `active`, the run folder, the marker, the workflow copy, the context, the step states and `run.json` last; `write_run_state` with a finished status writes the state and then removes the marker; every other write needs ownership, which ends with the finished state; a marker is written once.

| What the daemon does | What the cleanup finds | Result |
| --- | --- | --- |
| `create_run`, between making the run folder and writing the marker (110, N5) | No marker at either look and no `run.json`: `Leftover`, with a run id of this moment | Kept: young (D7) |
| `create_run`, after the marker | `Marked` at the first look | Kept |
| The run is under way | `Marked` at the first look | Kept |
| The cleanup found no marker during the creation and is then held up while the daemon ends the creation, or runs the whole run and writes its finished state | The read gives a run state, finished or not, and the second look finds the marker: `Marked`. When the daemon has also removed the marker by then, the run is over for good: `Finished` when the read saw the finished state, `Unfinished` when it saw an earlier one | Kept; or removed, rightly; or kept by this call and removed by a later one |
| `write_run_state` with a finished status: the state is written, the marker not yet removed (W4) | `Marked`, at the first look or at the second | Kept; the next cleanup finds it `Finished` |
| The marker was removed after a finished state | `Finished` | Removed. A marker is written once, so nothing can make the run active again between the second look and the rename |
| `take_run` after a restart | The run has its marker: `Marked` | Kept |
| The daemon died between the finished state and the removal of the marker (110, K2) | `Marked`, at whichever look | Kept until the daemon starts and takes the run |
| The daemon is not running | Every run that was under way has its marker | Kept |

Two rules of other parts hold this table up, and section 12 notes them for the tasks that keep them: a run id is made from the clock at the moment `create_run` is called, and a finished run state is written only when no wrapper of the run is alive.

The step that runs `pero prune` belongs to a run of the workflow `system/prune`. That run has a marker while the cleanup works, so the cleanup never removes its own run or its own log.

## 10. How it is tested, and what was measured

`test-cases.md` lists the cases. The acceptance tests are a new target, `tests/acceptance/tests/state_prune/`, in process, written from this specification through the public interface, with its own `support.rs`; it needs no line in `tests/acceptance/Cargo.toml`. They make runs through `RunStore` and by hand, and follow section 6. What cannot be staged from outside one call, a refusal of the storage at one operation and a change by the daemon between two operations, is a unit test with the switch and the action of L4. Nothing of this task is reachable through the binary before 230, so there is no case that starts a process.

No test sleeps, reads a clock or uses the network: every time is an argument.

Measured by the prototype of the design, which is not the product, on macOS (Apple silicon, APFS), release build, toolchain 1.101.0, one run on a machine under load. **Nothing was measured on Linux**, on ext4 or on any other file system; the numbers say the order of size on one system and are no bound.

| What, starting from 100 000 run folders in one workflow folder | Time |
| --- | --- |
| One pass: every name checked as a run id, the 1 000 oldest kept | 55 to 57 ms |
| The standing of 1 000 runs | 89 to 117 ms |
| The logs of 1 000 runs removed, one log each | 140 ms |
| 1 000 run folders removed, 5 or 6 entries each: weigh, rename, remove the tree | 622 to 691 ms |
| The size of everything below `runs`: 98 000 run folders left, 588 002 entries, 272 636 000 bytes | 11.4 s |

The process held at most 2.5 MB of memory. A walk over 100 000 runs in pages of 1 000 is 100 passes, about 5.6 s of listing. The size is the one slow call; 230 needs it only for `max_size_mb`.

For a larger history, from these numbers and not measured: with 525 000 run folders, one run a minute for a year, a pass is about 0.3 s, a walk of every page is 525 passes, about 2.5 minutes, and the size is about 80 s at 8 entries a run (design review 1, finding 12). That is acceptable for a job that runs once a night, and it is no bound.

The space on disk was not measured by the prototype. Design review 1 measured the run folder of the test cases, 8 entries with 5 files: 1 184 bytes of length and 20 480 bytes in blocks on APFS, where a folder reports no blocks. On ext4 a folder takes a block as well; nothing was measured there.

## 11. Files this task may touch

The developer:

- `crates/pero-state/src/lib.rs`
- `crates/pero-state/src/error.rs`
- `crates/pero-state/src/prune_store.rs` (new)
- `crates/pero-state/src/file.rs`
- `crates/pero-state/src/file/prune.rs` (new) and `crates/pero-state/src/file/prune/tests.rs` (new)
- `crates/pero-state/src/file/io.rs`
- `crates/pero-state/src/file/layout.rs`
- `crates/pero-state/src/file/blocking.rs`: the comment at its head only
- `crates/pero-state/src/file/history.rs`: only the visibility of private items that the new module uses; nothing of it is made generic, and what it does does not change
- `tasks/113-state-prune/notes.md`, and its own entries under `## 113-state-prune` in `docs/open-questions.md`

Not edited: `crates/pero-state/Cargo.toml`, `Cargo.lock`, `src/store.rs`, `src/workflow_store.rs`, `src/history_store.rs`, `src/log_store.rs`, `src/file/workflows.rs`, `src/file/logs.rs`, the unit tests of the other modules, and everything outside the crate.

The acceptance test author: new files under `tests/acceptance/tests/state_prune/` only.

## 12. Split and notes for other tasks

### Split

No split; design review 1 ruled the same. The task is one trait with six methods over code that the crate already has: the layout, the helpers, the blocking thread and the pass of 114. The estimate is 1 200 to 1 400 lines of code with the unit tests, which one reviewer reads in one session.

### Proposed tasks, for the main session

- **`116-state-links`**, crate `pero-state`, on the board since design review 1: bring the methods of 110, 111 and 112 to the one rule of the crate on links (A5). It comes after 113, waits for the answer of the person to A5, and goes through specification review because it changes statements of merged specifications. Nothing waits for it. The number 115 is taken by `115-state-log-open`.
- **`platform-open-beneath`**, crate `pero-platform`, proposed **only if** the person asks for it in the answer to A16: so that another user than the owner of the data root may run the cleanup, or as a second line of defence. It gives a way to open a folder relative to an opened folder without following a link, and to look, list, rename and remove relative to it, for both systems; that needs `unsafe` in the platform module, since the standard library of the pinned toolchain has no stable call for it. A second task in `pero-state`, `state-prune-handles`, would then move the cleanup to it: PK5 would hold without its limit and PG7 could go. Neither is needed for 113 as it is specified, and nothing waits for them. The main session gives the numbers.
- **`state-prune-reused-runs`**, crate `pero-state`, proposed **only if** the person answers A10 with its choice (b): the examination also lists `active` and reads the step states of the runs of the same workflow that have a marker, and a run that one of them names in `reused_from` is kept. It adds one answer to `RunStanding`.

No contracts task is proposed. Choice (c) of A10 would be one, for 012.

### What 230 gets

230 opens a `FileStore` over the data root and bounds its code by `S: PruneStore`. It gets no path from the store and touches no state below the data root itself. The log file of the daemon on macOS, which the concept lets `pero prune` trim and which lies in the data root (130, A18), is no state and stays 230’s own.

- **Who runs it.** The three methods that remove answer `NotOwner` for a user that is not the owner of the data root, the user root included (PG7). The step of the built-in workflow runs as the user of the daemon, which owns the data root, so it passes. 230 turns `NotOwner` into a failure of the command that says to run it as the owner, and may ask before it starts. 230 and 231 never make the cleanup run as another user (A16).
- `sweep_leftovers(now)`: once at the start of a cleanup, so that what an earlier cleanup left is gone and counted before the sizes are taken.
- `old_runs`: the walk from the old end. A walk can start at a time `T`: an `after` with the run id `RunId::new(T minus one second, 0)` and any names. The cursor is exclusive and compares the names after the run id, so a cursor at `T` itself could skip a run with exactly that run id; one second earlier the walk misses nothing from `T` on and starts with at most the runs of one second more. 230 stops the walk where its rules stop applying; the store does not know where that is.
- `run_standing(run)`: what 230 needs to apply a rule without removing: the status and the two times of a finished run. For a run without a usable run state the only time is `run.run_id.start()`.
- `remove_run(run, now)` and `remove_run_logs(run)`: each examines the run again by itself, so 230 need not ask for the standing first, and nothing it learned earlier can make a removal unsafe. `Kept(standing)` says why a run stayed; 230 reports what it finds worth a line, for example `Unfinished`, `Damaged` and `Blocked`.
- `runs_size()`, the field `on_disk`: for `max_size_mb`: the size once, then the oldest finished runs removed while `on_disk` of the size minus the sum of `on_disk` of what was freed is above the rule. The sum is close and not exact (PZ4); 230 may take the size once more at the end. A parked folder that could not be removed (A4) stays in the size, so a size rule removes newer runs to make up for it, night after night, until someone repairs it: 230 says so when a sweep reports a failure.
- The numbers for “how much space it freed”: `on_disk` of `freed`, of every removal and of the sweep. `bytes` and `entries` beside it are exact. A removal that failed half way reports nothing (PR6), and a file with several names is counted once for each. With two cleanups at once both can count the same parked folder, so the sum of one of them is then no bound in either direction (A13).
- `now` is the clock of the command; 230 passes it in.
- A cleanup that a person starts by hand is a run of no workflow, and the run list holds nothing of it. “Every cleanup is visible in history” is then met only by what 230 does with the numbers: what a cleanup by hand leaves is 230’s to decide and to put to the person.

What 230 decides and the store does not: whether a leftover of an interrupted creation waits for `keep_runs` or goes at once (110, section 12, says “by the same rules as runs”; the store only asks that it is old at `now`); what a rule compares, `ended_at` or `started_at`; what to do about a run that is `Unfinished` without a marker (A2). What 230 cannot do with this interface: keep a run because a rerun reuses it; the store does not say which runs are (A10).

### Notes for other tasks

- **203 (rerun from a step).** By 012 the output of a reused step stays in the step folder of the earlier run, and the new run finds it there; nothing is copied. The cleanup does not look at `reused_from` (D22, A10): when a retention rule removes the earlier run while the rerun works, that output is gone with it, and every reader answers “nothing there” for the earlier run (section 9). Until the person has answered A10, 203 has to expect it: a rerun of a run that is gone is refused, and a step that needs the output of a reused step and does not find it fails with a reason that says so. 203 cannot keep the earlier run by itself: only a marker keeps a run, and a finished run gets no marker again (D5).
- **200, 201 and 210 (the run engine and the scheduler).** Two rules that this design rests on are yours to keep. First: the run id of a run is made from the clock at the moment `create_run` is called, never from a planned time (D7, PW3). A run whose id were its planned time would be, for the moment between its folder and its marker, a leftover with an old id; a cleanup of that moment would take the folder, and `create_run` would fail at its next write. Second: the finished run state is written only when no wrapper of the run is alive (D5, D10). After it the cleanup may remove the logs and the folder of the run, and a wrapper that outlived the state would lose its log and its result under it.
- **151, 212 and the dashboard.** A run can disappear between a page of the run list and the request for the run: the reading methods then answer `None`, and `read_log` answers `NoStepState` or `NoLog`. A call that reads two files of a run can meet the removal between them: `run_state` gives the state and `workflow_copy` then answers `CopyMissing`, and a page of the run list can hold the run once in `unlisted` with `NoRunContext` (section 9). All of these are “not found” and no fault, and they pass with the next call.
- **114, for its backlog.** The listing could look at the run folder again when the context of a run is missing, and pass the run over when the folder is gone, as it does for a missing run state (HE2). A removal would then never show in `unlisted` (design review 1, finding 6).
- **230, 231.** `pero prune` should not run twice at the same time (D20). The built-in schedule starts one; a second one by hand does no harm to what is kept and may report errors and count a removal twice.
- **301 and the end-to-end tests.** The cases of this task that need two real processes are theirs: a cleanup beside a daemon that creates and finishes runs. This task stages the same orders in one process.

## 13. Assumptions

Each is an entry of `docs/open-questions.md`, section `## 113-state-prune`. Six are for the person: A2, A3, A4, A5, A10 and A16.

- A1. The cleanup removes nothing below `workflows`: the audit trail has no removal, as 111 left it. Its A10 is with the person already, and design review 1 found that this needs no new decision.
- A2. **For the person.** A run that is not finished and has no marker is never removed by a cleanup.
- A3. **For the person.** A run folder whose `run.json` is damaged is removed like a leftover once it is old; one with a newer format or a misplaced run state is never removed.
- A4. **For the person.** The store changes no mode: a folder that a step left without the write bit makes the removal fail.
- A5. **For the person.** The rule of the crate on links, and the task `116-state-links`. “Nothing outside the data root” holds for links that lie still; a folder swapped during a call is the limit of PK5.
- A6. The grace period is one hour: a constant and no setting, a margin of safety and no retention.
- A7. A run is known to be over by its marker and its run state alone; the liveness of processes is not asked (D5).
- A8. The parked name is `.<run id>.removed`, and something already at that name is left to the rename (PR5).
- A9. The space on disk is the blocks that the system reports, 512 bytes each, for every entry. It differs between file systems, can lag behind a write, and counts a file with several names once for each. `freed` is reported only by a removal that finished.
- A10. **For the person.** The store does not look at `reused_from`: a retention rule can remove a run whose output a rerun under way reuses (D22).
- A11. A removed run leaves no trace in the data root; “visible in history” is the run of `system/prune` (D15).
- A12. Temporary files inside a run folder that is kept, and below `workflows`, are not swept; empty workflow and space folders below `runs` stay.
- A13. Two cleanups at once are not supported and not detected; they keep what one alone would keep, and can count a removal twice.
- A14. `old_runs` keeps nothing between calls: every page is one pass over all names, and no size of one run is offered without removing it.
- A15. Nothing of this task was run on Linux. Assumed there: a rename onto a folder with content, a file or a link is refused; `std::fs::remove_dir_all` goes through no link; and a listing of a folder returns every entry that nobody touches exactly once while others are renamed or removed, as A15 of 114 assumes.
- A16. **For the person.** Only the owner of the data root may run the cleanup, and the user root is refused like any other. The data root belongs to the user of the daemon, and whoever can write below it has that user’s rights (D21).
