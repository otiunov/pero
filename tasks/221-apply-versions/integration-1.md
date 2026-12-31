Verdict: approved

# 221-apply-versions: integration 1

Tested at 6768817 on the local branch `task/221-apply-versions` (main 040a26c is merged in). Nothing failed on either system. No finding.

## Findings

None. No P0 or P1: every test command below passed on macOS and on Linux. The cases 65 and 89 of `apply_versions` passed in every run (34 runs of the target in all) and never named a count. No swap case of `platform_mode`, `platform_open` or `config_open` failed.

## The freeze and the diff

- `git diff --exit-code --stat 5b2d116 HEAD -- tests/acceptance`: no output, exit 0. The frozen tests are unchanged.
- `git diff main...HEAD --stat`: the only files under `tests/acceptance/` are the 12 files in `tests/acceptance/tests/apply_versions/` (`accepted.rs`, `check.rs`, `damaged.rs`, `delete.rs`, `errors.rs`, `front.rs`, `leftovers.rs`, `log_records.rs`, `main.rs`, `store_calls.rs`, `support.rs`, `surface.rs`), which are the files that the table in `notes.md` lists. Nothing else under `tests/acceptance/` changed. The other changed files are `Cargo.lock`, `crates/pero-preflight/` (`Cargo.toml`, `src/apply.rs`, `src/apply/tests.rs`, `src/lib.rs`), `docs/open-questions.md` and the task folder.
- A note, not a finding: the text of `notes.md` (“Acceptance tests”) says “eleven files”, but its own table lists 12, and 12 is the count the main session recorded.

## Rows of `test-cases.md` to run by hand

None. `test-cases.md` has only the kinds A (frozen acceptance tests), U (unit tests) and R (reading). It has no row of kind command or integration. The task adds two library functions that no command or daemon calls yet, so the built binary cannot exercise anything of this task. No `pero` binary was started by hand.

## What was run

### macOS (12 processors, ordinary user, debug build, every command under `timeout`)

| Command | Result |
| --- | --- |
| `ls -d ~/.pero`, at the start | `ls: /Users/otiun/.pero: No such file or directory` (exit 1) |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first | 1 passed (`case_67_the_crate_of_the_binary_calls_the_cleanup_once_behind_its_gate ... ok`) |
| `scripts/check.sh` | exit 0, `==> all checks passed`. 74 lines `test result: ok.`, 3,683 passed, 0 failed, 0 ignored. No line starting with `warning` or `error` |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | exit 0, no warning, no error |
| `cargo test -p pero-acceptance --test apply_versions --locked`, ten runs in a row | 10 of 10 runs with 98 passed, 0 failed |
| The `apply_versions` test program, four copies at once | 4 of 4 with 98 passed, 0 failed. The temporary folder `target/it1-221/tmp` was empty afterwards |
| `cargo test -p pero-preflight --locked` | 29 passed (and 0 doc tests) |
| `cargo test -p pero-acceptance --test preflight_layers --test state_workflows --test skeleton --test api_stub_apply --locked` | `preflight_layers` 105, `state_workflows` 95, `skeleton` 43, `api_stub_apply` 38: all passed |
| `ls -d ~/.pero`, at the end | `ls: /Users/otiun/.pero: No such file or directory` (exit 1) |

`state_workflows` is the state store target for the workflow records and versions that the two functions write through. I also ran `api_stub_apply`, the stub of the same API commands, because it is the other frozen target about apply.

A slip in my repeat script, which I record so the count is clear: the first attempt at the four copies did not start the test program. The script read the program path from a `Executable` line, but cargo printed `Running`, so the path came out empty, and the four `timeout` calls were given the worktree folder. They could not run it and produced no test output. Nothing was run or changed by them. The four copies were then run with a second script, `target/it1-221/mac-par.sh`, given the path from the `Running` line. The table above counts only that run.

### Linux (`ubuntu:26.04` arm64 in Docker, kernel 7.0.12-linuxkit, Rust 1.101.0, user `pero` with id 1001)

Two containers, both `docker run --rm`: `pero-linux-it1-221-a` with all 12 processors and `pero-linux-it1-221-b` with `--cpus 2` (`nproc` answered 2). The worktree was mounted read-only at `/src` and the build went to the fresh folder `/tgt/it1`; the first container compiled 134 crates. The packages were `ca-certificates curl tzdata python3 build-essential`. Inside, `TMPDIR` was `/t` (tmpfs) for the targeted runs and `/e/it1-221/tmp` (ext4, as `findmnt` showed) for the workspace run. The script is `target/it1-221/linux/run.sh`, and the logs are in `target/it1-221/linux-out/`.

| Command | 12 processors | 2 processors |
| --- | --- | --- |
| `cargo test -p pero-acceptance --test ops_wire_prune --locked case_67`, first | 1 passed | 1 passed |
| `cargo test -p pero-preflight --locked` | 29 passed | 29 passed |
| `cargo test -p pero-acceptance --test apply_versions --locked`, ten times | 10 of 10 with 98 passed | 10 of 10 with 98 passed |
| `--test preflight_layers` | 105 passed | 105 passed |
| `--test skeleton` | 43 passed | 43 passed |
| `cargo test --workspace --locked --no-fail-fast`, `TMPDIR` on ext4 | exit 0. 74 lines `test result: ok.`, 0 failed lines, 3,677 passed, 0 failed, 0 ignored | not run (the brief asks for it once) |

The temporary folders `/t` and `/e/it1-221/tmp` were empty after the runs.

The Linux workspace run counts 6 tests fewer than the Mac run (3,677 against 3,683). I compared the counts program by program, and the whole difference is in the unit tests of `pero-platform`: 85 on macOS and 79 on Linux. These are tests behind `cfg(target_os)` in `crates/pero-platform/src/sys/mod.rs`, merged code of another task, and no test failed. Every other program has the same count on both systems. `check.sh` additionally runs the dashboard steps, which the Linux run does not cover.

## Flaky

None.

## Failure in merged code

None.

## What did not run

- `scripts/check.sh` on Linux. Only `cargo test --workspace` and the targeted commands above ran there, so the dashboard steps and the formatting check did not run on Linux. The Linux lint ran on the Mac, for `x86_64-unknown-linux-gnu`.
- The whole workspace on 2 processors (the brief asks for the targeted set there).
- Nothing ran as user id 0, and nothing in a release build.

## Leftovers

Nothing in the source tree. No process and no container is left. Nothing was removed.

- `target/it1-221/` in the task worktree, which git ignores: the scripts `mac-repeat.sh`, `mac-par.sh` and `linux/run.sh`, the logs in `logs/` and `linux-out/`, and the empty folder `tmp/`. `cargo clean` removes it with the rest of `target/`.
- Docker: the folder `/tgt/it1` in the volume `pero-linux-target-221` (the Linux build output), and the folder `/e/it1-221` with the empty folder `tmp` in the volume `pero-linux-ext4`. The volume `pero-linux-cargo` was used and may hold more of the package cache than before.
- `scripts/check.sh` wrote its usual ignored folders, `crates/pero-dashboard/ui/node_modules` and `crates/pero-dashboard/pages/dist`, and the build output under `target/` grew.
