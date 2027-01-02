Verdict: changes requested

# Code review 1 of 212-scheduler-recovery

Reviewed: the local diff `origin/main...HEAD` at head `7846301` (main `80a1c1c` is an ancestor). Under `crates/` the branch changes five files of `crates/pero-scheduler` and nothing else; no manifest and no lock file. The frozen tests are unchanged against `257d93c`, and against main the branch changes only the eight files of `tests/acceptance/tests/scheduler_recovery/` under `tests/acceptance/`.

One finding blocks: P2-1. The behaviour of `recover` conforms to the specification in every statement I read and ran; the finding is about the tests of the log.

## Findings

### P2-1. No test calls `recover` and reads the log: four plain faults of the log survive every test

- Where: `crates/pero-scheduler/src/recover.rs` lines 71, 90 and 98; `crates/pero-scheduler/src/recover/tests.rs` line 14 and lines 205 to 241.
- Reference: spec R44, R45, R46, R47; test cases U3 (“a recovery without a marker logs it with zeros”) and U4 (“`recover` logs nothing for it”); spec section 11 (the two ways to test the log lines); spec R19 (“the log says it at every start”).
- What is wrong: the nine unit tests call only the private functions `log_outcome`, `log_end` and `ordered`, and the acceptance target reads no log. So nothing shows that `recover` writes the line of a marker (line 90), writes the line at the end (line 98) or writes nothing before it answers `Err` (line 71). The test `u4_…` asserts that `ordered(Err(..))` logged nothing, which cannot fail for a function that has no log call, and says nothing of `recover`.
- Shown by seeded faults, each against all 46 acceptance cases and all 47 unit tests, none of which failed: L1 (the call of `log_outcome` left out), L2 (the call of `log_end` left out), L3 (an `error` line written before the `Err` is answered), L5 (`log_outcome` called twice). L1, L2 and L3 are faults a plain implementation or a later change can have.
- Why it is P2 and not P3: the `error` line of R45 is the only trace that a run was not adopted (R19: no answer of the API says it), and section 8 tells 300 that the assembly need not log the report. The shape that section 11 names as the way without a dependency, one function that turns an answer of `adopt` into an outcome and its line, was not taken: the mapping stands inline in `recover` and the line is a separate call, so nothing ties the line to the entry of the report.
- Where it ends: when tests of the crate fail under each of these four faults: the line of a marker not written by `recover`, that line written twice, the line at the end not written, and a line written on the path that answers `Err`. Either way of section 11 is open: a unit test through `recover` with an engine and the development dependency `pero-wrapper`, which section 11 allows, or a private function that holds the whole body of the call and is driven with answers made by hand, as `start_limited` in `start.rs` is. The first way also covers a recovery without a marker (U3) and the unreadable list (U4) as the test cases word them. Nothing of the product code has to change for the first way.

### P3-1. U3 compares the counts by parts of the line

- Where: `crates/pero-scheduler/src/recover/tests.rs` lines 193 to 202 and 215 to 223.
- Reference: spec R46, test case U3.
- What is wrong: `line.contains("5 driven")` also holds for “15 driven”, and “0 markers” for “10 markers”. The seeded fault M11 (every marker counted as driven) passes all 47 unit tests. Comparing the whole line would close it. It needs one particular wrong count, so it does not block.

### P3-2. The line of `Finished` says “found finished” for a run that the adoption gave up

- Where: `crates/pero-scheduler/src/recover.rs` lines 128 to 131.
- Reference: spec R44, R41, and the comment of `RecoveryOutcome::Finished` in 4.3 (“was found finished, or was given up”).
- What is wrong: for `Finished(cancelled)` after a give-up the recovery logs “it was found finished as cancelled”, beside the engine's own `warn` line that says the run “is given up and written as cancelled”. R44 fixes the members of the line and not its words, so this is wording only.

### P3-3. The comment of `recover` does not say what the crate does not enforce

- Where: `crates/pero-scheduler/src/recover.rs` lines 62 to 69.
- Reference: spec D12, KL7, KL9, section 8 (“Beyond the row”).
- What is wrong: the comment states the order (after `load`, before the loop, before a command) and is word for word that of 4.2, but not that nothing in the crate refuses a loop spawned earlier (KL9) and that a dropped future leaves the gate and the schedule held (KL7). The next reader is the developer of 300.

### P3-4. For the backlog of the test cases, not for the developer: the queued half of R20 is held by no case

- Where: `tests/acceptance/tests/scheduler_recovery/` (frozen), test cases section 10.
- Reference: spec R20 (“`Limits::reserve` counts a run that was found … `queued` … before any run task was polled”).
- What is wrong: the seeded fault N21 (the gate is not told of a run that was found `queued`) passes all 46 cases: no case reads `reserve` at the return beside a run that was found queued alone. The fault needs a branch on the status that no plain implementation has, and after the first poll such a run asks `Gate::run` itself, so it is minor. The code hands every `Driven` run over (line 82). A change of a frozen file goes through specification review.

## Rulings on the seven points

1. **The specification, R1 to R50 and D1 to D12: conforms.** One `active_runs()` (line 71). The sort names the three keys in the order of R3 (lines 109 to 114). `Engine::adopt` once per address, awaited before the next (line 77). RD1: between the answer of `adopt` and `Limits::adopted` stands only `started.summary().clone()` (lines 81 and 82), no `await`, and no `StartedRun` is kept for a later loop. A failed adoption is an entry and the loop goes on (line 88). RD2: `limits.release()` then `self.release()` (lines 96 and 97) on every path that answers `Ok`, with only the synchronous `log_outcome` since the last `adopted` and nothing between the two. The `?` of line 71 is the only early return and stands before anything is adopted or released. RD3: `recover` awaits only `active_runs` and `adopt`, spawns nothing, reads no clock, keeps nothing, takes no turn, and logs nothing for `Driven`. No behaviour beyond the specification.
2. **The concept, only the markers: holds.** `recover` reads the list of the markers and nothing else. `Limits::adopted`, `Limits::release` and `Scheduler::release` do no input or output. Run folders are read only inside `Engine::adopt`, for the runs that have a marker. Nothing of the history is read.
3. **The two fields and the public surface: as needed.** `store` and `starter` are `pub(crate)`, which is what the new module needs and what section 7 allows; nothing else of `scheduler.rs` changed. The exports are exactly those of section 4: `RecoverError`, `Recovery`, `RecoveredRun`, `RecoveryOutcome`. `RecoverError` is as the Errors decision asks: `thiserror`, the cause as `#[source]`, not `#[non_exhaustive]`, lower case, no full stop, no secret.
4. **The log lines: the words and levels conform; the tests do not reach `recover`.** `Finished`, `Leftover` and `NotActive` are one `info` line each with the run id, the workflow and the space, `Finished` with the status; `Driven` has none; a failed adoption is one `error` line with the whole chain of sources and the words of R45; `Held` is one `warn` line that promises nothing; the line at the end counts the markers and each outcome. No secret can reach a line: the values are the three names and the texts of `AdoptError` and its sources, which hold paths of the data root as section 5.7 allows. Testing on the private functions is enough for the words and levels (thirteen faults inside the two functions, twelve caught) and not enough for the statements about `recover` itself: that is P2-1.
5. **Seeded faults: see the next section.** The gross fault fails all 46. F1 to F10 each fail exactly the cases of their rows. Of my own neighbours, what survives and is a finding is P2-1 (L1, L2, L3, L5), P3-1 (M11) and P3-4 (N21).
6. **The rule from 174: no breach.** The unit tests are synchronous and run nothing on another thread or in another process. The 46 frozen cases run in process on the local test flavor; in all eight files every move of the clock, every `waits_pass` and every `found_ends` is followed by a wait for an event (`run_written`, `launched_in`, `seen`, `looked_and_settled`) before anything is read, and the clock is set only before the stage.
7. **Quality: good, with P3-2 and P3-3.** The names are those of the specification. The module comment and the paragraph in `lib.rs` say what the recovery does and that the loop is spawned only after it. No dead code; `Chain` and the log capture of `crate::tests` are reused, nothing is duplicated. The tests never sleep, read no clock and touch no file: the path in their `StorageError` is a made-up string.

## Seeded faults

All in one scratch copy of the tree under `target/cr1-212/`, with its own build folder, `--locked --offline`; never in the worktree. The switches are read at run time in a rewritten copy of `recover.rs`; without a switch the copy passes the 46 cases and the 47 unit tests. 66 faults, one at a time: 56 caught, 10 survive.

- **Gross.** G0, a `recover` that does nothing: all 46 fail. G1, nothing adopted, every address reported `NotActive`, both releases: 38 fail; the cases 1, 4, 13, 26, 27, 28, 37 and 38 pass, which confirms the observation of the acceptance test author. Case 44 fails under G0 and G1 and under no other fault of mine.
- **The table, F1 to F10.** Each fails exactly the cases of its row: F1 18 to 23, 25, 34; F2 1 to 25, 27, 35, 37 to 43, 45, 46; F3 1, 3, 4, 6, 8, 18, 19, 26 to 36, 45, 46; F4 6; F5 2, 6, 7, 18, 19, 24; F6 18 to 23, 25, 34; F7 5 to 7, 10 to 13; F8 4; F9 46; F10 36, 45. F5 and F9 also fail the unit test of the order.
- **Adopted after a yield.** A yield before `adopted`, a yield after it, and a second loop with a yield: each fails 18 to 23 and 25. 64 yields before the releases: the same cases. A second loop with no yield (N1B) survives.
- **A release too early.** The gate, or both, released before the last adoption: 19, 25, 34. The schedule released before the adoptions (N2B) survives.
- **A release skipped after a failed adoption.** Both skipped when any adoption failed: 6 to 13, 33. When the last failed: 7 to 13, 33. When all failed: 8 to 13, 33. The gate only: 6 to 13. The schedule only: 6, 8, 33.
- **The two releases.** Exchanged (N5) survives. A yield between them, or before them: 18 to 23, 25.
- **The order.** A sort by the run id alone passes the 46 cases, as section 10 of the test cases says it must, and fails the unit test of the order. The later keys falling, or exchanged: case 46 and the unit test. The newest first: 2, 6, 7, 18, 19, 24 and the unit test. The report turned round: 2, 6, 7, 18, 19, 24, 46.
- **The list and the call.** A second read of the list: case 3. `adopt` called twice: 3, 12, 46. An empty list that returns before the releases: 1, 4, 26, 27. A second call refused: 5. A failed adoption that ends the call with `Err`: 5 to 13, 33.
- **An outcome mapped to its neighbour.** `Finished` as `Leftover`, as `NotActive` or with another status: 2, 31, 43. `Leftover` as `NotActive`: 2, 32. `NotActive` as `Leftover`: 3, 46. `Held` as `NotActive`: 5. A failed adoption with no entry: 5 to 12, 33.
- **The gate and a failed adoption.** A failed adoption named to the gate: case 8. The gate told only of runs found queued: 18 to 23, 25, 34. The gate not told of runs found queued (N21) survives.
- **The log, in `recover`.** L1 to L5 pass all 46 cases and all 47 unit tests: the line of a marker not written, the line at the end not written, a line on the error path, a line of the recovery for `Driven`, the line of a marker twice.
- **The log, inside the two functions.** Twelve of thirteen caught by the unit tests: `Held` with the line of the other errors, `Held` at `error`, `Held` promising a second try, the sources left out, the status left out, `Leftover` at `warn`, `Held` not counted as failed, the words of the second try left out, a failed adoption at `warn`, the space left out, a line for `Driven`, no line at the end without a marker. M11 survives.

What survives, rated:

| Fault | Rating | Why |
| --- | --- | --- |
| N1B, N2B | No finding | Cannot be seen over the file store, where no task is polled inside `recover` (G6); the approved test cases leave them to RD1 and RD2. By reading the code is right. |
| N5 | No finding | Two synchronous calls with nothing between them; the specification says the counts do not need the order. Held by RD2; by reading the code is right. |
| L4 | No finding of its own | Held by RD3; by reading `recover` logs nothing for `Driven`. A test through `recover` (P2-1) would hold it too. |
| L1, L2, L3, L5 | P2-1 | Plain faults that no test catches. None starts a run past a limit or loses a run, so not P1. |
| M11 | P3-1 | Needs one particular wrong count. |
| N21 | P3-4 | Needs a condition no plain implementation has; about the frozen cases. |

## What I ran

macOS, in the worktree, each its own command:

- `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone and first: 1 passed.
- `cargo test -p pero-scheduler --lib --locked`: 47 passed.
- `scheduler_recovery`: 46 passed, three times, and 46 passed once with `--test-threads=1`.
- `scheduler_limits`: 96 passed. `scheduler_schedule`: 78 passed.
- `cargo test -p pero-engine --lib --locked`, before the whole check: 193 passed.
- `scripts/check.sh`, whole: exit 0, “all checks passed”, 114 `test result: ok` lines and no other result line, 5803 passed, 0 failed, 0 ignored, no panic line. The counts are those of the developer's log.
- Afterwards no wrapper process was found, at the end too, and no Pero folder exists in the home folder, at the start and at the end.

Linux, one container from `ubuntu:26.04` (aarch64, 12 processors, rustc 1.101.0, an ordinary user, the worktree read-only), only what the developer had not run there: `scheduler_limits` 96 passed, `scheduler_schedule` 78 passed, no wrapper process left.

Scratch, macOS: the copy without a fault, 46 and 47 passed, before and after the last switch was added; then the 66 faults above, in 53 runs of the acceptance target and 24 runs of the unit tests.

## What nobody has verified

- The whole check on Linux. There the developer ran the lint, the unit tests and the new target, and I ran the two neighbours, all on aarch64; the check on GitHub runs on x86-64.
- The engine targets that start a real wrapper ran only inside the whole check on macOS, not as commands of their own, and not on Linux.
- A call of `recover` that writes its lines through the log facade: see P2-1. No test reads the log of a recovery, in process or with a real daemon.
- A real daemon that is stopped and started again: the tests of 300.
- A store that gives way inside `active_runs` or `adopt`. Over the file store three orders cannot be seen (N1B, N2B, N5) and are held by reading alone.
- The no-fault path of the scratch copy equals the code of the branch by reading and by the two baseline runs, not by a build of the same bytes.
- The recovery with many markers: no time or memory was measured.
- A8 of the specification waits for the person; nothing of the hard case is frozen.

## For other tasks

For 300:

- `RecoverError::ActiveRuns` and `LoadError::ActiveRuns` print the same words, “cannot list the active runs”, as section 4.4 orders. The message with which the assembly ends the start should name the phase, or the log cannot tell a failed `load` from a failed `recover`.
- `recover` logs by itself and the assembly need not log the report, but until P2-1 is closed no test shows that a call writes the lines. The acceptance test of 300 for “the error line in the log for a run whose adoption failed” is the first test through a real logger: it is worth reading the whole line there (level `error`, the run id, the workflow, the space, the words “keeps its marker”, the chain of sources) and the line “the recovery is done: …”.
- Nothing in `pero-scheduler` refuses a loop that is spawned before `recover` has returned (KL9), and a dropped `recover` leaves the gate and the schedule held (KL7). The comment of `recover` states the order and neither of these (P3-3).
- With the file store `recover` completes in one poll. If a store that gives way ever stands under the daemon, the orders of RD1 and RD2 become visible and need cases of their own.
- For each run that is driven the engine writes its own `info` line, and for a run that is given up a `warn` line; the recovery then writes “found finished as cancelled” for the same run (P3-2).

For 304:

- Nothing beyond the row. Shown by runs: `Limits::reserve` answers `Busy` at the return of `recover` beside a run that was found running (case 18), before any run task was polled; no case reads it beside a run that was found queued alone (P3-4).
- The cases 13 (a cancel of a run whose adoption failed answers `GivenUp`) and 37 (a resume of a run found in needs attention) also pass when nothing is adopted at all, so they show the commands of the engine and not the recovery.

## Leftovers

All under `target/cr1-212/` of the worktree, ignored by git, none removed because no session runs `rm`:

- `tree/`: the scratch copy of the tracked files, with the fault switches in its `crates/pero-scheduler/src/recover.rs`.
- `out/`: about 90 output files of the runs; `summary-1.txt`, `summary-2.txt`, `summary-3.txt`; `summary.py`; `linux/` with the two scripts of the container.
- The scratch build folder was emptied with `cargo clean` (13595 files, 2.5 GiB) and no longer exists.
- In the Docker volume `pero-linux-target-137` the folder `u212c` is empty after `cargo clean` there (4265 files, 1.8 GiB) and remains as an empty folder.
- Two oversized command outputs (see the slips) were cut and kept by the tool in its own session folder, outside the repository.

## Refused commands

None.

## Slips of this session

- The first freeze check named the whole of `tests/acceptance` against `257d93c` and printed the merge of main; its output was not used. Repeated for the folder of the target alone: empty; and against main for the rest of `tests/acceptance`: empty.
- The first baseline in the scratch named two packages with `--lib`, so the 22 unit tests of the acceptance harness ran there too, which start real processes. No fault was set; all 22 passed and no process was left. Every later scratch run names one package and one target, and no fault ever ran against a real target.
- For a short time five test programs ran at once, four fault runs beside the whole check, where the limit is four. All ended normally; afterwards at most four.
- One search printed far more than intended and was repeated narrower.
