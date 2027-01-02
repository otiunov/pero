Verdict: approved

# Integration 1 of 153-mcp

Integration tester, step 5, iteration 1. I worked in the task worktree on the local branch `task/153-mcp` at `72ea459`, with code review 1 approved. The tree was clean. main (`d379afc`) is an ancestor of the branch.

No findings. Nothing failed, and nothing was flaky. Every run passed on macOS and on Linux, the whole workspace on Linux included. This is the first time anybody has run the whole check on Linux for this task.

The bridge is not wired into the `pero` binary (that is task 175-mcp-wire), so there was nothing to try by hand through the binary. I started no `pero` process by hand, ran no `pero prune` and seeded no fault.

## The freeze

- `git diff --exit-code df10de0 HEAD -- tests/acceptance/tests/mcp` is silent (exit 0).
- `git diff main...HEAD --stat -- tests/acceptance` lists the twelve files of `tests/acceptance/tests/mcp/` and nothing else. These are the twelve files of the table "Files" in `notes.md`.

## macOS (arm64, rustc 1.101.0)

At the start: `ls -d ~/.pero` said there is no such folder, and 133 GiB were free. At the end: still no `.pero`, and 127 GiB free before the container started. Every run had its own time limit and wrote its log to `target/it1-153/logs/`.

| Command | Result | Time |
| --- | --- | --- |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone and first | 1 passed | |
| `scripts/check.sh`, whole, in the background under a limit of 2400 s | exit 0, "all checks passed"; 102 lines `test result: ok`, 5024 tests passed; no `test result: FAILED`, no `... FAILED`, no `panicked at`. `pero-api` unit tests 136 passed, target `mcp` 93 passed, target `skeleton` 42 passed | |
| `cargo test -p pero-acceptance --test mcp --locked`, ten times in a row | 93 passed each time | wall 2, 0, 1, 0, 0, 1, 0, 0, 1, 0 s; test program 0.21 to 0.22 s |
| the same with `-- --test-threads=1` | 93 passed | wall 2 s; test program 1.52 s |

No run came near the 60-second watchdog.

## Linux (container)

- Container: `pero-linux-it1-153`, image `ubuntu:26.04`, kernel `7.0.12-linuxkit` aarch64, 12 processors, rustc 1.101.0, Bun 1.5.0 (the version in `crates/pero-dashboard/ui/.bun-version`).
- Started with `docker run --rm --init --memory 10g` under `timeout 9000`.
- Mounts: the volumes `pero-linux-cargo` at `/cargo`, `pero-linux-ext4` at `/e` and `pero-linux-target-137` at `/tgt`, `--tmpfs /t:exec,mode=1777`, and the worktree read-only at `/src`.
- Root ran `apt-get install` of `build-essential curl tzdata python3 unzip procps ca-certificates` and created the user `tester` (1001). Everything else ran as that user.
- `scripts/check.sh` writes the dashboard build into the tree, so the source was copied with `tar` to `/t/src`. The copy left out the Mac `target`, `.git`, `node_modules` and the built pages.
- Bun was installed into the home of `tester`. That install and the `bun install` steps were the only network connections. Cargo ran with `CARGO_NET_OFFLINE=true` and `--locked`.
- The build folder was `/tgt/u153i/t`, which was empty at the start. `TMPDIR` was `/t/tmp`.
- `df` before the run: 877 GiB free in the volume.
- The scripts are `target/it1-153/linux/outer.sh` and `inner.sh`. The log is `target/it1-153/linux/run-1.log`.

| Command | Result | Time |
| --- | --- | --- |
| `bun install --frozen-lockfile` and `bun run check` in the dashboard, before the Rust build that embeds the pages | exit 0, exit 0 | |
| `ops_wire_prune case_67`, alone and first | 1 passed | 11 s |
| `scripts/check.sh`, whole (dashboard, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, build, `cargo test --workspace --locked --no-fail-fast`), under a limit of 5400 s | exit 0, "all checks passed"; 102 lines `test result: ok`, 5021 tests passed; no `test result: FAILED`, no `... FAILED`, no `panicked at`. `pero-api` unit tests 136 passed, target `mcp` 93 passed, target `skeleton` 42 passed | 353 s |
| `cargo test -p pero-acceptance --test mcp --locked`, five times in a row | 93 passed each time | wall 4, 0, 1, 0, 0 s; test program 0.25 to 0.26 s |

The Linux check has 3 tests fewer than the Mac check. The only program whose count differs is the unit tests of `pero-platform`: 157 on the Mac, 154 on Linux. That crate has tests for one operating system only, as earlier integrations recorded, and it is not part of this task.

At the end:

- The home of `tester` had no `.pero` at the start or at the end.
- `pgrep -l pero` found nothing.
- The temporary folder held only `node-compile-cache` from the dashboard tools, on the tmpfs that went with the container.
- The runner ended with `failed 0` and `runner exit 0`.
- `cargo clean` of `/tgt/u153i/t` removed 25764 files (14.8 GiB).
- `docker ps` shows no container of this step.

## Integration from day one

The end-to-end skeleton of the daemon, one step and one command is the acceptance target `skeleton` (`tests/acceptance/tests/skeleton/main.rs`). For example, it includes `run::case_19_a_step_that_exits_with_3_fails_its_run` and `binary::case_09_run_without_a_daemon_fails_with_one_line_that_names_the_socket`. It passed inside both whole checks, 42 of 42 on macOS and 42 of 42 on Linux.

## Flaky

None.

## Failure in merged code

None.

## What nobody has verified

- No agent host and no MCP Inspector has talked to the bridge.
- The bridge has never read a real standard input or written a real standard output. That comes with 175-mcp-wire.
- The seven statements about the protocol in section 13 of the specification still rest on memory or inference.
- The size of the binary was not measured.
- The memory figures of code review 1 were measured on macOS only.
- The four P3 findings of code review 1 stand for the backlog. No test of this step touches them.

## Left on disk

Only `rm` removes these, so they stay:

- In the worktree, under `target/it1-153/`, which git ignores: `mac-repeat.sh`, the logs in `logs/` (the check, the single case, the eleven runs of `mcp` and a summary), and in `linux/` the files `outer.sh`, `inner.sh` and `run-1.log`.
- The build output in the worktree's own `target`, which the Mac runs updated and which was not cleaned. The dashboard build that `scripts/check.sh` writes into the worktree is ignored by git.
- Docker: the empty folder `/tgt/u153i` in the volume `pero-linux-target-137`. Its build folder was removed with `cargo clean`. `--rm` removed the container. I created no volume and no image.

## Rules and slips

- Nothing was pushed and no pull request was opened.
- No `rm`, no `kill`. No file changed on the branch except this one.
- Docker was asked three things: `docker version` once, the one `docker run`, and `docker ps` once at the end. The containers of other sessions were left alone.
- No command was refused, and I know of no slip.
