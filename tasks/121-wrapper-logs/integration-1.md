Verdict: approved

# Integration 1 of 121-wrapper-logs

Run in the worktree `.worktrees/121-wrapper-logs`, on the local branch `task/121-wrapper-logs`, on macOS (Darwin 27.3.0). Nothing ran on Linux.

No finding. Nothing failed, and nothing was flaky.

## The merge

- `git fetch -q origin`; `origin/main` is 0e9756e (140-access merged).
- `git merge origin/main` into head 7faa015: clean, merge commit d0bcba8. It adds the crate `pero-access`, the target `tests/acceptance/tests/access/` and one line each in `tests/acceptance/Cargo.toml` and `Cargo.lock`.
- `git diff 7faa015 HEAD -- crates/pero-wrapper tests/acceptance/tests/wrapper_logs tests/acceptance/tests/wrapper_logs_pure`: empty. The merge changes no file of the task.

## The tree

Before every run that started a process, `git status --porcelain` was empty: only the committed tree ran. No source or test file was changed. The only file written outside `target/` is this report.

## What was run

Every output is a file under `target/it1-121/`.

| # | Command | Result | Output |
| --- | --- | --- | --- |
| 1, case 128 | `scripts/check.sh` | Green, exit 0. **1 751 passed**, 0 failed, 0 ignored | `check.log` |
| 2 | `cargo build --workspace --locked` | Built | `build.log` |
| 2 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Nothing found | `clippy-linux.log` |
| case 122 | `cargo test -p pero-wrapper --lib -- --skip real::` | 79 passed, 11 filtered out | `case122-unit-noreal.log` |
| case 122 | `cargo test -p pero-acceptance --test wrapper_logs_pure` | 49 passed | `case122-pure.log` |
| case 123 | `cargo test -p pero-wrapper` | 90 passed, `real::` included | `case123-unit.log` |
| case 124 | `cargo test -p pero-acceptance --test wrapper_logs` | 25 passed | `case124-wrapper_logs.log` |
| case 124 | `--test wrapper_run` (the frozen tests of 120) | 22 passed | `case124-wrapper_run.log` |
| case 124 | `--test skeleton` | 43 passed | `case124-skeleton.log` |
| case 126 | `git diff --exit-code origin/main -- tests/acceptance/src tests/acceptance/tests/wrapper_run tests/acceptance/Cargo.toml crates/pero Cargo.lock` | No difference | |
| case 127 | The two new targets five times each, as built binaries under `perl -e 'alarm shift; exec @ARGV' 600` (script `repeat.sh`) | `wrapper_logs_pure` 5 × 49 passed (1.61 to 1.67 s). `wrapper_logs` 5 × 25 passed (2.22 to 2.26 s) | `r127-*.log`, `r127-summary.log` |
| case 129 | `grep -rn "unsafe_code\|target_os\|spawn_blocking\|spawn_local\|std::thread\|tokio::spawn" crates/pero-wrapper/src` | Hits only under `src/tests/` (`sequence.rs`, `stopping.rs`, `capture.rs`) | |

### How the 1 751 are made up

| Part | Tests |
| --- | --- |
| Main 0e9756e | 1 640 |
| New unit tests of `pero-wrapper` (90 now, 53 on main) | 37 |
| `wrapper_logs_pure` | 49 |
| `wrapper_logs` | 25 |
| All | 1 751 |

This is the number the main session expected. In the same run: `access` 56 and `pero-access` 12 (from main), `wrapper_run` 22, `skeleton` 43.

### Case 127 in detail

Each of the five rounds ran `wrapper_logs_pure` whole, then `wrapper_logs` whole, then case 58 alone, so that its time can be read. Round 1 ran `wrapper_logs` with `--show-output`.

| Round | `wrapper_logs` whole | Case 58 alone |
| --- | --- | --- |
| 1 (`--show-output`) | 25 passed, 2.25 s | passed, 2.25 s |
| 2 | 25 passed, 2.23 s | passed, 2.20 s |
| 3 | 25 passed, 2.22 s | passed, 2.16 s |
| 4 | 25 passed, 2.26 s | passed, 2.22 s |
| 5 | 25 passed, 2.26 s | passed, 2.19 s |

- **Case 58** passed every time, in 2.16 to 2.25 s. Its budget is 23 s. It never left with the code 9, so F17 of design review 2 did not apply.
- **Case 134** did not take its second round. The run with `--show-output` holds no line `case 134 takes its second round`.
- With `check.sh` and case 124, `wrapper_logs` ran 7 times whole and case 58 12 times, with no failure.

### The freezes

- `git diff --exit-code f04cfbee9bd0aed6fc164ef0657481178f0cbc0a HEAD -- tests/acceptance/tests/wrapper_logs_pure tests/acceptance/tests/wrapper_logs`: no difference.
- `git diff --exit-code 0f7ab0f HEAD -- tests/acceptance/tests/wrapper_run tests/acceptance/src/wrapper.rs`: no difference.
- `git diff --name-status origin/main...HEAD -- tests/acceptance/`: exactly the 12 new files, all `A`: `wrapper_logs/{capture,failures,main,stop,support}.rs` and `wrapper_logs_pure/{encoder,encoder_generated,file,main,mask,step,support}.rs`. No other file under `tests/acceptance/` is changed.
- Outside `crates/pero-wrapper/`, the two new targets and `tasks/121-wrapper-logs/`, the branch changes only `docs/open-questions.md` against main.

### Checks of kind C that a command can make

These do not replace reading.

- 119, 120: `git diff --exit-code origin/main...HEAD -- Cargo.toml Cargo.lock crates/pero-wrapper/Cargo.toml tests/acceptance/Cargo.toml tests/acceptance/src crates/pero tests/acceptance/tests/wrapper_run`: no difference.
- 119: no `unsafe` and no `cfg(target_os` under `crates/pero-wrapper/src`.
- 112: `capture.rs`, `mask.rs`, `encoder.rs` and `logfile.rs` name no `send_signal`, no `SignalTarget` and no `Signal`.
- 115: `logfile.rs` names no `sync_all`, `sync_data`, `seek`, `set_len` or `truncate`.

## Integration with the merged code: what the skeleton run leaves

- **No committed test keeps its folder afterwards.** `Sandbox` holds its folder as a `tempfile::TempDir`, which removes itself when the test ends. So I could not look at the data root after `--test skeleton`. As instructed, I wrote no test that starts a daemon.
- **What the code says.** The engine stub in `crates/pero/src/engine.rs:81` builds its step with `StepStart::new(…).env(env)` and never calls `log_file`. This file is unchanged against main. By D1, its steps therefore run on the path of 120: both outputs go to `/dev/null`, and the step folder gets no log file. The specification expects exactly this until 200 (section 10, the note for 112: "the step was started without a log file, as the engine stub does until 200").
- **What the tests show.** Skeleton case 14 still passes, and it checks the step state and the result as before: status `success`, one attempt, `exited 0`, `started_at == ended_at == t0`, no `stop`, the invocation. It also checks the run's workflow copy in the data root and that no active run marker is left. Acceptance case 73 of this task shows, with a real wrapper, that a step without `log_file` leaves only the result file in its attempt folder, even when a mask is given. That is the path the skeleton uses.
- **Not reachable yet.** An end-to-end log through the daemon needs task 200 (section 10, 300-assembly).

## Main cases by hand

Not done by hand. Every case with a process would start a `pero wrapper`, and the safety rules of this task forbid me to write anything that starts one (XL2, XL10, the brief). The committed acceptance targets cover the main cases of `test-cases.md` and the failure cases of the specification (J1, J2, G3, case 70): cases 51 to 74 and 134 with a real wrapper, and 1 to 45 and 130 to 133 without a process. They passed 7 times and 8 times, counting `check.sh`. No probe of my own was written, so the pure types were not probed separately either.

## Processes (XL7, case 125)

I looked with `pgrep -fl "pero wrapper"`, `pgrep -fl "pero daemon"`, `pgrep -fl pero_wrapper-` and `pgrep -fl wrapper_logs-`:

- before the first run;
- after `check.sh`;
- after cases 122 and 123;
- after each target of case 124;
- after every run of case 127 (files `r127-look-*.log`);
- 30 seconds after the last run.

They found nothing every time, so `pgrep -P` had no wrapper to follow. A last look with `ps` also found no `sleep 20` or `sleep 25` left by a test command, so the `sleep 20` of HOLDER (case 68) had already ended by itself. No `kill`, `pkill` or `killall` was run, and no signal was sent.

## Linux: what may differ

This is not a finding. The pull request check will be the first run on Linux.

- **Pipe size (LIM16).** An empty pipe on Linux takes 65 536 bytes by `pipe(7)`; this was not measured. It matters only under a wrapper that does not read, and this one reads at every pass. A runner over `pipe-user-pages-soft` would give smaller pipes, which matters only for a wrapper that does not read.
- **`/bin/sh` is dash.** The test commands are POSIX. Case 64 asserts the standard output lines only, in case a shell reports a job ended by a signal. Cases 63, 65 and 69 compare a whole log, but their shell is replaced by `exec` or is killed. If a Linux run fails, check first for a line that dash writes to standard error in a case that compares a whole log.
- **Order of readiness of the two pipes.** Every case accepts either order between the streams (O5) and asserts the order within a stream only. No case depends on how the system divides output into reads.
- **Descriptors (case 134).** On Linux a pipe is created close-on-exec in one call, so the race that the second round is for is less likely there than on macOS.
- **Load.** Case 58 used about 2.2 s of its 23 s here. On a slow runner it is the case most likely to come near its budget.

## Left behind

Nothing in the source tree. Scratch that git ignores, which `cargo clean` removes with the build output: `/Users/otiun/Projects/20k_experiment/pero/.worktrees/121-wrapper-logs/target/it1-121/`. It holds the logs named above, `norun.log`, the script `repeat.sh` and its logs. No process is left.
