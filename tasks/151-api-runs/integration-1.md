Verdict: approved

# 151-api-runs: integration 1

Step 5, iteration 1, in the worktree `.worktrees/151-api-runs`, on the local branch `task/151-api-runs` at ee5d2b1, which holds main 18f3b9d (merge af3731f). The tree was clean at the head for every run. macOS (Darwin 27.3.0, arm64); the Linux signal is the lint for the Linux target only. Outputs of every command are under `target/it1-151/` of the worktree.

## Findings

None at P0, P1, P2 or P3. Nothing failed, nothing was flaky, and no failure came from merged code.

Two remarks for information, neither a finding of this task:

- Case 57 of `test-cases.md` names “the end-to-end tests of the skeleton … the lightness budget among them”. The merged tree has no test of the lightness budget yet: no test name of the `skeleton` target, and no file under `tests/acceptance/tests/` or `crates/*/src`, speaks of the idle memory, the idle CPU or the start time of the daemon (`grep -rliE "lightness|budget"` finds only the `LogBudget` of the step log). The `skeleton` target passed whole (43 tests); the budget is owed by a later task, not by 151.
- The frozen target `dashboard_ui` that the launch message names is not in this tree (main 18f3b9d has no such target; the dashboard step of the check runs Biome, the type check and the Vite build). So its case 41 did not run here, and could not be flaky here.

## 1. `scripts/check.sh` (case 48)

`perl -e 'alarm shift; exec @ARGV' 3600 scripts/check.sh` on the clean tree at ee5d2b1: exit 0, “all checks passed” (`target/it1-151/check.txt`). Every step ran: dashboard install; dashboard linter, types and build; `cargo fmt --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo build --workspace --locked`; `cargo test --workspace --locked`.

- Totals over the 65 `test result` lines: **2 916 passed, 0 failed, 0 ignored**, the number that the developer and the code reviewer report.
- The targets named in the launch message: `api_stub_runs` 40, `api_stub` 59, `api_stub_apply` 38, `api_server` 48, unit tests of `pero-api` 84, `platform_open` 27, `skeleton` 43. All passed.
- Targets that did not run: none. Every test binary of the workspace ran. Those with no test are the unit test binaries of `pero-dashboard`, `pero-engine`, `pero-ops`, `pero-preflight` and `pero-scheduler` (0 each) and the doc tests of every crate (0 each), as on main.
- `platform_open` (merged code of 135, fix 026 being published) passed in this run; nothing to record against 135 or 026.

## 2. The end-to-end skeleton alone

`cargo test -p pero-acceptance --locked --test skeleton`, under an alarm of 900 s: exit 0, **43 passed**, 0 failed (`target/it1-151/skeleton.txt`).

## 3. The new target under repetition and load; its neighbours

The test binary `target/debug/build/pero-acceptance/fb8902d79bd5894d/out/api_stub_runs-fb8902d79bd5894d` of the check, each run under `perl -e 'alarm shift; exec @ARGV' 300 …`:

- Five times in a row, 3 s between runs: **40 passed** each time, exit 0; the sorted list of test names is the same in all five (one md5 of the list, `a655a5e1…`) (`runs-seq-1.txt` to `runs-seq-5.txt`).
- Three rounds of four copies at once, 5 s between rounds: **40 passed** in each of the 12 copies, exit 0 (`runs-par-R-C.txt`).
- Through Cargo, three times in a row (`cargo test -p pero-acceptance --locked --test api_stub_runs`, case 57): 40 passed each time, the same list of tests each time (`cargo-runs-1.txt` to `-3.txt`).

The neighbours, each test binary alone, three times, 3 s apart, under the same alarm:

| Target | Run 1 | Run 2 | Run 3 |
| --- | --- | --- | --- |
| `api_stub` | 59 passed | 59 passed | 59 passed |
| `api_stub_apply` | 38 passed | 38 passed | 38 passed |
| `api_server` | 48 passed | 48 passed | 48 passed |

`cargo test -p pero-api --locked --lib`: 84 passed (`pero-api-unit.txt`).

Nothing is left behind in the system temp directory (`$TMPDIR`, `/var/folders/mz/…/T/`): 345 entries before the first run, 349 after all of the runs above. The four new entries are `com.apple.fskit.fskit_agent`, `com.docker.install`, `DockerDesktopUpdates` and `scoped_dirzWY4kQ` (which holds a `SingletonCookie` and a `SingletonSocket` of a browser): none is a folder of a test (the harness and the tests make `.tmp…` folders with `tempfile`, and no `.tmp…` entry was added), none holds a socket of these targets, and they come from other programs on the machine. The scratch walk of point 5 left the count at 349. Lists: `tmp-before.txt`, `tmp-after.txt`. Nothing was removed.

`pgrep -fl "target/debug/pero|api_stub|api_server|skeleton-"` after the runs finds nothing (exit 1): no process of these runs is left. No run hit its alarm.

## 4. The cases of kind I and C

| Case | Result |
| --- | --- |
| 57 (I) | Passed. `scripts/check.sh` green (point 1); `api_stub_runs` three times in a row through Cargo with the same list of 40 tests (point 3); `api_stub` 59, `api_stub_apply` 38 and `api_server` 48 pass; `git diff --exit-code 17479f8 HEAD -- tests/acceptance/` prints nothing, and the branch changes no file under `tests/acceptance/` but the 13 of `api_stub_runs/` (case 49), so the frozen files of 154, 156 and 150 are unchanged; the skeleton passes (43). The lightness budget has no test in the tree (see “Findings”) |
| 48 (C) | Passed (point 1) |
| 49 (C) | Passed. `git diff --stat main...HEAD -- tests/acceptance` names only the 13 files under `tests/acceptance/tests/api_stub_runs/` that `notes.md`, “Files, for the freeze” lists (5 007 lines added). The long `git diff --stat main...HEAD -- Cargo.toml Cargo.lock … crates/pero-wrapper` of the case prints nothing. `git diff main...HEAD -- crates/pero-api/src/tests.rs` adds the one line `mod stub_runs;` and removes none (`c49.txt`) |
| 50 (C) | Passed. `lib.rs` line 16 is `pub mod stub;` with `pub mod server;` above it and no `cfg`; `crates/pero-api/Cargo.toml` has no `[features]` section (`grep '^\[features\]'` exit 1). `grep -rn "stub::" crates/pero/src crates/pero-api/src/server crates/pero-api/src/client.rs crates/pero-api/src/cli.rs` finds nothing (exit 1). After `cargo build -p pero`: `nm target/debug/pero \| grep -c pero_api4stub` prints `0`, and `… pero_api6server` prints `816` (`c50-52.txt`) |
| 51 (C) | Passed. The pattern over `crates/pero-api/src/stub/` prints no line, exit 1; the control over `crates/pero-access/src/` prints 5 lines, exit 0 |
| 52 (C) | Passed. `grep -n "validate(" crates/pero-api/src/stub/*.rs` prints nothing, exit 1; its control names `list.rs` and `mod.rs`. `grep -rn "of the space [^ ]* has no run" tests/acceptance/tests/api_stub_runs` prints nothing, exit 1; its controls: the same pattern over `crates/pero-api/src/` prints three lines (`stub/list.rs:46` and the two literals of unit case 43 in `tests/stub_runs.rs`), exit 0, and `grep -rl RUN_LIST_SLACK tests/acceptance/tests/api_stub_runs` names six files, exit 0. `ls crates/pero-api/src/stub/*.rs` names `change.rs`, `check.rs`, `list.rs`, `mod.rs` and `runs.rs`, the five files that the search of the source reads with `include_str!` (`tests/stub.rs`, lines 1210 to 1214) |

The cases 49 to 52 were not run by the developer or the code reviewer as commands before (`notes.md`, “What did not run”); they all pass here.

## 5. A walk through the real socket

A scratch program, `target/it1-151/walk/` (a package of its own with an empty `[workspace]`, outside the workspace, built into `target/it1-151/build/`), that uses only public items: `pero_api::stub::{Seed, RunSeed, StepSeed, AttemptSeed, Stub, RUN_LIST_SLACK}`, `pero_api::server::{Commands, Limits, SocketAccess}`, the contracts, and `Sandbox`, `Served` and `http_request` of the acceptance harness. No file under `tests/` or `crates/` changed. Output: `target/it1-151/walk-run.txt`; exit 0, “WALK PASSED”.

The seed: the user id of the test as `me`; the spaces `team` (folder) and `ops` (API); five runs in `team` (two workflows, statuses running, success, failed, queued, needs attention) and two in `ops`, interleaved in the list order; `3S + 7` = 13 unusable addresses of `ops` between the second and the third run of `team`; `S + 2` = 4 unusable addresses of `team` between its third and fourth run (`S` = `RUN_LIST_SLACK`, 2).

- `me` as a reader of `team` only, served on the socket of a `Sandbox`. Walks of `run_list` that follow `next` to the end, each bounded by the number of addresses of the scope plus one, with `{"limit":1}`, `{"limit":2}`, `{"limit":3}`, `{}`, `{"limit":1,"active":true}` and `{"limit":1,"space":"team"}`: each ends; together its answers hold every run of `team` that the request asks for, each once, in the list order; every `next` follows the `after` of its request; and no run and no `next` is of `ops`. The 13 unusable addresses of `ops` cut no answer; the 4 of `team` do (for example with the limit 1: `[0003]`, next the third unusable address of `team`, then `[0004]` next `0004`), as RL6 and RL10 say. `run_list` with `{"space":"ops"}` → 404 `no space ops is visible to the caller`. `run_show` of a run of `team` → 200, equal to `RunDetail::new` of its documents and of the parse of its copy; of a run of `ops` → 404 with the same message; of an unusable address of `team` → 404 with a message that names its run id. The snapshot equals the seed afterwards.
- The same seed with `me` as an administrator: walks with `{"limit":1}`, `{"limit":2}` and `{}` end and give all seven runs, each once, in the list order; now the `ops` group cuts answers (two answers with no run and a `next` in `ops`), as it should for a caller who sees `ops`. `run_show` of a run of each space → 200. The snapshot equals the seed afterwards.

The build folder of the scratch program was cleared with `cargo clean --manifest-path target/it1-151/walk/Cargo.toml --target-dir target/it1-151/build` (680 MiB).

## 6. Release build

`cargo build --workspace --release --locked`, under an alarm of 3 000 s: exit 0, “Finished `release` profile [optimized]” (`target/it1-151/release.txt`).

- `target/release/pero`: **5 828 080 bytes** (5.6 MiB), a Mach-O 64-bit arm64 executable, not stripped.
- The stub is not in it, as RG7 and D13 of the specification and case 50 expect: `nm target/release/pero | grep -c pero_api4stub` prints `0`, while `… pero_api6server` prints `162`, so the symbols are there to be found and the server of `pero-api` is linked. The texts that only the stub writes are absent too: `strings target/release/pero` finds none of “the stub engine does not serve”, “has no run” and “the copy seeded for the run” (count 0), and finds the message of `pero-access`, “is visible to the caller”, once, as a control. The debug binary agrees (case 50, point 4).

## 7. Linux lint

`cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`, under an alarm of 3 000 s: exit 0, no warning and no error line (`target/it1-151/clippy-linux.txt`). So the size of `SeedError` (RU5, D19) gives no `result_large_err` on the Linux target either, also at the frozen line `tests/acceptance/tests/api_stub/support.rs:313`. Unit case 59, which holds the size below 128 bytes, ran only on macOS here (in the check, passed).

## What did not run

- Nothing on a Linux machine: for Linux only the lint of point 7. The tests of the branch on Linux are the check on GitHub, when the task is published.
- The frozen `dashboard_ui` target is not in this tree, and there is no lightness budget test yet (see “Findings”).
- The cases of kind R (53 to 56) are the code reviewer's and were read in `code-review-1.md`, not again here.

## Leftovers

Scratch under `target/it1-151/` of the worktree, ignored by git: the outputs named above, and `walk/` with its `Cargo.toml`, `Cargo.lock` (a copy of the workspace's, extended by Cargo with the scratch package), `rust-toolchain.toml` and `src/main.rs`. Its build folder was cleared with `cargo clean`. The release build is in the worktree's own `target/release/`, which `cargo clean` in the worktree clears. Nothing was removed in another way, nothing of another session was touched, and no process of this session is left running.
