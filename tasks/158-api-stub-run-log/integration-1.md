Verdict: approved

# 158-api-stub-run-log: integration 1

Run on the local branch `task/158-api-stub-run-log` at `67b5c27`, which holds main `a3b1d79` (`origin/main` is the same commit). The tree was clean before and after. Outputs are under `target/it1-158/` in this worktree.

No finding. Nothing failed, on macOS or on Linux. Nothing was flaky.

## What ran on macOS

The counts are the sum of the numbers in the lines `test result: ok. N passed`, and the number of those lines.

| What | Result | Runs |
| --- | --- | --- |
| `scripts/check.sh` (case 52, and the first part of case 61) | exit 0, `==> all checks passed`; 3 376 passed in 83 lines (52 lines with at least one test; 14 of the 83 are doc-test lines), 0 failed, 0 ignored | 1 |
| in it: `api_stub_log` 42, `api_stub` 59, `api_stub_apply` 38, `api_stub_runs` 40, `dashboard_ui` 49, `api_server` 48, `skeleton` 43, the unit tests of `pero-api` 91 | all passed | 1 |
| `cargo test -p pero-acceptance --test api_stub_log --locked` | 42 passed each time; the sorted list of the 42 test names is the same in all ten | 10 |
| `--test api_stub` | 59 passed | 3 |
| `--test api_stub_apply` | 38 passed | 3 |
| `--test api_stub_runs` | 40 passed | 3 |
| `--test dashboard_ui` | 49 passed | 3 |
| `--test api_server` | 48 passed | 3 |
| `api_stub_log` under load: the built test program, four copies at once, each with its own `TMPDIR` under `target/it1-158/out/load/`, under an alarm of 600 s | 42 passed in each of the 16 copies, all exit 0; the 16 test folders were empty afterwards, so the two socket cases (41, 42) did not collide and left nothing behind. Load average about 23 at the end | 4 rounds |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | exit 0, no warning | 1 |

The other sessions on the machine and the container below ran while some of these runs went on, so several runs were under load.

## Command checks (cases 52 to 56)

- **52.** Passed: `scripts/check.sh`, above.
- **53.** `git diff --stat main...HEAD -- tests/acceptance` names only the 16 files of `tests/acceptance/tests/api_stub_log/` (4 944 insertions). The long list of paths that must stay untouched prints nothing. `git diff main...HEAD -- crates/pero-api/src/tests.rs` adds the one line `+mod stub_log;` and removes none.
- **54.** `grep -rn "stub::"` over `crates/pero/src`, `crates/pero-api/src/server`, `client.rs` and `cli.rs`: no line, status 1. `grep -n "pero-state\|pero_state" crates/pero-api/Cargo.toml`: no line, status 1. The `pero_state` search over `crates/pero-api/src` with the comment filter: no line. Controls: `grep -c "pero-access"` in the manifest prints 1, and the `pero_access` search with the filter prints 3 lines. After the build of the check: `nm target/debug/pero | grep -c 'pero_api4stub'` prints 0, and `pero_api6server` prints 816.
- **55.** The search of the three texts of `pero-access` over `crates/pero-api/src/stub/`: no line, status 1. Control over `crates/pero-access/src/`: 5 lines.
- **56.** `grep -n "validate(" crates/pero-api/src/stub/*.rs`: no line, status 1. The four texts of 5.6 over the target: no line, status 1; over `crates/pero-api/src/`: 10 lines. `RUN_LOG_SLACK` is named in 7 files of the target, and the search for a comparison with a number prints nothing. Each of the six files of `stub/` (`change.rs`, `check.rs`, `list.rs`, `log.rs`, `mod.rs`, `runs.rs`) stands once in an `include_str!` of `crates/pero-api/src/tests/stub.rs`.

## Case 61 (I)

Passed. `scripts/check.sh` passes. `api_stub_log` passed ten times in a row with the same list of tests. `api_stub`, `api_stub_apply`, `api_stub_runs`, `api_server` and `dashboard_ui` passed three times each, and their frozen files are unchanged (case 53). The skeleton target (`tests/skeleton`, 43 tests: the binary, the daemon, a run through the wrapper, the protocol, the harness) passed inside the check, on macOS and on Linux.

The tree has no lightness budget test yet. A search of `crates/` and `tests/` for one finds none, so there was none to run. That is not something this task changes.

## The freeze

- `git diff --exit-code 7fefc5a HEAD -- tests/acceptance/tests/api_stub_log/`: exit 0, no output.
- `git diff --name-status origin/main...HEAD -- tests/acceptance`: 16 files, all `A`, all in `tests/acceptance/tests/api_stub_log/`, exactly the files that `notes.md` lists. No other file under `tests/acceptance/` changes.

## What ran on Linux

The container was `docker run --rm --name pero-linux-158i-it1`, image `ubuntu:26.04` (aarch64, kernel 7.0.12-linuxkit, 12 processors), with `timeout 10800` inside. Mounts: the worktree read-only at `/src`, `target/it1-158/linux/` at `/out`, `pero-linux-cargo` at `/cargo` (rustc and cargo 1.101.0), the build volume `pero-linux-target-158` at `/tgt` with the folder `/tgt/it1-158` as the build folder, and a tmpfs at `/t`. `build-essential`, `curl`, `tzdata`, `python3`, `procps` and `ca-certificates` were installed with apt. Every test ran as the ordinary user `pero` (uid 1001) through `runuser`, with `TMPDIR` under `/t/it1-158`. Script: `target/it1-158/linux/run.sh`; log: `target/it1-158/linux/run.log`. The container ended by itself with runner exit 0, and `--rm` removed it.

| What | Result | Runs |
| --- | --- | --- |
| `cargo test -p pero-api --locked` | 91 passed (2 lines, the second the empty doc-test line) | 1 |
| `cargo test -p pero-acceptance --test api_stub_log --locked` | 42 passed each time, 42 names each time | 3 |
| `--test api_stub` | 59 passed | 1 |
| `--test api_stub_apply` | 38 passed | 1 |
| `--test api_stub_runs` | 40 passed | 1 |
| `--test dashboard_ui` | 49 passed | 1 |
| `--test api_server` | 48 passed | 1 |
| `cargo test --workspace --locked --no-fail-fast` | exit 0; 3 376 passed in 83 lines, 0 failed | 1 |

The test folders under `/t/it1-158` were empty at the end.

Observation, not a finding: after the whole workspace run, `pgrep -a -u pero` listed ten exited `sh` and `sleep` processes as `<defunct>`. The container had no init process (`--init` was not given), so nothing reaps an orphan whose parent has already gone, and tests in the workspace deliberately leave processes behind for a while (a step that outlives its daemon or wrapper). They had all exited. None of them belongs to the code of this task, which starts no process.

## By hand through the binary

Not run, because nothing of this task can be reached through the binary. The stub has no symbol in `target/debug/pero` (case 54: `pero_api4stub` 0, no symbol with `run_log`). `pero --help` names only `daemon` and `run`, and the daemon of the skeleton answers `run_log` with `unavailable` through its own `not_served!` in `crates/pero/src/backend.rs`, which the unit tests of the `pero` crate cover. What the spec names as failure cases (a refused seed log, `not_found` of the four kinds, `invalid` positions, `bad_request`, the access checks) is exercised in process and on a Unix socket by the frozen target and the unit tests above.

## Flaky

None.

## Failure in merged code

None.

## What did not run

- No hand test through the `pero` binary (above).
- The ten-run and load repetitions ran on macOS only. Linux had three runs of `api_stub_log` and one of everything else.

## Leftovers

Nothing was deleted with `rm`, and `cargo clean` was not run. The other folders under `target/` were not touched.

- `target/it1-158/` in this worktree, which git ignores, about 1 MB: `out/` (the outputs of the check, of the repeated runs, of the load rounds with their empty test folders under `out/load/`, and of clippy) and `linux/` (`run.sh`, `run.log` and the outputs of the container).
- The folder `/tgt/it1-158` in the Docker volume `pero-linux-target-158`: the Linux build of this run. It can only go with the volume (`docker volume rm`), which this session does not run.
