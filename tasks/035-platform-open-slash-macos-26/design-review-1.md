Verdict: approved

# 035-platform-open-slash-macos-26: design review 1

Reviewed: `spec.md` and `test-cases.md` of design iteration 1, at b24d779, with `notes.md` and the section `## 035-platform-open-slash-macos-26` of `docs/open-questions.md`. Read against `CLAUDE.md`, `docs/concept.md`, the code of `crates/pero-platform/src/open.rs`, `mode.rs` and `sys/`, the callers in `crates/pero-config/src/links.rs` and `crates/pero-platform/src/walk.rs`, the frozen targets `platform_open` and `platform_mode`, and the specifications of 135, 026, 034 and 018.

No P0, P1 or P2 finding is open. Ten P3 findings follow; none blocks. Where a P3 leaves a row of section 13 open, the ruling on point 5 says how it is read, so that nobody has to interpret.

One fact changed while this review ran: main moved from 723da82 to f0ba9cf, and **028-platform-link-walk is merged** (pull request #59). The review checked the design against both.

The concept says nothing about symbolic links, about a `/` at the end of a path, or about a release of macOS (“Linux and macOS are supported”). So the references below are to `CLAUDE.md` and to the specifications that the design amends.

## Findings

### P0, P1, P2

None.

### P3

1. **P3. V5 has no row for a failure of `platform_open` other than case 15 with `Ok`.** `spec.md`, section 13, V4 and V5; `CLAUDE.md`, “Tests” (a failure of merged code of another task gets a fix task, and the current task waits). V4 asks for `ok. 31 passed` of that target. A swap case (24, 25, 43, 44) that names an answer, as in run 52986044610, a swap case that the watchdog ends, or case 15, 16 or 21 with an answer other than `Ok` fails V4 and has no row; the specification of 034 had rows for the first two. A count of “anything else” in case 1 for a question with `l/` or for `metadata(ls)` has no row of its own either. Resolved by the rows of ruling 5; the same gap was finding 2 of the design review of 034.
2. **P3. V6 and the row “another target or package failed” name the same outcome.** `spec.md`, section 13, V4 (“What other targets did in that run is no part of the condition”), the eleventh row of V5 and V6. The unit tests of `pero-platform` are a package of that run: by the row a failure there merges, by V6 a failure of the cases 7 to 11 does not. Resolved by saying that V6 is read first (ruling 5).
3. **P3. Section 13 says that a start of `check-macos` waits for the person.** `spec.md`, section 13, “What is on record”, V2 points 3 and 5, V4 (“a start was refused”), and section 17, point 2 for the person; `CLAUDE.md`, “Push once per task”, which asks the approval for the push. By the main session the command ran without a prompt in this loop for 034, 139 and 028. No row depends on the sentence: the session issues the command once for a start either way.
4. **P3. The texts on 028 are overtaken.** `spec.md`, section 13, V7; section 14, the note on 028 (“code review 2; pull request #59 open”, and point 3, “read from the two changes and not tried”); section 17, point 5 for the person; section 18; and F12, M1, M2 and 7.4, which count lines against “main 723da82”. 028 is merged, so the branch of this task holds it when it is published, and lines 186 to 188 of `open.rs` are those of 028 on main. The reading case 14 has the exception already (“apart from what 028 has changed in them if it was merged first”); F12 has not. This review tried what was only read (rulings 3 and 6).
5. **P3. The proposed task is named with an id that is taken.** `spec.md`, section 15, the table of the proposed task; `CLAUDE.md`, “Main session and the board”. The board gave 036 to another task. By ruling 6 the row is `037-platform-mode-slash-macos-26`.
6. **P3. Two sentences of the interface become incomplete and are in neither list.** `spec.md`, 7.4 (four places) and 11.1 (twelve texts), against 7.2 and E2 as amended; `tasks/135-config-secrets-open/spec.md`, W5 (a public item has a comment with the meaning of sections 4 and 5). The comment of the variant `OpenError::Io`, “The system refused the open, or did not say what was opened.”, and of its field `source`, “The error of the open, or of the question to the opened handle.”, stand in `crates/pero-platform/src/open.rs` and in section 4 of the specification of 135. From 035 on a third source exists, the one the function makes. Resolved by a fifth place in 7.4 and one more text in 11.1; until then both stay as they are (see “What binds”).
7. **P3. One sentence of 135 on the order of `open_regular` is not amended.** `spec.md`, 11.1 (j) and 11.2 (b), against `tasks/135-config-secrets-open/spec.md`, section 7, “From the handle”, point 2: “A reviewer reads that `open_regular` is the open and then `look` (case 30).” R4 and case 30 get `opened_answer`; this sentence keeps the old order.
8. **P3. An amended text names a release that a later run can prove wrong.** `spec.md`, 11.1 (l) (“it was never seen on macOS 27 or on Linux”), against D13 (“No text names a release that a later run could prove wrong”). The comment of 7.4 has the wording that holds, “on one release of macOS and not on the next”. The same was finding 4 of the design review of 034.
9. **P3. No case holds the sentence on `Refuse` and a link whose own text ends in `/`.** `spec.md`, 7.4, fourth place, and section 16 (“With `Refuse` the system follows no link at the last part of a path that does not ask for a folder, so the rule of F2 covers every way to the fault that the reading knows”), against Q9 and Q10. Every staging makes `t/ls`, and only `std::fs::metadata(t/ls)` is asked. A control `open_regular(t/ls, Refuse)` that must be `NotRegular` with `Link` would hold the sentence on every machine and on the runner. This review ran it: `Link` on macOS 27.3.1 and on Linux. It is not for the author to add (Q6 and Q10 bind the six tests and the five calls); it is for the backlog, or for the designer if the task returns to design.
10. **P3. The heading of the section in `docs/open-questions.md` follows the line before it without an empty line.** `docs/open-questions.md`, the line `## 035-platform-open-slash-macos-26`; `CLAUDE.md`, “Source of truth”. The section of 034 above it has the same form.

## Rulings on the seven points

### 1. The level, and who can reach it

**P1, not P0. Confirmed by reading the callers, not from the specification.**

- On main f0ba9cf, `open_regular` is called in two places outside tests: `open_step` in `crates/pero-config/src/links.rs` and the open of `open_walked` in `crates/pero-platform/src/walk.rs`. Both pass `LastLink::Refuse`. `LastLink::Follow` stands in one unit test of `pero-config` and in tests only. `open_walked` has no caller in the product yet.
- Both give the function a walked path. Both walks start from `/` and add one name at a time with `with_name`; a part that is empty, `.` or `..` and every link is resolved by the walk itself before the open. So the path ends in a name. The one walked path that ends in `/` is `/` itself, which asked for a folder before and is refused as one. A path of an operator that ends in `/` or `/.` becomes a mark, which the walk asks of the system as `<walked path>/.` with a question, never through `open_regular`.
- So no secrets file and no workflow file can be read today through a link that must be refused: 3.2 of the specification holds. The level is that of D1: the function contradicts L2 and K1 of 135, and no code of the product can reach the contradiction. It would be P0 in the first caller that passed the path of an operator on unchanged, as 3.3 says; that is why the fix belongs in the function.
- `set_socket_mode` has no caller outside `pero-platform` on main.

### 2. The remedy

**The rule holds by construction.** F3 does not rest on any answer of the system: `asks_for_a_folder` reads the bytes of the path and nothing else, `opened_answer` is the only way to an `Ok` (F11), and for a path that asks for a folder it returns no `Ok` whatever `look` said. After a failed open, `failed_answer` names only `Folder` (F7), so a question that the same fault answers wrongly cannot bring a file or another kind back. The call asks the system nothing new (F9). The frozen case 26 forbids `unsafe`, `target_os` and `libc::` in the file, and the rule needs none of them.

The paths that were tried against the rule:

| Path | By F2 | What holds it | Cases |
| --- | --- | --- | --- |
| Several slashes: `l//`, `l///` | Asks: ends in `/` | F3, F5, F7 | A 2 (tail `//`); U 7, 8 |
| `l/./` | Asks: ends in `/` | F3, F5, F7 | A 2 (tail `/./`); U 7, 8 |
| A dot behind a slash: `l/.` | Asks: last part `.` (D5) | F3, F5, F7 | Frozen 15; A 2, 6; U 7, 8; A 1 counts `symlink_metadata(l/.)` |
| `l/..` | Asks: last part `..` | F3, F5, F7 | A 2 (tail `/..`); U 7, 8 |
| An empty last part | The same as “ends in `/`” | F2 | U 7 |
| Only `/`, `//`, `/.`, `/..`, `.`, `..`, `./`, `../` | Asks; a folder on every system | F4, F10 (b) | A 3 (b); U 7, 9 |
| The empty path | Does not ask; the system refuses it as before | F2, F8 | Frozen 20; U 7 |
| Bytes that are not UTF-8 | Read as bytes | F2 | U 7 (`0xff`) |
| Names with dots: `...`, `a.`, `.b`, `..c`, `d..` | Do not ask; opened as before | F2, F8 | A 5; U 7, 10 |
| A link in the middle of the path | Followed by the system for both modes, as L3 of 135 says; the last part decides | F8 | Frozen 19 |
| A link at the last part whose own text ends in `/`, with `Refuse` | Does not ask. The open has `O_NOFOLLOW` and follows no link at the last part: `NotRegular` with `Link` | L2 of 135; section 16 | No case (finding 9); run by this review |
| The same, with `Follow` | Does not ask. The system follows the link, and by the reading of 4.3 it can then open the file: the function hands it out | **Not covered, and said so**: D12, section 16, the fifth limit of 7.4, the point of 11.1 (l) | A 1 counts `metadata(ls)`; a row of V5 |
| `Follow` against `Refuse`, for a path that asks for a folder | The same rule (D4) | F3 | A 2, 3, 4, 6 in both modes |

So for `Refuse` nothing passes the rule and still reaches the behaviour: the system follows a link at the last part only for a `/` behind it or for a dot, and both ask for a folder by the text. What that rests on is `O_NOFOLLOW` for a last part that is a name, which held in the failing run (H4, and the 183 532 calls of case 43 in H7). For `Follow` one way stays open, the text of a link that the system follows. It is a limit that the design writes down in four places, `Follow` has no caller in the product, and closing it means reading every link, which is the walk. Leaving it is right for this task.

Of the six remedies, (a) is the one that holds without the system; the reasons against (b) to (f) in section 6 stand. In particular (f), a limit that lets the frozen case allow `Ok`, would take L2 back for the one answer that `Refuse` exists to exclude.

### 3. What the rule changes for a path that is valid today

**Nothing, on a system that refuses such a path itself.** A path that ends in `/`, or whose last part is `.` or `..`, names a folder or nothing on both systems, so the two branches that the rule adds (an `Ok`, or a kind other than `Folder`, for such a path) are not reached there. No frozen line changes.

- The frozen cases that give the function a path that asks for a folder are 15, 16 and 21 of `platform_open`. None expects `Ok` or a kind other than `Folder`. `expect_io` compares the bytes of the path and `source.kind()` only, so the `Io` of F5 is the answer that case 15 expects.
- Case 15 of `platform_mode` gives such paths to `set_socket_mode`, which this task does not change. Case 25 of `platform_mode` and case 26 of `platform_open` read `open.rs` as a text; the four places of 7.4 keep what they hold.
- The unit test of `pero-config` that calls with `Follow` and a `/` at the end (case 41 of 136) and the walks of `pero-config` and of 028 get the answers they got.
- No statement of 135, 026, 034 or 018 is contradicted beyond those that section 11 amends and the two sentences of the findings 6 and 7. 026 and 034 are records; 018 is about another function.

By a prototype, in a scratch copy with the code of 7.3, the comment of 7.4, the unit cases 7 to 11 and a one-file prototype of the six cases (“What was run” has the numbers): every frozen target that was run passed unchanged, on macOS 27.3.1 and on Linux, on the base 723da82 and on main f0ba9cf with 028.

### 4. The amendment of 135 in place

**The right way, and marked.** 026, 136 and 034 amended 135 in the same way, and a reader of 135 must find the rule where the statements are: a second document that overrides O5 to O7 would leave 135 saying what the function no longer does.

- The pointer paragraph of 11.1 (a) names the run, the reason, and every changed place; the list agrees with the twelve texts (b) to (m). The pointer of 11.2 (a) agrees with its two texts.
- Each new text carries “(Text of 035: …)” or, in a table row, “(text of 035)”, and says which words are new; L2 quotes the words it replaces.
- Each old text stands exactly once in its file, at the lines the design names. 028 did not touch the two files, so that holds on main f0ba9cf as well.
- Not amended and no longer exact: the two places of the findings 6 and 7. The words of finding 8 are a matter of wording.

### 5. The premise case and the condition of the merge

**Honest, and usable with the three readings below.** Section 13 says in its own words what the main session asked: “A run in which case 15 passes therefore shows nothing by itself: two runs passed with the fault in place”, and “What makes the fix hold is not a count.” The fix holds by F2, F5 and the unit case 8, on every machine; the run adds facts about that system and can show the fix against the fault only when case 1 or case 6 counts it. The row for a run that met nothing says so on the board and reads the next nightly runs. That is the most one push can give.

The premise case judges no answer of the system, so it cannot make main red by what the runner answers; it fails only by its own control and the start check of the staging `mode`. That is the form that 139 used.

The table of V5 is read with these additions, which close the findings 1 to 3:

| Outcome | What follows |
| --- | --- |
| A unit test of `pero-platform` failed whose name begins with `open::tests::` | V6, read before every row: no merge; a finding against the statement that the case names; development |
| Another unit test of `pero-platform` failed, or another target or package | The eleventh row of V5: V4 is met when both targets passed; each such target gets a top-priority fix task of its own |
| `platform_open` failed in case 15, 16 or 21 with an answer other than `Ok` | No merge. A finding, P1, against F4, F7 or F10, with the message. Development |
| `platform_open` failed in any other case that names an answer | No merge: V4 is not met. A finding with the message. For the path of such a case F8 says that the answer is that of main; development says whether the function is as specified for it. When it is, the failure is not of this task: a top-priority fix task of its own, and this task waits for it (`CLAUDE.md`, “Tests”) |
| A swap case of `platform_open` was ended by the watchdog and names no answer | As the row of V5 of 034: with all numbers still rising, reported, and for the merge it is “no run showed the targets”; with numbers that stand, no merge and a finding P0 with the output |
| Case 1 counts “anything else” for a question with `l/` or for `metadata(ls)` | No row of its own: the first three rows decide by the other counts. The line, with its `<first>`, goes to the board |
| The start of the workflow | The session issues `gh workflow run` once for a start, as V2 point 3 says. Where the command runs without a prompt, nothing waits and nothing else changes; “a start was refused” then does not arise |

With these every outcome has what follows it, and the main session can act on each row from the report of V3 alone: the `test result` lines, the names of the failed tests, the six lines.

V7 is overtaken (finding 4): the branch of this task holds 028 when it is published. A failure of a test of 028 in that run is the second row above.

### 6. `set_socket_mode`, and 028

**The row is confirmed, as `037-platform-mode-slash-macos-26`. 035 is not widened.**

| Id | Scope | Depends on |
| --- | --- | --- |
| `037-platform-mode-slash-macos-26` | Part “Platform” (crate `pero-platform`). `set_socket_mode` of 018 judges its path on macOS with one look, `std::fs::symlink_metadata`, and changes the entry by its numbers. By the reading of 035 that look can name the socket behind a link for a path that ends in `/`, and the mode of that socket is then changed, against L2 of 018. Not seen: the frozen case 15 of `platform_mode` has that shape and passed in every run. No caller in the product. Its design gives `set_socket_mode` the rule of 035, a path that asks for a folder changes no mode, amends 018 in place, and reads `write_atomic` for the same question | 035 merged, for `asks_for_a_folder` and for the line of its case 1 on the runner |

- *Why a row and not a part of 035.* It is another function, with a specification (018) and a frozen target of its own; its answers for such a path are not those of `open_regular` (`NotASocket` with `Folder`, an `Io` of another error type); and its design has to read `write_atomic` too. Nothing of it was seen, and nothing in the product calls it. 035 fixes a failure that was seen and is top priority; taking 037 in would add a second set of amendments and cases and cost a design round for a hazard that nobody can reach today.
- *Why not struck.* By the reading the exposure is a change and not a read: the mode of a socket behind a link, in a function whose point is to follow none. L2 of 018 promises the refusal as L2 of 135 did, and the remedy is a few lines once 035 is merged.
- *Its priority.* Ordinary. It is top priority at once when the run of 035 shows either of the two rows that V5 has for it: case 1 counts a regular file for `symlink_metadata(l/)`, or case 15 of `platform_mode` fails with `Ok` or a changed mode.
- *What must wait for it.* The first task whose code calls `pero_platform::set_socket_mode` depends on 037. The main session writes that on the row of that task when it comes.

**028 does not wait for 035, and the question has answered itself: 028 is merged** (main f0ba9cf). There was no reason against the two side by side: `open_walked` gives the function a walked path, which never asks for a folder, so no answer of 028 changes; and the two changes of `open.rs` do not meet. Tried by this review: the branch of 035 merges with main f0ba9cf without a conflict, the comment of 7.4 merges with the three lines of 028 without a conflict, and on main f0ba9cf with the prototype the unit tests of `pero-platform` and the target `platform_walk` pass. Until 035 is merged, a macOS run of any branch can fail in case 15 of `platform_open` by chance; that is this fault and opens no new task.

### 7. The size

**One pull request, read in one session.** About 45 lines of code and 21 lines of comment in one file, five unit tests, one new target of about 550 lines, and fourteen marked texts in two documents. No new dependency, no change of a manifest, of `sys/`, of `lib.rs` or of a frozen file. The task stays in its crate; the documents of 135 are specifications of the same function. Nothing of the second or third wave is built.

## What binds

### The acceptance test author

- Writes the folder `tests/acceptance/tests/platform_open_slash/` and nothing else under `tests/acceptance/`; `tests/acceptance/Cargo.toml` stays as it is. Cargo found the target by its folder in the prototype of this review.
- Six tests, one for each of the cases 1 to 6, with the number in the name (Q6). No seventh: the control of finding 9 is not added.
- Q1 to Q12 and the rows 1 to 6 of `test-cases.md` as they are written: the entries, the calls, the order within a round, 200 rounds as a constant, no environment variable, no thread, no sleep. Paths are joined and compared as bytes (Q3).
- The lines of Q11 word for word, written to `std::io::stderr()` directly. Case 1 fails only by its control and by the start check of `mode`; no count fails it. In case 6 any split of the 200 between the system and the function passes.
- In row (c) of case 3 the rights of the folder are given back before any answer is judged (Q2).
- From the specification only; the implementation is not read.

### The developer

- Changes `crates/pero-platform/src/open.rs` (the code of 7.3, the four places of 7.4, the unit cases 7 to 11), the two documents of 135 by section 11, and `notes.md`. Nothing else: not `sys/`, `lib.rs`, `mode.rs` or `walk.rs`, no manifest, no file under `tests/acceptance/`.
- The public interface is that of 7.1 (F1). The three private functions have the names and signatures of 7.3, and the constant has its text (F11).
- The four places of 7.4 character for character. Lines 176 to 198 stay as main has them now, with the three lines of 028 (the exception of the reading case 14 is the reading of F12). M1 and M2 are read against main as it stands when the work is done: no line of the two documents of 135 changes beyond section 11.
- The comment of the variant `OpenError::Io` and of its field `source` (finding 6), and the sentence of finding 7, stay as they are in this task. They are for the backlog.
- The texts of section 11 character for character, with their marks and the two pointer paragraphs.
- The unit cases compare a path in an error by its bytes, as `test-cases.md` says. They stand in the test module of `open.rs`, so their names begin with `open::tests::`, which is what the first row of ruling 5 reads.
- The stand-in of case 22 is never committed.

### The code reviewer, the integration tester and the publish

- Case 22 is run by the code reviewer in a scratch copy under `target/`; it is the only run before the runner in which `open_regular` itself refuses an opened file.
- The cases 17 and 21 put the six lines into `integration-N.md` (V1).
- The publish session follows V2 and V3; the main session reads the run by V5 with the rows of ruling 5.

## What was run

Everything ran in scratch copies under `target/dr1-035/` of the task worktree, which git ignores. **Neither system is macOS 26**, and no run of this review met the fault: every refusal that was counted was one of the system.

The prototype: the code of 7.3 as the specification prints it, the four comment texts of 7.4, the unit cases 7 to 11 as `test-cases.md` has them, and a one-file target with the six cases and the lines of Q11, plus one test of this review for finding 9.

On the Mac of the loop, macOS 27.3.1, arm64, an ordinary user:

| What | On the base 723da82 | On main f0ba9cf, with 028 |
| --- | --- | --- |
| Unit tests of `pero-platform` | 90 passed, the cases 7 to 11 among them | 120 passed |
| `platform_open` | 31 passed | 31 passed |
| `platform_mode` | 27 passed | 27 passed |
| `platform_walk` | not on that base | 24 passed |
| The prototype target | 6 cases and the extra test passed, in about one second | the same |
| `cargo test -p pero-config` | 128 passed, case 41 of 136 among them | not run |
| `config_links`, `config_open`, `config_secrets`, `config_sources` | 20, 31, 64 and 60 passed | not run |
| `cargo clippy -p pero-platform --lib -- -D warnings` | clean | not run |
| `cargo doc -p pero-platform --no-deps`, warnings as errors | clean | not run |

- Case 1 counted `200 NotADirectory, 0 a regular file, 0 anything else` for each of the five questions in each staging; case 6 counted `200 refused by the system, 0 refused by the function` for each of the three calls in each staging. The lines of the two cases came mixed, so the two ran beside each other as Q8 intends.
- The extra test: `open_regular(t/ls, Refuse)` was `NotRegular` with `Link`, and `open_regular(t/ls, Follow)` was `Io` of the kind `NotADirectory` with a number of the system.
- Merges, in memory: the branch of the task with main f0ba9cf, and before that with the branch of 028 and with main 5390cdd, each without a conflict. `git merge-file` of the prototype `open.rs` with the `open.rs` of 028: no conflict; main has that file unchanged.

On Linux, `ubuntu:26.04` in a container, kernel 7.0.12-linuxkit, arm64, 12 processors, rustc 1.101.0, an ordinary user, the tree read-only, on the base 723da82:

- Unit tests: `pero-platform` 84 passed, the cases 7 to 11 among them (the six tests of the macOS branch are not built there); `pero-config` 128 passed.
- `platform_mode` 27, `platform_open` 31 and the prototype target 7 passed, with the temporary folders on ext4 and again on tmpfs. The counts of the cases 1 and 6 were as on the Mac in every staging, and the extra test passed.

Read, not run: the three logs of the runs and the outputs of the stand-in in the scratch of the design (`target/design1-035/`), which agree with H1 to H9 and with P4; the callers on main and on the branch of 028; the frozen targets `platform_open` and `platform_mode` in full; the specifications of 135, 018 and 034 where the design touches them; `.github/workflows/check-macos.yml`.

## Not verified by this review

- Nothing ran on macOS 26. The way of the function that refuses an opened regular file ran only in the unit cases 8 and 9.
- The sources of the kernel were not read by this review. Sections 4.2 and 4.3 stand as the reading of the design; the remedy does not rest on them (D2), and no ruling above does.
- The stand-in of case 22 was not run again; the outputs of the design were read.
- `scripts/check.sh` as a whole, `cargo fmt`, the linter over the test targets and the lint for the target of the other system were not run on the prototype.
- On main f0ba9cf only the targets of the table were run, and nothing on Linux.

## Leftovers

Nothing in the tree; `git status` is clean apart from this file. In the scratch folder `target/dr1-035/` of the worktree, which git ignores: the two copies of the tree (`tree/`, `tree2/`) with their archives, both cleaned with `cargo clean`; the two scripts of the container run under `linux/`; and the outputs of the runs. On the volumes of the loop: the empty folders `dr1-035/tmp` on `pero-linux-ext4`, and the folder `u035` on `pero-linux-target-137`, cleaned with `cargo clean`. No container is left.
