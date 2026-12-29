Verdict: approved

# Integration tests 1 of 114-state-history

Tested: the local branch `task/114-state-history` at f7fb7cb (code review 1, approved), in its worktree, on macOS (Apple silicon, APFS) with the pinned toolchain. `git fetch -q origin`: `origin/main` is still 030dc41 and is an ancestor of the head (the merge 46aff83), so nothing was merged. The tree was clean before the runs.

No finding. Nothing failed, nothing was flaky, and no run hit its time limit. Every log is under `target/it1-114/`.

## 1. What ran

| # | Command | Exit | Result |
| --- | --- | --- | --- |
| 1 | `scripts/check.sh` (under a 3 000 s alarm) | 0 | “all checks passed”: dashboard install and check, `cargo fmt --check`, clippy, build, tests. Rust tests: 1 847 passed, 0 failed, 0 ignored (summed over every `test result` line). No warning in the log. `check.log` |
| 2 | `cargo test -p pero-acceptance --locked --test state_history`, five times | 0 each | 62 passed, 0 failed, each time (0.88 to 0.92 s). `state_history-1.log` to `-5.log` |
| 2 | `cargo test -p pero-acceptance --locked --test state_runs` | 0 | 76 passed |
| 2 | `cargo test -p pero-acceptance --locked --test state_workflows` | 0 | 95 passed |
| 2 | `cargo test -p pero-acceptance --locked --test skeleton` | 0 | 43 passed: the end-to-end skeleton (daemon, one step, one command) still builds and passes |
| 3 | `cargo test -p pero-state --locked` | 0 | 64 passed, 0 failed (plus 0 doc tests). `unit.log` |
| 3 | `cargo test -p pero-state --locked -- --nocapture` | 0 | 64 passed. Case 53 prints: `case 53 DID NOT RUN and gives no verdict: the file system of this system (Macos) refuses a name that is not UTF-8: Illegal byte sequence (os error 92)`, as expected on APFS. `unit-nocapture.log` |
| 4 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | 0 | Clean, no warning. `clippy-linux.log` |
| 4 | `cargo build --workspace --locked` | 0 | Clean, no warning (no unused dependency). `build.log` |

## 2. Kind C cases of `test-cases.md`

| Case | Command | Result |
| --- | --- | --- |
| 81 | `scripts/check.sh` | Passes, with every earlier acceptance target; no warning about an unused dependency (row 1 above) |
| 82 | `cargo tree --locked -p pero-state --edges normal --depth 1` | Exactly four lines below `pero-state`: `pero-contracts`, `pero-platform`, `thiserror v2.0.24`, `tokio v1.55.1`. `cargo tree -e features -i tokio`: `pero-state` turns on `rt` alone (the `time` feature comes from `pero-platform`). No `Cargo.toml` of the workspace names `rt-multi-thread` or `full` |
| 83 | `git diff --name-only origin/main...HEAD`; `git diff origin/main...HEAD -- Cargo.lock` | Every changed path is in `crates/pero-state/`, `Cargo.lock`, `docs/open-questions.md`, `tasks/114-state-history/` or `tests/acceptance/tests/state_history/`. Inside `crates/pero-state/` only files of section 11 of the specification (`Cargo.toml`, `src/error.rs`, `src/file.rs`, `src/file/blocking.rs` and its tests, `src/file/history.rs` and its tests, `src/file/io.rs`, `src/file/layout.rs`, `src/history_store.rs`, `src/lib.rs`). The lock diff is the one line `+ "tokio",` in the entry of `pero-state`, no `[[package]]` line. The manifest diff is the two `tokio` lines of section 4. (`docs/open-questions.md` is not in the developer list of section 11; the developer's two entries DV1 and DV2 are noted in `notes.md` and were accepted by code review 1.) |
| 84 | `git diff --stat origin/main...HEAD -- crates/pero crates/pero-contracts crates/pero-platform tests/acceptance/src tests/acceptance/Cargo.toml tests/acceptance/tests/state_runs tests/acceptance/tests/state_workflows crates/pero-state/src/store.rs crates/pero-state/src/workflow_store.rs crates/pero-state/src/file/workflows.rs crates/pero-state/src/file/workflows crates/pero-state/src/file/tests.rs` | No output |
| 88 | `grep -rn -e unsafe_code -e target_os crates/pero-state/src` (the two texts of case 81 of 010); `grep -rn -e 'tokio::' -e 'std::thread' crates/pero-state/src` | No hit for the two texts. `std::thread` only in `src/file/blocking/tests.rs` (test code). `tokio::` in product code only in `src/file/blocking.rs` (the two `use` lines of the private helper `off_thread`) and in the field type of `ListRunsError::Worker` in `src/error.rs`; the other hits are `#[tokio::test(flavor = "local")]` and one runtime builder in test files |

## 3. Kind I and the end-to-end skeleton

`test-cases.md` has no kind I case: nothing of the task is reachable through the socket before 151. The `skeleton` target passed (43), and `git diff --stat origin/main...HEAD` shows changes only in `crates/pero-state/`, `Cargo.lock`, `docs/open-questions.md`, `tasks/114-state-history/` and `tests/acceptance/tests/state_history/` (33 files, 6 203 insertions, 5 deletions): nothing in `crates/pero` or another crate changed.

## 4. Probe from the outside

A scratch crate `target/it1-114/probe/` (a workspace of its own, `[workspace]` in its manifest, not a member of the Pero workspace), depending on `pero-state`, `pero-contracts` by path and `tokio` with `rt`; built with `cargo build --offline --target-dir target/it1-114/probe-target` against a copy of the lock file; run under a 600 s alarm with the fresh folder `target/it1-114/probe-data-1`. Exit 0, `probe-run-1.log`:

```
built 420 runs, 188 with a marker, in 5 workflows
outside a runtime: 84 walks, 3209 calls, all equal to what was written
on a local runtime: 84 walks, 3209 calls, all equal to what was written and to the page outside
tree of the data root: 2298 entries, identical before and after (content, kind, mtime)
ties of the run id across workflows in the full list: 60
PROBE OK
```

What it did:

- Built the data root through `RunStore` of `FileStore` only: 420 runs in 5 workflows of 2 spaces (`team/a`, `team/b`, `team/c`, `ops/a`, `ops/x`), 60 pairs sharing a run id across workflows. Every run made with `create_run` (queued, with marker); then half of them taken with `take_run` by a second store value (every take `Taken`) and moved on by it, the other half by the first: queued, running, needs attention, or started and finished (success, failed, cancelled). Checked first that `active_runs` equals the runs that are not finished (188) and that `run_state` reads back what was written.
- Listed with `list_runs` in walks for 7 scopes (spaces `{team, ops}`, `{team}`, `{ops, nowhere}`, the empty set; workflows `team/a`, `ops/x`, `ops/nowhere`), both modes, and the limits 0, 1, 7, 50, 500 and 4 000 000 000. Each walk, joined, equals the expected runs of the scope and mode in `RunRef::list_order`, each once, with summaries equal to `RunSummary::new(state, context)` of what was written; `active_only` equals the runs with a marker. Every page: not cut, `unlisted` empty, `foreign` 0 and no `first`, at most `L` runs, `next` present only on a full page and equal to its last run, every run after `after`.
- Outside a runtime every call was ready at its first poll. On a `LocalRuntime` built as the binary builds it (`Builder::new_current_thread().build_local`) every awaited page was compared with the page of a second store value polled outside any runtime on another thread: equal (HT6).
- The tree of the data root (every entry: kind, modification time, bytes of every file) was the same before the 6 418 listing calls and after them (HG5).

## 5. The freeze

- `git diff --exit-code e4077e96a12caf85a6f1c62e28bde6ced52785f0 HEAD -- tests/acceptance/tests/state_history`: empty, exit 0.
- `git diff --name-status origin/main...HEAD -- tests/acceptance/`: 14 files, all `A`, all in `tests/acceptance/tests/state_history/` (`active.rs`, `cut.rs`, `foreign.rs`, `interface.rs`, `main.rs`, `messages.rs`, `paging.rs`, `scenes.rs`, `spaces.rs`, `summary.rs`, `support.rs`, `thread.rs`, `unlisted.rs`, `writers.rs`), the files `notes.md` lists. No other file under `tests/acceptance/` changed.

## 6. Failed, flaky

Nothing failed. Nothing flaky: `state_history` passed five times in a row with the same count.

## 7. Not run

- Nothing on Linux: the code was only linted for `x86_64-unknown-linux-gnu` (row 4). Case 53 (HF4) gives no verdict on the Mac and gets its first verdict in the Linux check of the pull request; code review 1, finding 2 (P3), notes that a green Linux log does not show whether it ran. Assumption A15 stays untested on Linux.
- No run of the probe changed a folder while a pass listed it.

## 8. Left behind

Nothing was deleted. Under the ignored `target/it1-114/` of the worktree: the logs (`check.log`, `state_history-1.log` to `-5.log`, `state_runs.log`, `state_workflows.log`, `skeleton.log`, `unit.log`, `unit-nocapture.log`, `clippy-linux.log`, `build.log`, `tree.log`, `tree-tokio.log`, `probe-build.log`, `probe-run-1.log`), the probe source `probe/` (manifest, lock copy, `src/main.rs`), its build output `probe-target/`, and its data root `probe-data-1/` (2 298 entries). All of it goes with `cargo clean` or with the worktree. `target/cr1-114/` and the folders of earlier steps were not touched. `pgrep -fl 'pero_state-|state_history-|it1-114-probe'` shows no process of this worktree.
