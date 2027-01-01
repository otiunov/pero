Verdict: approved

# 037-platform-mode-slash-macos-26: code review 1

Reviewed: the local diff `git diff main...HEAD` of the branch `task/037-platform-mode-slash-macos-26` at 8d416f7, on main 07828a7: 20 files, of which the code, the unit tests and the amendments are the commit e6a812d and the notes the commit 8d416f7. Read against `spec.md`, `test-cases.md` and `design-review-1.md` of the task, the rules of `CLAUDE.md`, and the concept (“Platforms”, and the socket with its file permissions).

No P0, P1 or P2 finding. Three P3 findings, for the backlog; none asks anything of development. The code is the code of section 7.3 of the specification word for word, the comments are those of 7.4 and the amendments those of section 11 character for character, and `scripts/check.sh` is green.

Everything ran on the Mac of the loop, which runs macOS 27 (Darwin 27.3.0, arm64), and in one Linux container. Neither system has the fault. **Nothing ran on macOS 26.** So the rule of `set_socket_mode` was seen to refuse what a system named only in the unit cases and under a stand-in for the system, as the specification says it would be (section 16, section 18).

## Findings

**R1 (P3). On a machine without the fault no test sees a call of the system part for a path that asks for a folder.** *Where:* `crates/pero-platform/src/mode.rs`, `set_with` (lines 156 to 171) and unit case 8 (lines 431 to 483). *Reference:* `spec.md`, G4, second sentence (“The system part … is not called for such a path”); section 16, the second limit; `test-cases.md`, the coverage row of G4. A `set_with` that calls `sys::set_socket_mode` first and answers by the rule afterwards passes the unit cases 7 to 12 and both acceptance targets on macOS 27 and on Linux: there the system refuses such a path by itself, so the call changes nothing that a test reads. `set_with` has a seam for the question and none for the system part, so on such a machine the words “is not called” are held by the reading of case 13 alone. Under the stand-in of case 19 the same fault fails the unit cases 8 and 11, the cases 2 and 5 of the new target and the frozen case 15. The code is right: the two statements stand in the order of 7.3. Development cannot close this, because G13 binds the signature of `set_with`. For the backlog: a second seam for the system part, or one line in section 16 that names the order of the two statements as a thing held by reading.

**R2 (P3). No case sees a temporary file that `write_atomic` makes and removes before it refuses.** *Where:* `crates/pero-platform/src/fs.rs`, unit case 12 (lines 200 to 251); `test-cases.md`, the cases 6 and 12. *Reference:* `spec.md`, N2 (“no temporary file is created, nothing is written, renamed or removed”), N4. Two seeded faults survive. A `write_atomic` that creates `.f.tmp`, removes it and then answers `NoFileName` passes every unit case and every acceptance case, on both systems and under both stand-ins. One that goes the whole way of main and answers `NoFileName` in the place of `Rename` passes on a system without the fault, and fails unit case 12 and case 6 only under the stand-in. Both cases compare the names in the folder after the calls, and neither has a temporary file there before them. A row with a file `t/.f.tmp` of known bytes, which must hold them afterwards, would see both faults on every machine: the way of main empties that file and removes it. The code is right: the check is the first statement of the function (case 16, read). A note for 029-platform-write-atomic-new-file, which rewrites the lines behind the check.

**R3 (P3). V5 has no row for a failure of the cases 2 to 6 that names no answer.** *Where:* `tasks/037-platform-mode-slash-macos-26/spec.md`, section 13, V5 (the row at line 731), with Q5. *Reference:* V4, V5, P6. By Q5 a case that cannot make what it needs fails with a message that names what is missing: a socket that cannot be bound, a link that cannot be made, a mode that the volume does not keep, a temporary folder whose path is too long. Such a failure names no answer of a function. V4 is then not met and a run that ran is not started again, so nothing is merged, which is right; but no row says what follows. It is read best as the row “names another answer”, with F4 of the design review. For the main session, when it reads the run.

## The six questions of the main session

### 1. The code against the specification

| Statement | How it was checked | Result |
| --- | --- | --- |
| G1, N1 | The diff of the public items of `mode.rs`, `fs.rs` and `open.rs`; `lib.rs` is unchanged; the frozen targets pass | Holds: no public item, variant, field, derive, signature or message differs from main |
| G2 | Read: both functions call `asks_for_a_folder` of `open.rs`; it is defined once and copied nowhere; its body is unchanged | Holds |
| G3 | Read; unit case 9; case 3 (d); the seeded fault “the path before the mode” fails both | Holds |
| G4 | Read (case 13): `sys::set_socket_mode` has one caller outside the tests, the last statement of `set_with`, behind the `return` of the folder way; unit case 8; case 19 | Holds; R1 says what a machine without the fault can see of it |
| G5 | Read: the question is `std::fs::symlink_metadata` of the path as given, asked once; unit case 8 counts the calls and compares the bytes; the faults “not asked”, “asked about the path without its tail” and “asked for every path” each fail a unit case | Holds |
| G6 to G9 | `folder_answer` has the three arms of 7.3; unit cases 7, 8 and 11; cases 2 and 3 | Hold |
| G10 | Unit case 10; case 4; the two controls of case 5; `platform_mode` with 27 | Holds |
| G11 | Cases 2 and 3, unit cases 8 (b) and 11, the frozen case 15, on macOS 27 and on Linux | Holds on both |
| G12 | Every case compares bytes; the fault “the path without its tail” fails the unit cases 7, 8 and 11 | Holds |
| G13 | Read: names, signatures and bodies are those of 7.3; `set_socket_mode` is one call of `set_with`. Tried in the scratch copy: a public function with the body of main, which does not call `set_with`, passes the unit tests on this Mac and is refused by the linter with `function set_with is never used` and `function folder_answer is never used` | Holds, and the linter holds the one line, as section 16 says |
| G14, N4 (comments) | A script compared the eleven code blocks of 7.4 with the sources: every new text stands exactly once in its file at the head and not on main, and every old text is gone. The two new private functions carry the comments of 7.3 | Holds, 0 differences |
| G15 | The lines added outside the tests hold no `unwrap`, `expect`, `panic`, `unsafe`, `cfg(target_os` and no `libc::`; nothing under `crates/pero-platform/src/sys/` changed | Holds |
| N2, N4 | Read (case 16): the check is the first statement of `write_atomic`; the lines behind it are those of main; unit case 12; case 6 | Holds; R2 says what the cases cannot see |
| N3 | Unit case 12 (b); case 6 (b); the frozen target `platform` with 64, its 14 tests of `atomic_write` among them | Holds |
| N5 | With the rule taken out on a system without the fault, on the Mac and on Linux (ext4 and tmpfs): `Rename` with the number 20 for `t/f/`, never a success | As the specification says |
| Q1 to Q6 | The seven frozen files of the target, read | Hold |
| M1, M2 | See question 4 | Hold |
| W1 | `git diff main...HEAD --stat`: the three source files, `docs/open-questions.md` with only the section of this task, the five documents of section 11, the task folder, the seven files of the new target | Holds |
| W2 | `scripts/check.sh`, and the lint for the target of the other system | Both exit with 0 |

`open.rs`: the diff is the word `pub(crate)` in front of `const NOT_A_FOLDER` (line 22) and of `fn asks_for_a_folder` (line 250), and the comment (5) of 7.4 above the constant. Nothing else under `crates/pero-platform/src/` changed.

F1 of the design review binds this review: no text of the diff says that the rename was read or seen to be wrong. It holds. The comment of `write_atomic` says that the answer “does not rest on what a system makes of a `/` behind a symbolic link”, and the comment of `set_socket_mode` says what was seen for a regular file and what would have followed for a socket. No text names a release of macOS, and none says that a socket was seen to be changed.

### 2. The code rules

- **`unwrap`, `expect`, `panic`.** In `mode.rs` the test module begins at line 209 and runs to the end of the file; the first `panic!` stands at line 235 and the first `unwrap` at line 252. In `fs.rs` the test module begins at line 118 and runs to the end of the file; the first `unwrap` stands at line 128. Above those lines neither file holds any of the three. Every `unwrap` and every `panic!` of the added lines is test code.
- **`unsafe`, platform.** None is added; `mode.rs`, `open.rs` and `fs.rs` hold no `unsafe`, no `cfg(target_os` and no `libc::`. The frozen case 22 of `platform_mode`, which reads `mode.rs` as a text, passes.
- **Errors.** No variant is added. The made source is an `std::io::Error` inside the existing `SocketModeError::Io`; its text starts in lower case, has no full stop and holds no secret. `write_atomic` answers with the existing `NoFileName`.
- **Printing, time, dependencies.** Nothing prints, nothing reads a clock, no manifest and no lock file changed.
- **The unit tests.** They work in temporary folders, use no network (a socket file is bound and its listener dropped at once, as the tests of 018 do), start no thread and no process, and wait for nothing.

### 3. The unit tests, and the faults seeded against them

The unit cases 7 to 12 are the rows of `test-cases.md`, row for row. The three places where the developer went beyond a row (notes, “Departures from the specification”) add checks and take none away.

The faults were seeded in a scratch copy of the tree of the head under `target/cr1-037/tree/`, with a build folder of its own, each switched by an environment variable that only the copy reads. The copy also holds the stand-in for the system of case 19 (`fault`) and a wider one that loses a `/` and a `/.` behind any entry that is no folder (`fault_wide`). Nothing of it is committed and no file of the worktree was touched. The unit run is `cargo test -p pero-platform --lib -- mode::tests fs::tests open::tests`, 27 tests; the acceptance run is the targets `platform_mode` and `platform_mode_slash`, and for the faults of `write_atomic` also the tests of `atomic_write` in `platform`.

The unit columns were the same on the Mac and on Linux, line for line. The acceptance columns ran on the Mac. A number is a case of this task; “15” is the frozen case 15 of `platform_mode`, “66” the frozen case 66 of `platform`.

| The fault | Unit cases that fail, no fault in the system | Unit cases that fail, under the stand-in | Acceptance cases that fail, no fault in the system | Acceptance cases that fail, under the stand-in |
| --- | --- | --- | --- | --- |
| No rule in either function (the first of the developer’s seven) | 8, 12 | 8, 11, 12 | 6 | 2, 5, 6, 15 |
| The made error carries the number 20 (developer) | 7, 8 | 7, 8 | none | none |
| A question that failed is answered with the made error (developer) | 7, 11 | 7, 11 | 3 | 3 |
| The rule for a `/` at the end only (developer) | 8 | 8; under the wide stand-in 8, 11 | none | none |
| `Ok(())` when the question names what is no folder (developer) | 8 | 8, 11 | none | 2, 5, 15 |
| The made error of the kind `Other` (developer) | 7, 8 | 7, 8, 11 | none | 2, 5, 15 |
| The made error with another text (developer) | 7, 8 | 7, 8 | none | 2, 5 |
| The path is judged before the mode | 9 | 9 | 3 | 3 |
| The question is asked for every path | 10 | 10 | none | none |
| **The system part is called, then the answer is the one of the rule** | **none** | 8, 11 | **none** | 2, 5, 15 |
| The question is not asked; every such path gets the made error | 8, 11 | 8, 11 | 3, 15 | 3, 15 |
| The question is asked about the path without its tail | 8, 11 | 8, 11 | 3, 15 | 3, 15 |
| A name that ends in dots counts as asking for a folder | 10 | 10 | 4 | 4 |
| The path in the error is without its tail | 7, 8, 11 | 7, 8, 11 | 2, 3, 5, 15 | 2, 3, 5, 15 |
| A folder is answered with the made error | 7, 8, 11 | 7, 8, 11 | 3, 15 | 3, 15 |
| A folder is answered as `NotASocket` with another kind | 7, 8, 11 | 7, 8, 11 | 3, 15 | 3, 15 |
| A question that names a link is answered as `Folder` | 7 | 7 | none | none |
| A question that names a regular file is answered as `RegularFile` | 7 | 7 | none | 2 |
| What is no folder is answered as `NotASocket` with its kind | 7, 8 | 7, 8, 11 | none | 2, 5, 15 |
| The error of a failed question loses its number | 7 | 7 | 2, 5 | 2, 5 |
| `write_atomic`: the rule for a `/` at the end only | 12 | 12 | 6 | 6 |
| `write_atomic`: a name that ends in a dot is refused | 12 | 12 | 6 | 6 |
| `write_atomic`: the path in the error is without its tail | 12, and the test of 014 for a path without a file name | the same | 6, 66 | 6, 66 |
| `write_atomic`: `Ok(())` and nothing written | 12 | 12 | 6 | 6 |
| `write_atomic`: `NoFileName` with the temporary file left behind | 12 | 12 | 6 | 6 |
| **`write_atomic`: the temporary file made and removed, then `NoFileName`** | **none** | **none** | **none** | **none** |
| **`write_atomic`: the whole way of main, then `NoFileName`** | **none** | 12 | **none** | 6 |

**The developer’s seven.** Each fails the unit cases that the notes name, on the Mac and on Linux. The table of the notes is right.

**The neighbours.** 20 more faults; 17 fail a unit case on a system without the fault.

**The survivors.** Three on a machine without the fault, one under the stand-in:

- “The system part is called, then the answer is the one of the rule”: R1. Seen only by a system that misbehaves.
- “The temporary file made and removed, then `NoFileName`”: R2. Seen by no test anywhere.
- “The whole way of main, then `NoFileName`”: R2. Seen only by a system that misbehaves.

None of them is a case that the specification’s unit cases should have caught and the developer’s tests let through: the unit cases 8 and 12 are written as their rows say, and the rows cannot see these three on a healthy system. Each is held by a reading case, 13 or 16, which this review read, and the code is right in all three places. So they are limits of the approved cases, recorded as P3, and not flaws of the development.

Nine faults pass both acceptance targets on a system without the fault and fail a unit case: the unit cases are what holds the answers of `folder_answer` on the machines of the loop, as section 16 says.

### 4. The amendments of 018, 014 and 135

A script took the five documents as they are on main, applied the amendments of section 11 of the specification to them, and compared the result with the files of the head: 12 amendments of 11.1 in `tasks/018-platform-mode-nofollow/spec.md`, 2 of 11.2 in its `test-cases.md`, 2 of 11.3 in `tasks/014-platform/spec.md`, 1 of 11.4 in its `test-cases.md`, 2 of 11.5 in `tasks/135-config-secrets-open/spec.md`. Every old text stood exactly once, and the five files are equal to the result byte for byte: 0 differences. So the amendments are exactly those that the specification lists, each carries the mark and each file the pointer paragraph that section 11 gives it, and nothing else in those three folders changed. No file of 035 changed.

### 5. The three notes of the acceptance test author

None departs from the approved test cases in a way that matters.

- **Case 2 reads the two modes before it judges the answer.** The row of case 2 gives no order, and asks that a failure name the call, its answer and the mode. Under the stand-in with the rule taken out the failure was `platform_mode_slash: case 2: call(t/ls/, 0o600): the socket t/s has the mode 0600 after Ok(()), and it had the mode 0755 before the call`, on the Mac and on Linux. It names the `Ok(())` for `t/ls/` that case 19 expects, and the changed mode with it, which is what the row of V5 on “an `Ok` or a changed mode” reads for. The message of the design prototype named only the answer; this one says more.
- **The message of case 5** was `platform_mode_slash: case 5, staging plain, round 1 of 200: call(t/ls/, 0o600): the socket has the mode 0600 after Ok(()), and it had the mode 0755 before the call`. The text that case 19 and the row of case 5 quote stands in it unchanged, and what follows it adds the mode before the call. A search for the quoted text finds the line.
- **“The link replaced” read word for word.** Q9 says “`Ok` with `t/lf` no longer a symbolic link and `F` holding `body`”, and the target counts so, also when nothing stands at `t/lf`. Case 1 judges no count, and the sixth row of V5 reads both counts of a replaced entry the same way: the rename of that system has the fault. An `Ok` that left no link would be such a fault too. Had it been counted as “anything else”, the row of V5 for that count would have sent only a line to the board. So the reading changes no verdict and loses nothing.

### 6. What the one run on macOS 26 can show, and what it cannot

**It can show** three things.

1. What the system of that run answers: whether `symlink_metadata` names a socket for `ls/`, for `ls/.` and for `s/`, and what its rename does with `lf/`, by the counts of case 1 in each staging.
2. If that system names the socket: that the function refused by itself, in that many calls, with the mode of the socket read after every call. A refusal that case 5 counts as one of the function says so directly, because the made error has one source in the code, a question that named something that is no folder. The counts of case 1 say that it was a socket. The two cases are two tests with entries of their own, so they are tied by the staging and the run, not by the call.
3. That the change breaks nothing on that system: both targets, the frozen targets, and the unit cases of `mode`, `fs` and `open`.

On such a system the acceptance cases also see what R1 names, which they cannot see on the machines of the loop: under the stand-in a function that calls the system part first fails the cases 2 and 5 and the frozen case 15, by the mode of the socket.

**It cannot show** these.

- Anything about the fix against the fault, when case 1 counts no socket. The run then shows only that nothing broke, and the change of `set_socket_mode` rests on its construction, on unit case 8 and on the stand-in, as on the machines of the loop today.
- That the answer repeats. It is one run. In the run on record (H2) the fault was constant under two stagings and showed in 17 of 200 rounds under the third.
- That the system of the run is the system of H1. The job takes the image that the runner has that day. V3 reports the release; if it is not macOS 26, the run says nothing about the system of H1.
- Another release of macOS, a socket under load, the user 0, and that a path that asks for no folder is never answered wrongly: the specification lists these itself.
- The tails `//`, `/./` and `/..` under a staging. Only the fixed rows of case 2 give them, with no step in front of each call.
- Anything about R2: no test sees it on any system.

**Does the condition of merge cover what can go wrong there without a rerun?** Yes. Every outcome of a run that ran has a row in V5, and each row ends in “merged” or in “no merge, a finding”. Nothing is run again to make it pass (V2, point 5; P6): a new start exists only for a run that did not run or that was cut off before it showed the two targets. A system with the fault cannot fail a unit case of this task by itself (V6): no unit case compares a number of the system for a path that asks for a folder, which this review read, and under both stand-ins all unit tests of the crate pass, 128 on the Mac and 125 on Linux. Three notes for the reading of the log: F2 of the design review (two targets print `ok. 6 passed`, so a result line is matched by the order of the `Running` lines), F4 of the design review (the one row with a choice), and R3 above.

## The reading cases and the stand-in

| Case | Result |
| --- | --- |
| 13 | Holds. `set_socket_mode` is one call of `set_with` with `std::fs::symlink_metadata` mapped to its file type. `set_with` checks the mode, then the text, and calls `sys::set_socket_mode` only on the way of a path that asks for no folder. `folder_answer` asks nothing |
| 14 | Holds. See questions 1 and 2 |
| 15 | Holds. The six places hold the texts of 7.4 character for character; no other comment of the three files changed |
| 16 | Holds. The check is the first statement; no name is built and nothing is asked before it |
| 17 | Holds. See question 4 |
| 18 | Holds. See W1 in question 1 |
| 19 | Holds, on the Mac, and on Linux on ext4 and on tmpfs. See below |

**Case 19.** (a) With the stand-in and the rule taken out: `platform_mode` 26 passed and 1 failed, `case 15: call(t/ls/, 0o600): expected Io, got Ok(())`; `platform_mode_slash` 3 passed and 3 failed: case 2 and case 5 with the messages of question 5, and case 6 at `t/f/` with `Rename` and the number 20. (b) With the stand-in and the code of the task: `platform_mode` 27 passed, `platform_mode_slash` 6 passed, and case 5 printed for each of the three stagings `call(ls/): 0 refused by the system, 200 refused by the function; call(ls/.): 200 refused by the system, 0 refused by the function; call(s/): 200 refused by the system, 0 refused by the function`. The unit tests of the crate passed, and so did the 14 tests of `atomic_write` in `platform`.

Beyond the case: under the wide stand-in the rule taken out fails the same four cases, with `Ok(())` for `t/s/` and for `write_atomic(t/f/)`, and the code of the task passes with 200 refusals by the function for all three calls. With the rule taken out on a system without the fault only case 6 fails, and the lines of the cases 1 and 5 are those of the code of the task: the measurement of the design, repeated on both systems.

## What was run

On the Mac, in the worktree, on the tree of the head with no edit:

| What | Result |
| --- | --- |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone, before anything else | 1 passed |
| `scripts/check.sh`, whole, once | Exit code 0, `==> all checks passed`; 87 result lines, all `ok`; 4261 tests passed, 0 failed, 0 ignored |
| The unit tests of `pero-platform`, 5 runs | Each: 128 passed, 0 failed |
| `cargo test -p pero-acceptance --test platform_mode_slash`, 20 runs | Each: `ok. 6 passed; 0 failed`. The same six lines in every run: in case 1, 200 `NotADirectory` and 0 of everything else for each of the three questions and for the rename, in each staging; in case 5, `200 refused by the system, 0 refused by the function` for each of the three calls, in each staging |
| The frozen targets `platform`, `platform_mode`, `platform_open`, `platform_open_slash`, `platform_walk` | 64, 27, 31, 6 and 24 passed |
| `cargo doc -p pero-platform --no-deps` with `RUSTDOCFLAGS="-D warnings"` | Clean |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit code 0, no warning |

On the Mac, in the scratch copy: the 27 unit tests against 27 faults and no fault, on a system without the fault and under the two stand-ins, 84 runs; the two acceptance targets 58 times and the tests of `atomic_write` 16 times, for case 19 and the acceptance columns above; all unit tests of the crate under each stand-in, 128 passed; the function with the body of main, for G13.

On Linux, in one container started with `docker run --rm` (`ubuntu:26.04`, kernel 7.0.12-linuxkit, aarch64, 12 processors, rustc 1.101.0, a user with the id 1001, the scratch copy read-only): the same 84 unit runs with the temporary folders on the ext4 volume, with the same cases failing in every line; case 19 and what goes beyond it on the ext4 volume and again on tmpfs, with the results of the Mac; all unit tests of the crate under each stand-in, 125 passed.

The 20 runs of the new target are not case 20: that case and its record are the integration tester’s.

The developer’s notes say “17 tests” for the filter `mode::tests fs::tests`. The count is right; five of the 17 are tests of `sys::procfs`, whose name the second filter also matches.

## What was not run

- Nothing on macOS 26. The run of section 13 is the publish session’s.
- The tree of the head with no edit on Linux. The container ran the scratch copy, whose switches are off unless a variable is set. The developer ran the tree of e6a812d there, and case 24 and the check of the pull request run it again.
- The acceptance columns of the fault table on Linux, and under the wide stand-in apart from case 19.
- On Linux, the frozen targets `platform_open`, `platform_open_slash` and `platform_walk`, and of `platform` more than its tests of `atomic_write`.
- `cargo test -p pero-state -p pero-wrapper -p pero` as a command of its own; those crates ran inside `scripts/check.sh`.
- Nothing as the user 0, nothing on x86_64 but the lint, and no volume other than APFS, ext4 and tmpfs.
- No workflow was started, nothing was pushed and no pull request was opened.

## Safety

- `ls -d ~/.pero` at the start and at the end: no such folder.
- `df -h /System/Volumes/Data`: 104 GiB free before the first build, 90 GiB before the container run.
- One container ran, `pero-linux-cr1-037`; `docker ps -a` shows none afterwards. No container, folder or process of another session was touched.
- `pgrep -fl "pero wrapper|pero daemon"` after the runs: nothing.
- The build folder of the scratch copy was cleared with `cargo clean` (8501 files, 1.5 GiB), and the one in the container volume with `cargo clean` at the end of the run (1536 files, 1.1 GiB).
- No file of the worktree was changed: `git status --short` was empty before this file was added. No `rm` was run.

## Leftovers

None is tracked by git, and none can be removed with the commands that `CLAUDE.md` lists.

- `target/cr1-037/` in the worktree of the task: `tree.tar` and `tree/` (the scratch copy with the stand-ins and the seeded faults; its build folder is gone, `cargo clean` removed it), `check_texts.py`, `matrix.py`, `repeat.py` and `sum.py` (the drivers of the runs), `linux/` (two scripts), `out/` (the outputs of the runs).
- In the Docker volume `pero-linux-ext4`: the folder `cr1-037` with the empty folder `tmp`.
- In the Docker volume `pero-linux-target-137`: the folder `u037`, empty after `cargo clean`.
