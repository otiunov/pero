Verdict: approved

# Integration tests 1 of 167-cli-run-changes

Tested: the local task branch at `ec90231` (code review 1, approved) on `1450e90` (development 1), `56d587e` (the frozen acceptance tests) and `fe95e90` (merge of main `b160ce5`). Main has not moved since. Nothing failed, on macOS or on Linux, so there are no findings and no failure output to quote.

## Findings

None. No P0 to P3 finding.

## Before the runs

- `git status --short`: clean.
- `git diff main...HEAD --stat`: under `tests/acceptance/` it changes only the nine files of `tests/acceptance/tests/cli_run_changes/` and one line of `tests/acceptance/tests/cli/arguments.rs`. Those are exactly the files that `notes.md` lists under “Files under `tests/acceptance/`”. Outside the task folder and the documents, the product change is in `crates/pero-api` only (`src/cli/mod.rs`, `src/cli/run_changes.rs`, `src/tests.rs`, `src/tests/cli_commands.rs`, `src/tests/cli_run_changes.rs`).
- `pgrep -fl "pero wrapper"` and `pgrep -fl "pero daemon"`: nothing. `ls -d ~/.pero`: no such folder.
- `df -h /System/Volumes/Data`: 79 GiB free before the whole build on the Mac, and 74 GiB free before the container. No container was running.

## macOS

arm64, rustc 1.101.0, in the task worktree, always `--locked`. Logs are under `target/it1-167/`.

| # | Command | Result | Log |
| --- | --- | --- | --- |
| 1 | `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone and first | 1 passed, 0 failed, 46 filtered out | `01-case67.log` |
| 2 | `scripts/check.sh`, whole | exit 0, last line `==> all checks passed` | `02-check.log` |
| 3 to 7 | `cargo test -p pero-acceptance --test cli_run_changes --locked`, five times | 43 passed, 0 failed, each time | `03-new-1.log` to `07-new-5.log` |
| 8 | `cargo test -p pero-acceptance --test cli --test cli_wire --test skeleton --locked` | `cli` 54, `cli_wire` 27, `skeleton` 42 passed, 0 failed | `08-frozen.log` |

What `scripts/check.sh` ran (run 2):

- Dashboard: `bun install --frozen-lockfile` with no changes, and `bun run check` (Biome, `tsc --noEmit`, `vite build`), which passed. Biome printed one deprecation notice (`info`) about `biome.json`; it is not an error and is not from this task.
- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: clean.
- `cargo build --workspace --locked`: ok.
- `cargo test --workspace --locked --no-fail-fast`: 108 test programs ok (94 unit and integration programs, 79 of them acceptance targets, plus 14 doc-test programs). **5394 passed, 0 failed**, 0 ignored. The targets this task touches: `cli_run_changes` 43, `cli` 54, `cli_wire` 27, `skeleton` 42, unit tests of `pero-api` 143 (136 from before and the 7 new ones), unit tests of `pero` 40.

## Linux

One container, `pero-linux-it1-167`. Image `ubuntu:26.04`, kernel 7.0.12-linuxkit aarch64, 12 processors, rustc 1.101.0, Bun 1.5.0.

It was started with `docker run --rm --init` under an outer `timeout 5400`:

- the volume `pero-linux-cargo` at `/cargo` (`CARGO_HOME`, `RUSTUP_HOME=/cargo/rustup`, `PATH` with `/cargo/bin`);
- the volume `pero-linux-target-137` at `/tgt`, with the build in `/tgt/u167i`;
- `--tmpfs /t:exec,mode=1777` for the home folder, the temporary folder and a writable copy of the source;
- the worktree read-only at `/src`;
- `target/it1-167/linux/` at `/out`, for the two scripts and `run.log`.

None of `--privileged`, host network, `--cap-add`, `--security-opt`, `mount` or `unshare` was used, and no new volume was made.

As root, the container only ran `apt-get install` of `build-essential curl tzdata python3 unzip procps ca-certificates`, installed Bun 1.5.0 (the version in `crates/pero-dashboard/ui/.bun-version`) to `/opt/bun`, made the user with uid 1001 and the folder `/tgt/u167i`, and started the rest as that user. As uid 1001, `/src` was copied with `tar` to `/t/src`, leaving out `target`, `.git`, `node_modules` and `pages/dist`, because the dashboard check writes into the tree. Everything below ran there with `CARGO_NET_OFFLINE=true`.

| # | Command | Result |
| --- | --- | --- |
| 1 | `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone and first | 1 passed, 0 failed, 46 filtered out |
| 2 | `bash scripts/check.sh`, whole | exit 0, last line `==> all checks passed` |
| 3 | `cargo clean` of `/tgt/u167i` | exit 0, 27376 files, 16.4 GiB removed; the folder is gone |

What `scripts/check.sh` ran on Linux:

- Dashboard: `bun install --frozen-lockfile` installed 26 packages; `bun run check` passed, with the same Biome deprecation notice as on macOS.
- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: clean.
- `cargo build --workspace --locked`: ok.
- `cargo test --workspace --locked --no-fail-fast`: 108 test programs ok. **5391 passed, 0 failed**, 0 ignored. The counts match macOS program by program except the unit tests of `pero-platform`: 154 here, 157 on macOS. That crate compiles some tests for one system only, and this task does not touch it. The targets this task touches: `cli_run_changes` 43, `cli` 54, `cli_wire` 27, `skeleton` 42, `pero-api` 143, `pero` 40.

The container ended with exit code 0 (`runner exit 0`, `failed=0`) and is gone (`docker ps -a` lists nothing). `ls -d ~/.pero` for the container user, before and after: no such folder. `pgrep -fl pero` inside the container at the end found only the `runuser -u pero` process of the script itself (the user is named `pero`), and no `pero` binary.

This is the first whole `scripts/check.sh` of this branch on Linux, including the dashboard step with Bun.

## Flaky

None. Every test passed on its first run, and the new target passed six times on macOS (once in the check and five times alone) and once on Linux.

## Failure in merged code

None.

## By hand

Step 3 of the role, trying the main cases of `test-cases.md` through the built binary, was **not done**. The rules of this session forbid starting the `pero` binary by hand. The binary cases 61 to 65, which start `pero run` through the harness against the stub, passed on both systems.

## What was not run

- The seeded faults. The acceptance test author and the code reviewer ran them, on macOS only.
- `pero rerun`, `pero resume` and `pero cancel` as processes: task 172 wires them into the binary.
- Anything against a real `pero daemon` process.
- A release build.

## What nobody has verified

- The seeded faults on Linux.
- That a value given with `--param` reaches a step through a real daemon (tasks 300 and 304).
- An argument of `--param` that is not UTF-8.
- A start request larger than `MAX_REQUEST_BYTES` (A9 of the specification).
- The check on GitHub Actions (`check (ubuntu-latest)`), which runs when the branch is published.

## Left on disk

These are under the git-ignored folder `target/` of the task worktree, and only `rm` could remove them:

- `target/it1-167/`, with the eight logs of the Mac (`01-case67.log` to `08-frozen.log`);
- `target/it1-167/linux/`, with `root.sh`, `user.sh` and `run.log`.

The build output of this session on the Mac is in the worktree's own `target`, which was not cleaned. Nothing of this session is left in the volume `pero-linux-target-137`. The Bun install and the source copy were in the container and on its tmpfs, and went away with the container.

## Refused commands and slips

- No command was refused.
- Slips: I read the result lines of `01-case67.log` with `tail` instead of the Read tool. For the two long logs (`02-check.log` and `linux/run.log`, about 480 KB each, too large for one Read) and for the result lines of logs 03 to 08, I collected the `test result:` and `Running` lines with `grep`, without a pipe. I read the start and the end of both long logs, and the dashboard and formatting parts of the Linux log, with the Read tool.
