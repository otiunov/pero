Verdict: approved

# 212-scheduler-recovery: integration 1

The tested tree is the branch head `0ad06f7` as it is. **It does not hold main `f614578`** (task 174: two acceptance test files of the targets `api_server` and `dashboard_ui`, its own task folder, `docs/open-questions.md`); the branch is one commit behind `origin/main`. On the coordinator's changed instruction main was not merged into the branch. The publish session merges it and runs the whole check again (`CLAUDE.md`, "Push once per task").

No finding. One test of merged code (`platform_walk`) failed once in the whole check on macOS under load and passed on its rerun; it is recorded under "Flaky".

## macOS

On the worktree, with its own build folder, every cargo command with `--locked`, each run alone and one after another. Outputs are under `target/it1-212/`.

| # | Command | Result |
| --- | --- | --- |
| 1 | `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone and first | 1 passed |
| 2 | `cargo test -p pero-scheduler --lib --locked` | 50 passed |
| 3 | `scheduler_recovery` | 46 passed |
| 4 | `scheduler_limits` | 96 passed |
| 5 | `scheduler_schedule` | 78 passed |
| 6 | `cargo test -p pero-engine --lib --locked` | 193 passed |
| 7 | `scripts/check.sh`, whole, once, under `timeout 5400` | exit 101. Dashboard install and `bun run check`, formatting, the linter with `-D warnings` and the build passed. Tests: 114 result lines, 113 ok and 1 `FAILED`; 5805 passed, 1 failed, 0 ignored. The one failure is `platform_walk`, see "Flaky" |
| 8 | `cargo test -p pero-acceptance --test platform_walk --locked`, the rerun of the failed target, once | 25 passed; case 24: 5 of 5 rounds passed |
| 9 | `scheduler_recovery` five more times, one at a time | 46 passed each time |
| 10 | `scheduler_recovery -- --test-threads=1` | 46 passed |

So on macOS `scheduler_recovery` passed 7 times (46 of 46 each time, once inside the check and six alone, one of them on one thread). The check has 5806 tests in all (5805 + 1), the same count that development 2 and code review 2 reported. `pgrep -fl "pero wrapper"` after the check and at the end: nothing.

## Linux

One container `pero-linux-it1-212`: `docker run --rm --init` under an outer `timeout 14400`, image `ubuntu:26.04`, kernel 7.0.12-linuxkit aarch64, 12 processors, rustc and cargo 1.101.0, Bun 1.5.0 (the version of `crates/pero-dashboard/ui/.bun-version`). Volumes `pero-linux-cargo` at `/cargo` (`CARGO_HOME`, `RUSTUP_HOME=/cargo/rustup`) and `pero-linux-target-137` at `/tgt` with the build folder `/tgt/u212i`; `--tmpfs /t:exec,mode=1777`; the worktree read-only at `/src` and `target/it1-212/linux/` read-only at `/scripts`. As root the container only installed `build-essential curl tzdata python3 unzip procps ca-certificates` and Bun (the install script from bun.sh into `/opt/bun`), made the user `tester` (uid 1001) and the build folder. Everything else ran as uid 1001 with `CARGO_NET_OFFLINE=true`, in a copy of `/src` made with `tar` at `/t/src` without `target`, `.git`, `node_modules`, `pages/dist` and `.DS_Store`. The scripts are `target/it1-212/linux/root.sh`, `user.sh` and `clean.sh`; the log is `target/it1-212/linux/run.log`. Another session's container (`pero-linux-it1-168`) ran at the same time.

| # | Command | Result |
| --- | --- | --- |
| 1 | `ls -d ~/.pero` of the user | no such folder |
| 2 | `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone and first | 1 passed |
| 3 | `bash scripts/check.sh`, whole, under `timeout 9000` | exit 0, last line `==> all checks passed`. Dashboard install and check, formatting, `cargo clippy --workspace --all-targets --locked -- -D warnings` (no warning, no error) and the build clean; `cargo test --workspace --locked --no-fail-fast`: 114 result lines, all ok, **5803 passed, 0 failed**, 0 ignored |
| 4 | `pgrep -fl "pero wrapper"` after the check | nothing (exit 1) |
| 5 | `ls -d ~/.pero` of the user | no such folder |
| 6 | SHA-256 of `Cargo.lock` before and after | the same, `1a280b43…6a33f`, the same as on the Mac |
| 7 | `cargo clean --locked` of `/tgt/u212i`, in a second short container of the same name, as uid 1001 | 29268 files, 18.2 GiB removed; the folder is gone |

In the Linux check: `pero-scheduler` unit 50, `scheduler_recovery` 46, `scheduler_limits` 96, `scheduler_schedule` 78, `pero-engine` unit 193. The three tests fewer than on macOS (5803 against 5806) are the unit tests of `pero-platform`, which compiles some tests for one system only, as earlier integration reports note; this task does not touch that crate.

This is the first whole-workspace clippy and test run of this branch on Linux, with the new development dependency line of `pero-scheduler` and its line in `Cargo.lock`.

## Flaky

`platform_walk`, `swapped::case_24_one_link_under_two_paths_of_its_folder_is_one_link`, macOS, in the whole check (run 7):

```
platform_walk: case 24: round 2 failed; the numbers of the reader: 14297 calls returned, 32635 moves, 7172 times Bytes(r1a), 7125 times Bytes(r2b), 0 times Changed; the swapper waited 1 times for a call to return; the floors of the round are 20000 calls and 2000 moves
thread 'swapped::case_24_one_link_under_two_paths_of_its_folder_is_one_link' (4615081) panicked at tests/acceptance/src/wait.rs:26:13:
the watchdog of 60 seconds has passed while waiting for case 24, round 2: the reader of the swap to end; it does not end when a call never returns, and when it never sees one of the two answers that the round waits for, which means that the swap was not seen
test result: FAILED. 24 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 173.41s
error: test failed, to rerun pass `-p pero-acceptance --test platform_walk`
```

Rerun once without a change (run 8):

```
platform_walk: case 24: 5 of 5 rounds passed; the numbers of the reader: 100000 calls returned, 85820 moves, 50003 times Bytes(r1a), 49997 times Bytes(r2b), 0 times Changed; the swapper waited 4 times for a call to return
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 113.89s
```

The round saw no wrong answer (0 times `Changed`); it made too few calls before its 60-second watchdog, 14297 of a floor of 20000, while another session was building and testing on the same machine. The target belongs to `pero-platform` and its merged task; this branch changes nothing that it uses. The same case passed in the Linux check. Per `CLAUDE.md`, "Tests", this is flaky and not a finding; the main session records it as a separate task.

## Failure in merged code

None beyond the flaky case above.

## By hand

Step 3 of the role was not done and cannot be: `Scheduler::recover` is not called by the binary yet (no call of it in `crates/pero` or `crates/pero-api`; the assembly is task 300, specification section 4.5 and section 8), and the rules of this session forbid starting the `pero` binary by hand. Every case of `test-cases.md` is in process and ran in the acceptance target.

## Checks after all runs

- The tree is clean except this report; `Cargo.lock` has the same SHA-256 before and after every build on both systems.
- `git diff --exit-code 257d93c HEAD -- tests/acceptance/tests/scheduler_recovery`: empty, at the start and at the end.
- `git diff --name-only origin/main...HEAD -- tests/acceptance` (against the merge base): exactly the eight files of `scheduler_recovery` (`asked.rs`, `call.rs`, `failed.rs`, `found.rs`, `gate.rs`, `main.rs`, `schedule.rs`, `stage.rs`), the files that `notes.md` lists.
- `ls -d ~/.pero` at the start and at the end: no such folder.
- Free space on `/System/Volumes/Data`: 46 GiB before the whole check, 127 GiB before the Linux container, 109 GiB before the clean container.

## Not run or not verified

- The tree merged with main `f614578`: not built and not tested here.
- The seeded faults of `test-cases.md`, section 10: the acceptance test author and the code reviewer ran them.
- Linux on x86-64: the container is aarch64; the `check (ubuntu-latest)` job of the pull request is the first x86-64 run.
- `scheduler_recovery` repeated on Linux: it ran once there, inside the check.
