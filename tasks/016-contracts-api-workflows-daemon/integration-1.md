Verdict: approved

# 016-contracts-api-workflows-daemon: integration tests, iteration 1

Run on macOS (Darwin 27.3.0, aarch64), in the task worktree, on the local branch `task/016-contracts-api-workflows-daemon`. Before the run its head was `841fca0`, where code review 1 is approved. The output of every command is in `target/integration-016-1/` in the worktree.

## Findings

None. Nothing failed, and nothing was flaky.

## What was run

### 1. Merge of the latest main

- `git fetch origin`: `origin/main` is at `17cfe88` (020-skeleton, #12). Before it come `58cbdbb` (#11, CI Linux only, macOS nightly) and `7e5a6b6`, which is the base of the branch.
- `git merge --no-edit origin/main`: clean, made by the `ort` strategy. `docs/open-questions.md` was merged automatically and had no conflict. New head: `7ba75ca` (the merge commit). This report and the notes entry are committed after it.

This is the first time the skeleton (the crates `pero`, `pero-api` and `pero-wrapper`, the acceptance harness and the `skeleton` tests) has been built and tested together with the new command groups and the new backend traits of 016. It builds because the skeleton dispatches by command name through its own `pero_api::Dispatch` trait (`crates/pero/src/backend.rs`). It implements only `Handle<RunStartRequest>` and answers every other command, the twelve new ones included, with `unavailable`. Nothing in the skeleton requires the new `WorkflowBackend`, `DaemonBackend` or `Backend` bound, and nothing compares the whole command table.

### 2. `scripts/check.sh`

Exit 0, `==> all checks passed`. Every stage passed: the dashboard install and `bun run check`, `cargo fmt --check`, clippy, build and `cargo test --workspace --locked`. Test counts of the workspace run:

| Test target | Passed | Failed |
| --- | --- | --- |
| `pero` (unit, `src/main.rs`) | 19 | 0 |
| `pero-acceptance` (lib) | 3 | 0 |
| `contracts_api` | 85 | 0 |
| `contracts_api_workflows_daemon` | 64 | 0 |
| `contracts_foundation` | 92 | 0 |
| `contracts_state` | 50 | 0 |
| `contracts_step_log` | 57 | 0 |
| `contracts_workflow` | 74 | 0 |
| `platform` | 64 | 0 |
| `skeleton` | 43 | 0 |
| `pero-api` (unit) | 13 | 0 |
| `pero-contracts` (unit) | 161 | 0 |
| `pero-platform` (unit) | 31 | 0 |
| `pero-workflow` (unit) | 1 | 0 |
| `pero-wrapper` (unit) | 6 | 0 |
| other crates and doc tests | 0 | 0 |

### 3. `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`

Exit 0, no warnings. The Linux branches of the workspace pass the linter, as the pull request check now runs on Linux only (#11).

### 4. `cargo build --workspace --locked`

Exit 0.

### 5. Acceptance targets on their own, three times each

Run 1 ran alone. Runs 2 and 3 ran side by side.

| Command | Run 1 | Run 2 | Run 3 |
| --- | --- | --- | --- |
| `cargo test -p pero-acceptance --locked --test contracts_api_workflows_daemon` | 64 passed | 64 passed | 64 passed |
| `cargo test -p pero-acceptance --locked --test contracts_api` | 85 passed | 85 passed | 85 passed |
| `cargo test -p pero-acceptance --locked --lib --test skeleton` | 3 + 43 passed | 3 + 43 passed | 3 + 43 passed |

There were no failures, so there was nothing to rerun.

### 6. Crate unit tests

- `cargo test -p pero-contracts --locked`: 161 passed, 0 failed, doc tests 0.
- `cargo test -p pero-api --locked`: 13 passed, 0 failed, doc tests 0.
- `cargo test -p pero --locked`: 19 passed, 0 failed.

### 7. Frozen acceptance tests

- `git diff --exit-code 95c47189292850f417b1f75b85678a8b692e2f09 HEAD -- tests/acceptance/tests/contracts_api_workflows_daemon/`: printed nothing, exit 0.
- `git diff --name-status origin/main...HEAD -- tests/acceptance/`: exactly 15 lines, all `A`, all in `tests/acceptance/tests/contracts_api_workflows_daemon/`: `answers.rs`, `backend.rs`, `check.rs`, `commands.rs`, `daemon.rs`, `examples.rs`, `forms.rs`, `general.rs`, `long_lists.rs`, `main.rs`, `requests.rs`, `schemas.rs`, `skeleton.rs`, `support.rs`, `views.rs`. These are the files listed in `notes.md`. No other file under `tests/acceptance/` changed compared with main.
- `git diff --stat origin/main...HEAD -- Cargo.lock Cargo.toml CLAUDE.md`: empty.
- Outside the task folder and `docs/open-questions.md`, the branch changes only `crates/pero-contracts/src/api/` compared with main.

## Processes and leftovers

- After the skeleton runs and again at the end, `pgrep -fl "pero daemon"` and `pgrep -fl "pero wrapper"` found nothing (exit 1). No process was stopped by hand.
- Scratch output: `target/integration-016-1/`, which git ignores and which stays in place. Nothing had to be deleted.
