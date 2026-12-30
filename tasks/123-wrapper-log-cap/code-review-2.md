Verdict: approved

# Code review 2 of 123-wrapper-log-cap

Reviewed: `git diff 64c9f6e ba0fba8`, the whole of development 2, at head `ba0fba8` (main `462ada2`). It changes three test files (`src/tests/capture.rs` +82, `src/tests/document.rs` +3, `src/tests/logfile.rs` +133) and `notes.md`. No product file, manifest or lock file differs from the head of review 1, so the reading of the product in review 1 stands. The freeze holds: `git diff --exit-code bb90e50 HEAD -- tests/acceptance/` prints nothing.

No finding at P0, P1 or P2 is open.

## The findings of review 1

| Finding | State |
| --- | --- |
| F1, a link at the temporary name makes a drop overwrite another file | **P3, left to task 124-wrapper-links.** See below |
| F2 (P2), no test makes a drop fail while it copies | **Closed.** Two new tests; the faults L26 and L08 now fail both, L08 in every run |
| F3 (P2), the exact bounds of the head and of the tail | **Closed.** Two new tests; the faults L02 and L03 each fail one |
| F4 (P3), two cases of CS2 without an assertion | **Closed.** One assertion in each of the four tests named (`tests/capture.rs:342`, `:376`, `:616`, `:876`) |
| F5 (P3), the frozen case 12 cannot see “emptied” | Open, P3. The test is frozen; left to the acceptance test author if the target is opened again |
| F6 (P3), `"log_cap": null` reads as an absent cap | Open, P3. Unit case 41 now asserts the behaviour (`tests/document.rs:296`); a word in CK5 is left to the designer |

### F1 with the rating rule withdrawn

By the levels of `CLAUDE.md` alone F1 is P3 and does not block 123. The code does what the specification says (CL9, CR1 step 2, CR7), the creation on main opens the same name the same way (121 G1), and only the user of the daemon can write into the attempt folder, who can overwrite the same file directly. I do not read it as a breach of “the daemon writes only into the data root”: neither the concept nor a merged specification says what the daemon owes against a link that its own user puts into the data root, and that question is now a task of its own. The board names 124-wrapper-links for both names (read with `git show board:tasks/board.md`, not edited).

## New findings

### N1. P3: a short read of the head alone is not told apart

`crates/pero-wrapper/src/tests/logfile.rs:510` (the three cuts). Specification CR2.

Every cut that shortens the head also fails the read of the tail, so the test cannot tell whether an error of the head copy fails the drop. The seeded fault N08 (errors of the head copy ignored) survives all 197 tests. Such a build is wrong only for a log that is cut inside its head while its tail is empty. One more run of the same test holds it: 16 entries of 1 000 bytes and three of 16 414 give a head and an empty tail; cut to 5 000 bytes, the next entry must fail the drop.

### N2. P3: three failures of the new tests do not say what broke

`crates/pero-wrapper/src/tests/logfile.rs:450`, `:525`, `:547`.

Under L02 and L03 the bound tests fail in the helper with “the file differs from the model”, before the numbers are compared, and name neither the run nor the bound. Under L26 the copy test fails with “called `Result::unwrap_err()` on an `Ok` value”. The `matches!` for the later calls does not name the cut. The other assertions name the cut.

## The four tests as tests

- **What they hold.** The numbers are right, worked out by hand and confirmed by the faults. The head test covers a head of exactly `Q`, one byte less and one byte more (16 384, 16 383 and 15 361 bytes). The tail test puts entry 48 at 49 152, 49 151 and 49 153. The copy test cuts inside the tail (a read that comes short), between head and tail (a read of no byte) and inside the head.
- **What they assert.** For the failed copy: `Replace` with the path and the kind `UnexpectedEof` (CR2, CE5, CE7), the bytes at the name of the log unchanged and no file at the temporary name (CE5, CR6, CY4), and `Append` for two later calls without a kind (CE6). The capture test adds that the capture reports the log as given up, that the result built from it says `write_failed` with `exit`, `stop` and the times unchanged, and that the source is read to its end (CS1 to CS3, CW2). Nothing is asserted that the specification does not say.
- **Soundness.** No process, no sender, no signal and no thread. The step of the capture test is only built and has no timeout; no stop request. A `ManualClock` that stands. Only the temporary folders of the tests. Nothing depends on timing or on the scheduler: the scripted source never waits, and the capture test rests on 121 O4, a read is appended before the next read, which merged tests hold. No `cfg(test)` switch.
- **Is the cut a real fault?** Yes. The only way a read through the writer's own handle comes short is that the file lost bytes behind the back of the value: a step or a person of the same user who empties a log, or a file system that lost them. A cut through a second handle is what such a process does, and CR2 names exactly this case. With it every step of CE5 has a staged failure: step 2 a folder at the temporary name, step 3 the short read, step 4 a folder at the name of the log. Not staged, and not stageable without a hook in the product: an error of the device, and a write that fails while the new file is written.

Two remarks, no findings. A build that repeats a read of no byte for ever would hang the copy test and not fail it; nothing bounds that without real time. And, by reading only: the handle of a log is not opened for appending, on main as here, so after a cut from outside an entry that still fits is written at the old offset behind a hole. That is outside this task; it belongs with 124.

## Seeded faults

19 faults, one at a time: 17 in `logfile.rs`, 2 in the `log_stop` line of `command.rs`. Each was built into a scratch folder and taken back before its tests ran. Run against `pero-wrapper --lib` without `real::` (126 tests), `wrapper_logs_pure` (49) and `wrapper_log_cap_pure` (22); nothing that starts a process ran against a fault. “Head”, “tail”, “copy” and “capture” are the four new tests.

| Fault | Caught by |
| --- | --- |
| L02 head `<` Q | head |
| L03 tail `>` T | tail |
| L26 a short read is no error | copy, capture |
| L08 rename before the copy of the tail | copy, capture; each alone five more times, failed five times |
| N01 `gap=` one more | head, tail, three older unit tests; 12 frozen cases |
| N02 head may have one byte more | head |
| N03 tail begins one byte early | tail |
| N04 tail begins two bytes late | tail |
| N05 rename before the copy of the head | copy, capture; frozen 10 |
| N06 a read of no byte ends the copy quietly | copy, capture |
| N07 a read of at least one byte counts as whole | copy |
| N08 errors of the head copy ignored | **nothing** (N1) |
| N09 no removal after a failed drop | copy, capture; frozen 14 |
| N10 a short read has another kind | copy |
| N11 errors of the tail copy ignored | copy, capture |
| N12 the failed drop removes the log and not the temporary file | copy, capture; frozen 14 |
| N13 no state after a failed drop | copy, unit case 43; frozen 13 |
| C01 `log_stop` never | capture, unit case 45 |
| C02 `log_stop` always | unit case 45, unit case 68 of 120 |

## What I ran

- `scripts/check.sh` on the head, started on the clean tree: green; 66 lines `test result: ok`, 3 176 passed, 0 failed, 0 ignored, as the developer reports. In it: the unit tests of `pero-wrapper` 137, `wrapper_log_cap` 7, `wrapper_log_cap_pure` 22, `wrapper_logs_pure` 49, `wrapper_logs` 25, `wrapper_run` 22, `wrapper_grace_group` 5.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean.
- In a Linux container (`ubuntu:26.04`, aarch64, an ordinary user, the worktree read-only, `TMPDIR` inside): the unit tests of `pero-wrapper` without `real::` 126 passed, then all of them, 137 passed.
- Cases 65, 66 and 67: no difference; eight lines, all under `src/tests/` (the two new ones are `set_len` in the tests); 5.
- The looks of XC7 after the check, inside the container after its tests and 30 seconds later, and at the end: nothing. I signalled nothing.

Not run: the frozen wrapper targets on their own or in the container (the product and the frozen tests are unchanged since review 1, and they ran inside the check); a fault that loops for ever; any fault against a target that starts a process.

## The tree and what is left

Before this file was written every source file was at its committed state: `git status --porcelain` and `git diff` were empty. The commit of this review adds this file and removes `code-review-2-wip.md` with `git rm`.

- Processes: none. Containers: none.
- Docker volume `pero-linux-target-123`, from review 1; I may not remove it.
- Scratch: `target/cr2-123/` (1 MB; its build folder was cleared with `cargo clean --target-dir`) and `target/cr1-123/` (162 MB) from review 1.
