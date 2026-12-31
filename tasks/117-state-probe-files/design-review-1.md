Verdict: approved

# 117-state-probe-files: design review 1

Reviewed: `spec.md` and `test-cases.md` at `39f89b4`, with `notes.md` and the section `## 117-state-probe-files` of `docs/open-questions.md`. Read against `docs/concept.md` (“Layout on disk and configuration”, “Process tracking”, “Preflight check”, “Logs”, “Notifications”, “Cleanup and retention”), `CLAUDE.md`, the specifications of 110, 112, 113, 124, 220, 221 and 230, the code of `crates/pero-state/src`, of `pero-wrapper` and of the acceptance harness.

No P0, P1 or P2 finding is open. Twelve P3 findings go to the backlog; none has to be answered before the acceptance tests are written. The measured claims of section 11 were repeated with a probe of my own on macOS and on Linux, and the two cases with a real wrapper (44 and 45) and the row “while the wrapper runs” of section 9 were tried by hand with a real wrapper on macOS (section “What the probes showed”).

## Findings

1. **P3. D8 and section 9 say more than holds: “a wrapper that still runs can create nothing in it”.** Reference: spec D8, section 9, CD4, U5; `CLAUDE.md`, “Every state file has exactly one writer … No locks”. A creation of the writer that is in flight at the moment of the rename lands in the parked folder. With a writer that never stops, the tree removal then failed as “not empty” in 2 of 3000 rounds on APFS (0 of 3000 on tmpfs, ext4 and overlayfs); a second removal succeeded every time and nothing was ever left at the place or at the parked name. CD4 and CS3 already handle it, so no behaviour is wrong. To resolve: soften the sentence of D8, and let U5 say that a caller calls `remove_command` once more after `RemoveFolder` before it logs the failure and leaves the rest to the sweep.
2. **P3. The row “While the wrapper runs” of section 9 has no case and rested on a plain file handle.** Reference: spec section 9, section 11 (point 6 and “Not run by the design”), the last line of the table “Which statement is checked where”; `CLAUDE.md`, “Tests”. The harness can hold a command behind a file that the test writes, as the frozen cases of 123 do, without a sleep of the test and without a signal. My probe with a real wrapper confirms the row on macOS: the wrapper gives its log up, the command runs to its end, the wrapper ends with status 1 because it cannot write its result, and the data root is byte for byte the same after the removal and after the end of the wrapper. What the store does in that row is covered (cases 36, 37 and 39). To resolve: a kind A case of this shape here, or the case that 300 owes (notes below).
3. **P3. CN2 and case 46 use names that are no methods.** Reference: spec CN2; case 46. `list_active` and `read_run_state` are `RunStore::active_runs` and `RunStore::run_state`, and “a run list” is `HistoryStore::list_runs`. To resolve: the method names.
4. **P3. RT3 cannot be written as stated for the cases 44 and 45.** Reference: spec RT1 and RT3; cases 44 and 45. `pero_acceptance::Sandbox` keeps its temporary folder private and offers `data_root()`, `apps_root()`, `spaces_root()` and `socket()` only, so a test holds no folder to compare the parent of the data root with. To resolve: say what the check is there, for example that the store is built over exactly the text of `sandbox.data_root()` and that its parent is the parent of `sandbox.apps_root()`.
5. **P3. “Unchanged” does not see a kind or a mode.** Reference: conventions (“Unchanged”, `tree()`); cases 4 (“all folders”), 18 (“the link is still at `DIR(c(0))`”), 31 and 38. `pero_acceptance::tree` gives `None` for a folder and for a link alike and reads no mode. The cases are right, but those four need a look (`symlink_metadata`) beside `tree()`. To resolve: one sentence in the conventions.
6. **P3. The time and the end of the wrapper in the cases 44 and 45.** Reference: conventions (`T0`); cases 44 and 45. The wrapper takes its time from the clock of the sandbox, `2026-12-25T03:00:00.000Z`, and not from `T0` of the conventions; the two cases assert no time, which is right and should be said. Case 45 does not say how the wrapper process ends: it ends with success, status 0, also for `exit 3` (measured).
7. **P3. Two answers of the removal are not fixed.** Reference: spec CD1 (step 4), CD2 (steps 1, 3 and 4), the comment of `remove_command` in section 5. When the rename succeeded and the tree is gone at the removal, “`true` when this call removed a folder” and “`false` when it found nothing to remove” both fit. Step 1 of CD2 does not name the error of a removal that fails there; it is `RemoveFolder`, by the comment of the variant. Both are reachable only with a second process, and no case depends on either. To resolve: one sentence each.
8. **P3. The result file is read whole, in place, with no bound on its size.** Reference: spec CR1 (step 5), D12; `CLAUDE.md`, “Async runtime” (small state files in place). The same holds for `step_result` of 110. To resolve: with the open of 115 or 116, for both reads.
9. **P3. U1 has no bound on the retry after `IdTaken`.** Reference: spec U1. A name that is taken for another reason than a collision of the suffix is found again only by chance, but a loop without a bound is a loop. To resolve: “at most a few times” in U1; note for 222 and 223.
10. **P3. The text of a `CommandError` holds a path of the layout.** Reference: spec U2, U4 and U5, section 5; `CLAUDE.md`, “Only the daemon knows the file layout”. U2 keeps the three paths away from clients, but every variant but `NotOwned` prints a path, and U4 does not say that the text of a store error stays out of a finding and out of an answer of the API. To resolve: one clause in U2 or U4; note for 222 and 223.
11. **P3. The cost of the sweep in place.** Reference: spec D12, CT1, U8; `CLAUDE.md`, lightness budget (“starts in under one second”). A sweep of 1000 places with two small files each took 274 ms on APFS and 9 to 25 ms on Linux; a place with a log of 64 MiB, the highest cap of 123, went in 1.4 to 4.2 ms. What one death leaves is a handful of places, so D12 holds. To resolve: nothing here; a note for 300.
12. **P3. The socket may be given the name `commands`.** Reference: spec D2; `pero-config`, `SocketOverlap` (“the socket may lie inside the data root”). The configuration accepts a socket at any name inside the data root, so also at `commands`, as at `runs`, `active` and `workflows` before this task; every `create_command` then answers `NotAFolder`, which is clear and harmless. To resolve: a refusal of the taken names in the configuration, with 118 or as a task of its own on the backlog.

## Rulings on the ten points

1. **The layout.** `commands` at the top of the data root agrees with the concept. The table of the three roots names what the data root holds and is no closed list (the daemon log of macOS is “a file in the data root” and is not in it either), and “the daemon writes only into the data root” puts the place there. Nothing lists the top of a data root today: `PruneStore` looks at `runs` and `active` only (113, PN5), 230 changes only `daemon.log` beside them (ON6), the history lists below `runs`, the workflow store below `workflows`, the root itself is used for the owner check of 113 and for `FileStore::data_root`, and the dashboard is a client of the API. `commands` is none of the taken names. 118 gets one more taken name, which section 12 says.
2. **`RunId` as the id.** Right for the first version, and no contract change is needed. The wrapper names every command by a `RunId` (`StepStart::new`, `StepResult::run_id`), so a type of its own would only add a conversion, or a change of 012 and 120 with their frozen tests. The rule “Contracts” asks for a base type in place of a bare string; it does not say that a `RunId` names only a run. Nothing later is misled: the cleanup works on a `RunRef` below `runs`, a command has no marker in `active`, and `read_log` for such an id finds no step state. A run and a command may even have the same id without meeting on disk, which case 46 tries on purpose. A note for the callers: a log line names it “command”, not “run”.
3. **Ownership in memory and the sweep (CA7, CA3).** Compatible with the rules. The store writes no file into a place, so the wrapper stays the one writer; the creation that fails on a taken name hands out an id and is no lock; the sweep knows of no other daemon, it only assumes that there is none. `pero prune` cannot reach the sweep (`S: PruneStore`, 230 L2), and U10 with case 56 keeps it so. A second `FileStore` in one daemon would let the sweep of one value take the places of the other; U9 forbids it, and 300 holds that. Inside one daemon a sweep cannot remove a place whose wrapper runs, because the value owns it. It can at the next start, and that is safe: see the probe. Left for ever are only foreign entries and links in `commands` (counted and logged at every start, by design, as in 113) and the places of a daemon that is never started again. Nothing outside `commands` is touched, with the limit of CK6, which is the limit of 113 (PK5) and is stated. CA3 does not contradict “only the active run markers”: that sentence of the concept is about the history of runs, the daemon reads its configuration and its workflows at a start too, and the sweep lists one folder that never holds history and reads no file.
4. **A command that outlives the daemon (CA2).** The concept does not decide it, so it is an assumption for the person and no finding above P3. “Steps must survive a daemon restart” stands in “Process tracking”, which is about steps of runs: markers, lost steps, `safe_to_restart`, and a service setup that does not kill them. The design kills nothing either: the command goes on in its own process group. What is dropped is its result, which nobody can receive: the call that asked for the probe ended with the daemon, and the gate looks at the workflow again. The behaviour is safe: the wrapper enforces the time limit that U3 makes obligatory, its place can be removed under it without anything being created (measured with a real wrapper), and a wrapper that is started after its place is gone starts no command at all and ends with status 1.
5. **The link rule.** Followed from the first version, in the form of 113: a look without following before every listing, read, rename and removal; a creation that fails on any taken name; a file read only after a look showed a regular file; a tree removal that follows no link. A link at `commands`, at a place, at a parked name and at a file each has its statement (CK1 to CK4) and its cases (9, 19, 40; 8, 18, 38; 31, 38; 17, 24). The swap between the look and the use is the stated limit (CK6); my probe shows it (a folder made through a link at `commands` lands where the link leads), and closing it belongs to 028 and 116.
6. **The interface.** Names and error style follow the crate (`create_run`, `step_result`, `sweep_leftovers`; `IdTaken`, `NotOwned`, `Park`, `RemoveFolder`), the failing value is in the fields, the cause is `#[source]` or transparent, and no text holds a byte of a file. Nothing asks for `Send`. Four methods are ready at the first poll and the read of the log leaves the thread, as the rule on the runtime asks; the reader of 112 is reused as it is (`read(io, path, ask, scan_limit)` takes a path and an `Ask` with the attempt and `ended`), so the limits are the same. All five methods are needed: 222 and 223 need the first four, 300 the sweep. `result_file` and `log_file` are what `StepStart::new` and `StepStart::log_file` take (`impl Into<String>`); `dir` has no user in section 12 and is harmless.
7. **Modes and secrets (CA4).** Consistent. The concept says “Reading run folders directly is fine”, and nobody but the daemon and the wrapper needs to read a place, so a private place beside readable run folders is a reasoned difference; it is recorded for the person. Measured: the place has the bits 700 and the wrapper writes into it. No name holds anything secret: an id is a time and a suffix.
8. **The rules for 222, 223 and 300.** Complete enough and testable in those tasks. U6 can be met on one thread: a task started with `spawn_local` owns the `Rc` of the store, waits for the wrapper and removes, and `remove_command` never yields; what the stop of the daemon cuts off goes to the sweep. Findings 1, 9 and 10 add three clauses.
9. **The test cases.** I walked all 60 against the statements and against the code they rest on (`LogBudget::take` for case 22, the empty file and the missing log in the reader for case 23, the variants of `ReadLogError` and `StorageError`, `RunId::new` for case 7, the 15 operations of case 43). Every kind A case names its input and its expected value and can be written against the public interface of `pero_state`. The cases 44 and 45 can be written with what the harness offers (`Sandbox`, `launcher`, `wait_wrapper`), with the clock of the sandbox and without a sleep: I did both by hand. A case that cannot run fails (33 as root, 44 and 45 without the binary) or writes `did not run` (43 (f) on macOS, which is right: APFS refuses the name with error 92); none passes by counting. Findings 3 to 6 are about wording.
10. **Board lines.** No new task: no contract type and no task of `pero-ops` is needed. The notes are below.

## What the probes showed

Scratch only, under `target/dr1-117/` of the worktree; no file of the design, no source and no test was changed.

**A probe of the standard library calls** (`probe.rs`, `rustc` 1.101.0), on macOS (APFS, user 502) and in a container on Linux (kernel 7.0.12, user 1001) on tmpfs, ext4 and overlayfs. All eight points of section 11 hold on all four:

- A folder made with the mode `0o700` has the bits 700 where one made with `0o777` has 755 (macOS) or 775 (Linux).
- A folder made at a name that a folder, a file, or a link to a folder, to a file or to nothing has: “exists”, the link stays a link, nothing appears where it leads.
- A rename of a folder onto a free name or an empty folder succeeds; onto a folder with a file it is “not empty”; onto a file or a link it is “not a directory”; both entries stay.
- A tree with links to a folder, to a file and to nothing is removed and what the links lead to stays; a tree removal at a link removes the link; at a regular file it fails and the file stays.
- A writer that makes its files as the wrapper does: after the rename of the place it can append through the handle it holds; a new file and a rename at the old path fail with “not found”; a temporary file it made just before the rename sits in the parked folder and goes with the tree.
- The race, 3000 rounds with a writer that never stops: finding 1.
- `commands` with the bits 500: the looks succeed, the rename and a new place are refused, the place stays (case 33 expects `Park`, which is right).
- A link at `commands`: the look says “no folder”; a folder made through it lands outside (the limit of CK6).
- A name that is not UTF-8: refused by APFS, made and listed on the three Linux file systems (case 43 (f)).
- The cost: finding 11.

**A probe with a real wrapper**, in a scratch copy of the workspace made with `git archive`, as a test target of its own that uses the harness; macOS only. Three tests, all passed:

- Cases 44 and 45 by hand, with the place made with `0o700`: the wrapper ends with status 0 for `echo hello` and for `echo oops >&2; exit 3`; the place holds exactly `output.log` and `result.json`; the result names the id, the step key and the attempt 1, with the exit code 0 and 3 and no `stop` and no `log_stop`; the log is the header and the one line, of the stream `Out` and `Err`.
- A place renamed and removed while its command waits, after which the command writes more than the cap of its log: the wrapper writes “cannot drop the middle of the log file … the log of the step probe is given up, and its command goes on”, then “cannot write the step result file … No such file or directory” and ends with status 1; the data root holds only `commands`, the same after the removal and after the end of the wrapper.
- A wrapper that is started when its place is gone: status 1, the command did not run, nothing was created.

## Notes for the tasks that follow

**222 and 223.**

- After `RemoveFolder`, call `remove_command` once more, then log (finding 1).
- Bound the retry after `IdTaken` (finding 9).
- Keep the text of a `CommandError` out of findings and out of answers of the API; it goes to the daemon log only (finding 10).
- An `Err` of `create_command` is no reason to stop: a probe then gives a finding that it could not run, and the gate still rejects the workflow and writes to the daemon log that its notification could not be started.
- Name the id “command” in log lines; it has the form of a run id and is none.
- Compare the step key and the attempt of the result with what the wrapper was given (CR2), and treat `None` as “the wrapper wrote no result”.
- 222 chooses the time limit of the notification; U3 makes one obligatory.
- 223 passes the mask of the secrets of the step to the wrapper, as 220 asks; the place is private but the finding quotes the log.

**300.**

- One `FileStore` for the whole daemon, and one call of `sweep_commands` at the start, after the bind of the socket and before the first call is accepted (U8, U9). No second value over the same data root in the same process.
- A case of its own: the daemon ends while a probe runs, and the next start sweeps the place while the wrapper is alive. Expected, from the probe: the wrapper ends by itself with status 1, nothing is created, and a sweep that meets the race of finding 1 counts one failure that the next start clears.
- The sweep costs about 0.3 ms a place on macOS (finding 11); nothing to do unless places can leak in number.

**118 and 235.** `commands` is a taken name at the top of the data root. The specification of 230 calls the root marker `117-state-root-marker`; on the board that task is 118, so 235 depends on 118 and not on this task.

**115 and 116.** The read of the result (CR1, steps 4 and 5) is one more read for `open_regular` and for a bound on the size (finding 8); `command_log` comes with the reader of 112.

## For the person

- CA1: the output of a probe and of the notification of the gate is not kept. I agree with choice (a).
- CA2: a command without a run that still runs when the daemon ends goes on to its end, and its result is dropped. The concept does not decide it; the behaviour is safe (ruling 4).
- CA3: the sweep at the start lists one folder and reads no file. Compatible with the concept (ruling 3).
- CA4: `commands` and the places are private to the user of the daemon, while run folders have the mode of the system. A reasoned difference (ruling 7); the mode of the whole data root is for 232.
- CA7 leaves one case open that only a wrong setup reaches: two daemons over one data root with different socket paths. For runs the store has “take the run if nobody owns it”; for commands the sweep of the second daemon removes the places of the first, whose probes then report that they have no result. No data is lost. A root marker with the process of the daemon (118) could refuse the second start.

## What I ran and what I did not

Ran:

- `ls -d ~/.pero` at the start and at the end: “No such file or directory” both times.
- The probe of the standard library calls: built with `rustc` and run once on macOS; once in a container, `docker run --rm` with the name `pero-linux-dr1-117-a`, image `ubuntu:26.04`, as an ordinary user, on tmpfs, ext4 and overlayfs, exit code 0.
- In the scratch copy: `cargo test --offline -p pero-acceptance --test dr1_probe -- --nocapture --test-threads=1`, 3 passed. The harness built the binary; only `pero wrapper` was started, through the launcher of the harness, inside sandboxes. Then `cargo clean` of the scratch copy.

Did not run:

- `scripts/check.sh`, `cargo test --workspace` and every test target of the product: the design adds no code.
- The 60 cases: there is no implementation yet.
- The probe with a real wrapper on Linux; there the row of section 9 rests on the probe of the standard library calls, whose answers are the same as on macOS.
- A trial merge with main; the main session reports it as clean.
- No `pero` binary was started by hand, and nothing was started with `prune`.

## Leftovers

Not removed, because that would need `rm`:

- `target/dr1-117/` in the worktree, ignored by git, 43 MB: `probe.rs`, `probe-mac`, `rustc-mac.txt`, `out-mac.txt`, `mac/run-69644/`, `linux.sh`, `out-linux.txt`, `src.tar`, `cargo-probe.txt`, and `ws/`, the scratch copy of the sources without build output.
- In the Docker volume `pero-linux-target-117`: `/tgt/dr1-117/probe`.
- In the Docker volume `pero-linux-ext4`: `/e/dr1-117/run-1237/`.
