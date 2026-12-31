Verdict: approved

# 024-contracts-attempt-log-stop: integration 1

I tested the branch `task/024-contracts-attempt-log-stop` at b98f193 in its worktree. The branch holds main 666bd27, and `origin/main` and the local `main` are both 666bd27. Nothing failed: no test failed on macOS or on Linux, on any file system, in any repeated or concurrent run. There is no finding at any level, no flaky test and no failure in merged code. Output files are under `target/it1-024/` of the worktree.

## What was run

### macOS, in the worktree

| # | Command | Result |
| --- | --- | --- |
| 1 | `ls -d ~/.pero` (start) | Does not exist |
| 2 | `df -h /System/Volumes/Data` before the check and before each container run | 149 to 153 GiB free |
| 3 | `cargo test --locked -p pero-acceptance --test ops_wire_prune case_67`, alone and first | 1 passed, 46 filtered out (`case67.out`) |
| 4 | `scripts/check.sh` | Exit 0, "all checks passed". 76 lines `test result: ok.`, 3 821 passed, 0 failed, 0 ignored (`check.out`) |
| 5 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit 0 (`clippy-linux.out`) |
| 6 | `cargo build --workspace --locked` | Exit 0 (`build.out`) |
| 7 | `cargo test --locked -p pero-contracts -p pero-api -p pero-state -p pero-wrapper -p pero` | All passed: 164, 105, 138, 146 and 33 unit tests (`units.out`) |
| 8 | 17 acceptance targets, 5 runs one after another (below) | 85 of 85 runs passed (`repeat-seq.out`, `rep/`) |
| 9 | The same 17 targets, 4 copies at once (below) | 68 of 68 runs passed (`repeat-par.out`, `rep/`) |
| 10 | `pgrep -fl "pero wrapper"`, `pgrep -fl "pero daemon"`, after step 8 and at the end | Nothing found |
| 11 | `ls -d ~/.pero` (end) | Does not exist |

Steps 8 and 9 ran the test binaries that `cargo test --locked -p pero-acceptance --test … --no-run` built (`norun.out`), with the working directory `tests/acceptance`, through `target/it1-024/repeat.sh`, with a 1200-second `timeout` on each run. Each line below gives the number of tests in a target. Every run of that target passed with that number, in all 5 runs in sequence and in all 4 runs at once:

| Target | Tests |
| --- | --- |
| `contracts_attempt_log_stop` (new) | 39 |
| `contracts_state` | 50 |
| `contracts_api` | 85 |
| `contracts_step_log_state` | 20 |
| `state_runs` | 76 |
| `state_logs` | 67 |
| `state_prune` | 73 |
| `ops_prune` | 93 |
| `ops_wire_prune` | 47 |
| `api_stub_runs` | 40 |
| `api_stub_log` | 42 |
| `skeleton` | 43 |
| `wrapper_run` | 22 |
| `wrapper_logs` | 25 |
| `wrapper_log_cap` | 7 |
| `wrapper_grace_group` | 5 |
| `wrapper_links` | 16 |

### Linux, in a container

One `docker run --rm` with the name `pero-linux-it1-024-ws` and the image `ubuntu:26.04`. The script is `target/it1-024/linux/run.sh` and its log is `target/it1-024/linux/run.log`.

- **Mounts.** The worktree read-only at `/src`. My scratch folder `target/it1-024/linux` at `/out`. The volumes `pero-linux-cargo` at `/cargo` (toolchain 1.101.0), `pero-linux-ext4` at `/e` and `pero-linux-target` at `/tgt`. A tmpfs at `/t`.
- **Setup.** It installed `ca-certificates curl build-essential util-linux tzdata python3` and created the user `pero` (uid 1001).
- **Build and limits.** The build went into `/tgt/024` with `CARGO_INCREMENTAL=0`. The workspace run had a 7200-second time limit inside the container, and each target run had 1800 seconds.
- **System.** Linux 7.0.12-linuxkit, 12 processors.
- **File systems.** `findmnt` gave `/e` as ext4 (`/dev/vda1`), `/t` as tmpfs, `/` (so `/tmp`) as overlay, and `/tgt` as ext4.

| File system of `TMPDIR` | Command | Result |
| --- | --- | --- |
| ext4 (`/e/it1-024`) | `cargo test --workspace --locked --no-fail-fast` | Exit 0. 76 lines `test result: ok.`, 3 815 passed, 0 failed, 0 ignored (`linux/ws-e.log`) |
| tmpfs (`/t`) | `cargo test --locked -p pero-acceptance --test contracts_attempt_log_stop` | 39 passed (`linux/new-t.log`) |
| overlay (`/tmp`) | The same | 39 passed (`linux/new-tmp.log`) |

**Why Linux counts 3 815 and macOS 3 821.** I compared the counts of every test program (`mac-per.txt`, `linux-per.txt`). Exactly one program differs: the unit tests of `pero-platform`, with 85 on macOS and 79 on Linux. Every other program has the same count on both systems, including the 39 tests of the new target. `pero-platform` is the platform module, a merged crate that this branch does not touch. The difference fails nothing.

**The swap tests on Linux.** The log shows the lines of `platform_open` (cases 24, 25, 43 and 44: "20 of 20 rounds passed") and the `swapped::` cases of the other targets. All of them passed. Three `swapped::` cases printed "has been running for over 60 seconds" and then passed.

**No processes left over.** At the end of the container run, `ps` found no `pero wrapper` and no `pero daemon` process.

### The freeze and the trial merge

- **Freeze.** `git diff --exit-code e91f48f HEAD -- tests/acceptance/` exits 0.
- **Files under `tests/acceptance/`.** `git diff --name-status origin/main...HEAD -- tests/acceptance/` names exactly 18 files:
  - the 11 added files of `tests/acceptance/tests/contracts_attempt_log_stop/`: `examples.rs`, `interface.rs`, `main.rs`, `old_reader.rs`, `reading.rs`, `schemas.rs`, `show.rs`, `stub.rs`, `support.rs`, `values.rs`, `writing.rs`;
  - 7 changed files: `contracts_state/examples.rs`, `contracts_state/schemas.rs`, `ops_prune/support.rs`, `ops_wire_prune/support.rs`, `state_logs/support.rs`, `state_prune/support.rs`, `state_runs/step_state.rs`.

  `--numstat` for those 7 files gives 2, 1, 1, 1, 1, 1 and 1 added lines, and no removed line: eight lines, as section 9.1 of the specification lists them. No other file under `tests/acceptance/` changes.
- **Trial merge.** `git merge-tree --write-tree --name-only origin/main HEAD` exits 0 with tree `bc13e7a921d500aec6e4c79a3eed26545c28bc9b` and lists no conflicts. Nothing was merged.
- **300-assembly is not on main.** `git cat-file -e origin/main:tasks/300-assembly/spec.md` exits 128 ("does not exist"), so F2 holds as of now.

## The command cases of `test-cases.md`

| Case | Command | Expected | Result |
| --- | --- | --- | --- |
| 40 | `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone, before everything else | 1 passed; the crate `pero` differs from main by four added lines `log_stop: None,` | Passed: 1 passed. `git diff --stat origin/main...HEAD -- crates/pero` shows `engine.rs` +2 and `tests.rs` +2, 4 insertions and no deletion. Each added line is `log_stop: None,` directly after a `process` line |
| 41 | `cargo test -p pero-acceptance --test contracts_attempt_log_stop` | Every test passes, one per case 1 to 39 | Passed: 39 passed, the 39 tests listed in `notes.md` (`case41.out`) |
| 42 | `cargo test -p pero-acceptance --test contracts_state` | 50 passed, with case 45 | Passed: 50 passed, among them `schemas::case_45_the_schema_of_a_struct_inside_a_document_is_a_closed_object` (`case42.out`) |
| 43 | `cargo test -p pero-acceptance` with `--test` for `state_runs`, `state_logs`, `state_prune`, `ops_prune` and `ops_wire_prune` | 76, 67, 73, 93 and 47 | Passed: 76, 67, 73, 93 and 47 (`case43.out`) |
| 44 | `scripts/check.sh` | Exit 0 | Passed: exit 0 |
| 45 | The search of section 9.4 (`git grep -n -E "(^\|[^A-Za-z])Attempt \{" HEAD -- crates tests`), each hit read | Every complete literal of the contracts `Attempt` has `log_stop` | Passed. Each hit is a literal with `log_stop`, a literal with `..`, a signature, the declaration, or one of the three hits in `crates/pero-config/src/links.rs`, which are a private type of that crate. The workspace builds with `--locked`, so the compiler confirms there is no complete literal without the member. The new target adds its own literals, as the acceptance step intended |
| 46 | `git diff --stat main...HEAD -- Cargo.toml Cargo.lock crates/*/Cargo.toml tests/acceptance/Cargo.toml` | No output | Passed: no output |
| 47 | `git diff --stat main...HEAD -- tests/acceptance` | The new files and seven changed files with eight added lines and no removed line | Passed (section "The freeze and the trial merge" above) |

## Old and new documents together (F1 to F4, section 7 of the specification)

I wrote one probe program and built it twice:

- against the contracts crate of main 666bd27 (`target/it1-024/probe-old`, on a `git archive` of `origin/main` in `target/it1-024/main-ws`);
- against the contracts crate of this branch (`target/it1-024/probe-new`).

The source is the same for both and never names `log_stop`. Both builds used `--offline` and the workspace lock file.

1. Each build read the texts of the specification with `StepState::from_json` or `decode_response::<RunShowRequest>`, and wrote what it read again with `to_json` or `encode_response`. The texts were E3, Y1, Y1 with `null`, Y2, D0, D1 and D1 with `null`. Their sizes were checked: 709, 743, 769 and 743 bytes as stated.
2. Each build then read what the other build had written.

The outputs are in `target/it1-024/`: `probe-old-write.out`, `probe-new-write.out`, `probe-new-reads-old.out` and `probe-old-reads-new.out`.

| Reader | Document | Result | Statement |
| --- | --- | --- | --- |
| Branch | E3 as written by main's build | Read; `log_stop: None` | R1, F3 table row 1 |
| Branch | D0 as written by main's build (an answer of an older daemon) | Read; `log_stop: None` | F4, row 2 |
| Branch | Y1, Y2, D1 | Read with `Some(WriteFailed)`; Y1 written again identical (743 bytes), D1 encoded again identical (769 bytes) | W2, W3, V3 |
| Branch | Y1 with `null`, D1 with `null` | Read with `None`; written again without the member (709 and 743 bytes, the bytes of E3 and D0) | R2, V3 |
| Branch | E3, D0 | Written again identical to the input (709, 743 bytes) | W1 |
| Main | E3 and D0 as written by the branch | Read | F3 row 3, F4 row 5 |
| Main | Y1 with `null` as written again by the branch (no member) | Read | W1 |
| Main | Y1, Y2 written by the branch; Y1 with `null`, Y1, Y2 as texts | `ReadError::Invalid { kind: "step state", .. }`, source "unknown field `log_stop`, expected one of `number`, `started_at`, `ended_at`, `exit_code`, `signal`, `reason`, `detail`, `process`" | F3 row 4, as the specification states, also for `null` |
| Main | D1 encoded by the branch; D1 with `null` as text | `ResponseError::Malformed { command: "run_show", status: 200, .. }` with the same serde text | F4 row 6 |

F1 is checked by acceptance case 2, which passes. F2 is checked by the `git cat-file` command above.

## Did not run

- **The stub engine copying `log_stop` (K2, M1 to M5, E1 to E6).** No build of `pero` sets the member before 200 and 300 (D8, M5), so no run of the binary could show it. K2 is a reading case and was read in code review 1. M1 to M5 and E1 to E6 belong to 200.
- **The `pero` binary, started by hand.** There is no case of this task that needs it. The behaviour lives in the types and in the stub of `pero-api`, and those were exercised in process by the targets above.
- **An assembled daemon and an older client or daemon in two processes.** The losing rows of section 7 need a build with 300, which does not exist. They are covered at the level of the types by the probe above.
- **`scripts/check.sh` on Linux.** It needs `bun`. The Rust part ran as `cargo test --workspace --locked` in the container, and the Linux lint ran on the Mac with `--target x86_64-unknown-linux-gnu`. The GitHub Actions check runs at publication.

## Findings

None.

## Flaky

None. All 153 repeated runs (85 in sequence, 68 concurrent) and both whole-workspace runs passed the first time.

## Failure in merged code

None.

## Leftovers

- **In the worktree, `target/it1-024/`**, ignored by git, 45 MB after `cargo clean` of the two probes:
  - the output files listed above, and `rep/` (153 run outputs);
  - `main.tar` (22 MB) and `main-ws/`, the archive of main for the old probe;
  - `probe-old/` and `probe-new/` (sources and lock files);
  - `texts/`, `by-old/` and `by-new/`;
  - `repeat.sh` and `linux/run.sh`.
- **In the volume `pero-linux-target`:** the build folder `/tgt/024`, about 5 GB by the `df` in the container log.
- **In the volume `pero-linux-ext4`:** the folder `/e/it1-024`, the `TMPDIR` of the run. The tests remove their own temporary folders. Nothing was deleted by hand there.
- **Containers.** None are left: the container ran with `--rm`.
- **Processes.** No `pero wrapper` or `pero daemon` process is left on the Mac.
