# 014-platform: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 014-platform` of `docs/open-questions.md`, with the assumptions B1 to B10, one question for 120-wrapper-run and two notes for the person.

### What was checked, and where

Everything below ran on 2026-12-27 on macOS 27 on Apple silicon, with the pinned toolchain 1.101.0, in a throwaway workspace: a prototype of the interface of section 5, and the test cases of kinds A and U written out as tests.

- The prototype passes `cargo clippy --all-targets -- -D warnings` with the lint tables of the root `Cargo.toml`, with `#![deny(clippy::undocumented_unsafe_blocks)]`, and with `libc`, `pero-contracts`, `thiserror` and `tokio` (feature `time`) as its only dependencies.
- An `unsafe` block without its `// SAFETY:` comment fails with “unsafe block missing a safety comment”; one without `#[allow(unsafe_code)]` fails with “usage of an `unsafe` block”.
- Every expected value of the cases of kind A and U was produced by the prototype. The process and signal tests ran forty times in a row; every run finished in under 0.1 seconds and left no process behind.
- Measured: `write_atomic` of 1 KiB takes 4.8 ms with the flush to disk and 0.44 ms without; `process_start` 1.7 µs; `user_by_uid` 0.1 ms.

Three things the prototype taught, which are now in the specification:

- macOS answers “not permitted” to a signal for a group whose processes have all ended and are not collected yet, and to `proc_pidinfo` for a process of another user. Statements SG6, PS6 and PS9 follow from that.
- On macOS a signal for a group can miss a process that is being created at that moment: 1 time in 300 with the first test script, which made one test run take 30 seconds. The script of case 47 prints its line after its last `&`, and 600 rounds with it missed nothing. Statement SG4, the note for 120 and case 82 follow from that.
- A sleep written as an `async` block around `tokio::time::sleep` reads the time only after a timer has fired. Statements SC2 and FC5 ask for a read at every poll, as `ManualClock` does, so the sleep is a future written by hand; cases 13 and 23 tell the two apart.

### What was not checked

This paragraph describes iteration 1. Since iteration 2 the Linux branch is type-checked and linted on the Mac; see “Design, iteration 2” below.

No Linux machine was at hand: Docker was not running, and the toolchain has no Linux target installed. Nothing of the Linux branch was compiled or run. What the specification says about Linux comes from the documentation of the kernel and of glibc; `test-cases.md` lists, under “What only one system can check”, the cases whose Linux expectation GitHub Actions checks first.

### Scratch files

- `target/design-probe-014/` in the task worktree: the throwaway workspace, 180 KB of sources after `cargo clean` there. It is under `target/`, ignored by git, and goes with the next `cargo clean` in the worktree. It is not the implementation: the developer writes the crate from `spec.md`.

### Leftovers

Cannot be removed without `rm`:

- `/private/tmp/claude-502/s/192299795534/scratchpad/sys-mod-backup-014.rs`: 7 KB, a backup copy of one file of the prototype, in the system temp directory.

## Design, iteration 2

Changed after `design-review-1.md` (verdict: changes requested, two P2 and nine P3): `spec.md`, `test-cases.md`, the section `## 014-platform` of `docs/open-questions.md`, and this file.

### How each finding was resolved

| Finding | Level | Resolution |
| --- | --- | --- |
| 1. The Linux half has no local check that matches what the Linux runner runs | P2 | Resolved. New statement W5: `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` exits with 0, with `aarch64-apple-darwin` on a Linux machine. Section 8, “The other system, before the push”, makes it a required step of the developer (before every hand-over), the code reviewer (every iteration) and the integration tester, with the line each writes, and with “not checked” for a machine without the target. Test case 83 is that command in place of `cargo check`. Section 3.3 asks the acceptance test author to lint the tests for both systems against the stub. Section 2, the first paragraph of `test-cases.md`, this file and the note for the person now say that the Linux branch is type-checked and linted locally and that only its run waits for the runner |
| 2. The flush before the rename is not asked for by the rule, and its cost is not judged against the start budget | P2 | Resolved by dropping the flush. Decision D12 gives the reason and the arithmetic against the start budget. AW2 and AW8 no longer flush; new statement AW11 says what the death of the process leaves and that nothing is promised after a crash of the whole machine; new rule L6 and test case 77 keep `sync_all` and `sync_data` out of the crate; new test case 84 kills a writer in the middle and checks what it leaves; test case 73 is reversed. Section 11 tells 110, 111, 120, 212 and 221 that a file they cannot read is to be expected after such a crash, and the note for 020 lost its remark on the price. B8 and the note for the person in `docs/open-questions.md` say what is lost, what the flush would cost and how to overrule |
| 3. Case 52 may test nothing on Linux | P3 | Resolved. Test case 52 runs `ps` with one `-o` for each column: `-A -o pid= -o ruid= -o uid=`. On macOS both forms print the same three columns |
| 4. Case 2 as written fails the linter | P3 | Resolved. Test case 2 writes `<SystemClock as Default>::default()`. In the prototype that form passes the lint with warnings as errors for macOS and for Linux, and `SystemClock::default()` fails it with “use of `default` to create a unit struct” |
| 5. The soundness conditions are not in one place | P3 | Resolved, because the code rule asks for a written reason next to every `unsafe`: section 9 has the table “What makes each foreign call sound”, with one row for each of the seven calls and three conditions that hold for all. It holds the two conditions that were written nowhere (`pw_name` and `gr_name` are copied before their buffer is grown, dropped or reused; after `getgrouplist` returns -1 the count is not used) and the one that was only in case 60 (the host name may have no zero byte). L2 and test case 78 refer to it |
| 6. Case 41 contradicts PS6 where `/proc` hides other users’ processes | P3 | Resolved. The Linux branch of test case 41 expects `Ok(_)` or `Err(ProcessError::NotPermitted { .. })` from `process_start`, as PS6 allows. No statement of the specification changed |
| 7. A stale temporary file can break AW3 and AW5 | P3 | Not changed: backlog, as the main session said |
| 8. The text of a process start must not change for a live process between versions | P3 | Partly. The note for 012 in section 11 and B1 in `docs/open-questions.md` now say that the contract is settled, that it stores the text unchecked and that the pattern is a rule of this crate alone. The sentence for PS3 is left for the backlog |
| 9. A relative path in `PERO_TEST_CLOCK` | P3 | Not changed: backlog |
| 10. SC7 can have a test | P3 | Not changed: backlog |
| 11. PS5 on Linux and a first thread that has ended | P3 | Not changed: backlog |

Findings 3, 4 and 6 are in test cases of kind A, which step 2a turns into frozen tests as they are written. The first commit of this iteration left them for the backlog; the main session then asked for them before design review 2, and a second commit made the three changes in `test-cases.md`. `spec.md` did not change for them.

### The decision on the flush

The person had been told of the cost and had not decided. By the rule of `CLAUDE.md` the simplest decision that does not contradict the concept was taken: `write_atomic` flushes nothing. The concept and the design rule ask for a temporary file and a rename, so that a half-written file never exists when the daemon dies mid-write; the rename alone gives that, and test case 84 checks it. What is lost is protection against a crash of the whole machine, which the concept does not ask for. What the flush would cost is almost half of the start budget on a first start with 100 workflows. It is assumption B8, with a note for the person who can overrule it.

### What was checked in iteration 2

On the same machine as iteration 1, with the target `x86_64-unknown-linux-gnu` installed for the pinned toolchain. Nothing ran on Linux.

- The command of W5 passes on the task branch as it is before development.
- `cargo clippy -p pero-platform --all-targets --target x86_64-unknown-linux-gnu -- -D warnings` passes for the prototype without the flush, and so does the same lint for macOS. The whole prototype workspace, with the cases written out as tests, type-checks for Linux.
- For a target that is not installed Cargo stops with ``error[E0463]: can't find crate for `core` ``, the note “the `<target>` target may not be installed”, and exit code 101. Tried with `aarch64-unknown-linux-gnu`.
- Measured in a release build, three runs: 200 writes of 1 KiB to one name take 37 to 53 ms without the flush and 0.79 to 0.90 s with it; 100 new files of 2 KiB take 15 to 18 ms without and 0.44 to 0.47 s with. `process_start` takes 1.4 to 2.5 µs and `user_by_uid` about 0.1 ms.
- Test case 84 written out as a test: eight runs of 40 rounds passed, seven of them in under half a second and one in 1.1 seconds; the kill left the temporary file behind in 13 to 23 of 40 rounds. The same check caught a writer that writes in place, without the rename, in 15 to 23 of 40 rounds. A child that nobody kills ends after 19 seconds.
- All other tests of the prototype still pass without the flush.
- Read in the manual pages of macOS: `getgrouplist` returns -1 for a list that is too small, `gethostname` leaves the name without a zero byte when the space is too small, and `getpwuid_r` and `getgrgid_r` set the result to null when nothing is found or an error occurs.

Not checked: the command of W5 for a Linux machine, with `--target aarch64-apple-darwin`; what a crash of the whole machine leaves on any file system. The statement about ext4 in the note for the person comes from the kernel documentation.

### Scratch files of iteration 2

- `target/design-probe-014/`: the prototype now writes without the flush, and it has two more test files, `accept/tests/noflush.rs` (the measurement) and `accept/tests/killed.rs` (test case 84). As before, it is not the implementation.
- `target/aarch64-unknown-linux-gnu/`: build output of the try with a target that is not installed. It goes with the next `cargo clean` in the worktree.

No new leftover outside `target/`.

## Design review 2

The verdict and the findings are in `design-review-2.md`, which also lists the scratch files of the review under `target/`.

### Leftovers

Cannot be removed without `rm`, in the system temp directory:

- `/private/tmp/claude-502/s/192299795534/scratchpad/ps-multi.txt`: 13 KB, the output of `ps` in the form of test case 52.
- `/private/tmp/claude-502/s/192299795534/scratchpad/ps-comma.txt`: 13 KB, the output of `ps` in the form with commas.
- `/private/tmp/claude-502/s/192299795534/scratchpad/bins.txt`: 1 KB, a list of the test executables of the prototype.
