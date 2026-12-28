Verdict: approved

# 110-state-runs: integration tests, iteration 1

Run on macOS (Apple silicon) with the pinned toolchain, in the task worktree, on the local branch `task/110-state-runs`. Every command ran under `timeout 900`; its full output is under `target/integration-110-1/` of the worktree.

## Findings

None. No build, lint or test failed, nothing was flaky, and the frozen acceptance tests and the lock file are as recorded.

## What was run

### 1. Merge with main

- `git fetch origin`: exit 0. `origin/main` is `74ca573` (016-contracts-api-workflows-daemon, #13).
- `git merge --no-edit origin/main` onto `c5895cd`: exit 0, no conflict ("Merge made by the 'ort' strategy"). `docs/open-questions.md` was merged automatically. It has no conflict marker, and its sections come in order, with `## 016-contracts-api-workflows-daemon` from main and `## 110-state-runs` from the task. New head: merge commit `4408a04`. Output: `01-fetch.txt`, `01-merge.txt`.

### 2. `scripts/check.sh`

Exit 0, ends with "all checks passed", no line containing "warning". The dashboard install, linter, types, tests and build passed, then formatting, clippy, the build and `cargo test --workspace --locked`: 38 test binaries, 851 passed, 0 failed, 0 ignored. Among them:

| Target | Passed | Failed |
| --- | --- | --- |
| `pero-acceptance --test state_runs` | 76 | 0 |
| `pero-acceptance --test skeleton` (end-to-end skeleton) | 43 | 0 |
| `pero-acceptance --test contracts_api_workflows_daemon` (016) | 64 | 0 |
| `pero-state` unit tests | 12 | 0 |

Output: `02-check.txt`.

### 3. `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`

Exit 0. Output: `03-clippy-linux.txt`.

### 4. `cargo build --workspace --locked`

Exit 0. Output: `04-build.txt`.

### 5. `cargo test -p pero-acceptance --locked --test state_runs`, five times

| Run | How | Result |
| --- | --- | --- |
| 1 | alone | 76 passed, 0 failed, exit 0 |
| 2 | alone | 76 passed, 0 failed, exit 0 |
| 3 | side by side with run 4 | 76 passed, 0 failed, exit 0 |
| 4 | side by side with run 3 | 76 passed, 0 failed, exit 0 |
| 5 | `-- --test-threads=1` | 76 passed, 0 failed, exit 0 |

Output: `05-run1.txt` to `05-run5-one-thread.txt`.

### 6. Other targets, once each

- `cargo test -p pero-state --locked`: 12 passed, doc tests 0; exit 0.
- `cargo test -p pero-acceptance --locked --lib --test skeleton`: lib 3 passed, `skeleton` 43 passed; exit 0.
- `cargo test -p pero-acceptance --locked --test contracts_api_workflows_daemon`: 64 passed; exit 0.

Output: `06-pero-state.txt`, `06-skeleton.txt`, `06-contracts-api-wd.txt`.

### 7. Frozen tests and lock file

Output: `07-freeze.txt`.

- `git diff --exit-code 9694bbe3aecbe4d75945bd42d1fbe6cf8c97607a HEAD -- tests/acceptance/tests/state_runs/`: prints nothing, exit 0.
- `git diff --name-status origin/main...HEAD -- tests/acceptance/`: exactly `M tests/acceptance/Cargo.toml` and the 11 added files `active.rs`, `creating.rs`, `data_root.rs`, `main.rs`, `places.rs`, `reading.rs`, `run_state.rs`, `skeleton.rs`, `step_state.rs`, `support.rs`, `taking.rs` of `tests/acceptance/tests/state_runs/`. The two-dot diff against `origin/main` lists the same 12 files.
- `git diff origin/main...HEAD -- tests/acceptance/Cargo.toml`: one added line, `pero-state = { workspace = true }`, under `[dev-dependencies]`, nothing else.
- `git diff origin/main...HEAD -- Cargo.lock`: 7 added lines. One is `"pero-state",` in the dependencies of `pero-acceptance`. The other six give the entry `pero-state` its dependency list (`pero-contracts`, `pero-platform`, `tempfile`, `thiserror`). No new package, no version changed.

### 8. Temporary folders left behind by the tests

`ls "$TMPDIR" | grep -c '^\.tmp'` (with `TMPDIR` at `/var/folders/mz/nygtq4y91z9c06h2r53k5rkr0000gp/T/`): 0 before run 1, 0 after run 1, 0 after run 2, 0 after runs 3 to 5, and 0 after step 6. `/tmp` also has no `.tmp` entry. The count never grows. Output: `08-tmp.txt`.

## Flaky

None.

## Failure in merged code

None.

## Processes and leftovers

- At the end, `pgrep -fl "pero daemon"` and `pgrep -fl "pero wrapper"` found nothing (both exit 1).
- `target/integration-110-1/` holds the outputs of this step, under the ignored `target/` folder. It goes with `cargo clean` or with the worktree. No `rm` was run.
