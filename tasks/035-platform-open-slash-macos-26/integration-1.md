Verdict: approved

Integration 1 of `035-platform-open-slash-macos-26`, step 5. Tested commit `d49b35f`: the task branch at `4f759d5` (code review 1 approved) with `origin/main` at `630e6e6` (200-engine-core) merged in locally, no rebase. The merge was clean; the only file that both sides touched was `docs/open-questions.md`, which git merged by itself.

No finding. Nothing failed, so nothing was rerun, and there is nothing to record under "Flaky" or "Failure in merged code". Nothing ran on macOS 26: that run happens once, at publish (`spec.md`, section 13, V2 to V5).

## Safety checks

- `ls -d ~/.pero` at the start and at the end: `No such file or directory` both times.
- Free space on `/System/Volumes/Data`: 61 GB at the start, 64 GB before the check, 54 GB before the container run. Another session's container (`pero-linux-it1-159`) was running too and was not touched.
- `pgrep -fl "pero wrapper|pero daemon"` after all the Mac runs: nothing (exit 1). Inside the container after all its runs: nothing (exit 1).
- The `pero` binary was never started by hand. Nothing was pushed, no pull request was opened, and no workflow was started.

## The Mac

macOS 27.3.1 (build 26C91), arm64, 12 processors, rustc 1.101.0, an ordinary user, in the worktree.

| # | Command | Result |
| --- | --- | --- |
| 1 | `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first | `ok. 1 passed; 0 failed` |
| 2 | `scripts/check.sh`, whole, once | Exit 0, `==> all checks passed`. 85 lines `test result:`; 4202 passed, 0 failed, summed over those lines |
| 3 | `cargo test -p pero-acceptance --test platform_open_slash`, 20 times in a row (case 17) | 20 of 20 `test result: ok. 6 passed; 0 failed`, in 1.13 to 4.42 seconds. Each run printed the six lines of Q11; the 120 lines have 6 distinct texts, each seen 20 times, so no later run's counts differ from the first run's |
| 4 | `cargo test -p pero-acceptance --test platform_open`, 5 times in a row | 5 of 5 `ok. 31 passed; 0 failed`; cases 15, 16 and 21 `ok` in each |
| 5 | `cargo test -p pero-acceptance --no-fail-fast --test platform_mode --test platform_walk` | `ok. 27 passed` and `ok. 24 passed` |
| 6 | `cargo test -p pero-platform` | `ok. 122 passed; 0 failed`; all ten `open::tests::` passed |
| 7 | `cargo test -p pero-acceptance --no-fail-fast --test config_links --test config_open --test config_secrets --test config_link_premise --test config_sources --test config_spaces --test config_main` | 20, 31, 64, 3, 60, 72 and 62 passed, 0 failed. `config_link_premise: system macos, version 27.3.1, build 26C91, 12 processors` |
| 8 | `cargo test -p pero-config` | `ok. 128 passed`, with case 41 of 136 among them |
| 9 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` (case 18; case 38 of 135) | Exit 0, no `warning` or `error` line. The merged tree was linted, `pero-engine` included |
| 10 | `RUSTDOCFLAGS="-D warnings" cargo doc -p pero-platform --no-deps` (case 20) | Exit 0 |

The six lines of `platform_open_slash` from run 1 of row 3, in the order printed. Every other Mac run printed the same six texts:

```text
platform_open_slash: case 6, staging plain: 200 rounds; open(l/, R): 200 refused by the system, 0 refused by the function; open(l/, F): 200 refused by the system, 0 refused by the function; open(l/., R): 200 refused by the system, 0 refused by the function
platform_open_slash: case 6, staging mode: 200 rounds; open(l/, R): 200 refused by the system, 0 refused by the function; open(l/, F): 200 refused by the system, 0 refused by the function; open(l/., R): 200 refused by the system, 0 refused by the function
platform_open_slash: case 1, staging plain: 200 rounds; metadata(l/): 200 NotADirectory, 0 a regular file, 0 anything else; symlink_metadata(l/): 200 NotADirectory, 0 a regular file, 0 anything else; File::open(l/): 200 NotADirectory, 0 a regular file, 0 anything else; metadata(ls): 200 NotADirectory, 0 a regular file, 0 anything else; symlink_metadata(l/.): 200 NotADirectory, 0 a regular file, 0 anything else
platform_open_slash: case 1, staging mode: 200 rounds; metadata(l/): 200 NotADirectory, 0 a regular file, 0 anything else; symlink_metadata(l/): 200 NotADirectory, 0 a regular file, 0 anything else; File::open(l/): 200 NotADirectory, 0 a regular file, 0 anything else; metadata(ls): 200 NotADirectory, 0 a regular file, 0 anything else; symlink_metadata(l/.): 200 NotADirectory, 0 a regular file, 0 anything else
platform_open_slash: case 6, staging name: 200 rounds; open(l/, R): 200 refused by the system, 0 refused by the function; open(l/, F): 200 refused by the system, 0 refused by the function; open(l/., R): 200 refused by the system, 0 refused by the function
platform_open_slash: case 1, staging name: 200 rounds; metadata(l/): 200 NotADirectory, 0 a regular file, 0 anything else; symlink_metadata(l/): 200 NotADirectory, 0 a regular file, 0 anything else; File::open(l/): 200 NotADirectory, 0 a regular file, 0 anything else; metadata(ls): 200 NotADirectory, 0 a regular file, 0 anything else; symlink_metadata(l/.): 200 NotADirectory, 0 a regular file, 0 anything else
```

So the Mac's system refuses every such path by itself, and the function refused nothing that the system had not already refused. This is the outcome section 16 of `spec.md` expects on a system without the fault.

These lines in the check log say a case was skipped. Each is a skip that merged code built in for this system, and none is in a target of this task: `config_sources: case 26 did not run` (the file system refuses a name that is not UTF-8), `platform_walk: case 13` and `case 14 did not run` (environment variables not set), `pero-config: a unit test of the scan did not run with a real name`, `case 43 (f) did not run` (a unit test of `pero-state`, a name that is not UTF-8).

## Linux, in a container

`docker run --rm --name pero-linux-it1-035`, image `ubuntu:26.04`; kernel `7.0.12-linuxkit aarch64`, 12 processors, rustc 1.101.0. The container's root installed `build-essential curl tzdata python3 procps util-linux` and created the user `tester` (uid 1001). Every test ran as that user, under `timeout`. Volumes: `pero-linux-cargo` at `/cargo`, `pero-linux-ext4` at `/e` (ext4; `TMPDIR=/e/it1-035/tmp`), `pero-linux-target-137` at `/tgt` (`CARGO_TARGET_DIR=/tgt/u035/t`, cleaned before and after; the last clean removed 2296 files, 7.3 GiB). `--tmpfs /t:exec,mode=1777`, where `TMPDIR=/t/tmp` for the tmpfs run. The worktree was mounted read-only at `/src`, with the dashboard pages that the Mac check had built in `crates/pero-dashboard/pages/dist/`. All commands used `--locked --offline`.

| # | Command | Result |
| --- | --- | --- |
| U | `cargo test -p pero-platform`, ext4 | `ok. 119 passed; 0 failed`, the ten `open::tests::` among them |
| A | `cargo test -p pero-acceptance --no-fail-fast --test platform_open_slash --test platform_open --test platform_mode --test platform_walk`, ext4 | 6, 31, 27 and 24 passed, 0 failed |
| S2 to S5 | `cargo test -p pero-acceptance --test platform_open_slash`, ext4, four more runs (five with A) | 4 of 4 `ok. 6 passed; 0 failed`, 1.32 to 1.48 seconds |
| C | `cargo test -p pero-acceptance --no-fail-fast --test config_links --test config_open --test config_secrets`, ext4 | 20, 31 and 64 passed, 0 failed |
| T | The four platform targets of A, tmpfs | 27, 31, 6 and 24 passed, 0 failed; `platform_open_slash` in 0.03 seconds |
| W | `cargo test --workspace --no-fail-fast`, ext4 | Exit 0. 85 lines `test result:`; 4199 passed, 0 failed |

Linux has 3 tests fewer than the Mac (4199 against 4202). All three are in the unit tests of `pero-platform` (119 against 122), where some tests exist on one system only, as on earlier branches.

On Linux the target printed its six lines seven times: A, S2 to S5, T and W, so 42 lines. They have 6 distinct texts, and these are the same six texts as on the Mac, word for word:

```text
platform_open_slash: case 6, staging plain: 200 rounds; open(l/, R): 200 refused by the system, 0 refused by the function; open(l/, F): 200 refused by the system, 0 refused by the function; open(l/., R): 200 refused by the system, 0 refused by the function
platform_open_slash: case 6, staging mode: 200 rounds; open(l/, R): 200 refused by the system, 0 refused by the function; open(l/, F): 200 refused by the system, 0 refused by the function; open(l/., R): 200 refused by the system, 0 refused by the function
platform_open_slash: case 6, staging name: 200 rounds; open(l/, R): 200 refused by the system, 0 refused by the function; open(l/, F): 200 refused by the system, 0 refused by the function; open(l/., R): 200 refused by the system, 0 refused by the function
platform_open_slash: case 1, staging plain: 200 rounds; metadata(l/): 200 NotADirectory, 0 a regular file, 0 anything else; symlink_metadata(l/): 200 NotADirectory, 0 a regular file, 0 anything else; File::open(l/): 200 NotADirectory, 0 a regular file, 0 anything else; metadata(ls): 200 NotADirectory, 0 a regular file, 0 anything else; symlink_metadata(l/.): 200 NotADirectory, 0 a regular file, 0 anything else
platform_open_slash: case 1, staging mode: 200 rounds; metadata(l/): 200 NotADirectory, 0 a regular file, 0 anything else; symlink_metadata(l/): 200 NotADirectory, 0 a regular file, 0 anything else; File::open(l/): 200 NotADirectory, 0 a regular file, 0 anything else; metadata(ls): 200 NotADirectory, 0 a regular file, 0 anything else; symlink_metadata(l/.): 200 NotADirectory, 0 a regular file, 0 anything else
platform_open_slash: case 1, staging name: 200 rounds; metadata(l/): 200 NotADirectory, 0 a regular file, 0 anything else; symlink_metadata(l/): 200 NotADirectory, 0 a regular file, 0 anything else; File::open(l/): 200 NotADirectory, 0 a regular file, 0 anything else; metadata(ls): 200 NotADirectory, 0 a regular file, 0 anything else; symlink_metadata(l/.): 200 NotADirectory, 0 a regular file, 0 anything else
```

(Above is the order of run A. The order of the lines differs from run to run because the tests run in threads; the texts do not.)

Lines in the Linux logs that say a case was skipped, all from merged code: `platform_walk: case 9, 11, 13, 14, 23, 24 did not run` (each names what this system or volume lacks) and `pero-config: a unit test of the stamp did not run`.

How the container differs from the Linux host of the pull request check (GitHub `ubuntu-latest`):

- The processor is aarch64 under the Docker Desktop kernel `linuxkit`. The host is x86_64. For x86_64 only the linter ran, from the Mac (row 9).
- The tests ran one command at a time from a script, not as `scripts/check.sh`. The dashboard build with bun, formatting and the linter did not run in the container.
- The temporary folders were on a Docker volume with ext4, and once on tmpfs. They were not on the host's own disk.

## The freeze and the files

- `git diff --exit-code 97d2a6281d60afacbefad72317f11784d9ef783e HEAD -- tests/acceptance/tests/platform_open_slash/`: exit 0.
- `git diff --name-status origin/main...HEAD -- tests/acceptance/` shows exactly the six files that `notes.md` lists, each as added: `fixed.rs`, `main.rs`, `premise.rs`, `staged.rs`, `stagings.rs`, `support.rs` in `tests/acceptance/tests/platform_open_slash/`. No other file under `tests/acceptance/` changes.
- `git diff --stat origin/main...HEAD` lists only what W1 allows: `crates/pero-platform/src/open.rs`, `docs/open-questions.md`, the task folder, the two documents of 135 and the six new test files.

## Callers checked

Only `crates/pero-config/src/links.rs` calls `open_regular` outside `pero-platform`. The walk is in `crates/pero-platform/src/walk.rs`. The merged `pero-engine` does not depend on `pero-platform`. The targets that reach these calls ran on the Mac (row 7: `config_links`, `config_open`, `config_secrets`, `config_link_premise`, `config_sources`, `config_spaces`, `config_main`; row 8, the unit tests of `pero-config`) and the three named ones ran on Linux (C). The whole check and the whole workspace on Linux cover the rest.

## Not run

- Anything on macOS 26, where the fault was seen. Whether the function meets the fault there is first known from the `check-macos` run at publish.
- Anything on an x86_64 Linux machine or on the GitHub host.
- Anything as the user 0.
- The stand-in for the fault (case 22) and seeded faults. They are the code reviewer's and were done in code review 1. This step tests the tree as it is.
- `scripts/check.sh` inside the container. There, the whole workspace ran with `cargo test` alone.
