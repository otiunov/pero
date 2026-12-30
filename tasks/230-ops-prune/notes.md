# 230-ops-prune: notes

## For every reviewer and for the integration tester: what is P0 in this task

This task removes files. Please treat as **P0**, in the specification, in the tests and in the code:

- any way for the command to remove, cut or write a file that lies outside the data root;
- any way for it to remove anything of a run that is active, which is a run with a marker, or of a run that is being created;
- any test, command or probe of this task that removes or trims at a path it did not make itself in a temporary folder, or that could do harm when it runs as the user root.

Section 6 of `spec.md`, “Removal safety”, holds what the code and the tests promise (OS1 to OS6, OT1 to OT8), and the statements OR1 to OR11, OL3, OL5 and ON1 to ON8 hold the checks. The promise has the limits that 113 wrote down and that the person accepted (113, A16): the store is as strong as the rights of the owner of the data root against a process that swaps folders during a call, and the two premises of 113 (the owner of the data root is the user of the daemon; nobody else can write below it) are not checked by the code beyond the owner. A finding that shows a way around a check without such a swap is P0.

When you run anything for this task: never as root, never on a data root that was not made for the run in a temporary folder, and never with `rm`. Once the command is in a binary (233), never start a bare `pero prune`: it works on `.pero/data` in the home folder of the account. OT8 of the specification binds every test that starts the command as a process to the sandbox with all three roots inside its `TempDir`.

## Design 1

Design pass 1, iteration 1, 2026-12-30. Written: `spec.md`, `test-cases.md`, the section `## 230-ops-prune` of `docs/open-questions.md`, and this file. No file under `crates/` or `tests/` was changed.

### What was decided

The reasons and the rejected alternatives are in section 3 of the specification, D1 to D25.

- **What the command is.** `pero prune` is a short process of the same binary that works on the data root through `pero_state::PruneStore`. It is no client of the API: the concept says that the cleanup is done “by a system workflow, not by the daemon itself”. The layout stays known to `pero-state` alone; `pero-ops` builds one path, that of the log of the daemon (D1).
- **One writer, a daemon beside it, two cleanups.** The cleanup writes no state file; a removal is the rename and removal of the store, which the readers were shown to tolerate in 113 (D2). Nothing in the command stops two cleanups: no lock. The limit of one run of the workflow keeps the runs of `system/prune` apart; a cleanup by hand beside one is possible and removes nothing that one alone would keep (D3).
- **Two uses.** By hand, the command loads the configuration as the daemon does. As a step, with `--step`, it reads the data root and the rules from variables of the system space, `PERO_VAR_PRUNE_DATA_ROOT`, `PERO_VAR_PRUNE_KEEP_LOGS`, `PERO_VAR_PRUNE_KEEP_RUNS` and `PERO_VAR_PRUNE_MAX_SIZE_MB`, strictly; `step_vars` gives 231 the pairs (D4 to D6).
- **The rules.** Exactly the three of the concept, for the whole daemon, none by default, none of a space; no dry run and no rule by a count (D7). A time rule counts from the end of a run and also asks the run id (D8). `keep_runs` removes the run folder, `keep_logs` the log files of the attempts (D9). One walk from the oldest every time, nothing remembered (D10). The size rule comes after the time rules, removes whole runs from the oldest, measures once and estimates, and has no floor (D11).
- **Never removed.** A run with a marker; a run that is not finished; a blocked run; a young folder without a run state; a run that is created during the walk; everything that is not a run folder or a log (D12, D13, statements ON1 to ON8). Every removal is one call of the store, which looks at the marker again by itself.
- **Failures and the end.** A failure at one run is counted and passed; the cleanup stops only where going on is useless or unsafe. Exit codes 0, 1 and 2; a size rule that cannot be met is 1 (D15, D16).
- **Visible in history.** The run of `system/prune` and its step log, which is the report; the last line is the space that was freed. A cleanup by hand leaves no record (D17, A1 for the person).
- **Inside the data root.** Five checks before anything is touched: the text; not `/`; exists and is a folder; not the home folder of the caller or above it; owned by the user of the process. The command builds its own store over the root it checked (D18 to D20).
- **The log of the daemon.** On macOS, `daemon.log` at the top of the data root; above 16 MiB it is cut to its last 4 MiB, in place, by copying the tail to the head and cutting. It needs a writer in append mode, which 232 sets up and verifies. On Linux nothing is looked at. The system is a value of the context, and the trim is `std` alone, so **no function of `pero-platform` is needed** (D21).
- **Time.** One `now` in the context; no clock and no file date (D22).

### Readings that a reviewer should know of

- **“Commands” of `CLAUDE.md`.** The crate exposes `PruneArgs` and the async function `prune`, but `prune` takes `PruneSettings` and not the arguments: turning `--step` into settings needs the environment and the main file, which only the binary reads. Section 5.10 is the code the binary runs. This is the reading of D23, as 160 read the rule for `pero ui`.
- **The name of the log file.** The note of 130 for 230 leaves the name to 232. This design fixes it, because the command is built before 232 and must find the file; 232 takes the path from `pero_ops::daemon_log_path` (D21, A6).
- **The binary is not touched.** So there is no case of kind I, no test starts a process, and the exit codes of the process are cases of `233-ops-wire-prune` or 300.
- **Two cases name `/`.** Cases 15 and 16 give `/`, and a link to `/`, as the data root and expect the refusal; they fail at their start for the user 0 (OT3). Every other path of a test lies in the test’s own `TempDir`.
- **A data root that is the home folder of the daemon’s user** is refused by hand and cleaned by the step, which has no `HOME`. Recorded as a cost in A8 and as a note for 232.

### What was prototyped and measured, and how

A throwaway program, `target/design1-230/proto/` (ignored by git, no part of the task), built against the merged `pero-state`, `pero-contracts` and `pero-platform` of this worktree. It made every folder it worked on itself, below `target/design1-230/scratch/`, removed only through `FileStore` there, and ran as the normal user. macOS, Apple silicon, APFS, toolchain 1.101.0, release build, one run each, on a machine that other sessions used.

- `proto230 looks` (`looks-1.log`): `Path::components` of `/`, `//`, `/.` and `/./` is the root alone; `canonicalize` of a link to `/` is `/`; the owner of a folder and of `/`; a file with two names reports 2; a named pipe is no regular file for a look, and an open of it for reading and writing returned at once.
- `proto230 cost 2000 20` and `proto230 cost 30000 100` (`cost-small-1.log`, `cost-1.log`): the walks of D8 to D12 over 30 000 finished runs in 100 workflows, each with one log, plus one active run and one unfinished run. The sweep with nothing to do: 14 ms. `keep_logs`, first night: 7.3 s for 30 000 logs. The night after: 4.2 s, 0.14 ms a run. `runs_size`: 2.9 s for 210 111 entries. The size rule removing 3 001 runs: 5.0 s. `keep_runs` removing 26 999 runs: 40.8 s. The night after: 4 ms. Most memory of the process: 3.4 MB.
- `proto230 trim` (`trim-1.log`): the trim of OL5 to OL10 with bounds of 4 MiB and 1 MiB while a second handle in append mode wrote lines of 100 bytes at full speed. 200 trims, the longest 5.5 ms, 6 406 084 lines written. The file at the end: 10 524 whole lines, none broken, none out of order, the last line written is the last line of the file; 5 lines lost, in one place.
- `proto230 trim-slow` (`trim-slow-2.log`): the same with a pause of 100 µs after a line, 6 trims: no line lost. The first attempt (`trim-slow-1.log`) had too many rounds and was ended by its time limit of 120 s after three trims, with no verdict; it was run again with 6 rounds.
- `proto230 trim-noappend` (`trim-noappend-1.log`): a writer that is not in append mode, 20 trims: the file was 4.6 MB at the end and later trims kept about 20 KB each. The bound does not hold without append mode (OL12).
- `man launchd.plist`: `StandardErrorPath` is opened for reading and writing and created when missing; the page does not say that it is opened for appending.
- Read, not run: the logger of the binary (`crates/pero/src/logger.rs`) writes a line with one `write_all`, which is what “kept whole or lost whole” of OL12 rests on.
- The statement names of the two files were compared by a script (`consistency-1.txt`, `consistency-2.txt`): every statement that `test-cases.md` names exists; every statement but OB3 is named in the “Checks” column of a case, and OB3 states the absence of a bound.

### What was not run

- Nothing on Linux. The checks of the data root and the trim use `std` alone; the acceptance tests run them on Linux in the check of the pull request, with both values of `Platform`.
- Nothing as the user root and nothing as a second user. A refusal for another user is tested with a user id in the context that is not the real one. The cases with real users are handed to 301.
- No two cleanups as two processes, no cleanup beside a real daemon, nothing under launchd. Whether launchd opens the log file in append mode is for 232 to verify (A7).
- The specification and the test cases were not compiled: there is no product code. The signatures of section 5 were written against the public items of the merged crates as read in this worktree.

### Questions for the person

In `docs/open-questions.md`, section `## 230-ops-prune`, with the choices: A1 (a cleanup by hand leaves no record), A3 (what a time rule compares and what `keep_logs` removes), A4 (the size rule has no floor, and a rule that is not met is the exit code 1), A6 (the name of the log file and the bounds of 16 MiB and 4 MiB), A7 (the trim in place can lose the lines of one instant and needs append mode), A8 (the checks of the data root, no check of modes, no proof that a folder is a data root).

### Proposed tasks

- `233-ops-wire-prune`, part Assembly, crate `pero`: the command in the binary as section 5.10 gives it. Depends on 230. Nothing waits for it; 300 wires the command if the main session strikes it.
- No task in another crate, and no split. The tasks that follow only from an answer of the person are in section 12 of the specification.

### Leftovers

All below `target/design1-230/` of this worktree, ignored by git. They go with `cargo clean` in the worktree or with the worktree; nothing was removed with `rm`.

- `proto/`: the source of the prototype (48 KB).
- `scratch/`: what the probes left, 8.5 MB: `looks-17386/`, `cost-17401/`, `cost-17641/`, `trim-20901/`, `trim-21378/`, `trim-22603/`, `trim-noappend-22500/`.
- The logs and text files of the design: `build-1.log`, `build-2.log`, `clean-1.log`, `looks-1.log`, `cost-small-1.log`, `cost-1.log`, `trim-1.log`, `trim-slow-1.log`, `trim-slow-2.log`, `trim-noappend-1.log`, `grep-230.txt`, `reread-1.txt` to `reread-3.txt`, `ot-refs.txt`, `consistency-1.txt`, `consistency-2.txt`.
- The build folder of the prototype, `build/`, was cleared with `cargo clean --target-dir`.

## Design 2

Design pass 1, iteration 2, 2026-12-30, on `design-review-1.md` (one P0, one P2, fourteen P3). Changed: `spec.md`, `test-cases.md`, the section `## 230-ops-prune` of `docs/open-questions.md`, and this file. No file under `crates/` or `tests/` was changed. No decision, statement, assumption or case lost or changed its number; what is new has a new number, and the head of `spec.md` and of `test-cases.md` lists what changed.

### The findings, one by one

- **F1 (P0), the home check passed by a second name: closed.** Every check that compares the data root with another folder now compares what the folders are, the device number and the file number of `std::fs::metadata`, and not how they are spelled: D26; OR5 for `/`; OR6 for the home folder and every folder above it by its canonical path; the new OR10 for the other direction, the data root joined with every tail of that path, because `/System/Volumes/Data` is on no chain above a home folder and the home folder lies below it all the same (measured). OR11 says at which moment the looks are made and that nothing holds the folder afterwards; OR4 to OR10 say what a look that fails gives. L6 makes the comparison testable with identities of the test. A8 is reworded. Cases: 106 (the path of the review, both ways), 107 (a folder above the home folder by a second spelling), 20 (a link to the home folder; (d) is new), 108 (OR10), 110 (a home folder that cannot be looked at), 114 (unit, on both systems), 116 (by reading). How a test names such a path without touching anything real: `ALIAS` in the conventions of `test-cases.md`, with OT1, OT2 and OT4; the path leads into the test’s own `TempDir`, which the case proves by device and file number before it calls the product. What OR6 and OR10 still do not find is written into OR10, and the marker (below) is the check that closes it.
- **F2 (P2), two cleanups and the size rule: closed by a remedy, with what the merged store returns and no task elsewhere.** The size pass lists the oldest runs before it measures (OZ2) and ends at the first run of its listing that is gone (OZ7, OZ8): `BySize::yielded`, the line `yielded:`, a fourth text of `Incomplete`, the exit code 1. D3, D11, section 9 and A10 no longer say that two cleanups keep what one alone would keep; section 9 gives the bound that remains, exactly. Cases: 111 (acceptance: a writer of the test removes a run through the store after the pass has listed and measured; a build without OZ7 removes one megabyte too much), 115 (unit), 73 and 79 (the order of the calls).
- **F3, a read that gives no byte: taken.** OL16, with OL8 and OL9: the trim ends with `Changed`, is not cut, and tries no read again. Case 83 (f) and (g).
- **F4, two trims understated: taken.** Section 9, “The log of the daemon”: more than the lines of one instant can go, and a cut above the present length adds zero bytes. Also in A7 and A10.
- **F5, three gaps in the cases of the checks: taken.** Case 15 has a home folder of the test, so a build without OR2 answers `HomeFolder`; case 16 has one, so OR5 before OR6 is held; case 20 (d) holds OR6 before OR7, and case 108 (b) OR10 before OR7. OR4 names `NotFound` as “nothing there”; case 109 holds `Inspect` with a path through a regular file.
- **F6, the home check rests on `HOME`: taken as a statement.** D18, OR3, sections 5.4 and 5.10, A8: no check without `HOME`, with an empty one or with one that is no absolute path; a home folder that does not exist is passed over; one that cannot be looked at refuses the cleanup; with `sudo -u` it can be the caller’s. Cases 21 (c), (d), (e) and (g), and 110. The home folder from the user database is not asked for: see “Left for the backlog”.
- **F7, the notification fires once: taken.** D16, A4 with its choices (a) and (c), the notes for 231, and the entry in `docs/open-questions.md`.
- **F8, `daemon_log` on an early stop: taken.** `DaemonLog::NotReached`; OL1 and OE3; cases 1, 57 (b) and 81.
- **F9, three gaps in the cases of the trim: taken.** Case 112 copies a kept part that overlaps its target over three buffers; case 113 holds `Io` with a log file of the mode `0o400`; the paragraph on file systems names the cases 36, 43 and 49 beside 44 to 51.
- **F10, the wording of D19: taken.** D19 and the comment of `PruneContext::user` say that the field must be the effective user and what a wrong value could do to the trim.
- **F11, no function takes `PruneArgs`: resolved by 233**, as the review rules. Section 12 gives 233 in the form of the board with its cases; section 5.10 says which inputs they hold.
- **F12, the notes for 231: taken.** A timeout is required; the variables of the main file are kept out of the system space, or a `[vars]` key that begins with `PRUNE_` is refused at the load.
- **F13, the cost is not linear: taken.** Section 10, OB2, A13 and the note for 231 on the timeout.
- **F14, the archive and `remove_run_logs`: taken.** One sentence in D24.
- **F15, `daemon.log` as a taken name: taken.** D21, “Notes for the owner of the state store” in section 12, and the scope of 117.
- **F16, the third premise: taken.** D20, OR11, L5 and the notes for 232.

### The rulings of the review

- **233-ops-wire-prune** is in section 12 in the form of the board. The rule for process tests is OT8 and is written as binding into the notes for 233, 300 and 301: the sandbox, the environment cleared, all three roots inside the `TempDir`.
- **No root configured** is D27 and A15: the default of 130, a missing one refused and never created, no treatment of its own, and no proof that it is a data root until the marker exists.
- **The marker** is D28 and A16: `117-state-root-marker` (State store) and `235-ops-prune-root-marker` (Operations) in the form of the board, with the check that 235 adds written out in section 12, so that it needs no new design. 230 waits for neither; 232 waits for both.

### What was measured or run, and what not

All on macOS, as the normal user, under `target/design2-230/` of this worktree.

- `looks-1.log`, with `stat`, looking only: a scratch folder and the same path with `/System/Volumes/Data` in front have one device and file number; `/bin/realpath` and the `realpath` of Python return the second spelling unchanged; `/Users/..` and `/System/Volumes/Data/Users/..` are both `/`; `/System/Volumes/Data` has a file number of its own; `/private/var/folders` and `/System/Volumes/Data/private/var/folders` are one folder.
- `probe/home.rs`, built with `rustc`, a program that only looks (`metadata`, `canonicalize`) and writes nothing; `home-1.log`. OR5, OR6 and OR10 as specified, on folders and links made for it below `scratch/alias-1/`: the home folder, its second spelling, the second spelling of two folders above it and a link to it are refused by OR6; a data root below which a link leads to the home folder under its own names is refused by OR10; `/System/Volumes/Data` and `/System/Volumes` were looked at only: the first is found by OR10, the second is not, which is the limit that OR10 states; a path through a regular file refuses with `NotADirectory`; a home folder that does not exist with `NotFound`; one behind a folder of the mode 0 with `PermissionDenied` (the mode was set back).
- Read, not run: `crates/pero-state/src/file/prune.rs`, for what a removal answers when somebody else took the run (`Kept(Absent)` at each of its four steps) and for what `runs_size` counts.
- Not run: two cleanups as two processes and two trims at once (section 9 is by reading); anything on Linux, as the user root or as a second user; the product, which does not exist; whether `sudo` keeps `HOME` on macOS. No real path was written to, created in or removed from.

### Left for the backlog, with the reason

- The home folder from the user database and not from `HOME` (F6): a function of `pero-platform` with `unsafe`. Not asked for, because 235 answers the question behind the check for every caller.
- What OR6 and OR10 do not find: a folder above the home folder under a name that the system does not report, such as `/System/Volumes`; a home folder below the data root under other names; one export mounted twice. The marker closes them.
- The rest of F2: the weight of one run in the usual case, and what the other cleanup removed during one measurement in two rare layouts (section 9). Closing it takes a lock or a measurement before every removal.
- Two trims at once (F4): stated, not prevented.
- OT8 and OB3 have no case in this task: the first binds later tasks, the second says that there is no bound.

### Leftovers of iteration 2

Under `target/design2-230/` of this worktree, ignored by git, 0.6 MB; they go with `cargo clean` in the worktree or with the worktree. Nothing was removed with `rm`.

- `probe/home.rs` and the program built from it.
- `scratch/alias-1/`: a few folders, two links to folders beside them and one empty file.
- `looks-1.log`, `home-1.log`, `build-home-1.log`, `consistency-1.txt`, `reread-root.txt`, and `edit1.py` to `edit8.py`, the scripts that replaced text in the two files and in `docs/open-questions.md`.

## Acceptance tests, work in progress, NOT FROZEN

Step 2a was stopped by a pause of the loop before it ended. Nothing below is frozen, and the commit that holds this section is not the commit of the freeze. The session that resumes starts from this section.

### What exists

The branch holds the merge of main 462ada2 (commit b93725d, clean) and, on top of it, the work in progress:

- `tests/acceptance/Cargo.toml`: one line under `[dev-dependencies]`, `pero-ops = { workspace = true }` (OX3). `Cargo.lock` is **not** updated yet: the package `pero-acceptance` there still lacks `"pero-ops"` in its dependencies.
- `tests/acceptance/tests/ops_prune/`, 8 files, 5522 lines, 93 test functions. No other target and no line of the harness under `tests/acceptance/src/` is changed.

| File | Lines | Tests | Cases |
| --- | --- | --- | --- |
| `main.rs` | 81 | 0 | the module list and the rules of the target (OT1 to OT7 as applied, the "did not run" rule) |
| `support.rs` | 1789 | 0 | the conventions of `test-cases.md`: `Tmp`, `Out`, `Proof`, the fixtures, the pictures |
| `interface.rs` | 654 | 4 | 1, 2 (a, b), 3 |
| `settings.rs` | 424 | 10 | 4 to 13 |
| `root.rs` | 634 | 25 | 14 to 25, 106 to 110 (17, 18, 23 in two tests each, 20 in four, 108 in three) |
| `age.rs` | 631 | 18 | 26 to 43 |
| `size.rs` | 417 | 9 | 44 to 51, 111 |
| `output.rs` | 376 | 9 | 52 to 60 |
| `daemon_log.rs` | 516 | 18 | 61 to 72, 112, 113 (63 and 69 in two tests each, 68 in three) |

A test is named `case_<number>_…`, with `_a_`, `_b_` where a case has parts; the number is padded to two digits below 100.

### Which cases are written, which are not, which are half done

- **Written, every one of the 80 cases of kind A** (1 to 72 and 106 to 113): each has at least one test function, counted by the case number in the names.
- **Not written:** none.
- **Half done: all of them, in this sense:** no test has been run, the files have not been through `cargo fmt`, and the target has compiled only up to one error, against a throwaway model (below). The texts of the tests have not been read once more against `test-cases.md` after writing. No function is left open and no place is marked `WIP:`.

### What was checked, and what was not

- Checked: the merge of main is clean. One build of the target, `cargo test --no-run`, offline, against a throwaway model of `pero_ops` that I wrote from the specification (under `target/acc-230/model/`, not committed): it stopped at **one error** (`Tmp` held a `Cell<u32>` and case 2 (b) hands a `&Tmp` to a second thread) and gave **one warning** (an unused import in `daemon_log.rs`). Both were edited after that build (`AtomicU32`; the import removed) and **the build was not repeated**, so it is not known that the target compiles.
- Not checked: `cargo fmt --all -- --check`; clippy with `-D warnings` (unused helpers are likely: `storage` in `support.rs` is one, `is_link` and `exists` may be); any run of any test, against the model or anything else; that the target names only public items that the specification defines (the model exports exactly the names of section 5, so a clean build against it is most of that check, and it has not been clean yet); anything on Linux.
- The product was never called: it does not exist. No test of this target has run at all, so no file was removed or trimmed by it anywhere.

### Readings of the specification met so far

None of them is a flaw yet; each is to be written into the final section "Acceptance tests" or dropped when the tests have run.

- Case 2: "the same lines" on a runtime and outside one are two cleanups of two `TempDir`s, so the paths and, with delayed allocation, the bytes on disk may differ. The test compares each run with the numbers of its own report, the counts, the weights by `≡` and the two trees, and not the lines byte for byte.
- Case 14: the texts that fail OR1 to OR4 name nothing of the test's. The test adds a start condition of its own: it fails for the user 0, and it fails where something exists at an absolute text of the case (such as `/a/..`), before the product is called.
- Case 21 (f): `TMP/dat` is left non-existent, as the start state of the case says; the outcome is the same either way.
- Case 43 and the other cases of the size rule: the counts that the case does not name (`by_size.visited` and the like) are taken from OZ4.
- Lines: where a case states the place of a line, the test asserts the place; the whole list of lines is asserted only where the case says "exactly".
- "Did not run": `fail_for_user_0` in 14, 15, 16, 52, 110, 113; a probe of the permission bits in 52, 110, 113; `big` fails where a synced file of 1 MiB reports less on disk; `SIZE()` fails where two readings differ; 36, 43 and 49 fail where a run weighs no more than one byte on disk.
- The home folder never comes from the environment: it is `PruneContext::home`. No test reads or sets a variable of the process; the step variables are pairs handed to `PruneSettings::from_step`.

### The findings of design review 2, as far as decided

- F22 (cases 106, 107): `Tmp::alias` writes one line to standard error that says which form of `ALIAS` was taken (the second spelling of macOS or a link), and proves by device and file number that it leads into the test's own `TempDir` before the product is called; the test fails without the call when the proof fails.
- F17: cases 20 (d) and 108 (b) keep the order of the specification as written (OR6 and OR10 before OR7).
- F18, F19, F20, F21, F23: to be read once more against the cases; as far as seen they change no wording of a case of kind A.

### Flaws of the specification

None found so far: no sentence has yet been impossible to write as specified. This is not final, because no test has run.

### Next steps for the session that resumes

1. Build the target against the model again (`cd target/acc-230/model`, `CARGO_TARGET_DIR=<worktree>/target/acc-230/build`, `cargo test --offline -p pero-acceptance --test ops_prune --no-run`, with a time limit, the output into `target/acc-230/out/`) and fix what is left. If `target/acc-230/` is gone, the model has to be written again from section 5 of the specification; it is a help, not a requirement.
2. Run the tests against the model, never as root, with a time limit. A failure is either a mistake of the test, a mistake of the model, or a sentence of the specification that cannot be written: decide which by the specification, never by the model.
3. `cargo fmt --all`, then clippy on the target with `-D warnings` and the `clippy.toml` of the workspace; remove the helpers and imports that nothing uses.
4. Read every test once against its case in `test-cases.md`, and F17 to F23 against the cases.
5. Update `Cargo.lock` for the one line of the manifest (offline) and write down exactly what changed.
6. Replace this section by the final section "Acceptance tests" (the tests by case and file, the findings, the sentences that could not be written, what was not run), commit, and report that commit as the freeze.

### Leftovers of this step

Under `target/acc-230/` of this worktree, ignored by git; nothing was removed with `rm`, and nothing I started is still running.

- `model/`: the throwaway model, 72 KB: a workspace of its own with a model crate `pero-ops` (one file, written from the specification; it removes only through `pero_state::FileStore` and trims only the log of the data root it is given) and a stand-in package `pero-acceptance` whose test target points at the real `tests/acceptance/tests/ops_prune/main.rs`. Not committed and not to be committed.
- `build/`: the build output of that workspace, 615 MB. It goes with `cargo clean --target-dir target/acc-230/build`, with `cargo clean` in the worktree, or with the worktree.
- `out/`: `model-build.txt` and `test-build.txt`, the output of the two builds.
