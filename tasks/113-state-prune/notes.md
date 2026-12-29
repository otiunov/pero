# 113-state-prune: notes

## Design, pass 1, iteration 1

Written: `spec.md`, `test-cases.md` (84 cases: 55 of kind A, 13 of kind U, 7 of kind C, 9 of kind R; no kind I), this file, and the section `## 113-state-prune` of `docs/open-questions.md`. No code and no test of the repository was changed.

The design was interrupted once: the person paused the loop after the reading and the prototype runs, and the state was saved as work in progress in commit 986c4fb. This file replaces that section; what it recorded of the prototype is kept below.

### What the design answers

| Question of the task | Answer | Where |
| --- | --- | --- |
| 1. The interface | One trait, `PruneStore`, on `FileStore`, used through generics: `old_runs`, `run_standing`, `remove_run`, `remove_run_logs`, `sweep_leftovers`, `runs_size`. Runs are named by `RunRef`; the candidates come from folder names alone, the oldest first; the standing gives the status and the two times of a finished run; every removal answers what it freed. One new error enum, `PruneError`; `StorageError` keeps its six variants. The store takes no retention rule | Specification, sections 5 and 12; D1 to D4, D19 |
| 2. A second process beside the daemon | A run is over when it has no marker and a finished run state; nothing else is asked. The removal is one rename of the run folder to `.<run id>.removed` and then the removal of that folder. Every reader sees the run whole or not at all | D5 to D8; section 9, both tables |
| 2. The points of death | R0 before the rename: nothing changed. R1 to R3 after it: every reader of 110, 111, 112 and 114 answers “nothing there”, and the next sweep removes the rest | Section 9; cases 26, 36, 58 |
| 2. A run that the daemon creates or takes meanwhile | A creation one moment before its marker is a folder without `run.json`: kept, because its run id is young. With the marker: kept. A run that is taken has its marker | Section 9, second table; D7; cases 59, 60 |
| 3. What is never removed | Markers; anything of a run with a marker; runs that are not finished or blocked; workflow and space folders; everything below `workflows`, the audit trail included; anything outside the data root | PN1 to PN7; A1 |
| 4. Temporary files of a dead process | In `active`, a regular file `.<marker name>.tmp` whose run id is older than one hour against the `now` argument. No lock, no file date, no clock. Inside a run folder they go with the folder; a temporary log goes with the logs | D9; PW3; A12 |
| 5. Links and foreign entries | No link below the data root is gone through: a look before every descent and every removal. A link in the place of a folder blocks the run or is foreign; links inside a removed run folder are removed as links. A name the cleanup does not recognise is never removed. A name that is not UTF-8 is foreign | D11, D12; PK1 to PK5; section 6 |
| 6. Time | Only the `now` argument and the creation time in a run id | PG3; section 7, “old at `now`” |
| 7. Cost | Memory of one page whatever the history holds; no file is read but one `run.json` per run asked; everything that walks or removes a tree runs on a blocking thread | D14; PB1 to PB5; section 10 |
| 8. “Visible in history” | 230’s: the cleanup is a run of `system/prune`, and its step log holds the report. 113 returns the numbers and leaves no trace of a removed run | D15; A11 |
| 9. Merged specifications and frozen tests | No statement and no frozen test changes. Three descriptive sentences read differently | Section 3 |

### The six points that were open when the design was paused

| Point | Decision | Reason |
| --- | --- | --- |
| Something already at the parked name | The cleanup does not look there; the rename decides. An empty folder is replaced; a folder with content, a file or a link refuses the rename, which is the error `Park` with nothing changed. A parked folder with content is what an earlier cleanup left, and `sweep_leftovers`, which 230 calls first, removes it (PR5, A8) | Measured: the rename refuses in exactly these cases. Removing the old parked folder inside `remove_run` would be a second way to remove a tree, with its own points of death, for a case that the sweep already covers |
| `freed` after a removal that failed half way | A removal that failed reports nothing; the sweep that finishes it counts what it finds then. The sum is a lower bound and never too high (PR6, A9) | An exact number would need a second walk on the path of failure and a field in the error |
| The size of one run without removing it | Not in the interface (A14) | The concept names no dry run, and no rule of 130 needs it: `max_size_mb` works from `runs_size` and the `freed` of each removal (PZ4) |
| `bytes` | The sum of the lengths of regular files, with the number of entries beside it (D16, A9) | The same on every file system, so a test can expect an exact number. The blocks a file takes are closer to “size on disk” but differ between APFS and ext4 |
| `reused_from` | The store does not look at it; a note for 203 (A10) | Finding the runs that a later run names would mean reading every step state of every kept run, the whole history, each night |
| The quadratic walk | Accepted: every page is one pass over all names, 55 to 57 ms for 100 000 names (A14). A walk can start at a time | The same decision as A1 of 114: no index and nothing kept between calls. A nightly cleanup with `keep_runs` reads about one page more than it removes |

### The board notes

- **111, code review 1, finding 1** (a link placed by hand is followed, also by removals). Answered for the cleanup: D11 and PK1 to PK5, with the cases 14, 15, 22 to 24, 32, 33, 43 to 45, 48, 49 and 51 to 53, each with a link that leads into a second temporary folder. The methods of 110, 111 and 112 are not changed here: the task `116-state-links` is proposed for them.
- **112, one rule of the crate on links.** Stated once as A5, for the person; 113 keeps it for everything it does.
- **114, section 12, note 4, and design review 2, finding 9.** The rule is about markers: no marker is written or removed (D6, PN1), and an old temporary file of a marker is removed (D9, PW3). A marker without a run stays for the daemon; the cleanup answers `Marked` for it (case 19).
- **110, section 12.** “A run with a marker is never removed” is PN2. “The folders that an interrupted creation left are removed by the same rules as runs”: the store removes them once they are old and 230 decides whether they wait for `keep_runs` (section 12, “What 230 gets”).
- **111, section 12.** Nothing below `workflows` is looked at (PN5).
- **114, design review 1, A1** (run folders by month). Not changed here; D18 says why the removal does not make it harder.

### Decisions a reviewer may want to question

1. `remove_run` weighs the run folder before the rename and not after it (PR3). After the rename the weight would be of exactly what is removed; before it, a folder that cannot be walked is left whole and visible and is not parked half way.
2. A damaged `run.json` is removed like a leftover once it is old, and a newer format never (A3). The first is cheap to remove and noisy to keep; the second would let an older Pero delete what a newer one can read.
3. The whole of `remove_run` runs on the blocking thread, the examination included (PT2), so that no change of thread lies between the examination and the rename. Only `run_standing` runs in place.
4. `old_runs` lists a run whatever it holds and reads nothing (PO5). The other choice, a listing that already says how each run stands, would read one file for every run of a page also when 230 only wants to walk past.
5. The sweep has no age for a parked folder (PW6): it is garbage from the moment of the rename. That is what makes two cleanups at once able to disturb each other (A13).

### What was run

Everything on macOS (Apple silicon, APFS), with the pinned toolchain 1.101.0, in a release build. **Nothing was run on Linux**, and nothing on another file system.

A throwaway program, `target/design1-113/proto/src/main.rs`, with the real `FileStore` of the merged crate as a path dependency. It is not committed. Every rename and removal goes through one guard that works only below `<its own tempfile::TempDir>/data` and compares canonical paths before each call; the one argument is the name of a mode; no signal is sent and no process is started. Built once with `cargo build --release --offline` into `target/design1-113/build` (exit code 0), and started three times under `perl -e 'alarm shift; exec @ARGV'`. All three ended by themselves with the exit code 0; no alarm fired and nothing was stopped.

Run 1, `probe` (`target/design1-113/probe-1.log`):

- **A parked run folder is no run for any reader.** With the folder renamed to `.<run id>.removed`, whole or with a part of its content removed: `run_state`, `run_context` and `step_state` give `None`, `step_states` gives no states, `step_result` gives `None`, `workflow_copy` gives `CopyMissing`, `read_log` gives `NoStepState`, `take_run` gives `NotActive`, `active_runs` is unchanged, and `list_runs` in both scopes, with and without `active_only`, lists the other runs with no unlisted run, no foreign entry and no cut. The same after the parked folder is gone.
- `create_run` works in a workflow folder that holds a parked folder, and accepts the id of the removed run again.
- A log file that was opened before the removal is still read to its end afterwards.
- A temporary file `.<marker name>.tmp` in `active` is passed over by `active_runs` and by `list_runs` with `active_only`.
- **Links.** With a link to a folder, a link to a file and a dangling link inside the output folder of a step, all leading into a second temporary folder: the walk counts them as entries and does not descend, the tree removal removes the links, and the second folder is unchanged. With a link in the place of a run folder: the look says it is a link; a rename moves the link itself; `std::fs::remove_dir_all` on it removes the link alone; the second folder is unchanged. A link in the place of a workflow folder is one foreign entry for `list_runs`.
- **A rename onto an entry at the parked name:** onto an empty folder it succeeds and replaces it; onto a folder with a file it fails with `DirectoryNotEmpty`; onto a regular file and onto a link it fails with `NotADirectory`. The run folder is untouched after each failure.
- **A folder with the mode 555 inside a run folder:** the rename succeeds, the tree removal fails with `PermissionDenied` and leaves the parked folder with a part of its content; after the mode is set back the removal succeeds.

Run 2, `cost-small`, 2 000 run folders (`target/design1-113/cost-small-1.log`): a check that the cost program works.

Run 3, `cost`, 100 000 run folders in one workflow folder (`target/design1-113/cost-1.log`, 107 s in all, under `/usr/bin/time -l`). Each run folder held `run.json`, `context.json` and one log of 2 000 bytes. One run on a machine under load, so the numbers say the order of size and no more:

| What | Time |
| --- | --- |
| Building the 100 000 run folders | 49.8 s |
| One pass over 100 000 names, every name checked as a run id, the 1 000 oldest kept | 55 to 57 ms |
| The standing of 1 000 runs: 5 looks and 1 read each | 89 to 117 ms |
| The logs of 1 000 runs removed: 2 listings, 1 look and 1 removal each | 140 ms |
| 1 000 run folders removed: 1 rename, 1 walk for the size and 1 tree removal each | 622 to 691 ms |
| The size of everything below `runs`: 98 000 run folders left, 588 002 entries, 272 636 000 bytes | 11.4 s |
| The temporary folder removed by its owner at the end | 43.8 s |

The most memory the process held was 2.5 MB (maximum resident set size 2 506 752 bytes).

### What the prototype is not

- It is not the interface of the specification: it probed the steps (look, rename, walk, tree removal) and the merged readers, not `PruneStore`, which does not exist yet. The prototype’s standing made 5 looks; the specification asks for 7, with the looks at the space folder and at `active`, which the prototype skipped.
- The prototype weighed after the rename; the specification weighs before it (PR3). The order was changed by reading, not by a run.
- The tables of section 9 for `remove_run_logs` and `sweep_leftovers`, and the row of the daemon between two looks, were decided by reading the specifications of 110, 112 and 114; the cases 59 to 64 check them with the switch.
- Not run: anything on Linux; a pass over many workflow folders; two real processes.

### Proposed task

- **`116-state-links`**, crate `pero-state`: bring the methods of 110, 111 and 112 to the rule of A5. It depends on 113 and on the answer of the person to A5, changes statements of merged specifications and so goes through specification review. Nothing on the board waits for it. The number 115 is taken by `115-state-log-open`. Specification, section 12.

No split and no contracts task.

### For the person

A1 to A6 of the specification, each with its choices and what each costs in `docs/open-questions.md`: no removal of the audit trail; a run that is not finished and has no marker is never removed; damaged against newer format; a folder with the mode 555 makes the removal fail; the rule of the crate on links with `116-state-links`; the grace period of one hour.

### Left behind

- `target/design1-113/` in the worktree, 108 MB, ignored by git: `proto/` (the program, its manifest and a copy of `Cargo.lock`), `build/` (the build output), the logs `build-1.log`, `probe-1.log`, `cost-small-1.log` and `cost-1.log`, and `open-questions-section.md`, the text that was appended to `docs/open-questions.md`. Nothing was deleted there; it goes with `cargo clean` or with the worktree.
- Nothing in the system temp directory: every run ended with the exit code 0 and each temporary folder was removed by the `tempfile::TempDir` that made it. The two folders that `probe-1.log` names were checked and are gone.
- No process of this session is left running.
- Nothing could only be deleted with `rm`, and `rm` was not run.
