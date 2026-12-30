Verdict: approved

# 135-config-secrets-open: code review 1

Reviewed at 22ccf3c, as the local diff `git diff main...HEAD` (main is 5fd30e1): `crates/pero-platform/src/open.rs` (new, 303 lines), `src/lib.rs` (+5 −2), `src/sys/mod.rs` (+31), against `spec.md` as approved in design review 2, `test-cases.md`, both design reviews, `notes.md`, `CLAUDE.md` and the concept sections “Platforms” and “Secrets”. `draft-136.md` was not reviewed.

Open: 0 P0, 0 P1, 0 P2, 3 P3.

**In short.** The code is the function that section 8 binds, statement for statement: one open with the flags of `sys::open_flags`, then one question to the handle, and after a failed open one question by path that only chooses the error. I found no departure from the specification, no broken rule of `CLAUDE.md`, and nothing outside the files of W1. `scripts/check.sh` is green on the clean tree, twice (2 633 tests). The unchanged code gave no answer that is not allowed in 82 rounds of each swap case, 60 of them under a heavy load (a load average of 38 to 156). Of 33 seeded faults, 28 are caught by a test; the look-then-open shapes whose look is used are caught in every round that I ran. The five that no test catches are each a statement that the specification gives to the reviewer, and the code is right in all five by reading. Three small things go to the backlog. Nothing ran on Linux.

## Findings

No P0, no P1 and no P2 finding. Nothing blocks, so no finding needs closing before integration.

### P3

1. **P3. The unit test of the flags does not hold “and no other”.** `crates/pero-platform/src/sys/mod.rs`, lines 375 to 388; specification O2 (“with these properties and no other”), R1; test case 29. The test checks that the two wanted bits are there, that `O_NOFOLLOW` comes only when asked, and that four bits are absent. An `open_flags` that asks for one more property passes it: with `| libc::O_SYNC` seeded (fault B26) the four unit tests and all 27 acceptance cases passed. The test is case 29 as it is written, so this is a hole of the case and not a fault of the developer, and the code is right (line 153 names the two constants and nothing else). Closed by two lines in that unit test: `assert_eq!(open_flags(false), libc::O_NONBLOCK | libc::O_NOCTTY)` and the same with `| libc::O_NOFOLLOW` for `true`. That is stronger than case 29 and contradicts nothing in it.

2. **P3. “The error of the open, not of the question” is held by reading alone.** `crates/pero-platform/src/open.rs`, lines 188 to 197; specification O7 (last sentence), E2. With the error of the question returned when the question fails (fault B8), every test passed: in every fixed case the open and the question fail with the same error, and case 43 meets only a question that succeeds. The code is right: line 195 passes on `source`, the error of the open. No fixed acceptance case can stage two different errors. If it is to be held by a test, the choice between `NotRegular` and `Io` can become a private function that takes the error of the open and the answer of the question, with a unit test that gives it two different errors; R4 and R5 still hold then. Otherwise it stays with case 30.

3. **P3. The specification says that the swap cases catch a look in front of the open; they catch it only when its answer is used.** `spec.md`, section 7, point 3 (“A function that asks the path and then opens it, or opens it and then asks the path, fails them by number”); `test-cases.md`, the coverage row of O3 (“24, 25 and 43 by number”). A question by path in front of the open that only refuses earlier, with the open and the question to the handle unchanged (fault S1), failed no case: 0 of 20 runs for each of the cases 24, 25 and 43, and the unit tests passed. That is as it must be, because such a look changes no answer, which section 10 of the specification says itself. So O3 is held for that form by case 30 alone, and the code has no such look (lines 173 to 180). Closed by a word in section 7 and in the coverage row at the next change of the specification: “a look whose answer is used”. It matters for 136, whose design leans to a look in front of the call in the callers: nobody should expect the swap cases to notice one that slips into the function.

## 1. The specification, statement by statement

“A n” is the acceptance case n, “U n” the unit test of case n, “R” is reading. The fault ids are those of point 5.

| Statement | The code | Held by |
| --- | --- | --- |
| Section 4: names, signatures, bounds, texts; not `Clone`; no `#[non_exhaustive]` | `open.rs` 21 to 145; re-exports in `lib.rs` 33 | A 1, A 2; R for the two “not” |
| O1 the path as it is | The path goes to `OpenOptions::open` and to the two questions untouched | A 9, 15, 16, 21 (B27 fails 15, 16 and 21; case 9 itself passed B27, because `Path::components` keeps `..`). A relative path: R |
| O2 once, for reading only | `OpenOptions::new().read(true)` and no other setting, 175 to 178 | R (case 31); B21 (write access) fails A 4 and A 6 |
| O2 (a) does not wait | `sys::open_flags`, `sys/mod.rs` 153 | U 29; A 10, 16, 25 (B1: all three by the watchdog) |
| O2 (b) no controlling terminal | The same line | U 29 only (B2 fails nothing else). No acceptance case can show it |
| O2 (c) not inherited | `std` | R. Measured here: the handle that is handed out has close-on-exec set |
| O2 (d) `Refuse` follows no link | `open_flags(true)`, 154 to 155; used with `refuse` at 177 | U 29 for the function (B3); A 15, 16, 43 for its use (B4, which U 29 passes) |
| O2 “and no other” | 153 | R only: finding 1 (B26) |
| O3 nothing asked before the open | 173 to 180 | R (case 30). A look that is used: A 24, 25 (S2, S8). A look that only refuses earlier: no test, finding 3 (S1) |
| O4 the handle is asked once | `look`, 215 | U 27, U 28; A 24, 25, 43 (S3, S4). That a failed question is `Io` with its own error: R only, it cannot be staged |
| O5 a regular file is `Ok` with this handle | 224 to 229 | A 3 to 9, 15, 19 |
| O6 anything else is `NotRegular` with the kind of the handle | 219 to 223 | U 28; A 10, 12, 13, 16, 25 (B25) |
| O6 closed before the call returns | `look` owns the file and drops it | R (case 32). B19 (the handle is never closed) passed all 27 cases at the descriptor limit of this machine, 1 048 576; with a limit of 256 case 25 failed in 3 of 3 runs. Measured here on the unchanged code: the lowest free descriptor is the same before and after 3 500 calls |
| O6, O9 no byte read | Nothing reads | U 27; A 3, 5, 7, 8, 15, 24, 25, 43 (B20) |
| O7 one question after a failed open, in the form of `last_link` | 183 to 187 | A 11, 12 (b), 14, 15 to 18, 43 (B5, B6, B7) |
| O7 “with the error of the open, not of the question” | 193 to 196 | R only: finding 2 (B8) |
| O8 no `OpenedFile` from that answer; at most one open and one question | `look` is the only place that builds one, 224 | R (case 30). A second open (S7) fails A 24 and A 25 |
| O9 writes, creates, removes, locks nothing | Nothing does | R (cases 31, 32) |
| K1 | — | A 3, 10 to 23. Rows without a frozen call: with `Refuse`, a file, a folder and a named pipe that may not be read, a folder that may not be entered, the empty path and `<file>/x`; with `Follow`, `<link>/` and `<link>/.` (design review 2, finding 3). Measured here on macOS with a probe: each answers as K1 says |
| K2 | `EntryKind::of`, 49 to 63 | A 10, 11 (B16), 12, 13 (B17), 14 (B15), 15 to 18 (B18), and the third unit test of `open.rs`. A block device (B14 fails nothing) and `Other`: R only, as section 12 says |
| K3 `Link` only with `Refuse` | With `Follow` the question is `std::fs::metadata`, which follows | A 15 to 18 (B6 fails 17 and 18) |
| K4 | Nothing is added to what the system allows | A 22, 23, for an ordinary user. The user 0: not run |
| K5 | 188 to 197 | A 43 |
| L1, L3 | The system follows | A 6, 15; A 19 |
| L2 | The flag at the open | A 15 to 18, and A 43 under a swap (S5, S6, B3, B4) |
| V1 | `metadata.mode() & 0o7777`, 225 | A 3, 4 (B10 fails 4 alone) |
| V2 | `metadata.uid()`, 226 | A 3, U 27; A 6 alone tells the owner from the user of the process (B12) |
| V3 | `metadata.len()`, 227 | A 3, 5, 6, 7 |
| V4 of the handle, never of the path | One `file.metadata()` gives the kind and the three values | U 27, U 28; A 7, 24, 25, 43 (S3, S4, S7) |
| V5 the methods ask nothing | 101 to 122 return stored fields | A 7, 8 (B24 fails 8 alone) |
| H1 | `into_file` returns the stored file, 120 to 122 | A 3, 5, 7 (B20) |
| H2 the handle keeps O2 (a) | Nothing clears it; no foreign call | R (case 34). Measured here: `O_NONBLOCK` is set on the handle that `into_file` gives, for `Follow` and for `Refuse` |
| H3 | Ownership; no `mem::forget`, no `ManuallyDrop`, no raw descriptor | R (case 32); see O6 |
| H4 | The size is a stored number | A 8 |
| H5 | The open, then at once the question: nothing stands between 180 and 215 | R (case 30); the documentation of `mode()` (case 36) |
| N1 | The flag | A 10, 16, 25; U 29 |
| N2 | No thread, no clock, no state | R |
| N3 | — | The documentation of `open_regular`, 167 to 168 |
| E1 | `path.to_path_buf()` in all four errors | A 9, 15, 16, 20, 21 (B22) |
| E2 | The source is passed on unchanged | A 18, 20, 43 by the number; A 17, 21, 22, 23 by the kind |
| E3 | The two `#[error]` texts, 129 and 138; `Display`, 68 to 79 | A 2 |
| E4 | No `unwrap`, `expect`, `panic` outside the tests | R; the lint of `scripts/check.sh` |
| W1 | `git diff main...HEAD --name-status`: the three source files, the ten files of the target, the task folder, `docs/open-questions.md` | Checked |
| W2, R2 | None of `unsafe`, `allow(unsafe_code)`, `cfg(target_os`, `fcntl` in the 339 added lines below `crates/pero-platform/src`; none of `unsafe`, `target_os`, `libc::` in `open.rs`; no `libc::` outside `src/sys/` | Searched; A 26 |
| W3 | — | `platform` 64 of 64 and `platform_group_members` 15 of 15, inside `scripts/check.sh` |
| W4 | — | Point 4, cases 37, 38, 41 |
| W5 | Every public item, variant and field has a comment; `open_regular` names N3 and the first limit of section 12; `mode()` names H5 | R (case 36). `cargo doc -p pero-platform --no-deps` with warnings as errors: exit 0 |
| R1 | `open_flags`, safe, no `cfg`, three constants by name, no number | R; U 29; A 26 |
| R3, R4, R5 | As bound. Two private helpers beyond the specification, `EntryKind::of` and `not_regular`, ask the system nothing | R |

The order of the system calls, which no answer shows: the open is the first thing that touches the file system (175 to 178). For a file, `look` asks `file.metadata()` once (215), and the kind, the mode, the owner and the size are all read from that one answer (219, 225 to 227). A handle that is not a regular file is dropped when `look` returns. The two calls that take a path, `std::fs::symlink_metadata` and `std::fs::metadata` (184, 186), stand only in the arm of a failed open, and their answer reaches nothing but the choice between two errors (188 to 197).

## 2. The platform rules

All hold.

- No `unsafe`, no `cfg(target_os)`, no number of a flag: the three constants are named once, in `sys::open_flags`, and `open.rs` is `std` alone.
- `OpenError` is a `thiserror` enum named `…Error`, not `#[non_exhaustive]`, with the path in both variants and the error of the system as `#[source]` of `Io`. Both messages start in lower case or with the path, have no full stop and name the path. No `anyhow`, no `String` as an error.
- No new dependency: the root `Cargo.toml`, `Cargo.lock`, the manifest of the crate and that of the acceptance crate are as on main (case 40).
- The frozen cases 76 and 77 of 014 and case 81 of 010 pass (inside `scripts/check.sh`).
- The unit tests work in `tempfile::tempdir()`, wait for nothing, use no network, make no pipe, no socket and no thread, and open no device.
- The developer changed nothing under `tests/acceptance/`: `git diff 6bd35df HEAD -- tests/acceptance/` is empty, and the branch changes no other file there.

The developer's report in `notes.md` is right in what I could check: 303, +5 −2 and +31 lines; 74 unit tests, 4 of them new; 2 633 tests; the Linux lint. One number differs and matters to nothing: the output of `scripts/check.sh` has 60 result lines, not 57.

## 3. Linux

**Nothing of this ran on Linux.** What I could do here: the lint for `x86_64-unknown-linux-gnu` (case 38, exit 0, run again after the sources were touched, so it was not an answer from the cache), and reading. `aarch64-unknown-linux-gnu` is not installed and was not linted.

What differs there, and how the code meets it:

| What | macOS, measured | Linux, by its documentation and by the source of `libc` | In the code |
| --- | --- | --- | --- |
| The flag numbers | `O_NONBLOCK` 0x4, `O_NOCTTY` 0x20000, `O_NOFOLLOW` 0x100 | 0x800, 0x100, and 0x20000 on x86-64 or 0x8000 on ARM (read in `libc` 0.2.192) | Only the names. U 29 holds on Linux by arithmetic: none of the three shares a bit with `O_ACCMODE` 3, `O_CREAT` 0x40, `O_TRUNC` 0x200, `O_APPEND` 0x400 |
| A link under `O_NOFOLLOW` | Error 62 | `ELOOP`, 40 | The number is not looked at; the question without following names the link |
| A socket | Error 102 | `ENXIO`, 6 | The number is not looked at; the question names the socket |
| A link in a circle | 62 for the open and for `std::fs::metadata` | 40 for both | Passed on unchanged; the cases 18 and 43 learn the number from the system |
| `O_NONBLOCK` on a named pipe without a writer | Returns at once | Returns at once, `fifo(7)` | — |
| `O_NONBLOCK` on a regular file | No effect; it stays on the handle | No effect, but an open of a file under a lease fails with `WouldBlock` (section 12; not tested) | — |
| The question to the handle | `fstat` | `std` asks `statx` on the descriptor and falls back to `fstat` | Still the handle |

**The frozen expectation most at risk at the first Linux run** is in case 15: `open(t/l/, R)` behind a link to a regular file must be `Io` with the kind `NotADirectory` (K1; section 14, the row on a path that ends in `/`). It rests on the system following a link in front of a `/` in spite of `O_NOFOLLOW`. `open(2)` says only that a link at the trailing component fails with `ELOOP`, and `path_resolution(7)` only that a `/` at the end forces a folder; that the second wins is how the kernel walks a path, as far as I know its source, and no sentence of the documentation says it. Only a run can tell. If it fails, the message reads `case 15: open(t/l/, R) behind a link to a regular file: the kind of the source Os { code: 40, kind: FilesystemLoop, … }`. That would be a wrong expectation of the frozen case for Linux, a change through specification review, and no fault of the function, which passes the error of the system on unchanged (E2). The three sister calls are safer: `t/l/.` has the link in the middle of the path, where every system follows it, and for `t/ld/` and `t/ld/.` of case 16 the answer is `Folder` whether the open or the question of O7 gives it.

After that, in the order in which I would look:

- Cases 24, 25, 43 ended by the watchdog. Three rounds run at once on a runner with few processors. Here the slowest of 60 runs under a load average of 38 to 156 took 15.4 s against the watchdog of 60. A failure by the watchdog whose numbers are all still rising may be rerun; a failure that names an answer is never flaky (point 6).
- What a case needs of the machine, each with a message of its own: `/bin/sh` a regular file of the user 0 (case 6), the set-user-id bit kept by the volume of the temporary folder (case 4), `mkfifo` (cases 10, 11, 16, 25), a temporary path short enough for a socket (case 14), a runner that is not the user 0 (cases 6, 11, 12 (b), 22, 23).
- Case 14: the open of a socket fails with `ENXIO` and the question names it, by `open(2)`. Case 12: a folder opens for reading with these flags. I expect both to hold.

I found no expectation that I believe to be wrong for Linux.

## 4. The cases of kind R and C

| Case | Result |
| --- | --- |
| 30 | Holds: the open, then `look`; `look` asks `file.metadata()` once and uses its path only in an error; the one question by path follows a failed open and reaches no `OpenedFile`; no thread, no clock, no state |
| 31 | Holds: `OpenOptions::new().read(true)` and nothing else; `custom_flags(sys::open_flags(refuse))`, where `refuse` is true exactly for `LastLink::Refuse` |
| 32 | Holds: no byte is read outside the tests; every error path drops the handle; no `mem::forget`, no `ManuallyDrop`, no raw descriptor; `into_file` returns the stored file, the three other methods stored numbers |
| 33 | Holds: K2 as written, both device types give `Device`, the rest is `Other`; with `Follow` the question follows links, so `Link` cannot be its answer |
| 34 | Holds: no foreign call and no `fcntl` in the added lines below `crates/pero-platform/src` |
| 35 | Holds: only the files of W1; none of `unsafe`, `allow(unsafe_code)`, `cfg(target_os` in those lines |
| 36 | Holds: point 1, the row of W5 |
| 37 | `scripts/check.sh`: exit 0, twice, before the seeded faults and after the last restore. 60 result lines, 2 633 passed, 0 failed, 0 ignored; `platform_open` 27 of 27; `pero-platform` unit tests 74 of 74 |
| 38 | `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0. Lint for x86_64-unknown-linux-gnu: passed |
| 39 | The binary that `cargo test -p pero-acceptance --test platform_open --no-run` built, started 20 times in a row, each under an alarm of 300 s: 27 of 27 every time, slowest 1.16 s |
| 40 | The diff prints nothing. The two targets passed inside `scripts/check.sh` (64 and 15 tests); I did not run them as a command of their own |
| 41 | `cargo build --workspace --locked`: exit 0, 0 lines with `unused` |

## 5. Seeded faults

33 faults, one at a time, each in `crates/pero-platform/src/open.rs` or in `open_flags`; none in the signal code. After each the file was restored with `git checkout --` and `git status --porcelain` was empty before the next. For each: the four unit tests of the task, the whole target `platform_open` once, and then the three swap cases alone, as many times as the table says. Every binary ran under an alarm of 300 s; none reached it.

The shapes that look at the path. “Call” is the number of the reader's call that gave the first answer that is not allowed.

| Id | Fault | Unit tests | Fixed cases | Case 24 | Case 25 | Case 43 |
| --- | --- | --- | --- | --- | --- | --- |
| S1 | A question by path in front of the open that only refuses earlier; the open and the handle unchanged | Pass | Pass | 0 of 20 | 0 of 20 | 0 of 20 |
| S2 | Look, then open: the kind, the mode, the owner and the size from the path, in front of an open that does not wait; the handle is not asked | Pass | Pass | 20 of 20, call 5 to 72 | 20 of 20, call 4 to 1 486 | 0 of 20 |
| S3 | Open, then look: after the open the path is asked, not the handle | 27 and 28 fail | Pass | 20 of 20, call 3 to 16 | 20 of 20, call 9 to 36 | 20 of 20, call 140 to 1 022 |
| S4 | Only the mode is taken from the path | 27 fails | Pass | 20 of 20, call 4 to 19 | 20 of 20, call 4 to 31 | 20 of 20, call 153 to 710 |
| S5 | `Refuse` as a look that follows no link and then an open that follows (the log read of 112 today) | Pass | Pass | 0 of 120 | 0 of 120 | 120 of 120: 20 of 20, call 412 to 18 381; then 100 of 100, call 255 to 26 461, half of them by call 2 769, 9 after call 10 000, 3 after call 20 000. Every one an `Ok` with the bytes of `x` |
| S6 | `Refuse` as an open that follows and then a look that follows no link | Pass | Pass | 0 of 20 | 0 of 20 | 20 of 20, call 18 to 84 |
| S7 | The handle that was asked is closed and the path is opened a second time for the file that is handed out | Pass | Pass | 20 of 20, call 2 to 23 | 20 of 20, call 3 to 71 | 0 of 20 |
| S8 | `Follow` as a look, then an open that waits, then the handle (the read of 134 today) | Pass | Pass | 0 of 10 | 10 of 10, by the watchdog: the reader was held in the open of the pipe after 0 to 3 641 calls | 0 of 10 |

The run of the whole target agreed with the swap runs for every one of these.

The three shapes that the main session named:

- **A question by path in front of the open.** When its answer is used, it is S2 (cases 24 and 25, each in 20 of 20) or S8 (case 25, 10 of 10). When it only refuses earlier, it is S1, and no case fails, 0 of 20 for each: it changes no answer, so no test of answers can see it. Finding 3.
- **The kind or the mode taken from the path.** S2, S3 and S4: case 24 in 20 of 20 for each of the three, case 25 in 20 of 20 for each, case 43 in 20 of 20 for S3 and S4.
- **`Refuse` as a look without following and then an open that follows.** S5: case 43 in 120 of 120. This is the thinnest margin of all. The first wrong answer came as late as call 26 461; a round of case 43 does not end at 20 000 calls, because its floor of 2 000 moves needs far more, and that is what caught the three latest runs. These cases catch by number: 120 of 120 is what was seen here, alone on this machine, and no promise.

The other faults. “Swap” names the swap cases that failed, in every one of their runs unless said.

| Id | Fault | Unit tests | Fixed cases that fail | Swap |
| --- | --- | --- | --- | --- |
| B1 | `open_flags` without `O_NONBLOCK` | 29 fails | 10, 16, by the watchdog | 25, 5 of 5, by the watchdog |
| B2 | `open_flags` without `O_NOCTTY` | 29 fails | None | None |
| B3 | `open_flags` never adds `O_NOFOLLOW` | 29 fails | 15, 16 | 43, 3 of 3 |
| B4 | `open_regular` always asks `open_flags(false)` | Pass | 15, 16 | 43, 3 of 3 |
| B21 | The open asks for write access as well | Pass | 4, 6 | None |
| B26 | `open_flags` adds `O_SYNC` | Pass | None | None |
| B5 | The question of O7 always follows links | Pass | 15, 16, 17, 18 | 43, 3 of 3, by the watchdog: the answer (b) never came |
| B6 | The question of O7 never follows a link | Pass | 17, 18 | None |
| B7 | No question after a failed open | Pass | 11, 12, 14, 15, 16, 17, 18 | 43, 3 of 3, by the watchdog |
| B8 | A failed question gives its own error, not that of the open | Pass | None | None |
| B10 | The mode is cut to nine bits | Pass | 4 | None |
| B11 | The mode is not cut | 27 fails | 3 to 9, 15, 19 | 24, 25, 43 |
| B12 | `owner()` is the user of the process | Pass | 6 | None |
| B13 | `owner()` is the group of the file | 27 fails | 3, 4, 5, 9, 15, 19 | 24, 25, 43 |
| B24 | `mode()` asks the handle again when it is asked | Pass | 8 | None |
| B14 | A block device is not `Device` | Pass | None | None |
| B15 | A socket is `Other` | Pass | 14 | None |
| B16 | A named pipe is `Other` | Pass | 10, 11, 16 | 25 |
| B17 | A device is `Other` | Pass | 13, 16 | None |
| B18 | A symbolic link is `Other` | The third unit test of `open.rs` fails | 15, 16, 17, 18 | 43 |
| B25 | `look` hands out what is not a regular file | 28 fails | 10, 12, 13, 16 | 25 |
| B19 | The handle of an entry that is not a regular file is never closed | Pass | None | None at the limit of 1 048 576 descriptors. With a limit of 256 for the swap runs: 25 in 3 of 3, and 24 and 43 with it, because the process had no descriptor left |
| B20 | One byte is read from the handle before it is handed out | 27 fails | 3, 5, 7, 8, 15 | 24, 25, 43 |
| B22 | The path in an error is made shorter by its text | Pass | 15, 16, 21 | None |
| B27 | The path is made shorter by its text before the open | Pass | 15, 16, 21 | None |

Not caught by any test: S1 (finding 3), B8 (finding 2), B26 (finding 1), B14 (a block device, which section 12 and case 33 give to the reviewer), and B19 on a machine whose descriptor limit is above the calls of a round (H3, which case 32 gives to the reviewer). In all five the code is right by reading. Two more are caught by one test only: B2 by unit test 29, and B4 by the acceptance cases and not by the unit test, which is the pair that section 7 describes.

## 6. The swap cases on the unchanged code

No failure of any kind. Each of the cases 24, 25 and 43 ran 82 rounds: 20 runs of the whole target (case 39), two runs inside `scripts/check.sh`, and 60 runs of the three cases alone, twelve processes at once in five batches, at a load average of 38 to 156. Every round passed; none named an answer and none met the watchdog. The slowest of the 60 runs under load took 15.4 s.

## 7. What closes what

Nothing blocks. The three P3 findings are for the backlog. Findings 1 and 2 are unit tests of the developer and can be taken in any later change of the crate; finding 3 is a sentence of the specification and of the test cases.

## What was run, and what was not

macOS 27.3.1 on arm64, 12 processors, the ordinary user 502, Rust 1.101.0.

- `scripts/check.sh` on the clean tree, twice: exit 0, 2 633 passed, 0 failed.
- The Linux lint (case 38), twice: exit 0.
- `platform_open`, 20 runs of the whole target and 60 runs of the swap cases under load: all passed.
- 33 seeded faults, with 489 output files; the results are in point 5.
- A scratch probe against the real crate, in a temporary folder that it made and removed: 46 calls for the rows of K1 without a frozen case, the flags of the handle (`O_NONBLOCK`, read-only, close-on-exec), and the lowest free descriptor before and after 3 500 calls. All as the specification says.
- `cargo doc -p pero-platform --no-deps` with warnings as errors: exit 0.

**Not run:** anything on Linux, so no test of the target and no unit test there; the lint for `aarch64-unknown-linux-gnu`, which is not installed; anything as the user id 0; a machine with one processor; a device other than `/dev/null`; a named pipe with a writer; the cases 24, 25 and 43 of the seeded faults under load; case 40 as a command of its own (its two targets ran inside `scripts/check.sh`).

## Left behind

- The tree was clean before this file, and `git diff 22ccf3c` was empty after the last seeded fault was restored. This file is the only change. I ran no `rm` and wrote no deletion. I sent no signal. `pgrep` found no process of mine after any run.
- **Six temporary folders are left in the system temp directory, by my fault B19.** With the descriptors of the test process used up, `tempfile` could not open its own folders to remove them. Each holds two or three files of 10 and 20 bytes, symbolic links, and in three of them a named pipe that nothing has open. They can only be removed with `rm`, so they stay for the person, all below `/var/folders/mz/nygtq4y91z9c06h2r53k5rkr0000gp/T/`: `.tmp7dqJ3B`, `.tmprvBqUS`, `.tmp1Edcgr`, `.tmpkjX0K0`, `.tmp3wGfMY`, `.tmprD7dD8`. The 51 other `.tmp` folders there are of 2026-12-29 and not of this session.
- Scratch, all below `target/cr1-135/` of the worktree, ignored by git, 3 MB: `faults.py`, `run-fault.sh` and `run-fault-parallel.sh` (they remove nothing and signal nothing); `faults/` with one folder for each fault; `load/`; `probe/` with `Cargo.toml`, `Cargo.lock` and `src/main.rs`; the outputs `check.txt`, `check-final.txt`, `clippy-linux.txt`, `clippy-linux-2.txt`, `build*.txt`, `clean-run-*.txt`, `probe-build.txt`, `probe-out.txt` and `doc.txt`. The build output of the probe and of the documentation was removed with `cargo clean`.
