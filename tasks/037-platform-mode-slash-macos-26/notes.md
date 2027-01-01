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
