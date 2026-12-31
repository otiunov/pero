Verdict: approved

# Integration 1 of 124-wrapper-links

Run on 2026-12-31 by the integration tester on the local branch `task/124-wrapper-links` at `ea9c176`, which holds main `a3b1d79`, with a clean tree. Every run sent its output to a file under `target/it1-124/` in this worktree. Test counts are the sums of the numbers in the lines `test result: ok. N passed`, with the number of such lines.

No finding of any level. Every command of test cases 70 to 73 is green, the freeze holds, and no process was left. One copy of `wrapper_links` failed once during the extra load runs on macOS: macOS Gatekeeper killed the wrapper process when it started. It passed when rerun and in 30 more loaded copies, so it is recorded under "Flaky" and is not a finding.

## What ran, on macOS

Darwin 27.3.0, arm64, APFS. Other sessions were building and testing on the same machine (`136-config-open`, `158-api-stub-run-log`).

| Case | Command | Result |
| --- | --- | --- |
| 70 (60) | `cargo test -p pero-wrapper --lib -- --skip real::` | 133 passed |
| 70 (60) | `cargo test -p pero-acceptance --test wrapper_logs_pure` | 49 passed |
| 70 (60) | `cargo test -p pero-acceptance --test wrapper_log_cap_pure` | 22 passed |
| 70 (60) | `cargo test -p pero-acceptance --test wrapper_links_pure` | 22 passed |
| 70 (61) | `cargo test -p pero-wrapper` | 146 passed (`real::` included) |
| 70 (62) | `cargo test -p pero-acceptance --test wrapper_links` | 16 passed |
| 70 (63) | `--test wrapper_log_cap`, `wrapper_logs`, `wrapper_run`, `wrapper_grace_group`, `state_logs`, `platform`, `skeleton`, in that order | 7, 25, 22, 5, 67, 64 and 43 passed |
| 70 (64) | The checks of XN10 and 123 XC7 after 61, 62 and each command of 63 | Nothing that this session started (see "Processes") |
| 71 | `cargo test -p pero-acceptance --test wrapper_links`, ten times in a row | Ten times 16 passed. No run failed, so no checks after a failure were needed. The checks after the tenth run found nothing |
| 72 (65) | The `git diff --exit-code main...HEAD -- …` of case 65 | Exit 0, no difference: the files of NY6, `crates/pero`, `pero-platform`, `pero-contracts`, `pero-state`, `Cargo.toml`, `Cargo.lock`, `tests/acceptance/src` and `tests/acceptance/Cargo.toml` are untouched |
| 72 (65) | `git diff --name-only main...HEAD -- tests/acceptance` | Only the nine files under `tests/acceptance/tests/wrapper_links_pure/` and `tests/acceptance/tests/wrapper_links/` |
| 73 | `scripts/check.sh` | Green (`==> all checks passed`, exit 0): 3 374 tests passed in 69 lines, no line `test result: FAILED` |
| Under load | `wrapper_links` and `wrapper_links_pure`, four copies of each at once, 10 rounds (4, then 6) | 80 copies. 79 green. One copy of `wrapper_links` in round 3 of the first series failed at case 26 (see "Flaky"). The final checks found nothing |
| Freeze | `git diff --exit-code 0fd8ece HEAD -- tests/acceptance/tests/wrapper_links_pure/ tests/acceptance/tests/wrapper_links/` | Exit 0, prints nothing |
| Freeze | `git diff --name-status origin/main...HEAD -- tests/acceptance` | Only the nine files, all `A` (added). Note: `origin/main` is the local remote-tracking ref, which equals `main` (`a3b1d79`). It was not fetched again |
| Lint | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Clean, exit 0 |
| Extra | The source searches of case 66 and the counts of case 67 | 66 (a): one line, `newfile.rs:35 .create_new(true)`. (b): nothing. (c): one line, `newfile.rs:48`, the `symlink_metadata` with its `.is_dir()`. (d): nothing. 67: 1, 5 and 1 |

The load runs built the two test programs once with `cargo test --no-run`. Each copy then ran from `tests/acceptance` under `perl -e 'alarm shift; exec @ARGV' 600`. The script is `target/it1-124/load.sh`, and its outputs are in `target/it1-124/out/load/` and `out/load2/`.

## What ran, on Linux

Docker `ubuntu:26.04`, Linux 7.0.12-linuxkit, aarch64, rustc 1.101.0. The worktree was mounted read-only at `/src`, which `docker inspect` confirmed as `rw=false`. The tests ran as the ordinary user `pero` (uid 1001, umask 0022), with the build in `/tg/it1` of the volume `pero-linux-target-124`. Two containers were used, `pero-linux-124i-targets` and `pero-linux-124i-workspace`, each with `--rm` and a time limit inside. The scripts are `target/it1-124/linux/root.sh` and `tests.sh`, and the outputs are in `target/it1-124/linux/`.

| Command | `TMPDIR` on ext4 (`/e/it1-124`), 3 runs | `TMPDIR` on tmpfs (`/t/it1`), 3 runs |
| --- | --- | --- |
| `cargo test -p pero-wrapper --lib` | 146 passed, each run | 146 passed, each run |
| `--test wrapper_links_pure` | 22 passed, each run | 22 passed, each run |
| `--test wrapper_links` | 16 passed, each run | 16 passed, each run |
| `--test wrapper_run` | 22 passed, each run | 22 passed, each run |
| `--test wrapper_logs` | 25 passed, each run | 25 passed, each run |
| `--test wrapper_logs_pure` | 49 passed, each run | 49 passed, each run |
| `--test wrapper_grace_group` | 5 passed, each run | 5 passed, each run |
| `--test wrapper_log_cap` | 7 passed, each run | 7 passed, each run |
| `--test wrapper_log_cap_pure` | 22 passed, each run | 22 passed, each run |

The checks of XN10 and 123 XC7, run inside the container after each of the 54 runs, found nothing. A last `pgrep` of the container found no process. Both temporary folders were empty at the end.

`cargo test --workspace --locked --no-fail-fast`, run once with `TMPDIR` on ext4 (with `build-essential`, `curl`, `tzdata`, `python3` and `procps` installed) passed 3 374 tests in 69 lines, with no failure. That is the same count as on macOS.

## Flaky

**Case 26 of `wrapper_links` (`failures::case_26_a_result_whose_rename_fails_removes_its_file_and_has_written_through_no_link`) failed once, in one of four concurrent copies of round 3 of the load runs on macOS.** The cause was the operating system, not the product. The output, from `target/it1-124/out/load/r3-links-1.txt`:

```text
---- failures::case_26_a_result_whose_rename_fails_removes_its_file_and_has_written_through_no_link stdout ----

thread 'failures::case_26_a_result_whose_rename_fails_removes_its_file_and_has_written_through_no_link' (13332491) panicked at tests/acceptance/tests/wrapper_links/support.rs:639:9:
assertion `left == right` failed: the wrapper ended with ExitStatus(unix_wait_status(9, "signal: 9 (SIGKILL)"))
  left: None
 right: Some(1)

test result: FAILED. 15 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.99s
```

So the wrapper process itself was killed with SIGKILL. The macOS system log of that second, from `log show` (saved in `target/it1-124/out/macos-log-r3-full.txt`), shows who killed it:

```text
2026-12-31 00:10:37.594 E  syspolicyd[517:cb3a45] [com.apple.syspolicy.exec:default] Unable (errno: 2) to read file at <private> for process path: <private> library path: (null)
2026-12-31 00:10:37.594 E  syspolicyd[517:cb3a45] [com.apple.syspolicy.exec:default] Terminating process due to Gatekeeper rejection: 32499, <private>
2026-12-31 00:10:37.594 Df kernel[0:cb719a] (AppleSystemPolicy) ASP: Security policy would not allow process: 32499, /Users/otiun/Projects/20k_experiment/pero/.worktrees/124-wrapper-links/target/debug/pero
```

Gatekeeper (`syspolicyd`) terminated a starting `target/debug/pero` of this worktree, after it failed to read a file with `ENOENT`. Just before, at 00:10:37.125, it logged many `Unable to initialize qtn_proc` errors. The test output does not print the process id, so the link between process 32499 and the wrapper of case 26 is inferred from three facts: the time is within round 3, the executable is the one under test, and the wrapper ended with SIGKILL.

Nothing in the product or the harness could have sent that signal. This task adds no signal (NY6, unchanged files). The only SIGKILL sends of `pero-wrapper` are in `sequence.rs`, which runs only on a timeout or a stop request, and no case of this target makes either. The harness sends signals only to a daemon it holds, and this target starts no daemon. The binary was not rebuilt during the load runs: `target/debug/pero` has the time 00:01:11, before the load started at 00:10:33.

The rerun, `cargo test -p pero-acceptance --test wrapper_links -- case_26`, passed (1 passed, in `target/it1-124/out/rerun-case26.txt`). Every case also passed in the next round and in the 6 later rounds: 31 more copies of `wrapper_links` under load, plus the ten serial runs of case 71.

Per `CLAUDE.md` ("Tests"), the flakiness should become a separate task. Its subject is the macOS test environment, not this task: under parallel load, Gatekeeper can kill a freshly built, unsigned `pero` when it starts. Any target that starts a real `pero` process can meet this. It appears as a wrapper or daemon that ends with signal 9 and nothing in its log.

## Failure in merged code

None.

## Processes

Before the first run, and after cases 61, 62, each command of 63, case 71, case 73 and every load round, these checks ran: `pgrep -fl` for `"pero wrapper"`, `"pero daemon"`, `pero_wrapper-`, `wrapper_links`, `wrapper_log_cap`, `wrapper_logs-`, `wrapper_run-` and `wrapper_grace_group-`, plus `pgrep -P` for each wrapper found. None found a process that this session started. Two matches belonged to other sessions, and neither was signalled:

- After case 73: process 31140, `…/.worktrees/136-config-open/target/debug/build/pero-acceptance/…/wrapper_log_cap_pure-…`, a test program of the session `136-config-open`.
- After load round 2: process 32119, a `rustc` of the session `158-api-stub-run-log`, whose command line contains `pero_wrapper-`.

This session sent no signal and interrupted no test program.

## What was not run

- Linux on x86-64, which is the runner of the pull request check. On Linux the tests ran only on aarch64. For x86-64 only `clippy --target x86_64-unknown-linux-gnu` ran, from the Mac.
- `scripts/check.sh` as a whole on Linux. `cargo test --workspace` ran there, but the dashboard steps, formatting and the native linter did not.
- Nothing ran as root, and no test used a network file system. As instructed, the wrapper and `pero` were not run by hand against real paths. No named pipe, socket or device was put into an attempt folder.

## Leftovers

Nothing is in the source tree. The leftovers that cannot be removed without `rm` are listed in `notes.md`, section "Integration 1".
