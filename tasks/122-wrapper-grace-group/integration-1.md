Verdict: approved

# Integration tests 1 of 122-wrapper-grace-group

Tested: the local branch `task/122-wrapper-grace-group` at `97a4b12` (code review 4 approved; the code is that of `4f55cbe`), in its worktree, on macOS (Darwin 27.3), on a shared machine under load. The branch holds main `c9908ff`; main is now `5fd30e1` (only `pero-workflow` code of task 102), and it was not merged here: the publish step does that. Nothing ran on Linux.

## Findings

None. No test failed, nothing was flaky, no process was left behind, and the probes with real processes behaved as the specification says. No P0, P1, P2 or P3 finding is new in this step. The P3 backlog of the code reviews (F2, F4, F6, F9, F10, F11 in `code-review-4.md`) stays as it is.

## What I ran

Every output is a file under `target/it1-122/`. Every test binary and every probe ran under `perl -e 'alarm shift; exec @ARGV' <600 or more>`; no limit was reached and no binary was interrupted. After every run, and again 30 seconds later, I took the six looks of XG8 (`pgrep -fl` for `pero wrapper`, `pero daemon`, `pero_wrapper-`, `wrapper_grace_group-`, `wrapper_run-`, `wrapper_logs-`). During the probes I added two more looks, for the probe binary and for the marker `sleep 15.41`.

| No. | What | Result |
| --- | --- | --- |
| 70 | `git diff --exit-code main -- tests/acceptance/src tests/acceptance/Cargo.toml tests/acceptance/tests/wrapper_run tests/acceptance/tests/wrapper_logs tests/acceptance/tests/wrapper_logs_pure` | No output, exit 0 |
| 71 | `scripts/check.sh` with a limit of 2400 s (`check.txt`) | Green, exit 0, 34 s: **2420 passed, 0 failed, 0 ignored**. Inside it: `wrapper_grace_group` 5, `wrapper_run` 22, `wrapper_logs` 25, `skeleton` 43, the unit tests of `pero-wrapper` 122 |
| — | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Green, exit 0. Cargo found every crate already checked on this source by the code review, so nothing was checked again (`clippy-linux.txt`) |
| — | `cargo build --workspace --locked` | Green, exit 0 |
| 72 | `wrapper_grace_group` 10 times from its built binary, plus once with `--test-threads=1` (`runs/`) | 11 of 11 runs green, 5 passed each time. 0.61 to 0.72 s; 1.20 s with one thread |
| 73 | `wrapper_run` 10 times, plus once with one thread | 11 of 11 green, 22 passed each time. 1.42 to 1.57 s; 2.84 s with one thread |
| 73 | `wrapper_logs` 10 times, plus once with one thread | 11 of 11 green, 25 passed each time. 2.20 to 2.44 s, and once 5.31 s (run 3; slow, no watchdog involved); 4.35 s with one thread |
| 74 | `skeleton` | 43 passed (inside the check) |
| 75 | The six looks, after every run and 30 s later: 68 looks for the series and the check, 18 for the probes, and one final pair | Nothing found at any look |
| 76 | Run times by eye | The same as in the reviews (0.6, 1.5 and 2.3 s). No run is longer by a grace (10 s) or a watchdog (60 s): no frozen case waits for a poll that never comes |

The acceptance tests of the task, from the list in `notes.md`, are the five tests of the target `wrapper_grace_group`. I ran them through the built binary of that target, which `cargo test -p pero-acceptance --test wrapper_grace_group` runs too. All five passed in all 12 runs (the 11 runs above and the one in the check).

### The freeze

- `git diff --exit-code 8a0b196eb6f1b3e646e70e53dbb267241f962fdc HEAD -- tests/acceptance/tests/wrapper_grace_group`: empty, exit 0.
- `git diff --name-status origin/main...HEAD -- tests/acceptance/` (`origin/main` = `main` = `5fd30e1`): exactly the six files `main.rs`, `output.rs`, `poll.rs`, `request.rs`, `support.rs`, `wait.rs` of `tests/acceptance/tests/wrapper_grace_group/`, all `A`. No other file under `tests/acceptance/` is changed.

### Flaky

None. No test failed in any run.

### Failure in merged code

None.

## The probes with real processes

The probes are tests of a scratch package, `target/it1-122/probe/` (not in the workspace, not committed). It uses the public interface of `pero-wrapper` and the harness of the acceptance crate by path, and includes the frozen `support.rs` of `wrapper_grace_group` by path for `Case`, `LINGER`, `checked` and `wrapper_ends_with_0`. No file of the tree was changed. Nothing in a probe sends a signal. The only signals came from the product: a wrapper stopping a step that the probe had started, asked through `Stopper::request_stop`. Every probe command ends by itself within 30 s and holds no `kill`. Every probe on the test clock runs its checks inside `checked`. Processes are looked up only with `process_start` and `process_is_alive`, for ids that the step's own command wrote into its own folder. The outputs are `probe-a.txt` to `probe-e.txt`.

- **The lines of GE4 of a real wrapper** (`runs/*-t1.txt`, and every other run). In `wrapper_grace_group` with one thread, the line `the grace of the step s has passed: its process group is killed` stands once under each of cases 1, 3 and 4 and not under cases 2 and 5. It carries the time of the test clock (T0 + 70 s, T0 + 10 s, T0 + 70 s) and the step key, and not the command. Every run has it 3 times. In `wrapper_run` it stands 5 times in each run, under cases 11, 12, 13, 14 and 19, which are exactly the cases where a grace passes. In `wrapper_logs` it stands once, under case 065. These 99 lines are the only log lines of a wrapper in all 33 runs. No line “cannot see whether …” and no line “… was not sent …” appears anywhere, in the runs or in the probes.
- **System clock, a child that ends soon after the shell** (probe A, 5 rounds; FINISH with a child that ends about 0.5 s after the termination signal, grace 10 s, no `PERO_TEST_CLOCK`). In each round the shell ended about 7 ms after the request and the child about 520 ms after it. The result appeared 1005 to 1011 ms after the request: at the first poll, about 0.5 s after the child had ended. Each result was `signaled 15` with `stop` requested, `saved.txt` was written, and the wrapper exited with 0. The test moved nothing; the wait was an event under the watchdog.
- **System clock, a child that outlives the grace** (probe B, 3 rounds; LINGER, grace 3 s). The child answered `ping1` after the shell had ended. The result appeared 3007 to 3009 ms after the request, and the child was gone at the same moment. Each result was `signaled 15` with `stop` requested, there was no `survived.txt`, the line of GE4 was written once per round with the real time, and the wrapper exited with 0.
- **The shape of 017 N6** (probe C, 40 rounds; system clock, grace 1 s). On the termination signal a member starts `sh -c "echo \$\$ > grand.txt; exec sleep 15.41"` in the background and exits in the same moment. In all 40 rounds the grandchild had written its id, was waited for as a member, and was gone when the wrapper ended: `process_start` gave `None` at once, 40 of 40 times. Each result came 1002 to 1012 ms after the request, `signaled 15`. `pgrep -fl "sleep 15.41"` found nothing right after the probe or 30 s later. On macOS the look is exact (017 N5), so this shows that nothing survives, not the Linux window.
- **A stopped command whose shell has short-lived children** (probe D; test clock, no timeout, grace 10 s, stop by request; 20 rounds each). The question was whether the result appears within 5 s of real time without a move of the clock, and otherwise one move of `GROUP_POLL` at a time.
  - GATE: 19 of 20 rounds needed no move. One needed one move, and its `ended_at` was T0 + 1 s.
  - STEPS: 20 of 20 needed no move.
  - PARTS: 19 of 20 needed no move. One needed one move.
  - In all 60 rounds the result was `signaled 15` with `stop` requested, and no round needed a second move. So about 1 stop in 20 of such a command waits for one poll on a clock that stands. The review expected this.
- **A grace of `0s` with a child that outlives the shell** (probe E, 10 rounds; LINGER, test clock). In every round the result came without a move of the clock, with `ended_at` T0, `signaled 15` and `stop` requested. The child was gone, there was no `survived.txt`, the line of GE4 was written once per round at T0, and the wrapper exited with 0.

### Not run

- **The failure path of `checked` (TR2), not run, by the main session's word.** In its worst case it leaves an idle `pero wrapper` on a clock that stands. `checked` never had to let a wrapper go in any run of this step, because nothing failed.
- **“Cannot tell”**, for the shell or for the group, was not forced. I know no safe way to produce it without root (`code-review-4.md`). It is held by the unit tests.
- **Linux, entirely.** Nothing of this task ran there: not the look at the group over `/proc`, not the stop of a real step, not the cost of one look on a machine with many processes. Only the lint for the Linux target ran, and it was cached. The first run on Linux is the GitHub check at the publish.

## Signals and deletions

I sent no signal, from a shell or from code: no `kill`, `pkill`, `killall` and no `kill -0`. I looked only with `pgrep`. I ran no `rm` and deleted nothing. Nothing ran as root.

## For the person

- **A stop can take the whole grace when a child lingers.** If a step's command leaves a process that ignores the termination signal, the stop now lasts the whole grace (the default is one minute), even when the shell itself died at once. The process is then killed. On the system clock this was exactly the grace: 3.0 s for a grace of 3 s. A repeated stop request does not shorten it.
- **A child that finishes soon after the signal adds up to about one second.** When a child ends shortly after the termination signal, the stop ends at the next one-second poll, not at once. Here that was about 1.0 s after the request for a child that ended after 0.5 s. A step that is one process ends as fast as before.
- **What the log says.** The result does not say that the group had to be killed. The wrapper's log says it, once per stop, at `warn`: `the grace of the step s has passed: its process group is killed`, with the step key and without the command. A stop that found the group empty writes no line.
- **Tests on a clock that stands.** About 1 in 20 stops of a command that runs short `sleep`s in a loop (GATE, PARTS) gives its result only after the test moves the clock by `GROUP_POLL`. Tests of the engine and the assembly that stop such commands must allow for that. A test that fails while such a wrapper waits leaves the wrapper running unless it moves the clock on its way out, as `checked` does.
- **What stays behind.** On macOS nothing of a stopped step was left in any probe: a child that ignored the signal, a grandchild started in the last moment, and a child under a grace of `0s` were all gone when the wrapper ended. Linux is unverified until the GitHub check.

## What is left under `target/`

`target/it1-122/` (about 503 MB, almost all of it the build folder `probe/target/` of the scratch probe package), ignored by git and not committed:

- `check.txt`, `check.start`, `check.exit`, `check-results.txt`, `clippy-linux.txt`, `build.txt`, `freeze1.txt` to `freeze4.txt`, `case70.txt`
- `runs/` (33 run outputs and `summary.txt`), `runs.sh`, `runs-sh.txt`
- `looks.sh`, `looks2.sh`, `looks.txt`, `looks-probes.txt`
- `probe/` (the scratch package: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `src/lib.rs`, `tests/probe.rs`, and `target/`), `probe-build.txt`, `probe-a.txt` to `probe-e.txt`, `probe-d-gate.txt`, `probe-d-steps.txt`, `probe-d-parts.txt`

`cargo clean --manifest-path target/it1-122/probe/Cargo.toml` removes the probe build, and `cargo clean` in the worktree removes all of it. The sandboxes of the probes were temporary folders of the harness, which removed them itself. The scratch of the earlier steps (`target/cr1-122/` to `target/cr4-122/`, `target/dev1-122/` to `target/dev4-122/` and the others) is untouched.
