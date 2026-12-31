# 026-platform-open-swap-answer: test cases

Design iteration 3. The statement numbers F, S, M, P and W refer to section 7 of `spec.md`, D to its section 4. A statement of 135 is written with its task, as in “135: V4”. The numbers of iteration 1 are kept: the cases 58, 59 and 60 and the statements S11 to S14 and P4 came with iteration 2. Iteration 3 added no case and no statement; it changed the words of the cases 46, 48 and 49, for the second place of the comment of `open_regular`, for the amendments 8.1 (m) and (n), and for finding 6 of design review 2.

Task 136-config-open added one marked sentence to this file, to the last point of the section “What only one system can check”. The old and the new text stand in section 8 of `tasks/136-config-open/spec.md`. No case changed, and the frozen target `platform_open` is as it was. The added sentence holds from the merge of 136.

Task 034-platform-open-macos-26 changed the rows of the cases 24 and 25 of this file: on macOS they allow one answer more, (d). The old and the new text stand in section 9 of `tasks/034-platform-open-macos-26/spec.md`, and case 61 of `tasks/034-platform-open-macos-26/test-cases.md` is for that answer what case 58 is for (c). What the cases 52 and 56 name of a run, 30 tests and the end of the lines of the cases 24 and 25, is of the merge of 026. The changed rows hold from the merge of 034.

The numbers continue those of `tasks/135-config-secrets-open/test-cases.md`, whose last case is 43, because the tests of the target `platform_open` carry the number of their case in their name. The cases 24, 25 and 43 are cases of 135 that this task changes; case 44 is new and is added to the list of 135; the cases from 45 on are for the statements of this task alone. Two of them, 58 and 59, are tests in the target `platform_open`, which so has 30 tests.

Kinds, as 135 uses them:

- **A**: acceptance test in `tests/acceptance/tests/platform_open/`, frozen. The acceptance test author changes the three files of section 6 of the specification and no other.
- **U**: unit test next to the code.
- **R**: checked by the code reviewer by reading the local diff between main and the task branch.
- **C**: a command that the integration tester runs in the task worktree; it changes no tracked file. Every command gets a time limit, and long output goes to a file under `target/`.
- **I**: integration: what must hold on the pull request check.

Nothing of this design ran on Linux. On macOS the changed target was built and run in a scratch workspace, also with a stand-in that makes the tests take their branch for Linux (`notes.md`); what was measured there is evidence of the design and no test case.

## Conventions

Those of 135, with the changes of section 8.2 of the specification. In short, for the swap:

- `t` is a new `tempfile::tempdir()`, `file`, `pipe`, `F`, `R`, `me` and `open` are the helpers of 135, and `t/p` is the name that the swapper gives to `one` and to `other` in turn by `rename(t/next, t/p)`.
- A case is `rounds_of_a_case()` rounds, one after the other: 20 where `pero_platform::Platform::current()` is `Linux`, 2 where it is `Macos`. Each round has a `t`, entries and a wait of its own. The first round that fails fails the case.
- A round ends at the first of: an answer that is not allowed; the swapper has ended; or at least 20 000 calls, at least the floor of moves of the case, and each of the answers (a) and (b) seen at least once. The test waits for the reader with `pero_acceptance::wait_for`, whose watchdog only ends a failing test. Nothing sleeps, reads the time or asserts how long a round took.
- “The line of the case” is `platform_open: case N: P of R rounds passed; the numbers of the reader: C calls returned, M moves, K times <answer>, …`, written directly to standard error with one write when the case ends and at least one round has passed.
- “The line of the system” is `platform_open: the system: kernel K; processors P; the folder of a round F; its mount M`, written directly to standard error with one write, on Linux only and once in a run of the target, before the first round of the run starts its swapper. Its parts are defined in section 6.2 of the specification, “The line of the system”.

## The swap cases

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 24 (changed) | `file(t/x, ten bytes x, 0o600)`; `file(t/y, twenty bytes y, 0o640)`; `one` = `t/y` and `other` = `t/x`, each under the name by a new symbolic link; at the start `t/p` is a symbolic link to `t/x` | The rounds of the case; the reader calls `open(t/p, F)`; floor 3 000 moves | Every answer is (a) `Ok(0o600, me, 10)` whose file gives ten bytes `x`, or (b) `Ok(0o640, me, 20)` whose file gives twenty bytes `y`. On Linux, and only there, also (c) `NotRegular(Folder)` with the path `t/p`, which need not come. On macOS, and only there, also (d) `Io` with the path `t/p` whose source is an error of the system of the kind `InvalidInput`, which need not come (text of 034). Every other answer fails the case at that call, with the answer and the number of the call in the message: another error, an `Ok` with the mode of one file and the size or the bytes of the other, and on macOS the answer (c). Every round ends by its floors | S1, S5, S6, S7, S9; 135: V4, C1, O3, K5 | A |
| 25 (changed) | `file(t/x, ten bytes x, 0o600)`; `pipe(t/q)`; `one` = `t/q` and `other` = `t/x`, each under the name by a new symbolic link; at the start `t/p` is a symbolic link to `t/x` | The rounds of the case; the reader calls `open(t/p, F)`; floor 3 000 moves | Every answer is (a) `Ok(0o600, me, 10)` whose file gives ten bytes `x`, or (b) `NotRegular(NamedPipe)` with the path `t/p`. On Linux, and only there, also (c) as in case 24. On macOS, and only there, also (d) as in case 24 (text of 034). Every other answer fails the case, and on macOS the answer (c) does. The reader of every round ends: a call that waited in the open of the pipe would never return, and the watchdog would end the test | S2, S5, S6, S7, S9; 135: N1, O2, O3, O6, V4, K5 | A |
| 43 (changed in its rounds only) | As in 135: `t/x`, `t/y`, the number `n` of a link in a circle; `one` = `t/y` under the name by a new hard link, `other` = `t/x` by a new symbolic link; at the start `t/p` is a symbolic link to `t/x` | The rounds of the case; the reader calls `open(t/p, R)`; floor 2 000 moves | As in 135, on both systems: (a) `Ok(0o640, me, 20)` whose file gives twenty bytes `y`, (b) `NotRegular(Link)` with the path `t/p`, or (c) `Io` with the path `t/p` whose source has the number `n`, which need not come. Never an `Ok` of `x`, no other error, and no `Folder` on either system | S3, S5, S6, S7, S9; 135: L2, K5, O2, O3, O7, V4 | A |
| 44 (new) | `file(t/x, ten bytes x, 0o600)`; `file(t/y, twenty bytes y, 0o640)`; `one` = `t/y` and `other` = `t/x`, each under the name by a new hard link, so as the file itself; at the start `t/p` is a hard link of `t/x` | The rounds of the case; the reader calls `open(t/p, F)`; floor 1 000 moves | On both systems every answer is (a) `Ok(0o600, me, 10)` whose file gives ten bytes `x`, or (b) `Ok(0o640, me, 20)` whose file gives twenty bytes `y`. No error at all: `NotRegular(Folder)` fails the case on Linux too. No `Ok` with the mode of one file and the size or the bytes of the other. Every round ends by its floors | S4, S5, S6, S7, S9; 135: V4, C1, O3, K5 | A |

The test names: `case_24_two_files_under_one_name_give_the_values_and_the_bytes_of_one_file`, `case_25_a_file_and_a_named_pipe_under_one_name_never_hold_the_call` and `case_43_a_file_and_a_link_under_one_name_never_give_the_file_behind_the_link` keep their names; the new test is `case_44_two_files_themselves_under_one_name_give_one_file_and_no_error`.

Edge cases that the four cases hold by how a round is built, and that no extra test stages:

- A round in which the reader never sees (a) or never sees (b) does not end by its floors: the watchdog ends it, and its output says that the swap was not seen (S7; unchanged from 135).
- A swapper that cannot make a link or cannot rename ends with its error, and the case fails with it (S7; unchanged).
- A round that cannot bring `other` under the name at its start fails with `case N: the start of the round: <error>` (S9).
- The answer (c) is counted and not required: a run in which it never comes passes (S1, S2).
- On Linux a text of `/proc` that cannot be read does not fail a round: the line of the system says `not read:` and the error (S12).

## The support of the swap cases

Two tests in `swapped.rs` that do not call the function under test, make no file and read nothing of the system (S14). They are of kind A and frozen like the others.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 58 (new) | No file. The name is `Path::new("/t/p")`. Built answers: (1) `Seen::Refused(OpenError::NotRegular { path: "/t/p", kind: Folder })`; (2) the same with each of the five other kinds of `KINDS`; (3) `NotRegular` with `Folder` and each of the paths `/t`, `/`, `/t/p/` and `/t/q`; (4) `Seen::Refused(OpenError::Io { path: "/t/p", source })` with a source made by `io::Error::other`; (5) `Seen::File { mode: 0o600, owner: 0, size: 10, bytes: Ok(ten bytes x) }` | `folder_on_linux(&answer, name, 2)` for each | (1) is `Some(2)` where `Platform::current()` is `Linux` and `None` where it is `Macos`. (2) to (5) are `None` on both systems. A failing check names the built answer after `case 58:` | S5, S14; D12 | A |
| 59 (new) | No file. A text of mounts of seven lines in the form of `/proc/self/mountinfo`: `proc` at `/proc`; `/` of the type `ext4` from `/dev/root` with the options `rw,relatime` and `rw,discard,errors=remount-ro`; a `tmpfs` at `/t` and one at `/tmpfs`; at `/mnt` first an `ext4` with two optional fields, then an `xfs` from `/dev/sdc1` with the options `rw,relatime` and `rw,attr2` and no optional field; and a line that is no line of mounts. The release is `7.0.0-1024-azure` with a line feed, the processors are 4 | `system_line(release, processors, folder, mounts)` for: (1) the folder `/tmp/.tmpAbCdEf`; (2) the folder `/mnt/work/.tmpAbCdEf`; (3) the first folder with an empty text of mounts; (4) the first folder with mounts that are an `Err` made by `io::Error::other("no mounts")`; (5) the release, the processors and the folder each an `Err` made by `io::Error::other`, with the texts `no release`, `no count` and `no folder` | Each returned text is compared whole and ends with one line feed. (1) `platform_open: the system: kernel 7.0.0-1024-azure; processors 4; the folder of a round /tmp/.tmpAbCdEf; its mount /, type ext4, source /dev/root, options rw,relatime and rw,discard,errors=remount-ro`: neither `/t` nor `/tmpfs` is taken, and the release has lost its line feed. (2) ends with `its mount /mnt, type xfs, source /dev/sdc1, options rw,relatime and rw,attr2`: the last of two mounts at one place, and the optional fields of the first are passed over. (3) ends with `its mount not found`. (4) ends with `its mount not read: no mounts`. (5) is `platform_open: the system: kernel not read: no release; processors not read: no count; the folder of a round not read: no folder; its mount not looked for`. A failing check says which after `case 59:` | S13, S14; D11, D12 | A |

The test names are `case_58_the_third_answer_is_one_shape_and_is_allowed_on_linux_only` and `case_59_the_line_of_the_system_names_the_mount_that_holds_the_folder`.

## Unit test

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 45 | The unit test of case 28 of 135 in `crates/pero-platform/src/open.rs`, `look_refuses_a_folder_handle_when_the_path_names_a_regular_file`, unchanged: a temporary folder with a folder `d`; `handle = std::fs::File::open(d)`; then `d` is removed and a regular file is written at `d` | `look(handle, d)`, as the test does today; the test is run by `cargo test -p pero-platform` | `NotRegular` with the path `d` and the kind `Folder`: a handle of a folder for a path that names a regular file is answered as a folder, and nothing is handed out. The test is unchanged against main and passes. This is the double for what Linux is inferred to hand the function (specification, 3.1, place A) | F3, D9 | U |

No new unit test (D9).

## Reading the diff

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 46 | The diff between main and the task branch | Read what changed under `crates/` | Only `crates/pero-platform/src/open.rs`, and in it only the documentation comment of `open_regular`, in the two places of section 5 of the specification. The first: the two lines that ended the second paragraph with “a file that is handed out is never affected” are the last four lines of the first new text. The second: line 165 says `Three limits:`, and the ten lines of the third point follow the second point. Both texts are those of section 5, character for character, and the diff of the file is 15 added and 3 removed lines. The comment nowhere says that a file that is handed out, or an `Ok`, is never affected or never touched; it says that such a file is always the file that the system opened. It says what was seen, a folder for a link at the last part that another replaced, and marks what is read from the sources of Linux and was not seen: a link that is removed, and a link above the last part. No line of code, no other comment and no test of the file differs | F1, F2; D10 | R |
| 47 | The same diff | Read what changed under `tests/acceptance/` | Only the three files of section 6. Every line that is changed or removed is one of the changes main-1 to main-5, swap-1 to swap-13 and swapped-1 to swapped-11, with the new text given there. What is added has the interface and the behaviour of section 6: the two constants of the rounds are 20 and 2; `rounds_of_a_case` maps `Platform::Linux` and `Platform::Macos` to them and has no other source; a round starts with `write_the_system(t.path())` and then `other.put(&name)`. The floors, the ends of the reader, the report of a failing round and the guard `Round` are unchanged. No added line sleeps, reads the time, asserts a duration, or holds `cfg(target_os` or `unsafe`. The cases 58 and 59 call neither `open_regular` nor a function of `std::fs`. If the author departed from `frozen-change.diff`, `notes.md` says where, and the departure changes none of this | S7, S9, S10, S14, W1 | R |
| 48 | The same diff | Read `tasks/135-config-secrets-open/spec.md` | The pointer paragraph stands under the line `Design iteration 2.`, and the fourteen places (a) to (n) of section 8.1 hold their new texts, character for character. No other line of the file differs. The pointer paragraph says that the new text holds from the merge of 026. K5, the note for 136, the note for 115 and the new point of section 12 each say what was seen and mark what is read from the sources. No line of the file says that an `Ok` is never touched or is not affected, that a caller never gets a grant, or that the next call is right: K5 and the point of section 12 on the kind in an error each say that an `Ok` is always the file that the system opened, and C1 calls the file “the one that the system opened for the path” and no longer “the one that the path named at the open”. A search of the file for `never touched` and for `is affected` finds nothing outside the marks “(Text of 026: …)”, which quote the old words | M1, M3; D10 | R |
| 49 | The same diff | Read the judges of the four cases and `folder_on_linux` | `folder_on_linux` answers `Some(index)` only when `Platform::current()` is `Platform::Linux` and the answer is `OpenError::NotRegular` with `EntryKind::Folder` and a path that is `t/p` by `same_path`; otherwise `None`. Only the judges of the cases 24 and 25 call it, each as their last branch. Two things are checked for each of the two, and reading is all that holds them, because a wrong index shows only when the rare answer comes: the call passes the index 2, and `FOLDER_ON_LINUX` is the third text of the `answers` of that plan, the one with the index 2. The judges of the cases 43 and 44 have no such branch. No judge allows any other new answer. Case 58 runs the function on the system of the run; this reading holds how the judges use it | S1, S2, S3, S4, S5 | R |
| 50 | The same diff | Read `tasks/135-config-secrets-open/test-cases.md` | The pointer paragraph stands under the paragraph that begins `Design iteration 2.`, and the places (b) to (m) of section 8.2 hold their new texts, character for character, with the new row 44 after the row 43. No other line of the file differs | M2, M3 | R |
| 51 | The same diff | Read `rounds` and its guard | A case runs `rounds_of_a_case()` rounds one after the other and stops at the first that fails. The guard builds the line of the case whole, with its line feed, and writes it once, with one `write_all` to `std::io::stderr()` and not with `eprintln!` or `writeln!`, when it is dropped: after the last round, and also while a round that fails unwinds, with the sums of the rounds that passed before it; it writes nothing when no round passed, and it cannot panic | S6, S8, S11 | R |
| 60 (new) | The same diff | Read `write_the_system`, its two constants, its flag and its one call | It returns at once where `Platform::current()` is not `Platform::Linux`, before anything is read, and where the flag of the process was already set; the flag is one `AtomicBool` that is set by the same step that asks it. Otherwise it gives `system_line` the results of `std::fs::read_to_string("/proc/sys/kernel/osrelease")`, of `std::thread::available_parallelism()`, of `canonicalize` on the folder it was given and of `std::fs::read_to_string("/proc/self/mountinfo")`, and writes the returned text with one `write_all` to `std::io::stderr()`, ignoring an error of the write. It has no `unwrap`, `expect` or `panic!`, starts no process, uses nothing but `std` and `Platform`, and no test reads what it wrote. Its only call is in `round`, with the path of the temporary folder of the round, before `other.put(&name)`. No other added line names a path outside a temporary folder | S12; D11 | R |

## Commands

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 52 | The task worktree, on the task branch, on macOS | `cargo test -p pero-acceptance --test platform_open`, 20 times in a row, each under a time limit, the output of each run in a file | Every run ends with `30 passed; 0 failed`. Every run holds four lines of the case, for the cases 24, 25, 43 and 44, each with `2 of 2 rounds passed`; those of the cases 24 and 25 end with `0 times (c) on Linux only: NotRegular(Folder) with the path t/p`, and that of case 44 names two answers. No run holds a line that begins with `platform_open: the system`. A failure of a swap case is reported with its message and its output and is not rerun to make it pass; specification, 9.3, says what it means | P1, S6, S8, S12; 135: case 39 | C |
| 53 | The same | `scripts/check.sh` | It exits with 0 | W2 | C |
| 54 | The same. The target of the other system is `x86_64-unknown-linux-gnu` on a Mac | `cargo clippy --workspace --all-targets --locked --target <the target of the other system> -- -D warnings`, with the one exception that case 83 of 014 names | It exits with 0. This is the only local look at how the changed target compiles for Linux | W2; 135: case 38 | C |
| 55 | The same | `git diff --stat main...HEAD`; then `git diff --exit-code main -- Cargo.toml Cargo.lock CLAUDE.md .github crates/pero-platform/Cargo.toml crates/pero-platform/src/lib.rs crates/pero-platform/src/sys tests/acceptance/Cargo.toml tests/acceptance/src`, and the same for every folder under `tests/acceptance/tests/` other than `platform_open` | The first lists only the files of W1. The second prints nothing | W1, F1 | C |

## Integration

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 56 | The pull request of the task | The check `check (ubuntu-latest)` | It passes. In its log the target `platform_open` ends with `30 passed; 0 failed`; four lines of the case say `20 of 20 rounds passed`; and exactly one line begins with `platform_open: the system: kernel` and names the processors, the folder of a round and its mount, or says for a part that it was not read, with the error. The developer session that publishes the task copies these five lines into its report and says how often (c) came in the cases 24 and 25; if that is more than once in a thousand calls of a case, the report says so as a finding. The main session records the lines on the board. No file is changed and nothing is committed after the push for this | P2, P4, S12 | I |
| 57 | The same check, when a test of the target fails in it | Read the message and the output of the failing test against the table of section 9.3 of the specification | The run is not started again to make it pass. The report names the row of the table: a third answer in case 44 or a fourth in case 43, another error or a wrong `Ok` in the cases 24 and 25, a call that was held, a round that failed in its own setup, a failing case 58 or 59. The report holds the line of the system as well. Only a round that the watchdog ended while all its numbers were still rising may be rerun once, and that is recorded | P3 | I |

## What only one system can check

- The answer (c) can come only on Linux. The branch of `folder_on_linux` that allows it runs there in every run, through case 58; on macOS that case holds the other branch, and the reading of case 49 holds how the judges use the function.
- The 20 rounds run only on Linux (case 56); macOS runs 2 (case 52).
- The line of the system is written only on Linux, and only there are the two texts of `/proc` read (case 56). Its text is held on both systems by case 59, and the function that writes it by the reading of case 60.
- That case 44 gets no third answer on Linux is shown only by the pull request check and by every check after it.
- What the sources of Linux say of a replaced link above the last part of a path (specification, 3.5) has no case on either system: nothing here stages it, and the texts mark it as not seen. (Text of 136: seen since, on ext4, in the probe of the design of 136; its section 2, M5 to M7. No case of this target stages it; the cases 31 and 36 of `tasks/136-config-open/test-cases.md` stage it against the two reads of `pero-config`, which follow no link through the system.)

## Coverage

| Statement | Cases |
| --- | --- |
| F1 | 46, 55 |
| F2 | 46 |
| F3 | 45 |
| S1 | 24, 49 |
| S2 | 25, 49 |
| S3 | 43, 49 |
| S4 | 44, 49 |
| S5 | 24, 25, 43 and 44 for every answer that comes; 58 for the shape of (c) and for where it is allowed, on the system of the run; 49 for how the judges use it |
| S6 | 24, 25, 43, 44; 51 by reading; 52 and 56 by the words `2 of 2` and `20 of 20` |
| S7 | 24, 25, 43, 44; 47 for what is unchanged |
| S8 | 52, 56 for a case that passes; 51 for a case whose later round fails |
| S9 | 24, 25, 43, 44; 47 |
| S10 | 47 |
| S11 | 51 |
| S12 | 60 by reading; 52 for macOS, where no line is written; 56 for Linux, where one is |
| S13 | 59 |
| S14 | 58, 59; 47 by reading |
| M1 | 48 |
| M2 | 50 |
| M3 | 48, 50 |
| P1 | 52 |
| P2 | 56 |
| P3 | 57 |
| P4 | 56 |
| W1 | 47, 55 |
| W2 | 53, 54 |

## Count

20 cases: 6 of kind A (24, 25 and 43 changed; 44, 58 and 59 new), 1 of kind U (45, a unit test that exists), 7 of kind R (46 to 51 and 60), 4 of kind C (52 to 55), 2 of kind I (56 and 57).
