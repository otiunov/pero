Verdict: approved

# 027-harness-exe-callers: integration 1

Tested: the task branch at `55297ec` (code review 1 approved), which holds main `07828a7` by the merge `be4848a`, in the worktree of the task. Every command that was run passed, on the Mac and on Linux. There are no findings, no flaky tests and no failures in merged code.

## The branch

- `git diff --exit-code af685bb HEAD -- tests/acceptance`: exit 0. The freeze is unchanged.
- `git diff --numstat main...HEAD -- tests/acceptance`: four files and no other. `src/exe.rs` 47 and 1, `src/lib.rs` 0 and 1, `src/prune.rs` 6 and 4, `tests/skeleton/harness.rs` 7 and 24. These are the four files that `notes.md` lists and the numbers in section 5 of `spec.md` (W2).
- `git apply --check --reverse tasks/027-harness-exe-callers/frozen-change.diff`: passes (W2).
- `git diff --stat main...HEAD`: outside `tests/acceptance/`, only the task folder and `docs/open-questions.md` (15 added lines). Nothing under `crates/`, `scripts/` or `.github/`, and no manifest (W1).
- `git grep -n pero_exe -- tests/acceptance/tests crates scripts`: nothing (M4, case 12).

## macOS

macOS 27.3 (Darwin 27.3.0, arm64), an ordinary user, rustc 1.101.0. The build output had been cleared before this session, so the first build was a full one. Output went to files under `target/it1-027/`. One test program ran at a time.

| # | Command | Result |
| --- | --- | --- |
| 4 | `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first | 1 passed, 46 filtered out; exit 0 |
| 13 | `scripts/check.sh`, whole | Exit 0, `==> all checks passed`. 86 `test result:` lines, all `ok`; 4251 passed, 0 failed, 0 ignored. The library of the harness reported `exe::tests::case_37_a_command_of_the_sandbox_has_the_executable_as_its_program ... ok` and `exe::tests::case_39_the_executable_is_built_once_and_runs ... ok`. Under `Doc-tests pero_acceptance`: `test tests/acceptance/src/exe.rs - exe::pero_exe (line 17) - compile fail ... ok` |
| 5 | `cargo test --locked --offline -p pero-acceptance --lib` | 10 passed, the two of `exe::tests` among them; exit 0 |
| 6 | `cargo test --locked --offline -p pero-acceptance --doc` | 1 passed: `test tests/acceptance/src/exe.rs - exe::pero_exe (line 17) - compile fail ... ok`; exit 0 |
| 7 | `cargo test --locked --offline -p pero-acceptance --test skeleton` | 42 passed. `harness::case_37_a_sandbox_has_its_paths_its_clock_and_its_environment` is among them, and no name contains `case_39`; exit 0 |
| 8 | `cargo test --locked --offline -p pero-acceptance --test wrapper_run`, then `--test ops_wire_prune` | 22 passed, then 47 passed; exit 0 each |

The totals match code review 1 and step 2a (4251), and the counts match M5 and the cases 5 to 8.

## Linux, in a container (case 14)

`docker run --rm --name pero-linux-it1-027`, image `ubuntu:26.04`, kernel `7.0.12-linuxkit aarch64`, 12 processors, rustc 1.101.0 and clippy 0.1.101. The container's root installed `ca-certificates build-essential tzdata procps util-linux` and created the user `tester` (uid 1001, the owner of the shared volumes). Every cargo command ran as that user (`uid=1001(tester)`), under `timeout 3600`, with `--locked --offline` and `CARGO_NET_OFFLINE=true`. Volumes:

- `pero-linux-cargo` at `/cargo`, with `CARGO_HOME=/cargo`, `RUSTUP_HOME=/cargo/rustup` and `/cargo/bin` in front of `PATH`.
- `pero-linux-ext4` at `/e`, ext4, with `TMPDIR=/e/it1-027/tmp`.
- `pero-linux-target-137` at `/tgt`, with `CARGO_TARGET_DIR=/tgt/u027/t`. The folder was new at the start and was cleared with `cargo clean` at the end.
- `--tmpfs /t:exec,mode=1777`, not used.
- The worktree, read-only, at `/src`. Cargo wrote nothing into the tree.

The script is `target/it1-027/linux.sh` and the log `target/it1-027/linux.log`, both in the worktree.

| # | Command | Result |
| --- | --- | --- |
| 4 | `cargo test -p pero-acceptance --test ops_wire_prune case_67`, first, on an empty build folder | 1 passed, 46 filtered out; exit 0 |
| 5 | `cargo test -p pero-acceptance --lib` | 10 passed, with `exe::tests::case_37_a_command_of_the_sandbox_has_the_executable_as_its_program ... ok` and `exe::tests::case_39_the_executable_is_built_once_and_runs ... ok`; exit 0 |
| 6 | `cargo test -p pero-acceptance --doc` | 1 passed; exit 0 |
| 7 | `cargo test -p pero-acceptance --test skeleton` | 42 passed. `harness::case_37_a_sandbox_has_its_paths_its_clock_and_its_environment ... ok`, and no name contains `case_39`; exit 0 |
| 8 | `cargo test -p pero-acceptance --test wrapper_run`, then `--test ops_wire_prune` | 22 passed, then 47 passed; exit 0 each |
| | `cargo clippy -p pero-acceptance --all-targets -- -D warnings` | Exit 0, no warning. Every target of the acceptance crate builds on Linux |
| | `cargo clean` | `Removed 7818 files, 2.6GiB total`; `/tgt/u027` is empty |

After the runs, `pgrep -fl` in the container for `pero wrapper` or `pero daemon` found nothing (exit 1).

This is the first run of the documentation test on Linux. Its line, word for word:

```text
test tests/acceptance/src/exe.rs - exe::pero_exe (line 17) - compile fail ... ok
```

Every count is the same as on the Mac and as in the cases 4 to 8.

## Findings

None.

## Flaky

None. No test failed, so no test was rerun.

## Failure in merged code

None.

## Checks of the session

- `ls -d ~/.pero`: "No such file or directory", at the start and at the end.
- `df -h /System/Volumes/Data`: 77 GiB free at the start, 78 GiB before the check, 74 GiB before the container run, 84 GiB at the end.
- `pgrep -fl` for `pero wrapper` or `pero daemon` on the Mac, during the runs and at the end: nothing.
- The `pero` binary was never started by hand. It ran only inside tests of the harness.
- No `rm`, no `kill`, no push, no pull request, no GitHub workflow. No branch was switched, and no other worktree, container or process was touched. The only Docker commands were two `docker run --rm` with the name `pero-linux-it1-027`: one `ls -ld` of the shared volumes, and the run above.

## Not run

- The comparison of whole runs by test names (case 9), which is the author's. The Mac check ran every test of the crate.
- The seeded faults (cases 17 and 18), which are the code reviewer's. Case 10 was repeated above.
- The whole workspace, the dashboard build, the formatter and the workspace linter on Linux. Case 14 names only the commands of the cases 4 to 8. The linter ran for the acceptance crate, as asked.
- Anything on x86_64 or on the GitHub runner. The container is aarch64 under the `linuxkit` kernel. Case 15 belongs to the publish session.
- No main case was tried by hand with the binary: the task changes only the test harness, and W6 forbids starting the binary by hand.

## Leftovers

- `target/it1-027/` in the worktree, ignored by git: the logs of this session, the container script and its log.
- `target/debug/` in the worktree: the build output of the Mac runs. It was not cleared, because `cargo clean` would also remove the scratch folders of other sessions under `target/`. The check also wrote `crates/pero-dashboard/ui/node_modules/` and `crates/pero-dashboard/pages/dist/` again, both ignored by git.
- On the Docker volume `pero-linux-ext4`: the empty folders `it1-027/tmp` and `it1-027`. On `pero-linux-target-137`: the empty folder `u027`, whose build output `cargo clean` removed. Only `rm` or `rmdir` could remove these folders, so they stay.
