Verdict: changes requested

# Code review 1 of 018-platform-mode-nofollow

Reviewed: the local diff `origin/main...HEAD` at the head `70d77a8` (main is `b72afad`), which is the developer’s one commit on top of the frozen acceptance tests of `ce6e17d`. Against: `spec.md` (design 3), `test-cases.md`, `design-review-3.md`, `notes.md` (“Development 1”, “Acceptance tests”), `CLAUDE.md` and `docs/concept.md` (“Platforms”). Nothing was fixed and no tracked file but this one was written.

## Summary

The function is what the specification asks, on both systems. I found no difference between the code and the statements M, K, L, P, B, E, S, W, C and R, no broken rule of `CLAUDE.md`, and nothing weaker than the specification promises in the window between the look and the change: on Linux one handle is judged and changed, on macOS the path is used once and the change goes to the two numbers of that one look, with `AT_SYMLINK_NOFOLLOW`. `scripts/check.sh` is green on the Mac, the Linux lint is clean, and in a Linux container the unit tests and the target `platform_mode` pass on ext4 and on tmpfs with all 18 swap lines at `20 of 20 rounds passed` and `0 times not found`.

One finding blocks, and it is in a test, not in the function: a unit test of the developer passes only under the process mode mask 022 (F1). It is one line. The other five findings are P3.

| # | Level | Where | What |
| --- | --- | --- | --- |
| F1 | P2 | `crates/pero-platform/src/sys/proc_fd.rs:86` | The unit test of case 27 compares the mode of a file it never set with `0o644`: it fails under every mode mask but 022, on both systems |
| F2 | P3 | `crates/pero-platform/src/mode.rs:64` | The comment of `SocketModeError::Io` names two causes of `NotFound` on macOS as if they were all; E6 has a third, on HFS+ |
| F3 | P3 | `crates/pero-platform/src/sys/macos.rs:246` | No test gives `change_by_number` an error of the change that is not `NotFound`; “any error leads to the look at `@`” survives |
| F4 | P3 | `crates/pero-platform/src/sys/macos.rs:215` | The two conversions of R5, step 3, are reached by no test, and a unit test can reach them |
| F5 | P3 | `crates/pero-platform/src/sys/linux.rs:63`, `sys/macos.rs:197` | A change by the path when the answer would be `NoProc` or `NoVol` survives every test; reading alone holds it, as the design decided |
| F6 | P3 | `crates/pero-platform/src/sys/macos.rs:191` | A second look at the path that answers “not found” survives every test of the check; only command case 46 holds it, as the design decided |

## Findings

### F1 (P2): the unit test of case 27 depends on the mode mask of the process

`crates/pero-platform/src/sys/proc_fd.rs:86`, with the helper at lines 59 to 63.

```rust
// The file behind the handle itself was not what the root named, and is untouched.
assert_eq!(handle.metadata().unwrap().mode() & 0o7777, 0o644);
```

The file `h` is made by `fs::write` in `open_file` and its mode is never set, so it has `0o666` without the bits of the mode mask. The assertion holds only when the mask takes exactly the write bit of the group and of the others. The committed test binary, on the Mac (`target/cr1-018/logs/umask-*.log`):

| Mask | `cargo test -p pero-platform` |
| --- | --- |
| 022 | 83 passed |
| 002 | 82 passed, 1 failed: `proc_fd.rs:86:9`, `left: 436` (`0o664`), `right: 420` |
| 027 | 82 passed, 1 failed: `left: 416` (`0o640`) |
| 077 | 82 passed, 1 failed: `left: 384` (`0o600`) |

In the Linux container the same: 79 passed under 022; 78 passed and 1 failed under 002 (`left: 436`) and under 077 (`left: 384`), the same test and the same line. `cargo test --workspace --locked --no-fail-fast` under the mask 002 on the Mac ends with `error: 1 target failed`: 71 result lines are `ok` and one is `FAILED`, this test. So it is the only test of the workspace that needs the mask 022, and with it `scripts/check.sh` is red for everybody whose shell has another mask; 002 is the usual one for an ordinary user on many Linux systems.

References: case 27 of `test-cases.md` expects the mode of `s` and the path that was changed and nothing about `h`; the conventions of the same file make a file with `file(p, bytes, m)`, which sets the mode and reads it back, and the developer’s own tests in `sys/macos.rs` do so with their `set`; `CLAUDE.md`, “Commands” (`scripts/check.sh` must pass before every code review and before merge) and W4. The loop has held this before: code review 1 of 132 (“the tests set every mode they need, so the mode mask plays no part”), code review 1 of 150 (“the tests of the modes do not depend on the mask of the runner”), and integration 1 of 150 ran under the masks 022, 000 and 077.

The assertion itself is worth keeping: it tells a change through the name below the root from a change of the handle’s own file. It is closed when the test passes under any mask, for example by setting the mode of `h` before the call or by comparing with the mode read before the call.

### F2 (P3): the comment of `SocketModeError::Io` leaves out the third cause of E6

`crates/pero-platform/src/mode.rs:64` to `66`: “On macOS an error of the kind `NotFound` from the change says that the socket which the look saw is not found any more: it was removed, or its only name was given to another entry.” E6 goes on: on HFS+ the answer also comes for a socket that still has a name, while another name of it is replaced or moved (L-4). The comment is one of the two sentences that the developer added beyond section 4, and it reads as the whole list. W5 asks for the meaning of sections 4 and 5; a caller on a volume that is not APFS would read from it that the socket is gone. The `#[error]` text is that of the table and is not touched by this.

### F3 (P3): “any other error of the change is `Io`” has no test

`crates/pero-platform/src/sys/macos.rs:246` to `248`. R5, step 5, ends with “Any other error of the change is `Io`”, and case 36 holds it by reading: “Only an error of the kind `NotFound` leads to the look at `<vol_root>/<device>/@`”. The unit cases 32 and 33 both give the function an error of the kind `NotFound`. The seeded fault `m_any_error_at_look`, which sends every error of the change to the look at `@`, passes all 83 unit tests and all 27 acceptance cases. On a real system the fault costs one more call (M5) and, on a volume that does not answer by number, the wrong one of two errors, so it is minor. A test is four lines: with a regular file in the place of `<vol_root>/<device>` the change fails with `NotADirectory` and the look at `@` fails too. I wrote it in the scratch copy: it passes on the committed code and fails with the fault, `a file in the place of the volume gave Err(NoVol(Os { code: 20, kind: NotADirectory, … }))` (`target/cr1-018/logs/scratch-tests-*.log`).

### F4 (P3): the two conversions of R5, step 3, are not tested

`crates/pero-platform/src/sys/macos.rs:215` to `221`. The developer says that no test reaches them, because after the look and B1 neither can fail. That is so from the public function, and neither is unwrapped, as R5 asks. Through `change_by_number` both can be reached: a root with a NUL byte, and a mode that does not fit `mode_t`. In the scratch copy a test of both passes on the committed code: each is `Io` with the kind `InvalidInput` and no number of the system. So the code is right, and the two ways out are simply untested; `test-cases.md` asks for no such case.

### F5 (P3): nothing but reading holds that there is no change by the path behind `NoProc` and `NoVol`

`crates/pero-platform/src/sys/linux.rs:63` and `crates/pero-platform/src/sys/macos.rs:197`. Two seeded faults make the function change the mode by the path, with a call that follows links, exactly when the answer would have been `NoProc` (`l_fallback_path_noproc`) or `NoVol` (`m_fallback_path_novol`). Each passes every unit test and every acceptance case, on its system. This is the fault that would undo the task where `/proc` or `/.vol` is missing, so it is significant; it is P3 and not P2 for these reasons:

- The design decided it and three design reviews let it stand: the table of section 7 gives `NoProc` and `NoVol` from the function itself to the unit cases 27 to 29 and 33, to the text of case 2 and to reading (cases 36 and 37, “There is no second way that changes by the path”). I did that reading: in each of the two functions the path is used once, and the answer of the private part is returned as it is.
- A test of the function without `/proc` needs the user id 0, and no volume that can hold a socket fails to answer by number (Q22).
- R3 and R5 write the root as a literal inside the function of each system, so the developer had no seam to test through and built what the specification asks.

For the backlog, and for a designer and not for this developer: a private function one level up that is given the root, as `proc_fd::set_mode` and `change_by_number` are, would let two small unit tests hold it on both systems.

### F6 (P3): a second look that answers “not found” is held by command case 46 alone

`crates/pero-platform/src/sys/macos.rs:191` to `198`. The seeded fault `m_second_look_notfound` looks at the path a second time and answers `Io` with `NotFound` when another entry stands there. In 5 runs it passed all unit tests and all acceptance cases; the lines of the cases 23 and 24 then showed 51 to 72 times not found, where the committed code shows 0. The cases allow the answer on macOS because on HFS+ it is a real one (the table of section 7, fourth row), and the bound `0 times not found` is command case 46, 20 runs by the integration tester. The acceptance author found the same. The code has no second look: after line 192 the path is not used again. Nothing here is for the developer; the finding says that case 46 is the only holder and must be run for this task. In my 4 runs of the committed code on the Mac and 3 runs of the scratch copy without a fault, every line of the cases 23 and 24 ended with `0 times not found`.

## What was asked to be judged

### The code against the specification

By reading, the cases 34 to 42 of `test-cases.md`:

| Case | Result |
| --- | --- |
| 34 | `src/mode.rs` holds the error, the function and `error_of`, and none of the texts `unsafe`, `target_os` and `libc::` (W2). `src/sys/mod.rs` has `SocketModeFailure` with its four values and the function that chooses by system (R2). `EntryKind::of` is `pub(crate)` and `EntryKind` is unchanged (R6). The diff touches the seven files of section 10 in `crates/pero-platform/src`, the eleven frozen files, the task folder and the section of `docs/open-questions.md`, and nothing else |
| 35 | One new `unsafe` block, `sys/macos.rs:229`, directly under `#[allow(unsafe_code)]`, with the one call `libc::fchmodat`; seven `allow(unsafe_code)` in the file against six before (W3) |
| 36 | The look is `symlink_metadata(path)` at line 192 and the path is not used again. The change goes to `<vol_root>/<device>/<number>` with `dev()` and `ino()` of that look and the root `VOL_ROOT`, the one place where `/.vol` is written as a path (line 185). The conversions are not unwrapped. The call is repeated only for `Interrupted`; the error is taken with `last_os_error()` in the next statement. The fourth argument is `libc::AT_SYMLINK_NOFOLLOW` alone. Only `NotFound` leads to the look at `@`; `Io` when it succeeds, `NoVol` for any error of it, each with the error of the change (R5, E5, E6) |
| 37 | The handle is opened with `libc::O_PATH \| libc::O_NOFOLLOW` after `.read(true)`, as R3 writes it. Nothing else is opened. The kind is `handle.metadata()`. The change is `proc_fd::set_mode(Path::new("/proc"), &handle, mode)` while the handle lives. Only `NotFound` and `NotADirectory` become `NoProc` (`proc_fd.rs:30` to `37`). No `unsafe` in either file. A kind that is none of the named ones becomes `EntryKind::Other` through `EntryKind::of` |
| 38 | No number of a flag or of an error is written; the four constants are `libc::O_PATH`, `libc::O_NOFOLLOW`, `libc::AT_FDCWD` and `libc::AT_SYMLINK_NOFOLLOW` (R7). The new `allow`s are the one `unsafe_code` and the two `dead_code` with their reasons (R2) |
| 39 | The comment of `set_socket_mode` says everything that W5 lists. The only sentence with “promise” is “It is a measurement and not a promise of the system”; no comment says that anything closes S4 or that macOS holds by construction. The crate documentation names the function. F2 is the one sentence that says less than section 5 |
| 40 | The thirteen lines of the comment of `open_regular` equal the text of section 8 line for line (`diff` prints nothing), and the only other change of `open.rs` is `pub(crate)` |
| 41 | No thread, no process, no static. The Linux handle is a local `File` and is dropped on every way out; on macOS no descriptor is opened. The seeded fault `l_leak` showed that on Linux the swap cases also notice a handle that is never closed, by `Too many open files` near call 500 under the limit of 1 024, so M6 has more than reading there |
| 42 | No `Cargo.toml`, no `Cargo.lock`, no `CLAUDE.md`, no file of `pero-contracts` or `pero-api`, no file of another acceptance target. `git diff --stat ce6e17d HEAD -- tests/acceptance` prints nothing: the freeze holds |

The behaviour, M1 to S5 and the error table: `mode.rs:125` checks the nine bits before anything else (M1, B1); `error_of` adds the path as it was given and keeps the source of `Io`, `NoProc` and `NoVol` (E1, E2, R1); the texts are those of the table of section 4, letter for letter. Every way to an `Err` ends before the change or is a change that the system refused (M4). The 27 frozen cases pass on both systems, and the seeded faults below show which of them hold what.

### The rules of `CLAUDE.md`

- `unsafe` only in `pero-platform`, in `src/sys/macos.rs`, under `#[allow(unsafe_code)]` with a `// SAFETY:` comment. `cfg(target_os)` only in `src/sys/mod.rs`; the acceptance target has none and asks `Platform::current()`.
- Both branches: `proc_fd.rs` is compiled for tests on macOS too, so the cases 27 to 29 run on both systems; `sys/linux.rs` is linted from the Mac for `x86_64-unknown-linux-gnu` and was built and run in the container; `sys/macos.rs` runs on the Mac.
- Errors: `thiserror`, the enum is named `…Error`, is not `#[non_exhaustive]`, has the failing path in every value and the cause as `#[source]`; messages start in lower case, have no full stop and hold no secret. The private `SocketModeFailure` does not leave the crate.
- No `unwrap`, `expect` or `panic` outside the test modules; nothing prints; no time is read and nothing sleeps, in the tests either. No new dependency.
- The change stays inside `pero-platform`.

### The `// SAFETY:` comment

`sys/macos.rs:223` to `227`. Every statement of it is true for every input that `change_by_number` can pass:

- *The pointer and the string.* `entry` is a `CString`, so it ends with a zero byte and holds none before it; a path with a NUL byte fails the conversion at line 216 and never reaches the call (F4 shows it). It is a local bound before the loop and dropped when the function returns, so it outlives every round of the loop.
- *The other arguments* are integers: `libc::AT_FDCWD`, a `mode_t` from a checked conversion, and `libc::AT_SYMLINK_NOFOLLOW`. `fchmodat` is not variadic in `libc` for macOS, so the `mode_t` is passed as its own type.
- *What the call writes.* Nothing in memory of the caller; it sets `errno`, which line 241 reads in the next statement, before any other call.

The comment names the conditions of the row of section 9, as 014, L2, asks.

### The window between the look and the change

- *Linux.* One handle, opened without following the last link, is asked for its kind and is changed through its name in `/proc/self/fd`. The path is used once, for the open. S2 holds by construction, and three seeded faults that break it (`l_kind_of_path`, `l_change_by_path`, `l_second_look_notfound`) each fail the cases 23, 24 and 50 in 3 of 3 runs.
- *macOS.* One `symlink_metadata` gives the kind and the two numbers; the change goes to these numbers. There is no second look at the path and no change by the path anywhere: `path` appears once in the function. The look at `@` after `NotFound` is a look by number at the root of the volume, not at the path, and it changes nothing. This is what S3 says and nothing weaker; what S4 leaves open lies inside the one call of the system and is the design’s, not the code’s.

### `NoProc` and `NoVol`

Neither is reached from the public function in any test, as the developer says and as section 7 foresaw. What holds them:

- The private parts: the cases 28 and 29 for `NoProc` (a root that is missing, empty, without the entry, and with a file in the place of `self`; a circle of links stays `Io`), case 33 for `NoVol` (an empty folder in the place of `/.vol`, and the device number 0 on the real one). The faults `l_noproc_all`, `l_noproc_only_notfound`, `l_noproc_never`, `m_never_novol` and `m_swap_at` each fail one of them.
- The mapping: case 30. The faults `b_swap_noproc_novol` and `b_named_as_io` fail it and nothing else.
- The text: acceptance case 2.
- Between them stand one line on each system that passes the root and returns the answer, and `mode.rs:131`. A wrong root there fails every acceptance case. That nothing else is done when the private part says `NoProc` or `NoVol` is held by reading alone (F5).

### The developer’s unit tests

Each tests what its name and its comment say, and the cases 27 to 33 and 51 are all there. None waits, none uses the network, each works in a temporary folder of its own that it removes. Case 51 is, as its comment says, the only test that fails without `AT_SYMLINK_NOFOLLOW` (`m_noflag`). The one flaw is F1. The test of `mode.rs` beyond case 30 is useful: it is the only unit test of B1, and with acceptance case 21 it fails `b_twelve_bits`.

### `tempfile::tempdir_in("/tmp")`

- *Asked for?* For the cases 31 to 33 and 51, yes, by name: `test-cases.md`, “Unit tests”. For the cases 27 to 29 the document says “a temporary folder with a short path” and no more; `tempdir_in("/tmp")` there is the developer’s choice, the same helper as in `sys/macos.rs`. The tests of `mode.rs` bind no socket and use `tempfile::tempdir()`.
- *Sound?* Yes, on both systems. `/tmp` exists and takes new folders from every user, on a Mac and in the container (mode `1777` in both). The folder gets a random name and the mode that every `tempfile::tempdir()` of the workspace gets, `0o777` without the bits of the mask, and is removed when the test ends, also when it fails. No folder was left in `/private/tmp` after my runs. On the Mac `/tmp` is on APFS (`df -Y "$TMPDIR" /tmp` names `apfs` for both), which answers by number; on a Mac where it does not, the cases 31, 32 and 51 would fail and say so, which is the right answer.
- *What follows from it:* `TMPDIR` does not steer these tests, so the rows “ext4” and “tmpfs” of a container run differ only for the acceptance cases, as the developer notes. No finding.

### The developer’s four points

1. `.read(true)`: it is R3, step 1, word for word. `std` needs an access mode, the system ignores it with `O_PATH`, and the flag for reading is 0. Nothing is opened for reading: case 12 would hang on a pipe and passes. No finding.
2. The two conversions: F4.
3. The extra unit test of `mode.rs`: welcome, see above.
4. The longer comments of `NoVol` and `Io`: that of `NoVol` adds the remedy, which is E5 and section 13. That of `Io` is F2.

### The design reviews

The code changes nothing in the picture that the three design reviews left. It is the prototype’s shape, and what stays open on macOS (S4) is neither narrower nor wider than the specification says. The P3 findings I to N of design review 3 are about the documents and are not raised again. PM3, PM13 and PM14 stand as the design left them.

## Seeded faults

25 faults, each behind a switch in a scratch copy of the crate under `target/cr1-018/ws/`, built into its own target folder; the frozen target was built there from the worktree’s own test files by path. The worktree’s files were never changed. Without a fault the scratch copy passes as the committed code does, 3 runs on each system. “Unit” is `cargo test -p pero-platform`, “A” an acceptance case. The faults of `proc_fd.rs` and `mode.rs` ran on both systems, with the same result.

| Fault | What it does | Caught by |
| --- | --- | --- |
| `m_look_follows` | macOS: the look follows the last link | A 14, 23, 26 |
| `m_swapped_numbers` | macOS: the two numbers exchanged | A 3 to 9, 23, 24, 26, 50 |
| `m_noflag` | macOS: `AT_SYMLINK_NOFOLLOW` left out | Unit 51 only; all 27 A pass |
| `m_second_look_numbers` | macOS: a second look gives the numbers for the change | A 24 and 50, 5 of 5 runs (`v` with `0o600` after `Ok`, at call 18 to 3 472); A 23 passes |
| `m_fallback_path` | macOS: after `NotFound` the change by the path | A 50, 5 of 5 runs (call 35 to 640) |
| `m_ok_on_notfound` | macOS: `NotFound` of the change answered as `Ok` | A 50, by the watchdog with the answer of E6 at zero |
| `m_swap_at` | macOS: `Io` and `NoVol` exchanged after the look at `@` | Unit 32, 33; A 50 |
| `m_never_novol` | macOS: never `NoVol` | Unit 33 only |
| `m_second_look_notfound` | macOS: a second look answers `NotFound` | **Nothing in the check** (5 runs). Command case 46. F6 |
| `m_second_look_refuses` | macOS: a second look answers the refusal of the other entry | **Nothing** (3 runs). No answer differs; one call more (M5, R5 step 1). Reading, case 36 |
| `m_no_eintr_retry` | macOS: no repeat after `Interrupted` | **Nothing**. No test can interrupt the call. Reading, case 36 |
| `m_any_error_at_look` | macOS: every error of the change leads to the look at `@` | **Nothing**. F3 |
| `m_fallback_path_novol` | macOS: the change by the path where the answer was `NoVol` | **Nothing**. F5 |
| `l_no_nofollow` | Linux: the handle follows the last link | A 14, 23, 26 |
| `l_kind_of_path` | Linux: the kind asked of the path | A 23, 24, 50, 3 of 3 runs |
| `l_change_by_path` | Linux: the change by the path | A 23, 24, 50, 3 of 3 runs, in the first round |
| `l_second_look_notfound` | Linux: a second look answers `NotFound` | A 23, 24, 50, 3 of 3 runs: the answer is not allowed there |
| `l_leak` | Linux: the handle is never closed | A 23, 24, 50, by `Too many open files` near call 500 |
| `l_fallback_path_noproc` | Linux: the change by the path where the answer was `NoProc` | **Nothing**. F5 |
| `l_noproc_all` | Every error of the change is `NoProc` | Unit 29 only |
| `l_noproc_only_notfound` | `NotADirectory` is not `NoProc` | Unit 29 only |
| `l_noproc_never` | Never `NoProc` | Unit 28, 29 |
| `b_twelve_bits` | The check of the mode lets twelve bits through | The developer’s extra unit test; A 21 |
| `b_swap_noproc_novol` | `NoProc` and `NoVol` mapped crosswise | Unit 30 only |
| `b_named_as_io` | `NoProc` and `NoVol` mapped to `Io` | Unit 30 only |

19 are caught, 6 survive. Of the 6, two are not significant and cannot be tested (`m_second_look_refuses`, `m_no_eintr_retry`), one is F3, two are F5 and one is F6.

## What I ran

On the Mac: macOS 27.3.1, arm64, an ordinary user, the mask 022, `/tmp` and `TMPDIR` on APFS. Logs in `target/cr1-018/logs/`.

| Command | Result |
| --- | --- |
| `scripts/check.sh`, limit 30 minutes | Exit 0, `==> all checks passed`, 72 result lines `ok`, none failed |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit 0, no warning |
| `cargo test -p pero-platform --locked` | 83 passed, 0 failed |
| `cargo test -p pero-acceptance --locked --test platform_mode -- --nocapture`, 3 runs | Each 27 passed, 0 failed; no line with `did not check` or `did not run` |
| The unit test binary under the masks 022, 002, 027, 077 | 83 passed; then 82 passed and 1 failed, three times (F1) |
| `cargo test --workspace --locked --no-fail-fast` under the mask 002 | Exit 101, `1 target failed`: 71 result lines `ok`, 1 `FAILED` (F1) |
| The scratch copy with each fault | The table above |

The swap lines on the Mac, all `2 of 2 rounds passed`:

| Run | Case 23: calls, Ok, refusal, not found | Case 24 | Case 50 |
| --- | --- | --- | --- |
| 1 | 235 530; 5 399; 230 131; 0 | 176 957; 26 245; 150 712; 0 | 64 523; 40 883; 23 528; 112 |
| 2 | 209 504; 5 317; 204 187; 0 | 173 573; 25 109; 148 464; 0 | 64 396; 38 076; 26 217; 103 |
| 3 | 226 720; 5 820; 220 900; 0 | 162 461; 25 222; 137 239; 0 | 61 610; 37 466; 24 030; 114 |
| In the check | 241 901; 5 263; 236 638; 0 | 183 420; 26 882; 156 538; 0 | 65 684; 41 435; 24 131; 118 |

In the Linux container: one run, `pero-linux-cr1-018-run1`, `docker run --rm`, `ubuntu:26.04`, kernel 7.0.12-linuxkit on aarch64, 12 processors, Rust 1.101.0, the user `pero` (1001), 1 024 open files, the mask 022. The worktree read-only at `/src`, `target/cr1-018` writable below it, the builds in `/tgt/cr1`. No `--privileged`, no `--cap-add`, no host network. The script is `target/cr1-018/linux-run1.sh`, its output `target/cr1-018/out-linux/run1.log`. The SHA-256 of `mode.rs` (`59760f7b…b6379f`) and of `sys/linux.rs` (`c872194f…771e46`) that the container printed are those of the developer’s run.

| Temporary folder | `cargo test -p pero-platform --locked` | `platform_mode`, 3 runs |
| --- | --- | --- |
| ext4, `/e/cr1-018` | 79 passed, 0 failed | Each 27 passed, 0 failed |
| tmpfs, `/t` | 79 passed, 0 failed | Each 27 passed, 0 failed |

All 18 swap lines say `20 of 20 rounds passed`, `400000 calls returned` and `0 times not found`. Times Ok and times the refusal:

| Place and run | Case 23 | Case 24 | Case 50 |
| --- | --- | --- | --- |
| ext4, 1 | 209 589; 190 411 | 193 820; 206 180 | 146 678; 253 322 |
| ext4, 2 | 209 051; 190 949 | 192 730; 207 270 | 145 288; 254 712 |
| ext4, 3 | 203 778; 196 222 | 193 544; 206 456 | 157 757; 242 243 |
| tmpfs, 1 | 210 284; 189 716 | 244 878; 155 122 | 129 160; 270 840 |
| tmpfs, 2 | 214 340; 185 660 | 249 119; 150 881 | 131 967; 268 033 |
| tmpfs, 3 | 211 156; 188 844 | 247 487; 152 513 | 132 728; 267 272 |

Also in the container: the unit tests under the masks 022, 002 and 077 (F1), and the faults of the Linux way, of `proc_fd.rs` and of `mode.rs`, with the temporary folder on tmpfs.

No swap case of the committed code failed and none was rerun. No test was rerun to make it pass.

## What I did not run

- The user id 0, on either system; a second user.
- x86_64 for real: the lint for that target on the Mac, and aarch64 in the container. The pull request check is the first run there (case 49).
- A volume of macOS that is not APFS; another macOS; another kernel.
- The command cases 46 (20 runs) and 47 (four copies at once), which are the integration tester’s. Case 46 is the only holder of F6.
- The seeded faults with the temporary folder on ext4: they ran on tmpfs only, so that a failing run could leave nothing in the shared volume.
- `scripts/check.sh` on Linux.

## Leftovers

Nothing was removed with `rm`, no deletion ran in a script, `cargo clean` was not run, no process was sent a signal, no image was built or pulled and no disk image was made. The container ran with `--rm` and ended by itself; `docker ps -a --filter name=pero-linux-cr1-018` is empty.

- `target/cr1-018/` in the worktree, ignored by git, about 435 MB: the scripts, `logs/`, `out/`, `out-linux/`, and `ws/`, the scratch workspace **with the seeded faults and two scratch tests** and its build output (433 MB). Nobody should use what is built there. `cargo clean` in the worktree removes it.
- `target/debug/` and `target/x86_64-unknown-linux-gnu/` of the worktree grew by ordinary builds.
- In the Docker volume `pero-linux-target-018`: `/tgt/cr1/real`, the build of the committed code, and `/tgt/cr1/ws`, the build **with the seeded faults**.
- In the Docker volume `pero-linux-ext4`: the folder `/e/cr1-018`, empty.
- The run of `l_leak` left one folder on the tmpfs of the container, which ended with the container. No temporary folder is left on the Mac.

## For the person

Nothing new and nothing that blocks. PM3 (the kernel floor), PM13 (the facts that need a second user) and PM14 (a socket for every user on a volume that is not APFS) stand as the design left them.
