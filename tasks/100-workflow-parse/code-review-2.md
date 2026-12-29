Verdict: approved

# Code review 2 of 100-workflow-parse

Reviewed: the merge of main into the task branch, which is all that development iteration 2 did: the merge commit 3d28b66 (parents ae181a0 and 353f3be) and the notes commit 5c8ae49, the head. The product code, the tests and the specification are what code review 1 and integration 1 approved, so they were not reviewed again; what was checked is that they are unchanged, that the merge is a true merge, and that the code of task 120, which came with main, does not touch what this task relies on.

No P0, P1 or P2 finding is open, and this iteration adds no finding of any level. One thing needs the attention of the main session and is no finding: main moved again while this review ran (next section).

## Main moved during this review

At 05:06:12Z, while the checks ran, `origin/main` and `main` moved from 353f3be to 3c43189 (131-config-spaces, #17), by a pull of another session. The branch holds 353f3be and not 3c43189.

- Every check below that names main was made against 353f3be, the main that the merge holds, by its commit id.
- With the moving name `origin/main`, two of the checks read differently today, with no change of the branch: the two-dot `git diff --name-status origin/main HEAD -- tests/acceptance/` lists the twelve files of `config_spaces` as deleted, and `git diff 657cad7 origin/main -- Cargo.lock` has a fourth line, `"jiff",` in the list of `pero-config`. The three-dot forms are not affected. Lines 465, 470 and 471 of `notes.md` say `origin/main` and mean 353f3be.
- The branch still merges with the new main without a conflict. `git merge-tree --write-tree HEAD 3c43189`, which touches neither the worktree nor a branch, ends with exit 0 and names no conflicted file. Both sides changed `Cargo.lock` and `docs/open-questions.md`. In the tree it wrote, `Cargo.lock` is the lock of 3c43189 plus the one line `"pero-workflow",`, and `docs/open-questions.md` is the file of 3c43189 plus the 19 lines of the section of this task, with `## 131-config-spaces` at the end and no conflict marker.
- 131 changes nothing that this task relies on: `crates/pero-config`, its tests `tests/acceptance/tests/config_spaces/`, its task folder, one line of the lock and its section of the open questions. It leaves the root manifest, `clippy.toml`, the toolchain, the check script, the contracts, `tests/acceptance/Cargo.toml` and the harness alone.
- Not verified: `scripts/check.sh` on the tree merged with 3c43189. My role makes no merge, and no copy or second worktree was allowed. The publish step of `CLAUDE.md` (“Update the task branch with the latest main, locally, and run `scripts/check.sh`”) does exactly this. A conflict would be a finding; there is none, so I record none.

## Earlier findings

Code review 1 had no P0, P1 or P2 finding, so nothing had to be closed. Its ten P3 findings stay in the backlog as they are and are not reopened. The P3 finding of integration 1 (no blank line before the heading that follows the section in `docs/open-questions.md`) is unchanged in kind: the section now ends at line 254 and `## 120-wrapper-run` follows at line 255. The section of 120 has the same form on main.

The finding that opened this iteration (the main session, P1, “Push once per task”: the branch conflicted with main 353f3be in `Cargo.lock`) is closed: the branch holds 353f3be.

## The seven points

1. **The merge is a true merge, and its only hand resolution is in `Cargo.lock`.** `git rev-list --parents -n 1 3d28b66` gives ae181a0 and 353f3be, and 353f3be is the merge base of the head and main as it was. `git show --remerge-diff 3d28b66` shows one hunk and nothing else: the conflict in the dependency list of `pero-acceptance`, where the markers are removed and both lines are kept. `git show -c 3d28b66` shows three files that differ from both parents, `Cargo.lock`, `docs/open-questions.md` and `tests/acceptance/Cargo.toml`; the remerge diff is empty for the last two, so git merged them. The 40 files in which the merge differs from ae181a0 are exactly the 40 files that main changed from 657cad7 to 353f3be: 37 of them have the blob of main, and the other three are the merged ones. 5c8ae49 adds 37 lines to `notes.md` and nothing else. Neither commit has a co-author line.

2. **`Cargo.lock`.** Against 353f3be the only difference is one added line, `"pero-workflow",` at `Cargo.lock:701`, between `"pero-state",` and `"pero-wrapper",`; the list is in byte order (`LC_ALL=C sort -c`). `cargo build --workspace --locked` and `cargo metadata --locked --format-version 1` pass, and `git status --porcelain` stays empty. A run with `--locked` never writes the lock, so by itself it does not show that the text is the one Cargo writes. I therefore also ran `cargo metadata --offline --format-version 1` without `--locked`, which rewrites a lock that differs from Cargo’s own text: the file kept its hash, 4cd0f15, the blob of the head. Since ae181a0 the lock has the two lines of main and no other change, so the libraries of the reader are the ones review 1 read: `serde-saphyr` 3.2.0 and `granit-parser` 3.1.1.

3. **The code of the task is byte for byte what was approved.** `git diff ae181a0 HEAD -- crates/pero-workflow` is empty, and so is the same diff from 5ac1720, the commit that review 1 read. `spec.md`, `test-cases.md` and `design-review-1.md` are unchanged since 5ac1720. Against 353f3be the branch differs in 24 files and no other: `Cargo.lock`, `crates/pero-workflow/src/{error,lib,read}.rs`, `docs/open-questions.md`, `tests/acceptance/Cargo.toml`, the twelve files of `tests/acceptance/tests/workflow_parse/` and the six files of `tasks/100-workflow-parse/`.

   `docs/open-questions.md` merged by itself because `.gitattributes` gives it `merge=union` (since the setup commit 7c05490). A union merge keeps the lines of both sides and can interleave or double them, so I checked the result by bytes. The head without its lines 236 to 254 (the section of this task) is the file of 353f3be. The head without its lines 255 to 271 (the section of 120) is the file of ae181a0. The section of this task is also the one of 5ac1720. No line that is not blank occurs twice, there is no conflict marker in any tracked file, and the file ends with a line break. The order of the headings is 020, 100, 120, 130, 110.

4. **The frozen acceptance tests.** `git diff --exit-code b67314938359b6e53c42c4201171b488121509ca HEAD -- tests/acceptance/tests/workflow_parse/` is empty, exit 0. For `tests/acceptance/Cargo.toml` and `Cargo.lock`, `git diff b6731493 HEAD` and `git diff 657cad7 353f3be` hold the same lines, compared file by file without the hunk headers: `pero-wrapper = { workspace = true }` in the manifest, and `"pero-wrapper",` and `"log",` in the lock. So both files differ from the freeze commit only by what main changed in them. `git diff --name-status 353f3be...HEAD -- tests/acceptance/` and the two-dot form against 353f3be list `M tests/acceptance/Cargo.toml` and the twelve added files of `workflow_parse`, nothing else; in the manifest the difference from main is the one line `pero-workflow = { workspace = true }` at `tests/acceptance/Cargo.toml:24`. The frozen tests of 120 and of every other merged task are the blobs of main.

5. **Task 120 and this task do not meet.**
   - Outside its own crate, its tests and its task folder, 120 changed five files: two lines of `Cargo.lock`, its section of `docs/open-questions.md`, one line of `tests/acceptance/Cargo.toml`, and the harness (`tests/acceptance/src/lib.rs` and the new `wrapper.rs`). The root `Cargo.toml` with the workspace lints, `clippy.toml`, `rust-toolchain.toml`, `scripts/` and `.github/` are untouched by 120 and by this branch, so the lints are the ones review 1 ran with. `crates/pero`, which calls `pero_workflow::parse`, is untouched too.
   - `crates/pero-workflow/Cargo.toml` is the file of main. In `tests/acceptance/Cargo.toml` the line of 120 stands under `[dependencies]` (the harness uses the wrapper) and the line of this task under `[dev-dependencies]`, each in its sorted place.
   - The tests of `workflow_parse` do not use the harness (no `pero_acceptance` in them), and the tests of `wrapper_run` scan no source file and no manifest of the workspace.
   - The dependency tree of `pero-wrapper` does not reach `serde-saphyr` or `granit-parser`. Over the whole workspace, on macOS and for the Linux target, the only feature of `serde-saphyr` that is on is `deserialize`, as before, so no option that changes how a value is read came in with 120.
   - Frozen case 81 of 010 (`tests/acceptance/tests/contracts_foundation/workspace.rs:311`): no file under `crates/*/src` outside `pero-platform` holds the text `unsafe_code` or `target_os`, by `grep` over the worktree and by `git grep` over the head, and `workspace::case_81_only_the_platform_crate_may_name_unsafe_code_and_target_os` passes in both runs of the check, with the sources of both tasks present. Nothing under `crates/` is untracked, and the only ignored paths there are the build output and the modules of the dashboard, outside every `src`.

6. **The runs.** The table below. Everything is green, and the count is the one the developer reports: 41 test results, 1,212 passed, 0 failed, 0 ignored. The count agrees with the two earlier records. From the log of integration 1 (1,143 on main 657cad7) the difference is `wrapper_run` with 22 tests and the unit tests of `pero-wrapper`, 53 where 6 were; every other test binary has the same number as then, so the merge lost no test. From the 1,001 that task 120 records for main: less the one stub test of `crates/pero-workflow/src/lib.rs` that this task replaces, plus 16 and 196.

7. **Backlog.** The ten P3 findings of code review 1 and the one of integration 1 stay as they are. Nothing new.

## What was run

On the unchanged tree at 5c8ae49, on macOS (aarch64), each `cargo` and check command under `timeout`, the output under `target/cr2-100/`. No run came near its limit. Tests that start processes ran only inside `scripts/check.sh`, unchanged.

| Check | Result |
| --- | --- |
| `scripts/check.sh`, first run (05:07:24Z to 05:07:33Z, the build of the developer was up to date) | exit 0, “all checks passed”: 41 test results, 1,212 passed, 0 failed, 0 ignored |
| `cargo clean --locked -p pero-workflow -p pero-acceptance`, for the host and for the Linux target, then `scripts/check.sh` again (05:10:15Z to 05:10:35Z) | `pero-workflow`, `pero-acceptance` and `pero` were linted and compiled anew; exit 0, 41 test results, 1,212 passed, 0 failed, 0 ignored, the same number for every test binary as in the first run |
| `cargo test -p pero-acceptance --test workflow_parse --locked` | 196 passed, 0 failed |
| `cargo test -p pero-workflow --locked` | 16 passed, 0 failed |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`, before and after the clean | exit 0, no warning, both times; the second run checked the three crates anew |
| `cargo build --workspace --locked` | exit 0; `git status --porcelain` empty |
| `cargo metadata --locked --format-version 1` | exit 0 |
| `cargo metadata --offline --format-version 1`, without `--locked` | exit 0; `Cargo.lock` keeps the hash 4cd0f15 |
| `git show --remerge-diff 3d28b66`, `git show -c 3d28b66` | point 1 |
| The freeze checks | point 4 |
| `git merge-tree --write-tree HEAD 3c43189` | exit 0, no conflict (section “Main moved during this review”) |
| `pgrep -fl pero` after each batch | nothing of this worktree. At the end the only matches were the shell and the compiler of another session in `.worktrees/111-state-workflows`, which I left alone |

No signal was sent by me, and no `kill`, `pkill` or `killall` was run. No mutant was made.

## Findings

None in this iteration.

## Not verified

- `scripts/check.sh` on the branch merged with main 3c43189; see the first section.
- Nothing ran on Linux; only the linter ran for the Linux target. The first Linux run is the check of the pull request.
- The probes of review 1 (the edge inputs, the generated and random inputs, the stack, the mutation pass) were not repeated: the crate, its manifest, the versions of its libraries in the lock and their features are the same.

## For the main session

- The branch is one commit of main behind again: it holds 353f3be, and main is 3c43189. A trial merge is clean. The freeze check before the merge reads as intended only on a branch that holds the main it is compared with; with today’s `origin/main` its two-dot form and the comparison of the lock show the change of 131, not a change of this branch.
- Nothing else blocks the task.

## Leftovers

Nothing is running. The tree is clean apart from this file and a section of `notes.md`, both committed.

The scratch files of this review are in `/Users/otiun/Projects/20k_experiment/pero/.worktrees/100-workflow-parse/target/cr2-100/`, 44 files and under 1 MB, ignored by git. Every file is directly in that folder:

- the outputs of the runs: `check.log`, `check.start`, `check.exit`, `check-2.log`, `check-2.start`, `check-2.exit`, `clean-p.log`, `wp.log`, `wp.exit`, `unit.log`, `unit.exit`, `clippy-linux.log`, `clippy-linux.exit`, `clippy-linux-2.log`, `clippy-linux-2.start`, `clippy-linux-2.exit`, `build.log`, `build.exit`, `metadata.err`, `metadata.exit`, `metadata-unlocked.err`;
- the comparisons of the merge: `diff-p1.txt`, `diff-p2.txt`, `main-change.txt`, `since-ae.txt`, `main-657-353.txt`, `m131.txt`, `b100.txt`, `acc-deps.txt`;
- the four versions of the open questions: `oq-head.md`, `oq-main.md`, `oq-ae.md`, `oq-base.md`;
- the freeze comparisons: `freeze-branch.diff`, `freeze-main.diff`, `freeze-branch.lines`, `freeze-main353.lines`, `a.tmp`, `b.tmp`;
- the test counts and the trees: `per-binary-int1.txt`, `per-binary-cr2.txt`, `per-binary-cr2-2.txt`, `tree-workflow.txt`, `tree-wrapper.txt`.

The folder goes with `cargo clean` in the worktree or with the worktree; only `rm` could remove it alone. `cargo clean -p` removed the build output of `pero-workflow` and `pero-acceptance` (about 1.8 GiB), and the second run of the check built it again. The scratch folders of the earlier steps under `target/` are untouched.

The trial merge left its result as objects that no branch names in the object store of the repository: the tree 5639f9506ae2e579ca81de62869f6975ba7068e8 with its new subtrees and the two merged files. They change nothing, and `git gc` drops them in time.
