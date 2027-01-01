Verdict: approved

# 037-platform-mode-slash-macos-26: design review 1

Reviewed: `spec.md` and `test-cases.md` of design iteration 1 (9978afc, on main 07828a7), with `notes.md`, the section `## 037-platform-mode-slash-macos-26` of `docs/open-questions.md`, the code of `crates/pero-platform/src/` on that main, the specifications and frozen targets of 018, 014, 135, 035 and 028, and the log of run 53061345296.

No P0, P1 or P2 finding. Nine P3 findings, for the backlog and for the sessions that follow. The design is approved as it stands, `write_atomic` included.

The review built a prototype of the change in a scratch copy and ran it on the Mac of the loop, which runs macOS 27.3.1. That is not macOS 26. The review ran nothing on Linux. The last section says what was run and what it showed.

## Findings

**F1 (P3). The row of `write_atomic` says “by reading” where nothing was read.** *Reference:* `spec.md`, section 4 (the row of `write_atomic`: “Exposed, by reading; not seen”), A6, section 18 (“For `rename` nothing was read in the sources: the ruling of section 4 is the pattern of H2 applied to that call”), D14. The exposure of `write_atomic` is an inference from what the system did for other calls, not a reading of the system. D14 asks every text to keep apart what was seen and what was read. The texts that reach the code and the documents of 014 are exact (the comment (6) of 7.4 and 11.3 (a) claim nothing of the rename). *Resolves it:* section 4, A6 and the line on the board say “by the pattern of H2; neither read nor seen”.

**F2 (P3). V4 names two `test result` lines, and the log does not say which target a result line belongs to.** *Reference:* `spec.md`, V3 (points 4 and 5), V4, V6. In the log of the workflow the `Running` lines and the result lines come from two streams and do not stand together: in run 53061345296 the line `test result: ok. 27 passed` of `platform_mode` stands after `Running tests/platform_open/main.rs`, and `ok. 6 passed` of `platform_open_slash` after `Running tests/platform_walk/main.rs`. From this task on two targets print `ok. 6 passed`: `platform_open_slash` and `platform_mode_slash`. *Resolves it:* V4 is read so, and the publish session reports so: a target passed when its `Running` line is in the log, the result line at its place in the order of the `Running` lines says `ok` with the expected count, and the list that Cargo prints at the end (`error: N targets failed:`, V3 point 5) does not name it. The six lines of Q11 with the prefix `platform_mode_slash:` show that the new target ran. V6 is read from the names of the failed unit tests, not from the result line of the unit tests of `pero-platform`, which says `FAILED` whenever case 86 fails.

**F3 (P3). The wrapper has three renames of that shape, and the design names one.** *Reference:* `spec.md`, section 14 (“126-wrapper-platform-opener, and the private writer of the wrapper”), the sixth row of V5, A11, point 3 of “For the board”. `write_result` in `crates/pero-wrapper/src/newfile.rs` is named. `LogFile` in `crates/pero-wrapper/src/logfile.rs` renames its temporary file to the path it was given in two more places: when the log is created and when it is swapped at the cap. Its path is `attempt-<n>.log` or the log of a command, built by the layout of the state store from names, so nothing reaches it with a path that asks for a folder. By the board, 126 takes out the private opener and the private result writer, not these two renames. *Resolves it:* when the sixth row of V5 fires, the task for `pero-wrapper` covers `newfile.rs` and `logfile.rs`, and “unless 126 has taken the writer out” holds for the result writer only. See “For the board”.

**F4 (P3). One row of V5 leaves the main session a choice without a rule.** *Reference:* `spec.md`, V5, the row “Case 15 of `platform_mode`, or case 2, 3, 4, 5 or 6 of the new target, names another answer”: “the main session decides between the one return to design and a block”. *Resolves it:* by `CLAUDE.md`, “Tests”, a wrong expectation of a frozen test is changed through specification review. So when development says that the function is as specified, the task goes back to design for a change of the frozen case, which the design reviewer judges; it is blocked only when the design iterations are used up. The main session reads the row so.

**F5 (P3). Three texts of 018 stay that no longer say the whole.** *Reference:* `spec.md`, 11.1; `tasks/018-platform-mode-nofollow/spec.md`, L2 (first sentence: “the system resolves it”), S2 (last sentence: “The answer is the one for the entry that the handle got”), R3. After 037 a path that asks for a folder is asked about once and the answer is trusted for a folder only, and on Linux no handle is made for it. The new L5 and the amended M5, E2 and R1 say it; L2 (e) adds the second half only. No statement is wrong, and L5 wins where they differ, because it names the case. *Resolves it:* the words “but for a path that asks for a folder (L5)” in S2, or nothing: a reader who follows the pointer paragraph finds L5.

**F6 (P3). One new sentence of 018, section 6 reads wider than L5.** *Reference:* `spec.md`, 11.1 (i): “So a caller may give the function the path of an operator unchanged: a `/` at its end cannot lead the change through a link.” The second half is exact. The first half, read alone, drops what the same section keeps: links in the folders above are followed (018, L-9), and on macOS the place of the socket stays the caller’s (018, S4). Section 14, point 2 of this specification says so. *Resolves it:* “unchanged as far as its end goes”, or the sentence is read with the points around it.

**F7 (P3). The whole paths of G11 (b) are held only with a question that asks nothing.** *Reference:* `spec.md`, G11 (b); `test-cases.md`, case 8 (b) and the coverage row of G11. For `.`, `..`, `./`, `../`, `/`, `//`, `/.` and `/..` the answer `Folder` is shown with a `look` that the test gives. No case asks the real question for them, by D13. The rows with a real folder inside a temporary folder (case 3, case 11) hold the same code with the real question, so the gap is the text of these eight paths only, and unit case 7 of 035 holds the rule for them. Recorded, not asked to be closed.

**F8 (P3). Section 13 is the fourth copy of the rules of the run.** *Reference:* `spec.md`, section 13 (V2, V3); `CLAUDE.md`, “a task fits one pull request that a reviewer can read in one session”. The points of V2 and V3 repeat 139, 034 and 035 almost word for word, about 45 lines, “so that it stands alone”. A later reader of 037 does not need them, and four copies can drift. It does not block: the pull request is small (ruling 7). See “For the person”.

**F9 (P3). What the bind does with a last part `.` or `..` is said inexactly.** *Reference:* `spec.md`, section 14, point 4 (“left to the bind of the system there”); `notes.md`, “Found beside the task”. Step 2 of `Listener::bind` in `crates/pero-api/src/server/socket.rs` asks `std::fs::symlink_metadata` of the path first; for `x/.` with a folder `x` that is a folder, and the bind is refused with `BindError::NotASocket` before the system binds. Only a path that names nothing reaches the bind of the system. Nothing follows for this task; the designer of 164 reads the code.

## Rulings on the eight points

**1. The exposure and the level.** Confirmed from the code. `set_socket_mode` of `crates/pero-platform/src/sys/macos.rs` asks `std::fs::symlink_metadata(path)` once and changes the entry with the device and the number of that answer through `/.vol`; it never uses the path again. So an answer that names the socket behind a link, for a path that ends in `/`, changes that socket and returns `Ok(())`. The lines of H2 stand in the log word for word, and so does H4 (`platform_mode`: 27 passed, case 15 among them). The worst outcome is stated rightly. It needs three things at once: a caller that passes a path with a `/` at its end, a link at that place, and a system that answers so. P1 and not P0 is right: no code outside `crates/pero-platform/` names the function (searched), and the one planned caller refuses a `/` at the end by its text. Section 3.2 is right that the four green runs of case 15 say little.

**2. `write_atomic`: in.** It stays part of this task.

- *Exposed as claimed?* By the pattern of H2 only (F1). The code gives `std::fs::rename` the path as it was given, and for `dir/l/` the temporary name is built from `l`. Whether the rename of that system follows the link is not known; case 1 of the new target counts it.
- *Who calls it.* Two places, and no other (searched): `FileIo::write` in `crates/pero-state/src/file/io.rs` and `write_bytes` in `crates/pero/src/store.rs`. Every path of the first comes from `crates/pero-state/src/file/layout.rs`, which cuts the slashes off the end of the root and ends every path in a fixed name (`run.json`, `state.json`, `accepted.json`, `v<n>.yaml` and so on). Every path of the second comes from `RunPaths` and ends in `workflow.yaml`, `context.json`, `run.json` or `state.json`. **No caller can pass a path that asks for a folder.**
- *Is `NoFileName` right?* Yes. Such a path names no file, the message `the path has no file name` is true of it, AW6 already has the variant, and a new variant would break every `match` for a case that no caller has.
- *Does a merged test or a statement of 014 change meaning?* No. Frozen case 66 gives `/`, `..`, the empty path and `dir/..`, which were `NoFileName` before; case 70 gives a folder without a `/` and keeps `Rename`. No frozen case and no unit test of main gives a path that asks for a folder and expects `Rename`, `Create` or `Ok`. Run: `platform` passed with 64 against the change. AW8 and AW9 hold as they are. Without the rule the answer for `t/f/` on macOS 27 was `Rename` with the number 20 and no entry was left, so no success is taken away.
- *Why in and not a row of its own.* It is the same rule and the same private function, three lines in the same crate, with its own statements (N) and its own cases (6 and 12), so a reader can judge it apart. The one run on macOS 26 counts the rename in the same case that counts the socket. A row of its own would cost a design, a review, a publish and a second run for three lines.

**3. The list of other functions.** Complete inside `pero-platform`, by my own search of every call that takes a path in `src/` and `src/sys/`: beside `open_regular`, `set_socket_mode` and `write_atomic`, a path of a caller reaches the system only in the walk, which asks about paths that it builds name by name and asks a folder mark as `<walked path>/.`, and in the read of the test clock, which follows links by design. Everything else asks paths built from numbers or fixed texts. After this task the claim of the last sentence of section 4 holds, with the written limit of `Follow`.

Outside `pero-platform` nothing is reached today by a path that asks for a folder. What has the shape, for the record:

- `crates/pero-wrapper/src/newfile.rs` (`write_result`) and `crates/pero-wrapper/src/logfile.rs` (two renames): F3. Paths built from names.
- `crates/pero-ops/src/prune/daemon_log.rs`, `trim_with`: a look that follows no link, then an open by the path and a trim in place. Its path is the data root without the slashes at its end and `/daemon.log`.
- `crates/pero-api/src/server/socket.rs`: the bind refuses a `/` at the end by its text; its looks and removals use the path that passed that check.
- `crates/pero-state/src/file/io.rs`: every path comes from the layout (see ruling 2).
- `crates/pero-config/src/links.rs`: the walk builds its paths from names, and `open_step` opens a walked path with `Refuse`.
- `crates/pero-preflight/src/environment.rs` (`ask`, `schema`) and `crates/pero-config/src/file.rs`: `std::fs::metadata` and an open that follow links by design. A text of a workflow that ends in `/` would, on a system with the fault, be called a regular file where another system says “not a directory”. That is a wrong message of the preflight check, not a refusal that is lost.

None of these needs a row now. Two become rows only by rows of V5 (see “For the board”).

**4. The remedy.** Sound. No way of a path that asks for a folder reaches the code that changes a mode, so the promise holds whatever the system answers; the one question can change the name of a refusal and nothing else. One private function for the three callers is right, and `pub(crate)` is the smallest visibility that does it. The made source of `Io` follows the decision “Errors” as 035 does: the text starts in lower case, has no full stop and no secret, and the outer message names the path. `NoFileName` is returned before a name is built. For every other path both functions are those of main, byte for byte. On Linux the way changes for a path that asks for a folder, from a handle to one `lstat`; section 3.4 and section 16 say what that changes. The review did not run Linux; the check of the pull request runs the frozen case 15 and the new cases 2 and 3 there before the merge.

**5. Section 13 and V5.** Honest and sufficient.

- *Can one run show the fix against the fault for a socket?* Yes, when that system answers for a socket as it did for a regular file. Under the stagings `mode` and `name` the fault was constant in H2, so case 5 would count 400 calls refused by the function, each with the mode of the socket read after it. Case 1 counts the same question without the function. When both count 0, the run shows only that nothing broke, and the third row says so. The fix does not rest on a count: it holds by construction and by unit case 8 on every machine.
- *What the run cannot show* is listed: another release, a socket with a listener under load, the user 0, and that a path that asks for no folder is never answered wrongly.
- *The row for unit case 86* is there (“Both targets passed, and another target or package failed…”): V4 is met, and 036 has the case. Its name in the log is `sys::tests::case_86_premise_2_one_hold_of_a_link_that_is_replaced`, which none of the three prefixes of V6 matches.
- *Can the main session take every row from the log alone?* Yes, with two readings: F2 (how a result line is matched to its target) and F4 (the one row with a choice).

**6. The amendments.** Each may be made as written. Each old text of 11.1 to 11.5 stands exactly once in its file at 07828a7 (searched): in the specification of 018 at the lines 7, 253, 258, 294, 308, 310, 330, 350, 354, 504, 552 and 632; in its test cases at 3 and 213; in the specification of 014 at 3 and 490; in its test cases at 3; in the specification of 135 at 11 and 305. The ids L5 and L-12 are free in 018. Every new text carries its mark, and each file gets a pointer paragraph. F5 and F6 are the two places where a text could be better. **No frozen test changes:** confirmed by reading the frozen files of `platform_mode` and `platform/atomic_write.rs`, and by the run: `platform` 64, `platform_mode` 27, `platform_open` 31, `platform_open_slash` 6 and `platform_walk` 24 passed against the change.

**7. The size.** It fits one pull request. The code is about 35 lines in three files, with about 25 lines of comment; six unit tests; one new target of about 550 lines; and about 20 changed lines in five documents. A reviewer reads that in one session. The 840 lines of the specification are mostly the record of what is known and the table of outcomes, which the main session needs once. What a later reader does not need is the copy of the rules of the run (F8). Nothing has to be cut for the approval.

**8. The test cases.** Every statement has a case; the coverage table is complete. Each case can fail, with two that the design names itself: case 1 judges no answer and fails only by its controls, and the cases 2 and 5 pass against the function of main on a system without the fault. Unit case 8 and case 12 hold the change there: the review saw both fail with the rule taken out (`left: Some(20)`, `right: None`; `Rename` with the number 20). The longest socket path is the folder and 7 bytes with a folder of at most 80, so at most 87 bytes, below the limit of 104. Nothing sleeps, waits or reads a clock, and no case starts a thread or a process.

## What binds the sessions that follow

- **The acceptance test author.** Q1 to Q12 and the cases 1 to 6, six tests. The lines of Q11 go to `std::io::stderr()` in one write each. No existing file under `tests/acceptance/` changes. In Q9 an entry `t/lf` that is no symbolic link is removed before the link is made again.
- **The developer.** The shape of 7.3 and the six comment places of 7.4. The whole file `src/mode.rs`, its tests and their comments included, holds none of `unsafe`, `target_os` and `libc::`: the frozen case 22 of `platform_mode` reads the file. So the unit cases write the numbers of the system as numbers. The five amended documents, character for character.
- **The code reviewer.** Case 19, in a scratch copy. F1: no text of the diff says that the rename was read or seen to be wrong.
- **The publish session.** F2 for the report: the list of failed targets as Cargo prints it, the names of the failed unit tests, and the six lines of Q11.
- **The main session.** F2 and F4 when it reads V4 and V5.

## For the board

1. **164-api-socket-mode depends on 037.** Confirmed.
2. **No row `038-platform-write-slash-macos-26`.** `write_atomic` is part of 037 (ruling 2).
3. **No row for `pero-wrapper` now.** If the run of 037 counts `the file behind the link replaced` or `the link replaced` for `rename(n, lf/)`: one task for `pero-wrapper` at ordinary priority, which covers `write_result` in `crates/pero-wrapper/src/newfile.rs` and the two renames of `LogFile` in `crates/pero-wrapper/src/logfile.rs` (F3). 126 removes the first only.
4. **A note for 029-platform-write-atomic-new-file:** the check of N2 stays in front of everything that 029 adds, and AW6 of 014 has a second half from 037 on (`spec.md`, section 14).
5. **A note for 126-wrapper-platform-opener:** when the wrapper writes through `write_atomic` again it has the rule with it; the renames of `LogFile` are not in its scope today.
6. **A note for 164-api-socket-mode:** section 14 of the specification, points 1 to 5, with F9.
7. **036 and 037** do not wait for each other. They are published one at a time, and the macOS run of 037 can fail unit case 86 until 036 is merged; V5 has the row. In `crates/pero-platform/src/open.rs` the two can meet only at the lines 19 to 21 and 249 of main 07828a7.
8. **No row for `pero-ops` or `pero-preflight`** (ruling 3). If the run counts a socket for `symlink_metadata(s/)`, the fourth row of V5 makes the search of the product a task; `trim_with` and the two looks of the preflight check belong to it.

## For the person

- **Which releases of macOS Pero supports.** The concept names none. This is the fourth task that only the runner with macOS 26 caused, and the loop runs macOS 27.
- **`write_atomic`** answers a path that ends in `/`, or whose last part is `.` or `..`, with `NoFileName` from this task on. No code of the product gives it such a path. Nothing is asked.
- **What is known and what is not.** For a regular file the wrong answer of the system was seen. For a socket and for a rename nothing was seen: the fix closes what the code allows, and the one run on macOS 26 says whether that system does it. If no runner is free, the task is merged on the Linux check and the first night run decides.
- **The rules of the run on macOS 26 now stand in four specifications** (F8). One standing text would shorten the next such task; `CLAUDE.md` is the person’s to change.

## What the review read, built and ran

Read: the three documents of the task and its section of `docs/open-questions.md`; `mode.rs`, `fs.rs`, `open.rs`, `walk.rs`, `lib.rs` and the files of `sys/` in `crates/pero-platform/src/`; every call on a path in the other crates, by search, and the code around each; the specifications of 018, 014 and 135 at the places that section 11 names; the frozen files `tests/acceptance/tests/platform_mode/links.rs`, `source.rs` and `tests/acceptance/tests/platform/atomic_write.rs`; the log of run 53061345296; the rows of the board for 029, 036, 037, 126 and 164.

Built, in a scratch copy of the tree of 9978afc under `target/dr1-037/`, with a build folder of its own: the code of 7.3, the comments (4), (5) and (6) of 7.4, five unit tests that hold the rows of the unit cases 7 to 12, and a one-file target with the fixed rows of the cases 2, 3, 4 and 6 and the staging `name` of the cases 1 and 5 with 200 rounds. A variable of the scratch copy takes the rule out. Nothing of it is committed.

Ran, on macOS 27.3.1, arm64, as an ordinary user:

- The unit tests of `pero-platform` with the change: 127 passed, the five of the review among them.
- The five unit tests with the rule taken out: three passed; the test of case 8 failed with `left: Some(20)`, `right: None`, and the test of case 12 with `Rename` and the number 20 for `f/`.
- The acceptance targets with the change: `platform` 64, `platform_mode` 27 (its cases 15, 22 and 25 among them), `platform_open` 31, `platform_open_slash` 6, `platform_walk` 24, and the target of the review 5: all passed. The counts of the staging `name`: 200 `NotADirectory` for each of the three questions and for the rename; 200 refused by the system and 0 by the function for each of the three calls. All 30 calls of case 2 were refused by the system.
- `platform`, `platform_mode` and the target of the review with the rule taken out: 64 and 27 passed; in the target only case 6 failed, with `Rename` and the number 20 for `t/f/`.
- `cargo doc -p pero-platform --no-deps` with warnings as errors: clean.

Not run: anything on macOS 26 or on Linux; the stagings `plain` and `mode`; the stand-in for the fault of case 19; the tests of `pero-state`, `pero-wrapper` and `pero` (their paths were read instead); the lint; `scripts/check.sh`. The counts above say what macOS 27 answers and nothing about the system of the runner.

`~/.pero` did not exist at the start and at the end. No container was started. 61 GiB were free before the build. The build folder of the scratch copy was cleared with `cargo clean` (1.5 GiB).

## Leftovers

None is tracked by git, and none can be removed with the commands that `CLAUDE.md` lists. All are under `target/dr1-037/` in the worktree of the task and go with it:

- `tree.tar` and `tree/`: the scratch copy with the prototype (its build folder is gone: `cargo clean` removed it);
- `unit-rule.txt`, `unit-norule.txt`, `acc-rule.txt`, `acc-norule.txt`, `doc.txt`: the outputs of the runs.

The designer’s folder `target/design1-037/` was read and not written to.
