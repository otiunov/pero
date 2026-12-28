Verdict: approved

# 014-platform: code review 2

Reviewed at commit 9b981a5, as the local diff between main and the task branch (`git diff origin/main...HEAD`) in the task worktree; `main` and `origin/main` are both 4fe2eb6. The branch is not pushed and has no pull request.

The scope is what changed since code review 1 and integration 1 (1b969ce): the merge of main with task 011-contracts-workflow (merge commit 724d6ee) and the developer’s account of it (9b981a5, `notes.md` only). The crate was not reviewed again: it is byte for byte the code that code review 1 read.

The merge is correct and the task still meets its specification on the new main. No P0, P1 or P2 finding is open. Two new P3 findings are listed for the backlog, next to the four of code review 1.

| Level | Count |
| --- | --- |
| P0 | 0 |
| P1 | 0 |
| P2 | 0 |
| P3 | 2 new, 4 carried over |

Lint for `x86_64-unknown-linux-gnu`: `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` exited with 0 (W5, test case 83).

## Earlier findings

Code review 1 had no P0, P1 or P2 finding, and integration 1 had no finding, so nothing had to be closed. The four P3 findings of code review 1 are open as they were, because the code did not change; they are listed again under “Findings”.

## What the merge changed

The merge commit 724d6ee has the parents 1b969ce (the branch) and 4fe2eb6 (main). Their common ancestor is 5e4c55b.

- **Only `Cargo.lock` was resolved by hand.** I replayed the merge in memory with `git merge-tree --write-tree 1b969ce 4fe2eb6`, which touches no working tree. It reports one conflict, `Cargo.lock`, and two automatic merges, `docs/open-questions.md` and `tests/acceptance/Cargo.toml`. The tree of the replay and the tree of 724d6ee differ in `Cargo.lock` and in no other file.
- **The crate is unchanged.** `git diff 1b969ce HEAD -- crates/pero-platform` is empty, and so is the same diff against 53fd411, the commit that code review 1 read.
- **All of main is in the branch.** `git diff --name-status 4fe2eb6 724d6ee` lists only what this task adds and the five shared files it changes: no other file of main is missing or changed, the crate `pero-contracts`, the folder `tasks/011-contracts-workflow/` and the tests of `contracts_workflow` included.
- **9b981a5** appends 45 lines to `tasks/014-platform/notes.md`, the section “Development, iteration 2”, and changes nothing else.

The four files the main session named:

| File | Changed since 5e4c55b by | Result |
| --- | --- | --- |
| Root `Cargo.toml` | The branch only | The file of the branch, unchanged. Against main it holds the two lines of section 3.1, each in its alphabetical place, and nothing else (W1) |
| `CLAUDE.md` | The branch only | The file of the branch, unchanged. Against main it holds the row of section 3.2, after the row of `pero-contracts`, and nothing else (W1) |
| `tests/acceptance/Cargo.toml` | Both | The line of main, `jsonschema = { workspace = true }`, and the three lines of section 3.3. Each is there once, and the list is in alphabetical order. Section 10 expected a conflict here; git merged the two additions by itself, because one unchanged line lies between them |
| `docs/open-questions.md` | Both | Merged by the `merge=union` rule of `.gitattributes`. The section of 014 (20 lines) and the section of 011 (27 lines) are both whole and equal to their sides, no line of either side is missing and none is there twice. One blank line was lost: finding 1 |

No other crate under `crates/`, and none of `scripts/`, `.github/`, `.claude/`, `clippy.toml`, `rust-toolchain.toml`, `.gitattributes`, `docs/concept.md`, `docs/later.md` and `docs/kickoff.md`, differs from main.

## The lock file

The three files were read with a TOML parser and compared package by package; a package is a pair of name and version.

| File | Packages |
| --- | --- |
| origin/main (4fe2eb6) | 124 |
| The branch before the merge (1b969ce) | 87 |
| The merged file | 134 |

- **Against main, nothing was taken away or changed.** All 124 packages of main are in the merged file with the same version, source and checksum. Ten were added: `errno 0.3.15`, `fastrand 2.5.0`, `linux-raw-sys 0.12.1`, `pero-platform 0.1.0`, `rustix 1.1.7`, `tempfile 3.27.0`, `tokio-macros 2.7.2`, `windows-link 0.101.0`, `windows-sys 0.61.2` and `windows-sys 0.101.0`. The text of the file gained 98 lines and changed one. The gained lines are the ten entries, three dependencies of `pero-acceptance` (`pero-platform`, `tempfile`, `tokio`: section 3.3) and one dependency of `tokio` (`tokio-macros`). The changed line is in `parking_lot_core`: `"windows-link"` became `"windows-link 0.2.1"`, the same version as before, which Cargo now has to name because the file holds two.
- **Against 1b969ce, no version changed.** All 87 packages of the branch are in the merged file with the same version, source and checksum. Each of the ten packages above is entry for entry what the branch had: the same checksum and the same dependencies, compared by the version each one resolves to. The 47 packages that are new to the branch are all packages of main. Three kinds of entries differ in their dependency lines: seven entries name `syn 3.0.11` where they said `syn`, the same version; `hashbrown 0.17.2` has the three dependencies it has on main; `pero-acceptance` has `jsonschema`.
- **The file is whole.** No package comes from neither side. No dependency names a package that is missing or that could mean two versions. All files have the format version 4. No conflict marker is left.
- **Cargo makes the same file again.** In a scratch copy of the tree of HEAD under `target/`, with the lock file of main put in its place, `cargo metadata --offline --format-version 1` printed “Locking 9 packages” with the nine `Adding` lines of the developer’s log, and left a `Cargo.lock` that equals the committed one byte for byte. So the committed file is main’s file plus what Cargo adds, with no edit by hand.
- **`cargo build --workspace --locked`** exited with 0, from nothing, in a target folder of its own. Its output holds the word “unused” 0 times (W4, test case 81).
- **Section 3.1 and test case 79 hold on the new main.** What the lock file gains over main is the new crate, `tokio-macros`, `tempfile` and what `tempfile` needs: `fastrand`, `rustix`, `errno`, `linux-raw-sys`, the two versions of `windows-sys` and `windows-link 0.101.0`. Tokio, `pin-project-lite`, `once_cell` and `bitflags`, which the branch had added before, are now on main with the same versions.

The developer’s account in `notes.md` is right in what it concludes: main’s file taken, nine registry packages and the workspace member added by Cargo, no version changed. Its numbers and two of its sentences are not exact: finding 2.

## What was run

On the machine of the loop: macOS on Apple silicon, toolchain 1.101.0, the Linux target installed. Nothing ran on Linux. Every command of the table ran under `timeout 600`, the ten test runs under `timeout 120` each, and the replay of the lock file under `timeout 300`; none came near its limit. The logs are in `target/review-014-2/`.

| Command | Result |
| --- | --- |
| `scripts/check.sh` | Exit 0, `all checks passed`. Acceptance tests: `contracts_foundation` 92 passed, `contracts_workflow` 74 passed, `platform` 64 passed. Unit tests: `pero-platform` 31 passed, `pero-contracts` 80 passed. The output holds “unused” 0 times |
| The lint for Linux (W5), in the target folder of the worktree | Exit 0, in 0.28 s, from the cache of the developer’s run |
| The lint for Linux (W5), from nothing, in a target folder of its own | Exit 0. 115 crates were compiled or checked. It left metadata for the crate, for its unit tests and for the three acceptance test targets, `platform` included |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, from nothing, in the same folder | Exit 0. The lint step of `scripts/check.sh` above had also come from the cache |
| `cargo build --workspace --locked`, from nothing, in the same folder | Exit 0, “unused” 0 times |
| `cargo test --locked -p pero-acceptance --test platform`, ten times in a row | 64 passed each time, in 0.32 to 0.36 s. No slow run. No `sleep 30` was left behind |
| `cargo test --workspace --locked`, once more at the end | Exit 0, the same counts. Run to show that the scratch copy under `target/` disturbs no test |

## The signal code

No mutant, no probe and no scratch program was built or run in this iteration, and nothing of mine calls `send_signal`. Before the first test ran I read `signal.rs` and the lines of `sys/mod.rs` from `KillAnswer` to the end of `kill`, and confirmed that the crate and the twelve test files equal the reviewed commits. The refusal SG3 is in place twice, as code review 1 describes: `send_signal` refuses an id of 1 or less before anything else, `kill_argument` gives no number for such an id, and `kill` checks the number once more against -1 to 1. `libc::kill` is called in one place of the workspace, and the code that main brought holds no `unsafe`, does not use `libc` and starts no process. Only the committed tests ran. In the scratch copy only `cargo metadata` ran, which compiles nothing.

## The frozen acceptance tests

- `git diff --exit-code 22cb969e26f6a25aadc5a3a83523c59e3304b4a2 HEAD -- tests/acceptance/tests/platform/` exits with 0: the twelve files are unchanged.
- `tests/acceptance/Cargo.toml` differs from 22cb969 by one added line, `jsonschema = { workspace = true }`, which is the line of task 011 on main.
- Against main the branch changes 13 files under `tests/acceptance/`: `Cargo.toml` and the twelve files of `tests/platform/`. The tests of `contracts_foundation` and of `contracts_workflow` and `tests/acceptance/src/` equal main.

## Findings

### P3, new

**1. The merge lost the blank line before the heading of 011.**
`docs/open-questions.md:68` to 69. Specification, section 10 (the file is one this task may touch; “the lines of both sides are then kept”); `CLAUDE.md`, “Source of truth”.
Both sides appended a blank line and a section at the end of the file. The union merge kept the blank line once, so `## 011-contracts-workflow` stands directly under the last line of the 014 section, where every other section has a blank line before its heading. No text is lost and the heading is still shown as one. The cause is the `merge=union` rule in `.gitattributes`, so the same will happen to the next two branches that each append a section; that file belongs to the main session.

**2. The account of the lock file in `notes.md` is not exact.**
`tasks/014-platform/notes.md:345` to 350, “The lock file, compared”. `CLAUDE.md`, “Process”: the developer writes what was done in `notes.md`.
The three counts are one too high each: the lists they were counted from, `target/lock-main.txt`, `lock-old.txt` and `lock-new.txt`, start with a line for the format version of the file. The files hold 124, 87 and 134 packages, not 125, 88 and 135; the differences, 10 and 47, are right. The two bullets say that the only lines which differ in an entry that was already there are the naming of one of two versions. Against main, `tokio` also gained `tokio-macros` and `pero-acceptance` gained three dependencies; against 1b969ce, `hashbrown 0.17.2` also gained the three dependencies it has on main and `pero-acceptance` gained `jsonschema`. None of this changes a version, and the two conclusions of the section hold.

### P3, carried over from code review 1

Open and unchanged, because the code is unchanged. The text of each is in `code-review-1.md`.

1. Two functions carry the `allow` for the system time and the timer, and two places say three (`crates/pero-platform/src/clock.rs:4`; rule L4).
2. No test reaches the growth of the group list (`crates/pero-platform/src/sys/mod.rs:285` to 328; statement US3).
3. Two clones of a test clock on two threads can store their reads in the other order (`crates/pero-platform/src/clock.rs:112` to 120; statements FC3 and FC4).
4. A boot id file that is not UTF-8 gives `Read`, not `Malformed` (`crates/pero-platform/src/sys/procfs.rs:26` to 30; statement PS8).

## Not findings

- In `docs/open-questions.md` the section of 014 now stands before the section of 011. The order of the sections carries no meaning.
- The merge commit has git’s own subject line, and its body keeps the two comment lines that name the conflict.
- The developer’s `cargo metadata` read the index of crates.io, and Cargo chose the highest versions that fit. They are the versions the branch already had; the replay without the network gives the same file.

## For the main session

The freeze check of “Tests” in `CLAUDE.md`, run against 22cb969 over the 13 files that `notes.md` lists under “Files to freeze”, now reports one difference: the line `jsonschema = { workspace = true }` in `tests/acceptance/Cargo.toml`. It came from main with task 011 and not from a session of this task. Over the twelve files of `tests/acceptance/tests/platform/` the check is empty.

## Scratch files

- `target/review-014-2/` in the task worktree, 2.7 MB: the logs of every run above, the lock files of the four commits, the script `compare_locks.py` and its output, the four versions of `docs/open-questions.md`, and the scratch copy `ws/` of the tree of HEAD in which Cargo completed the lock file of main. It is under `target/`, ignored by git, and goes with the next `cargo clean` in the worktree.
- `target/review-014-2-tree-head.txt`, 1 KB: a list of the twelve test files, written by a redirect that I mistyped. It goes the same way.
- The build output of the runs from nothing, 524 MB in `target/review-014-2/tgt/`, was removed with `cargo clean --target-dir`.
- `git merge-tree` wrote the objects of the replayed merge into the object store of the repository. No branch names them, no working tree holds them, and git removes such objects by itself.
- The worktree itself was never changed: `git status` is clean apart from this file and the lines added to `notes.md`.
- Left in the system temp directory, where they can only be removed with `rm`: two small files in which the tooling kept the output of my two background commands. Their paths are in `notes.md`, under “Code review 2”.
