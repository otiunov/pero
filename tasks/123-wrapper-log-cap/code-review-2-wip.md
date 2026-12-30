# Code review 2 of 123-wrapper-log-cap: work in progress

This file has no verdict. The review was paused by the person before it was finished. It says what is checked, what is open, and how to go on. `code-review-2.md` is not written.

Head `ba0fba8`. Development 2 is `git diff 64c9f6e ba0fba8`.

## Checked

- **The difference.** Test files only (`src/tests/capture.rs` +82, `src/tests/document.rs` +3, `src/tests/logfile.rs` +133) and the section “Development 2” of `notes.md`. No product file, manifest or lock file differs from `64c9f6e`. The freeze holds: `git diff --exit-code bb90e50 HEAD -- tests/acceptance/` prints nothing.
- **`scripts/check.sh`** on the head, started on the clean tree: green, 66 lines `test result: ok`, 3 176 passed, 0 failed, 0 ignored, as the developer reports. It ended by itself; the looks of XC7 after it found nothing.
- **The four new tests, by reading, with the numbers worked out by hand.** Not yet confirmed by seeded faults.
  - `the_head_ends_exactly_at_a_quarter_of_the_cap`: first entries of 1 024, 1 023 and 1 025 bytes give heads of 16 384, 16 383 and 15 361 bytes, one drop each. The first run fails on L02, the third on a bound that is one byte too wide.
  - `the_tail_begins_exactly_at_three_quarters_of_the_cap`: first entries of 1 013, 1 012 and 1 014 bytes put entry 48 at 49 152, 49 151 and 49 153. The first run fails on L03, the second on a bound one byte early, the third on one that is two bytes late.
  - `a_copy_that_reads_short_fails_the_drop_and_leaves_the_log_and_no_temporary_file`: the cuts are a read that comes short inside the tail (60 000), a read of no byte at the tail (30 000) and a short read in the head (5 000). It asserts `Replace` with the path and `UnexpectedEof`, the bytes at the name of the log unchanged, no file at the temporary name, and `Append` for two later calls: CR2, CE5 and CE6, and nothing beyond them.
  - `a_drop_that_fails_in_its_copy_gives_the_log_up_and_the_result_says_so`: the capture over a real `LogFile`; the scripted source cuts the file just before read 66. It rests on 121 O4 (a read is appended before the next read), which holds, so it does not depend on the scheduler.
- **Soundness, by reading.** No process, no sender, no signal, no thread; the step of the capture test is only built and has no timeout; a `ManualClock`; only temporary folders of the tests. Nothing depends on timing.
- **F4 and F6.** The four assertions stand in the tests that review 1 named. Unit case 41 now asserts that `null` reads as an absent cap.

## F1, with the rating rule withdrawn

By the levels of `CLAUDE.md` alone F1 is P3: a known limit (CL9, CR7; 121 G1), which the code follows. It does not block 123. It is left to task 124-wrapper-links, as the main session says; I have not read the board to confirm that task.

## Candidate findings

None at P0, P1 or P2 so far. P3 candidates, all to be confirmed:

- A short read in the head while the tail is empty is not staged. A fault that ignores errors of the head copy alone (N08 below) is expected to survive, because every cut that shortens the head also fails the tail. CR2.
- CR2, “never repeated without an end”: a build that loops on a read of no byte would hang the new test and not fail it. No remedy without real time; a remark.
- Messages: the three runs inside each bound test are told apart only by the line, and the `matches!` assertions do not name the cut.
- By reading only, not run, and merged behaviour of 121: the handle is not opened for appending, so after a truncation from outside an entry that fits is written at the old offset, behind a hole. Outside this task; for 124 or the backlog if a run confirms it.
- F5 (frozen case 12) and F6 (a word in CK5) stay P3, for the acceptance test author and the designer.

## Not done

- **No fault was seeded in this iteration.** `target/cr2-123/mutants/seed.py` is written and checked: 19 faults, each old text stands exactly once. The runner scripts are not written.
- The Linux clippy command.
- The unit tests of `pero-wrapper` in the container.

## Next steps

1. Copy `target/cr1-123/mutants/run_mutant.sh` to `target/cr2-123/mutants/` with the paths changed, and run every fault of `seed.py`, one at a time, against the three process-free commands only. Expected: L02 and N02 fail the head test; L03, N03 and N04 the tail test; L26, L08, N05, N06, N07, N09, N10, N11, N12 and N13 the copy test, most of them the capture test too; N01 many tests; C01 the capture test and unit case 45; C02 unit case 45; N08 survives.
2. Do not seed a fault that loops for ever.
3. `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`.
4. Once, in the container under the Docker rules of iteration 1 (the command is in `target/cr1-123/linux/run.sh` and its `docker run` line in review 1's session): `cargo test -p pero-wrapper --lib`, the pure part first. Not while a test with named pipes runs on the Mac.
5. Restore the sources, confirm `git status --porcelain` and `git diff` are empty, take the looks of XC7, and write `code-review-2.md`: every finding of review 1 with its state, new findings, the faults with the test that caught each, the runs.

## The tree and what is left

- No source file was changed in this iteration: `git status --porcelain` and `git diff` were empty before this file was written.
- Processes: none. Containers: none were started in this iteration.
- Docker volume `pero-linux-target-123`, from review 1.
- Scratch: `target/cr2-123/` (the check output, the three patches, `mutants/seed.py`) and `target/cr1-123/` from review 1.
