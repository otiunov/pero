# 113-state-prune: notes

## Work in progress

Design, pass 1, iteration 1, stopped when the person paused the loop. **Nothing here is ready for review.**

- `spec.md` and `test-cases.md` are not written yet, and `docs/open-questions.md` has no section `## 113-state-prune` yet. This file is the only thing the design has committed.
- The reading is done. The decisions below were reached by reading and by the prototype of “What the prototype showed”. None of them has been written as a specification statement, and none has been reviewed. The names of types and methods are proposals.
- The session that continues starts from this section: it holds everything that is not in the repository.

### What was read

`docs/concept.md` in full; `docs/later.md` in full; `CLAUDE.md`; the specifications and the reviews of 110, 111, 112 and 114 where they touch removal (110: N5, N7, W4, Q4, K1 to K5, G5, L1 to L5, section 12, design review 1 findings 4 and 5; 111: D9, D16, D20, LY4, GN10, A10, section 12, code review 1 finding 1; 114: D10 to D12, HD5, HE2, HC2, HC3, HF4, HF5, A1, A5, A15, section 12 note for 113, design review 2 finding 9; 112: D12, A5, N12); 130 (D13, A9, the notes for 230 and 231); the merged code of `crates/pero-state` and `crates/pero-platform`; the contracts for run ids, run state, step state, time and the run list; the harness and the four state targets under `tests/acceptance/`.

### The line between 113 and 230

113 gives the removal behind the interface and decides only what is safe. 230 decides what is old.

- 113 owns: walking the run folders oldest first; saying how a run stands (active, finished, leftover, damaged); removing one run folder; removing the logs of one run; removing what a dead cleanup or a dead writer left; measuring the size below `runs`. Every removal answers how much it freed.
- 230 owns: the retention rules (`keep_logs`, `keep_runs`, `max_size_mb` of 130, D13), which time of a run a rule compares (the standing gives `started_at` and `ended_at`; a run id gives its start), the order of the rules, the command `pero prune` with its output and exit codes, the report of what was freed, and the log file of the daemon on macOS. The store takes no rule, no length of time from the configuration and no decision about age, with one exception that is about safety and not about retention: the grace period below.
- 230 bounds its code by `S: PruneStore` alone, so nothing of `RunStore` (such as `take_run`, which is not a read) is reachable from the cleanup. That answers finding 5 of 110 design review 1.

### The interface, as planned

One more trait on `FileStore`, beside `RunStore`, `WorkflowStore`, `HistoryStore` and `LogStore`, used through generics, exported from the crate root. No change to `pero-contracts`, no new dependency.

```rust
pub const OLD_RUNS_MAX: u32 = 1_000;
pub const PRUNE_GRACE: pero_contracts::Duration = pero_contracts::Duration::from_secs(3_600);

pub struct OldRunsQuery { pub after: Option<RunRef>, pub limit: u32 }
pub struct OldRuns { pub runs: Vec<RunRef>, pub next: Option<RunRef>, pub foreign: ForeignEntries }

pub enum RunStanding {
    Absent,
    Marked,
    Finished { status: RunStatus, started_at: Timestamp, ended_at: Option<Timestamp> },
    Unfinished { status: RunStatus },
    Leftover,
    Damaged { path: String },
    Blocked { path: String, reason: BlockReason },
}
pub enum BlockReason { NotAFolder, NotAFile, NewerFormat, Misplaced }

pub struct TreeSize { pub bytes: u64, pub entries: u64 }
pub enum RunRemoval { Removed { standing: RunStanding, freed: TreeSize }, Kept(RunStanding) }
pub enum LogsRemoval { Removed { files: u32, bytes: u64 }, Kept(RunStanding) }
pub struct Sweep {
    pub parked: u32, pub temporary: u32, pub freed: TreeSize,
    pub failed: u32, pub first_failure: Option<PruneError>,
}

pub trait PruneStore {
    async fn old_runs(&self, query: &OldRunsQuery) -> Result<OldRuns, ListRunsError>;
    async fn run_standing(&self, run: &RunRef) -> Result<RunStanding, StorageError>;
    async fn remove_run(&self, run: &RunRef, now: Timestamp) -> Result<RunRemoval, PruneError>;
    async fn remove_run_logs(&self, run: &RunRef) -> Result<LogsRemoval, PruneError>;
    async fn sweep_leftovers(&self, now: Timestamp) -> Result<Sweep, PruneError>;
    async fn runs_size(&self) -> Result<TreeSize, PruneError>;
}

pub enum PruneError {
    NotAFolder { path: String },                                  // `runs` or `active` itself
    Park { from: String, to: String, source: std::io::Error },    // the rename
    RemoveFolder { path: String, source: std::io::Error },        // the tree below a parked name
    Worker { source: tokio::task::JoinError },
    Storage(StorageError),
}
```

- `old_runs`: addresses from the names alone, no file is read. One pass over `runs`, every space folder and every workflow folder; the order is the exact reverse of `RunRef::list_order` (the oldest run id first); `after` is exclusive and need not name a run, so 230 can start at a time with a cursor built from `RunId::new(time, 0)`; the limit is clamped to 1 to `OLD_RUNS_MAX`; names that begin with a dot are passed over; what is not a folder with a name of the layout is counted in `foreign`, as 114 does; something that is no folder at `runs` fails the call. No scope and no filter: retention is one set of rules for the whole daemon (130, D13).
- `run_standing`: read-only. It looks, never following a link, at `runs`, the space folder, the workflow folder and the run folder (anything that is not a real folder gives `Blocked { NotAFolder }` with that path; nothing at the run folder gives `Absent`), then at the marker (anything at the marker path gives `Marked`), then at `run.json` and reads it: nothing there is `Leftover`; not a regular file is `Blocked { NotAFile }`; not valid is `Damaged`; a newer format is `Blocked { NewerFormat }`; a document of another run is `Blocked { Misplaced }`; a finished status is `Finished`; any other status makes it look at the marker once more and answer `Marked` or `Unfinished`.
- `StorageError` keeps its six variants: a frozen helper of 110 matches it without a wildcard. The rename and the tree removal get the two variants of `PruneError`.

### The rule for an active run

- A run with a marker is never removed and nothing of it is removed: `Marked` is kept by every method, whatever its state says. The marker is looked at before the run state is read. No method writes or removes a marker, and no method calls `take_run`. A marker without a run stays for the daemon (114 design review 1, finding 2).
- The liveness of processes is not asked. Reason: the marker already is the daemon's statement that a run is not over, the daemon removes it only after it wrote a finished state (110, W4), and a finished state is the last write of a run (111, D9). So `Finished` without a marker cannot become active again, and needs no grace period. No signal and no read of the process table is needed for that.
- A run that the daemon is creating: `create_run` makes the run folder, then the marker, and `run.json` last (110, N5). A cleanup that looks between the folder and the marker sees `Leftover`. It is protected by its age: `Leftover` and `Damaged` are removed only when `run_id.start() + PRUNE_GRACE <= now`, with `now` an argument. A run id is made from the clock at creation, and both processes read the same clock (also the test clock).
- A run that the daemon takes after a restart has a marker, so it is `Marked`.
- `Unfinished` without a marker (possible after a machine crash, 110, K5) is never removed and is only reported: see “Open”.
- `Blocked` is never removed: a newer format belongs to a newer Pero, a misplaced document and a link or a file in the place of a folder are a person's doing.
- The step that runs `pero prune` belongs to a run of `system/prune`, which has a marker, so the cleanup never removes its own run.

### The order of removal, and a death of `pero prune`

`remove_run`, for `Finished`, and for `Leftover` and `Damaged` past the grace period:

1. The looks and the read of `run_standing`. Nothing is changed.
2. **One rename** of `<workflow folder>/<run id>` to `<workflow folder>/.<run id>.removed`, the *parked* name. This is the one step at which the run stops existing for every reader.
3. The size of the parked tree is measured (for `freed`).
4. The parked tree is removed, following no link.

| Death | What is on disk | What the readers see |
| --- | --- | --- |
| Before step 2 | Unchanged | The run, whole |
| After step 2, at any point of 3 or 4 | The parked folder with all or a part of its content | Nothing of the run: see the prototype. `sweep_leftovers` of the next cleanup removes the rest |

A failed rename changes nothing and is the error `Park`. A failure below the parked name leaves the parked folder and is the error `RemoveFolder` with its path.

`remove_run_logs`, for `Finished` only: in every step folder (a real folder whose name is a step key) it removes, each as a whole file and one by one, the regular files named `attempt-<n>.log` and `.attempt-<n>.log.tmp`. State files, results and output folders are not touched. A death at any point leaves each log whole or gone, which 112 reads as “no log” (`NoLog`, N12). It can be repeated.

`sweep_leftovers(now)`: removes every parked folder in every workflow folder below `runs`, and in `active` every regular file named `.<marker name>.tmp` whose run id is older than the grace period. Nothing else: never a marker, never another dot name. One failure is counted and the sweep goes on. A temporary file inside a kept run folder is not swept on its own: it goes with the run folder, and a log temporary file goes with the logs. That answers finding 4 of 110 design review 1 without a lock: a file is a leftover by the age of the run id in its name against `now`, never by a file date.

### What is never removed

A marker; anything of a `Marked` run; `Unfinished` and `Blocked` runs; everything below `workflows` (accepted copies, `accepted.json`, `removed.json`, the paused state, the last interval, the audit records); a workflow folder or a space folder below `runs`, also when it is empty, because `create_run` may be about to use it; any entry at the top of the data root that the store did not name (the socket and the log file of the daemon lie there, 130); anything outside the data root.

### Links and foreign entries

- Planned as one rule of the crate: below the data root, no method that lists, removes or hands out bytes goes through a link. The data root itself is taken as given, and a mount point is a folder.
- The cleanup looks with `symlink_metadata` at every folder it descends into (`runs`, space, workflow, run folder, `steps`, step folder, `active`) and at every file it removes; a link is never followed and nothing is removed through one. A link in the place of a folder makes the run `Blocked` or the entry foreign. Links inside a run folder (a step may leave them in its output folder) are removed as links.
- The time between a look and the act is accepted as 114 accepts it (HF5): only the user of the daemon can write below the data root. The prototype shows that even then neither the rename nor the tree removal leaves the data root.
- A name that is not UTF-8 parses as no run id, so it is foreign and is never removed by name; inside a removed run folder it goes with the tree, which is why the tree removal and the size walk work on the names as the system gives them.
- 110, 111 and 112 do not keep the rule at the folders above an entry yet. Bringing them to it is proposed as a task of its own (see “Open”), not done here.

### Cost, threads, time

- Memory is one page: the pass keeps the `limit + 1` oldest addresses, the sweep and the size walk keep nothing but their counters. No call reads the whole history; only `run_standing` reads a file, one small `run.json` per run.
- `run_standing` runs in place. Everything that walks or removes a tree runs on a blocking thread through the existing `blocking::off_thread` when called on a runtime, and in place otherwise.
- Every age comes from the `now` argument and the run id. No file date and no clock is read. No test waits.

### Other answers

- **“Visible in history”** is 230's: the cleanup is a run of `system/prune`, and its step log holds what the command prints. 113 returns the numbers (`freed`, the counts) and leaves no trace of a removed run: no tombstone and no record.
- **Merged specifications and frozen tests.** No statement of section 7 of 110, 111, 112 or 114 and no frozen test would change. Sentences that would: the sentence of the crate documentation “The removal of runs is a task of its own.”; L2 as 112 restates it (“in the type of the field `source` of two errors” becomes three) with the head comment of `blocking.rs`; L4 gains helpers (rename, tree removal, tree size, a look with the size). The last sentence of 114 section 12 note 4 is already corrected by its design review 2, finding 9. G5 of 110 (“the only thing it ever removes is a marker”) speaks of `RunStore`, as 111 GN10 already reads it.
- **Run folders grouped by month** (114 design review 1, A1): the removal does not make that change harder. The interface names runs by `RunRef`; only the layout module and the two walks would gain a level, and the parked name lies in whatever folder holds the run folders.
- **Compatibility with later features.** The archive reads a finished run before it is deleted, so it would call between the standing and the removal; backup copies finished runs, which never change until they are removed as a whole. Neither needs a change of this interface.
- **Size.** Estimated at 1 100 to 1 300 lines of code; it should fit one pull request. No split is planned.
- **Tests, as planned.** A new acceptance target `tests/acceptance/tests/state_prune/`, in process, with its own `support.rs`; kind U with the failure switch and `before(n, action)` of L4 for the points of death and for the daemon acting between two looks; kinds C and R as in 114; no kind I, because nothing is reachable through the binary before 230. A specification section “Removal safety” with the rules the task was given: every store only over `<own TempDir>/data`, a link “beside the data root” leads into a second `TempDir` of the same test, whose tree is compared before and after; no signal.

### Open

For the person, each to be written into `docs/open-questions.md` as an assumption:

1. The audit trail has no removal (as 111, A10). “Who started a run” lies in the run context and goes with the run folder.
2. A run that is not finished and has no marker is never removed by a cleanup; it stays until a person removes it. The other choice is to treat it as a leftover after a longer time.
3. A damaged `run.json` is removed like a leftover once it is old; a newer format and a misplaced document are never removed.
4. A folder without the write bit that a step left in its output makes the tree removal fail (measured). Planned: the store changes no mode, reports the path, and every later sweep tries again. The other choice is to set the owner bits and try once more.
5. The crate rule on links, owed since A5 of 114, and a task that brings 110, 111 and 112 to it (suggested id `115-state-links`, crate `pero-state`, depends on 113).
6. Whether the grace period of one hour is the right constant.

Still to decide in the design:

7. What `remove_run` does when something already lies at the parked name. Measured: a rename onto an empty folder replaces it, onto a folder with content fails with `DirectoryNotEmpty`, onto a file or a link fails with `NotADirectory`; and `create_run` accepts the id of a removed run again, so the case can arise. Leaning: a folder there is a leftover of an earlier cleanup and its tree is removed first; anything else keeps the run and is the error `Park`.
8. `freed` when the tree removal fails half way: the sweep that finishes the removal counts only what was left, so the sum is too small by what the failed call removed. Leaning: say so and accept it.
9. Whether a size of one run without removing it (for a dry run) belongs to the interface. The concept names no dry run; leaning: no.
10. `bytes` is the sum of the lengths of regular files, not of the blocks they take. Leaning: say so as an assumption; `max_size_mb` is then a little below the real use.
11. A note for 203 and 230: a rerun reuses outputs of an earlier run (`reused_from`); the store does not look at it, so a retention rule can remove a run that a later run points to.
12. The cost of a walk over the whole history with `old_runs`: every page is one pass over all names, so a full walk is quadratic: measured at about 56 ms a pass for 100 000 names, 5.6 s for the walk. A rule such as `keep_logs` alone makes 230 walk every old run each night unless it starts from a time. Leaning: accept it, and say in the note for 230 that the cursor can start at a time.

### What the prototype showed

A throwaway program, `target/design1-113/proto/src/main.rs`, with the real `FileStore` of the merged crate as a path dependency. It is not committed. Every removal and rename goes through one guard that works only below `<its own tempfile::TempDir>/data` and compares canonical paths before each call; the one argument is the name of a mode; no signal is sent and no process is started. Built once with `cargo build --release --offline` into `target/design1-113/build` (exit code 0). Everything on macOS (Apple silicon, APFS), toolchain 1.101.0. **Nothing was run on Linux.**

Run 1, `probe` (`target/design1-113/probe-1.log`, exit code 0):

- **A parked run folder is no run for any reader.** With the folder renamed to `.<run id>.removed`, whole or with a part of its content removed: `run_state`, `run_context` and `step_state` give `None`, `step_states` gives the empty list, `step_result` gives `None`, `workflow_copy` gives `CopyMissing`, `read_log` gives `NoStepState`, `take_run` gives `NotActive`, `active_runs` is unchanged, and `list_runs` in both scopes, with and without `active_only`, lists the other runs with no unlisted run, no foreign entry and no cut. The same after the parked folder is gone.
- `create_run` works in a workflow folder that holds a parked folder, and it accepts the id of the removed run again.
- A log file that was opened before the removal is still read to its end afterwards.
- A temporary file `.<marker name>.tmp` in `active` is passed over by `active_runs` and by `list_runs` with `active_only`.
- **Links.** With a link to a folder, a link to a file and a dangling link inside the output folder of a step, all leading into a second temporary folder: the size walk counts them as entries and does not descend, the tree removal removes the links, and the second folder is unchanged. With a link in the place of a run folder: the look says it is a link; a rename moves the link itself; `std::fs::remove_dir_all` on it removes the link alone; the second folder is unchanged. A link in the place of a workflow folder is one foreign entry for `list_runs`.
- **Rename onto the parked name**: see “Open”, 7.
- **A folder with the mode 555 inside a run folder**: the rename succeeds, the tree removal fails with `PermissionDenied` and leaves the parked folder with a part of its content; after the mode is restored the removal succeeds.

Run 2, `cost-small`, 2 000 run folders (`target/design1-113/cost-small-1.log`, exit code 0): a check that the cost program works, not a measurement to quote. Each run folder held `run.json`, `context.json` and one log of 2 000 bytes: the standing of 1 000 runs took 29 to 36 ms, the removal of 1 000 logs 107 ms, the removal of 1 000 run folders 594 to 643 ms.

Run 3, `cost`, 100 000 run folders in one workflow folder (`target/design1-113/cost-1.log`, exit code 0, 107 s in all, under `/usr/bin/time -l`). Each run folder held `run.json`, `context.json` and one log of 2 000 bytes, 588 002 entries in all. One run on a machine under load, so the numbers say the order of size and no more:

| What | Time |
| --- | --- |
| Building the 100 000 run folders | 49.8 s |
| One pass over 100 000 names, every name checked as a run id, the 1 000 oldest kept | 55 to 57 ms |
| The standing of 1 000 runs: 5 looks and 1 read each | 89 to 117 ms |
| The logs of 1 000 runs removed: 2 listings, 1 look and 1 removal each | 140 ms |
| 1 000 run folders removed: 1 rename, 1 size walk and 1 tree removal each, 4 or 5 entries a run | 622 to 691 ms |
| The size of everything below `runs`: 588 002 entries, 272 636 000 bytes | 11.4 s |
| The temporary folder removed by its owner at the end | 43.8 s |

- The most memory the process held was 2.5 MB (maximum resident set size 2 506 752 bytes), with 100 000 run folders on disk.
- A walk over the whole history in pages of 1 000 is 100 passes, about 5.6 s of listing for 100 000 runs; the removals cost more than the passes.
- The size walk is the one slow call: one look for every entry below `runs`. 230 needs it only when `max_size_mb` is set.

Not run yet: anything on Linux; a pass over many workflow folders; a kept run with a marker beside the removals (decided by reading, not probed); the removal through the real interface, which does not exist yet.

### Next step

1. Settle the points 7 to 12 of “Open”. The numbers of the three runs above are enough for the cost statements; run nothing again unless a number is missing.
2. Write `spec.md` (with the section “Removal safety”), `test-cases.md`, the section `## 113-state-prune` of `docs/open-questions.md`, and replace this section by the notes of the finished design. Commit the four in one commit.

### Left behind

- `target/design1-113/` in the worktree, 108 MB, ignored by git: `proto/` (the program, its manifest and a copy of `Cargo.lock`), `build/` (the build output), and the logs `build-1.log`, `probe-1.log`, `cost-small-1.log` and `cost-1.log`. Nothing was deleted there; it goes with `cargo clean` or with the worktree.
- Nothing in the system temp directory: every run ended with the exit code 0 and each temporary folder was removed by the `tempfile::TempDir` that made it. The two folders that `probe-1.log` names were checked and are gone.
- No process of this session is left running: the three runs ended by themselves, no alarm fired, and nothing was stopped.
- Nothing could only be deleted with `rm`, and `rm` was not run.
