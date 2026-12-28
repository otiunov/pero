# Code review 1 of 120-wrapper-run: paused, unfinished, no verdict

This file is not `code-review-1.md` and it carries no verdict. The person paused the loop while the review was in work, and the main session asked for the state so far. Everything below is provisional: a level or a conclusion written here becomes a result only when `code-review-1.md` is written from a finished review.

Reviewed head: `14cebcf156f674109101c9ec7798de317bceb1a3` on `task/120-wrapper-run` (it holds main 657cad7). Product code: `git diff 0f7ab0f 14cebcf`. Frozen acceptance tests: `0f7ab0f61df6daaadd65f9671e9d9e8a01445ae2`.

## State at the pause

- **Tree.** `git status --porcelain` was empty before this file was written. The review changed no file under `crates/`, `tests/`, `docs/` or `tasks/`. Every mutant lived only in a scratch copy of the crate under `target/review-120-c1/mut/`, and that copy was compared with `crates/pero-wrapper/src` (`diff -r`, no difference) after the last batch.
- **Processes.** All runs I started have ended. `pgrep -fl "pero wrapper"`, `pgrep -fl "pero daemon"` and `pgrep -fl "pero_wrapper-"` found nothing more than 30 seconds after the last run. I ran `kill`, `pkill` and `killall` on nothing and sent no signal by hand.
- **X7.** On the scratch copy the only test command that ran was `cargo test --manifest-path target/review-120-c1/mut/Cargo.toml --lib --offline -- --skip real::`, each time with a time limit. No `real::` test, no acceptance test, no `cargo test --workspace` and no `scripts/check.sh` ran on a mutant. No mutant touched how an id is obtained, added a call that reaches the system, or changed `pero-platform`.

## What is checked

### Reading (all eleven points of the launching prompt were read through once)

Read in full: `spec.md`, `test-cases.md`, `design-review-2.md`, the section “Development, iteration 1” of `notes.md`, every file of `crates/pero-wrapper/` in the diff, the frozen acceptance tests of `wrapper_run` and the harness `tests/acceptance/src/wrapper.rs`, the parts of `pero-platform` the wrapper calls (`signal.rs`, `process.rs`, `sys/`), `crates/pero/src/{main,logger,engine}.rs`, and the signal and child code of Tokio 1.55.1.

1. **Safety (point 1). No P0 found so far.** The product names `pero_platform::send_signal` in one place, `signals.rs:24` (`Sender::system`). `Sender::system()` is taken in three places: `command.rs:37`, `launcher.rs:35`, `adopted.rs:38`. The sender is called in three places:
   - `shell.rs:99`, `SignalGate::send`: `Group(P)` or `Process(P)`, where P is the id of the shell, read once from the `Child` the wrapper started and holds. The gate refuses when the shell is collected or has no usable id. `SignalTarget::Group` exists only at `shell.rs:96`; the group number is formed inside `pero-platform`, which refuses 0, 1 and what would become −1. The shell is started with `process_group(0)` (`shell.rs:140`); `std` sets the group before the exec in both of its start paths and reports a failure as a failed start, so a shell that runs always leads its own group. P cannot be the wrapper's group or the daemon's.
   - `launcher.rs:170`, `Held::request_stop`: `Terminate` to `Process(W)`, W from the start of the wrapper, under the lock of Q6; the held id is gone after `wait` is ready and after a drop.
   - `adopted.rs:70`: `Terminate` to `Process(pid)`, only after the checks of L3 in their order (`Pid::new`, not 1 and not the own id, the start time, liveness).
   - `Signal::Kill` appears only in `sequence.rs` (lines 147, 148, 172). Every send there follows a look or a `try_collect` that answered “not ended”; nothing is asked for after the collection, and the gate would refuse it.
   - There is no `Child::kill`, no `start_kill`, no `kill_on_drop`, no `libc`, no `nix`, no `unsafe`, no `Command` that runs `kill`. A dropped Tokio `Child` is only put on the orphan queue; nothing is signalled.
2. **Unit tests against X2, X4, X6, X11 (point 2).** No test sends a signal itself. Ids handed to a path that could send are 2147483647, 0, 1, the own id, or a held child (cases 53 and 56). `Launcher::new` and `run_wrapper` appear only in `tests/real.rs`; `real.rs` has no timeout, no grace, no stopper and no stop request. Nothing found.
3. **Stop sequence (point 3).** S1 to S11 read as implemented in `sequence.rs` and `shell.rs`; the interim marks with task 122 are at the head of the file and at S3, S4, S6, S8, S10 list 1 and T6. The four readings of the developer look sound: case 46 asserted at `command::supervise`; case 42 with two “not ended” answers; case 34 without “no sleep pending”; one look after the kill of S4.
4. **`StartedStep`, `Stopper`, Q6 (point 4).** The lock is taken inside each poll and is not held across an await; the held state ends in the ready poll and in `Drop`; `request_stop(&ProcessRef)` and `wrapper_is_alive` check the id and the start time first.
5. **Result file and the rest (point 5).** One writer through `write_atomic`; `ended_at` read after the collection; the result of K7 and R4 as specified; the environment built explicitly, `PERO_TEST_CLOCK` only for the wrapper; three `Stdio::null()`; nothing but `wrapper` in the arguments; three groups.
6. **Frozen acceptance tests (point 6).** The freeze holds (below). Cases 9 to 15 and 17 to 20 read against the code: none passes for a wrong reason so far. A 25 second command that ended by itself would give `exited` with code 0 and no `stop`, and the target runs in about 1.5 seconds.
7. **Kind U table (point 7).** Complete; case 67 withdrawn; the extra test for F15 is there.
8. **Workspace rules (point 8).** Nothing found: no `unwrap`, `expect`, `panic` or printing outside tests, no `unsafe`, no `cfg(target_os)`, typed errors, time only from the clock, no new package.
9. **Linux (point 9), by reading only.** What the first Linux run could break: the order of SIGCHLD and the state `Z` in `/proc/<pid>/stat` (U1); what `dash` does with the trap commands of the stop cases (U7); the output format of `/bin/ps -o pgid=`; the races of cases 14 and 20, where both outcomes are allowed. Tokio uses a pidfd on Linux, so the first poll of a `wait` may be pending for one turn of the driver; the harness and the F15 test tolerate that.

### Checks on the unchanged tree at 14cebcf, in the order of X7

| Command | Result |
| --- | --- |
| `cargo test -p pero-wrapper --lib --locked -- --skip real::` | green, 41 passed, 9 filtered out, 0.05 s |
| `cargo test -p pero-wrapper --lib --locked -- real::` | green, 9 passed, 0.06 s |
| `cargo test -p pero-acceptance --locked --test wrapper_run` | green, 22 passed, 1.58 s (1.41 s inside the check) |
| `scripts/check.sh` | green, “all checks passed”, 998 tests passed, 0 failed |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | green |
| `cargo build --workspace --locked` | green |
| `pgrep` looks 32 s after the last run | nothing |
| `git diff --exit-code 0f7ab0f61df6daaadd65f9671e9d9e8a01445ae2 HEAD -- tests/acceptance/` | no output, exit 0 |
| `git diff origin/main...HEAD -- Cargo.lock` | the two expected lines only |
| `crates/pero/` against main | unchanged |

The outputs are in `target/review-120-c1/01-…` to `06-…`.

### Mutants (49 defined, all 49 run; one first definition did not compile and was redefined)

Judged only by the 41 tests outside `real`, on the scratch copy.

- **Failed an assertion in a run that ended (32):** S01, S07, S09, S10, S16, S24, S25, H01, H02, H04, L01, L03, L05, L06, L07, A01 to A07, A09, C01, C02, C04, C10, D01, D02, D04, D05, D06.
- **Failed an assertion, and other tests never ended, so the time limit ended the run (7):** S04, S05, S06, S19, C05, C08, D03.
- **No assertion failed; the fault showed only as tests that never ended (5):** S02 (T3, `>` for `>=` at the deadline), S08 (S4, no kill of the shell itself), S12 (S4, the kill is not sent once only), S15 (S4 and S5, `>` at the end of the grace), L04 (Q6 and F15, the lock kept across the wait: `stopping::a_stop_request_is_sent_while_the_wait_is_pending` never ends, which is what a held lock does).
- **Passed unnoticed (5):**
  - S11, S8: one more group kill asked for after the collection. The scripted shell sends through the product's `SignalGate`, which refuses, so the recorder sees nothing. The product stays safe through the gate.
  - S13, the reading at S7: no look right after the kill. Equivalent: the notification that is kept causes the look.
  - S14, S3 and S5: the clock is read before the shell is asked. No unit case has “the shell has ended and the grace has passed at one look”.
  - L02, Q6: the ready poll does not end the held state. Equivalent on one thread, because `Drop` ends it right after.
  - H05, K4: `HeldShell::try_collect` does not mark the shell as collected. No unit test can build a `HeldShell` without a process; the code reads right (case 73 is a reading case).
- **Did not compile (1):** the first definition of L01 (`let _ = self.lock();`, lint `let_underscore_lock`).
- **Judged by reading and not made as mutants,** because they touch how a group is formed or only a `real` or acceptance test could catch them: `process_group(0)` removed from `HeldShell::start` or from `Launcher::start`; the answers of `has_ended` swapped; `started_at` read before the listeners; `env_clear` removed.

After every run that ended on its time limit I waited 31 seconds and looked with `pgrep`; nothing was left in any of them.

## Candidate findings so far (all P3; levels provisional)

No candidate at P0, P1 or P2 so far. This is a state, not a verdict.

1. **P3, `sequence.rs:65`, R5, R6, T4.** With Tokio's listener, a SIGTERM that arrives between the installation of the listeners and the first look is not yet visible to `has_arrived` at that look: the watch channel is updated only when the signal driver runs, at the next park. It is found at the second look with the same result, except with a timeout of `0s`, where the cause becomes `timeout` and R5 with R6 give `requested`. From outside this cannot be told from a request that arrived a moment later, which is why I hold it at P3. Established by reading Tokio's source, not by an experiment. Unit case 38 cannot see it: the scripted notification is visible at once. The level is to be weighed once more when the review is finished.
2. **P3, tests, S3 and S5.** No unit case has the shell ended and the grace passed at one look (mutant S14).
3. **P3, tests, S8.** “Nothing is sent after the collection” is held by the gate and cannot be seen at the level of the sequence in the scripted tests (mutant S11).
4. **P3, tests, T3 and S4.** A wrong comparison at the deadline or at the end of the grace, a missing kill of the shell itself and a kill that is not sent once show only as unit tests that never end, not as a failed assertion (S02, S08, S12, S15; L04 is of the same kind, for the lock of Q6). In the pull request check such a fault would show as a job that runs into its time limit.
5. **P3, `tests/stopping.rs:76-96`, case 55.** The test drops two stand-ins that still run and removes their temporary folder under them: lines “No such file or directory” on the standard error of a green run, and a folder that may stay if a write lands during the removal.

## What is still open

- Nothing more has to be run. The remaining work is the write-up: `code-review-1.md` with the verdict line, each finding with its exact file and line (two reads of `sequence.rs` and `shell.rs` for the final line numbers were cut off by the pause), the answers to the eleven points, and the section in `notes.md`; then the commit.
- The level of candidate 1 is to be weighed once more.
- A last `pgrep` look before the verdict, since the review will have been resumed in a new session.

Unverified, and it will stay so in the finished review unless somebody runs it: everything on Linux; two threads on the lock of Q6 (the claim of L02 is from reading); the corner of candidate 1.

## Scratch files

All under `target/` of this worktree, which git ignores; none is in a commit.

- `target/review-120-c1/01-unit-skip-real.txt` to `06-build.txt`: outputs of the checks on the unchanged tree.
- `target/review-120-c1/10-mut-baseline.txt`, `11-mutants-batch1.txt` to `11-mutants-batch6.txt`, and `target/review-120-c1/mutants/<id>.txt`: outputs of the mutant runs.
- `target/review-120-c1/mutate.py`: the driver. It restores the copy from `crates/pero-wrapper/src`, applies one text replacement and runs only the command named under X7 above.
- `target/review-120-c1/mut/`: the scratch copy of the crate (`Cargo.toml` with its own `[workspace]`, a copy of `Cargo.lock`, `src/`, `tests/fixtures/`) and its build output in `target/review-120-c1/mut/target/`, about 440 MB. The sources there are equal to the committed ones. The build output can be removed with `cargo clean --manifest-path target/review-120-c1/mut/Cargo.toml`; the rest goes with a `cargo clean` of the worktree. I removed nothing, so that the finished review can still read the outputs.
