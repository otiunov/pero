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
