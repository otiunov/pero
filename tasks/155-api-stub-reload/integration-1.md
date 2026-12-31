Verdict: approved

# Integration 1 of 155-api-stub-reload

The tests ran in the task worktree on the local branch `task/155-api-stub-reload` at `13d5c01`, which already holds main `040a26c` (`main` and `origin/main` are the same commit). They ran on this Mac (macOS, aarch64) and in Linux containers (`ubuntu:26.04`, aarch64, kernel 7.0.12-linuxkit, Rust 1.101.0, as the ordinary user `pero`, uid 1001).

## Findings

None. No test failed, on macOS or on Linux, in any run. Nothing was flaky, and no failure came from merged code.

## Frozen tests and scope

| Check | Result |
| --- | --- |
| `git diff --exit-code 7930be0 HEAD -- tests/acceptance/` | exit 0, prints nothing |
| `git diff --name-status origin/main...HEAD -- tests/acceptance/` | exactly the 13 files of `tests/acceptance/tests/api_stub_reload/` that `notes.md` lists, all `A` |
| `git diff main...HEAD --stat` | 27 files: 8 under `crates/pero-api/src/`, `docs/open-questions.md`, 5 under `tasks/155-api-stub-reload/` and the 13 test files. Nothing else under `tests/acceptance/` |
| `git diff --stat origin/main...HEAD -- Cargo.lock Cargo.toml 'crates/*/Cargo.toml'` | empty: no new dependency (spec, section 9) |

## Commands and results

All logs are under `target/it1-155/` in the worktree. Every command ran with a time limit.

| # | Command | Result |
| --- | --- | --- |
| 1 | `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone, before any other test | 1 passed |
| 2 | `scripts/check.sh` | exit 0, "all checks passed". 74 `test result: ok.` lines, 3 671 passed, 0 failed, 0 ignored. Same numbers as the code reviewer. Two `did not run` lines, both from other tasks on macOS (`config_sources` case 26 part a, and one `pero-config` unit test: a name that is not UTF-8) |
| 2a | In the check: `pero-api` unit tests | 102 passed |
| 2b | In the check: `api_stub_reload`, `api_stub`, `api_stub_apply`, `api_stub_runs`, `api_stub_log`, `api_server`, `dashboard_ui`, `skeleton` | 83, 59, 38, 40, 42, 48, 49, 43 passed |
| 3 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | exit 0, no warning, no error |
| 3a | `cargo build --workspace --locked` | exit 0 |
| 4 | `cargo test -p pero-acceptance --locked --test api_stub_reload`, 20 runs in a row | 20 × 83 passed. The sorted list of tests is the same in every run (digest `b334e030f0d5`). No `did not run` line |
| 4a | The test program of `api_stub_reload`, four copies at the same time | 4 × 83 passed, with the same list |
| 5 | `cargo test -p pero-acceptance --locked --test api_stub --test api_stub_apply --test api_stub_runs --test api_stub_log --test api_server --test dashboard_ui --test skeleton` | 59, 38, 40, 42, 48, 49, 43 passed. No `FAILED`, `panicked` or `did not run`. The frozen files of these targets are unchanged (see the table above) |

## Linux

The containers were `docker run --rm` of `ubuntu:26.04`, with these mounts:

- the worktree read-only at `/src`; the sources were copied to `/home/pero/src` without `target/`, `.git` and `node_modules`;
- `target/it1-155/linux/` at `/out`;
- the volumes `pero-linux-cargo` and `pero-linux-target-155` (`CARGO_TARGET_DIR=/tgt/it1`);
- a tmpfs at `/t`, used as `TMPDIR`.

The tests ran as user `pero` through `runuser`. The script is `target/it1-155/linux/run.sh`.

| Run | case 67 | `pero-api` unit | `api_stub_reload` | `api_stub` | `api_stub_apply` | `api_stub_runs` | `api_stub_log` | whole workspace |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 12 processors (`pero-linux-it1-155-cpu12`) | 1 passed | 102 passed | 83 passed | 59 passed | 38 passed | 40 passed | 42 passed | exit 0: 74 `test result: ok.` lines, 3 665 passed, 0 failed |
| `--cpus 2` (`pero-linux-it1-155-cpu2`) | 1 passed | 102 passed | 83 passed | 59 passed | 38 passed | 40 passed | 42 passed | not run (not asked) |

- On Linux the list of tests of `api_stub_reload` is the same as on macOS (digest `b334e030f0d5`), with both processor counts. The lists of `pero-api` and of `api_stub` are also the same with both counts.
- The whole workspace passes 6 tests fewer on Linux than on macOS (3 665 against 3 671). A count for each program shows that all 6 are in the unit tests of `pero_platform` (79 on Linux, 85 on macOS). These are the macOS-only tests of the platform module, which is merged code. Nothing of this task is involved.
- One `did not run` line on Linux comes from another task: a `pero-config` unit test of the stamp ("setting the access date of a file moves its change date on this system").
- `~/.pero` of user `pero` did not exist in either container, before or after the tests.
- At the end, `docker ps --filter name=pero-linux-it1-155` lists nothing.

## The command cases of `test-cases.md`

- **95 (C).** `scripts/check.sh` passes in the task worktree: row 2 above.
- **96 (C).**
  - `git diff --stat main...HEAD -- tests/acceptance` names only files under `tests/acceptance/tests/api_stub_reload/`.
  - The long `git diff --stat main...HEAD -- Cargo.toml Cargo.lock … docs/concept.md docs/later.md` of the case, run with every path that the case lists, prints nothing.
- **97 (C).**
  - `crates/pero-api/src/lib.rs:17` is `pub mod stub;`, and the line above it is `pub mod server;`, with no `cfg`.
  - `crates/pero-api/Cargo.toml` has no `[features]` section. Its sections are `[package]`, `[lints]`, `[dependencies]` and `[dev-dependencies]`.
  - `grep -rn "stub::" crates/pero/src crates/pero-api/src/server crates/pero-api/src/client.rs crates/pero-api/src/cli.rs` finds nothing.
  - `nm target/debug/pero`, run on the binary that the check built, finds 0 symbols with `pero_api4stub` and 3 373 with `pero_api`. The binary was never started.
- **98 (C).** `grep -rn "is visible to the caller\|needs the level\|no user has the user id" crates/pero-api/src/stub/` finds nothing.
- **99 (C).** `ls crates/pero-api/src/stub/` lists `change.rs`, `check.rs`, `folder.rs`, `list.rs`, `log.rs`, `mod.rs`, `reload.rs` and `runs.rs`. These are exactly the eight files that the source-search test lists (`crates/pero-api/src/tests/stub.rs:1375-1382`).
- **104 (I).**
  - The check passes.
  - `api_stub_reload` passes 20 times in a row with the same list of tests, and its output has no `did not run` line.
  - `api_stub`, `api_stub_apply`, `api_stub_runs`, `api_stub_log`, `api_server` and `dashboard_ui` pass, and their frozen files are unchanged.
  - The skeleton passes (43 tests).
  - The workspace has no lightness budget test yet (no test file names it), so there was none to run.
  - No `pero` binary was started by hand.

## The `pero prune` safety rule

- No command line named `prune` as an argument of a `pero` binary. The binary was not started by hand.
- `ls -d ~/.pero` on the Mac, at the start: `ls: /Users/otiun/.pero: No such file or directory`.
- `ls -d ~/.pero` on the Mac, at the end: `ls: /Users/otiun/.pero: No such file or directory`.

## What did not run

- No lightness budget test: none exists in the workspace yet.
- The whole workspace on Linux ran only with 12 processors, as the task asked. With `--cpus 2`, only the unit tests of `pero-api` and the five stub targets ran.
- `scripts/check.sh` itself did not run on Linux, because the container has no `bun`. The tests used the dashboard files that the Mac check had built, copied in with the sources.

## Leftovers

Everything below is under `target/it1-155/` in the worktree, which git ignores. It is text only and can be deleted by hand.

- `logs/`:
  - `prune-case-67.log`, `check-1.log`, `reload-1.log` to `reload-20.log`, `loop20.txt` and `par-1.log` to `par-4.log`;
  - `neighbours.log`, `clippy-linux.log`, `build.log` and `nm-pero.txt`;
  - `per-mac.txt`, `per-linux12.txt` and `docker-cpu2.txt`.
- `linux/`: `run.sh`, `cpu12.log`, `cpu2.log`, and one log for each step of each container run (`cpu12-*.log`, `cpu2-*.log`).
- `loop20.sh`, `par4.sh`, `lists.sh` and `per.sh`.

The Docker volume `pero-linux-target-155` was created for this run and holds the Linux build. It was not removed.
