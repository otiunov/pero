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

## Design 2

Design, pass 1, iteration 2, after `design-review-1.md` (changes requested: one P0, one P1, three P2, twelve P3). Read first: the review in full; then, for the decisions, `crates/pero-platform/src/lib.rs` (what it offers for the user of the process), `crates/pero-state/src/file/io.rs` (what of `std::os::unix` the crate already uses), the frozen case 81 of 010 (what it forbids outside `pero-platform`), contract 012 (`reused_from`) and the unit test of case 53 of 114.

### How each finding was resolved

1. **P0 (a), outside the data root when a folder is swapped during a call: bounded and said, not closed with handles.** The store itself refuses: `remove_run`, `remove_run_logs` and `sweep_leftovers` begin with one look at the data root and answer `PruneError::NotOwner` when the effective user of the process (`pero_platform::current_uid`, which exists) is not its owner, root included (D21, PG7, S8, section 5.3). Reason: whoever can swap a folder below the data root can write there and has the rights of the daemon’s user already, so with this rule the cleanup has no right that such a process lacks. The three statements no longer promise more than the code keeps: PK5 names three cases (a tree that lies still; a tree changed by the daemon, the wrapper and the steps as the concept lets them; a process that swaps an entry during a call, where the last part of a path is safe and a folder above it is not), and S6 and PN6 refer to it. The looks at `RUNS`, the space folder and the workflow folder are repeated after the weighing, directly before the rename (PR3, PR4) and before every tree removal of the sweep (PW2), so the window is a few system calls and never the walk of a tree. Section 12 tells 230 what it gets and must do; A16 puts the question to the person, with the platform task as a choice. Cases: 89 and 90 (a swap before the repeated looks, into a second temporary folder that stays unchanged), 91 (the refusal, with a user id that a unit test tells the `Io`), 95 (by reading: the limit is named and nothing stands between the looks and the operation).
   **P0 (b), a run with a marker: closed.** The marker is looked at once more after the read, whatever the state says (D5, PS8). The order of the looks is `RUNS`, the space folder, the workflow folder, `DIR(r)`, `ACTIVE`, `MARKER(r)`, `RUN(r)`, the read, `MARKER(r)` again (PS10: 8 looks and 1 read). Section 9 goes through the daemon’s writers again with it and has a row for the cleanup that is held up for the whole life of a run. Cases 87 and 88; the counts of 56 to 58 and 60 to 62 moved.
2. **P1, the size: the store answers the space on disk.** `TreeSize` has a third field, `on_disk`: 512 times the blocks that the system reports for every entry, folders and links included, read with `std::os::unix::fs::MetadataExt`, which is allowed in this crate (the frozen case 81 of 010 forbids only `unsafe_code` and `target_os` outside `pero-platform`, and the crate uses `FileExt` already). `bytes` and `entries` stay beside it because they are exact (D16, section 5.1, section 7, PZ4, A9). Section 12 names `on_disk` for `max_size_mb` and for the report. The cases compare `bytes` and `entries`; `on_disk` is compared by case 85 alone, on synced files.
3. **P2, the rerun: said, and put to the person.** The data root does say which runs are reused (the step states of the runs with a marker); the store does not read them, as the simplest decision (D22). The consequence is stated, the wrong reason is gone, the note for 203 fits contract 012 now, and A10 is a question for the person with three choices and a conditional task.
4. **P2, case 74:** the pattern is `-e 'fs::remove_file' -e 'fs::remove_dir' -e 'fs::rename'`, and the expectation speaks of files that are not named `tests.rs`. Run on the merged code: one such match, `src/file/io.rs:217`.
5. **P2, names that are not UTF-8:** case 92, kind U, in the form of case 53 of 114: a verdict on Linux, and on macOS a line on standard error that it gave none. Case 79 stays.

### The P3 findings, one line each

- 6: taken. Section 9 says what a call that reads two files can see; noted for 151 and for the backlog of 114 in section 12.
- 7: taken. PR4 answers `Kept(Absent)` when the weighing finds nothing; PW5 names a look.
- 8: taken. The sentence on logs is limited to attempts with an end time, and the edge of 112 is named.
- 9: taken. Section 12 has the two rules for 200, 201 and 210; D7 and section 9 name them, and so do A6 and A7 in `docs/open-questions.md`.
- 10: taken, all four: (i) the log file of the daemon is 230’s own and no state; (ii) a parked folder that cannot be removed stays in the size; (iii) a cleanup by hand is a run of no workflow, for 230 to put to the person; (iv) two cleanups can count a removal twice (D20, A13).
- 11: taken. A walk from a time uses a run id one second earlier.
- 12: taken. Section 10 and A14 have the numbers for 525 000 run folders; section 4 says that the cleanup has its own selection; section 11 says that nothing of `history.rs` is made generic.
- 13: taken. Section 3 says “from the merge of 113” for each passage.
- 14: taken. T5 and case 36 use a guard that sets the mode back when it is dropped.
- 15: taken, but for three statements. PW6: case 46 sweeps at `Timestamp::UNIX_EPOCH` first. PS6: case 86. PS8 with nothing at `ACTIVE`: case 88. PO7 and the “gone” half of PW5: case 93. PT1 on a runtime: case 2 polls once. Answered: PZ3 stays by reading, because the size is calls of *weigh* and each is one file operation, so the action of L4 cannot stand inside a walk; PT3 and PT4 stay by reading, as in 114.
- 16: taken. Section 7 says that the weight and the tree removal do not stop at a mount point.
- 17: taken. A15 says that the assumption on a listing is checked nowhere and why it is harmless.

### Changes that no finding asked for

Each follows from one of the findings above and is small; they are listed so that the second review does not have to find them.

- The helper *remove tree* also says when nothing was at the path (section 4). PW5 says exactly what “gone” means in the sweep, at a look, a listing, a weighing and a removal, and PR6 says what `remove_run` answers when the parked folder is gone at the tree removal: `Removed`. Without it case 93 could not tell right from wrong. It rests on the documentation of `std::fs::remove_dir_all`, which returns “not found” only when nothing was removed; cases 62 (c), 65 and 93 (c) check it on both systems.
- PW2: a repeated look that finds nothing passes the parked folder over; one that finds something else is a failure.
- PR4: a repeated look that the storage refuses ends the call with `PruneError::Storage`.
- Section 4: the documentation of `PruneStore` in the code says for whom the store removes and names the limit of PK5 (case 95).
- Case 1 checks the text of `NotOwner`; case 94 is a new command, `grep` for `current_uid` and `MetadataExt`, which gives no match on main today.

### What changed and what is byte-identical

Compared with `target/design2-113/spec-it1.md` and `test-cases-it1.md`, the copies of iteration 1, by `target/design2-113/compare.py`.

Specification, sections that are byte-identical: 5.2 (the trait: no signature changed), and in section 8 “The runs, the oldest first”, “Removing the logs of a run” and “The thread”. Every other section has at least one changed line. By statement:

- Identical: D1 to D4, D6, D8 to D10, D12 to D15, D17 to D19; S1 to S5, S7; T1 to T4, T6; PG1 to PG6; PO1 to PO8; PS1 to PS3, PS9; PR1, PR2, PR5, PR7, PR8; PL1 to PL7; PW1, PW3, PW4, PW6; PZ1 to PZ3; PK1 to PK4; PN1 to PN5, PN7; PT1 to PT5; PB1, PB3 to PB5; PX2.
- Changed: D5, D7, D11, D16, D20; S6; T5; PS4 to PS8, PS10; PR3, PR4, PR6, PR9; PW2, PW5; PZ4; PK5; PN6; PB2; PX1. PS4 to PS8 carry finding 1 (b): each of the four standings without a marker, `Leftover`, `Damaged`, `Finished` and `Unfinished`, is answered only after the second look at the marker, where iteration 1 made that look for `Unfinished` alone.
- New: D21, D22; S8; PG7; `TreeSize::on_disk`; `PruneError::NotOwner`.
- Sections 1, 3, 4, 7, 9, 10, 11, 12 and 13: changed as the findings say. Section 13: A1, A5, A6, A9, A10, A13 and A15 changed, A16 is new, and the entries for the person are A2, A3, A4, A5, A10 and A16.

Test cases: 95, where iteration 1 had 84. No number moved.

- Changed: 1, 2, 36, 39, 46, 56, 57, 58, 60, 61, 62, 64, 65, 70, 74, 76, 79; the head, two conventions (`weight`, and the numbers of the file operations) and the coverage table.
- New: 85 and 86 (kind A), 87 to 93 (kind U), 94 (kind C), 95 (kind R).
- Byte-identical: every other case, and the whole sections “Removal safety of the tests”, “The runs, the oldest first” (6 to 16), “How a run stands” (17 to 24), “Removing the logs of a run” (40 to 45) and “The size” (52 to 55). Case 59 is unchanged in its text: operation 9 of `run_standing` was and is the second look at the marker.
- By kind: 57 A (1 to 55, 85, 86), 20 U (56 to 68, 87 to 93), 8 C (69 to 75, 94), 10 R (76 to 84, 95). The acceptance target is still `tests/acceptance/tests/state_prune/`.

`docs/open-questions.md`: the section `## 113-state-prune` was rewritten as a whole; nothing else of the file changed.

No sentence of a merged specification changes beyond the three descriptive passages of section 3, which iteration 1 had already; two of them read differently now (the crate documentation names the owner, L2 names `current_uid` and `MetadataExt`, L4 counts five helpers). No frozen test changes.

### Proposed tasks

- `116-state-links`, crate `pero-state`: on the board already; after 113; waits for A5.
- `platform-open-beneath`, crate `pero-platform`, and after it `state-prune-handles`, crate `pero-state`: only if the person asks for them in the answer to A16. 113 does not depend on them.
- `state-prune-reused-runs`, crate `pero-state`: only if the person chooses (b) of A10.

No split and no contracts task.

### For the person

A2 (with the second effect: such a run stands as running in every run list), A3, A4, A5 (the rule holds for links that lie still), A10 (may retention remove a run that a rerun reuses: three choices) and A16 (who may run the cleanup: only the owner of the data root, or anybody, with a platform task). For 230 to put: what a cleanup by hand leaves in the history.

### What was run

No probe and no prototype in this iteration, so nothing was removed anywhere. Read-only commands: `grep` over `crates/pero-state/src`, `crates/pero-platform/src` and `crates/pero-contracts/src`, and reads of the files named above. The four files were edited by small scripts under `target/design2-113/` that open only the three files of `tasks/113-state-prune/` and `docs/open-questions.md`; one of them counts the cases by kind. Nothing of this design was run on Linux, as before (A15). The probes of the review under `target/dr1-113/` were not run again.

### Left behind

- `target/design2-113/` in the worktree, about 200 KB, ignored by git: the copies of iteration 1 (`spec-it1.md`, `test-cases-it1.md`), the edit scripts (`edit_spec.py`, `edit_spec2.py`, `edit_spec3.py`, `edit_spec4.py`, `edit_fix5.py`, `edit_cases.py`, `edit_oq.py`), the texts they insert (`spec-tail.md`, `oq-section.md`) and `compare.py`.
- `target/design1-113/`, 108 MB, as iteration 1 left it.
- Nothing in the system temp directory, no process left running, and `rm` was not run.

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` of design iteration 2 (approved in `design-review-2.md`), before development and without reading `crates/pero-state/src`. The branch was first updated with main 5fd30e1 by a merge commit (eed8664), which was clean.

### Files

All new, in the new target `tests/acceptance/tests/state_prune/`. No file that existed under `tests/acceptance/` changed, and neither `tests/acceptance/Cargo.toml` nor `Cargo.lock` needs a line: Cargo finds the target by its `main.rs`, and `pero-state`, `pero-contracts`, `serde_json`, `tempfile` and `tokio` are there already.

| File | Lines | Tests | Holds |
| --- | --- | --- | --- |
| `main.rs` | 61 | 0 | The rules of the target (T1 to T6, how the tests call and compare) and the modules |
| `support.rs` | 1204 | 0 | `Tmp` (the temporary folder, `ROOT`, the check of T3, the calls of the six methods), `Out` (the second temporary folder and its picture), the conventions of the test cases (`id`, `r`, `rr`, `start`, `old`, `young`, `later`, `state`, `context`, `made`, `full`, `hand`, `hand_marker`, `empty`, `weight`), `ready`, `outside_runtime`, and what the errors are compared by |
| `scenes.rs` | 181 | 0 | `FIVE`, `STANDINGS`, the five start states of the cases 22 and 32, the start of the cases 40 and 41 |
| `interface.rs` | 484 | 5 | Cases 1 to 5 |
| `oldest.rs` | 315 | 12 | Cases 6 to 16 |
| `standing.rs` | 271 | 14 | Cases 17 to 24 and 86 |
| `removing.rs` | 609 | 19 | Cases 25 to 39 |
| `logs.rs` | 230 | 8 | Cases 40 to 45 |
| `sweeping.rs` | 260 | 9 | Cases 46 to 51 |
| `size.rs` | 269 | 6 | Cases 52 to 55 and 85 |

3884 lines, 73 tests for the 57 cases of kind A. Every case has one test, but for the cases that `test-cases.md` itself divides: 15 and 53 (two tests each), 22 and 32 (five each), 23 (two), 44 (three), 50 (four). That is 16 tests more than cases.

### The tests, by case

The number in a test name is the number of its case; a letter is the part of a divided case.

`interface.rs`:

- 1: `case_01_the_names_of_section_5_are_exported_from_the_crate_root`
- 2: `case_02_the_interface_is_used_through_a_generic_bound_and_in_a_local_task`
- 3: `case_03_without_a_data_root_every_method_answers_that_nothing_is_there`
- 4: `case_04_the_three_reading_methods_change_nothing`
- 5: `case_05_a_second_store_value_gives_the_same_answers_and_nothing_is_kept_between_calls`

`oldest.rs`:

- 6: `case_06_a_page_holds_the_oldest_runs_and_names_its_last_run_when_one_follows`
- 7: `case_07_the_limit_0_is_taken_as_1`
- 8: `case_08_one_answer_holds_at_most_1000_runs`
- 9: `case_09_the_order_is_by_run_id_then_space_then_workflow`
- 10: `case_10_after_is_compared_by_the_order_alone_and_need_not_name_a_run`
- 11: `case_11_a_walk_gives_every_run_exactly_once_whatever_the_limit_is`
- 12: `case_12_a_run_folder_is_listed_whatever_it_holds`
- 13: `case_13_nothing_outside_runs_is_looked_at`
- 14: `case_14_what_is_not_of_the_layout_is_counted_and_never_gone_through`
- 15: `case_15_a_regular_file_at_runs_is_not_a_folder`, `case_15_a_link_at_runs_is_not_a_folder_and_is_not_gone_through`
- 16: `case_16_removing_runs_of_an_earlier_page_does_not_disturb_the_later_pages`

`standing.rs`:

- 17: `case_17_the_eight_standings`
- 18: `case_18_a_run_without_a_folder_is_absent`
- 19: `case_19_anything_at_the_place_of_the_marker_makes_the_run_marked`
- 20: `case_20_the_status_and_the_times_of_a_run_state_are_answered_as_they_are_written`
- 21: `case_21_a_run_state_that_is_not_valid_makes_the_run_damaged`
- 22: `case_22_a_a_link_at_runs_blocks_the_run`, `case_22_b_a_link_at_the_space_folder_blocks_the_run`, `case_22_c_a_link_at_the_workflow_folder_blocks_the_run`, `case_22_d_a_link_at_the_run_folder_blocks_the_run`, `case_22_e_a_regular_file_at_the_run_folder_blocks_the_run`
- 23: `case_23_a_a_regular_file_at_active_blocks_the_run`, `case_23_b_a_link_at_active_blocks_the_run_and_is_not_gone_through`
- 24: `case_24_a_link_at_the_place_of_the_run_state_blocks_the_run`
- 86: `case_86_a_run_state_of_another_space_or_workflow_blocks_the_run`

`removing.rs`:

- 25: `case_25_a_finished_run_is_removed_with_its_weight_whatever_the_time_is`
- 26: `case_26_every_reader_answers_that_nothing_is_there_for_a_removed_run`
- 27: `case_27_a_run_with_a_marker_is_kept_whatever_its_run_state_says`
- 28: `case_28_a_run_that_is_not_finished_is_kept_however_old_it_is`
- 29: `case_29_a_leftover_is_removed_only_when_its_run_id_is_old`
- 30: `case_30_a_damaged_run_is_removed_only_when_its_run_id_is_old`
- 31: `case_31_a_blocked_run_is_kept_however_old_it_is`
- 32: `case_32_a_nothing_is_removed_through_a_link_at_runs`, `case_32_b_nothing_is_removed_through_a_link_at_the_space_folder`, `case_32_c_nothing_is_removed_through_a_link_at_the_workflow_folder`, `case_32_d_nothing_is_removed_through_a_link_at_the_run_folder`, `case_32_e_a_regular_file_at_the_run_folder_is_not_removed`
- 33: `case_33_a_link_inside_a_removed_run_folder_is_removed_as_a_link`
- 34: `case_34_a_run_without_a_folder_is_kept_as_absent_and_no_folder_is_made`
- 35: `case_35_what_lies_at_the_parked_name_is_left_to_the_rename`
- 36: `case_36_a_folder_that_cannot_be_written_leaves_the_parked_folder_for_a_later_sweep`
- 37: `case_37_the_folders_above_a_removed_run_stay_also_when_they_are_empty`
- 38: `case_38_everything_in_the_run_folder_goes_with_it_whatever_its_name_is`
- 39: `case_39_the_size_after_a_removal_is_the_size_before_minus_what_was_freed`

`logs.rs`:

- 40: `case_40_the_logs_and_the_temporary_logs_of_every_step_folder_are_removed_and_nothing_else`
- 41: `case_41_a_run_without_its_logs_is_read_as_before_and_its_log_is_missing`
- 42: `case_42_the_logs_of_a_run_that_is_not_finished_are_kept`
- 43: `case_43_only_a_regular_file_with_a_log_name_is_removed`
- 44: `case_44_a_a_link_at_steps_blocks_the_removal_and_is_not_gone_through`, `case_44_b_a_regular_file_at_steps_blocks_the_removal`, `case_44_c_a_run_without_steps_has_no_logs`
- 45: `case_45_an_entry_of_steps_that_is_no_step_folder_is_passed_over_with_everything_in_it`

`sweeping.rs`:

- 46: `case_46_a_sweep_removes_every_parked_folder_and_the_old_temporary_files_of_markers`
- 47: `case_47_a_temporary_file_of_a_marker_is_removed_only_when_its_run_id_is_old`
- 48: `case_48_nothing_else_in_active_is_removed`
- 49: `case_49_nothing_with_a_parked_name_is_removed_unless_it_is_a_folder_in_a_workflow_folder`
- 50: `case_50_a_a_sweep_works_in_runs_and_in_active`, `case_50_b_a_sweep_works_in_runs_when_nothing_is_at_active`, `case_50_c_a_regular_file_at_runs_ends_the_sweep_before_anything_is_removed`, `case_50_d_a_regular_file_at_active_ends_the_sweep_before_anything_is_removed`
- 51: `case_51_a_link_inside_a_parked_folder_is_removed_as_a_link`

`size.rs`:

- 52: `case_52_the_size_is_the_weight_of_everything_below_runs_and_of_nothing_else`
- 53: `case_53_a_regular_file_at_runs_is_not_a_folder`, `case_53_a_link_at_runs_is_not_a_folder_and_is_not_gone_through`
- 54: `case_54_runs_itself_is_not_counted_and_an_empty_folder_weighs_one_entry`
- 55: `case_55_the_answers_do_not_depend_on_whether_a_call_is_made_on_a_runtime`
- 85: `case_85_the_space_on_disk_is_the_blocks_that_the_system_reports`

### How they were checked

The target cannot build against the product before development: `PruneStore` and the other names of section 5 do not exist. So it was built and run in a scratch workspace under `target/acc-113/ws/`, which git ignores and which is not committed:

- `standin-state`: a package whose library is named `pero_state`. It re-exports the real `pero-state` by path and adds the interface of section 5 with an implementation for `FileStore` that I wrote from sections 5 to 8. It is not the product. It takes its data root from `FileStore::data_root`, refuses a root that does not lie below the system temp directory, and makes the same check before every rename and every removal.
- `accept`: a package whose library `pero_acceptance` includes the real `tests/acceptance/src/state.rs` by path, and whose test target is the real `tests/acceptance/tests/state_prune/main.rs` by path.

Run there, each with a time limit and its output in `target/acc-113/logs/`:

- `cargo check --tests`, and `cargo clippy --all-targets -- -D warnings` with the `clippy.toml` of the repository, for macOS and for `--target x86_64-unknown-linux-gnu`: clean. `rustfmt --check` on the target and `cargo fmt --all -- --check` in the real workspace: clean.
- The test binary against the stand-in, on macOS (APFS): 73 passed, four times, once of them with `--test-threads=1`.
- Seeded faults: the stand-in has 145 faults, each switched on alone by an environment variable that only the stand-in reads. The tests caught 134. Every test but that of case 1, which checks names, constants and texts, fails for at least one fault.
- Four variants that the specification allows, which must pass and do: the listings sorted, the listings in reverse order, a tree removal that removes everything it can before it gives its refusal, and one that refuses before it removes anything.

The 11 faults that the tests do not catch, and why:

- The oldest-first order taken as run id, workflow, space (PO3). The addresses of case 9 do not tell the two orders apart: where two of them have the same run id, the space and the workflow rise together. Two addresses such as `rr(a, w, 1)` and `rr(b, v, 1)` would. The cases 10 and 11 do not tell them apart either. This is a gap of the test cases; I added no address, because the start state of a case is the case.
- `started_at` of `Finished` taken from the run id and not from the file (PS8). `state(r, status)` of the conventions has `started_at` equal to the start of the id, so no state of a case has two different values.
- A damaged run answered as `Damaged` although it has a marker (PS8, PN2). No case of kind A has a damaged run with a marker; case 19 has the marker with a finished run, an unfinished run and a leftover. Unit case 87 (c) has it.
- The second look at the marker left out (PS8). Only a marker written during the call can show it: the unit cases 59, 87 and 88.
- The sweep going through a link at `RUNS`, and through a link in the place of a space folder (PK2, PW4). Case 49 has a link in the place of a workflow folder, which is caught, and case 50 (c) a regular file at `RUNS`. No case of kind A has the two other links for the sweep.
- The sweep removing a temporary file inside a run folder (PW4). No start state of a sweep case has such a file.
- `on_disk` counting the blocks of files only. On APFS a folder and a link report no blocks, so the answers are the same here. On a file system whose folders report blocks, case 85 tells them apart.
- The work done on the calling thread also on a runtime (PT2), and the size passing over dot names only when it is called on a runtime. Case 55 compares the answers on a runtime and outside one; the first is not visible in an answer (case 80, by reading), and the state of case 55 holds no dot name when the size is asked.
- The check of the owner left out (PG7). No test can run as another user than the owner of its temporary folder, as the head of the test cases says; case 91 stages it in a unit test.

### Readings of the specification

- Cases 2 and 55, “through `ready`” inside a test that runs on a runtime: five of the six methods are ready at their first poll only outside a runtime (PT2). So these calls are made on a thread of the test that no runtime has entered (`support::outside_runtime`, a scoped thread that asserts that `Handle::try_current()` fails, and is joined before the test goes on). That keeps one test for each of the two cases. `run_standing` is also polled once on the runtime itself, as case 2 says.
- `full(r, status)`: “that step state holding one ended attempt” is written with the status `Success` and one attempt, number 1, with an end time and the exit code 0.
- “Unchanged” and “exactly X is gone” compare `pero_acceptance::tree` as the conventions say, and beside it the kind of every entry, its permission bits and the text of every link. That is more than the convention asks and follows from S5 and PR7: no mode is changed, and a link is still a link.
- Case 1 also compares the texts and the sources of `NotAFolder`, `Park`, `RemoveFolder` and `Storage` with section 5.3, beside the text of `NotOwner` that the case names.
- Case 37, “`WF` and `RUNS/team` are empty folders”: `RUNS/team` holds `WF`, so it cannot be empty while `WF` stays. The test asserts that `WF` is an empty folder and that `RUNS/team` is a folder that holds `WF` and nothing else.
- Case 36, the guard: when it is dropped it sets the mode 755 on `locked` below `PARKED(r(0))` when the folder is there, and else below `DIR(r(0))`, as the case says. When the folder is at neither path, which only a store that parks under a wrong name brings about, the guard looks for a folder `locked` of the mode 555 in the data root of the test, following no link, and sets it back there. Without that, such a store leaves a temporary folder that cannot remove itself: two of the fault runs showed it (below, “Left behind”). The step of the test itself still asks for the path below `PARKED(r(0))`.
- Case 36, a system where it cannot run: before the call the test tries to write a file into the folder of the mode 555. When that succeeds, as for the user root, the test fails and says why.
- Case 85: both ways of failing, a sum that differs between two readings and an `on_disk` below 1 048 576, say that the file system reports the blocks of a file late (N5 of design review 2).
- Smaller choices where a case leaves a detail open: the temporary marker file of case 47 holds 3 bytes; `.hidden` of case 14 is an empty folder; `OUT/wf`, `OUT/space` and `OUT/runs` hold copies of a run folder like `OUT/run`; the link that leads nowhere in case 33 leads to a name of `OUT` that does not exist; `old(n)` and `young(n)` are computed with the literal 3 600 seconds and not with `PRUNE_GRACE`, so that a wrong constant fails the cases of the boundary and not only case 1.

### Not turned into a test as written

Nothing: all 57 cases of kind A have their tests. The gaps named above under “How they were checked” are gaps between the statements and the cases, not cases that could not be written.

### What the workspace check says until development

`cargo build --workspace --all-targets --locked` fails on this branch in the target `state_prune` of `pero-acceptance` alone, because the names of section 5 are not in `pero_state` yet. It is recorded after the commit, in the final message of this step. The four existing targets of the crate, `state_runs`, `state_workflows`, `state_history` and `state_logs`, build and pass by themselves.

### Left behind

- `target/acc-113/` in the worktree, ignored by git: the scratch workspace `ws/` with the stand-in (its build output was removed with `cargo clean`), the lists of faults, the script `run-faults.sh` that starts the test binary once for each fault and deletes nothing, and `logs/`.
- In the system temp directory, two temporary folders of case 36 that could not remove themselves, from the two fault runs that were made before the guard looked in the data root: `/private/var/folders/mz/nygtq4y91z9c06h2r53k5rkr0000gp/T/.tmpNtHqBD` and `/private/var/folders/mz/nygtq4y91z9c06h2r53k5rkr0000gp/T/.tmprUbiOJ`, a few kilobytes each. Each holds `data/runs/team/portal-export/2026-12-10T03-00-00Z_0000.removed/` of the fault that parks under a name without the dot. I set the mode of their folder `locked` back to 755 by hand with `chmod`, so that their owner can remove them; they can only be deleted with `rm`, so they stay for the person.
- No process is left running, no signal was sent, and `rm` was not run.

## Development 1

Development, iteration 1, from `spec.md` of design iteration 2 and the frozen acceptance tests of 38dd93b. Everything is in `crates/pero-state/`; no other crate, no contract, no manifest and no acceptance test changed.

### What was built

| File | Lines | What |
| --- | --- | --- |
| `src/prune_store.rs` (new) | 204 | The trait `PruneStore`, the values of section 5.1, and the documentation that says for whom the store removes and names the limit of PK5 |
| `src/file/prune.rs` (new) | 669 | The implementation: the selection and the pass of `old_runs`, the examination, `remove_run`, `remove_run_logs`, the sweep, the size, and the `impl PruneStore for FileStore` |
| `src/file/prune/tests.rs` (new) | 2224 | 43 unit tests |
| `src/file/io.rs` | +242 −6 | The five helpers *rename*, *remove tree*, *weigh*, *look with length* and *owner*; the user of the process; under `cfg(test)` the user id that a test tells an `Io` |
| `src/file/layout.rs` | +71 | The parked name, the log names, the temporary marker name, the space of a folder name, `parked_dir`, `listed_entry` |
| `src/error.rs` | +56 | `PruneError`, with the six variants and the texts of section 5.3 |
| `src/lib.rs` | +20 −9 | The module, the twelve exports, and the crate documentation as section 3 words it |
| `src/file.rs` | +1 | `mod prune;` |
| `src/file/blocking.rs` | +2 −2 | The comment at its head names the third `Worker` field |
| `src/file/history.rs` | +2 −2 | Visibility alone: `Foreign`, its field and `Foreign::add` are `pub(super)` |

`crates/pero-state/Cargo.toml` and `Cargo.lock` did not change: no dependency was added, and `tempfile`, `tokio` and `pero-platform` were there already (PX2).

The code and its tests are about 3 400 lines where section 12 of the specification estimated 1 200 to 1 400. The product code is about 1 300 lines; the rest is the unit tests, which hold the 20 cases of kind U and the gaps below.

### How the rules of removal are held in the code

- Every removal is one of four calls, all in `src/file/prune.rs`: `io.rename` and `io.remove_tree` in `remove_run`; `io.remove_tree` in `remove_parked`; `io.remove_file_found` in `remove_regular_file`, which is called for a log and for a temporary marker file, each after a look that showed a regular file.
- `check_owner` is the first file operation of `remove_run`, `remove_run_logs` and `sweep_leftovers`, and no reading method calls it.
- `look_above` (the looks at `RUNS`, the space folder and the workflow folder) stands directly before the rename in `remove_run` and directly before the tree removal in `remove_parked`; the weighing comes before it.
- The examination looks at the marker before the read and once more after it, for every standing but `Absent` and `Blocked`.
- A folder is listed only after `inspect` or a listing (`each_entry`, which gives the kind of the entry itself) showed a folder.

### Departures from the specification

None in behaviour. Four points of form that the reviewer should know:

1. **A sixth function in `io.rs`.** `remove_file_found` is the old `remove_file` with an answer: whether a file was there. `remove_file` calls it and drops the answer, so its nine callers are unchanged. PL5 and PW5 ask that a file that is gone at its removal is not counted, and `remove_file` could not say so; its signature could not change, because `src/file/workflows.rs`, which returns its result as it is, is not to be edited (section 11). It makes the same one system call, `std::fs::remove_file`, in the same place.
2. **`weigh` answers two weights**, that of the entry itself and that of everything below it. `remove_run` and the sweep use the sum. `runs_size` is one look and one call of `weigh` at `RUNS` and uses the second, so `RUNS` itself is not counted (PZ2) and an entry of `RUNS` whose name is not UTF-8 is counted too, which a listing through `each_entry` would have lost. Test cases, coverage of PZ3, speaks of “calls of *weigh*”; here it is one call, which is two file operations for the whole size.
3. **A refusal of the system inside a walk of `weigh`** is reported with the path that failed, as `StorageError::Inspect` for a look and `StorageError::ListFolder` for a listing. A failure of the switch is `Inspect` with the path of the call, as section 4 says.
4. **The user of the process** is asked through `Io::user`, which is `pub(crate)` and not private to the module, because `prune.rs` compares it. `pero_platform::current_uid` is named in `io.rs` alone (case 94), and the crate documentation says “the platform module” for that reason.

Where a unit case says that an action *removes* a file between two operations (61 (a), 63 (c)), the action of the test moves the file to a path of the test's temporary folder outside the data root. For the product the entry is gone all the same, and no test deletes anything itself.

### The unit tests, by case

All 20 cases of kind U have tests, in `src/file/prune/tests.rs`: 56 (two tests), 57, 58, 59, 60, 61 (two), 62, 63 (three), 64 (five: the start swept whole, and (a) to (d)), 65, 66, 67, 68, 87, 88, 89, 90, 91 (three), 92, 93 (two). Case 92 gave no verdict here: APFS refuses a name that is not UTF-8, and the test says so on standard error (`case 92 DID NOT RUN and gives no verdict`), as case 53 of 114 does. Case 91 (b) fails at its start when the test runs as root; it ran as a plain user.

Readings of cases:

- Case 63 (c): the action runs before the first look and moves away one fixed log, after the listing of the step folder has it. Whichever log is looked at first, that one is listed and gone at its look.
- Cases 64 and 93: which of two workflow folders is listed first is the order of the file system. The tests either accept both orders or ask `std::fs::read_dir` for the first name, which is the order the product meets while nobody changes the folder.
- Case 64 has its two workflow folders in one space.

### The eleven gaps of the acceptance tests

| Gap | Held by |
| --- | --- |
| The order taken as run id, workflow, space (PO3) | `the_oldest_first_order_compares_the_space_before_the_workflow`: `rr(a, w, 1)` and `rr(b, v, 1)`, in the comparison, in a page, at a page boundary and as a cursor |
| `started_at` taken from the run id | `the_times_of_a_finished_run_are_taken_from_the_run_state`: a run state whose start is 12 345 s after that of its id |
| `Damaged` although there is a marker | `a_damaged_run_with_a_marker_is_marked_and_kept`, and case 87 (c) for a marker written during the call |
| The second look at the marker left out | Cases 59, 87 and 88 |
| The sweep through a link at `RUNS` | `a_sweep_goes_through_no_link_at_runs` |
| The sweep through a link in the place of a space folder | `a_sweep_goes_through_no_link_in_the_place_of_a_space_folder`, which also has a link in the place of a workflow folder, and a link and a file with a parked name |
| The sweep removing a temporary file inside a run folder | `a_sweep_leaves_the_temporary_files_inside_a_run_folder` |
| `on_disk` counting the blocks of files only | **Not held on this Mac.** Case 65 compares all three fields of `weigh` with a sum that the test takes over every entry, folders and links included, on a synced file. On APFS a folder and a link report no blocks, so both sums are the same here. On a file system whose folders report blocks, ext4 for one, that assertion and the frozen case 85 tell them apart: the first Linux run is the verdict |
| The work done on the calling thread on a runtime (PT2) | `on_a_runtime_only_run_standing_works_on_the_calling_thread`: the switch of the store value fails every operation; the five methods succeed and the store value counts no call, and `run_standing` meets the switch |
| The size passing over dot names on a runtime | The same test compares the size with the weight of everything below `RUNS`, which holds a parked folder and a folder `.hidden`; `the_size_counts_names_with_a_dot_and_not_runs_itself` does it outside a runtime |
| The check of the owner left out (PG7) | Case 91 (a) and (b), with the user id told to the `Io`; (c) asserts that the answer without it is `pero_platform::current_uid()` |

Checked by seeding: twelve faults were put into `src/file/prune.rs` one at a time by `target/dev1-113/mut/run.py`, which restores the file after each (`cmp` against the saved copy: identical). The unit tests caught all twelve: the wrong order, `started_at` from the id, no second look, no owner check, `Damaged` answered before the second look, the sweep through a link at a space folder, a link taken as a folder at `RUNS`, `remove_run` in place on a runtime, no looks before the rename, no looks before the tree removal of the sweep, a young temporary marker file removed, and a link with a parked name removed. The last one was not caught at first and got its lines in the test of the space folder. With the fault “no looks before the rename” seeded, case 89 let the product rename and remove inside `OUT`, the second `TempDir` of that test, and nowhere else.

### What was run

On macOS (Apple silicon, APFS), toolchain as pinned. Logs are in `target/dev1-113/`.

- `scripts/check.sh`: green (`check-2.log`), 2 718 tests passed, none failed, none ignored. In it: the unit tests of `pero-state`, 132 passed (89 before this task, 43 new); `state_prune`, 73 passed.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean.
- The acceptance target `state_prune`, the built binary under `perl -e 'alarm shift; exec @ARGV' 300`, ten times, three of them with `--test-threads=1`: 73 passed every time, the same 73 lines; only the time differs. No alarm fired.
- `state_runs` 76, `state_workflows` 95, `state_history` 62, `state_logs` 67: all passed.
- The freeze: `git diff --exit-code 38dd93b HEAD -- tests/acceptance/tests/state_prune` gives no difference, and `git diff --name-status origin/main...HEAD -- tests/acceptance/` shows the ten added files and nothing else.
- The greps of the cases 74, 75 and 94: every `fs::remove_file`, `fs::remove_dir` and `fs::rename` outside files named `tests.rs` is in `src/file/io.rs` (three); no match for case 75; `current_uid` and `MetadataExt` outside `tests.rs` are in `src/file/io.rs` alone. `unsafe_code` and `target_os` are nowhere under `src`. Tokio is named in `blocking.rs` and in the three `Worker` fields.
- The system temp directory: 342 entries before the ten runs of the acceptance target and 342 after, the same names; the same listing before and after a run of the unit tests. No temporary folder of a test is left.

### What was not run

- **Nothing on Linux.** The first Linux run is the first verdict for: case 92 (names that are not UTF-8: the listing, the size, the removal and the sweep); `on_disk` where folders and links report blocks (case 65 and the frozen case 85); the rename onto a folder with content, a file or a link (case 35); `std::fs::remove_dir_all` answering “not found” only when nothing was at the path (cases 62 (c), 65, 93 (c)) and going through no link (cases 33, 51, 65); the frozen case 36, which needs a file system that honours the write bit of a folder; the order of a listing while entries are removed (A15).
- **Nothing as root and nothing as another user.** The owner rule is held by case 91 through the user id told to the `Io`; a real second user is for 230 and the end-to-end tests.
- No process was started and no signal sent by a test. No scratch program called the new functions: they ran only from the unit tests and the acceptance tests, each on a data root in its own `TempDir`.
- No measurement of time or memory.

### Left behind

- `target/dev1-113/` in the worktree, ignored by git: the logs of the builds and runs, the lists of the temp directory, and `mut/` with the script of the seeded faults, the saved copy of `prune.rs` and one log for each fault. It goes with `cargo clean` or with the worktree.
- Nothing in the system temp directory, no process left running, and `rm` was not run.

## Development 2

Development, iteration 2, after `code-review-1.md` (changes requested: one P2, seven P3). Changed: `crates/pero-state/src/prune_store.rs` (documentation, 204 to 219 lines), `crates/pero-state/src/file/prune/tests.rs` (2 224 to 2 488 lines, 43 to 49 tests) and this file. No product code changed: no method answers differently, and no count of operations moved. No new test showed the code wrong.

### F1 (P2): closed

The section “Links, and the one limit” of the documentation of `PruneStore` no longer states the bound as a fact. It now ends:

> What is left is bounded by the rule on the owner, and only under two premises, which the store does not check:
>
> - the owner of the data root is the user the daemon runs as;
> - the folders of the layout keep the modes the daemon gave them, so that nobody but that user can write below the data root.
>
> Under both, whoever can make such a swap has the rights of the owner of the data root already, and the cleanup removes nothing that this user could not remove with a call of its own. Where one of them fails, the bound does not hold. With a top folder that another user made, a mount point or a folder made as root for example, the three methods refuse the daemon's user and pass for that other user, and a process with the rights of the daemon can then lead a removal that runs with the rights of that other user. Whoever sets up the data root and whoever decides as which user the cleanup runs has to keep the two premises.

One sentence before it says what the review's section 1 found for a file: there are no repeated looks, and the time runs from the look or the listing that last showed the folder above it. Development 1 had missed the instruction of design review 2 for the developer; that was the fault.

### The P3 findings

| Finding | What was done |
| --- | --- |
| F2, the count of refusals of a sweep | Three tests on the start of case 64: `a_refused_listing_of_runs_or_of_a_space_folder_is_counted_and_the_sweep_goes_on` (operations 4 and 5), `a_refusal_in_active_is_counted` (18, 19 and 20, with `ListFolder`, `Inspect` and `Remove`, and the file still there), `the_first_of_several_refusals_is_kept_and_all_are_counted` (everything from 11 on fails: `failed` 3, `RemoveFolder` of the first parked folder) |
| F3, the look before the removal of a file | `a_log_that_is_no_regular_file_at_its_look_is_left` and `a_temporary_marker_file_that_is_no_regular_file_at_its_look_is_left`: an action directly before the look moves the file aside and puts a link to a file of `OUT`, or a folder, at its name. The entry is as the action left it, nothing is counted, there is no failure, no removal follows the look, and `OUT` is unchanged |
| F4, dot names for `old_runs` | `a_name_with_a_dot_in_runs_and_in_a_space_folder_is_passed_over`: a file `.x` and a folder `.hidden`, with what would be runs inside, in `RUNS`, in the space folder and in the workflow folder; a clean answer after one look and three listings |
| F5, the kind seen by the weighing | **Left.** Both halves of the closer change an answer: `remove_parked` would pass over what it removes today, and `remove_run` would answer `Kept(Blocked { DIR(r), NotAFolder })` where PR4 names no such answer. It needs a sentence in PR4 first, so it is for the designer; nothing outside the data root is reached either way |
| F6, saturation | `the_sums_of_a_weight_saturate`, for each of the three fields |
| F6, an entry gone in the middle of a walk | **Left, by reading**, as the test cases say: the action of L4 runs before a file operation, and a walk is one. A second thread that races the walk would be a test that depends on timing |
| F6, `on_disk` of folders and links | **Waits for Linux**: case 65 and the frozen case 85 |
| F6, PG7 “following links” | **Left**: a link and what it leads to have the same owner for the user of a test |
| F7, the record | Corrected here: `remove_file` has eight callers, three in `src/file.rs` and five in `src/file/workflows.rs`, not nine as “Development 1” says. The sentences of the specification are listed below for the designer |
| F8, the comment of `a_damaged_run_with_a_marker_is_marked_and_kept` | Corrected: it speaks of a damaged run state alone |
| F8, the near copy of the frozen case 47 | Removed: `a_temporary_marker_file_goes_exactly_when_its_run_id_is_old`. The frozen case 47 holds the boundary |
| F8, the two notes | For the designer, below |

### For the designer, when the specification is next touched

- Section 3, item 3, and section 4: “113 adds five” helpers and “one private function of the same module”. The code has a sixth function, `remove_file_found`, and `Io::user` is `pub(crate)`; code review 1 accepted both. Case 95 has the same sentence.
- PR4: what `remove_run` answers when the look of the weighing shows no folder at `DIR(r)` (F5). S3 for the sweep in the same case.
- PK5, third case, “nothing outside is touched” when the last part of a path is swapped: exact for the rename and the removals; the read of `run.json` and every listing follow a link there and then read or list outside, and remove nothing (F8).
- A file system that does not tell upper case from lower case: a folder whose name differs from a run id in case alone is foreign to `old_runs` and is found by `remove_run` with that run id (F8).
- Test cases, coverage of PZ3: the size is one call of *weigh*, not several.

### The reviewer's nine faults that passed

Run from `target/dev2-113/seed.py`, a copy of `target/cr1-113/seed.py` that writes its logs under `target/dev2-113/`: one fault at a time on a clean tree, the unit tests of `pero-state` and the target `state_prune`, restored with `git checkout`, and `git status --porcelain` empty after each (`target/dev2-113/seed-summary.log`).

| Fault | Now |
| --- | --- |
| g1, the last refusal kept | Caught: `the_first_of_several_refusals_is_kept_and_all_are_counted` |
| g4, refusals in `ACTIVE` not counted | Caught: `a_refusal_in_active_is_counted`, and the test of g1 |
| g5, a refused listing of `RUNS` or a space folder not counted | Caught: `a_refused_listing_of_runs_or_of_a_space_folder_is_counted_and_the_sweep_goes_on` |
| g3, the look decides nothing | Caught: both tests of F3 |
| g2, g2b, a dot name counted as foreign | Caught: `a_name_with_a_dot_in_runs_and_in_a_space_folder_is_passed_over` |
| g9, `entries` wraps | Caught: `the_sums_of_a_weight_saturate` |
| g7, an entry gone in a walk ends it | Still passes: by reading |
| g6, `on_disk` of files alone | Still passes on APFS: the first Linux run |

Seven of the nine fail now. With g3 seeded the product unlinked the link that the test had put at the name of the file, inside the data root of the test; `OUT` was not touched.

### What was run

On macOS, logs in `target/dev2-113/`.

- `scripts/check.sh` on the final tree: green, 2 724 passed, none failed, none ignored (2 718 before: one test removed, seven added). Unit tests of `pero-state` 138; `state_prune` 73.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean.
- The freeze: no difference against 38dd93b for `tests/acceptance/tests/state_prune`, and against origin/main only the ten added files under `tests/acceptance/`.
- The system temp directory: 342 entries before the check and 342 after, the same names. No temporary folder is left.

Not run: nothing on Linux, nothing as root or as another user, as in “Development 1”. Case 92 gave no verdict again. No scratch program called a removal function.

### Left behind

`target/dev2-113/` in the worktree, ignored by git: the logs, the copy of the seeding script and the lists of the temp directory. No process is left, and `rm` was not run.

## Publish

Publish, attempt 1. No product code and no test changed.

- **The merge.** `git merge origin/main` with main at 973fcbd (021, 122, 156 and 135 since 5fd30e1): clean, no conflict, merge commit 9fc1f8d on top of b1a239d.
- **The check on the merged tree**, on macOS (APFS): `scripts/check.sh` green, 2 845 tests passed, none failed, none ignored (2 724 on this branch before the merge; the rest came with main). In it: `state_prune` 73, the unit tests of `pero-state` 138, `state_runs` 76, `state_history` 62, `state_logs` 67, `state_workflows` 95. `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean. `cargo build --workspace --locked`: exit code 0.
- **Lines that say a test did not run**, all four because APFS refuses a name that is not UTF-8: case 26 of `config_sources` (part a), the unit test of the scan in `pero-config`, case 53 of 114 and case 92 of this task in the unit tests of `pero-state`. The first Linux run gives their verdicts.
- **The freeze.** `git diff --exit-code 38dd93b HEAD -- tests/acceptance/tests/state_prune`: no difference. `git diff --name-status origin/main...HEAD -- tests/acceptance/`: the ten added files of `tests/acceptance/tests/state_prune/` and nothing else.
- **Left behind.** `target/publish-113/` in the worktree, ignored by git: the logs of the merge, the check, the linter and the build, and two listings of the system temp directory, which are the same before and after the check. No process is left, no signal was sent, and `rm` was not run.
