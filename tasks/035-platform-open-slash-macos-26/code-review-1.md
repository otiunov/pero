Verdict: approved

Code review 1 of `035-platform-open-slash-macos-26`, step 4. Reviewed: `git diff main...HEAD` with the head 5f63f47 (development 1) on the freeze 97d2a62; main is f0ba9cf. The review changed no tracked file but this one and its own section of `notes.md`.

**In short.** The code is the prototype of section 7.3, and the rule holds by construction: `open_regular` has one way to an `Ok`, through `opened_answer`, and for a path whose text asks for a folder that function returns none, whatever the system opened. Nothing changes for a path that is valid today. The check is green on macOS 27 and the targets pass on Linux. Under a stand-in for the fault of the runner the function itself refuses the opened file, 200 times of 200 in every staging, and without the rule the frozen case 15 fails with the message of the failure. Nothing ran on macOS 26. No P0, P1 or P2 finding; five P3 findings for the backlog.

## Findings

### P0, P1, P2

None.

### P3

1. **P3. On a system without the fault no test holds the two lines that wire the rule into `open_regular`.** `crates/pero-platform/src/open.rs`, lines 232 and 241; `spec.md`, F3, F7, F11 and section 16, second limit; `test-cases.md`, cases 12 and 22. Seeded in a scratch copy, each of these passes the ten unit tests of `open::tests::` and the seven frozen targets on macOS 27, and the unit tests and the four platform targets on Linux: `look` in the place of `opened_answer`; the same for `Follow` only; the same for `Refuse` only; and the error choice of main after a failed open in the place of `failed_answer`. The unit cases call the private functions, and through the interface a healthy system refuses first. The specification says so itself and gives the wiring to the reading case 12 and to case 22; both were done here and hold. A bypass for both modes also leaves `opened_answer` without a caller outside the tests, and the linter refuses that: tried in the scratch copy, it ends with ``error: function `opened_answer` is never used``. A bypass for one mode is held by case 22 and by reading alone. A test would need a seam for the open, which F11 does not allow in this task. For the backlog, as a question for a design.
2. **P3. No test holds “the handle is closed before the call returns”.** `crates/pero-platform/src/open.rs`, lines 266 to 281; `spec.md`, F5; `test-cases.md`, case 13, which gives it to reading. A seeded fault that keeps the refused handle open passes the ten unit tests and the same targets as in finding 1, on both systems. A unit test is possible with `std` alone and without a new private function: give `opened_answer` a handle of a regular file that holds a lock (`File::lock`) and a text that asks for a folder; afterwards a second handle must take the lock with `try_lock` and get the descriptor number of the refused one. This review ran that probe (below): the committed function passes it 2000 times of 2000, and the seeded leak fails it in the first round. For the backlog.
3. **P3. The last arm of the `match` in `opened_answer` takes whatever is left.** `crates/pero-platform/src/open.rs`, line 280; `spec.md`, F3; `CLAUDE.md`, “Errors” (“a new variant should break every `match` that has to handle it”). `folder_or_io` is `NotRegular` with `Folder` or an `Io` today. A kind that a later task adds to `EntryKind` would fall into it and be passed on as `NotRegular` for a path that asks for a folder, against F3, and the compiler would say nothing; unit case 9 names its kinds one by one and would not see it either. The prototype of 7.3 has the same arm, and 7.3 says that the statements bind and not that text. For the backlog: name the two answers that are passed on.
4. **P3. Three statements are held by reading alone, because no system at hand can show them.** `spec.md`, F6, F7 and F9; `crates/pero-platform/src/open.rs`, lines 229, 233 to 241 and 280. Seeded and never caught by a unit test or a target: the `Io` of a failed question to the handle replaced by the made error (F6: nothing makes that question fail); `O_NOFOLLOW` left out for a path that asks for a folder (F9: the system follows the link of such a path with the flag too); the error of the question returned in the place of the error of the open (F7: the two are the same error wherever both fail, but for one situation, see the ruling below). Each was read and holds. For the backlog with finding 1.
5. **P3. The findings 6, 7, 8 and 10 of design review 1 are still open.** `design-review-1.md`, findings 6 to 8 and 10; `crates/pero-platform/src/open.rs`, the comments of `OpenError::Io` and of its field `source`; `tasks/135-config-secrets-open/spec.md`, section 7, “From the handle”, point 2, and the text of 11.1 (l); `docs/open-questions.md`, the line of the heading of this task. The developer was right to leave them (ruling below). They need a line on the backlog so that they are not lost: after this task the comment of the variant names two sources of its error where there are three.

## Rulings on the claims of the developer

### No departure from the specification

Confirmed.

- **The code** is the prototype of 7.3, word for word: `asks_for_a_folder` (lines 249 to 255), `opened_answer` (261 to 282), `failed_answer` (289 to 302), the constant (line 21). `open_regular` (225 to 244) is the open with `sys::open_flags(refuse)`, then `opened_answer(file, path)` for a handle, and for an error the one question (`symlink_metadata` for `Refuse`, `metadata` for `Follow`) and `failed_answer(path, <kind>, <error of the open>)`. `look`, `not_regular` and `sys/` are unchanged; `opened_answer` is the only caller of `look` outside the tests and calls it once.
- **The comment.** The four places of 7.4 were cut out of the file (lines 30 to 32, 173 to 182, 184, 215 to 224) and out of the specification and compared with `diff`: 24 lines, no difference. The third and the fourth limit are as main f0ba9cf has them, with the three lines of 028. The file holds none of `unsafe`, `target_os`, `libc::`, `Not seen, and`, `replacing or removing no link on its path`.
- **The public interface** is unchanged: no public item, derive, signature or message differs from main, and `crates/pero-platform/src/lib.rs` is not in the diff.
- **The added code outside the tests** has no `unwrap`, `expect`, `panic`, `unsafe`, `cfg(target_os` and no `libc::`. One import is new, `std::os::unix::ffi::OsStrExt`.
- **The files.** The development commit changes `crates/pero-platform/src/open.rs`, the two documents of 135 and `notes.md`. `git diff --exit-code 97d2a62 HEAD -- tests/acceptance` prints nothing; against main the branch adds the six files of `tests/acceptance/tests/platform_open_slash/` and changes no other file below `tests/acceptance/`. No manifest, `Cargo.lock`, `clippy.toml`, `CLAUDE.md`, `scripts/` or `.github/` file is changed. No new dependency.

### The seven unit tests

Confirmed. The cases 7 to 11 were compared with `test-cases.md` row by row: 17 texts that ask and 17 that do not in case 7, the eight texts of case 8, the rows of 9, 10 and 11. Two tests go beyond the five cases, and both earn their place in the run of the seeded faults:

- `failed_answer_keeps_a_not_a_directory_error_of_the_system` is the only test, unit or target, that catches a `failed_answer` which replaces an error of the system of the kind `NotADirectory` by the made error. With that fault seeded, `platform_open` passed with 31 and `platform_open_slash` with 6 on macOS 27, and every line of case 6 said `0 refused by the system, 200 refused by the function`: a healthy system would have looked like one with the fault, and the first row of V5 would have been read from it. This test is what keeps the lines of case 6 true.
- The two texts that are not UTF-8 in case 8 are the only thing that catches a made error whose path went through a lossy conversion.
- `a_link_whose_own_text_ends_in_a_slash_is_refused_as_a_link` is the control of finding 9 of the design review. It goes through the real system, and it is the only unit test that catches a question asked with the wrong mode.

One thing follows for the run on the runner: the name of that last test begins with `open::tests::`, so by the first row of ruling 5 of the design review a failure of it on macOS 26 is no merge. That is the right consequence. An `Ok` there would mean that `Refuse` does not hold for a path that does not ask for a folder, which the rule of this task does not cover.

### The two unit tests that were not written

**The developer is right that neither can be a unit test in this task. Both are held by reading, and the first also by a run of this review.**

- *The error of the question in the place of the error of the open.* Read: line 233 binds the error of the open as `source`; line 240 turns the answer of the question into a kind with `named.ok()`, which drops the error of the question; line 241 gives `source` to `failed_answer`, which moves it into the `Io` unchanged (lines 297 to 300). So the error of the question cannot reach the caller. The reason in `notes.md` is not exact in one point: it says that the two errors are the same wherever the question fails too. There is one situation on a real system in which they differ: with no descriptor free the open fails before the path is looked up, and the question, which needs no descriptor, fails with “not found”. This review ran it in the Linux container, in the scratch copy, with a limit of 4096 descriptors and a path that does not exist, with and without a `/` at its end and in both modes: the code of the task answered `Io` with the error of the open, number 24, four times of four; with the seeded fault the same probe failed with number 2. So the statement is shown, not only read. It still cannot be a unit test: the probe takes every descriptor of the test process while the other tests of the same program run beside it, and a seam between the question and `failed_answer` is a fourth private function, which F11 does not allow. Not run on the Mac: the limit of descriptors there is 1048576, and lowering it needs a chained command.
- *`O_NOFOLLOW` left out for a path that asks for a folder.* Read: line 229 calls `sys::open_flags(refuse)`, and `refuse` is made of `last_link` alone on line 226; `sys/` is unchanged. The seeded fault is caught by nothing on either system and under no stand-in, because the last part of such a path is never the link: the system follows the link with the flag too. No answer depends on it, so there is nothing for a test to see.

Neither is a finding beyond the fourth P3 above.

### The P3 findings 6, 7 and 8 of the design review

**The developer read the binding rightly.** The design review, in “What binds”, “The developer”, says of the comments of finding 6 and of the sentence of finding 7 that they “stay as they are in this task. They are for the backlog”, binds the four places of 7.4 and the texts of section 11 character for character, and reads M1 and M2 as “no line of the two documents of 135 changes beyond section 11”. The text of finding 8 is one of the texts of section 11. For the findings 7 and 8 a change would have been a finding of this review, against M1: the documents of 135 were compared with section 11 character for character (point 5 below), and a prompt cannot lift a statement of the approved specification. For finding 6 no statement stood in the way, only the sentence of the design review; the developer followed what is written in the task folder and said so in `notes.md` in place of choosing silently, which is what a role session has to do. The three stay open as the fifth P3 above. Finding 9 was taken as a unit test, which the binding allows: it forbids a seventh acceptance test, not a unit test. Finding 10 is in a file that the developer does not change.

## The seven points of the main session

### 1. Does the rule hold by construction?

Yes. Every way to an `Ok` for a path that asks for a folder was read; the table of ruling 2 of the design review was the list, and nothing was found beside it.

| Way | What the code does |
| --- | --- |
| `Follow` and `Refuse` | The mode chooses the flag of the open and the question after a failed open. Lines 232 and 241 do not look at it, and neither does any of the three private functions: one rule for both |
| The open succeeds, the handle is a regular file | `look` returns `Ok`; the first arm of the `match` (line 267) covers every `Ok`; the answer is the made `Io` |
| The handle is a folder | `NotRegular` with `Folder`, passed on |
| The handle is a pipe, a socket, a device or anything else | The made `Io` |
| The question to the handle fails | The `Io` of `look`, passed on. Not an `Ok` |
| The open fails | Line 241 is `Err(…)`: `failed_answer` returns an error and has no way to a file. It names a kind only when that kind is `Folder` |
| An early return | `open_regular` has none. `opened_answer` has one, line 264, taken only when the text does not ask for a folder. `look` leaves early only with an error |
| Only `/`; `//`; `a//`; `/./`; an empty last part | The last part is empty and the path is not: asks |
| `.`, `..`, `a/.`, `a/..`, `/.`, `/..` | The last part is `.` or `..`: asks |
| The empty path | Does not ask; the system refuses it as before |
| A path that is not UTF-8 | The bytes are read, never a string: `0xff /` asks. The made error carries the same bytes |
| A link in the middle of the path | The text decides, not the link: `t/link/` asks, `t/link/f` does not and is answered as on main |
| A link at the last part whose own text ends in `/`, with `Refuse` | Does not ask; the system does not follow it; `NotRegular` with `Link`. Now held by a unit test |
| The same, with `Follow` | Does not ask, and by the reading of the design a system with the fault can open the file behind it. Not covered, and said so in the fifth limit of the comment and in section 16. `Follow` has no caller in the product |

The same path value is judged in `opened_answer` and in `failed_answer`, by a function of its bytes alone, so the judgement cannot differ between the open and the answer. The seeded faults say that each part of the rule is needed and tested: a rule without the slash, without the dot, without the two dots, with one slash only, without `/` alone, with trimmed text, for the empty path, or read through `Path::file_name` is caught by unit case 7 in every case.

### 2. Does anything change for a path that is valid today?

No.

- The frozen targets pass unchanged, on the Mac: `platform_open` 31, `platform_mode` 27, `platform_walk` 24, `config_links` 20, `config_open` 31, `config_secrets` 64; and on Linux the three platform targets with the same numbers. Case 6 of the new target counted every refusal as one of the system, on both systems: the rule refused nothing that the system had not refused already.
- For a path that does not ask for a folder `opened_answer` returns what `look` returned (line 264) and `failed_answer` names every kind, which is the choice of main. Unit case 10 holds it, and case 5 through the interface.
- **`open_walked` can never be refused by the rule.** `crates/pero-platform/src/walk.rs` builds the walked path from `/` and adds one name at a time with `with_name`; a part that is empty or `.` is dropped and `..` is a step up, so no name is empty, `.` or `..`, and the path ends in a name. The one walked path that ends in `/` is `/` itself; the look of the walk refuses it as a folder before the open, and `open_regular` would answer `NotRegular` with `Folder` for it as it did before. `open_step` in `crates/pero-config/src/links.rs` has the same shape. The only other caller is one unit test of `pero-config`, with `Follow`; it passes in the check.

### 3. Case 22 and the seeded faults

All of it in a scratch copy of the tree of 5f63f47 under `target/cr1-035/tree/`, with a build folder of its own; no file of the worktree was changed.

**Case 22**, on macOS 27 and again in the Linux container, with the same result on both. The stand-in opens a path that ends in `/` without the slashes at its end and without `O_NOFOLLOW`.

| | `platform_open` | `platform_open_slash` | `open::tests::` |
| --- | --- | --- | --- |
| (a) the stand-in, and `look` in the place of `opened_answer` | 29 passed, 2 failed: case 15 with `open(t/l/, R) behind a link to a regular file: expected Io with the kind NotADirectory, got Ok(OpenedFile {…`, the message of the failure on the runner; and case 21, because the stand-in is wider than the fault | 4 passed, 2 failed: case 2 at `open(t/f/, F)` and case 6 at `staging plain, round 1 of 200: open(t/l/, R)`, both with an `Ok` | 10 passed |
| (b) the stand-in, the code of the task | 31 passed | 6 passed; case 6 in each of the three stagings: `open(l/, R): 0 refused by the system, 200 refused by the function; open(l/, F): 0 refused by the system, 200 refused by the function; open(l/., R): 200 refused by the system, 0 refused by the function` | 10 passed |

That is what case 22 expects, in every line. It is the only run before the runner in which `open_regular` itself refuses a file that was opened.

**Seeded faults: 47.** Each is a switch in the scratch copy; the ten unit tests ran against each of them, the cases 2 to 6 of the new target ran against each of them under six systems (the real one and five stand-ins, which lose the slashes at the end of a path, or the tails `/.` and `/..` as well, at the open, at the question after a failed open, or at both), and the seven targets of the platform and of the configuration ran on the real system against each of the eight faults that neither had caught there. The 288 rows of the cases are the same on macOS 27 and on Linux.

| Group | Seeded | Caught by the unit tests | Caught only by the targets on a healthy system | Survive both |
| --- | --- | --- | --- | --- |
| The wiring of `open_regular` | 11 | 1 | 4 | 6 |
| The text rule | 12 | 12 | | 0 |
| The answer for an opened handle | 7 | 5 | 0 | 2 |
| The made error | 9 | 9 | | 0 |
| The answer after a failed open | 8 | 8 | | 0 |
| All | 47 | 35 | 4 | 8 |

What the main session named, and where it was caught:

- *One of the three endings forgotten* (the slash, the dot, the two dots; also one slash only, `/` alone, the empty path, trimmed text, a name of dots, text that is not UTF-8): unit case 7, each of them.
- *The wrong mode.* The question after a failed open asked with the other mode: the unit test of the link, and case 6. The flag of the open never or always set: case 6, on a healthy system too. The rule for one mode only: **survives** on a healthy system; under the stand-in the cases 2 and 6 catch it.
- *The handle not closed*: **survives** everything.
- *The made error with a number, of another kind, with another text*: the unit cases 8 and 9. The cases of the target cannot see a number: they would count such a refusal as one of the system.
- *The folder kind wrong* (a folder handle refused with the made error; an `Ok` answered as a folder or as another kind; another kind passed on; after a failed open a folder not named, every kind named, or every kind named as a folder): the unit cases 8, 9 and 11.
- *The error of the system replaced* after a failed open: unit case 11 and the new test for `NotADirectory`. Replaced after a failed question to the handle: **survives**.
- *The path rewritten* (the slashes cut off, a lossy conversion, rebuilt from its parts): the unit cases 8, 9 and 11 for the path in the answer; the cases 2, 3, 4 and 6 for the path given to the open.

**The eight that survive the unit tests and the targets together, on a system without the fault.** All are P3: the first six are the first and the fourth finding, the seventh is the second finding, the eighth the fourth.

| Seeded fault | Under the stand-in for the fault of the runner | Held by | Level |
| --- | --- | --- | --- |
| `look` in the place of `opened_answer` | Caught: cases 2 and 6, frozen 15 and 21 | Case 22; reading case 12; the linter (no caller left) | P3 |
| The same for `Follow` only | Caught: cases 2 and 6 | Case 22; reading case 12 | P3 |
| The same for `Refuse` only | Caught: cases 2 and 6 | Case 22; reading case 12 | P3 |
| The error choice of main after a failed open | Caught only when the question is answered wrongly too: case 2 | Reading case 12 | P3 |
| The error of the question in the place of the error of the open | Not caught | Reading; the probe with no descriptor free | P3 |
| `O_NOFOLLOW` left out for a path that asks for a folder | Not caught; no answer depends on it | Reading | P3 |
| The refused handle is not closed | Not caught by an answer. In the container, with its usual limit of 1024 descriptors, the test process ran out of them in case 6 | Reading case 13; the probe with the lock | P3 |
| The `Io` of the question to the handle replaced | Not caught | Reading | P3 |

None of the eight is a fault of the code: each was read in the committed file and is not there. They are P3 and not P2 because the approved specification names the gap (section 16) and binds the private shape that a test would have to open (F11), and because the three that would give a file back are caught wherever a system misbehaves.

### 4. The made error, and the closed handle

- **No number.** `std::io::Error::new(ErrorKind::NotADirectory, NOT_A_FOLDER)`; as `Debug` writes it, `Custom { kind: NotADirectory, error: "the path asks for a folder and the entry is not a folder" }`. `raw_os_error()` is `None`; the unit cases 8 and 9 assert it, and a seeded error with the number 20 fails both.
- **The path byte for byte.** `path.to_path_buf()`, of the path that was given. Unit case 8 compares the bytes, for two texts that are not UTF-8 among them.
- **The message.** Printed in the scratch copy for the text `some/real/`: the message is `cannot open some/real/ for reading`, the unchanged message of `Io`, and its source is `the path asks for a folder and the entry is not a folder`. Lower case, no full stop, the path named by the error that carries it, no secret value: as “Errors” in `CLAUDE.md` asks. Seeded texts with a capital letter, with a full stop and with other words fail the unit cases.
- **The handle is really closed.** By reading: `look` consumes the handle and drops it on every answer but `Ok`; an `Ok` is matched by `Ok(_)`, which binds nothing, so the `OpenedFile` stays with `answer` and is dropped when the function returns; nothing keeps it. By a run, with the committed `opened_answer` copied word for word into the scratch test: 2000 refusals of a handle of a regular file that held a lock, for four texts that ask for a folder; after each return a new handle took the lock and got the descriptor number of the refused one; the process had 4 descriptors before and 4 after. The same through `open_regular` under the stand-in: 2000 refusals by the function, 4 descriptors before and after. On macOS 27 and on Linux. The probe is valid: with the seeded leak it fails in round 0 with `WouldBlock`. No byte is read: no line of the function reads from a handle.

### 5. The amendments of 135

Confirmed, by rebuilding and not by eye. The two documents were taken from main; the thirteen texts of 11.1 (the pointer paragraph and the twelve texts (b) to (m)) and the three of 11.2 were applied to them, each old text found exactly once; the results are byte for byte the files of the branch (`diff` prints nothing). So every text of section 11 is applied character for character, each with its mark, and no other line of the two files differs from main: M1 and M2 hold.

### 6. What the run of `check-macos` must print

The condition is V4 of section 13, read with ruling 5 of the design review. For the merge, all of these:

1. `check (ubuntu-latest)` of the pull request is green.
2. One run of `check-macos` for the pushed branch **ran**: the step `Build, formatting, linter and tests` of the job `check (macos-latest)` started and ended by itself, with `success` or `failure`. The conclusion of the run as a whole decides nothing.
3. In its log the target `platform_open` ends with `test result: ok. 31 passed; 0 failed`.
4. The target `platform_open_slash` ends with `test result: ok. 6 passed; 0 failed`.
5. In the unit tests of `pero-platform` no failed test has a name that begins with `open::tests::`. There are ten: the three of 135 (`look_answers_for_the_handle_when_the_path_names_another_file`, `look_refuses_a_folder_handle_when_the_path_names_a_regular_file`, `the_kind_of_a_folder_and_of_a_link_is_named`), the five cases (`asks_for_a_folder_reads_the_end_of_the_text`, `opened_answer_refuses_a_regular_file_for_a_path_that_asks_for_a_folder`, `opened_answer_names_only_a_folder_for_a_path_that_asks_for_a_folder`, `opened_answer_is_the_look_for_a_path_that_asks_for_no_folder`, `failed_answer_names_only_a_folder_for_a_path_that_asks_for_a_folder`) and the two more (`failed_answer_keeps_a_not_a_directory_error_of_the_system`, `a_link_whose_own_text_ends_in_a_slash_is_refused_as_a_link`). On the Mac of the loop that program ends with `test result: ok. 122 passed; 0 failed`. This is read before every row of V5.

Reported word for word with them, deciding nothing by themselves and copied to the board: the line `config_link_premise: system …` for the release, and the six lines of the target, three of case 1 and three of case 6, one for each of the stagings `plain`, `mode`, `name`:

```text
platform_open_slash: case 1, staging <s>: 200 rounds; metadata(l/): <a> NotADirectory, <b> a regular file, <c> anything else; symlink_metadata(l/): …; File::open(l/): …; metadata(ls): …; symlink_metadata(l/.): …
platform_open_slash: case 6, staging <s>: 200 rounds; open(l/, R): <x> refused by the system, <y> refused by the function; open(l/, F): …; open(l/., R): …
```

How the six lines are read, when the points 1 to 5 hold. Every outcome here is a merge:

| The lines say | It means | For the board |
| --- | --- | --- |
| In a line of case 6, `<y>` is above 0 for `open(l/, R)` or `open(l/, F)` | The system of that run had the fault, and the function refused what the system had opened, that many times | The fix was shown against the fault, with the counts and the stagings |
| In a line of case 1, `<b>` is above 0 for a question with `l/`, and every `<y>` is 0 | The system gave the file to a question of case 1 and not in a call of case 6 | The function did not meet the fault in that run |
| Every `<b>` and every `<y>` is 0. On the machines of the loop every line is so: `200 NotADirectory, 0 a regular file, 0 anything else` and `200 refused by the system, 0 refused by the function` | The run did not meet the fault | The fix was not shown against the fault and holds by the unit cases; the next nightly runs are read for the counts |
| `<b>` above 0 for `metadata(ls)` | The limit of `Follow` is real on that system | To the person, with the question on `LastLink::Follow` |
| `<b>` or `<c>` above 0 for `symlink_metadata(l/.)` | A dot behind the slash does not make that system refuse either | A top-priority task for the walks of `pero-config` and of 028, with the line |
| `<b>` above 0 for `symlink_metadata(l/)` | The look of `set_socket_mode` can name what lies behind a link | `037-platform-mode-slash-macos-26` at top priority, with the line |
| `<c>` above 0 for a question with `l/` or for `metadata(ls)` | No row of its own; the rows above decide | The line, with its `; the first of anything else: …` |

Lines that mean **no merge**:

- `case 15: open(t/l/, R) behind a link to a regular file: expected Io with the kind NotADirectory, got Ok(OpenedFile …` in `platform_open`, or case 2 or case 6 of `platform_open_slash` with `got Ok(`: an opened handle reached the caller without `opened_answer`. P1 against F3 and F11. This is what (a) of case 22 printed here.
- Case 2, 3, 4, 5 or 6 names another answer, or a control of case 6 fails; case 15, 16 or 21 of `platform_open` fails with an answer other than `Ok`; any other case of `platform_open` names an answer: V4 is not met. Development says whether the function is as specified for that path.
- Case 1 failed: its control, so a staging broke its own entries. P1 against Q7 and Q9.
- A test `open::tests::…` failed (point 5).
- A swap case of `platform_open` was ended by the watchdog and names no answer: read as the row of 034 says. With numbers that still rise it is reported, and for the merge it is “no run showed the targets”; with numbers that stand it is no merge and a P0 with the output.

Not a reason against the merge, when the points 3 to 5 hold: another target or package failed (each gets a top-priority fix task of its own), case 15 of `platform_mode` with an `Ok` or a changed mode among them, which makes 037 the fix task.

**What the run cannot show.**

- That the fault is gone. It came in one run of a few, in one call. A green run in which every count is 0 met no fault, and for `open_regular` it does not even tell the code of this task from the code of main: on a system that refuses by itself, the seeded bypass of the rule passed every target in this review, as section 16 says it would.
- That the fix holds against the fault, unless a count is above 0; and then it shows it for that many calls of that one run. What holds the fix is the text rule and the unit cases 8 and 9, on every machine.
- Anything about the cause, which was read and not seen; anything about `Follow` through the text of a link unless `metadata(ls)` counts; anything about `set_socket_mode` unless `symlink_metadata(l/)` counts or case 15 of `platform_mode` fails.
- Anything at all when no run showed the two targets: three starts that did not run, a run that is still waiting, the first 10:30 UTC after the push, or a run that failed in front of its tests. Then the task is merged on the Linux check alone, stays open on the board, and the first nightly run on main that ran decides.

### 7. What was run

Nothing below ran on macOS 26. No failure was run again; the only failures were those that a seeded fault or (a) of case 22 was meant to give.

On the Mac of the loop (macOS 27.3.1, arm64, 12 processors, rustc 1.101.0, an ordinary user), in the worktree at 5f63f47:

| Command | Result |
| --- | --- |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first | 1 passed |
| `cargo test -p pero-platform` | 122 passed, the ten of `open::tests::` among them |
| `cargo test -p pero-acceptance --test platform_mode --test platform_open --test platform_open_slash --test platform_walk` | 27, 31, 6 and 24 passed |
| `cargo test -p pero-acceptance --test config_links --test config_open --test config_secrets` | 20, 31 and 64 passed |
| `scripts/check.sh`, whole, once | Exit 0, `==> all checks passed`; 83 lines `test result: ok`, no failure |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Clean |
| `RUSTDOCFLAGS="-D warnings" cargo doc -p pero-platform --no-deps` | Clean |

The six lines of `platform_open_slash`, in every staging: case 1, `200 NotADirectory, 0 a regular file, 0 anything else` for each of the five questions; case 6, `200 refused by the system, 0 refused by the function` for each of the three calls.

In a Linux container (`ubuntu:26.04`, kernel 7.0.12-linuxkit, 12 processors, rustc 1.101.0, the user id 1001, the tree read-only, the temporary folders on ext4, the build in a folder that was cleaned before and after):

| Command | Result |
| --- | --- |
| `cargo test --locked --offline -p pero-platform` | 119 passed, the ten of `open::tests::` among them |
| `cargo test --locked --offline -p pero-acceptance --no-fail-fast --test platform_mode --test platform_open --test platform_open_slash --test platform_walk` | 27, 31, 6 and 24 passed; the six lines with the counts of the Mac |

In the scratch copy, on the Mac and in the container: the ten unit tests against the 47 faults (the same result on both systems); the cases 2 to 6 against the 47 faults under six systems (288 rows, the same on both); the seven frozen targets on the Mac and the four platform targets on Linux against each of the eight faults that the unit tests and the cases had not caught (all passed); case 22 (a) and (b); the two probes of the closed handle, and the first of them with the seeded leak; the made error as text. On the Mac only: the linter with the rule bypassed for both modes. In the container only: the probe with no descriptor free, with the code of the task and with the seeded fault.

## Not verified

- Nothing ran on macOS 26. Whether the fault comes there, and what case 1 counts, is first known from the run of section 13.
- The new target was not run 20 times in a row (case 17): that is the integration tester’s.
- The whole workspace on Linux, the temporary folders on tmpfs, and anything as the user 0 were not run.
- The probe with no descriptor free ran on Linux only.
- The lint for the Linux target ended from the build of the worktree without compiling anew; the sources had not changed since the developer ran it.

## For the main session

- The role file asks that every shell command begins with `cd <worktree> &&`, and the working folder does not stay between calls. So `cargo` and the check ran as `cd <folder> && <one command>`; git ran as `git -C`; nothing else was chained.
- `ls -d ~/.pero` at the start and at the end: the folder does not exist. The disk had between 64 and 93 GB free at each check before a build or a container run. Three container runs, each `docker run --rm` with the name `pero-linux-cr1-035`; none is left. Nothing was pushed, no pull request was opened, no workflow was started, and the `pero` binary was never started by hand.
- The leftovers are in `notes.md`, section “Code review 1”. One of them is a mistake of this review: in the second container run the seeded leak used up the 1024 descriptors of the test process, so 561 small temporary folders of the cases that ran after it could not be removed by their own cleanup and are left on the volume `pero-linux-ext4`. The rows of that run behind the leak were thrown away; the matrix was run again with a limit of 65536 descriptors, and that run left nothing.
