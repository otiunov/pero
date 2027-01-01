# 037-platform-mode-slash-macos-26: notes

## Design, iteration 1

The designer wrote `spec.md`, `test-cases.md`, this file and the section `## 037-platform-mode-slash-macos-26` of `docs/open-questions.md`. No production code and no test was written. Nothing was pushed and no workflow was started.

### In short

- `set_socket_mode` of 018 is exposed on macOS, by reading: for a path that ends in `/` behind a link to a socket, its look can name the socket, and the function then changes the socket and answers `Ok`. Seen in the run of 035 for a link to a regular file only; for a socket no run counted anything. Level P1; no code of the product calls the function.
- The remedy is the rule of 035 in `src/mode.rs`, for both systems: a path that asks for a folder gets one question and never the part that changes a mode. `src/sys/` is not touched.
- `write_atomic` of 014 has the same exposure by reading, through its rename. Its fix is three lines and is part of the design; the specification says how the part is taken out if the reviewer rules so.
- No frozen line changes. One new target, `platform_mode_slash`, with six tests.
- 26 cases: 6 acceptance, 6 unit, 7 of the code review, 5 commands, 2 integration.

### What was read

- `tasks/035-platform-open-slash-macos-26/`: `spec.md`, `design-review-1.md` (ruling 5, ruling 6, finding 3), `code-review-1.md` (findings 1 to 5), `test-cases.md`.
- `tasks/018-platform-mode-nofollow/`: `spec.md` (sections 4 to 6, 7, 9, 13, 14) and `test-cases.md` (the cases 14 to 25 and 50, the coverage table).
- `tasks/014-platform/`: the statements AW1 to AW11 and W5, the cases 61 to 70, 77 and 84. `tasks/135-config-secrets-open/`: O10, R6, T7, W5, case 38.
- The code at main 07828a7: `crates/pero-platform/src/mode.rs`, `fs.rs`, `open.rs`, `walk.rs`, `clock.rs`, `lib.rs`, `sys/mod.rs`, `sys/macos.rs`, `sys/linux.rs`, `sys/proc_fd.rs`; `crates/pero-api/src/server/socket.rs`; `crates/pero-wrapper/src/newfile.rs`; the callers of `write_atomic` in `crates/pero-state/src/file/io.rs` and `crates/pero/src/store.rs`; the frozen targets `platform_mode` and `platform` (`atomic_write.rs`).
- `docs/concept.md`, “Platforms” and the parts on the socket; `CLAUDE.md`.
- The board, on the branch `board`, for the rows 029, 033, 036, 037, 126, 138, 164, 232 and 300.
- The log of run 53061345296 of `check-macos`, which the main session had copied to `target/design1-037/logs/`. The lines that the specification quotes (H1 to H4) were read from it.

### The prototype

A scratch copy of the tree at 07828a7, under `target/design1-037/tree/`, with a build folder of its own. It is not committed. It holds:

- `crates/pero-platform/src/mode.rs` with `set_with` and `folder_answer` as section 7.3 of the specification has them, the comments of 7.4, and five unit tests that hold the rows of the unit cases 7 to 11.
- `crates/pero-platform/src/open.rs` with the two `pub(crate)` and the comment (5).
- `crates/pero-platform/src/fs.rs` with the check of 7.3, the comments (6), and one unit test for unit case 12.
- `tests/acceptance/tests/platform_mode_slash/main.rs`: one file with the six cases and one scratch probe, which prints what `rename` and `symlink_metadata` answer for every base and tail.
- A stand-in for the fault, read from the environment variable `PERO_SCRATCH_FAULT`: for a path whose bytes end in `/`, and whose text without those slashes names a symbolic link, the question of `set_socket_mode`, the look of `sys/macos.rs`, the open of `sys/linux.rs` and the rename of `fs.rs` are answered as for what the link leads to. And a switch, `PERO_SCRATCH_NO_RULE`, that takes the rule out of `set_with` and of `write_atomic`.

### What was run, and what it showed

Every `cargo` command ran inside the scratch copy, with its output written to a file under `target/design1-037/out/`. The Mac is macOS 27.3.1 (build 26C91), arm64, an ordinary user. Linux is `ubuntu:26.04` in a container of the loop, arm64, kernel 7.0.12-linuxkit, 12 processors, rustc 1.101.0, an ordinary user with the id 1001, the temporary folders on the ext4 volume, three runs.

| Where | What | Result |
| --- | --- | --- |
| Mac | `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone, before anything else | 1 passed |
| Mac | `cargo test -p pero-platform --lib`, the rule in place | 127 passed, the prototype tests among them |
| Mac | `cargo test -p pero-acceptance --test platform_mode_slash -- --nocapture --test-threads=1`, the rule in place | 7 passed (six cases and the probe). Case 1: every question `200 NotADirectory`, the rename `200 NotADirectory`, in each staging. Case 5: `200 refused by the system, 0 refused by the function` for every call of every staging |
| Mac | The frozen targets `platform`, `platform_mode`, `platform_open`, `platform_open_slash`, `platform_walk`, the rule in place | 64, 27, 31, 6 and 24 passed |
| Mac | `cargo clippy -p pero-platform --all-targets -- -D warnings`; `cargo doc -p pero-platform --no-deps` with `RUSTDOCFLAGS="-D warnings"` | Both clean, with the comment texts of 7.4 |
| Mac | `cargo test -p pero-state -p pero-wrapper -p pero` | 151, 146 and 33 passed |
| Mac | The rule taken out, no stand-in: `platform_mode` and the prototype target | `platform_mode` 27 passed. The cases 1 to 5 passed with the same lines as with the rule. Case 6 failed: `write_atomic(t/f/)` is `Rename` with the number 20 |
| Mac | The rule taken out, no stand-in: the unit tests of `mode` and `fs` | 13 passed, 3 failed: the test of unit case 8 (a) with `left: Some(20)`, `right: None`; the test of unit case 8 (b) because the question was asked 0 times; the test of unit case 12 with `Rename` |
| Mac | The stand-in, the rule taken out | `platform_mode`: 26 passed, 1 failed, `case 15: call(t/ls/, 0o600): expected Io, got Ok(())`. The prototype target: case 2 failed with `call(t/ls/, 0o600): expected Io with the kind NotADirectory, got Ok(())`, case 5 with `case 5, staging plain, round 1: call(ls/): the socket has the mode 0600 after Ok(())`, case 6 with `Rename` |
| Mac | The stand-in, the rule in place | `platform_mode` 27 passed; the prototype target passed. Case 5: `call(ls/): 0 refused by the system, 200 refused by the function; call(ls/.): 200 refused by the system, 0 refused by the function; call(s/): 200 refused by the system, 0 refused by the function`, in each staging. The unit tests of `mode`, `fs` and `open` passed |
| Linux | The unit tests of `mode`, `fs` and `open`, the rule in place | 25 passed |
| Linux | `platform_mode` and the prototype target, the rule in place; `platform` | 27, 7 and 64 passed; the counts of the cases 1 and 5 as on the Mac |
| Linux | The stand-in, the rule taken out | Case 15 of `platform_mode` failed with `expected Io, got Ok(())`; the cases 2, 5 and 6 of the prototype target failed |
| Linux | The stand-in, the rule in place | `platform_mode` 27 passed; the prototype target passed, with `call(ls/): 0 refused by the system, 200 refused by the function` |
| Linux | The rule taken out, no stand-in, which is the way of main through `O_PATH` | `platform_mode` 27 passed; the cases 1 to 5 of the prototype target passed with the same lines; case 6 failed with `Rename` and the number 20 |
| Linux | `cargo clippy -p pero-platform --all-targets -- -D warnings` | Clean |

What the probe printed for `std::fs::rename(n, X)`, with `X` a base and a tail:

| Base | macOS 27.3.1 | Linux |
| --- | --- | --- |
| A regular file, a link to one | `ENOTDIR` (20) for every tail | `ENOTDIR` (20) for every tail |
| A folder, a link to one | `EISDIR` (21) for `/` and `//`; `EINVAL` (22) for `/.`, `/./`, `/..` | `ENOTDIR` (20) for `/` and `//`; `EBUSY` (16) for `/.`, `/./`, `/..` |
| A link that leads nowhere, a missing name | `ENOENT` (2) for every tail | `ENOTDIR` (20) for `/` and `//`; `ENOENT` (2) for `/.`, `/./`, `/..` |

Never a success, and the names in the folder were unchanged. `std::fs::symlink_metadata(X)` gave, on both systems: `NotADirectory` for a socket, a regular file and a link to either, with every tail; a folder for a folder and a link to one, with every tail; `NotFound` for a link that leads nowhere and for a missing name.

Not run: anything on macOS 26; `scripts/check.sh` as a whole; the lint for the target of the other system from the Mac; the target as the author will write it.

### The old texts of the amendments

Each old text of section 11 of the specification was searched with `grep -n -F` in its file at 07828a7 and stands on exactly one line: the twelve of `tasks/018-platform-mode-nofollow/spec.md` (lines 7, 253, 258, 294, 308, 310, 330, 350, 354, 504, 552, 632), the two of its `test-cases.md` (lines 3 and 213), the two of `tasks/014-platform/spec.md` (lines 3 and 490), the one of its `test-cases.md` (line 3), and the two of `tasks/135-config-secrets-open/spec.md` (lines 11 and 305).

### Where this design and 036 could touch the same lines

036-platform-walk-bound-macos-26 is designed at the same time, in the same crate. This design changes `src/mode.rs`, `src/fs.rs`, and in `src/open.rs` the lines 19 to 21 and 249 of main 07828a7: two visibility words and one comment. It changes nothing under `src/sys/`, nothing of `src/walk.rs`, and no unit test outside `mode::tests` and `fs::tests`. The uncommitted work of 036 was not read. If 036 changes `src/open.rs`, the two can meet only in those lines; its unit case 86 in `sys/mod.rs` can fail in the macOS run of this task until 036 is merged, and section 13 of the specification has the row for it.

### Found beside the task

- `write_result` in `crates/pero-wrapper/src/newfile.rs` is a copy of `write_atomic` with another opener and gives the rename its path as it is. Its caller builds the path from names. The specification leaves it to 126-wrapper-platform-opener and names the one outcome of the macOS run that would make it a task.
- The line of case 1 of `platform_open_slash` in run 53061345296 counts a regular file for `metadata(ls)` in 15, 200 and 200 rounds: the limit of `LastLink::Follow` that 035 wrote down is real on that system. 035 has the row for it; nothing is added here.
- `Listener::bind` of `pero-api` refuses a socket path that ends in `/` by its text, and leaves a path whose last part is `.` or `..` to the bind of the system. Nothing follows for this task; 164 reads it.

### The form of the commands

The role file asks for `cd <worktree> &&` in front of every shell command, and the main session for one simple command per call with git as `git -C`. The session used `git -C <worktree>` for git, file tools with absolute paths, and `cd <scratch copy> && cargo …` with the output written to a file for the builds. The container was started with one `docker run --rm` by the rules of the main session, with two scripts from the scratch folder that delete nothing but their own build folder, with `cargo clean`.

### Safety

- `ls -d ~/.pero` at the start and at the end: no such folder.
- `df -h /System/Volumes/Data` before the builds: 73 GiB and later 65 GiB free.
- No container is left (`docker ps -a` is empty), and no process of the session is left.
- The build folder of the scratch copy was cleared with `cargo clean` (2.4 GiB), and the build folder in the container volume with `cargo clean` after each run.

### Leftovers

Nothing of these can be removed with the commands that `CLAUDE.md` lists; none is tracked by git.

- `target/design1-037/` in the worktree of the task: `logs/` (the log that the main session copied), `tree.tar` and `tree/` (the scratch copy, with its build folder emptied), `out/` (the outputs of the runs), `linux/` (four scripts).
- In the Docker volume `pero-linux-ext4`: the empty folder `design1-037`.
- In the Docker volume `pero-linux-target-137`: the folder `u037`, emptied with `cargo clean`.

## Design review, iteration 1

The review is `design-review-1.md`. This section records only what the review left behind, as the “Cleanup” section of `CLAUDE.md` asks.

### Leftovers

None is tracked by git, and none can be removed with the commands that `CLAUDE.md` lists.

- `target/dr1-037/` in the worktree of the task: `tree.tar` and `tree/` (the scratch copy with the prototype of the review; its build folder was removed with `cargo clean`), and the outputs of the runs `unit-rule.txt`, `unit-norule.txt`, `acc-rule.txt`, `acc-norule.txt` and `doc.txt`.
- No container was started and no Docker volume was written to.

## Acceptance tests

Step 2a, written from `spec.md`, `test-cases.md` and `design-review-1.md` (F2 and the section for the acceptance test author), before development. The implementation files `mode.rs`, `fs.rs` and `open.rs` of `crates/pero-platform/src/` were not read; the interface was taken from section 7.1 of the specification, from `crates/pero-platform/src/lib.rs` and from the definition of the public enum `EntryKind`. The product code in `target/design1-037/` and `target/dr1-037/` was not read; of the first only the two container scripts `linux/outer.sh` and `linux/inner.sh` were read, as a pattern for the container run.

The freeze is the commit `bbe0af4186d9af8ea957f3bf2e19f479979ad017`, “Add the acceptance tests of 037-platform-mode-slash-macos-26”. The commit of this section follows it and changes no file under `tests/acceptance/`.

### Files

All new, all in `tests/acceptance/tests/platform_mode_slash/`. No existing file under `tests/acceptance/` changed: no harness file, no manifest, no frozen target. Cargo finds the target by its folder.

| File | What it holds |
| --- | --- |
| `main.rs` | The rules of Q1 to Q8, the two lines of Q11, and the six tests |
| `support.rs` | The conventions of `test-cases.md`: the temporary folder of Q2, paths joined as bytes, `sock`, `mode`, the expectations, the writer of a line |
| `stagings.rs` | The three stagings of Q7 with the socket `S`, the file `F` and the links `t/ls` and `t/lf` |
| `premise.rs` | Case 1 |
| `fixed.rs` | Cases 2, 3 and 4 |
| `staged.rs` | Case 5 |
| `atomic.rs` | Case 6 |

### Tests

Six tests, one for each acceptance case; the number in the name is the number of the case.

| Test | Case |
| --- | --- |
| `case_1_what_the_system_answers_for_a_slash_behind_a_link_to_a_socket_and_for_a_rename` | 1 |
| `case_2_what_is_not_a_folder_and_is_asked_for_as_a_folder_changes_no_mode` | 2 |
| `case_3_a_folder_is_a_folder_nothing_is_not_found_and_the_mode_is_judged_first` | 3 |
| `case_4_a_socket_whose_name_has_dots_gets_the_mode` | 4 |
| `case_5_a_path_that_asks_for_a_folder_changes_no_mode_under_the_three_stagings` | 5 |
| `case_6_write_atomic_refuses_a_path_that_asks_for_a_folder_and_writes_names_with_dots` | 6 |

Every line that the target writes begins with `platform_mode_slash: case <n>`: the six lines of Q11 and every failure (design review 1, F2). A socket file is made inside the temporary folder of its case only, by a bind whose listener is dropped at once; nothing connects to it. The longest path of a bind is the folder and 7 bytes, with a folder of at most 80 bytes (Q2). Nothing sleeps, reads a clock, starts a thread or a process, or uses the network, and every temporary folder removes itself.

### Before development: what passes and what fails

Against the functions of main 07828a7, on a system that refuses such a path itself, the specification expects the cases 1 to 5 to pass and case 6 to fail with `Rename` (`test-cases.md`, the note under the table of the new target). That is what every run showed, on the Mac and on Linux: `test result: FAILED. 5 passed; 1 failed`, and the one failure was

```text
platform_mode_slash: case 6 (a): write_atomic(t/f/, b"new"): expected NoFileName, got Err(Rename { temp: "<t>/.f.tmp", path: "<t>/f/", source: Os { code: 20, kind: NotADirectory, message: "Not a directory" } })
```

with `<t>` the temporary folder of the run. Case 6 passes once the developer has built N2.

### The lines of the cases 1 and 5

On the Mac (macOS 27.3.1, build 26C91, arm64, rustc 1.101.0, an ordinary user, the temporary folder of the system on APFS), in each of five runs, and on Linux (`ubuntu:26.04` in a container, kernel 7.0.12-linuxkit, aarch64, 12 processors, rustc 1.101.0, the user with the id 1001), in each of three runs on ext4 and two on tmpfs, the six lines were these, word for word, with the same counts in every run:

```text
platform_mode_slash: case 1, staging plain: 200 rounds; symlink_metadata(ls/): 200 NotADirectory, 0 a socket, 0 anything else; symlink_metadata(ls/.): 200 NotADirectory, 0 a socket, 0 anything else; symlink_metadata(s/): 200 NotADirectory, 0 a socket, 0 anything else; rename(n, lf/): 200 NotADirectory, 0 the file behind the link replaced, 0 the link replaced, 0 anything else
platform_mode_slash: case 1, staging mode: 200 rounds; symlink_metadata(ls/): 200 NotADirectory, 0 a socket, 0 anything else; symlink_metadata(ls/.): 200 NotADirectory, 0 a socket, 0 anything else; symlink_metadata(s/): 200 NotADirectory, 0 a socket, 0 anything else; rename(n, lf/): 200 NotADirectory, 0 the file behind the link replaced, 0 the link replaced, 0 anything else
platform_mode_slash: case 1, staging name: 200 rounds; symlink_metadata(ls/): 200 NotADirectory, 0 a socket, 0 anything else; symlink_metadata(ls/.): 200 NotADirectory, 0 a socket, 0 anything else; symlink_metadata(s/): 200 NotADirectory, 0 a socket, 0 anything else; rename(n, lf/): 200 NotADirectory, 0 the file behind the link replaced, 0 the link replaced, 0 anything else
platform_mode_slash: case 5, staging plain: 200 rounds; call(ls/): 200 refused by the system, 0 refused by the function; call(ls/.): 200 refused by the system, 0 refused by the function; call(s/): 200 refused by the system, 0 refused by the function
platform_mode_slash: case 5, staging mode: 200 rounds; call(ls/): 200 refused by the system, 0 refused by the function; call(ls/.): 200 refused by the system, 0 refused by the function; call(s/): 200 refused by the system, 0 refused by the function
platform_mode_slash: case 5, staging name: 200 rounds; call(ls/): 200 refused by the system, 0 refused by the function; call(ls/.): 200 refused by the system, 0 refused by the function; call(s/): 200 refused by the system, 0 refused by the function
```

These say what macOS 27 and Linux answer and nothing about the system of the runner. The lines of the two cases come mixed when the test runner runs them beside each other. With `--test-threads=1` the test runner writes `test <name> ... ` before it runs a test and no line end, so the first line of each of the two cases stands behind that text in the same row; in the default mode, which the check uses, every line stands alone.

### What was run

Every `cargo` command ran in the worktree or in the scratch copy, with its output written to a file under `target/acc-037/out/`.

| Where | What | Result |
| --- | --- | --- |
| Mac, worktree | `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone, before anything else | 1 passed |
| Mac, worktree | `cargo test -p pero-acceptance --test platform_mode_slash`, three times; once more with `--test-threads=1` | Each: 5 passed, 1 failed, case 6 with `Rename` as above; the six lines as above. 1.03 s, 1.13 s, 1.06 s; 1.79 s on one thread |
| Mac, worktree | The same with `TMPDIR` set to a folder whose path is longer than 80 bytes | 5 passed, 1 failed as above; the six lines as above. The temporary folders were made in `/tmp` (the failure of case 6 names one), by the second step of Q2, and none was left there |
| Mac, worktree | `cargo test -p pero-acceptance --test platform_mode --test platform_open --test platform_open_slash --test platform_walk` | 27, 31, 6 and 24 passed |
| Mac, worktree | `cargo clippy -p pero-acceptance --all-targets -- -D warnings` | Clean |
| Mac, worktree | `cargo fmt --all -- --check` | Clean |
| Linux, the worktree read-only | `cargo test -p pero-acceptance --test platform_mode_slash` with the temporary folders on ext4: twice, and once with `--test-threads=1` | Each: 5 passed, 1 failed, case 6 with `Rename` and the number 20; the six lines as above. 1.05 s, 0.63 s, 0.43 s |
| Linux, the worktree read-only | The same with the temporary folders on tmpfs, twice | Each: 5 passed, 1 failed as above; the six lines as above. 0.03 s each |
| Linux, the worktree read-only | `cargo test -p pero-acceptance --test platform_mode`, on ext4 | 27 passed |
| Mac and Linux (ext4 and tmpfs), the scratch copy | The matrix of the stand-ins, below | The same 379 rows on the three |

### The stand-ins: which fault fails which case

The scratch copy is the tree of 9e8af6f with the new target, under `target/acc-037/tree/`, with a build folder of its own; nothing of it is committed. In the copy `crates/pero-platform/src/lib.rs` exports `set_socket_mode` and `write_atomic` from a new file `acc037.rs` in the place of the functions of the tree. That file is my own, written from sections 3.1, 7.2 and 7.3 of the specification: a function without the rule, the prototype with the rule, and seeded faults; and a stand-in for the system. A scratch target, `acc037_matrix`, takes the six modules of the new target by path, unchanged, and runs every case against every stand-in, one row each. The files of the new target in the copy were compared with the worktree with `diff -r` before and after: no difference.

The stand-in systems: `posix` is the system as it is; `fault` answers a path that ends in `/`, whose text without the slashes names a symbolic link, as what the link leads to, which is the stand-in of case 19; `fault-wide` answers so for every tail of `/` and `/.` behind anything that is not a folder, a link or not.

`set_socket_mode`, 28 stand-ins on the three systems, the cases 2 to 5 each:

| Stand-in | `posix` | `fault` | `fault-wide` |
| --- | --- | --- | --- |
| The function of the tree, which is main | None of 1 to 5 fails | Not run: it asks the real system | Not run |
| Without the rule (section 3.1) | None | 2, 5: `the socket t/s has the mode 0600 after Ok(())`, `the socket has the mode 0600 after Ok(())` | 2, 5 |
| With the rule (7.3) | None | None; case 5 counts `call(ls/): 0 refused by the system, 200 refused by the function` and 200 by the system for the two others | None; 200 by the function for all three calls |
| Answers `Ok(())` for a path that asks for a folder and changes nothing | 2, 3, 5 | 2, 3, 5 | 2, 3, 5 |
| Answers `Ok(())` when the question names what is not a folder | None | 2, 5 | 2, 5 |
| Changes the mode of what the path leads to, then refuses as the rule | 2, 5, by the mode of the socket | 2, 5 | 2, 5 |
| Changes the mode of a folder, then refuses | 3 (a), `the folder t/d` | 3 (a) | 3 (a) |
| Changes the mode of the folder above through `..`, then refuses | 3 (a), `the temporary folder t` | 3 (a) | 3 (a) |
| Changes the mode of a folder without rights, then refuses | 3 (b) | 3 (b) | 3 (b) |
| The path of the error without its tail | 2, 3, 5 | 2, 3, 5 | 2, 3, 5 |
| The made error of the kind `Other` | None | 2, 5 | 2, 5 |
| The made error with another text | None | 2, 5 | 2, 5 |
| The made error with the number 20 | None | None | None |
| A refusal of the system replaced by the made error, with the right text | None | None | None |
| The same with another text | 2, 5 | 2, 5 | 2 |
| The path judged before the mode | 3 (d) | 3 (d) | 3 (d) |
| Every such path refused by the text alone, nothing asked (remedy (b)) | 3 (a) | 3 (a) | 3 (a) |
| `NotFound` turned into `NotADirectory` | 3 (c) | 3 (c) | 3 (c) |
| A folder judged by listing it | 3 (b) | 3 (b) | 3 (b) |
| A folder named with another kind | 3 (a) | 3 (a) | 3 (a) |
| The rule for a `/` at the end only, not for `.` and `..` | None | None | 2, 5 |
| The dots read too widely, five stand-ins, one for each of `...`, `a.`, `.b`, `..c`, `d..` | 4, each at its own name | 4 | 4 |
| A link at the last part followed | 5, the control `call(t/ls)` | 5 | 5 |
| The socket by its own path refused | 4, 5 | 4, 5 | 4, 5 |
| `Ok(())` for the socket by its own path without a change | 4, 5 | 4, 5 | 4, 5 |

Three more ran on the Mac only, on `posix`: a function that changes the mode of a regular file and then refuses fails case 2 with `the file t/f has the mode 0600`; one that names a link as a folder fails case 5 at the control `call(t/ls)`; a writer that writes into the folder `t/d` and then refuses fails case 6 with `the folder t/d must be empty`.

`write_atomic`, 19 stand-ins on `posix` and on `fault`, case 6; the two systems gave the same rows:

| Stand-in | Case 6 |
| --- | --- |
| The function of the tree, which is main; and my own without the rule | Fails at `t/f/` with `Rename` |
| With the rule (7.3) | Passes |
| Answers `Ok(())` and does nothing | Fails at `t/f/` |
| `NoFileName`, and a temporary file is left | Fails: the names in `t` |
| `NoFileName`, and the file is written | Fails: `t/f` must hold `old` |
| `NoFileName`, and the file behind the link is written | Fails: `t/real` must hold `behind` |
| `NoFileName`, and the link is replaced | Fails: `t/lf` must be a symbolic link |
| `NoFileName`, and the missing name is created | Fails: the names in `t` |
| `NoFileName`, and a file is written into the folder | Fails: the names in `t` (through `t/d/..`); with `..` left out, `t/d` must be empty |
| The path of the error without its tail | Fails at `t/f/` |
| The rule for a `/` at the end only | Fails at `t/f/.` with `Rename` |
| The dots read too widely, five stand-ins | Fails in (b), each at its own name |
| `Ok(())` for a name with dots without a write; a write of other bytes | Fails in (b) |

The three that the main session named: **the stand-in without the rule** fails no case of 1 to 5 where the system refuses the path itself, and the cases 2 and 5 under either stand-in system; for `write_atomic` it fails case 6 on every system. **The stand-in that changes the mode** fails the cases 2 and 5 (a socket), case 2 (a file) and case 3 (a folder, the folder above, a folder without rights) on every system, also where it answers the right error. **The stand-in that answers `Ok`** fails the cases 2, 3 and 5, and case 6 for the writer, on every system.

What no stand-in of the function can fail:

- **Case 1.** It calls no function of the product. That it can fail, and that its counts and its putting back are right, was shown with six scratch variants of `premise.rs` in the copy, on the Mac, each put back from the worktree afterwards. With the questions turned to `t/ls`, `t/nothing/` and `S` and the rename to `t/lf`: `0 NotADirectory, 0 a socket, 200 anything else` for the first two, `200 a socket` for the third, `200 the link replaced`, `; the first of anything else: symlink_metadata(ls/) gave an entry that is not a socket`, and the case passed, so the link was made again in every round. The same without the putting back: `staging mode, round 1 of 200: the control std::fs::read(t/lf) must give the four bytes of body, got Ok([110, 101, 119])`. With the rename to `F`: `200 the file behind the link replaced`, passed. With the rename to another name: `200 anything else; the first of anything else: rename(n, lf/) gave Ok with neither replaced`. With the mode of the socket changed in round 7: `staging mode, round 7 of 200: the control std::fs::symlink_metadata(S) must be a socket with the mode 0755`. With `t/ls` removed in round 7: `the control std::fs::symlink_metadata(t/ls) must be a symbolic link`.
- **The text of the message in case 6 (a).** It belongs to the type `AtomicWriteError`, not to the function, so no stand-in of the function can change it.

Survivors, each with the unit case that holds it:

| What survives | Where | What holds it |
| --- | --- | --- |
| `set_socket_mode` without the rule | On a system that refuses such a path itself: the Mac, Linux | Unit case 8, as section 16 of the specification says |
| The made error carries a number of the system | Everywhere: any split between the system and the function passes (Q10) | Unit cases 7 and 8: “the made `Io`” has `raw_os_error()` `None` |
| A refusal of the system is replaced by the made error (against G7) | Everywhere | Unit case 7: every `Err` keeps `raw_os_error() == Some(n)`; unit case 11 for the NUL byte |
| The rule holds for a `/` at the end only | `posix` and `fault` | Unit case 8 (a) with `s/.` and `ls/.`, and (b) with the paths of dots |
| `Ok(())`, another kind or another text when the question names what is not a folder | `posix` only: there the question names nothing | Unit cases 7 and 8 |

### Decisions where the documents leave room

None changes a statement; each is recorded for the reviewer.

- Case 2 reads the two modes after every call before it judges the answer, as Q10 says for case 5; `test-cases.md` gives no order for case 2. So under the stand-in of case 19 the failure of case 2 is `call(t/ls/, 0o600): the socket t/s has the mode 0600 after Ok(())`, where the prototype of the design had `expected Io with the kind NotADirectory, got Ok(())`. Both name the `Ok(())` for `t/ls/` that case 19 expects.
- The failure of case 5 that case 19 quotes, `the socket has the mode 0600 after Ok(())`, is followed in the message by `, and it had the mode 0755 before the call`.
- Case 3 (a) reads the mode of `t` and of `t/d` after every call, not only after the ten, and `t` first: `t/d/..` names `t`. A guard gives `t` its mode back when the case ends, so that a function that changed it cannot leave a temporary folder behind.
- Case 3 (b) holds a guard that gives `t/closed` its rights back also when the case fails in between; the mode is set to `0o755` by name before anything is judged, as the case says.
- Case 6 compares the printed message for `t/f/` only, as the case says, and the names in `t` after the 30 calls, not after each.
- “The link replaced” is read word for word: `t/lf` is no symbolic link, also when nothing is there, and `F` holds `body`. An `Ok` after which `F` cannot be read is counted as `Ok with neither replaced`.
- Putting back after the rename: `t/n` is removed and a missing `t/n` is no error; what stands at `t/lf` and is no symbolic link is removed before the link is made again (design review 1); `F` is written with `body` in every round.
- In the staging `plain` the step makes the socket, sets its mode and reads it back, then the file and the links; the links are made last.

### Not run, not verified

- Nothing ran on macOS 26. No machine of the loop names an entry for such a path, so the way of a case that counts “a socket”, “refused by the function” or a replaced entry ran only under the stand-ins and the scratch variants.
- The stand-in system is my own, written from the same reading as the rule (section 3.1). It shows that the cases tell the faults apart for a system that answers so; it cannot show that the system of the runner answers so.
- The frozen target `platform_mode` did not run against the stand-ins: its case 15 under the fault is case 19 of the code review. The target `platform` was not run.
- On Linux only the new target and `platform_mode` ran; `platform_open`, `platform_open_slash` and `platform_walk` ran on the Mac only.
- The three stand-ins added last and the six variants of case 1 ran on the Mac only.
- The new target ran five times on the Mac, not the 20 times of case 20, which is the integration tester’s.
- `scripts/check.sh` as a whole and the lint for the target of the other system were not run.
- Nothing ran as the user 0, on x86_64, or on a volume other than APFS, ext4 and tmpfs.

### Safety

- `ls -d ~/.pero` at the start and at the end: no such folder.
- `df -h /System/Volumes/Data`: 64 GiB free before the builds, 54 GiB before the container run.
- One container ran, `pero-linux-acc-037`, with `docker run --rm`; none is left.
- The build folder of the scratch copy was cleared with `cargo clean` (1.2 GiB). In the container the build folder was cleared with `cargo clean` between the two trees and at the end.
- Nothing was pushed, no pull request was opened and no workflow was started.

### Leftovers

None is tracked by git, and none can be removed with the commands that `CLAUDE.md` lists.

- `target/acc-037/` in the worktree of the task: `tree.tar` and `tree/` (the scratch copy with the stand-ins, its build folder cleared), `linux/` (two scripts), `out/` (the outputs of the runs), and the empty folder `tmp-long/`.
- In the Docker volume `pero-linux-ext4`: the folder `acc-037` with the empty folder `tmp`.
- In the Docker volume `pero-linux-target-137`: the empty folder `u037a`.

## Development 1

Development, iteration 1, on the task branch at f556c51 (main 07828a7). The code and the amendments are the commit e6a812d, “Refuse a path that asks for a folder in set_socket_mode and write_atomic”; the commit of this section follows it. Nothing was pushed, no pull request was opened and no workflow was started.

### What was done

- `crates/pero-platform/src/mode.rs`: `set_socket_mode` is one call of the new private `set_with` with `std::fs::symlink_metadata` as the question; `set_with` and `folder_answer` have the names, the signatures and the bodies of section 7.3 of the specification; the comments (1) to (4) of 7.4, character for character. The unit cases 7 to 11, named `mode::tests::case_7_…` to `mode::tests::case_11_…`. The file, its tests included, holds none of the three texts that the frozen case 22 of `platform_mode` reads for; the numbers of the system are written as numbers (2, 5, 13, 20).
- `crates/pero-platform/src/open.rs`: `pub(crate)` in front of `NOT_A_FOLDER` and of `asks_for_a_folder`, and the comment (5). Nothing else.
- `crates/pero-platform/src/fs.rs`: the check of 7.3 as the first statement of `write_atomic`, the two comments (6), and unit case 12, `fs::tests::case_12_…`.
- The amendments of section 11, each at the place it names, each old text found exactly once: 11.1 (a) to (l) in `tasks/018-platform-mode-nofollow/spec.md`, 11.2 (a) and (b) in its `test-cases.md`, 11.3 (a) and (b) in `tasks/014-platform/spec.md`, 11.4 in its `test-cases.md`, 11.5 (a) and (b) in `tasks/135-config-secrets-open/spec.md`. Nothing else in those folders changed.
- No file under `tests/acceptance/` changed (`git diff --stat bbe0af4 HEAD -- tests/acceptance` is empty). Nothing under `crates/pero-platform/src/sys/`, no `lib.rs`, no manifest and no lock file changed. No new dependency.

### Departures from the specification

None. Three places where the documents leave room, for the reviewer:

- Unit case 7 also checks, for a question that failed, that the text of the source is not the text of G8. The case asks only for the number; the extra line costs nothing and names the fault “a refusal of the system replaced by the made error” directly.
- Unit case 8 (b): the `look` that returns the socket counts its calls too, and the count is 1.
- Unit case 11 compares `raw_os_error()` with `None` only for the row of the NUL byte, as the case says; of the other `Io` rows only the kind and the path are compared (V6).

### The seeded faults

Each fault was seeded in a scratch copy of the tree of e6a812d, `target/dev1-037/tree/`, with a build folder of its own, switched by an environment variable that only the copy reads. Nothing of it is committed, and the files of the worktree were not touched. The run was `cargo test -p pero-platform --lib -- mode::tests fs::tests` on the Mac, 17 tests; without a fault all 17 passed.

| The fault | The unit cases that failed |
| --- | --- |
| No rule: `set_with` does not read the text of the path, and `write_atomic` has the first statement of main. The Mac refuses such a path by itself | 8 and 12 |
| The made error carries the number 20 of the system | 7 and 8 |
| A question that failed is answered with the made error, with the right text | 7 and 11 |
| The rule for a `/` at the end only, not for `.` and `..` | 8 |
| `Ok(())` when the question names what is not a folder | 8 |
| The made error of the kind `Other` | 7 and 8 |
| The made error with another text | 7 and 8 |

So each survivor that the acceptance test author listed is held by a unit case that fails under it. `folder_answer` returns an error and no `Result`, so the fault `Ok(())` can only be seeded in `set_with`, and only case 8 can see it.

### What was run

Every `cargo` command ran in the worktree or in the scratch copy, as `cd <tree> && cargo …`, with its output written to a file under `target/dev1-037/out/`. The Mac is macOS 27 (Darwin 27.3.0), arm64, an ordinary user. Linux is `ubuntu:26.04` in one container, `pero-linux-dev1-037`, started with `docker run --rm`: kernel 7.0.12-linuxkit, aarch64, 12 processors, rustc 1.101.0, the user with the id 1001, the worktree read-only, the tree of e6a812d.

| Where | What | Result |
| --- | --- | --- |
| Mac | `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone, before anything else | 1 passed |
| Mac | `cargo test -p pero-platform`, three times | Each: 128 passed, 0 failed (122 of main and the six new) |
| Mac | `cargo test -p pero-acceptance --test platform_mode_slash`, five times, and once more with `-- --test-threads=1` | Each: 6 passed, 0 failed. The six lines of Q11 in every run, with the counts that the section “Acceptance tests” records: 200 `NotADirectory` for every question and for the rename, and 200 refused by the system, 0 by the function, for every call |
| Mac | The frozen targets `platform`, `platform_mode`, `platform_open`, `platform_open_slash`, `platform_walk` | 64, 27, 31, 6 and 24 passed |
| Mac | `cargo clippy -p pero-platform --all-targets -- -D warnings`; `cargo doc -p pero-platform --no-deps` with `RUSTDOCFLAGS="-D warnings"`; `cargo fmt --all -- --check` | All clean |
| Mac | `scripts/check.sh`, whole, at e6a812d | Exit code 0, `==> all checks passed`; 87 result lines, all `ok`, 4261 tests passed, 0 failed |
| Mac | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`, the form of the notes of 035 | Exit code 0, no line that starts with `warning` or `error` |
| Linux | `cargo test -p pero-platform`, the temporary folders on ext4, then on tmpfs | Each: 125 passed, 0 failed |
| Linux | `cargo test -p pero-acceptance --test platform_mode_slash --test platform_mode`, on ext4, then on tmpfs | Each: 6 and 27 passed; the lines of case 5 with 200 refused by the system and 0 by the function for every call of every staging |
| Linux | `cargo clippy -p pero-platform --all-targets -- -D warnings` | Clean |

These counts say what macOS 27 and Linux answer and nothing about the system of the runner.

### Not run

- Nothing on macOS 26: the run of section 13 of the specification is the publish session’s.
- The 20 runs of case 20 (five and one ran), and the stand-in for the fault of case 19, which is the code reviewer’s: the seeded faults above are in the function, not in a stand-in for the system.
- On Linux: the frozen targets `platform`, `platform_open`, `platform_open_slash` and `platform_walk`, the whole check, and the seeded faults.
- `cargo test -p pero-state -p pero-wrapper -p pero` as a command of its own; those crates ran inside `scripts/check.sh`.
- Nothing as the user 0, on x86_64, or on a volume other than APFS, ext4 and tmpfs.

### Safety

- `ls -d ~/.pero` at the start and at the end: no such folder.
- `df -h /System/Volumes/Data`: 111 GiB free before the builds, 103 GiB before the container run.
- `pgrep -fl "pero wrapper|pero daemon"` after the runs: nothing. `docker ps -a` shows no container of the session.
- The build folder of the scratch copy, `target/dev1-037/build/`, was cleared with `cargo clean`; the build folder in the container volume with `cargo clean` at the end of the run.

### Leftovers

None is tracked by git, and none can be removed with the commands that `CLAUDE.md` lists.

- `target/dev1-037/` in the worktree of the task: `tree.tar` and `tree/` (the scratch copy with the seeded faults), `build/` (emptied by `cargo clean`, if the folder itself is still there), `out/` (the outputs of the runs), `linux/` (two scripts and `commit.txt`).
- In the Docker volume `pero-linux-ext4`: the folder `dev1-037` with the empty folder `tmp`.
- In the Docker volume `pero-linux-target-137`: the folder `u037`, emptied with `cargo clean`.

## Publish

Publish, attempt 1. Confirmed before the push, on the head `8c02449`:

- `git fetch origin`: `origin/main` is `07828a7`, the commit the branch stands on. Main has not moved, so no merge was made and the check was not run again: integration 1 ran the whole `scripts/check.sh` on this tree (`integration-1.md`, row 2), and the one commit after it adds only `integration-1.md`.
- The tree is clean: `git status --porcelain` prints nothing. The branch is 8 commits ahead of `origin/main`.
- The frozen tests: `git diff --exit-code bbe0af4 HEAD -- tests/acceptance/` exits 0. `git diff --name-only origin/main...HEAD -- tests/acceptance/` names the seven files of `tests/acceptance/tests/platform_mode_slash/` (`atomic.rs`, `fixed.rs`, `main.rs`, `premise.rs`, `staged.rs`, `stagings.rs`, `support.rs`) and no other.
- The added lines of the diff against main hold no path of a home folder, no account name, no name of an organization and no name of a session folder of the temp directory: the search found nothing. They hold the sign `@` twice, neither an address nor a mention: the path pattern `/.vol/<device>/@` in a table of `spec.md`, and the Rust binding `error @ AtomicWriteError::NoFileName { path }` in `tests/acceptance/tests/platform_mode_slash/atomic.rs`.

This commit is the last one before the push. The results of the Linux check and of the run of `check-macos` (section 13 of `spec.md`) go to the main session in the report of the publish session, not into this file.

Scratch of the publish session, not tracked: `target/publish-037/` in the worktree of the task (the saved diff, the body of the pull request, the logs of the runs).
