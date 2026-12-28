Verdict: approved

# 014-platform: code review 1

Reviewed at commit 53fd411, as the local diff between main and the task branch (`git diff main...HEAD`) in the task worktree. The branch is not pushed and has no pull request, as the rule “Push once per task” asks. Read against `spec.md`, `test-cases.md`, `design-review-2.md`, the concept (“State files”, “Reliability”, “Process tracking”, “Platforms”, “Access”) and `CLAUDE.md`.

The code does what the specification says, statement by statement. No P0, P1 or P2 finding is open. Four P3 findings are listed for the backlog.

| Level | Count |
| --- | --- |
| P0 | 0 |
| P1 | 0 |
| P2 | 0 |
| P3 | 4 |

Lint for `x86_64-unknown-linux-gnu`: `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` exited with 0 (W5, test case 83).

## What was run

On the machine of the loop: macOS on Apple silicon, toolchain 1.101.0, the Linux target installed. Nothing ran on Linux.

- **`scripts/check.sh`: exit 0.** Acceptance tests: `platform` 64 passed, `contracts_foundation` 92 passed. Unit tests: `pero-platform` 31 passed, `pero-contracts` 48 passed. The output holds the word “unused” 0 times (W4, test case 81).
- **The lint for Linux (W5), twice.** In the target folder of the worktree it exited with 0 from the cache of the developer’s run, in 0.17 s. So I ran it again from nothing, in a target folder of its own: every crate was checked again, the acceptance tests and the unit tests of `pero-platform` included, and it exited with 0.
- **The freeze.** `git diff --exit-code 22cb969 HEAD -- tests/acceptance/` shows nothing. Compared with main the branch changes 13 files under `tests/acceptance/`: `Cargo.toml` and the twelve files of `tests/platform/`. No other crate under `crates/` changed.
- **Test case 82.** Ten runs of `cargo test --locked -p pero-acceptance --test platform` in a row: 64 passed each time, in 0.35 to 0.39 s. No slow run, nothing repeated, and no `sleep 30` was left behind.
- **Deliberate defects**, in a scratch copy of the crate under `target/` (see “Scratch files”), one at a time, 24 in all. Each made at least one test fail.
  - Eight in the clocks. The time read only after the timer: unit case 13, acceptance cases 23 and 25. The timer always set for the longest wait: unit case 15, acceptance case 11. No longest wait: unit case 13, acceptance cases 9 and 10. A time before 1970 gives the latest timestamp, a time after the range gives the earliest, microseconds rounded up: unit case 16 each time, and no acceptance test, as expected. The test clock forgets the shared last time: a unit test and acceptance case 20. A pending timer that is not kept: acceptance case 10 alone.
  - Fourteen in the Linux reading: the field index 18 and 20, the first `)` in place of the last, the state `x` or `Z` taken as running, the boot id limit 39 and 41, the start time limit 19 and 21, capital letters in the boot id, a minus sign in the start time, “permission denied” as `Read`, any read error as `Ok(None)`, a missing boot id file as `Ok(None)`. Each fails unit case 42, 43 or 44, and no acceptance test on this machine. On a Mac the three kind U cases are the only tests that reach `procfs.rs`.
  - Two more: groups that are not sorted (a unit test, acceptance cases 55 and 56) and a temporary file that stays after a failed rename (a unit test, acceptance case 70).
- **The lint rules of L3 and L4**, in the same copy: a block without its `// SAFETY:` comment fails with “unsafe block missing a safety comment”, a block without `#[allow(unsafe_code)]` with “usage of an `unsafe` block”, and `SystemTime::now()` in `host.rs` with “use of a disallowed method”.
- **Probes of paths that no test reaches**, in the same copy, with the reviewed code unchanged unless said:
  - The group list starting at 1 entry in place of 32: acceptance cases 55 and 56 still pass for a user in 13 groups and for root, so the growth after -1 works on macOS.
  - The text buffer of the two lookups starting at 1 byte in place of 1024: the same cases still pass, so the growth after `ERANGE` works with the real lookups on macOS.
  - `user_by_uid(4294967294)`: the user `nobody` with the five groups that `id` prints. The group id 4294967294 goes through the signed group list of macOS and comes back unchanged. `user_by_uid` of 4294967295 and of 2147483648 is `Ok(None)`.
  - `write_atomic` with a path that is only a file name: the file is written in the current folder, a stale `.state.tmp` there is overwritten, and nothing is left (AW2).
  - `write_atomic` under a file size limit of 512 bytes, with the signal for it ignored: `Err(AtomicWriteError::Write { temp, .. })` with “File too large”, the old file unchanged, no temporary file left (AW8, AW9).
  - Both clocks once on a real runtime whose timer is not paused: a sleep of the system clock for 300 ms completed after 311 ms and one for a second after 1 008 ms; a sleep of the test clock completed 13 ms after the file was moved.
  - The documentation of the crate builds without a warning.

## The signal code

Judged by reading and by the unit tests that check the guards as pure functions, as the main session asked. No build in which `send_signal` or `sys::kill` could reach `kill` with 1, 0 or a negative number other than a group that a test started was built or run. The script that applied the deliberate defects refuses to go on unless `signal.rs` and the lines of `sys/mod.rs` from `KillAnswer` to the end of `kill` equal the reviewed ones byte for byte, and the acceptance tests of the scratch copy ran without the `signal` module.

- `send_signal` refuses first: `is_protected` is `target.pid().get() <= 1`, before any call (`signal.rs:70`). SG3 holds for both targets and both signals.
- `sys::kill_argument` gives no number for an id of 1 or less, the id itself for a process and its negation for a group, so the number is never 0, -1 or 1 (`sys/mod.rs:78`). `sys::kill` checks the number once more against -1 to 1 before the call (`sys/mod.rs:97`), and its answer `Refused` becomes `SignalError::Protected`.
- `ESRCH` is `NoSuchProcess`, `EPERM` is `NotPermitted`, anything else is `Os` (SG5, SG6, SG8). The exception of SG6 applies only for `Platform::Macos`, only for a group, and only when `process_start` of the id is `Ok(None)`; the system is taken from `Platform::current()`, so both branches compile everywhere (`signal.rs:92`).
- The three unit tests named in `notes.md` exist and reach nothing but `is_protected` and `kill_argument`. No unit test of the crate calls `send_signal` or `sys::kill`.

## `unsafe`, against the table of section 9

Twelve `unsafe` blocks, all in `src/sys/mod.rs` and `src/sys/macos.rs`. Each sits directly under `#[allow(unsafe_code)]`, has its `// SAFETY:` comment, and makes one foreign call or reads what one call has just filled in. The foreign functions are the seven of section 9 and no other. No function that the folder gives to the rest of the crate is `unsafe`. Outside `src/sys/` no file holds `unsafe_code` or `target_os`.

| Call | The comment names the row | The code keeps it |
| --- | --- | --- |
| `kill` | Yes | Two integers; only the return value is read; `errno` is taken directly after the call |
| `geteuid` | Yes | Only the return value is read |
| `gethostname` | Yes | A buffer of 256 zero bytes; the length passed is the length of the buffer; the name is cut at the first zero byte of the slice, or at its end, and never read through the pointer |
| `getpwuid_r` | Yes | A new zeroed buffer for every round; the `passwd` is `MaybeUninit::zeroed()`; the result pointer is null before the call; `pw_name` and `pw_gid` are read through the result pointer and only when it is not null; the name is copied into a `Vec` before the buffer of the round is dropped; no other pointer is followed |
| `getgrgid_r` | Yes | The same, with `gr_name`; `gr_mem` is not followed |
| `getgrouplist` | Yes | The name is a `CString` made from the bytes of the user name; the list is a zeroed `Vec` of the type of the system; the count passed in is its length; the return value is looked at first; after -1 the count is not used; else at most `list.len()` entries are read and a negative count is read as none |
| `proc_pidinfo` | Yes | Memory for one zeroed `proc_bsdinfo`; `assume_init` only when the return value equals the size |

The three conditions above the table hold: every pointer points into a local value that outlives the call and none is kept; every buffer is zeroed and read as a slice; the two lookups are the forms with `_r`. Pointers to character buffers are converted with `.cast()`. Finding 14 of design review 2 is followed as the developer says: zeroed structures, a null result pointer before the call, fields read through the result pointer.

## The Linux half: how far it could be checked

Nothing of it ran. This is what was done in place of a run, and what is left for GitHub Actions.

- **Type-checked and linted** for `x86_64-unknown-linux-gnu`, from nothing, with warnings as errors, the unit tests and the acceptance tests included.
- **`src/sys/linux.rs`** (28 lines) read line by line: the platform value, `gid_t` as the entry of the group list with two identity conversions, and `/proc` as the folder of the reading. The signatures of `libc` 0.2.192 for Linux were compared: `getgrouplist(*const c_char, gid_t, *mut gid_t, *mut c_int)`, `getpwuid_r`, `getgrgid_r`, `kill`, `geteuid`, `gethostname`. They match the calls.
- **`src/sys/procfs.rs`** read against `proc(5)`. Field 22 is `starttime`; counted from the state, which is the first field after the last `)`, it has index 19, and the code takes the state and then the 19th field after it. The states `Z`, `X` and `x` are the ones the kernel prints for a process that has ended. The boot id is a lower-case UUID of 36 characters and a line feed, inside the limit of 40. The stat line is read as bytes, so a command name that is not UTF-8 does not fail. “Not found” and `ESRCH`, which a read gives when the process ended after the file was opened, are `Ok(None)`; `EPERM` and `EACCES` are both “permission denied” for `std` and give `NotPermitted`. With `/proc` mounted so that other users’ processes are invisible the system answers “not found”, and the result is `Ok(None)`, which the Linux branch of acceptance case 41 accepts.
- **The unit tests of the Linux reading** run on the Mac against a folder, and the fourteen deliberate defects above show that they are tight. I read each step of cases 42 to 44 for an answer that Linux would give differently and found none: a stat path that is a folder opens and then fails to read with “is a directory” on both systems, which is `Read`, and a file with the permissions 0o000 gives “permission denied” on both.
- **The Linux expectation of each acceptance case**, read against the code: the form of case 37 is built by the same rule as the code; process 1 is readable in case 41, so `process_is_alive` is `false` by the comparison; an id above the largest of the kernel gives `ESRCH` for a process and for a group (case 49); a group of ended processes takes the signal or gives `ESRCH`, both `Ok` (case 51); process 2 of root gives `EPERM` (case 52); glibc returns the number of groups from `getgrouplist`, or -1 with the list too small, and both are handled.
- **Left for the runner:** the run itself. The real `/proc` behind cases 36 to 41, glibc behind cases 55 to 57, the Linux kernel behind cases 46 to 52, and the duration of case 84 on Linux, which design review 2 (finding 12) says was not measured. I found nothing in the code that I expect to fail there.

## The kind U cases

Each of the seven has its unit test, and each test is its case row by row.

| Case | Unit test | Checked |
| --- | --- | --- |
| 13 | `clock::tests::case_13_…` | Paused; the loop with a `ManualClock` at `T0`, the longest wait 30 s, the deadline `T0` + 100 s. (a) `Pending`, the time set to the deadline, `Ready` without an advance. (b) A new loop: woken 0 after 29 s, 1 after 31 s, then `Ready` |
| 14 | `clock::tests::case_14_…` | The deadline `T0` + 10 s; the time set back an hour; `Pending` after 11 s and after 31 s more; the time set to the deadline, 31 s, `Ready` |
| 15 | `clock::tests::case_15_…` | Woken 0 after 9 s, 1 after 11 s, then `Ready` |
| 16 | `clock::tests::case_16_…` | The five times of the case and their five results |
| 42 | `sys::procfs::tests::case_42_…` | The folder of the case; the text `linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345`, which parses as a `ProcessStart` |
| 43 | `sys::procfs::tests::case_43_…` | (a) the command `(a) R (b c)` and `:77`; (b) `Z`, `X`, `x`; (c) process 4243; (d) 40 and 20 characters, a text of 67 |
| 44 | `sys::procfs::tests::case_44_…` | (a) no boot id file, for 4242 and 4243, `Read` with the path of the boot id file; (b) the five boot ids, `Malformed` with that path; (c) no `)`, six fields, `-5`, `7x`, 21 digits, `Malformed` with the path of the stat file; (d) a folder, `Read`; (e) not root, 0o000, `NotPermitted` |

The tests of cases 13 to 15 run under the paused Tokio timer, never await the sleep and count wake-ups, as the conventions ask.

## The cases checked by reading

- **4, 6.** No public module. The 26 names re-exported are exactly those of section 5, and no type has a public item or a trait beyond it. The crate documentation says what the crate is for and that `unsafe` lives only in `src/sys/`. `sys/mod.rs` holds `compile_error!("Pero supports Linux and macOS only")` for any other system.
- **17.** Both clocks document the precondition of SC4. `WaitUntil::poll` reads the time first and returns `Ready` without touching a timer; a pending timer is polled, which hands it the waker of the latest poll, and is kept; a new timer is set only when none is pending. A sleep starts no task and no thread. The system time is read in `system_now` and the timer is made in `new_timer`, each under `#[allow(clippy::disallowed_methods, reason = "…")]` with a reason that says why this place may; `disallowed_methods` is in no other file. See finding 1 for the number of these functions.
- **31.** `clock_from_env` calls `std::env::var_os(TEST_CLOCK_ENV)` at every call; the crate has no static.
- **45.** macOS: the return value is compared with the size; `ESRCH` is `Ok(None)`, `EPERM` is `NotPermitted`, `SZOMB` is `Ok(None)`, anything else `Os`. Linux: as above. `process_is_alive` turns only `NotPermitted` into `Ok(false)` and passes every other error on.
- **53.** As in “The signal code”.
- **58.** A missing user is recognised in the three forms: a null result with 0, `ENOENT`, `ESRCH`. `ERANGE` doubles the buffer from 1 KiB to 1 MiB and then fails. The group list doubles from 32 to 65 536 entries and then fails with `UserError::Groups`. A group without a name, or with a name that is not UTF-8, is left out. Nothing is cached.
- **60.** A buffer of 256 bytes; the name ends at the first zero byte; a failed call is `Os`; a name that is not UTF-8 is `NotUtf8` with the lossy text.
- **73.** `File::create`, `write_all`, `rename`; nothing is flushed, no synchronous flag is used, no folder is created, no lock is taken. A failed write or rename removes the temporary file and returns the first error; after a failed create nothing is removed. The documentation says what holds when the writing process dies and that nothing is promised after a crash of the whole machine. No file under `src/` holds `sync_all` or `sync_data`.
- **78.** As in “`unsafe`, against the table of section 9”. The Linux reading is compiled under `cfg(any(target_os = "linux", test))` and takes the folder as an argument.
- **79.** The root `Cargo.toml` gained the two lines of section 3.1, each in its alphabetical place. `CLAUDE.md` gained the row of section 3.2, after the row of `pero-contracts`. `Cargo.lock` gained lines only: the packages `pero-platform`, `tokio`, `pin-project-lite`, `tokio-macros`, `tempfile` and what `tempfile` needs, and the three new dependencies of the acceptance crate; no line was removed or changed. The manifest of the crate is the one of section 4.

## The developer’s small decisions

All are listed under “For the reviewer” in `notes.md`. Each applies a statement that exists; none adds behaviour.

| Decision | Sound | Why |
| --- | --- | --- |
| SG3 is kept twice | Yes | The second guard is next to the call and cannot be bypassed from inside the crate; its answer maps to the error of SG3 |
| A user entry whose name pointer is null gives `UserError::Lookup` | Yes | US5: a failure of the lookup. `None` would say that the user does not exist |
| A group entry whose name pointer is null is left out | Yes | US3: a group id that has no name |
| The primary group id is added to the list before the names are looked up | Yes | US3 asks for the primary group in any case; the list is sorted and each id is kept once, so nothing is doubled |
| A timer that fires at its first poll wakes the sleep and is not kept | Yes | The next poll starts at SC2 again. A timer of at least a millisecond does not fire at its first poll, so this cannot spin |
| On macOS a `proc_pidinfo` that writes a part of the structure is `ProcessError::Os` | Yes | PS7: any other failure is an error and never `Ok(None)`; the structure is not read |
| `Pid::current()` trusts `std::process::id()` | Yes | The signature of section 5 has no error, and the system gives a process no id outside the range. An id that did not fit would get no number in `kill_argument` |
| `WaitUntil` holds a fourth small value, the rule for the length of the timer | Yes | L5 asks for one loop that both clocks share. The value is a `Copy` setting, not a resource, so SC7 holds |
| The entry type of the group list and its two conversions come from the system module | Yes | No `as` cast; on macOS the same 32 bits are read as signed and back, which the probe with the group id 4294967294 confirms |

## Findings

### P3, for the backlog

**1. Two functions carry the `allow`, and two places say three.**
`crates/pero-platform/src/clock.rs:4`; `tasks/014-platform/notes.md`, “For the reviewer”. Rule L4; test case 17.
The module documentation says that the system time and the Tokio timer are used “in the three functions that say so”, and the notes repeat it. There are two: `system_now` and `new_timer`. The code is right; the sentence is not.

**2. No test reaches the growth of the group list.**
`crates/pero-platform/src/sys/mod.rs:285` to 328, `group_ids`. Statement US3; section 9, “Notes for the developer” (double up to 65 536 groups, then `UserError::Groups`); test case 58; `CLAUDE.md`, “Tests”.
The text buffer of the lookups has a unit test for its growth and its limit, because `with_growing_buffer` takes the round as a closure. The loop of the group list is written around the foreign call, so the branch for -1, the doubling, the limit and the cut of the count to the length of the list run in no test: the users of the test runs have fewer than 32 groups. With the first size set to 1 the acceptance cases 55 and 56 pass on macOS, so the loop works there; on Linux it has never run. A user with more than 32 groups is usual where a directory service gives the groups. Shape the loop as `with_growing_buffer` is shaped, and give it a unit test.

**3. Two clones of a test clock on two threads can store their reads in the other order.**
`crates/pero-platform/src/clock.rs:112` to 120, `FileClock::now`. Statements FC3 and FC4.
The file is read before the lock is taken. A thread that read the older content can take the lock after a thread that read the newer one, and the shared last time is then the older read. It shows only when the file cannot be read right after that, and only in a process on the test clock, where the logger thread holds the clock too. Reading inside the lock closes it.

**4. A boot id file that is not UTF-8 gives `Read`, not `Malformed`.**
`crates/pero-platform/src/sys/procfs.rs:26` to 30. Statement PS8 (a): the file that cannot be read is `Read`, other content is `Malformed`.
`read_to_string` fails for bytes that are not UTF-8, so such content is reported as a file that cannot be read. The stat file is read as bytes and has no such gap. The real `/proc` never holds such a boot id, and both answers are errors and never `Ok(None)`.

The P3 findings of the two design reviews stay in the backlog. The code makes none of them worse: finding 7 of design review 1, a stale temporary file, is as the design has it, because `File::create` opens what is at the temporary name.

## Not findings

- The flush before the rename is absent on purpose (L6, assumption B8).
- `File` is dropped without a look at the result of closing it. `std` offers no other way without a flush, which L6 bans, and section 9 allows no eighth foreign call.
- `FileClock` holds a `std::sync::Mutex` around one timestamp. The design rule “No locks” is about state files.
- The small decisions above are not recorded in `docs/open-questions.md`. They apply existing statements of the specification and decide nothing that the concept leaves open.
- On macOS a sleep of 300 ms took 311 ms in the probe. That is the time the system took to wake the thread, not the clock.

## Scratch files

- `target/review-014-1/` in the task worktree, 876 KB after `cargo clean` of its two build folders: the logs of `scripts/check.sh` and of the two lint runs, the scratch copy `ws/` of `pero-contracts`, `pero-platform` and the acceptance crate with my probe tests in `ws/crates/pero-platform/tests/probe.rs`, the scripts `mutate.py` and `run-mutants.sh`, and the log of every deliberate defect. It is under `target/`, ignored by git, and goes with the next `cargo clean` in the worktree.
- The scratch copy was reset to the reviewed code after the last defect. The worktree itself was never changed: `git status` is clean apart from this file.
- Nothing was written outside `target/`, so there is no leftover for `notes.md`. Every process that a probe or a test started has ended; no `sleep 30` is left.
