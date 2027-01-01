# 035-platform-open-slash-macos-26: test cases

Design iteration 1. The statements (F, Q, M, P, W, V) are in `spec.md`.

Kinds: **A** an acceptance test, frozen, in the new target `tests/acceptance/tests/platform_open_slash/`; **U** a unit test of the crate, in `crates/pero-platform/src/open.rs`; **R** a point of the code review, by reading, and in case 22 by a run in a scratch copy; **C** a command of the integration tester; **I** integration, on GitHub.

No frozen test of another task changes. The frozen targets `platform_open` and `platform_mode` run as they are (case 19).

## Conventions

- `t` is a temporary folder of the case, made with `tempfile::tempdir()`; `t/<rest>` is its path, a `/` and `rest`, joined as bytes (Q3).
- `open(p, F)` is `pero_platform::open_regular(p, LastLink::Follow)`, and `open(p, R)` is the same with `LastLink::Refuse`.
- “Both modes” means one call with `F` and one with `R`.
- The five tails are `/`, `//`, `/.`, `/./` and `/..`.
- A file “with `body`” is a regular file with the four bytes `body`.
- A link “to `x`” is a symbolic link whose text is the absolute path of `x`, as `tempfile::tempdir()` names the folder; a link “with the text `x`” has exactly that text.
- “The text of F5” is `the path asks for a folder and the entry is not a folder`.
- “`Io(NotADirectory)` for `p`” means: `Err(OpenError::Io { path, source })`, where the bytes of `path` are the bytes of `p`, `source.kind()` is `std::io::ErrorKind::NotADirectory`, and, when `source.raw_os_error()` is `None`, `source.to_string()` is the text of F5 (Q3, Q4).
- “`Folder` for `p`” means: `Err(OpenError::NotRegular { path, kind })`, where the bytes of `path` are the bytes of `p` and `kind` is `EntryKind::Folder`.
- A failure names the call and the answer, with `{:?}` of the answer (Q5).

## The new target

Six tests, one for each case; the number in the name of a test is the number of its case (Q6). Q1 to Q5 hold for each.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | The three stagings of Q7, one after the other: `plain`, `mode`, `name`. For `mode`, the start check of Q7: the mode of `t/x` is set to `0o700` and read back, then to `0o755` and read back | For each staging 200 rounds. A round is six steps of the staging, each followed by one question, in this order: `std::fs::metadata(t/l/)`; `std::fs::symlink_metadata(t/l/)`; `std::fs::File::open(t/l/)` and, when it succeeds, `metadata()` of the handle; `std::fs::metadata(t/ls)`; `std::fs::symlink_metadata(t/l/.)`; the control `std::fs::metadata(t/l)`. Each of the first five answers is counted as an error of the kind `NotADirectory`, as a regular file, or as anything else | The control is a regular file of four bytes in every round; when it is not, the case fails with the staging and the round. The start check of `mode` reads back each mode that it set; when it does not, the case fails. No count fails the case. After each staging the case writes its line of Q11, three lines in all, to `std::io::stderr()` | Q7, Q8, Q9, Q11; section 4.6 | A |
| 2 | In `t`: the file `f` with `body`; the link `l` to `t/f`; the link `lr` with the text `f`; the link `ll` to `t/l`; the link `n` with the text `/dev/null`. Nothing is changed afterwards | For each of the six bases `t/f`, `t/l`, `t/lr`, `t/ll`, `t/n` and `/dev/null`, and each of the five tails: `open(<base><tail>, F)` and `open(<base><tail>, R)`. 60 calls | Every call is `Io(NotADirectory)` for the path that was given | F3, F5, F7, F10 (a) | A |
| 3 | In `t`: the folder `d`; the link `ld` to `t/d`; the folder `shut` | (a) For `t/d` and `t/ld` and each of the five tails, both modes: 20 calls. (b) For each of the whole paths `.`, `..`, `./`, `../`, `/`, `//`, `/.` and `/..`, both modes: 16 calls. (c) The mode of `t/shut` is set to `0o000` and read back; then `open(t/shut/, …)` and `open(t/shut//, …)`, both modes, 4 calls, whose answers are kept; then the mode of `t/shut` is set to `0o755`; only then are the four answers judged | (a), (b), (c): every call is `Folder` for the path that was given. In (c) the case fails when the mode `0o000` is not read back | F3, F4, F7, F10 (b), F10 (c); Q2 | A |
| 4 | In `t`: the link `gone` with the text `nowhere`, which names nothing; no entry `nothing` | For `t/gone` and `t/nothing` and each of the five tails, both modes: 20 calls | Every call is `Err(OpenError::Io { path, source })` with the bytes of the path that was given and `source.kind()` `NotFound` | F7, F10 (d) | A |
| 5 | In `t`: the five files `...`, `a.`, `.b`, `..c` and `d..`, each with `body` | `open(t/<name>, F)` and `open(t/<name>, R)` for each of the five names: 10 calls | Every call is `Ok`, and `size()` of the answer is 4 | F2, F8 | A |
| 6 | The three stagings of Q7, one after the other: `plain`, `mode`, `name`, with the start check of `mode` as in case 1 | For each staging 200 rounds. A round is five steps of the staging, each followed by one call, in this order: `open(t/l/, R)`; `open(t/l/, F)`; `open(t/l/., R)`; the control `open(t/l, F)`; the control `open(t/l, R)` | Each of the first three calls is `Io(NotADirectory)` for the path that was given, and is counted as refused by the system when its source has a number, and as refused by the function when it has none. `open(t/l, F)` is `Ok` with `size()` 4. `open(t/l, R)` is `Err(OpenError::NotRegular { path, kind })` with the bytes of `t/l` and the kind `EntryKind::Link`. A failure names the staging, the round, the call and the answer. After each staging the case writes its line of Q11, three lines in all | F3, F5, F8; Q7, Q8, Q10, Q11 | A |

What the counts of the cases 1 and 6 are expected to be on a system without the fault, which is what the Mac of the loop and Linux showed in the prototype: in case 1, `200 NotADirectory, 0 a regular file, 0 anything else` for every question of every staging; in case 6, `200 refused by the system, 0 refused by the function` for every call of every staging. Neither is an expectation of a test: case 1 judges no count, and case 6 passes with any split of the 200 between the two.

## Unit tests

In the test module of `crates/pero-platform/src/open.rs`. Each compares a path in an error with the given path by `as_os_str().as_bytes()`, because `==` of two paths does not see a `/` or a `.` at the end.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 7 | Nothing on disk | `asks_for_a_folder` for each text of two lists. First list: `/`, `//`, `a/`, `a//`, `/a/b/`, `.`, `..`, `a/.`, `a/..`, `/.`, `/..`, `./`, `../`, `a/./`, `a/../`, and the two paths of the bytes `[0xff, b'/']` and `[0xff, b'/', b'.']`. Second list: the empty path, `a`, `/a`, `a/b`, `./a`, `../a`, `a/.b`, `a/b.`, `a/...`, `...`, `.a`, `a.`, `a/..b`, `a/. ` (a dot and a space), `a/ .` (a space and a dot), and the two paths of the bytes `[0xff]` and `[b'a', b'/', 0xff]` | `true` for every text of the first list, `false` for every text of the second | F2 | U |
| 8 | In `t`: the file `real` with `body` | For each of the texts `t/l/`, `t/real/`, `t/real//`, `t/real/.`, `t/real/./`, `t/real/..`, `.` and `..`: a new handle `std::fs::File::open(t/real)`, and `opened_answer(<handle>, <text>)`. The text need not name the file: this is what a system with the fault gives the function | Every answer is `Err(OpenError::Io { path, source })`: the bytes of `path` are those of the text, `source.kind()` is `NotADirectory`, `source.raw_os_error()` is `None`, and `source.to_string()` is `NOT_A_FOLDER` | F3, F5; P1 | U |
| 9 | In `t`: nothing but `t` itself | (a) For each of the texts `t/`, `t/.`, `t/x/..` and `.`: a new handle `std::fs::File::open(t)`, and `opened_answer(<handle>, <text>)`. (b) For each of the texts `/dev/null/` and `t/n/.`: a new handle `std::fs::File::open("/dev/null")`, and `opened_answer(<handle>, <text>)` | (a) `Err(OpenError::NotRegular { path, kind })` with the bytes of the text and `EntryKind::Folder`. (b) The `Io` of case 8, with the bytes of the text | F4, F5 | U |
| 10 | In `t`: the file `real` with `body` | `opened_answer` with a path that does not ask for a folder: (a) a handle of `t/real` with each of the texts `t/real`, `t/...`, `t/a.` and `t/..c`; (b) a handle of `t` with the text `t`; (c) a handle of `/dev/null` with the text `/dev/null` | (a) `Ok`, and `size()` is 4. (b) `NotRegular` with `Folder`. (c) `NotRegular` with `EntryKind::Device`. Each with the bytes of the text where the answer holds a path: what `look` answers, unchanged | F8, F11 | U |
| 11 | Nothing on disk | `failed_answer(<text>, <named>, std::io::Error::from_raw_os_error(13))` for each text of `a/`, `a//`, `a/.`, `a/..`, `..` and `a`, and each `named` of `None` and `Some` of the six values of `EntryKind` | For a text that asks for a folder, which is every text but `a`: `NotRegular` with `Folder` and the bytes of the text when `named` is `Some(EntryKind::Folder)`; in the six other cases `Io` with the bytes of the text and a source whose `raw_os_error()` is `Some(13)`. For `a`: `NotRegular` with the kind and the bytes of the text for each `Some`; `Io` with the bytes of the text and the number 13 for `None` | F7, F8 | U |

The unit tests 27, 28 and 29 of 135 stay as they are and still pass (F8, F9).

## Reading

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 12 | The diff of `crates/pero-platform/src/open.rs` against main | Read `open_regular` and the three private functions | `open_regular` is: the open with `sys::open_flags(last_link)`; for a handle, `opened_answer(file, path)`; for an error, the one question of O7 (`std::fs::metadata` for `Follow`, `std::fs::symlink_metadata` for `Refuse`) and `failed_answer` with the kind that the question named and the error of the open. `opened_answer` is the only caller of `look` outside the tests and calls it once. `asks_for_a_folder` and `failed_answer` ask the system nothing, and `opened_answer` nothing but through `look`. Nothing is asked before the open. The signatures and the text of the constant are those of section 7.3. `crates/pero-platform/src/sys/` is unchanged | F9, F11 | R |
| 13 | The same | Read every way out of `opened_answer`, and the lines that the task adds outside the tests | On every way that does not return `Ok` the handle is dropped before the function returns, and it is kept nowhere. No line reads from a handle. The added lines hold no `unwrap`, `expect`, `panic`, `unsafe`, `cfg(target_os` and no `libc::`. The public items of the file, their derives, their signatures and the messages of `OpenError` are those of main; `crates/pero-platform/src/lib.rs` is unchanged | F1, F5, F13 | R |
| 14 | The same | Compare the comments with section 7.4 | The four places hold the new texts, character for character. Lines 176 to 198 of the file at main 723da82, the third and the fourth limit, are unchanged, apart from what 028 has changed in them if it was merged first. The file holds none of `unsafe`, `target_os`, `libc::`, `Not seen, and`, `replacing or removing no link on its path` | F12 | R |
| 15 | `git diff main -- tasks/135-config-secrets-open` | Compare with section 11 of the specification | `spec.md` of 135 holds the pointer paragraph and the twelve new texts of 11.1, and `test-cases.md` of 135 the pointer paragraph and the two new texts of 11.2, each character for character and at the place that section 11 names. The diff shows no other change of the two files | M1, M2 | R |
| 16 | `git diff main...HEAD --stat` | Compare with W1 | Only: `crates/pero-platform/src/open.rs`; files below `tests/acceptance/tests/platform_open_slash/`; the two documents of 135; files of this task folder; `docs/open-questions.md`. In `docs/open-questions.md` only the section of this task is new | W1 | R |

## Commands

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 17 | The task worktree, on the task branch, on the Mac of the loop | `cargo test -p pero-acceptance --test platform_open_slash`, 20 times in a row | Every run ends with `test result: ok. 6 passed; 0 failed`. Every run prints the six lines of Q11. The lines of the first run, and every line of a later run whose counts differ from it, are in `integration-N.md`. A failure is reported with its message, which names the call and the answer, and is not run again to make it pass | P2, P6 | C |
| 18 | The same | `scripts/check.sh`; then the command of case 38 of 135, the lint for the target of the other system | Both exit with 0 | W2 | C |
| 19 | The same | `git diff --exit-code main -- tests/acceptance/Cargo.toml tests/acceptance/tests/platform_open tests/acceptance/tests/platform_mode`; then `git diff main...HEAD --stat -- tests/acceptance`; then `cargo test -p pero-acceptance --test platform_open --test platform_mode` | The first diff prints nothing. The second names only files below `tests/acceptance/tests/platform_open_slash/`. `platform_open` passes with 31 tests and `platform_mode` with 27 | F8, F12, W1; section 10 | C |
| 20 | The same | `cargo test -p pero-platform -p pero-config`; then `cargo doc -p pero-platform --no-deps` with `RUSTDOCFLAGS="-D warnings"` | Every test passes: the cases 7 to 11, the unit tests 27 to 29 of 135, and the unit test of `pero-config` that calls `open_regular` with `Follow` for paths with a `/` at their end (case 41 of 136). The documentation is built without a warning | F8, F12, P1 | C |
| 21 | The tree of the task branch, read-only, in a Linux container of the loop, as an ordinary user, with `TMPDIR` on the ext4 volume | `cargo test -p pero-platform`; `cargo test -p pero-acceptance --test platform_open --test platform_mode --test platform_open_slash` | Everything passes; `platform_open_slash` with 6 tests, and its six lines are in `integration-N.md` | P3 | C |

## The stand-in for the fault, in the code review

No machine of the loop has the fault, and on a system without it the acceptance cases pass with and without the change. This case gives the function a system that misbehaves, in a scratch copy that is never committed. The copy stays under `target/`, as the “Cleanup” section of `CLAUDE.md` has it, and is named in the review as a leftover.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 22 | A scratch copy of the tree of the task branch under `target/`, never committed. In the copy, `open_regular` gets a stand-in for the fault: a path whose bytes end in `/` is opened without the slashes at its end and without `O_NOFOLLOW`; and a switch that makes `open_regular` use the answer of `look` in place of that of `opened_answer`. How the two are made is free; the design read two environment variables in its copy. The code reviewer makes the copy and runs it: the case asks whether the tests can tell the change from its absence, which is a question of the review | (a) With the stand-in and the switch on: `cargo test -p pero-acceptance --test platform_open --test platform_open_slash` and `cargo test -p pero-platform --lib open::`. (b) With the stand-in and the switch off, which is the code of the task: the same two commands. Then `cargo clean` of the copy | (a) Case 15 of `platform_open` fails with the message of H3, `expected Io with the kind NotADirectory, got Ok(OpenedFile …`; the cases 2 and 6 of `platform_open_slash` fail with an `Ok`; the unit cases 7 to 11 pass, because they do not go through `open_regular`. Case 21 of `platform_open` fails too, because the stand-in is wider than the fault. (b) Both targets pass, and the lines of case 6 say `0 refused by the system, 200 refused by the function` for `open(l/, R)` and for `open(l/, F)` in each staging, and `200 refused by the system, 0 refused by the function` for `open(l/., R)` | P4; F3, F5 | R |

## Integration

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 23 | The pull request of the task | The check `check (ubuntu-latest)` | It passes. It is the first run of the target `platform_open_slash` on the Linux of GitHub; a failure of one of its cases is a finding against the statement that the case names | P3; V4 | I |
| 24 | The pushed branch of the task | One run of the workflow `check-macos` for the branch, started by the publish session and approved by the person, by V2. From its log the session reports what V3 lists | By V4: the run ran; the `test result` line of `platform_open` says `ok. 31 passed; 0 failed`, and that of `platform_open_slash` says `ok. 6 passed; 0 failed`. The six lines of Q11 and the release of the system are reported word for word and go to the board. Each outcome is read by the table of V5; a failure of one of the unit cases 7 to 11 in that run is read by V6 | P5; V1 to V7 | I |

## What only one system can check

- **That the system gives the file.** Seen once, on macOS 26. No machine of the loop does it, so the way of the function that refuses an opened regular file runs only in the unit cases 8 and 9 and under the stand-in of case 22. On the runner, case 1 says whether the system of that run did it, and case 6 whether the function then refused: case 24.
- **The staging `mode` as the user 0.** By the reading that user is asked for no cached right, so the staging stages nothing for it. Every run of the loop and of the runner is a run of an ordinary user.
- **Row (c) of case 3.** An ordinary user gets `Folder` by the question after a failed open (F7); the user 0 opens the folder and gets `Folder` from the handle (F4). The expected answer is the same.

## Coverage

| Statement | Cases |
| --- | --- |
| F1 | 13, 16 |
| F2 | 5, 7 |
| F3 | 2, 3, 6, 8, 22 |
| F4 | 3, 9 |
| F5 | 2, 6, 8, 9, 13, 22 |
| F6 | 12 (by reading: `opened_answer` passes an `Io` of `look` on) |
| F7 | 2, 3, 4, 11 |
| F8 | 5, 6, 10, 11, 19, 20 |
| F9 | 12 |
| F10 | 2 (a), 3 (b, c), 4 (d) |
| F11 | 10, 12 |
| F12 | 14, 19, 20 |
| F13 | 13 |
| Q1 to Q6 | Hold for the cases 1 to 6; read by the design reviewer in this file and by the code reviewer in the target |
| Q7, Q8 | 1, 6 |
| Q9 | 1 |
| Q10 | 6 |
| Q11 | 1, 6, 17 |
| Q12 | 2, 3, 4, 5 |
| M1, M2 | 15 |
| M3 | Holds by the merge |
| P1 | 8, 20 |
| P2 | 17, 19 |
| P3 | 21, 23 |
| P4 | 22 |
| P5 | 24 |
| P6 | 17, 24 |
| W1 | 16, 19 |
| W2 | 18 |
| V1 to V7 | 24 |

## Count

24 cases: 6 acceptance (1 to 6), 5 unit (7 to 11), 6 of the code review (12 to 16 by reading, and 22 by a run in a scratch copy), 5 commands (17 to 21), 2 integration (23, 24).
