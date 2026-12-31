Verdict: approved

# Code review 1 of 028-platform-link-walk

Reviewed: the branch `task/028-platform-link-walk` at `3b045ae`, as the local diff `main...HEAD`; the developer's part is `b57011f..HEAD` (`104ed89` code, `b8a908e` unit tests, `3b045ae` notes). Nothing was pushed.

No P0, P1 or P2 finding is open. Eight P3 findings go to the backlog. Five of them are seeded faults that no test of the branch notices; none of the five can give a third file inside the premise of section 5.

## Findings

### P3

1. **P3. `crates/pero-platform/src/sys/mod.rs:14`.** Specification, section 6 ("The three conditions at the top of `src/sys/mod.rs`"); reading 60. The commit `104ed89` lost a line break in the module comment: the third condition ("Every call may be made from any thread") is glued to the end of the second bullet as `…beyond the buffer.//! - Every call…`. The comment that states what makes every `unsafe` block of the crate sound now lists two conditions and a run-on line.

2. **P3. `crates/pero-platform/src/sys/mod.rs:264` (`hold_link`), with `crates/pero-platform/src/sys/linux.rs:232` (case 54b).** L2, H5, T7. The seeded fault `flags-not-asked` (the hold never asks the handle for the flags of its mount) passes every unit test on Linux, the premise cases included: case 45 gives the walk a built flag, case 54a calls the private question itself, case 54c reads built answers, and case 54b and acceptance case 14 need a real mount, which no run of the plan has (`.github/workflows/check.yml` has no mount step). So a walk that follows a link on a mount with `nosymfollow` would reach main unseen. The same lines hold two more things that only a reading holds: that an `InvalidInput` of a question to the handle is `Hold::Nothing` with its call, and that another error is the `Err`. A seam of the kind `grown_text` already has (the hold taking the question for the flags as a call) would let a unit test hold all three without a mount.

3. **P3. `crates/pero-platform/src/sys/mod.rs:259` (`hold_link`).** D4, H4, W5; reading 61. The seeded fault `text-by-path` (the text asked with `std::fs::read_link` of the name, the number and the owner still of the handle) passes every unit test on macOS and on Linux, premise 2 included: case 86 checks that the text is one of the two and that the handle keeps its number, not that the text is of the handle. Only reading 61 holds that the text comes from the handle; I made that reading and it holds. Inside the premise the fault gives no third file (the text is that of a link that the name held, and a record keeps one text), but it breaks H4 and brings back the call that answered `InvalidInput` on macOS 26.

4. **P3. `crates/pero-platform/src/sys/macos.rs:189` (`link_open_flags`).** L1 ("without waiting"), H7 (last sentence), section 6. The seeded fault `o-nonblock-dropped` passes every unit test on macOS. No test holds a named pipe: case 53 holds a link, a file, a folder and a missing name. A scratch test of mine that holds a named pipe made with `mkfifo` gets "no link" at once from the branch as it is, on macOS 27 and on Linux, and gets no answer in 20 seconds with the flag dropped on macOS: the hold waits for a writer. Such a call would hang the thread of the daemon for good when a named pipe takes the name of a link between the question of W3 and the hold.

5. **P3. `crates/pero-platform/src/walk.rs:703`.** L6 ("whether its record is new or was kept"). The seeded fault `sticky-new-record-only` (the rule of the sticky folder only for a link whose record was just made) passes every unit test on both systems. Case 46 walks to the link once; no case comes to a foreign link first above the last part and then, through its kept record, at the last part, as `<sticky>/l/../l` does.

6. **P3. `crates/pero-platform/src/sys/mod.rs:256`.** L1, end 3 ("The handle is closed"); N1. The seeded fault `sys-notalink-leak` (the handle of a hold that says "no link" is never closed) passes every unit test on both systems: no test of `src/sys/` counts descriptors, and case 52 counts the tokens of a double, not handles of the system. The code as it is closes the handle by scope. My scratch count of the descriptors of the process around 44 000 calls of the two public functions (before 4, after 4, on APFS, ext4 and tmpfs) does not reach that line either, because only a race does.

7. **P3. `crates/pero-platform/src/walk.rs:52`.** Specification, section 5, the premise; reading 66. The comment of `open_walked` says "a link that is moved has no second hard link", where the premise says that a link has no second hard link at all. The rest of reading 66 holds.

8. **P3, cosmetic.** `crates/pero-platform/src/sys/mod.rs:933` to `951`: the `match` in the closure of case 85 is left unformatted, because the formatter gives up on its long string (`cargo fmt --check` is green all the same). `docs/open-questions.md`: the section of this task ends without an empty line in front of the heading `## 034-platform-open-macos-26`.

## Rulings on the eight points

### 1. The walk against the specification

I walked every path through `call`, `walk`, `step`, `hold`, `record`, `same_entry`, `look` and `open` (`crates/pero-platform/src/walk.rs:482` to `911`) against W1 to W6, L1 to L9, A1 to A6, P1 to P3 and N1 to N3, statement by statement. It conforms.

- *A third file inside the premise.* I found no path to one. A record answers before the system is asked (W3), a link is known by device and file number while its handle is held (L3), the folder rule decides the rest (L4, with both link counts), and every refusal of the rule is "out of date". The swap cases agree: on APFS, ext4 and tmpfs every case passed all its rounds and named no answer outside its list.
- *A loop without a bound.* None. A walk consumes one part for each turn; parts are added only when a link is followed, and the count rises for a new record and for a kept one alike, to 40 at most. `question`, `hold` and `open` each make 16 turns at most, `call` makes two attempts at most, and the loop of the folder rule runs over at most 41 records. The seeded faults `count-once` and `retry-unbounded` each fail a unit test and hang others, on both systems.
- *What a refusal carries.* `ForeignLink`, `UnreadableLink` and `NoFollowMount` carry the walked path of the entry, `ForeignLink` the owner of the record, every error the path as given; `NotRegular` never has `EntryKind::Link`; the eight messages are those of section 4 word for word (case 56).
- *Handles.* The records live in a value of `walk` and are dropped when it returns, by its last part or by an error, so before the look, the open and a second attempt (A6). A new handle that L3 or L4 does not keep is dropped in `record`. At most 40 records exist when a link is opened, so 41 descriptors (N1). Nothing is kept between calls.
- *A descriptor for each attempt.* None leaks: see finding 6 for the count.

### 2. The `unsafe` blocks

Four blocks, all in `src/sys/`, each under `#[allow(unsafe_code)]` with a `// SAFETY:` comment: `readlinkat`, `fstatvfs` and the read of what it filled in `linux.rs`, `freadlink` in `macos.rs`. Each comment is true and says what section 6 asks of it.

- *Buffer and truncation.* The pointer and the length are those of one buffer filled with zeros; a negative result is the error, taken from `errno` at once; a result above the length is refused as `InvalidData`; `grown_text` reads no more than the buffer has and doubles from 1 024 bytes to 1 MiB while an answer fills its buffer. On Linux real links with texts of 1 023, 1 024, 1 025, 2 047, 2 048, 2 049, 3 000 and 4 095 bytes were held whole on ext4 and on tmpfs (a scratch test). macOS made no link with a text above 1 023 bytes, so there the growth runs only against the built calls of case 57.
- *A text with a NUL or without UTF-8.* The text is bytes and is never turned into a C string or a `str`; a system gives no NUL in it.
- *`EINTR`.* Not asked again by any of the three foreign calls nor by `File::metadata`; `std` asks its open again. An interrupted question to the handle would end the walk as an `Io`, which is L1, end 4. A remark, not a finding.
- *The empty path.* It needs a handle opened with `O_PATH | O_NOFOLLOW`, which `link_open_flags` gives; a handle opened otherwise gets an error from the kernel, so this is a condition of the answer and not of soundness, and it is rightly not in the `SAFETY` comment. The seeded fault that drops `O_NOFOLLOW` fails 13 unit tests on Linux.
- *`fstatvfs` and `assume_init`.* The structure is zeroed, holds only integers, and is read only after the call returned 0. A kernel before 5.10 never sets the bit; "bad file descriptor" is read as "no such option" and every other error stays an error (case 54c).
- *`freadlink` as a `c_int`.* The comment gives the reason of section 6.
- *Choice by system.* `cfg(target_os)` and `unsafe` stand only in `crates/pero-platform/src/sys/`. `src/walk.rs` has one path and is compiled and tested whole on both systems; `linux.rs` is compiled on the Mac by the lint for the other system, which is clean.
- *The floor of macOS.* `freadlink` is the one call that macOS 13 has and an older one has not; `O_SYMLINK`, `O_NONBLOCK` and `O_NOCTTY` are older. The comment of `open_walked` names the floor. Appendix A is not built: nothing asks for a text by a path. That the binary still announces macOS 11.0 is A4 of the specification and a task of the whole workspace, not of this branch.

### 3. The four departures

All four are within the specification; none changes the design.

1. *A record made after the folder rule keeps the folder identity just asked.* L4 asks the folder of a record "once for each record in an attempt"; this asks it once or not again, never more, and inside the premise (no folder of a walked path is replaced during the call) the answer is the same.
2. *The walk does not keep which call of a hold gave no answer.* Section 4 lets the developer shape the private part; `sys::Hold::Nothing` names the call and case 86 counts it.
3. *The error for a NUL byte is built in the crate.* A5 fixes the kind and that nothing is asked, not the object. Its text differs from that of `std`; no frozen test compares that text. A note for 138.
4. *An attempt counted by the questions about the first part.* See point 4.

### 4. The unit tests, and the seeded faults

The cases 40 to 57 and 85 to 89 test what their rows say, with the expected values of the specification. F19 is closed: `premise::rounds` fails a case at once when the second thread ended before its flag was set.

*Attempts counted by the first part of the canonical temporary path.* Sound for the trees that use it. Every attempt starts at the root and asks about that part by a question, never by a record; the folder of the tree has two parts at least (asserted), so no question of the folder rule, of L6 or of the look names it; and the links of those trees have relative texts. A link with an absolute text would raise the count and fail the test, not pass it. The seeded fault of a third attempt fails seven tests.

*Seeded faults.* In a scratch copy only, switched by a variable of the environment, against `cargo test -p pero-platform --lib`. The seeding ends at the code that the diff adds in `src/walk.rs` and `src/sys/`, outside its tests. `src/open.rs`, `src/lib.rs` and the tests themselves were not changed, and the faults were not run against the frozen target `platform_walk`.

The twelve faults that survived the acceptance tests, each caught on macOS and on Linux by the same tests:

| Fault | Fails |
| --- | --- |
| The flag of the mount ignored by the walk | case 45 |
| `InvalidInput` of a question taken as an `Io` | case 89 |
| No link count in the folder rule | case 44 |
| The owner of the folder not accepted in the sticky rule | case 46 |
| Two entries of different folders taken for one | case 44 |
| A link known by its walked path only | cases 43, 44, the folder of a record asked once |
| A link known by its number only, without the folder rule | case 44, the folder of a record asked once |
| An empty text read as `.` | case 51 |
| A link that may not be read as an `Io` | case 47 |
| A text read as lossy UTF-8 | the link text that is not UTF-8 |
| No sticky rule | case 46 |
| The sticky rule at every part | cases 43 to 46, 51, the folder of a record asked once |

My own faults. "Both" is macOS and Linux.

| Fault | System | Result |
| --- | --- | --- |
| The record keeps no handle (the hold dropped before the walk ends) | both | fails cases 43, 44, 52 |
| The bound of "no answer" 15, and 17 | both | each fails cases 47, 89 |
| A third attempt | both | fails cases 41, 44, 47, 49, 50, 51, 89 |
| `Changed` swallowed into a retry without a bound | both | fails case 41; eight tests never return, ended by the time limit |
| A link counted once | both | fails cases 42, 43, 55; case 51 never returns |
| The second handle of L3 not closed | both | fails case 43 |
| The records of an attempt never dropped | both | fails cases 43, 52 |
| A hold that gave nothing ends out of date; ends as an `Io` | both | each fails cases 47, 89 |
| `InvalidInput` of the open as an `Io` | both | fails case 89 |
| A second attempt after any `NotFound` | both | fails cases 41, 50 |
| The mount judged after the record is looked up | both | fails case 45 |
| Step 1 of the folder rule skipped | both | fails case 44 |
| The folders not compared | both | fails cases 42, 44 |
| A record not kept under the second walked path | both | fails case 43 |
| A path with a NUL byte walked | both | fails case 89 |
| The user of the process asked for every link | both | fails cases 42, 46 |
| The link count of the name only; of the handle only | both | each fails case 44 |
| The folder of a record asked every time; its identity not kept | both | each fails the folder of a record asked once |
| The device, the number and the owner asked of the name | both | fails case 86, which names the answer |
| The handle not asked whether it is a link | both | fails cases 48, 53 |
| The open follows the link (`O_NOFOLLOW`, on macOS `O_SYMLINK`, dropped) | both | fails 12 tests on macOS, 13 on Linux |
| The buffer of the text not grown | both | fails case 57 |
| The bit `0x2000` ignored; "bad file descriptor" as an error | Linux | each fails case 54c |
| **The text asked of the name (`readlinkat` by path, `read_link`)** | both | **survives** (finding 3) |
| **The flags of the mount never asked** | Linux | **survives** (finding 2) |
| **`O_NONBLOCK` dropped** | macOS | **survives** (finding 4) |
| **The sticky rule only for a new record** | both | **survives** (finding 5) |
| **The handle of a hold that says "no link" not closed** | both | **survives** (finding 6) |

None of the five survivors can let a third file through inside the premise: three are about rules beside it (the mount, the sticky folder, a call that waits), one is a leak, and the text by the name still gives one text of a link that the name held for one record.

### 5. The interface

The public items are those of section 4 and no other: `open_walked`, `walk_path`, `WalkedPath` with its eight methods, `WalkError` with its eight variants. `WalkError` is a `thiserror` enum, not `#[non_exhaustive]`, with the path in every variant and the cause as `#[source]` in `Io`; the messages start in lower case, have no full stop and name the path. No `String` as an error, no printing macro, no reading of a clock, no new dependency: no manifest and no lock file changed (K2). `src/lib.rs` has what K3 asks; `src/open.rs` changed in exactly the three lines of section 8 (K4, F18). K5 holds: the branch changes `crates/pero-platform/`, `tests/acceptance/tests/platform_walk/`, the task folder and the section of the task in `docs/open-questions.md`, and nothing else. No `unwrap`, `expect`, `panic!`, `unreachable!` or `todo!` outside tests.

For 138 every row of the table in section 13 can be built from a variant. For 125 and 225 `walk_path` gives `is_folder()`, `is_file()`, `kind()`, `mode()`, `path()` and `links()`. For 033 the private trait, the hold that is made again and a set of records that `step` takes by reference are there; the set is created inside `walk`, so 033 moves that one line.

### 6. The commands

All green; the counts are below.

### 7. Cost

Counted with a counting double and real trees. A path without a link costs one question for each part and one for the look: 13 for a file twelve parts deep, then the open. One link above the file: 15 questions and one hold. The same link crossed twice and a second link: 24 questions and two holds. Two links of one folder: 19 questions and two holds. A hold is four calls on macOS (open, the handle about itself, the text, close) and five on Linux (the flags more). Descriptors: one for each link that the walk holds, two at most in these paths and 41 by the bound, none when the walk has ended, and then the one of the file.

A scan of 100 workflow files behind one link each is then about 2 000 to 2 500 calls to the system; by the times that the specification gives for one path (N4, M14) about 1 millisecond on ext4 and tmpfs and 5 to 9 on APFS. I measured no time myself. Every call walks from the root again, so the link above a source is held 100 times; the attempt of 033 is what shares it. Nothing is cached, nothing runs when the daemon is idle, and nothing calls the two functions yet. The lightness budget is not touched.

### 8. What must still run

*Before the push.* The integration tester runs the cases 72 to 74 (a condition of publishing, section 12, point 3); my container run already shows them green on ext4 mounted at two places, with case 24 and case 13 run. `scripts/check.sh` has `--no-fail-fast` (V1). The main session keeps the row "`nosymfollow` was never met on a real mount (028 T7)" open: the check workflow has no mount step, so acceptance case 14 and unit case 54b run nowhere, and finding 2 says which fault that leaves unseen.

*On the runner, Linux.* The cases 13, 14, 23 and 24 do not run there; L3 and L4 rest on the unit cases 43 and 44 and on the container.

*On the runner, the one run of `check-macos`.* What can go wrong there that this Mac cannot show, and whether V1 to V5 cover it without a second run:

- *The answers of macOS 26* (S1 to S6, counts of "no answer", sixteen in a row, a named answer of a swap case). Covered: V5 has a row for each.
- *Another macOS than 26 under the label.* Covered by its row; nothing is then known of macOS 26.
- *Other targets red in that run* (`config_links` and `config_open` until 139 is merged). Covered: V4 leaves them out, and with `--no-fail-fast` they hide nothing.
- *The time limit of the job, 30 minutes.* The last five runs of the workflow took 1 to 16 minutes. This branch adds the premise cases (22 seconds here) and `platform_walk` (79 seconds here), measured on 12 processors; a runner has fewer. A run that the limit cuts did not end by itself, so by V2 it "did not run" and is started again, three starts at most. Covered, unless the limit is met every time; then no run ran and the task waits (the last row of V5).
- *A failure that names no answer*: the watchdog of a swap case on a slow runner, or a second thread that cannot make its file. **Not covered.** V5 has no row for it; V4 forbids a second start "to make it pass", and `CLAUDE.md`, "Tests", has a failed test rerun once and calls it flaky when it then passes. The publish session should be told beforehand which of the two holds. T4 forbids the rerun only for a failure that names an answer.

## What I ran

On the Mac (macOS 27.3.1, 12 processors, APFS), in the worktree:

- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed.
- `scripts/check.sh`, once, whole: "all checks passed", no failed target. `platform_walk` 24 passed (cases 13 and 14 did not run; case 10 did not check a walked path that is not UTF-8); every swap case 5 of 5 rounds with 100 000 calls, and 0 `Changed` in the cases 23 and 24. `platform_open` 31 passed. The unit tests of `pero-platform` 113 passed.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean. `cargo doc -p pero-platform --no-deps` with warnings as errors: clean.
- `git diff --exit-code eaad36b HEAD -- tests/acceptance/tests/platform_walk/`: exit 0; the branch changes no other file under `tests/acceptance/`.
- In the scratch copy: 109 unit tests without the premise cases passed with no fault; 42 seeded faults (the twelve and 30 of mine); four scratch tests (descriptors, the questions of one call, real link texts, a named pipe and a socket).

On Linux (two runs of `docker run --rm` of `ubuntu:26.04`, kernel 7.0.12-linuxkit, 12 processors, Rust 1.101.0, the tests as the user `pero`):

| | ext4 | tmpfs |
| --- | --- | --- |
| Unit tests of `pero-platform` | 110 passed | 110 passed |
| `platform_walk` | 24 passed; did not run: 9, 11, 13, 14, 23 | 24 passed; did not run: 9, 11, 13, 14, 23, 24 |
| `platform_open` | 31 passed | 31 passed |

Case 13 alone with `PERO_TEST_FOREIGN_LINKS`: 1 passed, and it ran. Every swap case 20 of 20 rounds with 400 000 calls; case 24 on ext4 with 0 `Changed`. In the scratch copy on Linux: 106 unit tests without the premise cases passed with no fault; 44 seeded faults (the twelve and 32 of mine); the four scratch tests on ext4, two of them (the descriptors and the real link texts) on tmpfs as well.

The premise cases gave "no answer" 0 times, at most 0 in a row, on all three file systems:

| Premise | APFS | ext4 | tmpfs |
| --- | --- | --- | --- |
| 1: 1 000 000 questions | 11 127 moves; all a symbolic link | 43 027 moves; all | 144 519 moves; all |
| 2: 400 000 holds | 49 757 moves; 200 138 `a`, 199 862 `b` | 212 867 moves; 202 405, 197 595 | 387 202 moves; 190 904, 209 096 |
| 3: 20 000 replacements | 0 new links with the held number, 0 changes | the same | the same |
| 4: 400 000 calls | 48 310 moves; all a regular file; 200 020 `x`, 199 980 `yy` | 44 823 moves; all; 193 189, 206 811 | 276 034 moves; all; 201 436, 198 564 |

## What I did not run

- macOS 26 and every macOS before 27.
- A mount with `nosymfollow`: acceptance case 14 and unit case 54b.
- Acceptance case 13 on the Mac. The cases 9 and 11 on Linux and case 23 on Linux are not for that system; case 24 did not run on tmpfs.
- My own faults against the frozen target; the premise cases under the faults of the walk on the Mac.
- A kernel before 3.12, a link text above 1 MiB, overlayfs, a network or FUSE mount.
- The check on GitHub: nothing was pushed, and no workflow was started. I read the list of the runs of `check-macos` for their durations.

## Said plainly

- Against "one simple command per call": three early calls joined commands with `;` or `&&` (the Linux lint with its exit code, the first scratch run with a search, and the unpacking of the scratch copy).
- Against "one test run per message": several messages carried four seeded unit-test runs each, never more than four at once; one seeded run was made twice by mistake. Each container run is one call that makes many test runs, written out line by line without a loop, after the model of the developer's scripts.
- Two seeded runs on the Mac hung as expected, were moved to the background by the time limit of the tool and stopped with the task tool; no test program was left running.
- `df -h /System/Volumes/Data` before the whole check and before each container run: 76, 57 and 54 GiB free.
- `ls -d ~/.pero` at the start and at the end: it does not exist.

## Leftovers

Nothing in the source tree. None of this is tracked by git, and only `rm` or a command of the container tool can remove it.

- In the worktree, `target/cr1-028/`: `head.tar`, `copy/` (the export with the seeded faults, the scratch tests and the two scripts of the seeded container run in `copy/cr1-linux/`; its build output is cleared with `cargo clean`), `linux/` (the two scripts of the other container run), `out/` (every output).
- On the volume `pero-linux-ext4`: the empty folder `cr1-028`.
- On the volume `pero-linux-target-137`: the build folder `u028/t`, with the build of this head as it is. `pero-platform` and `pero-acceptance` were cleared there before the seeded build and after it, and the run of the branch cleared them again and built them from the worktree, so no seeded build stays.
- No container, no new volume, no new image.
