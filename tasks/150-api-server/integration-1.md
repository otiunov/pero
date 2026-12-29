Verdict: approved

# 150-api-server: integration tests, iteration 1

Run on this Mac (Darwin, the pinned toolchain) in the worktree of the task, on the local branch `task/150-api-server`. Nothing ran on Linux except the linter for the Linux target. Nothing failed, and no test was flaky.

## Findings

None. No P0, P1, P2 or P3.

## Update with main

- `origin/main` was `353f3be` (120-wrapper-run), the branch was based on `657cad7`, head `ddd93ec`.
- `git merge origin/main` merged cleanly, without a conflict: merge commit `a8845a5`, default message. Everything below ran on `a8845a5`.

## The freeze of the acceptance tests

Frozen at `b9445eaa8c2fe119a0073bfcee8b9554406dce01`.

| Check | Result |
| --- | --- |
| `git diff --exit-code b9445ea HEAD -- tests/acceptance/tests/api_server tests/acceptance/src/served.rs` | No difference, exit 0 |
| `tests/acceptance/src/lib.rs`: `git diff b9445ea HEAD` against `git diff 657cad7 origin/main` | The same changed lines: `+mod wrapper;` and `+pub use wrapper::{launcher, wait_wrapper};`, both main's (120) |
| `tests/acceptance/Cargo.toml`: the same comparison | The same changed line: `+pero-wrapper = { workspace = true }`, main's |
| `Cargo.lock`: the same comparison | The same changed lines: `+ "pero-wrapper",` and `+ "log",`, both main's. The development of this task added no line to the lock: `git log 657cad7..ddd93ec -- Cargo.lock` names only `b9445ea` (the acceptance tests), and `git diff origin/main HEAD -- Cargo.lock` is the one line `+ "pero-api",` in the dependencies of `pero-acceptance` (spec, section 8) |
| `git diff --name-status origin/main...HEAD -- tests/acceptance/` | Only the files of this task: `M tests/acceptance/Cargo.toml`, `M tests/acceptance/src/lib.rs`, `A tests/acceptance/src/served.rs`, `A tests/acceptance/tests/api_server/` with `commands.rs`, `daemon_limits.rs`, `main.rs`, `protocol.rs`, `socket_file.rs`, `stop.rs`, `support.rs`, `time_limits.rs` |

## What was run

Each run had a time limit; the outputs are in `target/it-150/` of this worktree. The test binaries were run directly under `perl -e 'alarm shift; exec @ARGV' 600`, so that a limit would end the test binary itself. After every batch `pgrep -fl 'pero daemon|api_server-|skeleton-|pero_api-|pero-147|it150'` showed nothing; no run hit its limit.

| Command | Result |
| --- | --- |
| `scripts/check.sh` (`check.log`) | Exit 0, “all checks passed”: dashboard, formatting, linter, build and tests. 1081 tests passed, 0 failed, 0 ignored, summed over every `test result` line |
| `cargo clean -p pero-api -p pero --target x86_64-unknown-linux-gnu`, then `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` (`clippy-linux.log`) | Exit 0, no warning. Really compiled: the clean removed 5048 files (476.5 MiB), and the log shows `Checking pero-api`, `Checking pero-acceptance` and `Checking pero` for the Linux target |
| `cargo build --workspace --locked` (`build.log`) | Exit 0 |
| Frozen target `api_server`, five times (`api_server-1.log` to `-5.log`) | 48 passed, 0 failed, each time |
| Target `skeleton`, three times (`skeleton-1.log` to `-3.log`) | 43 passed, 0 failed, each time |
| Unit tests of `pero-api`, three times (`pero_api-1.log` to `-3.log`) | 44 passed, 0 failed, each time; none hung |
| Unit tests of `pero`, three times (`pero-1.log` to `-3.log`) | 20 passed, 0 failed, each time |
| `cargo build --release -p pero --locked` (`release.log`) | Exit 0 |

## End to end by hand

A small program, `target/it-150/e2e/` (its own workspace and build output, against the acceptance harness by path), started every daemon through `Sandbox` and ended it only through `Daemon::terminate` and `Daemon::wait_exit` of the harness. It sends no signal and removes no file: it leaks its sandboxes with `mem::forget`, so their folders stay. It ran three times, each with `TMPDIR` set to a fresh folder from `mktemp -d /tmp/it150.XXXXXX`, under the mode masks 022, 000 and 077 (`e2e-umask-022.log`, `-000.log`, `-077.log`). All 16 checks passed in each run:

| Check | Statement | Result |
| --- | --- | --- |
| After the start the path is a socket with the mode 0600, under each of the three masks | F2, K1 | `600` each time |
| `POST /v1/workflow_schema` answers 200 | K2, C5 | 200 |
| A second `pero daemon` on the same socket while the first runs exits with 1, last line `pero: cannot listen on the socket <socket>: another process is listening on it` | F1 step 3, section 7 | As specified |
| The first daemon keeps its socket file (a socket, 0600) and still answers 200 | F1 step 3, F4 | As specified |
| SIGTERM sent by the harness: exit 0, last line `… INFO stopping on the signal SIGTERM` | K4 | As specified |
| The socket file is gone after that stop | Z5 | Gone |
| A new daemon on the same path starts and answers after the stop, and exits with 0 on SIGTERM | Z5, F1 | As specified |
| A regular file at the socket path: exit 1, last line `pero: cannot listen on the socket <socket>: the path exists and is not a socket` | F1 step 2, section 7 | As specified |
| The regular file is left, with its content `keep me\n` | F1 step 2, F4 | Left unchanged |
| No data root is created when the bind is refused | K3 | None created |

## Flaky

None.

## Failure in merged code

None.

## Safety

No `kill`, `pkill` or `killall` was run, not with signal 0 either; processes were only looked at with `pgrep`. Daemons ran only through the harness, with sockets and data roots inside `/tmp/it150.*` folders made for this step. No `rm` ran and nothing I wrote deletes a file. The folders of the sandboxes of the harness that the acceptance tests use remove themselves, as before.

## Left behind

None of these is tracked or in the source tree; they can only go by hand, or with `cargo clean` for the first one.

- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/150-api-server/target/it-150/`: the logs of every run, and `e2e/` with its sources, its copy of `Cargo.lock` and its build output in `e2e/target/`. `cargo clean` removes it with the rest of `target/`.
- `/tmp/it150.mbqFjV`, `/tmp/it150.V7G8H7`, `/tmp/it150.nmjEnr` (`/private/tmp/…`): the folders of the three runs by hand, each with the two leaked sandbox folders (roots, clock file, captured output, data root of sandbox 1, and the regular file `pero.sock` of sandbox 2).
- `/tmp/a.diff` and `/tmp/b.diff`: two scratch diffs of the freeze comparison.
- No process.
