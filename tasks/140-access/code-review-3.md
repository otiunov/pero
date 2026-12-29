Verdict: approved

# 140-access: code review 3

Reviewed: the merge of main into the branch, commit 94f100f (parents b3c45ce and ffcec34), and 3996df5 (the notes of development iteration 3), as `git show --cc 94f100f`, `git show --remerge-diff 94f100f`, `git diff b3c45ce 94f100f`, `git diff ffcec34 94f100f` and `git diff origin/main...HEAD`. Main is ffcec34, and the branch holds it: `git merge-base origin/main HEAD` is ffcec34. This round reviews the merge and nothing else. The code of `pero-access` was not read again, because it is the same, byte for byte, as at code review 2; no mutation pass.

No finding of level P0, P1 or P2 is open. One new finding of level P3 (F10), on `docs/open-questions.md`, for the backlog.

## The findings of the earlier reviews

| Finding | Level | State |
| --- | --- | --- |
| F1, F2 | P2 | Closed in code review 2, and still closed: `git diff --quiet 25d878e 3996df5 -- crates/pero-access` ends with 0, so the unit tests that closed them are the ones that were reviewed |
| F5, F7 | P3 | Closed in code review 2 |
| F3, F4, F6, F8, F9 | P3 | Unchanged; see `code-review-1.md` and `code-review-2.md`. Backlog |

## Findings

### P3, for the backlog

**F10. The union merge of `docs/open-questions.md` put the section `140-access` in front of the section of 132 and left no empty line between them; the notes do not mention this file.**
`docs/open-questions.md`, lines 397 to 419; specification, section 13 (“`docs/open-questions.md`: the section `140-access`, which is the last section of the file”); `tasks/140-access/notes.md`, “The merge”; `.gitattributes` (`docs/open-questions.md merge=union`).
Both sides append a section to the end of this file, and each begins with an empty line. The driver of `.gitattributes` merged the file without a conflict, kept one of the two empty lines, and wrote the lines of the branch first. So the section `140-access` stands between `131-config-spaces` and `132-config-secrets` and is no longer the last one, and the heading `## 132-config-secrets` (line 419) follows the last line of the section 140 (line 418) directly. The file has 446 lines, not 395 + 23 + 29 = 447. Nothing is lost and nothing is invented: against main the file differs by 22 added lines, all of the section `140-access`, and by no removed line, and a heading needs no empty line in front of it to be read as a heading. It is also no hand-made resolution: `git show --remerge-diff 94f100f` shows no difference for this file, and nine headings of main are in the same state already (015, 012, 011, 020, 120, 130, 110, 150, 131). What is missing is one empty line in front of line 419, and one sentence in the notes that the file was merged by the driver. For the backlog; a task that tidies the file would add the ten empty lines together.

## What was checked

### 1. The merge commit and its two resolutions

- **Two conflicts, both resolved as the specification says.** `git show --remerge-diff 94f100f` names two files with a conflict, `Cargo.lock` and `tests/acceptance/Cargo.toml`, and no other difference from the automatic merge. In both the side of the branch had `pero-access` right behind `jsonschema` and the side of main had `log` there; the resolution keeps both, `log` first. That is the last sentence of section 13 of the specification: “the task that is published second keeps both lines, in the order of the alphabet, which is the order Cargo writes”. The line `"pero-access",` is still between `"jsonschema",` and `"pero-api",`, as W1 and test case 60 have it.
- **`tests/acceptance/Cargo.toml`.** `git diff origin/main -- tests/acceptance/Cargo.toml` shows one added line, `pero-access = { workspace = true }`, between `log` and `pero-config`, and nothing else. The twelve names under `[dev-dependencies]` are in the order of the alphabet.
- **`Cargo.lock`.** `git diff origin/main -- Cargo.lock` shows seven added lines and no removed one: `"pero-access",` in the entry of `pero-acceptance`, between `"log",` and `"pero-api",`, and the list of the entry of `pero-access` (`dependencies = [`, `"pero-contracts"`, `"pero-platform"`, `"thiserror"`, `"tokio"`, `]`). 155 packages on main and 155 here; the entry of `pero-acceptance` has 18 dependencies and none twice.
- **The line written by hand is the line Cargo writes.** `cargo metadata --offline --format-version 1`, without `--locked`, so that Cargo was free to rewrite the lock: exit code 0, and `Cargo.lock` is the same blob before and after (aeafdb0, the one of HEAD); `git status --porcelain` stayed empty. With `--locked`: exit code 0.
- **Nothing of main is lost.** `git diff --stat origin/main 3996df5`: 32 files, 6 203 added lines, no removed line. `git diff ffcec34 94f100f` has the line `log` of 132 as context in both files.
- **Nothing is added that neither side had.** Every path of the three trees was compared (`target/cr3-140/tree-*.tsv`): 509 files in the merge, each of them in a parent, no file of a parent missing. Three files were changed on both sides, the two above and `docs/open-questions.md` (F10). For every other file the blob of the merge is the one of the side that changed it: the 20 files of 132 are those of ffcec34 (`git diff --stat ffcec34 3996df5 -- crates/pero-config tasks/132-config-secrets tests/acceptance/tests/config_secrets` prints nothing), and the files of 140 are those of b3c45ce.
- **No marker and no stray space.** `git diff --check origin/main HEAD` on the three files ends with 0; no line of a conflict marker in them; both resolved files end with a line feed.
- **The commits.** `Merge origin/main into task/140-access` and `Record development iteration 3 of 140-access`: one line each, no body, no co-author line. 3996df5 changes `tasks/140-access/notes.md` only, by 28 added lines.

### 2. No file of the task changed

- `git diff b3c45ce 3996df5 -- crates/pero-access` prints nothing; the same against 25d878e, the head of code review 2.
- The freeze: `git diff --exit-code 8af5a85e9bec2097890a5268380aac86bffb815c HEAD -- tests/acceptance/tests/access/` prints nothing and ends with 0; the folder holds 13 files.
- `git diff --name-status origin/main...HEAD -- tests/acceptance/` lists 14 lines: `M tests/acceptance/Cargo.toml` and the thirteen added files of `tests/acceptance/tests/access/`.
- Outside `crates/pero-access/`, `tasks/140-access/` and `tests/acceptance/tests/access/` the branch differs from main in `Cargo.lock`, `docs/open-questions.md` and `tests/acceptance/Cargo.toml`, all three paths of section 13 of the specification (test case 60, W2).

### 3. What came with main, and what 140 relies on

- **No dependency in either direction**, from the manifests and from the resolved graph of `cargo metadata`: `pero-access` depends on `pero-contracts`, `pero-platform`, `thiserror` and `tokio` (test case 58); `pero-config` on `jiff`, `pero-contracts`, `serde`, `thiserror`, `toml` and, for its tests, `tempfile`. Neither reaches the other, also not through a third crate. The only crate that names either is `pero-acceptance`, under `[dev-dependencies]` (test case 59). The binary `pero` does not reach `pero-access` (W3).
- **132 changed nothing that 140 builds on.** Outside its own three folders, 132 changed one line of `Cargo.lock`, one line of `tests/acceptance/Cargo.toml` and its section of `docs/open-questions.md`. It did not change the root `Cargo.toml`, `clippy.toml`, `rust-toolchain.toml`, `scripts/`, `.gitattributes`, `CLAUDE.md`, `crates/pero-contracts`, `crates/pero-platform` or the harness in `tests/acceptance/src`.
- **No shared code between the two test targets.** No file of `crates/pero-access` or `tests/acceptance/tests/access/` names `pero_config`, and no file of `crates/pero-config` or `tests/acceptance/tests/config_secrets/` names `pero_access`.
- **No shared subject.** What 132 changed in `spaces.rs` is the key `secrets_file` of a space file and the check of its path; its two new files are the reader of an env file and the secret provider. None of it reads or writes a grant, a level or an identity. The command `secret_names`, for which 132 supplies the names, is a command of `pero-contracts` (016), which 132 did not change, and `admit` of 140 takes any `Command` of the contracts, so nothing about it changed for the guard. The comment of `crates/pero-config/src/lib.rs` still leaves “the access to a space and the administrators” to task 133.
- **Nothing in the merged result needs a second look**, apart from the empty line of F10.

### 4. The notes of development iteration 3

Every statement of the section was reproduced: two conflicts, the two differences from main, the two `cargo` commands on the lock, and the numbers 12, 56, 64 and 1 640. The section does not mention `docs/open-questions.md` (F10).

## The runs

All on macOS, each under a time limit, the output in `target/cr3-140/`. No run reached its limit.

- `scripts/check.sh`, whole, once, on the tree as it is (head 3996df5, clean): exit code 0, “all checks passed”, 46 result lines, 1 640 tests passed, none failed, none ignored. In it: the unit tests of `pero-access` 12, the target `access` 56, the target `config_secrets` 64. 1 640 − 12 − 56 = 1 572, the number that the papers of 132 record for main in 45 result lines; the target `access` is the 46th line. The numbers per target are those of the developer’s run (`target/dev3-140/check.txt`), line for line.
- `cargo build --workspace --locked`: exit code 0.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit code 0, no warning.
- **These three were answered from the build that the developer made on the same tree**: the check took 9 s and its log has no `Compiling` and no `Checking` line. The tests themselves ran. So the tree was built once more from nothing, in a scratch target folder of its own (`CARGO_TARGET_DIR=target/cr3-140/tgt`), with `--locked` everywhere:
  - `cargo clippy --workspace --all-targets -- -D warnings`: exit code 0, no warning, every crate of the workspace checked, `pero-config`, `pero-access` and `pero-acceptance` among them.
  - The same with `--target x86_64-unknown-linux-gnu`: exit code 0, no warning.
  - `cargo test -p pero-access`: `pero-access` compiled, 12 passed.
  - `cargo test -p pero-acceptance --test access --test config_secrets`: `pero-config`, `pero-access` and `pero-acceptance` compiled, 56 and 64 passed.
- `cargo metadata --offline --format-version 1`, without and with `--locked`: exit code 0 both times, the lock unchanged (section 1).

Not run: anything on Linux. The linter was run for the Linux target, which compiles and links nothing; the check of the pull request is the first run there, as code review 1 says.

## Left behind

- The tree is clean apart from this commit: `git status --porcelain` prints nothing. No tracked file was changed at any time.
- No process is left: `pgrep -fl 'pero_access-'`, narrowed to this worktree, finds nothing. No signal was sent, `rm` was not run, nothing was pushed.
- The scratch target folder `target/cr3-140/tgt` (9 503 files, 1.7 GiB of build output of this review) was removed with `cargo clean --target-dir`, the command that “Cleanup” of `CLAUDE.md` names for build output. Nothing else was deleted.
- `target/debug/` and `target/x86_64-unknown-linux-gnu/` hold the build of the developer, which Cargo found up to date.
- Scratch, all under `/Users/otiun/Projects/20k_experiment/pero/.worktrees/140-access/target/cr3-140/` (2.2 MB), which git ignores and `cargo clean` at the root of the worktree removes with the build output:
  - `check.log` with `check.start`, `check.end`, `check.exit`, `check.head` and `check.status-before`; `check-counts.tsv` and `dev3-counts.tsv`, the numbers per target of this run and of the developer’s.
  - `build.log`, `clippy-linux.log`, each with its `.exit` file.
  - `scratch-clippy.log`, `scratch-clippy-linux.log`, `scratch-unit.log`, `scratch-acceptance.log`, with their `.exit`, `.start` and `.end` files, and `scratch2.start`, `scratch2.end`.
  - `metadata.json`, `metadata-locked.json` with their `.err` files, `lock.before`, `lock.after`, `acc-deps.txt`, `devdeps.txt`.
  - `tree-base.tsv`, `tree-140.tsv`, `tree-main.tsv`, `tree-merge.tsv`, and four diffs of `docs/open-questions.md`, `oq-*.diff`.
- The scratch folders of the earlier steps under `target/` were read (`dev3-140/check.txt`) and not changed.
