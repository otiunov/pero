Verdict: approved

# 111-state-workflows: integration tests, iteration 1

Run on macOS (aarch64) with the pinned toolchain, in the task worktree, on the local branch `task/111-state-workflows` after merging `origin/main` (3c43189, task 131-config-spaces). The merge is `88ed261`, clean, with the default message. Every command ran under a time limit; none hit it. The outputs are under `target/it1-111/`.

No finding. Nothing failed, nothing was flaky, and nothing failed in merged code.

## 1. Merge

| Step | Result |
| --- | --- |
| `git rev-parse --short origin/main` | `3c43189` (also after `git fetch origin`) |
| `git merge --no-edit origin/main` | clean, merge commit `88ed261`; brings `crates/pero-config`, `tests/acceptance/tests/config_spaces/` and the `pero-config` line of `Cargo.lock` |

## 2. Freeze checks, on the merged tree

| Check | Result |
| --- | --- |
| `git diff --exit-code 5cfc7afa8b1f1ac7439dbc7bd6d7a0bc2f31c50e HEAD -- tests/acceptance/tests/state_workflows/` | no output, exit 0 |
| `git diff --name-status origin/main...HEAD -- tests/acceptance/` | exactly the eleven added files of `tests/acceptance/tests/state_workflows/` (`accepting.rs`, `audit.rs`, `crash.rs`, `damaged.rs`, `interface.rs`, `main.rs`, `reading.rs`, `removing.rs`, `scenes.rs`, `small_documents.rs`, `support.rs`), the list of `notes.md`; nothing else |
| `git diff origin/main -- Cargo.lock tests/acceptance/Cargo.toml tests/acceptance/src` | empty, exit 0. Test case 60 (CT1, CT5) holds now that main is merged |
| `git diff --stat origin/main...HEAD` | only `crates/pero-state/src/**`, `docs/open-questions.md`, `tasks/111-state-workflows/**` and the eleven test files (spec section 11) |

## 3. What was run

| Command | Result | Output |
| --- | --- | --- |
| `scripts/check.sh` | exit 0, “all checks passed” (dashboard, fmt, clippy, build, tests). **1 198 tests passed, 0 failed, 0 ignored**, in 42 test binaries (the 1 114 of code review 1 plus the tests of 131 that came with main) | `check.log` |
| `cargo build --workspace --locked` | exit 0; `git status --porcelain` empty afterwards | `build.log` |
| `cargo clean -p pero-state -p pero-acceptance --target x86_64-unknown-linux-gnu`, then `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | The clean removed 49 910 files (873.2 MiB). The lint printed `Checking pero-config`, `Checking pero-state`, `Checking pero-acceptance` and exited 0 with no warning. It really compiled `pero-state` for Linux: `libpero_state-*.rmeta` and `libstate_workflows-*.rmeta` under `target/x86_64-unknown-linux-gnu/debug/build/` carry the time of this run, after the clean | `clean-linux.log`, `clippy-linux.log` |
| `cargo test -p pero-acceptance --test state_workflows --locked`, 5 times | 95 passed, 0 failed, each time | `state_workflows-1.log` … `-5.log` |
| `cargo test -p pero-acceptance --test state_runs --locked`, 3 times | 76 passed, 0 failed, each time | `state_runs-1.log` … `-3.log` |
| `cargo test -p pero-state --locked`, 3 times | 30 passed, 0 failed, each time (plus the empty doc-test run) | `pero-state-1.log` … `-3.log` |
| `cargo test -p pero-acceptance --test skeleton --locked` | 43 passed, 0 failed | `skeleton.log` |
| `cargo build --release -p pero --locked` | exit 0 | `release-build.log` |
| `cargo test -p pero-state --release --locked` | 30 passed, 0 failed. The test of the error sizes (`file::workflows::tests::the_errors_of_the_workflow_store_stay_below_the_size_that_the_linter_refuses`, three `size_of < 128` assertions) passes in the release build too: the layout of the enums does not depend on the profile, only on the pointer width, and this machine and the Linux runner are both 64 bit | `pero-state-release.log` |
| `pgrep -fl pero` after all runs | nothing (exit 1): no leftover process | — |

## 4. Integration with what is on main

The run store of 110 and the workflow store of this task were driven together through the public API of `pero-state` alone, from a scratch crate outside the workspace members (`target/it1-111/probe/`, with an empty `[workspace]` table, path dependencies on `pero-state` and `pero-contracts`, a copy of the workspace `Cargo.lock`, built `--offline`). It polls every future once with a no-op waker, as the frozen tests do (GN3, G3 of 110), and deletes nothing itself. The data root was a fresh `mktemp -d` folder.

The steps and what they showed (`probe-run.log`, 33 checks, 0 failures):

1. Store A: accept `Y1` (version 1), accept `Y2` with base 1 (version 2, `previous` version 1); `accepted_workflow` gives `Y2` with its hash.
2. A run of that version through `RunStore::create_run`, its context naming version 2 and `H(Y2)`, its workflow bytes the accepted copy; `active_runs` lists it.
3. `write_paused_state` (paused) and `write_last_interval`.
4. `remove_workflow`: `Removed(record of version 2)`. The whole tree before and after, compared byte for byte: everything below `runs/` and `active/` is unchanged (the run folder with `run.json`, `context.json`, `workflow.yaml`, `steps/fetch/state.json`, and the marker `active/team.portal-export.2026-12-08T14-02-00Z_k7f2.json`). The removal changed exactly four paths: removed `DIR/accepted.json` and `DIR/v2.yaml`, added `DIR/removed.json` and `DIR/audit/0000000003.json`, which is RM2 and GN10 and nothing more (RM5: “Nothing below `runs` or `active` is looked at”). A still lists the run and still owns it (`take_run` gives `Owned`).
5. “Restart”: store B, a new `FileStore` on the same root. Making it changed no file (GN6). B reads: `accepted_record` and `accepted_workflow` `None`, `workflow_names` empty (RM4); paused state and last interval as written (SD5); audit trail `accepted 1, accepted 2, deleted 2`, nothing damaged (AU4–AU6); the run still active, its run state, run context and step states as written, and `workflow_copy` of its context still gives `Y2`, so a run outlives the removal of its workflow with its own copy (concept: runs start from a copy). `take_run` gives `Taken` and changes no file (110).
6. B accepts `Y1` again: version 3, `previous` `None` (RM6); the paused state is still there (SD5). `remove_paused_state` and `remove_last_interval` then make both reads `None` (SD6). `runs/` and `active/` are still byte for byte as in step 4.
7. Store C, a third one: version 3 with `Y1`, `workflow_names` lists the workflow, the run is still active.

The first run of the probe (`probe-run-1.log`, another fresh root) reported one failure, which was a mistake of the probe: it compared the list of the four changed paths in a different order from the sorted list it builds. The four paths were the same. After sorting both lists the second run, on a new fresh root, passed all checks. No source file was changed.

**Lightness budget.** `FileStore::new` (`crates/pero-state/src/file.rs:41`) reads nothing at all: it checks that the path text starts with `/`, trims the trailing slashes into the `Layout`, and makes an empty `Io` and an empty set of owned runs, so creating a store makes no file operation (GN6, also seen in step 5), and the workflow part adds no member to it and reads the audit trail only in `audit_trail` and in the surviving count of a damaged record or tombstone.

## 5. What the first Linux run will cover

Nothing of this task has run on Linux; only the lint above compiled it for `x86_64-unknown-linux-gnu`. The first run of `check (ubuntu-latest)` on the pull request will run for the first time on Linux the 30 unit tests of `pero-state`, the 95 frozen tests of `state_workflows`, and the 76 of `state_runs` together with them on the same crate. The three points that the developer and code review 1 (section 8) named as possibly different, and the tests that would show a difference:

- **The kind of the system error for a folder in place of a file.** A read of a folder is “is a directory” on both systems; a removal of a folder is “operation not permitted” on macOS and “is a directory” on Linux. The store only tells “nothing there” from every other answer, and no test compares an `ErrorKind` or an OS error text (a search of both test trees finds no `ErrorKind`, `kind()` or `raw_os_error`; `Said` compares the variant, the path and the `ReadError` variant). Tests that would show it: `case_74_a_removal_that_the_system_refuses_is_an_error_and_changes_nothing` (removal of a folder at `paused.json` and `last-interval.json`), `case_25_a_folder_in_place_of_the_copy_fails_the_read_and_the_accept`, `case_27c_a_folder_in_place_of_the_tombstone_fails_the_removal`, `case_43_…`, `case_44_the_names_of_a_space_are_its_folders_with_something_at_accepted_json`, `case_69e_a_folder_in_place_of_the_tombstone_gives_no_number`, and the unit test of the removal of a folder at `paused.json` in `crates/pero-state/src/file/workflows/tests.rs`.
- **A rename over a folder (a folder where `write_atomic` renames to).** Refused on both systems (frozen tests of 014). Tests that rely on it: `case_27a_a_folder_in_place_of_the_new_copy_fails_the_accept_before_its_audit_record`, `case_75_when_the_write_of_the_record_fails_its_audit_record_is_removed_again`, `case_76a_…` and `case_76b_…` (write of the audit record fails), and `case_27c_…`.
- **The order of directory entries.** `read_dir` gives no order on either system and a different one in practice. The store sorts what it returns and takes the greatest number where it counts. Tests that would show a missing sort or an order dependence: `case_44_…` (ascending names), `case_53_the_next_number_follows_the_greatest_record_name_and_other_names_are_ignored`, `case_54_a_record_that_cannot_be_used_is_returned_beside_the_others_and_hides_none` (trail order), `case_27d_a_folder_with_the_name_of_an_audit_record_counts_for_the_next_number`, `case_28_a_cleanup_removes_regular_files_with_a_copy_name_and_nothing_else`, `case_58_an_older_copy_that_a_cleanup_left_is_removed_by_the_next_new_version`, `case_69b_…` and `case_69c_…` (surviving count).
- Beside these, the case of file names (code review 1, finding 4, P3): on Linux the unit test of the cleanup has `V1.yaml` as a separate file that must stay, which it cannot have on this case-insensitive volume.

## Findings

None. The four P3 findings of code review 1 stand as recorded there; this run neither adds to them nor changes their level.

## Flaky

None: every repeated run gave the same counts.

## Failure in merged code

None.

## Scratch files left in place

All ignored by git; they go with a `cargo clean` of the worktree or with the worktree.

- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/111-state-workflows/target/it1-111/` (246 MB): `check.log`, `build.log`, `clean-linux.log`, `clippy-linux.log`, `state_workflows-1.log` to `-5.log`, `state_runs-1.log` to `-3.log`, `pero-state-1.log` to `-3.log`, `pero-state-release.log`, `skeleton.log`, `release-build.log`, `probe-build.log`, `probe-run-1.log`, `probe-run.log`, and the probe crate `probe/` (`Cargo.toml`, `Cargo.lock`, `src/main.rs`, and its build output `probe/target/`).
- The two data roots of the probe, in the system temp folder: `/private/var/folders/mz/nygtq4y91z9c06h2r53k5rkr0000gp/T/it1-111-probe.WC3PfjpApA` and `/private/var/folders/mz/nygtq4y91z9c06h2r53k5rkr0000gp/T/it1-111-probe.A4lzq8oI9X`, a few KB each.
- Build output of the release profile in `target/release/` of the worktree, and the Linux lint output rebuilt under `target/x86_64-unknown-linux-gnu/`.

No `rm` was run, no signal was sent, nothing was pushed, and no source file or test was changed.
