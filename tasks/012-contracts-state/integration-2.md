Verdict: approved

# 012-contracts-state: integration tests, iteration 2

Run on the local branch `task/012-contracts-state` at 37020fd, in the task worktree, on macOS (Darwin, arm64), with the pinned toolchain. main is at 5e4c55b, which is also the merge base, so the branch is up to date with main.

There is no end-to-end skeleton yet (task 020 builds it), and the task adds data types only, with no command or daemon behaviour. So there is nothing to exercise through the built binary, and step 3 of the role (main cases by hand in a temporary folder) does not apply.

## What was run

| # | Command | Where | Result |
| --- | --- | --- | --- |
| 1 | `scripts/check.sh` | task worktree | Pass: “all checks passed”. Dashboard install, linter, types, tests and build; `cargo fmt --check`; clippy with `-D warnings`; build; tests. `pero-contracts` unit tests 89 passed; acceptance `contracts_foundation` 92 passed; `contracts_state` 50 passed; every other target 0 tests, 0 failed |
| 2 | `cargo test -p pero-acceptance --locked --test contracts_state` | task worktree | Pass: 50 passed, 0 failed. These are the 50 tests that `notes.md` lists, cases 1, 2, 4 to 24, 26 to 51 and 57 |
| 3 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | task worktree | Pass: exit 0, no warning |
| 4 | `git diff --exit-code 8b3f2f8 HEAD -- tests/acceptance/` | task worktree | No difference: the frozen acceptance tests are unchanged |
| 5 | `git diff main...HEAD --stat -- tests/acceptance/` | task worktree | 12 files, all under `tests/acceptance/tests/contracts_state/`, exactly the 12 files that `notes.md` lists. No other file under `tests/acceptance/` changes (`Cargo.toml`, `src/lib.rs`, the tests of 010 and `Cargo.lock` as on main) |
| 6 | Merge of `task/011-contracts-workflow` (151aa33) into a scratch copy of this branch, then `scripts/check.sh` | scratch copy | See below: clean merge, check passes |
| 7 | The Linux clippy of row 3 | scratch copy | Pass: exit 0 |

Nothing failed, so there is no failure output to quote.

## Next to 011-contracts-workflow

The copy is a `git clone --local --no-hardlinks` of the task worktree in the system temp directory, `/private/tmp/claude-502/s/192299795534/scratchpad/integration-012-merge`, on a local branch `scratch-merge` made from 37020fd. `task/011-contracts-workflow` at 151aa33 was fetched into it and merged with `git merge --no-edit`. The task branch itself was not changed.

- **Merge: clean.** Git merged with the `ort` strategy and no conflict; only `docs/open-questions.md` needed an automatic merge.
- **Files both branches touch** (compared with main):
  - `crates/pero-contracts/Cargo.toml`: both make the same one edit, `serde_json` from `[dev-dependencies]` to `[dependencies]`; the merge result is that one line, once.
  - `docs/open-questions.md`: both append a section at the end; after the merge the file holds `## 012-contracts-state` and then `## 011-contracts-workflow`, each whole.
  - No source file is shared: 012 adds `src/state/`, 011 adds `src/workflow/`, and neither changes `src/lib.rs`. Under `tests/acceptance/`, 012 adds `tests/contracts_state/` and 011 adds `tests/contracts_workflow/` and one line in `tests/acceptance/Cargo.toml` (`jsonschema`). `Cargo.lock` changes in 011 only.
- **The `float_roundtrip` feature.** `cargo tree -p pero-acceptance -e features -i serde_json` in the merged copy shows `serde_json feature "float_roundtrip"` turned on, as expected from `jsonschema`.
- **`scripts/check.sh` in the copy, with that feature on: passes**, “all checks passed”. `pero-contracts` unit tests 121 passed (89 of 012 and those of 011); `contracts_foundation` 92 passed; `contracts_state` 50 passed; `contracts_workflow` 74 passed; 0 failed anywhere. The Linux clippy also passes there.

So this task works next to 011, and nothing has to change in either branch for the merge. The open P3 point that design review 1 recorded (assumption A11 names the missing `float_roundtrip` as the reason for the exception of F6, which no longer holds once `jsonschema` is in the build) stays a backlog item; no test depends on it, as the green run with the feature on shows.

The build output of the copy was removed with `cargo clean` there (1.3 GiB). The copy itself stays, with the `node_modules` and dashboard build of its `crates/pero-dashboard/ui/`, because no session runs `rm`; it is recorded in `notes.md` as a leftover.

## Findings

None.

## Flaky

None: every test passed on its first run.

## Failure in merged code

None.
