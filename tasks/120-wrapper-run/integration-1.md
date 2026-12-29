Verdict: approved

# 120-wrapper-run: integration tests, iteration 1

Tested at a086cb6 on the local branch `task/120-wrapper-run`, in its worktree. `git fetch origin` showed origin/main at 657cad7, which the branch already holds, so nothing was merged. `git status --porcelain` was empty before every run and is empty now, apart from this file. The tree was the committed tree, unchanged (X7): no mutant, no edit, no stand-in, no probe.

**macOS only.** Every run below was on macOS (Darwin 27.3.0). Nothing of this task has run on Linux yet. The first Linux run will be the pull request check `check (ubuntu-latest)` (spec 7.4, U1). See "What the first Linux run could break" below.

Process safety (spec section 6): I ran no `kill`, `pkill` or `killall`, sent no signal myself, wrote no probe and changed no code. Every test run had a time limit and wrote its output to a file under `target/integration-120-1/`, never through a pipe. No run reached its time limit and no test failed on a watchdog.

## What was run

All times are UTC, on 2026-12-28. The outputs are in `target/integration-120-1/`.

| Step | Command | Result | Time |
| --- | --- | --- | --- |
| 1, case 90 | `scripts/check.sh` | Green, "all checks passed". Dashboard install and `bun run check`, formatting, clippy, build, and `cargo test --workspace --locked`: 40 test binaries, 1001 passed, 0 failed | 22:21:09 to 22:21:16 (the build was already up to date) |
| 2, case 92 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Green | 22:21:25 to 22:21:26 (cached) |
| 2 | `cargo build --workspace --locked` | Green | 22:21:26 |
| 3, case 95 | `cargo test -p pero-wrapper --lib --locked -- --skip real::` | 44 passed, 9 filtered out | between 22:21:26 and 22:21:35 |
| 3, case 93 | `cargo test -p pero-acceptance --locked --test wrapper_run`, ten times in a row | 10 of 10 green, 22 passed and 0 failed each time | see below |
| 4, case 91 | `cargo test -p pero-acceptance --locked --test skeleton`, five times | 5 of 5 green, 43 passed each time (0.57 s, 0.54 s, 0.67 s, 0.55 s, 0.54 s) | 22:21:55 to 22:21:58 |
| 5 | `cargo test -p pero-wrapper --lib --locked` (all of them, `real::` included), three times | 3 of 3 green, 53 passed each time, 9 of them in `real::` (0.10 s each) | 22:21:58 to 22:21:59 |
| 6 | My own end-to-end look through `Sandbox` | Nothing added. The 22 frozen cases already exercise the built `pero wrapper` through the launcher and through a daemon. A further probe would need new code, which this role does not write | none |
| 7 | Freeze, see below | Holds | none |
| 8, case 94 | After everything and a 35-second wait: `pgrep -fl "pero wrapper"`, `pgrep -fl "pero daemon"`, `pgrep -fl "pero_wrapper-"` | Nothing found | 22:22:46 |

Case 93, run by run (start, end, the test time cargo reported):

| Run | Start | End | Test time | Result |
| --- | --- | --- | --- | --- |
| 1 | 22:21:35 | 22:21:36 | 1.39 s | 22 passed |
| 2 | 22:21:36 | 22:21:38 | 1.50 s | 22 passed |
| 3 | 22:21:38 | 22:21:40 | 1.37 s | 22 passed |
| 4 | 22:21:40 | 22:21:41 | 1.50 s | 22 passed |
| 5 | 22:21:41 | 22:21:43 | 1.38 s | 22 passed |
| 6 | 22:21:43 | 22:21:44 | 1.42 s | 22 passed |
| 7 | 22:21:44 | 22:21:46 | 1.38 s | 22 passed |
| 8 | 22:21:46 | 22:21:47 | 1.40 s | 22 passed |
| 9 | 22:21:47 | 22:21:49 | 1.42 s | 22 passed |
| 10 | 22:21:49 | 22:21:51 | 1.42 s | 22 passed |

No run hit a watchdog, so case 94 was not needed between runs. It was done once at the end.

The logs of the `wrapper_run`, `skeleton` and unit runs contain nothing besides the test lines and the summaries of the test harness. No wrapper wrote a line to standard error (spec 7.3, "When a launcher test fails").

## Freeze of the acceptance tests

- `git diff --exit-code 0f7ab0f61df6daaadd65f9671e9d9e8a01445ae2 HEAD -- tests/acceptance/` printed nothing and exited with 0.
- `git diff --name-status origin/main...HEAD -- tests/acceptance/` lists only `M tests/acceptance/Cargo.toml`, `M tests/acceptance/src/lib.rs`, `A tests/acceptance/src/wrapper.rs` and seven new files under `tests/acceptance/tests/wrapper_run/` (`daemon_gone.rs`, `groups.rs`, `main.rs`, `stop_request.rs`, `support.rs`, `time.rs`, `timeout.rs`). These are exactly the files that `notes.md` lists under "Files added or changed under `tests/acceptance/`". No other file under `tests/acceptance/` changed.

## Findings

None.

## Failure in merged code

None.

## Flaky

None. Every test passed on every run.

## What the first Linux run could break

None of this is a finding. It is a list of what nobody has tried on Linux (spec 13, U1, U7, and notes.md, development iteration 2, "Unverified"):

- **U1.** The stop sequence assumes two things about Linux. First, a shell that has ended but has not been collected shows as not running (state `Z` in `/proc/<pid>/stat`) by the time SIGCHLD reaches the wrapper. Second, a signal to a group whose ended leader is still held is answered `Sent`. If the first is false, a stop ends only when the grace has passed. Acceptance cases 9, 10, 15, 17 and 18 would then fail on the watchdog in the pull request check. Unit case 55 (`ended_by_itself`) relies on the same `Z` state and would never end.
- **The turn of the runtime (code review 1, finding 1).** A request that comes before the first look is found there only because Tokio turns its signal driver at `yield_now` (epoll on Linux, kqueue here). If one turn is not enough on Linux, that request is found one look later. No frozen acceptance case depends on this.
- **U7.** The test commands were tried under `/bin/sh` and `/bin/dash` of macOS, but never under the `dash` of the Linux runner. The spec says that no case depends on whether the shell replaces itself with its last command. They also use `ps -o pgid=`, `ps -o ppid=` and `sleep 0.1`, which should behave the same under procps and GNU coreutils.
- **Leftovers on the runner.** If a wrapper hangs in CI, nobody can signal it (X2, K-L13). The job would end on its own time limit, not with a clear failure.

## Leftovers

- Processes: none. The three `pgrep` looks, made 35 seconds after the last run, found nothing. None was running before my first run either.
- Temporary folders: none. Neither `$TMPDIR` nor `/tmp` holds a `.tmp*` folder, so none was left by the sandboxes.
- `target/integration-120-1/`: the logs of these runs (check, Linux lint, build, case 95, ten `wrapper_run` runs, five `skeleton` runs, three unit runs). It is under the ignored `target/` and goes away with `cargo clean`.
