Verdict: approved

# 303-daemon-run-queries: integration 1

Tested: the local branch `task/303-daemon-run-queries` at f8d4194, in its worktree, with a clean tree. `git fetch origin` showed main at e30dee5, which the head already contains (merge be85ac2), so nothing was merged. Nothing is pushed.

No finding. Nothing failed, nothing hung and nothing was flaky, on macOS or on Linux.

## The freeze and the diff

- `git diff --exit-code c5c72f1 HEAD -- tests/acceptance/tests/daemon_run_queries`: empty.
- `git diff --stat origin/main...HEAD`: under `tests/acceptance/` only the 10 files of `tests/acceptance/tests/daemon_run_queries/` that `notes.md` lists. The product files are `Cargo.lock` (1 line), `crates/pero-api/Cargo.toml` (1 line), `crates/pero-api/src/lib.rs`, `crates/pero-api/src/queries.rs` (new), `crates/pero-api/src/tests.rs` (1 line) and `crates/pero-api/src/tests/queries.rs` (new). The other files are `docs/open-questions.md` and the task folder.

## macOS (aarch64, rustc 1.101.0), in the worktree

Each command ran alone, with a time limit. The output is under `target/it1-303/`.

| # | Command | Result |
| --- | --- | --- |
| 1 | `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone and first | 1 passed |
| 2 | `cargo test -p pero-api --lib --locked` | 161 passed, 0 failed |
| 3 | `cargo test -p pero-acceptance --test daemon_run_queries --locked`, 4 times, under `timeout 600` | 66 of 66 each time (1.62 s to 1.70 s) |
| 4 | the same with `-- --test-threads=1`, under `timeout 600` | 66 of 66 (2.54 s) |
| 5 | each neighbour target alone (the list below) | 18 targets, 893 passed, 0 failed |
| 6 | `scripts/check.sh`, whole | exit 0, last line `==> all checks passed`. All seven steps ran: dashboard install, `bun run check`, formatting, the linter with `-D warnings`, the build and the tests. 113 `test result: ok` lines, 5748 passed, 0 failed, 0 ignored. No line says `FAILED` or `panicked`, and none starts with `error` or holds `warning:` |

The neighbour targets are every target of the acceptance crate that uses `pero_api`, and the three whose crates the module calls (`state_history`, `state_logs`, `access`). Each ran as its own command under `timeout 600`:

| Target | Passed | Target | Passed |
| --- | --- | --- | --- |
| `api_server` | 48 | `cli_wire` (starts the binary) | 27 |
| `api_stub` | 59 | `mcp` | 93 |
| `api_stub_apply` | 38 | `mcp_wire` (starts the binary) | 20 |
| `api_stub_log` | 42 | `dashboard_ui` | 49 |
| `api_stub_reload` | 83 | `contracts_attempt_log_stop` | 39 |
| `api_stub_run_changes` | 40 | `contracts_run_source_root` | 33 |
| `api_stub_runs` | 40 | `state_history` | 62 |
| `cli` | 54 | `state_logs` | 67 |
| `cli_run_changes` | 43 | `access` | 56 |

After these targets and after the check, `pgrep -fl "pero wrapper"` found nothing.

## Linux (one container)

`docker run --rm --init --name pero-linux-it1-303`, image `ubuntu:26.04`, kernel 7.0.12-linuxkit, aarch64, 12 processors. It ran under an outer limit of 12000 s and `timeout 11000` inside. Volumes: `pero-linux-cargo` at `/cargo` (rustc and cargo 1.101.0), and `pero-linux-target-137` at `/tgt` with the build folder `/tgt/u303i`. `--tmpfs /t:exec,mode=1777`, and the worktree was mounted read-only at `/src`.

As root the container only installed `build-essential curl tzdata python3 unzip procps ca-certificates` and Bun 1.5.0 (the version in `crates/pero-dashboard/ui/.bun-version`), made the user `pero` (uid 1001) and its build folder. Everything else ran as that user through `runuser`, with `CARGO_NET_OFFLINE=true` and `--locked`. The source was copied with tar to `/t/u303i/src`, leaving out `target`, `.git`, `node_modules` and `.DS_Store`. The SHA-256 of the five product files were printed there. The scripts are `target/it1-303/linux/root.sh` and `target/it1-303/linux/user.sh`, and the log is `target/it1-303/linux/run.log`. The container ended by itself with `runner exit 0`, and `--rm` removed it.

| # | Command | Result |
| --- | --- | --- |
| 1 | premise `ops_wire_prune case_67` | 1 passed, exit 0 |
| 2 | `scripts/check.sh`, whole, under `timeout 7200` | exit 0, `==> all checks passed`. All seven steps ran. 113 `test result: ok` lines, 5745 passed, 0 failed, 0 ignored. No line says `FAILED` or `panicked` |
| 3 | `daemon_run_queries`, 4 times, under `timeout 600` | 66 of 66 each time (0.37 s) |
| 4 | `daemon_run_queries -- --test-threads=1`, under `timeout 600` | 66 of 66 (0.62 s) |

Inside the check, `pero-api --lib` passed 161 on Linux too. The 3 tests between macOS (5748) and Linux (5745) are one unit test program of the workspace with 157 tests on macOS and 154 on Linux. Every other program, 99 in each log, passed the same count on both systems. This is a per-system difference in merged code. It has nothing to do with this task.

At the end of the container, `ps -u pero` showed only the script and `ps` itself. `cargo clean` removed `/tgt/u303i`, and the home of the user had no `.pero`.

## Cases by hand

None. Specification, section 1: the crate `pero` is not touched, and `pero daemon` answers the three commands `unavailable` until task 300 wires the value. So no case of `test-cases.md` can be run through the built binary. As the brief says, the binary was not started by hand.

## Observations (not findings)

- On both systems `bun run check` prints a Biome deprecation notice for `crates/pero-dashboard/ui/biome.json` (the `recommended` field). The branch does not change that file, and the check passes.
- The counts of the two long logs were taken with a small counting script (`target/it1-303/count.py`, `target/it1-303/compare.py`). It wrote a summary, which was read with the Read tool. The head and the end of each log were read with the Read tool too.

## What is still unverified

- Linux on x86-64: the container is aarch64. The `check (ubuntu-latest)` job of the pull request is the first x86-64 run.
- A command through the socket of a real daemon: task 300 wires the value, and task 301 runs it with a real wrapper.

## Checks of the session

- `~/.pero` did not exist at the start or at the end.
- Free disk: 97 GB at the start, 89 GB before the container.
- At the end `pgrep -fl "pero "` finds nothing, no container of this session is left, and `git status --porcelain` was empty before this file.
- No command was refused by the permission check.
- Slip: the result line of the `pero-api --lib` log was looked up once with `grep`, where the brief asks for the Read tool.

## Leftovers

Ignored by git and removable only with `rm`, all under `target/it1-303/`: the logs (`premise.log`, `lib.log`, `drq-1.log` to `drq-4.log`, `drq-5-one-thread.log`, eighteen `n-<target>.log`, `check.log`), `check-summary.txt`, `compare.txt`, `count.py`, `compare.py`, and `linux/` with `root.sh`, `user.sh`, `run.log`, `summary.txt` and `summary-2.txt`. The build folder `u303i` in the Docker volume is gone.
