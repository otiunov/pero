# 034-platform-open-macos-26: specification

Design iteration 1.

A top-priority fix task for a red main: the frozen swap cases 24 and 25 of the acceptance target `platform_open` (tasks 135 and 026, crate `pero-platform`) failed in a run of the workflow `check-macos` on a runner with macOS 26. Each failure names an answer, so neither is flaky and neither is run again to make it pass.

**The cause is not established by a run of this design.** Nothing in this loop runs macOS 26: the Mac of the loop has macOS 27, where the answer never came, and a container gives Linux only. The design rests on the log of the failing run, on the code of `open_regular`, on what the design of 139 read of the sources of that system, and on runs of the changed tests on macOS 27 and on Linux. Section 3 keeps apart what is deduced, what is inferred and what is unknown, and section 11 says how the one place that has that system, the runner of GitHub, decides.

## 1. Scope

The board line: the target `platform_open` is red on the macOS runner of GitHub in the cases 24 and 25, which `open_regular` answers with `Io` of the kind `InvalidInput`; find the cause and make the target green there.

In scope:

- The cause of the two failures, as far as it can be known here (section 3).
- The remedy (sections 4 and 5): the answer is an answer of that system and a documented limit of `open_regular`; the function does not change; the two frozen cases allow the answer on macOS.
- The documentation comment of `open_regular` (section 6), the change of the frozen tests (section 7, `frozen-change.diff`), and the amended texts of 135 and 026 (section 9).
- How the fix is shown on the runner under “Push once per task” (section 11).

Out of scope, each with its place:

- `config_links` and `config_open`, red in the same run: task 139.
- A walk that follows no link through the system, and a second attempt after an answer that is none: 139 for `pero-config` as it is, 028 for `pero-platform` (section 12).
- Removing `LastLink::Follow`: a decision of the person, with 028 (section 5, remedy (c)).
- Every other place of the product that lets the system follow a link (3.6): no change here.
- A swap case of `platform_open` for a replaced link above the last part of the path (D8).

## 2. What happened

- **F1.** Workflow `check-macos`, run 52986044610 of 2026-12-31, on main 76c2cb5, started on request, job `check (macos-latest)`, step `Build, formatting, linter and tests`, runner image `macos-26-arm64`. The check ran every target (`--no-fail-fast`, task 005). Three targets failed: `config_links` and `config_open`, which are 139’s, and `platform_open`.
- **F2.** `platform_open` ran 30 tests: 28 passed and 2 failed, in 2.46 s.
- **F3.** Case 24 (`Follow`; the name `t/p` is in turn a symbolic link to the regular file `t/y` and one to the regular file `t/x`). The first round failed. Its line: `11 calls returned, 206 moves, 4 times (a) Ok(0600, me, 10) whose file gives ten bytes x, 6 times (b) Ok(0640, me, 20) whose file gives twenty bytes y, 0 times (c) on Linux only: NotRegular(Folder) with the path t/p`. The message: `case 24: call 11 of the reader gave an answer that is not allowed: Io { path: "<t>/p", source: Os { code: 22, kind: InvalidInput, message: "Invalid argument" } }`, where `<t>` stands for the temporary folder of the round.
- **F4.** Case 25 (`Follow`; the name is in turn a symbolic link to the named pipe `t/q` and one to the regular file `t/x`). The first round failed: `868 calls returned, 233 moves, 406 times (a) …, 461 times (b) NotRegular(NamedPipe) with the path t/p, 0 times (c) …`, and `case 25: call 868 of the reader gave an answer that is not allowed:` the same `Io`.
- **F5.** In the same run, in the same target: case 43 (`Refuse`; the name is in turn the file `t/y` itself, by a hard link, and a symbolic link to `t/x`) passed with `182540 calls returned, 4045 moves`, and case 44 (`Follow`; the name is in turn one of two files itself, by hard links) passed with `40000 calls returned, 2670 moves`. Neither met an `InvalidInput`: each stops at the first answer that it does not allow.
- **F6.** The same tests pass on the Mac of the loop (macOS 27.3, APFS) in every local check since 026, and on Linux. In the runs of this design (section 10) the answer came 0 times in 80 000 calls of the two cases on macOS 27.
- **F7.** The design of 139 established from the same run (its specification, section 2; read by this design, not measured again): on that runner `std::fs::read_link` of a symbolic link that a rename is replacing can answer `InvalidInput` (B1 there); a question or an open that lets the system follow such a link can answer the same (B2); `std::fs::symlink_metadata` of the link itself was not seen to (B3). It also read the published sources of the kernel of macOS (F5 there): `readlink(2)` answers `EINVAL`, the number 22, for an entry that is no link and when the file system returns that number for the read of the text; a path lookup that comes to a link reads its text through the same routine and returns its error as the error of the whole lookup; `lstat` does not call it. The sources of APFS are not published.

## 3. The cause

### 3.1 Where the function can answer `Io`

`open_regular` (`crates/pero-platform/src/open.rs`) builds an `OpenError::Io` in two places and nowhere else:

- **P1.** The open failed. The path is then asked once what it names (O7 of 135: `std::fs::metadata` with `Follow`, `std::fs::symlink_metadata` with `Refuse`). When that question fails or names a regular file, the call is `Io` with the path as given and **the error of the open**. The error of the question is never returned.
- **P2.** The open succeeded and the one question to the handle (`File::metadata`) failed: `Io` with the error of that question.

The function reads no error number and names none (E2 of 135): it passes the error of the system on. That is why the answer came out as `Io`, and by the specification of 135 it is the right variant for an error of the system that names no entry kind.

### 3.2 The two failures

- **Deduced.** The source in F3 and F4 has a number, so the system made it: the one `InvalidInput` that `std` makes itself, for a path with a NUL byte, has none (case 20 of 135), and the path was `t/p`. The number 22 is `EINVAL`.
- **Deduced.** It is P1 or P2. In P2 the system would have refused to say what an open handle is, with `EINVAL`, for a handle of a regular file or of a pipe that nobody changes: no path is looked up there. Ruled out by reading, not by a run.
- **Inferred.** So it is P1: the system call `open(2)` of the name `t/p`, for reading, with the flags of 135 and without the flag that refuses a link, answered `EINVAL` while a rename replaced the symbolic link under that name by another. This is B2 of 139 met directly, and F7 gives a way in which it can arise: the lookup of the open came to the link, read its text, and the read of the text failed with that number. In case 24 both links lead to regular files, so the question of O7 can only fail or name a regular file, and every such open becomes this `Io`. In case 25 the question meets the pipe about half of the time and the call is then `NotRegular` with `NamedPipe`, an answer that the case allows: there an unknown share of the 461 answers (b) may hide such opens, which is why the case went 868 calls before it failed and case 24 only 11.
- **Inferred, the mechanism below.** The reader found the old link, the rename removed it, and the file system refused to give the text of the removed link (N1 of 139). Nothing here can show it.

### 3.3 Unknown

- The mechanism inside the file system, whose sources are not published.
- Whether it is that release of macOS, the virtual machine of the runner or its volume. On macOS 27 on real hardware it never came.
- How often it comes and how long it lasts. The cases stop at the first such answer.
- Whether that system gives other answers in these cases. The widening of section 7 allows exactly the one that was seen, and the first run on the runner is the first run that goes on behind it (V5).
- P1 against P2, by a run.

### 3.4 What would prove or refute it on a host with macOS 26

A loop of the plain calls while a second thread renames links over the name, counting by number: (1) `open` with and without the flag that refuses a link, and the question to the handle after it, which separates P1 from P2; (2) the same with two hard links as a control, which must give no error; (3) the same with the replaced link one part above the last; (4) the volume and whether the host is a virtual machine. Without such a host, three lines say part of it in every run of the check: the line of the cases 24 and 25, which counts the answer from this task on (S8); line 3 of the premise target of 139, which counts `InvalidInput` for a question through a replaced link; and the unit case that the draft of 028 has for `open_regular` with `Refuse` on a name that is being replaced.

### 3.5 Where the answer can arise, by mode and layout

| Call | What is replaced | The answer `Io` with `InvalidInput` |
| --- | --- | --- |
| `Follow` | The last part: a link by a link | **Seen** (F3, F4) |
| `Follow` | The last part: a file itself by a file itself | Not seen in 40 000 calls of the same run (F5). By reading it cannot arise there: no text of a link is read |
| `Refuse` | The last part: a file itself and a link in turn | Not seen in 182 540 calls of the same run (F5). By reading the open does not read the text of a link that it refuses, and the question of O7 is then the one that B3 names |
| `Refuse` | The last part: a file by a file, a file by a pipe | Not seen: the cases 33, 34 and 38 of `config_open` passed in that run |
| Either | A link that stands for a folder **above** the last part | Not staged by any case of `platform_open`. Expected by reading: the system follows such a link with either mode (L3 of 135), so B2 reaches it. Seen only through the reads of `pero-config` on main, whose walked path could hold such a link (the failures that 139 fixes); which call answered there is not told apart |

### 3.6 Who can receive it today

| Caller | How it calls | Can it receive the answer |
| --- | --- | --- |
| `open_step` in `crates/pero-config/src/links.rs`, the only product caller of `open_regular` | `Refuse`, on the path that the walk of 136 made | Yes, through the last row of 3.5. On main the walk can put a replaced link into that path (139). After 139 only outside what the walk supports: a part of the walked path that was a folder when the walk asked becomes a link and is then replaced during the open |
| The same caller, what it does with it | | `Stop::Io` → `Refused::Io` → `SecretsError::Read { space, file, source }` or `WorkflowFileError::Read { path, source }`. No second attempt: only `NotFound` and “out of date” get one. The operator reads a typed refusal that names the file and carries the text of the system, `Invalid argument (os error 22)`. It names the file and the cause as the system gave it; it does not say that a link was being replaced |
| `LastLink::Follow` | No product caller. One unit test of `pero-config` (`links.rs`) and the frozen tests use it | No product path |
| The working directory of a step (124) | `std::process::Command::current_dir` in `pero-wrapper`, not through `pero-platform` | B2 can reach it; not this function, not this task (139, section 14, lists it) |
| `set_socket_mode` (018) | `std::fs::symlink_metadata` of the socket path, then a change by the numbers of the entry | No product caller yet. A replaced link above the socket would come out as `SocketModeError::Io`; not this function |
| `write_atomic`, the test clock, `/proc` | Paths of the data root or of the system | The condition on the operator for the data root stands (135, section 11); not this function |

## 4. Decisions

- **D1. The verdict: an answer of that system, and a wrong expectation of the frozen cases on macOS, not a fault of the function.** The cases rest on the row of section 14 of 135 that a symbolic link can be renamed over another entry “and a lookup of the name never fails meanwhile”. Run 52703623407 showed the row wrong on Linux (026), and run 52986044610 shows it wrong on macOS 26. The same section says what follows: “A wrong expectation in a frozen test is then a change through specification review.” The verdict rests on 3.1 and 3.2 and stays an assumption (A1) until a host shows the cause. *From:* the concept, “Platforms”: Linux and macOS are supported, and it says nothing of a path whose link is replaced; `CLAUDE.md`, “Tests”: a nightly run that ran and failed is a red main, and a frozen test changes through specification review; 135, section 14; 026, D1.
- **D2. The behaviour of `open_regular` does not change.** One call is one open (O8), the one question about the path only chooses an error (O7), no error number is read (E2). The answer is a refusal: nothing is handed out, so no wrong grant follows from it. Section 5 says why not otherwise. *From:* `CLAUDE.md`, “few moving parts”; 135 O7, O8, E2; 026 D2.
- **D3. The expectation is widened only as far as the system was seen to force it.** In the cases 24 and 25, and on macOS only, a fourth answer is allowed: `Io` with the path `t/p` whose source is an error of the system of the kind `InvalidInput`. It need not come. Linux keeps its three answers, the cases 43 and 44 are not widened, and no answer that the reading of 3.5 only predicts is allowed. The tests cannot ask which release of macOS runs them, so the answer is allowed on every macOS. *From:* 026 D3; T4 and T7 of 135.
- **D4. The shape of the answer is judged by the kind and by “has a number”, not by the number.** T7 of 135: of an `Io` a test compares the path and `source.kind()`. `raw_os_error().is_some()` tells an error of the system from one that `std` or a wrong function made, in the words of case 20 of 135. No test writes the number 22 down. *From:* 135 T7; `CLAUDE.md`, “Platform module”: other crates do not name what belongs to one system.
- **D5. A test of the judge, case 61.** It gives the judge of the new answer built answers, so its branch for macOS runs in every run on macOS and the refusal on Linux in every run on Linux, whether or not the system gives the answer. It learns the two numbers it needs from the system, as case 18 of 135 learns its number. It is the twin of case 58 of 026, which is unchanged. *From:* 026 D12.
- **D6. No new unit test, and no seam.** `open_regular` takes its system calls directly from `std`, and 135 binds that shape (R3 to R5, reading case 30). No stand-in can make the system answer `InvalidInput` to it. What the function does when an open fails with an error of the system and the path then names a regular file is P1 with any number, and the acceptance cases 20 to 23 of 135 hold it for three other errors. Adding a seam to test one more number would change the shape that 135 binds for no behaviour (D2). Section 10 says what is testable before the runner and what is not. *From:* 135 R3 to R5; 026 D9; `CLAUDE.md`, “Platform module”: the calls of the system stay in the one crate, as they are.
- **D7. No premise target and no line of the system for macOS.** The line of a case counts every allowed answer in every run (S8), so every run on any machine says how often the answer came in the cases 24 and 25. The release of macOS of a run is in the log of its job, where 139 read it, and the publish session reports it (V3). A line of the support that reads the release would be a third frozen change for a fact that the run already records. 139 has a premise target for its own premise; this task extends nothing of it. *From:* `CLAUDE.md`, the goal of few moving parts; 026 D6.
- **D8. No new swap case for a replaced link above the last part.** On Linux that layout has the third instance of K5 of 135, with an `Ok` of another file among its answers, and on macOS 26 its answers can only be guessed here. A frozen case written blind for a top-priority fix would be a second wrong expectation in waiting. The layout is asked of the system on every machine by the unit tests of 028 and staged against the walk by its target (section 12). It is a known limit (section 14). *From:* `CLAUDE.md`, “Tests”: a frozen test is written from an approved specification, and this one could not say what to expect; 026 D3.
- **D9. Every text keeps apart what was seen and what was read.** *Seen:* the last part of the path is a symbolic link that is followed and is replaced by another; the answer is `Io` with `InvalidInput`; nothing is handed out; on one release of macOS and not on the next. *Read, not staged for this function:* a replaced link above the last part, with either mode. *Not seen:* a path without a symbolic link, and a link at the last part that is refused. No text names a release that a later run could prove wrong. *From:* 026 D10.
- **D10. The amendments of 135 and 026 hold from the merge of 034**, in the way 026 amended 135 and 136 amended both: a pointer paragraph, the new text in place with a mark, and statements here that the files hold exactly the new texts (section 9). The developer applies them. *From:* 026 D8.

## 5. The three remedies

The main session asked for the alternatives with their costs, so that the person can choose. The recommendation is **(a)**, and sections 6 to 11 specify it.

| | (a) A documented limit; the two cases allow the answer on macOS | (b) `open_regular` opens again with a bound | (c) `LastLink::Follow` is removed |
| --- | --- | --- | --- |
| What changes | A comment; 15 lines of three frozen files and one new test; texts of 135 and 026 | The function; O8 and the reading case 30 of 135; a private seam and unit tests for the loop; and still the frozen change of (a) | The public interface of 135; 67 lines of seven frozen files that call with `Follow`, the cases 24, 25 and 44 among them; a unit test of `pero-config`; K4 and A2 of 028 |
| “The old file, the new file or a named refusal” | Holds for the function as before: the answer is a refusal that names the path. The reads of `pero-config`, which the decision of 2026-12-30 is about, get their second attempt from the walk (139 now, 028 later) | Holds as in (a). The bound makes the refusal rarer and does not exclude it, so the frozen cases must allow it all the same | Holds for the last part. Does nothing for a replaced link above the last part, which reaches `Refuse` too (3.5) |
| What a caller needs today | Nothing more: the only caller passes a walked path, and the layer that knows what the answer means, the walk, opens again | No caller needs it. 028 opens again around the function (its A2, at most 16 times); with (b) inside, that becomes 16 times 16 | No product caller uses `Follow`, so none loses anything; none gains anything either |
| Against 028 | 028 stands as designed: signature, types and behaviour are unchanged | 028 must drop or re-reason its own loop; `EINVAL` has other causes, which the function cannot tell from this one, and it would open again for each | 028 calls with `Refuse` only and would be simpler by one argument; its documents change |
| “Few moving parts” | No new part | A loop, a bound and a seam in a function whose point was “one open, one question” | One part less, after a large change |
| Risk | The cases 24 and 25 no longer catch, on macOS, a function that would itself answer with an error of the system of that kind there. No such function is in sight; case 44 stays strict on both systems | A behaviour that cannot be run here against the fault, built into the platform function | A wide change of frozen tests and of an interface in a fix for a red main |

**Why (a).** It is the smallest change that is true: the system answered, the function reported it, and the expectation was wrong. It is what 026 did for Linux and what design review 2 of 139 named as the smallest remedy. (b) contains (a) and adds a behaviour that no caller needs. (c) is a clean-up worth deciding once `open_walked` of 028 exists and `pero-config` calls it; it is recorded for the person (section 15) and is no fix for this failure, because the limit stays for `Refuse` through the last row of 3.5.

**If the person chooses otherwise.** (b) is (a) plus: an open that fails with an error of the system of the kind `InvalidInput` is made again, at most 16 opens in one call; the last error is returned as today; O8 of 135 reads “at most sixteen times”; the open goes through a private function that a unit test can replace. (c) is a task of its own after 028, with a design of its own: `open_regular(path: &Path)`, the type `LastLink` gone, the cases that call with `Follow` removed or turned into cases of `open_walked`. Neither is specified further here.

## 6. The function

No line of code changes. The documentation comment of `open_regular` changes in three places. Line numbers are those of `crates/pero-platform/src/open.rs` at main 76c2cb5.

**First place**, line 164. Old:

```text
/// third limit below applies on Linux, to the error and to the file that is opened.
```

New:

```text
/// third limit below applies on Linux, to the error and to the file that is opened, and the
/// fourth on macOS, to the error.
```

**Second place**, line 167. Old:

```text
/// called on the thread of the daemon. Three limits:
```

New:

```text
/// called on the thread of the daemon. Four limits:
```

**Third place**, new lines after line 187 and before the line `pub fn open_regular(`. Lines 175 to 187, the third limit, are unchanged: the first ten are held by the frozen case 25 of `platform_mode`, and the last three are the ones that 028 will replace.

```text
/// - On macOS, a symbolic link on the path that is replaced by another during the call can
///   make the system refuse that one call. Seen, on one release of macOS and not on the next:
///   when the last part of the path is such a link and is followed, the call can be an `Io`
///   whose source is an error of the system of the kind `InvalidInput`, although the link
///   leads to a regular file before and after; nothing is handed out then. Read from the
///   sources of the system, and not asked of this function by a test: a link that stands for
///   a folder above the last part can do the same, with either [`LastLink`]. The function
///   opens once and does not open again, and it cannot tell this error from another of that
///   kind: a caller that reads through such a link may call again. Not seen for a path
///   without a symbolic link, nor for a link at the last part that is not followed.
```

The new lines hold none of the texts that frozen cases forbid in this file: `unsafe`, `target_os`, `libc::` (case 26 of `platform_open`), `Not seen, and`, `replacing or removing no link on its path` (case 25 of `platform_mode`). No line is longer than 94 characters.

## 7. The frozen tests: what changes

The change is made by the acceptance test author, after the review of this specification (`CLAUDE.md`, “Tests”). Three files change, all in `tests/acceptance/tests/platform_open/`; `support.rs` and the six other files of the target do not.

**What binds.** Every changed or removed line is listed here with its number at main 76c2cb5. What is added is bound by the statements of section 8. The whole change exists as one unified diff against 76c2cb5, `frozen-change.diff` in this folder: `git apply --check` passes from the root of the worktree, and it is the text with which the runs of section 10 were made. The author applies it, or writes the same; an author who departs from it in an added line says so in `notes.md`. It adds 141 lines and removes 15: `main.rs` 8 and 4, `support/swap.rs` 4 and 2, `swapped.rs` 129 and 9.

| Change | File, lines | What | Why |
| --- | --- | --- | --- |
| main-1 | `main.rs`, 13 | The sentence on the cases 58 and 59 gets one more: case 61 of this task, which gives built values to the judge of the answer of macOS, does not call the function under test and asks the system only for two errors in a temporary folder | The list of the tests of the target |
| main-2 | `main.rs`, 36 to 38 | The exception of T4 names both tasks and both systems: the cases 24 and 25 allow one answer more on Linux and another one more on macOS, and a swap case is more rounds on Linux | T4 as amended (9.1 (d)) |
| swap-1 | `support/swap.rs`, 13 and 14 | The sentence on what the system opens through a link that is being replaced names both answers that were seen, and case 44 “allows no answer more anywhere” | The convention as amended (9.2 (c)) |
| swapped-1 | `swapped.rs`, 16 to 18 | A paragraph on the answer of macOS before the one on the cases of the support, which now names case 61 and “the judges of those two answers” | The header of the module |
| swapped-2 | `swapped.rs`, new after 49 | The constant `INVALID_ON_MACOS` and the function `invalid_on_macos`, below | S1 to S4 |
| swapped-3 | `swapped.rs`, 53 and 95 | The comments of the cases 24 and 25 end “On Linux the answer (c) is allowed as well, and on macOS the answer (d).” | The cases |
| swapped-4 | `swapped.rs`, new after 78 and after 120 | `INVALID_ON_MACOS` is the fourth text of `answers` of both plans | S4, S8 |
| swapped-5 | `swapped.rs`, 86 and 131 | The last branch of both judges is `folder_on_linux(seen, name, 2).or_else(\|\| invalid_on_macos(seen, name, 3))` | S1, S2, S4 |
| swapped-6 | `swapped.rs`, 195 and 196 | The comment of case 44: “the answers (c) and (d) of the cases 24 and 25 are not allowed here” | Case 44 allows neither |
| swapped-7 | `swapped.rs`, new after 285 | The test `case_61_the_fourth_answer_is_one_shape_and_is_allowed_on_macos_only` | S6 |

The interface of what is added, private to `swapped.rs`:

```rust
/// The fourth answer of the cases 24 and 25, as a text.
const INVALID_ON_MACOS: &str = "(d) on macOS only: Io with the path t/p whose source is an error \
                                of the system of the kind InvalidInput";

/// `Some(index)` when `Platform::current()` is `Platform::Macos` and the answer is
/// `OpenError::Io` whose path is `name` by `same_path` and whose source has the kind
/// `io::ErrorKind::InvalidInput` and a `raw_os_error()`; `None` otherwise.
fn invalid_on_macos(seen: &Seen, name: &Path, index: usize) -> Option<usize>;
```

`Plan`, `Seen`, `Judge`, `round`, `rounds`, the floors, the ends of a round, the number of rounds, the line of the system on Linux and `folder_on_linux` are unchanged. The counts of a round are a list as long as `answers`, so a fourth text needs no change of the support.

## 8. Statements

### The function

- **F1.** `open_regular`, its types and its signature are those of 135. Of the files under `crates/`, only `crates/pero-platform/src/open.rs` differs from main 76c2cb5, and only by the lines of section 6, which are lines of a documentation comment.
- **F2.** The comment holds the three new texts of section 6, character for character. Lines 175 to 187 of main are unchanged. The file holds none of the five texts that section 6 names.
- **F3.** When an open fails with an error of the system and the path then names a regular file, or cannot be asked, the call is `Io` with the path as it was given and the error of the open; nothing is handed out (O7 and E2 of 135). The cases 20 to 23 of 135 hold this and are unchanged.

### The frozen tests

- **S1.** Case 24. On Linux every answer is (a) `Ok(0o600, me, 10)` whose file gives ten bytes `x`, (b) `Ok(0o640, me, 20)` whose file gives twenty bytes `y`, or (c) `NotRegular` with `Folder` and the path `t/p`. On macOS every answer is (a), (b) or (d): `Io` with the path `t/p` whose source has the kind `InvalidInput` and a number of the system. Neither (c) nor (d) need come.
- **S2.** Case 25. On Linux every answer is (a) the file of S1 (a), (b) `NotRegular` with `NamedPipe` and the path `t/p`, or (c). On macOS every answer is (a), (b) or (d). The reader of every round ends.
- **S3.** The answer (d) is that one shape and nothing wider: the variant `Io`; the path equal to `t/p` byte for byte; `source.kind()` equal to `InvalidInput`; `source.raw_os_error()` not `None`. An `Io` of the kind `InvalidInput` without a number, an `Io` of another kind, and (d) with another path fail the case. (d) fails the cases 24 and 25 on Linux and the cases 43 and 44 on both systems, and (c) still fails the cases 24 and 25 on macOS.
- **S4.** In both plans `answers` has four texts, (c) with the index 2 and (d) with the index 3, and the judge gives exactly those indexes: its last branch asks `folder_on_linux` with 2 and then `invalid_on_macos` with 3.
- **S5.** Nothing else of the target changes: the cases 1 to 23, 26, 43, 44, 58 and 59, the floors (20 000 calls; 3 000, 2 000 and 1 000 moves), the rounds (20 on Linux, 2 on macOS), the ends of a round and its report. A round still ends by its floors only when (a) and (b) were each seen once; (c) and (d) count for neither.
- **S6.** Case 61 does not call `open_regular`. It makes one temporary folder and asks `std::fs::read_link` twice in it: of the folder, which must fail with the kind `InvalidInput` and a number `i`, and of a name that is missing, which must fail with the kind `NotFound` and a number `m`; otherwise it fails and names what the system gave. With the name `Path::new("/t/p")` and the index 3, `invalid_on_macos` gives: (1) for `Io` with the path `/t/p` and `io::Error::from_raw_os_error(i)`: `Some(3)` where `Platform::current()` is `Macos` and `None` where it is `Linux`; (2) for the same error with each of the paths `/t`, `/`, `/t/p/` and `/t/q`: `None`; (3) for `Io` with `/t/p` and `io::Error::new(io::ErrorKind::InvalidInput, …)`, which has no number: `None`; (4) for `Io` with `/t/p` and `io::Error::from_raw_os_error(m)`: `None`; (5) for `NotRegular` with `/t/p` and each of the six kinds of `KINDS`: `None`; (6) for an `Ok`: `None`. And `folder_on_linux` gives `None` for the answer of (1), with the index 2, on both systems. (2) to (6) hold on both systems.
- **S7.** Nothing in the target sleeps, reads the time or asserts how long something took. The acceptance crate has no `cfg(target_os)` and no `unsafe`; the system is asked only through `pero_platform::Platform::current()`.
- **S8.** The line of a case of the cases 24 and 25 names four counts and ends `…, N times (c) on Linux only: NotRegular(Folder) with the path t/p, M times (d) on macOS only: Io with the path t/p whose source is an error of the system of the kind InvalidInput`. The lines of the cases 43 and 44 are unchanged.

### The amendments

- **M1.** `tasks/135-config-secrets-open/spec.md` holds the pointer paragraph and the new texts of 9.1, character for character, and no other line of it differs from main 76c2cb5.
- **M2.** The same for `tasks/135-config-secrets-open/test-cases.md` and 9.2.
- **M3.** The same for `tasks/026-platform-open-swap-answer/spec.md` and 9.3.
- **M4.** The same for `tasks/026-platform-open-swap-answer/test-cases.md` and 9.4.
- **M5.** The new texts hold from the merge of 034. Until then the old texts hold.

### How it is shown

- **P1.** On macOS, in the worktree, the target `platform_open` passes with 31 tests, 20 times in a row. Every run prints the four lines of the swap cases with `2 of 2 rounds passed`, and those of the cases 24 and 25 have the end of S8. The count M of (d) of every run is recorded; on macOS 27 it was 0 in the runs of the design, and a run in which it is not 0 passes and is reported (P4).
- **P2.** On Linux the target passes with 31 tests and prints the four lines with `20 of 20 rounds passed`, and M is 0 in both cases because (d) is not allowed there: in a container on ext4 before the push (case 70), and in the check of the pull request.
- **P3.** On macOS 26 the fix is shown by one run of `check-macos` on the pushed branch, by section 11.
- **P4.** A failure of a swap case that names an answer, in any run, is a finding and is not run again to make it pass (135, T-rules in `main.rs`; 026 P3). A count of (d) above 0 on a system other than the macOS 26 of the runner passes its tests and is reported to the main session with the release of that system: it widens what D9 calls “seen”.

### The work

- **W1.** The task changes these files and no other: the three frozen files of section 7; `crates/pero-platform/src/open.rs`; the four documents of section 9; this task folder; and the section `## 034-platform-open-macos-26` of `docs/open-questions.md`, which the design wrote. `Cargo.toml`, `Cargo.lock`, the manifests of the crates, `clippy.toml`, `CLAUDE.md`, `scripts/` and everything under `.github/` are unchanged.
- **W2.** `scripts/check.sh` passes, and the lint for the target of the other system passes (case 38 of 135). Every acceptance target other than `platform_open` is unchanged, and `platform_mode` still passes with its case 25.

## 9. Amendments of 135 and 026

Each amendment gives the old text, which stands exactly once in its file at main 76c2cb5, and the new text that takes its place. A new paragraph or a new point is given with the text after which it stands. Marks have the form “(Text of 034: …)” or, inside a table row, “(text of 034)”. 139 amends none of the four files, so the two tasks do not meet here.

### 9.1 `tasks/135-config-secrets-open/spec.md`

**(a)** A new paragraph after the paragraph that ends:

> This file holds the new text, and it holds from the merge of 136.

New paragraph:

> Task 034-platform-open-macos-26 changed statements of this specification after the first failure of the target `platform_open` on a runner with macOS 26 (run 52986044610 of the workflow `check-macos`, the cases 24 and 25), without a change of the function, of a type or of a signature. Changed: K5; W5; in section 7, point 3 of “From the handle” and T4; in section 12, the end of the point on the kind in an error and one new point after the point on Linux; and the row of `rename(2)` in section 14. The old and the new text of each stand in section 9 of `tasks/034-platform-open-macos-26/spec.md`. This file holds the new text, and it holds from the merge of 034.

**(b)** K5. Old:

> Where no symbolic link on the path is replaced during the call, an error is the one of the entry before or of the entry after (case 44).

New:

> A fourth instance has the same two cases (24 and 25), and it is the answer of neither entry either: on macOS, when the last part of the path is a symbolic link that is followed, and that link is replaced by another during the call, the call can be `Io` with the path as it was given and a source that is an error of the system of the kind `InvalidInput`. This was seen, in run 52986044610 of the workflow `check-macos`, on a runner with macOS 26 and never on macOS 27, and nothing is handed out then. By what was read of the sources of that system, a replaced link that stands for a folder above the last part can do the same, with either `LastLink`; no case here stages that (034, section 3). (Text of 034: the fourth instance.) Where no symbolic link on the path is replaced during the call, an error is the one of the entry before or of the entry after (case 44).

**(c)** W5. Old:

> the first point of section 12 and the point of section 12 on a link that is replaced, and that of `mode()` names H5. (Text of 026: the point on a link that is replaced.)

New:

> the first point of section 12 and the two points of section 12 on a link that is replaced, on Linux and on macOS, and that of `mode()` names H5. (Text of 026: the point on a link that is replaced. Text of 034: the second of the two points.)

**(d)** Section 7, “From the handle”, point 3. Old:

> Apart from that answer a correct function cannot fail these cases, on any machine and under any load: the entries are never changed, only the name moves, and a rename is one step.

New:

> On macOS, and only there, the cases 24 and 25 allow another answer more, `Io` whose source is an error of the system of the kind `InvalidInput`: the fourth instance of K5, an answer of that system for a link that is replaced while it is followed, which need not come either. (Text of 034: this sentence, and the words “those two answers” in the next, which said “that answer”.) Apart from those two answers a correct function cannot fail these cases, on any machine and under any load: the entries are never changed, only the name moves, and a rename is one step.

**(e)** T4. Old:

> on Linux the cases 24 and 25 allow the answer `NotRegular` with `Folder` (K5), and a swap case is 20 rounds there and 2 on macOS.

New:

> on Linux the cases 24 and 25 allow the answer `NotRegular` with `Folder`, on macOS they allow the answer `Io` whose source is an error of the system of the kind `InvalidInput` (K5; text of 034: the answer of macOS), and a swap case is 20 rounds on Linux and 2 on macOS.

**(f)** Section 12, the point on the kind in an error. Old:

> For a symbolic link on the path that is replaced during the call, the next point applies on Linux, to the error and to the file that is opened.

New:

> For a symbolic link on the path that is replaced during the call, the next point applies on Linux, to the error and to the file that is opened, and the point after it on macOS, to the error. (Text of 034: the words on macOS.)

**(g)** Section 12, a new point after the point that ends:

> For a caller that does not, the condition is one on the operator: no symbolic link on the path is replaced or removed while the daemon runs.

New point, a list item of its own after that point with its two marks:

> - **On macOS a symbolic link that is replaced during the call can make the system refuse that call.** Seen (K5; the cases 24 and 25), in run 52986044610 of the workflow `check-macos`, on a runner with macOS 26 and never on macOS 27: when the last part of the path is a link that is followed and is replaced by another, the call can be `Io` whose source is an error of the system of the kind `InvalidInput`. It came at the 11th call of case 24 and at the 868th of case 25. It is a refusal: nothing is handed out. In the same run it did not come in the 182 540 calls of case 43, which calls with `Refuse`, nor in the 40 000 of case 44, where the name is the file itself. Read from the sources of that system and not staged by a case of this function: the system reads the text of every link that it follows in the same way, so a replaced link that stands for a folder above the last part can do the same, with either `LastLink` (034, section 3). The function opens once (O8) and does not open again, and it cannot tell this error from another of that kind. A caller that gives the function no link to follow, as the two reads of `pero-config` do, can meet it only where the system still follows a link for it; a caller that reads through such a link may call again. (Text of 034: the point.)

**(h)** Section 14, the row of `rename(2)`. Old:

> The row stands for a link that is not followed and for a hard link.)

New:

> The row stands for a link that is not followed and for a hard link. Text of 034: run 52986044610 of the workflow `check-macos` showed it wrong on macOS 26 as well, in the same two cases, where the call was refused with an error of the kind `InvalidInput`.)

### 9.2 `tasks/135-config-secrets-open/test-cases.md`

**(a)** A new paragraph after the paragraph that ends:

> This file holds the new text, and it holds from the merge of 136. No case changed.

New paragraph:

> Task 034-platform-open-macos-26 changed cases of this file after the first failure of the target `platform_open` on a runner with macOS 26: the short form of T4, one sentence of the convention “The swap”, the paragraph under “A path that is given to another entry while it is opened”, the cases 24 and 25, and the sections “What only one system can check”, “Coverage” and “Count”. The old and the new text of each stand in section 9 of `tasks/034-platform-open-macos-26/spec.md`. This file holds the new text, and it holds from the merge of 034.

**(b)** The short form of T4. Old:

> the answer of Linux in the cases 24 and 25, and the number of rounds of a swap case.

New:

> the answer of Linux and, since 034, the answer of macOS in the cases 24 and 25, and the number of rounds of a swap case.

**(c)** The convention “The swap”. Old:

> that is why the cases 24 and 25 allow one answer more on Linux, and case 44 none.

New:

> that is why the cases 24 and 25 allow one answer more on Linux and, since 034, another one more on macOS, and case 44 none.

**(d)** The paragraph under “A path that is given to another entry while it is opened”. Old:

> These four cases cannot fail for a correct function, apart from the one answer of Linux that the cases 24 and 25 allow:

New:

> These four cases cannot fail for a correct function, apart from the one answer of Linux and the one answer of macOS that the cases 24 and 25 allow (the second is of 034):

**(e)** The row of case 24. Old:

> the answer of the system for a link that is replaced while it is followed (K5; text of 026). No other error,

New:

> the answer of the system for a link that is replaced while it is followed (K5; text of 026). On macOS, and only there, a fourth answer is allowed and need not come: (d) `Io` with the path `t/p` whose source is an error of the system, so one with a number, of the kind `InvalidInput`, the answer of that system for such a link (K5; text of 034). No other error,

**(f)** The row of case 25. Old:

> as in case 24 (K5; text of 026). The reader ends:

New:

> as in case 24 (K5; text of 026). On macOS, and only there, a fourth answer is allowed and need not come: (d) `Io` with the path `t/p` whose source is an error of the system of the kind `InvalidInput`, as in case 24 (K5; text of 034). The reader ends:

**(g)** “What only one system can check”. Old:

> One answer: (c) of the cases 24 and 25 is allowed on Linux only, so only a run on Linux can meet it, and it need not come (text of 026). Apart from it every case runs on both systems and expects the same of both (T4).

New:

> Two answers: (c) of the cases 24 and 25 is allowed on Linux only, so only a run on Linux can meet it, and it need not come (text of 026); and (d) of the same cases is allowed on macOS only, was seen on macOS 26 and not on macOS 27, and need not come (text of 034). Apart from them every case runs on both systems and expects the same of both (T4).

**(h)** “Coverage”, the row of K5. Old:

> 24 and 25 allow the answer of Linux for a link at the last part that is replaced, and 44 holds that a path without such a link gets no third answer (026);

New:

> 24 and 25 allow the answer of Linux for a link at the last part that is replaced and, since 034, the answer of macOS for the same, and 44 holds that a path without such a link gets no answer more (026);

**(i)** “Count”. Old:

> two of those, 58 and 59, are tests of the target `platform_open` too, which so has 30 tests.

New:

> two of those, 58 and 59, are tests of the target `platform_open` too, and so is case 61 of `tasks/034-platform-open-macos-26/test-cases.md`; the target so has 31 tests (text of 034: case 61 and the number).

### 9.3 `tasks/026-platform-open-swap-answer/spec.md`

**(a)** A new paragraph after the paragraph that ends:

> The added sentences hold from the merge of 136.

New paragraph:

> Task 034-platform-open-macos-26 changed the statements S1, S2 and S5 of section 7 of this specification, after the cases 24 and 25 had failed on a runner with macOS 26 (run 52986044610 of the workflow `check-macos`) with an answer that this specification did not allow there. Each changed statement is marked “(Text of 034: …)”, and the old and the new text stand in section 9 of `tasks/034-platform-open-macos-26/spec.md`. Nothing else changed: the decisions, the other sections and the numbers that P1 and P2 name, 30 tests of the target among them, are the record of what 026 knew and did, and D3 says “macOS keeps the two answers of 135”, which held until 034. The changed statements hold from the merge of 034.

**(b)** S1. Old:

> On macOS every answer is (a) `Ok(0o600, me, 10)` whose file gives ten bytes `x`, or (b) `Ok(0o640, me, 20)` whose file gives twenty bytes `y`. On Linux every answer is (a), (b) or (c) `NotRegular` with the kind `Folder` and the path `t/p`. The answer (c) need not come.

New:

> On macOS every answer is (a) `Ok(0o600, me, 10)` whose file gives ten bytes `x`, (b) `Ok(0o640, me, 20)` whose file gives twenty bytes `y`, or (d) `Io` with the path `t/p` whose source is an error of the system of the kind `InvalidInput`. On Linux every answer is (a), (b) or (c) `NotRegular` with the kind `Folder` and the path `t/p`. Neither (c) nor (d) need come. (Text of 034: the answer (d), which S3 of `tasks/034-platform-open-macos-26/spec.md` defines.)

**(c)** S2. Old:

> On macOS every answer is (a) the file of S1 (a), or (b) `NotRegular` with `NamedPipe` and the path `t/p`. On Linux every answer is (a), (b) or the (c) of S1.

New:

> On macOS every answer is (a) the file of S1 (a), (b) `NotRegular` with `NamedPipe` and the path `t/p`, or the (d) of S1. On Linux every answer is (a), (b) or the (c) of S1. (Text of 034: the answer (d).)

**(d)** S5. Old:

> Every other answer that 135 did not allow fails its case on both systems, and (c) fails the cases 24 and 25 on macOS and the cases 43 and 44 everywhere.

New:

> Every other answer that 135 did not allow fails its case on both systems, with the one exception of the answer (d) of S1 in the cases 24 and 25 on macOS, and (c) fails the cases 24 and 25 on macOS and the cases 43 and 44 everywhere. (Text of 034: the exception.)

### 9.4 `tasks/026-platform-open-swap-answer/test-cases.md`

**(a)** A new paragraph after the paragraph that ends:

> The added sentence holds from the merge of 136.

New paragraph:

> Task 034-platform-open-macos-26 changed the rows of the cases 24 and 25 of this file: on macOS they allow one answer more, (d). The old and the new text stand in section 9 of `tasks/034-platform-open-macos-26/spec.md`, and case 61 of `tasks/034-platform-open-macos-26/test-cases.md` is for that answer what case 58 is for (c). What the cases 52 and 56 name of a run, 30 tests and the end of the lines of the cases 24 and 25, is of the merge of 026. The changed rows hold from the merge of 034.

**(b)** The row of case 24. Old:

> On Linux, and only there, also (c) `NotRegular(Folder)` with the path `t/p`, which need not come. Every other answer fails the case at that call

New:

> On Linux, and only there, also (c) `NotRegular(Folder)` with the path `t/p`, which need not come. On macOS, and only there, also (d) `Io` with the path `t/p` whose source is an error of the system of the kind `InvalidInput`, which need not come (text of 034). Every other answer fails the case at that call

**(c)** The row of case 25. Old:

> On Linux, and only there, also (c) as in case 24. Every other answer fails the case, and on macOS the answer (c) does.

New:

> On Linux, and only there, also (c) as in case 24. On macOS, and only there, also (d) as in case 24 (text of 034). Every other answer fails the case, and on macOS the answer (c) does.

## 10. How it is tested

`test-cases.md` has the cases. In short, by kind:

- **Acceptance** (frozen, kind A): the cases 24 and 25 as changed, and the new case 61. The cases 43, 44, 58 and 59 are unchanged and run with them.
- **Unit:** none is new (D6). The three unit tests of `open.rs` and the one of `open_flags` are unchanged and still pass.
- **Reading** (code review): the diff of the frozen files against section 7, the judges and their indexes, the comment, the amended documents, and that no code line of the crate changed.
- **Commands:** the target 20 times on macOS, the check, the lint for the other system, the two frozen cases that read `open.rs`, and the target on Linux on ext4 in a container.
- **Integration:** the check of the pull request on Linux and the run on the macOS runner (section 11).

**What is testable before the runner.** That the judge allows exactly the shape of S3 and only on macOS (case 61, on both systems); that the changed target builds, is clean under the linter for both systems and passes on macOS 27 and on Linux; that the function is unchanged; that the texts are in place. **What is not:** that the system of the runner gives this answer and no other in the cases 24 and 25. No stand-in can give `open_regular` an `InvalidInput` (D6), and no machine of the loop has that system. The run of section 11 is the first test of that.

**What the design ran**, in a scratch copy of the tree at 76c2cb5 with `frozen-change.diff` and the comment of section 6 applied (`notes.md` has the commands and the output lines):

- macOS 27.3, arm64, an ordinary user: `cargo test -p pero-acceptance --test platform_open`, 31 passed. Case 24: 40 000 calls, 6 632 moves, 0 times (c), 0 times (d). Case 25: 40 000 calls, 6 288 moves, 0 and 0. `platform_mode` case 25 passed against the changed comment, and case 26 of `platform_open` with the target.
- `cargo fmt --all -- --check`; `cargo clippy -p pero-acceptance -p pero-platform --all-targets -- -D warnings` for this host and for `x86_64-unknown-linux-gnu`; `cargo doc -p pero-platform --no-deps` with warnings as errors: all ended with 0.
- Linux, `ubuntu:26.04` on arm64 in a container, kernel 7.0.12-linuxkit, 12 processors, the temporary folders on ext4, an ordinary user: 31 passed. Case 24: 403 886 calls, 118 965 moves, 8 times (c), 0 times (d). Case 25: 403 549 calls, 111 216 moves, 5 times (c), 0 times (d).

## 11. The run on macOS 26

The loop has no macOS 26. The first run of the changed cases against that system is on the runner of GitHub, and the task is pushed once (`CLAUDE.md`, “Push once per task”). The model is section 11 of the specification of 139, whose rules the main session set after its design review 1; this section repeats them for this task so that it stands alone.

**What is on record** (139, section 11). `gh workflow run` is not among the commands that `.claude/settings.json` allows: the publish session issues it and the person approves it at the prompt, as with the push. All runs of the workflow are in one group with `cancel-in-progress`, so a new run ends one that is in progress, whichever branch either is for. The job has a limit of 30 minutes. The nightly runs were created between 10:55 and 11:18 UTC. The test step has `--no-fail-fast` on main since 005, so a run goes through every target whatever fails.

- **V1. Before the push** everything that can be known locally is known: `scripts/check.sh` is green in the worktree on macOS 27; the integration tester has run the target 20 times on macOS (case 66) and once on Linux on ext4 in a container (case 70); the counts of (c) and (d) of those runs are in `integration-N.md`.
- **V2. The publish session and the run.** The session does what `CLAUDE.md` gives it: it updates the branch with main, runs the check, pushes once, opens the pull request and waits for the check on Linux. For this task the main session gives it one job more, in words, when it starts it: the run of `check-macos` for the pushed branch, by the five points below. It reports the Linux check and that run together. No other role session starts a workflow run.
  1. *When a run counts.* The step that runs the check is the step `Build, formatting, linter and tests` of the job `check (macos-latest)`. A run **ran** when that step started and ended by itself: `gh run view <id> --json status,conclusion,jobs` shows it with the conclusion `success` or `failure`. A run **did not run** when that step never started: the job has no step, a step in front of it failed, or the run was cancelled before it. A run was **cut off** when the step started and did not end by itself. Where the record leaves open whether a cancelled step had started, its log decides: the script writes `==> dashboard: install` first. The conclusion of the run as a whole decides nothing.
  2. *Before a start* two things hold. The time, read with `date -u`, is not between 10:30 and 12:00 UTC. And `gh run list --workflow check-macos.yml --limit 10 --json databaseId,status,event,headBranch,createdAt` shows no run whose status is other than `completed`; when it shows one, the session waits until that run is completed and looks again. It cancels no run.
  3. *The start* is `gh workflow run check-macos.yml --ref task/034-platform-open-macos-26`. The command waits for the person. The session issues it once for a start; it does not rephrase it, wrap it or issue it again while it waits. A start that the person refuses is reported, and the outcome is “no run ran”.
  4. *The wait.* The session finds the run with `gh run list --workflow check-macos.yml --branch task/034-platform-open-macos-26 --event workflow_dispatch --limit 1 --json databaseId,status,createdAt` and looks at it with `gh run view` until its status is `completed`. When it is not completed 45 minutes after it was created, the session stops waiting, cancels nothing, reports the id as a run that is still waiting, and makes no further start; the outcome is “no run ran”, and the main session looks at that run later.
  5. *A second and a third start.* A run that did not run is no result. The session starts the workflow again, by the points 2 and 3, at most two times more: three starts in all, each approved by the person, and none at or after the first 10:30 UTC that follows the push. A run that was cut off is read first: when its log shows a failure, or the `test result` line of `platform_open`, it is reported as a run that ran; otherwise it showed nothing and is started again within the same three starts. A run that ran is never started again, whatever it shows. The session uses neither `gh run rerun` nor `gh run cancel`.
- **V3. What is reported,** for every start: the id of the run, the commit, and which of the three kinds it was. From a run that ran:
  1. The conclusion of the step, and whether the parts of the script in front of its tests passed.
  2. The image of the runner and the release of macOS, as the log of the job names them in its set-up.
  3. The four lines of the swap cases of `platform_open` (24, 25, 43 and 44), word for word, and the counts of (d) in the cases 24 and 25.
  4. The `test result` line of `platform_open`.
  5. The list of the targets that failed, as Cargo prints it at the end of the test step, or that there is none; and for every target that failed its `test result` line and every line of it that names an answer.

  The main session copies the lines of point 3 and the release to the board, for 028.
- **V4. The condition of merge.** The task is merged when the Linux check is green and one run of `check-macos` on the pushed branch ran with `platform_open` passed: its `test result` line says `ok. 31 passed; 0 failed`. What other targets did in that run is no part of the condition (V5, V7). When no run showed the target either way, the task is merged on the Linux check alone; it then stays open on the board, and the first nightly run on main that ran decides. No run showed it when three starts did not run, a start was refused, a run is still waiting, the first 10:30 UTC after the push has come, or the run that ran failed in front of its tests.
- **V5. What follows each outcome.** A run that ran is read by what its log shows, and nothing is run again to make it pass.

  | Outcome | It means | What follows |
  | --- | --- | --- |
  | A run ran, `platform_open` passed with a count of (d) above 0 in case 24 or 25, and no target failed | The system gave the answer again, the cases allowed it, and it gave no other in 40 000 calls of each | V4 is met; the task is merged. V6 |
  | The same, and `config_links` or `config_open` failed, while 139 is not merged | The fault of main that 139 fixes; known (V7) | V4 is met; the task is merged. Nothing new is opened |
  | The same, and another target or package failed; or `config_links` or `config_open` failed after 139 was merged | A fault of other merged code on that system | V4 is met; the task is merged. Each such target gets a top-priority fix task of its own (`CLAUDE.md`, “Tests”) |
  | `platform_open` passed and the count of (d) is 0 in both cases | The run did not meet the answer. The release that V3 reports says whether the runner still has the system of F1 | V4 is met; the task is merged, and the board says that the fix was not shown against the fault. The next nightly runs are read for the count |
  | Case 24 or 25 names another answer | That system gives more than the one answer that was seen (3.3), or the judge is not what S3 says | No merge. A finding, P1, against S1 to S3 and A1, with the answer and the four lines. Development says whether the judge is as specified; when it is, development cannot close it, and the main session decides between the one return to design and a block. For a designer then: the answer joins F3 and F4, and remedy (c) of section 5 is weighed again |
  | Case 43 or 44 names an answer | The behaviour is wider than a followed link at the last part: it reaches `Refuse` or a path without a link (3.5) | No merge. A finding, P1, against D3 and the rows of 3.5, with the answer; as above. It is news for 028 at once: its premises S5 and S6 are about that call |
  | Case 61 failed | The system of the runner did not answer `read_link` as S6 expects, and the message names what it gave | No merge. A finding, P1, against S6: a wrong expectation of a frozen test, which is a change through specification review |
  | A swap case failed by the watchdog and names no answer | With all numbers still rising: the runner was too slow for the floors. With numbers that stand: a call did not return, which is a fault | The first: reported, and for the merge it is “no run showed the target”. The second: no merge, a finding P0 with the output |
  | The step failed in front of its tests | Nothing about the fix | No further start. For the merge it is “no run showed the target” |
  | No run ran | Nothing is known of that system | V4: the merge on the Linux check, the task open on the board, and the first nightly run on main that ran decides |
  | After the merge: a nightly run on main that ran shows `platform_open` passed | The fix held there | The task is closed on the board, if it was open |
  | After the merge: a nightly run on main that ran is red in `platform_open` | A red main | A new top-priority fix task with the lines that name an answer; this task is closed with a pointer to it |

- **V6. Main is green on macOS again** when a run of `check-macos` on main passes as a whole. That needs this task and 139, and whatever such a run then shows.
- **V7. This task and 139.** Neither waits for the other, and they are published one at a time (`CLAUDE.md`, “Publish one task at a time”); the runs of both share the one group, so the main session starts no `check-macos` run between the push of a task and its publish report. The branch of the task that is published first does not hold the other fix: on the run of this branch `config_links` and `config_open` are red until 139 is merged, and on the run of the branch of 139 `platform_open` is red in the cases 24 and 25 until this task is merged. Both are known, hold nothing, and open no new task. The branch of the task that is published second is updated with main first and holds both fixes: on its run all three targets are expected to pass, and a failure of the other task’s targets there is a finding for that merged task, by the third row of V5.

## 12. What 028 takes, and notes for other tasks

**028-platform-link-walk** (in design; 034 is developed first):

1. *Nothing of the interface changes.* `open_regular`, `OpenedFile`, `LastLink`, `EntryKind` and `OpenError` are as 135 has them, with no new variant. K4 of 028 stands, and so does its A2: the second attempt after an `Io` whose source has the kind `InvalidInput` is the walk’s, around the function, and this task builds none inside.
2. *What was seen, exactly.* The two failures are calls with `Follow` on a name that is a **symbolic link replaced by another symbolic link**, to two files in case 24 and to a pipe and a file in case 25. The draft of 028 words them as the open “of a regular file whose name is being replaced” and “for a file under a file and for a file under a named pipe” (its M18, D18 and H7); that is not what the cases stage. The name as the file itself under replacement (case 44, `Follow`, 40 000 calls) and `Refuse` on a file and a link in turn (case 43, 182 540 calls) met no `InvalidInput` in the same run. So for the call that the walk makes, `Refuse` on a path without a link, the answer is *expected by reading* in one layout only, the last row of 3.5, and was *not seen* for the last part. A2 of 028 guards a layout that its own unit case asks of every machine; its texts should say so.
3. *The comment.* This task leaves lines 175 to 187 of `open.rs` as they are, so the old text of section 8 of 028 still stands once. It adds a fourth limit directly below those lines, changes “Three limits:” to “Four limits:” and extends one sentence of the second paragraph. 028 is developed on a main that holds this, so nothing has to be merged by hand. The fourth limit ends “a caller that reads through such a link may call again”; 028 may point that sentence to `open_walked` when the function exists, as it does for the third limit.
4. *The target.* From the merge of 034 `platform_open` has 31 tests and is expected green on macOS 26; V4 of 028, which calls it red there “by `open_regular`”, holds only until then.
5. *What stays for 028:* the walk and its second attempt; the layout of a replaced link above the last part (D8); and, with the person, whether `LastLink::Follow` stays once `open_walked` exists (section 15).

**139-config-links-macos-26.** Nothing changes for it. V7 says what its branch run and this one show of each other.

**`pero-config` as merged.** `open_step` passes an `Io` with `InvalidInput` on as a read error that names the file (3.6). After 139 it can meet one only outside the layout that the walk supports. Whether the walk opens again for it is 028’s A2, and 138 brings `pero-config` to that walk.

**115 and every caller with `Refuse` on a path of the data root.** The condition on the operator of 135, section 11, stands: no symbolic link on the path of the data root is replaced or removed while the daemon runs. Where it is broken on macOS, the refusal can be this `Io`; 115 already takes every `Io` but `NotFound` as an error.

## 13. Files, the crate, dependencies, split

The task owns the crate `pero-platform`.

| Who | Changes |
| --- | --- |
| The design | `spec.md`, `test-cases.md`, `frozen-change.diff`, `notes.md` in this folder; the section `## 034-platform-open-macos-26` of `docs/open-questions.md` |
| The acceptance test author | `tests/acceptance/tests/platform_open/main.rs`, `support/swap.rs` and `swapped.rs`, by section 7; the list of the tests in `notes.md` |
| The developer | `crates/pero-platform/src/open.rs`, the three places of section 6; the four documents of section 9; `notes.md` |
| The publish session | Nothing in the tree; the run of section 11 and its report |

No new dependency. No change elsewhere is needed, so no task is listed for another crate. The task depends on no unmerged task. No split: the change is one comment, 156 changed lines of three test files and texts of four documents.

## 14. Known limits

- The cause is an assumption until a host with macOS 26 shows it (3.3, A1).
- On macOS the cases 24 and 25 no longer catch a function that would answer with an error of the system of the kind `InvalidInput` of its own making for a followed link. Case 44 holds “the values and the bytes are of one file” strictly on both systems, and the cases 20 to 23 hold the mapping of an error of the open.
- In case 25 an open that the system refused and whose question then met the pipe is counted as (b). The count of (d) there is a lower bound.
- A replaced link above the last part of the path has no case in `platform_open`, with either mode (D8).
- `open_step` gives no second attempt for this answer and does not say that a link was being replaced (3.6); 139 and 028 are where that is settled.
- The tests cannot tell macOS 26 from macOS 27, so (d) is allowed on both.

## 15. Assumptions, and what is for the person

The assumptions are also in `docs/open-questions.md`, section `## 034-platform-open-macos-26`.

- **A1.** The answer is one of the system of the runner for a followed symbolic link that is replaced during the open, and not a fault of `open_regular` (D1; by reading, not by a run).
- **A2.** The function does not change (D2).
- **A3.** The cases 24 and 25 allow exactly the shape that was seen, on macOS only and on every macOS (D3).
- **A4.** The shape is judged by the kind and by “has a number”; no test writes a number of the system down (D4).
- **A5.** No premise target and no line of the system for macOS (D7).
- **A6.** No swap case for a replaced link above the last part (D8).
- **A7.** The concept names “Linux and macOS” and no release (“Platforms”). The design treats the macOS of the runner as supported, because `CLAUDE.md` calls a nightly run that ran and failed a red main.
- **A8.** A closed specification, 026, is amended in three statements, as 136 amended it (D10).

For the person:

1. **The remedy.** (a) is specified; (b) and (c) are laid out in section 5 with their costs. Nothing is asked unless the person prefers another.
2. **`LastLink::Follow`** has no product caller. Whether it is removed is worth deciding with 028, once `open_walked` exists; it would be a task of its own.
3. **Which releases of macOS Pero supports.** The concept names none. The runner label `macos-latest` gives macOS 26 today while the loop runs macOS 27; 139 raised the label. The answer decides whether a behaviour of one release is a red main or a note.
4. **The starts of `check-macos`** for the pushed branch need the approval of the person at the prompt, up to three, as section 11 says.
5. **“A named refusal”.** The design reads an `Io` that names the path and carries the error of the system as a named refusal in the sense of the decision of 2026-12-30. It does not say that a link was being replaced; saying that is the walk’s (028).

## 16. Not verified

- Nothing ran on macOS 26. Whether the widened cases pass there, how often (d) comes, and whether another answer comes behind it, is first known from the run of section 11.
- The reading of the sources of macOS is that of the design of 139 (F7); this design did not read them again.
- P2 of 3.1 is ruled out by reading only.
- The amendments of section 9 were checked as texts: each old text stands exactly once in its file at 76c2cb5 (`notes.md`). They were not applied.
