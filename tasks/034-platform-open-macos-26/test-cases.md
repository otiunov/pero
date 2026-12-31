# 034-platform-open-macos-26: test cases

Design iteration 1. The statement numbers F, S, M, P and W refer to section 8 of `spec.md`, D to its section 4 and V to its section 11. A statement of another task is written with its task, as in “135: V4”.

The numbers go on from those of 135 and 026, whose target this is: 135 has the cases 1 to 44 and 026 the cases 45 to 60. The cases 24 and 25 keep their numbers and change; case 61 is new.

Kinds: **A** an acceptance test, frozen, in `tests/acceptance/tests/platform_open/`; **U** a unit test of the crate; **R** a point of the code review, by reading; **C** a command of the integration tester; **I** integration, on GitHub. There is no new case of kind U: `spec.md`, D6 and section 10, says why, and which existing tests hold the function.

Conventions are those of `tasks/135-config-secrets-open/test-cases.md`: `t` is a new temporary folder, `file(path, content, mode)`, `pipe(path)`, `me` the user of the test, `F` and `R` the two values of `LastLink`, and “The swap” with its floors, its rounds and its line of a case.

## The swap cases that change

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 24 (changed) | `file(t/x, ten bytes x, 0o600)`; `file(t/y, twenty bytes y, 0o640)`; `one` = `t/y` and `other` = `t/x`, each under the name `t/p` by a new symbolic link | The rounds of the case; the reader calls `open(t/p, F)`; floor 3 000 moves | Every answer is (a) `Ok(0o600, me, 10)` whose file gives ten bytes `x`, or (b) `Ok(0o640, me, 20)` whose file gives twenty bytes `y`. On Linux, and only there, also (c) `NotRegular(Folder)` with the path `t/p`. On macOS, and only there, also (d) `Io` with the path `t/p` whose source has the kind `InvalidInput` and a number of the system. Neither (c) nor (d) need come. Every other answer fails the case at that call, with the answer and the number of the call in the message: another error, an `Ok` with the mode of one file and the size or the bytes of the other, (c) on macOS, (d) on Linux, an `Io` of the kind `InvalidInput` without a number, an `Io` of another kind. Every round ends by its floors, for which only (a) and (b) count. The line of the case names four counts | S1, S3, S4, S5, S8; 135: V4, C1, O3, K5 | A |
| 25 (changed) | `file(t/x, ten bytes x, 0o600)`; `pipe(t/q)`; `one` = `t/q` and `other` = `t/x`, each under the name by a new symbolic link | The rounds of the case; the reader calls `open(t/p, F)`; floor 3 000 moves | Every answer is (a) `Ok(0o600, me, 10)` whose file gives ten bytes `x`, or (b) `NotRegular(NamedPipe)` with the path `t/p`. On Linux also (c), on macOS also (d), each as in case 24 and only there. Every other answer fails the case. The reader of every round ends: a call that waited in the open of the pipe would never return, and the watchdog would end the test. The line of the case names four counts | S2, S3, S4, S5, S8; 135: N1, O2, O3, O6, V4, K5 | A |

What these two cases cannot do:

- They do not require the answer (d): a run in which it never comes passes. On macOS 27 it did not come in the runs of the design.
- They cannot make the system give it. On every machine of the loop the branch of the judge for (d) is run by case 61 only.
- In case 25 an open that the system refused, whose question then met the pipe, is counted as (b) (`spec.md`, 3.2).

The cases 43 and 44 are unchanged and stay strict: neither allows (c) or (d) on either system (S3, S5).

## The judge of the new answer

One test in `swapped.rs` that does not call the function under test. It is of kind A and frozen like the others.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 61 (new) | A new temporary folder `t`. The test asks `std::fs::read_link(t)`, which must fail with the kind `InvalidInput` and a number `i`, and `std::fs::read_link(t/missing)`, which must fail with the kind `NotFound` and a number `m`; when either gives something else, the test fails and names what the system gave. The name is `Path::new("/t/p")`. Built answers: (1) `Seen::Refused(OpenError::Io { path: "/t/p", source: io::Error::from_raw_os_error(i) })`; (2) the same error with each of the paths `/t`, `/`, `/t/p/` and `/t/q`; (3) `Io` with `/t/p` and a source made by `io::Error::new(io::ErrorKind::InvalidInput, …)`, which has no number; (4) `Io` with `/t/p` and `io::Error::from_raw_os_error(m)`; (5) `NotRegular` with `/t/p` and each of the six kinds of `KINDS`; (6) `Seen::File { mode: 0o600, owner: 0, size: 10, bytes: Ok(ten bytes x) }` | `invalid_on_macos(&answer, name, 3)` for each; and `folder_on_linux(&answer, name, 2)` for (1) | (1) is `Some(3)` where `Platform::current()` is `Macos` and `None` where it is `Linux`. (2) to (6) are `None` on both systems. `folder_on_linux` gives `None` for (1) on both systems. A failing check names the built answer after `case 61:` | S3, S6; D4, D5 | A |

## The function, by tests that exist

No case is new here. These tests are unchanged and must still pass; they are what holds `open_regular` while its comment changes (F1, F3).

| # | Where | What it holds | Checks | Kind |
| --- | --- | --- | --- | --- |
| 135: 20 to 23 | `platform_open` | An open that the system refuses, on a path that names a regular file or nothing: `Io` with the path as given and the error of the open | F3 | A |
| 135: 26 | `platform_open` | `src/open.rs` holds none of `unsafe`, `target_os`, `libc::`, in a comment either | F2 | A |
| 018: 25 | `platform_mode` | The ten lines of the third limit stand in `src/open.rs`, and the two old texts do not | F2 | A |
| 135: 27 to 29 | `src/open.rs`, `src/sys/mod.rs` | `look` answers for the handle; the flags of the open | F1 | U |
| 026: 58, 59 | `platform_open` | The judge of (c), and the line of the system | S5 | A |

## Reading

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 62 | The diff of the task branch against main | Read what changed under `tests/acceptance/` | Only the three files of section 7. Every line that is changed or removed is one of the changes main-1, main-2, swap-1 and swapped-1 to swapped-7; 15 lines are removed. What is added has the interface of section 7. The floors, the rounds, the ends of the reader, the report of a failing round, `folder_on_linux`, the cases 43, 44, 58 and 59 and `support.rs` are unchanged. No added line sleeps, reads the time, asserts a duration, or holds `cfg(target_os` or `unsafe`. Case 61 does not call `open_regular`, and outside its temporary folder it names no path of the system. If the author departed from `frozen-change.diff`, `notes.md` says where, and the departure changes none of this | S5, S6, S7, W1 | R |
| 63 | The same diff | Read `invalid_on_macos` and the judges of the four cases | `invalid_on_macos` answers `Some(index)` only when `Platform::current()` is `Platform::Macos` and the answer is `OpenError::Io` whose path is `t/p` by `same_path` and whose source has the kind `InvalidInput` and a `raw_os_error()`; otherwise `None`. It compares no number and no text of the system. Only the judges of the cases 24 and 25 call it, each in the last branch, after `folder_on_linux` with the index 2 and itself with the index 3; and `INVALID_ON_MACOS` is the fourth text of `answers` of both plans, the one with the index 3. Reading is all that holds the index on a machine where the answer does not come. The judges of the cases 43 and 44 have no such branch, and no judge allows any other new answer | S1, S2, S3, S4 | R |
| 64 | The same diff | Read what changed under `crates/` | Only `crates/pero-platform/src/open.rs`, and in it only lines of the documentation comment of `open_regular`: the three places of section 6, character for character. Lines 175 to 187 of main are unchanged. No line of code, no test and no other file of the crate changed | F1, F2 | R |
| 65 | The same diff | Read the four documents of section 9 | Each holds its pointer paragraph and its new texts, character for character, each new text in the place of its old one, and nothing else of the file changed. No text says that the answer was seen for `Refuse`, for a path without a link or for a link above the last part, and none names a release of macOS as the only one that gives it | M1, M2, M3, M4; D9 | R |

## Commands

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 66 | The task worktree, on the task branch, on macOS | `cargo test -p pero-acceptance --test platform_open`, 20 times in a row, each under a time limit, the output of each run in a file | Every run ends with `31 passed; 0 failed`. Every run holds the four lines of the swap cases, each with `2 of 2 rounds passed`; those of the cases 24 and 25 end with the two counts of S8. The count of (d) of every run is written to `integration-N.md` with the release of macOS; a count above 0 passes and is reported (P4). A failure of a swap case is reported with its message and its output and is not run again to make it pass | P1, P4, S8 | C |
| 67 | The same | `scripts/check.sh` | It exits with 0. `platform_mode` passes with its case 25 and `platform_open` with its case 26 | W2, F2 | C |
| 68 | The same | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`, with the one exception that case 83 of 014 names | It exits with 0 | W2; 135: case 38 | C |
| 69 | The same | `git diff --stat main...HEAD` | The files of W1 and no other | W1 | C |
| 70 | A container with Linux, the tree mounted read-only, the build on a volume, the temporary folders on ext4, an ordinary user, under a time limit | `cargo test --locked -p pero-acceptance --test platform_open -- --nocapture` | `31 passed; 0 failed`. Four lines with `20 of 20 rounds passed`; in those of the cases 24 and 25 the count of (d) is 0, and the count of (c) is written to `integration-N.md` with the line of the system. A failure that names an answer is a finding and is not run again | P2, S1, S2, S3 | C |

## Integration

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 71 | The pull request of the task | The check `check (ubuntu-latest)` | It passes. In its log the target `platform_open` ends with `31 passed; 0 failed`, and its four lines of the swap cases say `20 of 20 rounds passed` | P2, W2 | I |
| 72 | The pushed branch | One run of `check-macos`, started, awaited and reported by the publish session as V2 and V3 say | A run that ran shows `platform_open` with `ok. 31 passed; 0 failed`. The report holds the release of macOS, the four lines of the swap cases and the counts of (d). V5 says what every other outcome means; no run is started again to make it pass | P3, P4; V1 to V7 | I |

## What only one system can check

- The answer (d) comes only from the system: on the macOS 26 of the runner it is expected, on macOS 27 it did not come, and on Linux it is not allowed. Only case 72 can show that the widened cases hold where the fault was seen.
- The answer (c) comes only on Linux, and case 70 and case 71 are where it can.
- Case 61 runs on both systems and expects of each what S6 says.

## Coverage

| Statement | Cases |
| --- | --- |
| F1 | 64; 135: 27 to 29 |
| F2 | 64, 67; 135: 26; 018: 25 |
| F3 | 135: 20 to 23 |
| S1 | 24, 63, 70 |
| S2 | 25, 63, 70 |
| S3 | 24 and 25 for every answer that comes; 61 for the shape of (d) and for where it is allowed; 63 for how the judges use it |
| S4 | 63; 61 for the index that the function returns |
| S5 | 62; 026: 58, 59 |
| S6 | 61, 62 |
| S7 | 62 |
| S8 | 66, 70, 72 |
| M1 to M4 | 65 |
| M5 | No case: a statement of time |
| P1 | 66 |
| P2 | 70, 71 |
| P3 | 72 |
| P4 | 66, 70, 72 |
| W1 | 62, 64, 69 |
| W2 | 67, 68, 71 |

## Count

Fourteen cases of this task: 3 of kind A (24 and 25 changed, 61 new), 4 of kind R (62 to 65), 5 of kind C (66 to 70), 2 of kind I (71 and 72), and none of kind U. The target `platform_open` has 31 tests.
