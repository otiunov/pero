Verdict: approved

# 142-config-system-space: integration 1

Integration tests, iteration 1, on the local branch `task/142-config-system-space` at `73bba6a` (code review 1 approved). The branch holds main `1b86457`: `git fetch origin` found `origin/main` still at `1b86457`, so no merge was needed and none was made. Everything below ran on that tree.

## Findings

None at any level. No test failed on macOS or on Linux, no rerun was needed, and nothing is flaky.

## What was run

### Before the check

- `git -C <worktree> fetch origin`: `origin/main` = `main` = `1b86457`; the branch contains it. No merge.
- `git diff --exit-code 2a5b459 HEAD -- tests/acceptance/tests/config_system_space`: exit code 0, the frozen target is unchanged since the freeze.
- `git diff --name-status origin/main...HEAD -- tests/acceptance crates`: the three files of `crates/pero-config/src/` (`lib.rs`, `spaces.rs` modified, `system.rs` added) and the eleven new files of `tests/acceptance/tests/config_system_space/`, exactly the files that `notes.md` lists. No other file under `tests/acceptance/` changes.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and before any other run of the acceptance crate on this tree: 1 passed.

### macOS, the worktree, its own build folder

- `df -h /System/Volumes/Data` before the build: 81 GiB free.
- `timeout 3600 scripts/check.sh`: exit code 0, “all checks passed”. Dashboard install, linter, types, tests and build; `cargo fmt --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; the build; `cargo test --workspace --locked --no-fail-fast`. 95 test programs (81 test binaries and 14 doc-test programs), 4 598 tests passed, 0 failed, 0 ignored.
  - `config_system_space`: 37 passed, the cases 36 and 37 among them.
  - The eight older targets of `pero-config`: `config_access` 42, `config_link_premise` 3, `config_links` 20, `config_main` 62, `config_open` 31, `config_secrets` 64, `config_sources` 60, `config_spaces` 72; none failed.
  - Unit tests of `pero-config`: 141 passed.
  - The targets of other crates that read `Spaces`: `access` 56, `pero_access` unit 12, `preflight_layers` 105, `pero_preflight` unit 29, `apply_versions` 98, `ops_system_space` 41, `ops_prune` 93, `ops_wire_prune` 47, `pero_ops` unit 67, `engine_core` 72, `engine_core_real` 8, `engine_hooks` 64, `engine_hooks_real` 3, `engine_retries` 27, `engine_retries_real` 2, `pero_engine` unit 77; all passed.
  - `api_server` 48 passed, the known flaky `time_limits::case_51` among them.
  - `platform_walk` 25 passed. Case 23 ran 5 of 5 rounds and got the allowed answer `Changed` 48 times in 100 000 calls; case 24 ran 5 of 5 rounds and got `Changed` 0 times. Cases 10, 13 and 14 did not run or check, by their own messages (no non-UTF-8 walked path, no foreign links folder, no nosymfollow mount).
- `cargo test -p pero-acceptance --test config_system_space`, five more times under `timeout 1800`: 37 passed each time (0.56 s, 0.42 s, 0.42 s, 0.41 s, 0.43 s); the cases 36 and 37 passed in each.
- Afterwards `pgrep -fl "pero wrapper"` found nothing, and no process started from the build folder of this worktree was running except the container run of this session, which was still going.

### Linux, container `pero-linux-it1-142`

`docker run --rm --init`, `ubuntu:26.04`, kernel 7.0.12-linuxkit, 12 processors, Rust 1.101.0, Bun 1.5.0 (the version of `crates/pero-dashboard/ui/.bun-version`, installed into the home folder of the test user inside the container). Volumes `pero-linux-cargo` at `/cargo` and `pero-linux-target-137` at `/tgt`, build folder `/tgt/u142i/t`, `--tmpfs /t:exec,mode=1777` as the temporary folder, the worktree read-only at `/src`. The tracked files (the list of `git ls-files`) were copied to `/t/src`, because the check writes the dashboard build into the tree; the SHA-256 of the three changed files of `pero-config` were printed there. Everything ran as the ordinary user with the id 1001, the whole run under `timeout 10800`, the check under `timeout 7200`. `df` before the container: 78 GiB free.

- `scripts/check.sh` as a whole: exit code 0, “all checks passed”, formatting and linter included. 95 test programs (81 and 14), 4 595 tests passed, 0 failed, 0 ignored. The three fewer tests than on macOS are in the unit tests of `pero-platform` (127 against 130), which differ by system.
  - `config_system_space`: 37 passed.
  - The eight older targets of `pero-config`: the same numbers as on macOS, none failed.
  - Unit tests of `pero-config`: 141 passed (one unit test of the merged stamp code printed that it did not run, because setting the access date moves the change date on this file system).
  - The access, preflight, apply, ops and engine targets: the same numbers as on macOS, all passed. `api_server` 48 passed.
  - `platform_walk` 25 passed. Cases 23 and 24 did not run here, by their own messages (“the volume of the temporary folder tells case apart”, “no second path to the temporary folder”), so the answer `Changed` did not come up on Linux; cases 9, 11, 13 and 14 did not run either, by their own messages.
- `cargo test -p pero-acceptance --test config_system_space`, three more times under `timeout 1800`: 37 passed each time (0.04 s each); the cases 36 and 37 passed in each.
- Afterwards `pgrep -a -f 'pero wrapper|/pero( |$)'` found nothing (exit code 1); the process list held only the shells of the run. The home folder of the test user had no `.pero`.
- `cargo clean` of `/tgt/u142i/t`: 24 270 files, 12.4 GiB removed.

The timings of `config_links` (69.6 s) and `config_open` (85.9 s) on Linux are longer than on macOS (19.5 s, 45.0 s). The loop volumes share one ext4 device that other sessions also build on, and the Mac was loaded too.

### Command cases of `test-cases.md`

| Case | Result |
| --- | --- |
| 47 | `case_67` alone passed, then `scripts/check.sh` passed, on macOS and on Linux |
| 48 | The eight older targets of `pero-config` passed inside both checks; `git diff --exit-code origin/main...HEAD` over their eight folders is empty |
| 49 | `pero-config` unit tests 141 passed on both systems; the linter over the whole workspace with all targets passed inside both checks |
| 50 | `config_system_space` passed 6 times on macOS (the check and five runs) and 4 times on Linux (the check and three runs), 37 each time; the cases 36 and 37 did not differ between the runs |
| 51 | `git diff --exit-code origin/main...HEAD -- Cargo.toml Cargo.lock crates/pero-config/Cargo.toml tests/acceptance/Cargo.toml` is empty |

### By hand

The crate diff (`git diff origin/main...HEAD -- crates/pero-config`) was read: `add_system` checks in the order of C1, inserts behind its last check at the place of the binary search, and sets every member from the origin of the table of 5.2. No case was tried through the built binary: nothing in the binary calls `add_system` before task 300 (specification, section 6), so the behaviour is reachable only through the crate, which the acceptance target exercises. No `pero` binary was started by hand.

## Flaky

None. `api_server` `time_limits::case_51` passed in both checks.

## Failure in merged code

None.

## Not run

- No daemon and nothing of what section 6 and section 11 of the specification leave to 300.
- Case 19 (a) on a machine without a time zone database.
- `platform_walk` cases 23 and 24 on Linux (they skip themselves on this container's temporary folder), and the cases that name an environment variable for a special folder or mount.

## Left on disk

Removable only with `rm`, so it stays, for the person; all of it below `target/`, which git ignores:

- `target/it1-142/`: the two container scripts (`linux.sh`, `linux-inner.sh`), the list of tracked files for the copy (`tracked.txt`), the logs (`case67.log`, `check-mac.log`, `linux.log`, `mac-new-1.log` to `mac-new-5.log`), two summaries of them and the crate diff.
- In the volume `pero-linux-target-137`: the empty folder `/tgt/u142i`.
- The worktree's own build folder `target/debug` was used by the Mac check and is not cleared, as the rules of the session ask.

## Housekeeping and slips

- `ls -d ~/.pero` at the start and at the end: no such folder.
- Free disk space: 81 GiB before the Mac build, 78 GiB before the container run, 71 GiB at the end.
- No command was refused. No `rm`, no push, no merge, no branch switch, no process stopped, no `pero` started by hand, no tracked file but this one changed.
- Slip: none known.
