Verdict: approved

# 011-contracts-workflow: integration tests, iteration 2

Run on the local branch `task/011-contracts-workflow` at 910bd0b, in the task worktree, on macOS. The branch is based on main 5e4c55b, which is also the merge base, so no update from main was needed. There is no end-to-end skeleton yet (task 020), so the run is `scripts/check.sh`, the acceptance targets alone, clippy for the Linux target and a hand check through the public interface.

## What was run

| # | Command | Result |
| --- | --- | --- |
| 1 | `scripts/check.sh` | exit 0, `all checks passed`: dashboard install and `bun run check`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo build --workspace --locked`, `cargo test --workspace --locked` |
| 2 | `cargo test --locked -p pero-acceptance --test contracts_workflow` | 74 passed, 0 failed |
| 3 | `cargo test --locked -p pero-acceptance --test contracts_foundation` (merged task 010) | 92 passed, 0 failed |
| 4 | Unit tests of `pero-contracts`, inside step 1 | 80 passed, 0 failed |
| 5 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | exit 0, no warning |
| 6 | `git diff --exit-code d7a2007 HEAD -- tests/acceptance/` | exit 0, no difference: the frozen tests are unchanged |
| 7 | `git diff main...HEAD --stat` | Under `tests/acceptance/` only `Cargo.toml` (one line, `jsonschema`) and the 12 files of `tests/contracts_workflow/`, exactly the list in `notes.md`. No file of `contracts_foundation` or `src/` is touched. |
| 8 | `cargo tree -p pero-contracts -e normal` | The only new normal dependency of the crate is `serde_json`, which it already had through `schemars` (spec, section 7). `jsonschema` and its 52 packages in `Cargo.lock` are reached only from the dev-dependencies of `pero-acceptance`. |

Every test passed on the first run. Nothing was rerun.

## Hand check

No binary uses the workflow types yet, so they were exercised through the public interface: a scratch program outside the workspace, with a path dependency on `crates/pero-contracts` and the branch's `Cargo.lock`, reads each YAML file with `serde_saphyr::from_str::<Workflow>`, checks its JSON value against `workflow_schema()` with `jsonschema`, writes and reads back the JSON form, and prints the effective settings. Results, all as the specification says:

| Document | Types | Schema | Spec |
| --- | --- | --- | --- |
| The example of section 3.2 | reads; JSON form reads back equal | passes | R2, J1, J3, S11 |
| The smallest document | reads; JSON `{"format":1,"name":"w","steps":[{"id":"a","run":"echo"}]}` | passes | R1, J4 |
| `when:` on a step | fails, ``unknown field `when` ``; `later_field` gives `Step`, `branching` | fails | L1 to L3 |
| `catchup:` in `schedule` | fails, ``unknown field `catchup` ``; `Schedule`, `catch-up` | fails | L3 |
| `stalled:` in `notify` | fails, ``unknown field `stalled` ``; `Notify`, `the stalled notification` | fails | L3 |
| `format: 2` | fails, `format version 2 is newer than this version of Pero reads (up to 1)` | fails | R7 |
| `colour:` on a step | fails, ``unknown field `colour` `` | fails | R3 |
| `retries: 3` | fails | fails | R12 |
| `secrets: [portal]` | fails with the text of N9 | fails | R11, N9 |
| `timeout: "30"` | fails, `duration "30" is malformed…` | fails | R10 |
| `max_runs: 0` | fails | fails | R8, S9 |
| two steps `a`, a dangling and a self `needs`, `run: ""` | reads | passes | R14 |

Effective settings of the example: `fetch` and `publish` get timeout 10m, 3 attempts, delay 30s, backoff 2, grace 60s; `decide` timeout 1m with the same retries; `scrape` timeout 30m, 1 attempt, delay 30s, backoff 2, grace 2m, not safe to restart. This matches E5 and case 54. `max_runs` 1, `on_overlap` skip, `notify_mode` extend (E1 to E3).

## Findings

None.

## Flaky

None.

## Failure in merged code

None. The 92 acceptance tests of task 010 pass on this branch.

## Scratch files

All under `target/` of the task worktree, which git ignores; the next `cargo clean` removes them: `target/integration-2-011/` (the scratch program, its documents and its build output), `target/integration-2-011-check.log`, `target/integration-2-011-linux-clippy.log`, `target/integration-2-011-tree-branch.txt` and `target/integration-2-011-main.lock`. Nothing was written to the system temp directory, and nothing is left that needs `rm`.
