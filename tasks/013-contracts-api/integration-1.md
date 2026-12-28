Verdict: approved

# Integration tests: 013-contracts-api, iteration 1

Run in the task worktree on the local branch `task/013-contracts-api` at head ff101b2 (based on main at b67fbc8; main was not merged, as instructed). macOS, aarch64, pinned toolchain. Every command ran with `timeout 600`, and its full output is in `target/integration-013-1/` in the worktree.

## What ran

| # | Command | Result | Log |
| --- | --- | --- | --- |
| 1 | `scripts/check.sh` | exit 0, "all checks passed": dashboard install, dashboard check, `cargo fmt --check`, clippy, build, `cargo test --workspace --locked` | `check.log` |
| 2 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | exit 0, no warnings | `clippy-linux.log` |
| 3 | `cargo build --workspace --locked` | exit 0 | `build.log` |
| 4a | `cargo test -p pero-acceptance --locked --test contracts_api`, run 1 | exit 0, 85 passed, 0 failed | `contracts_api-run1.log` |
| 4b | the same, run 2 | exit 0, 85 passed, 0 failed | `contracts_api-run2.log` |
| 4c | `cargo test -p pero-acceptance --locked --test contracts_foundation` | exit 0, 92 passed, 0 failed | `contracts_foundation.log` |
| 4d | `cargo test -p pero-acceptance --locked --test contracts_workflow` | exit 0, 74 passed, 0 failed | `contracts_workflow.log` |
| 4e | `cargo test -p pero-acceptance --locked --test contracts_state` | exit 0, 50 passed, 0 failed | `contracts_state.log` |
| 4f | `cargo test -p pero-acceptance --locked --test contracts_step_log` | exit 0, 57 passed, 0 failed | `contracts_step_log.log` |
| 5 | `cargo test -p pero-contracts --locked` | exit 0, 143 unit tests passed, 0 failed; `api::tests::case_88_a_float_reads_back_as_written ... ok`; 0 doc tests | `pero-contracts.log` |

Inside step 1 the workspace test run gave the same counts: `contracts_api` 85, `contracts_foundation` 92, `contracts_state` 50, `contracts_step_log` 57, `contracts_workflow` 74, `pero-contracts` unit tests 143, every other crate 0 tests, no failure.

The test counts of the four earlier contracts targets (92, 74, 50, 57) are the ones recorded for main in `notes.md`, so the change of the workspace `serde_json` feature list (now `["std", "float_roundtrip"]`, spec section 3) changed the result of no earlier test.

Step 5 was built separately from the workspace run: the test binary of `pero-contracts` has a different build hash (`201037920ed210e7` against `3c67b852bba3284a` in the workspace run), and `cargo tree -p pero-contracts -e features -i serde_json` shows only `std`, `float_roundtrip` and `alloc` (from `schemars`) turned on, so case 88 passes with only the features the workspace line gives.

## Acceptance test files

`git diff main...HEAD --stat -- tests/acceptance` shows only the 16 new files under `tests/acceptance/tests/contracts_api/` that `notes.md` lists for the freeze, and no other change under `tests/acceptance/`. `git diff --exit-code 6d4a04b HEAD -- tests/acceptance/ Cargo.lock` prints nothing: the frozen tests and the lock file are unchanged since step 2a.

## Exercised by hand

Nothing. The task adds data types and interfaces to `pero-contracts` only, with no command, daemon route or binary behaviour to call, so `test-cases.md` has no case to try through the built binary. Its cases are covered by the acceptance and unit tests above.

## Findings

None.

## Flaky

None. Both extra runs of `contracts_api` passed, and so did the run inside `scripts/check.sh`.

## Failure in merged code

None.

## Leftovers

`target/integration-013-1/`: the logs of this run, inside the ignored `target/` folder. `cargo clean` removes it.
