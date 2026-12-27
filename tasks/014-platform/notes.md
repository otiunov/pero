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

No Linux machine was at hand: Docker was not running, and the toolchain has no Linux target installed. Nothing of the Linux branch was compiled or run. What the specification says about Linux comes from the documentation of the kernel and of glibc; `test-cases.md` lists, under “What only one system can check”, the cases whose Linux expectation GitHub Actions checks first.

### Scratch files

- `target/design-probe-014/` in the task worktree: the throwaway workspace, 180 KB of sources after `cargo clean` there. It is under `target/`, ignored by git, and goes with the next `cargo clean` in the worktree. It is not the implementation: the developer writes the crate from `spec.md`.

### Leftovers

Cannot be removed without `rm`:

- `/private/tmp/claude-502/s/192299795534/scratchpad/sys-mod-backup-014.rs`: 7 KB, a backup copy of one file of the prototype, in the system temp directory.
