# 230-ops-prune: notes

## For every reviewer and for the integration tester: what is P0 in this task

This task removes files. Please treat as **P0**, in the specification, in the tests and in the code:

- any way for the command to remove, cut or write a file that lies outside the data root;
- any way for it to remove anything of a run that is active, which is a run with a marker, or of a run that is being created;
- any test, command or probe of this task that removes or trims at a path it did not make itself in a temporary folder, or that could do harm when it runs as the user root.

Section 6 of `spec.md`, “Removal safety”, holds what the code and the tests promise (OS1 to OS6, OT1 to OT7), and the statements OR1 to OR9, OL3, OL5 and ON1 to ON8 hold the checks. The promise has the limits that 113 wrote down and that the person accepted (113, A16): the store is as strong as the rights of the owner of the data root against a process that swaps folders during a call, and the two premises of 113 (the owner of the data root is the user of the daemon; nobody else can write below it) are not checked by the code beyond the owner. A finding that shows a way around a check without such a swap is P0.

When you run anything for this task: never as root, never on a data root that was not made for the run in a temporary folder, and never with `rm`.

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
