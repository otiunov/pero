Verdict: approved

# 233-ops-wire-prune: integration 1

Step 5, iteration 1, on the local branch `task/233-ops-wire-prune` at `4f09dfd` (code review 1 approved; main is `b72afad`; the frozen acceptance tests are at `02a58df`). No finding of level P0, P1 or P2 and no flaky test. Every test of the workspace passes on macOS and, in a container, on Linux (ubuntu 26.04, arm64), with the temporary folder of the tests on ext4 and on tmpfs. No test started the command outside its sandbox: `~/.pero` does not exist on the Mac, and no `.pero` appeared in the home folder of the container user.

## Safety

- `ls -d ~/.pero` on the Mac, at the start: `ls: /Users/otiun/.pero: No such file or directory` (exit 1). At the end: the same.
- The `pero` binary was never started by hand, on the Mac or in a container, and no command line handed it the word `prune`. Only the cargo commands of `test-change-1.md` were run, each with a time limit. In each fresh build, on the Mac and in each of the four containers, `cargo test -p pero-acceptance --test ops_wire_prune case_67` ran first, alone, and passed before any other test command.
- Nothing ran as root on the Mac, no `PERO_` variable was exported, and `HOME` and `TMPDIR` of the shell were left alone. In the containers the tests ran as the ordinary user `pero` (uid 1001) with `HOME=/home/pero`; the scripts checked that no `PERO_` variable was set ("no PERO_ variable").
- `/home/pero` inside each container, before and after the tests, was the same in all four containers: `.`, `..`, `.bash_logout`, `.bashrc` and `.profile`, and nothing else. Each script ended with `no /home/pero/.pero`, and the first container's script checked again after every test command.

## What ran on macOS (an ordinary user, in the worktree)

| Command | Result |
| --- | --- |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67` (first, alone) | exit 0, 1 passed, 46 filtered out |
| `scripts/check.sh` | exit 0, `==> all checks passed`; 72 lines `test result: ok.`, 3 539 tests passed in total, no `FAILED`. Case 34 wrote `ops_wire_prune, case 34: compared the report of macOS, with the trimmed log` |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | exit 0, no warning |
| `cargo test -p pero-acceptance --test ops_wire_prune`, three times | exit 0 each time; 47 passed, 0 failed |
| `cargo test -p pero-acceptance --test skeleton` | exit 0; 43 passed (the end-to-end skeleton is green) |

The 72 lines and the 3 539 tests are the counts that the developer and the reviewer reported.

## What ran on Linux (docker `ubuntu:26.04`, linux/arm64, kernel 7.0.12-linuxkit, 12 CPUs; toolchain 1.101.0)

The containers were `pero-linux-it1-233-a` to `-d`, each started with `docker run --rm`. They mounted the worktree read-only at `/src`, `target/it1-233/` at `/out`, `pero-linux-cargo`, `pero-linux-ext4` (only `/e/it1-233` was used), the new build volume `pero-linux-target-233` (`CARGO_TARGET_DIR=/tgt/it1`) and a tmpfs at `/t`. `findmnt` showed `/e` as ext4 and `/t` as tmpfs. The scripts are `target/it1-233/scripts/run*.sh` and `go*.sh`, and the logs are in `target/it1-233/docker*/`.

### Container a: the task's tests on both file systems

The fresh `cargo build --workspace --locked` ended with exit 0. Then case 67 ran alone, with exit 0 and 1 passed. Then each command below ran twice, once with `TMPDIR=/e/it1-233/tmp` (ext4) and once with `TMPDIR=/t` (tmpfs):

| Command | ext4 | tmpfs |
| --- | --- | --- |
| `cargo test --locked -p pero-acceptance --test ops_wire_prune case_67` | 1 passed | 1 passed |
| `cargo test --locked -p pero` | 33 passed | 33 passed |
| `cargo test --locked -p pero-acceptance --lib` | 8 passed | 8 passed |
| `cargo test --locked -p pero-acceptance --test ops_wire_prune`, run 1 | 47 passed | 47 passed |
| the same, run 2 | 47 passed | 47 passed |
| the same, run 3 | 47 passed | 47 passed |
| `… --test ops_wire_prune case_34 -- --nocapture` | 1 passed; `ops_wire_prune, case 34: compared the report of a system that is not macOS` | 1 passed; the same line |
| `cargo test --locked -p pero-acceptance --test ops_prune` | 93 passed | 93 passed |
| `cargo test --locked -p pero-acceptance --test skeleton` | 43 passed | 43 passed |

All of them ended with exit 0 and 0 failed. This is the first run of `PruneSandbox`, of the command and of the Linux branch of case 34 on Linux.

### The whole workspace on Linux (containers a to d)

In each container case 67 ran first and passed.

- Container a, `cargo test --workspace --locked` (ext4) ended with exit 101. `api_server` case 37 failed with `this test needs /usr/bin/curl, which Linux and macOS both have`: my setup had left `curl` out of the apt install. Without `--no-fail-fast` nothing ran after that target.
- Container b, the same command with `curl` installed, ended with exit 101. Six tests of `config_spaces` failed with `the time zone database of this machine does not have the zone Europe/Berlin (failed to find time zone `Europe/Berlin` since there is no time zone database configured): the acceptance tests of 131-config-spaces need it, on Linux from the package tzdata`. The image has no `tzdata`.
- Container c, `cargo test --workspace --locked --no-fail-fast` with `curl` and `tzdata` installed, ended with exit 101. There were 71 lines `test result: ok.`, 1 line `FAILED` and 3 538 passed. The one failure was `platform_group_members` case 11: `case 11 needs python3 with ctypes on Linux: python3 could not be started: No such file or directory (os error 2)`. The image has no `python3`. Case 34 of `ops_wire_prune` wrote the line for a system that is not macOS.
- Container d, `cargo test --locked -p pero-acceptance --test platform_group_members` with `python3` (3.14.4) installed, ended with exit 0 and 15 passed.

So on Linux every one of the 3 539 tests passes: 3 538 in container c and the last one in container d. Each of the three failures above came from a missing package, and each test names the package it needs. They are not findings, and none of them touches code of this task. The required check on GitHub runs on `ubuntu-latest`, which has the three packages.

## Branches of case 34

On macOS (in `scripts/check.sh`) the macOS branch ran: the log was trimmed. On Linux, on ext4 and on tmpfs and in the workspace run, the branch for other systems ran: the log was left alone and `freed: 0 bytes` was reported. Each test wrote which branch it compared, as the case asks.

## Cases of the integration tester (`test-cases.md`)

- Case 50: `scripts/check.sh` is green, as above.
- Case 51: the four commands pass on macOS and on Linux.
- Case 52: `git diff --stat main...HEAD` changes, under `crates`, only `crates/pero/Cargo.toml`, `crates/pero/src/main.rs`, `crates/pero/src/prune.rs` and `crates/pero/src/tests.rs`. Nothing changes in `crates/pero-ops`, `pero-config`, `pero-state`, `pero-platform`, `pero-contracts`, `scripts` or `.github`. `Cargo.lock` gains the two lines `"pero-config"` and `"pero-ops"` in the entry of `pero` and has no new `[[package]]`. `lib.rs` gains the two lines, `mod prune;` and its `pub use`. `child.rs` has the change of WG4 and nothing else: `spawn` begins with the refusal and calls the private `start`, whose body is the old body of `spawn`, and `spawn_checked` calls `start`.
- Case 54: the `git grep` over `tests/acceptance/tests/ops_wire_prune` finds no line (exit 1).
- Case 55:
  - `pero_ops::prune(` occurs once in the crate, at `crates/pero/src/prune.rs:87`.
  - `use pero_ops` has no match.
  - `std::env` in `crates/pero/src` matches `daemon.rs:53`, `main.rs:235` and `main.rs:271`, which main already has, and `prune.rs:83` (`vars_os()`). That last line is the only line the diff adds that holds `std::env`, and `tests.rs` has none.
  - `Command::new` and `process::Command` have no match.
  - `pub(crate) async fn run(` is found twice: at line 78, under `#[cfg(not(test))]`, and at line 93, under `#[cfg(test)]`.

## The freeze

`git diff --exit-code 02a58df HEAD -- tests/acceptance` exits with 0. `git diff main...HEAD --stat` changes, under `tests/acceptance/`, exactly the 13 files of the freeze list in `notes.md`: `src/prune.rs`, `src/lib.rs`, `src/child.rs` and the ten files of `tests/ops_wire_prune/`. It changes no other file there.

## Findings

None.

## Flaky

None. Every test that ran more than once passed each time.

## Failure in merged code

None. The three failures of the Linux workspace runs came from my containers, as described above, and passed once the missing package was installed.

## What did not run

Nothing as root, and nothing with a second user. The Linux workspace was not run on tmpfs; only the task's tests, `ops_prune` and the skeleton ran there. No Linux run was on x86_64; that check was only the linter for the `x86_64-unknown-linux-gnu` target.

## Leftovers

Nothing was removed and no `rm` was run. Ignored by git:

- `target/it1-233/` in the worktree, about 1 MB: `logs/` (the Mac logs), `scripts/` (the eight container scripts) and `docker/`, `docker2/`, `docker3/`, `docker4/` (the container logs).
- The docker volume `pero-linux-target-233`, the build of this run, which the person may remove.
- The folder `/e/it1-233/` (holding `tmp/`) in the volume `pero-linux-ext4`. The tests removed their own temporary folders.

No container of this run is left, and no process of a test is running.
