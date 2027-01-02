Verdict: approved

# 175-mcp-wire: integration 1

I tested the local branch `task/175-mcp-wire` at head `d9fd881`: code review 1 on `cf188c5`, development 1 on `d68ab1b`, the merge of main `57ee0d5`. Main has not moved since. I ran everything in the task worktree on macOS and in one Linux container. Nothing failed, nothing was flaky, and there are no findings.

## Findings

None: no P0, P1, P2 or P3.

## The freeze and the diff

- `git diff main...HEAD --stat` changes exactly nine files under `tests/acceptance/`. They are the nine in the freeze record of `notes.md`: `src/conversation.rs`, `src/lib.rs` (+2 lines), and the seven files of `tests/mcp_wire/` (`main.rs`, `support.rs`, `help.rs`, `lines.rs`, `talks.rs`, `ends.rs`, `process.rs`). No other file under `tests/acceptance/` changed.
- The product change is limited to `crates/pero/src/main.rs` and `crates/pero/src/tests.rs`. The rest of the diff is the task folder and the section in `docs/open-questions.md`.
- The worktree was clean at the start and was still clean after both runs of `scripts/check.sh`.

## macOS

macOS 27.3 (arm64), pinned toolchain 1.101.0, in the worktree. Every cargo command used `--locked`. Outputs are in `target/it1-175/`.

| # | Command | Result |
| --- | --- | --- |
| 1 | `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone and first | 1 passed (`01-case67.txt`) |
| 2 | `scripts/check.sh`, whole | exit 0, `==> all checks passed`. Passed in order: dashboard install, `bun run check`, `cargo fmt --check`, the linter with `-D warnings`, the build. Tests: 109 programs `test result: ok`, **5428 passed, 0 failed, 0 ignored** (`02-check.txt`) |
| 3 | `cargo test -p pero-acceptance --test mcp_wire --locked`, five more runs, each with its tests in parallel | 20 passed each time (`03` to `07`) |
| 4 | The same with `-- --test-threads=1` | 20 passed (`08-mcp-wire-serial.txt`) |
| 5 | `cargo test -p pero-acceptance --lib --locked`, three times | 22 passed each time (`09` to `11`) |

Within the check, the counts the earlier roles gave were confirmed: the unit tests of `pero` 45, the harness 22, `mcp_wire` 20, `skeleton` 42, `api_server` 48, `cli` 54, `cli_wire` 27, `mcp` 93, `ops_wire_prune` 47, `ops_system_space` 41.

## Linux

This was the first run of the whole `scripts/check.sh` of this branch on Linux.

- **Container.** One container, `pero-linux-it1-175`, `docker run --rm --init`, image `ubuntu:26.04`, kernel 7.0.12-linuxkit, aarch64, 12 processors, rustc 1.101.0, `/bin/sh` is dash. I ran it under an outer limit of 7200 s, with a limit of 3000 s on each step.
- **Mounts.** The worktree read-only at `/src`; the scripts read-only at `/scripts`; `pero-linux-cargo` at `/cargo`; `pero-linux-target-137` at `/tgt`, with the build in `/tgt/u175i`; `--tmpfs /t:exec,mode=1777`.
- **Setup as root.** I installed `build-essential curl tzdata python3 unzip procps ca-certificates util-linux`, then Bun 1.5.0, the version in `crates/pero-dashboard/ui/.bun-version`, with the install script from bun.sh into `/usr/local`.
- **User.** Every build and test ran as the ordinary user `tester` (uid 1001). The source was copied, without `target/` and `node_modules`, to `/t/w/src`, so that the dashboard check could write there.
- **Scripts and output.** The scripts are `target/it1-175/linux/root.sh` and `user.sh`. The output is `target/it1-175/12-linux.txt`.

| # | Step | Result |
| --- | --- | --- |
| 1 | Case 67 of `ops_wire_prune`, alone and first | 1 passed |
| 2 | `scripts/check.sh`, whole | exit 0, `==> all checks passed`. Dashboard install and `bun run check`, formatting and the linter with `-D warnings` (no warning, no error) and the build all passed. Tests: 109 programs `test result: ok`, **5425 passed, 0 failed, 0 ignored** |
| 3 | `mcp_wire`, three more runs in parallel | 20 passed each time |

Linux has 3 fewer tests than the Mac, and the platform module explains the difference:

- Six `sys::macos::tests::*` run only on macOS.
- Three `sys::linux::tests::case_54a`, `54b`, `54c` run only on Linux.

Apart from these, the sets of test names that passed are the same on both systems.

No `.pero` folder was in the home folder of `tester` at the start or at the end. `ps` found no `pero mcp`, `pero wrapper` or `pero daemon` process at the end. `cargo clean` removed the build in `/tgt/u175i` (27 842 files, 16.8 GiB).

## Flaky

None. No test failed on either system, so nothing had to be rerun.

## Failure in merged code

None.

## End state on the Mac

- `pgrep -fl "pero mcp"`, `pgrep -fl "pero wrapper"` and `pgrep -fl "pero daemon"`: nothing.
- `ls -d ~/.pero` at the start and at the end: the folder does not exist.
- No container named `pero-linux-it1-175` is left.

## Not run

- **Manual checks with the binary.** The brief of this step forbids starting the `pero` binary by hand. The main cases of `test-cases.md` and the failure cases of the specification were exercised only through the acceptance tests, which start the binary through the harness.
- **Linux on x86-64**, which is what the check on GitHub runs. The container was aarch64.
- **The seeded faults.** They belong to the acceptance test author and the code reviewer, and both recorded them.

## What nobody has verified

This is carried over from code review 1 and still holds:

- a real agent host talking to `pero mcp`;
- Linux on x86-64;
- the log level `trace` inside a `pero mcp` process;
- the window that CV11 narrows, actually happening;
- a standard input that cannot be read, and a closed standard stream, as opposed to one nobody reads;
- a termination signal arriving during a write to a full pipe;
- what the daemon does with a command whose client has gone;
- fault 88 of the harness, by a test.

## Left on disk

Only `rm` removes these, so they stay:

- `target/it1-175/` in the worktree: the log files `01` to `12` and `linux/root.sh`, `linux/user.sh`.
- The folder `u175i` in the Docker build volume `pero-linux-target-137`, emptied by `cargo clean`.

The worktree's own `target/` build was not cleaned, as the brief asks.

## Refused commands, and slips

- No command was refused.
- No `rm`, `kill`, push, fetch or branch switch, and nothing as root on the Mac.
- The output files were summarised with `grep` and with small `python3 -I -c` counts over the log files, as well as with the Read tool.
