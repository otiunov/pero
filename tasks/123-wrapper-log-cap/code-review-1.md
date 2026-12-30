Verdict: changes requested

# Code review 1 of 123-wrapper-log-cap

Reviewed: `git diff main...HEAD` at head `1eda23e` (main `462ada2`, which is the merge base): the commits `cc692a0` (product and unit tests), `d31158f` (the 121 specification) and `1eda23e` (notes). The product code does what the specification says, statement by statement; I found no fault in it. The verdict rests on one finding that only a design decision can close (F1) and on two gaps in the tests that seeded faults showed (F2, F3).

## Findings

### F1. P0 by the rating rule given to this review: a link at the temporary name makes a drop overwrite another file

`crates/pero-wrapper/src/logfile.rs:324` (`open_temporary`), used by the drop at `:280`. Specification CL9, CR1 step 2, CR7; 121 G1; `CLAUDE.md`, “The daemon writes only into the data root”.

`open_temporary` opens `.<name>.tmp` with `create(true).truncate(true)`, which follows a link. Run with a scratch program over `LogFile`, on macOS and in the Linux container, with the same result:

- A symbolic link at the temporary name: the file it points to is emptied and filled with the new version of the log, the link is renamed to the name of the log, and every later append goes into that file.
- The same with a drop that then fails at the rename: the file it points to is left overwritten (31 071 bytes of header, head, note and tail), and the link is removed.
- A hard link at the temporary name: the content of the other name is overwritten.
- A dangling symbolic link: a new file is created where the link points, which can be outside the data root.

What does not happen: `remove_file` at `:291` (and the merged one at `:115`) unlinks only the temporary name, only after this call opened it, never the target of a link and never a folder. The rename replaces a link at the name of the log itself and leaves its target alone, and fails with `IsADirectory` on a folder (case 14).

This is specified and merged behaviour, not a departure of the developer: CL9 says “a symbolic link that somebody put at that name in the attempt folder is followed”, CR7 says a file at that name “left by … anything else” is emptied and used, and the creation on main opens the same name the same way (`File::create`, 121 G1; 014 AW4). It needs somebody who can write into the attempt folder, which is the user of the daemon, and that user can overwrite the same file directly. What this task adds is the moment: the name is now opened at every drop during the run and not only before the command starts, so a running step can prepare it for its own log.

The level: the main session asked that any way to overwrite a file other than this log and its own temporary file be rated P0, and this is one. By the level definitions of `CLAUDE.md` alone I would list it as a known limit, P3.

It cannot be closed by development: the code does what CR1, CR7 and CL9 say. Closing it is a design decision, the same for 121 G1: either an amendment (for example a temporary file that this call always creates itself, which touches CR1 step 2, CR7, CL9, CY3 and the error kind that the frozen case 13 asserts for a folder at that name), or a recorded decision of the person that CL9 stands.

### F2. P2: no test makes a drop fail while it copies

`crates/pero-wrapper/src/tests/logfile.rs:338` fails a drop only at step 2 of CR1; the frozen cases 13, 14 and 31 fail it at steps 2 and 4. Specification CR2 (last sentence), CE5 (“step 2, 3 or 4”), CR6, CY4; test cases 42, 43, 51, 52.

Two seeded faults survive:

- L26, `logfile.rs:345`: `read_exact_at` replaced by a `read_at` whose count is ignored. All 193 tests of the three process-free commands pass. So “a read that gives fewer bytes … fails the drop … with `UnexpectedEof`” is held by no test.
- L08, `logfile.rs:285`: the rename moved in front of the copy of the tail. The three commands pass; the frozen case 10, run alone 20 times, caught it twice (2 of 21 runs in all). So “the new file is complete before the rename” is held by chance.

A test without a process and without chance exists: cut the file through a second handle to a length between the head and the tail (30 000 bytes at the cap 65 536), append the entry that does not fit, and expect `Replace` with the kind `UnexpectedEof`, the bytes at the name of the log unchanged, no file at the temporary name, and `Append` for the next call. The product does exactly this on macOS and on Linux (19 to 164 microseconds, no loop). With the order of L08 the name of the log would lead to the new file without its tail, so the same test holds CY4. Case 66 allows `set_len` under `src/tests/`.

### F3. P2: the exact bounds of the head and of the tail are held by no test

`crates/pero-wrapper/src/logfile.rs:223` (`<= quarter`) and `:229` (`>= tail_from`). Specification CF4, points 2 and 4 (“≤ Q”, “an offset of `T` or more”); test case 42.

Two seeded faults survive every test that may run against them: L02 (`<` in place of `<=`) and L03 (`>` in place of `>=`). No test has a head of exactly `Q` bytes or an entry that begins exactly at `T`. By arithmetic over the lines of BIG, case 30 does not meet either bound (its head has 16 316 of 16 384 bytes and no entry begins at 49 152), so the target with a real wrapper would not catch them either.

The product is right at both bounds (scratch program, cap 65 536): with entries of 1 024 bytes the header says `gap=16384`; with a first entry of 1 013 bytes and then 1 024 each, the entry that begins at 49 152 is kept and the note says `bytes=32768 lines=32`. Two unit tests with these sizes hold the statement.

### F4. P3: two cases of CS2 have no assertion of their own

`crates/pero-wrapper/src/tests/capture.rs:319`, `:345`, `:513`, `:765`. Specification CS2 (“a stream that was cut off after a read that failed or at the bound of 121 H3”).

The helper `start` records what the capture reported (`:246`), but only the three tests of this task assert it. One line in each of the four tests named would hold the two cases.

### F5. P3: the frozen case 12 cannot tell an emptied temporary file from one written over

`tests/acceptance/tests/wrapper_log_cap_pure/replacement.rs:184`, case 12. Specification CR7, CR1 step 2.

The file it leaves at the temporary name has 100 bytes, fewer than the new version, so a drop that did not empty it gives the same bytes. The fault L17 (no `truncate`) is caught only by case 040 of 121, because creation and drop share `open_temporary`. For the acceptance test author, if the tests are opened again: a leftover longer than 32 071 bytes.

### F6. P3: `"log_cap": null` is read as an absent cap

`crates/pero-wrapper/src/document.rs:48`. Specification CK5 (“a `log_cap` that is not a whole number … fails the reading”); case 41 does not try `null`.

It is the rule of `CLAUDE.md` for an `Option`, as for the other optional members of this document, and nothing writes such a document. A word in CK5 settles it.

## The developer's three choices

1. A call after an error returns `Append` with a source of the kind `Other`: agreed. CE6 leaves the kind open, the text holds no value, and no test asserts the kind.
2. The path of 121 J2 keeps `LogFile::create` (`command.rs:77`): agreed. The value is dropped at once, so no cap can act, and CK6 names the place of G6 only.
3. A note that could not be encoded fails the drop as `Replace` with `InvalidData`: agreed. It is decided before the temporary name is touched (`logfile.rs:265` to `:275`), and CF7 makes it unreachable.

The failed bare run that the developer reports is merged behaviour of 120: the assertion on `CARGO_PKG_NAME` is at `tests/real.rs:179`, from commit `17cfe88f6`, identical on main. It passes under `cargo test`.

## The eight points

1. **Secrets.** No finding. A drop copies bytes that are already in the log, masked; the note holds a time and two counts; errors and the `warn` line hold the path, the step key and the error of the system (unit case 48). The temporary file is created with the options of the log itself, in the attempt folder. A failed drop removes it (case 14, fault L07); a killed wrapper leaves it there, as CV6 says.
2. **Files.** F1. Otherwise: the temporary path is built from the path of the log alone; see F1 for what the removal and the rename can touch. The order of the drop is header, head, note, tail, rename, so the name of the log leads to a whole version at every instant, also after a kill; F2 says how weakly a test holds that order.
3. **`log_stop`.** Set in one place, `command.rs:251`, from `writer.sink.is_none()` (`capture.rs:201`); the sink goes only at `capture.rs:336`, after a failed append of either variant. Every path without a capture passes `false`. The result is still written. Against the faults: “never” fails unit case 45 and frozen case 31; “always” fails unit case 45, the unit test of case 68 of 120 (a listener that cannot be installed) and the frozen cases 30, 32, 33, 34, 35 and 36; “inverted” fails the same two unit tests. On the paths with a timeout, a stop request, a grace or an adopted group no test asserts the member: XC1 keeps the tests of this task away from them, and the merged tests of 120 to 122 compare `exit`, `stop` and the times. That it is never set there rests on reading (CY7, case 55).
4. **The drop.** Counts and positions are right, also at the exact bounds (F3). No overflow: the cap is clamped before any arithmetic, `0` and `u64::MAX` included (the unit test of the bounds, the frozen cases 3, 33 and 36, and the scratch program with `u64::MAX`). A short file fails the drop at once (F2). Memory: one block of 65 536 bytes at a time, two small buffers, and the decoded entry that causes the drop. Time of a drop in Rust, release build, file in the cache: 5.9 to 11.7 ms on macOS and 10.8 to 13.5 ms in the Linux container at the default cap; 7.8 to 10.5 ms at the largest cap; 0.15 to 1.0 ms at the smallest over 2 129 drops in a row. Every drop drops at least one entry, so a step that writes for ever keeps dropping at that cost.
5. **Stop sequence.** No breach. `sequence.rs`, `shell.rs`, `signals.rs`, `adopted.rs`, `launcher.rs`, `mask.rs` and `encoder.rs` are unchanged (case 65: no difference). In `supervise` only the returned value changed (`Outcome` in place of `StepResult`); `capture::run` wraps what it returned in `Captured`. No id, target or signal is named in a changed line. The three adapted helpers (`start` and `stopping` in `tests/capture.rs`, `Script::start` in `tests/sequence.rs`) lost no assertion: the unit tests went from 122 to 133, and no assertion or test was removed.
6. **Seeded faults.** The table below.
7. **The amendments of 121.** Main plus the six changes of section 7.1 gives the file at the head byte for byte; every old text is gone except where the new D15 quotes it; `test-cases.md` of 121 is unchanged; `grep -c "Text of 123"` gives 5.
8. **Runs.** Below.

## Seeded faults

33 faults, one at a time, only in `logfile.rs` (L), `document.rs` (D) and the `log_stop` line of `command.rs` (C). Each was built into a scratch folder and taken back before its tests ran, except the two C faults that ran against a real wrapper. “Unit” is `pero-wrapper --lib` without `real::`.

| Fault | Caught by |
| --- | --- |
| L01 cap check `>=` | frozen 05 |
| L02 head `<` Q | **nothing** (F3) |
| L03 tail `>` T | **nothing** (F3) |
| L04 lines not summed over drops | unit (generated, several blocks); frozen 07, 10, 17, 18, 19 |
| L05 bytes not summed over drops | the same |
| L06 kept tail not counted for the next drop | unit (the same two); frozen 07, 10, 17, 18 |
| L07 no removal after a failed drop | frozen 14 |
| L08 rename before the copy of the tail | **frozen 10 in 2 of 21 runs** (F2) |
| L09 longest entry refused | unit (refused bytes, generated); frozen 08, 10, 15, 17, 18, 20 |
| L10 one byte more accepted | unit (refused bytes); frozen 15 |
| L11 a note may cause a drop | frozen 16 |
| L12 no state after an error | unit (failed drop, refused bytes); frozen 13, 15 |
| L13 empty call after an error is `Ok` | unit (failed drop); frozen 13 |
| L14 note carries the time of the first entry of the call | unit (refused bytes, generated); frozen 09, 16, 18 |
| L15 entries in front not written first | unit (the same two); frozen 09, 13, 16, 18 |
| L16 only the first block copied | unit (several blocks); frozen 18, 20 |
| L17 temporary file not emptied | frozen 040 of 121 only (F5) |
| L18 length after a drop without the note | unit (generated, several blocks); frozen 07, 10, 17, 18, 19 |
| L19 no upper bound, L20 no lower bound | unit (bounds); frozen 03 |
| L21 an empty tail keeps the middle | unit (generated); frozen 08, 10, 17, 18 |
| L22 a failed drop is an `Append` error | unit (failed drop); frozen 13, 14 |
| L23 middle counted from in front of the note | unit (generated, several blocks); frozen 07, 10, 17, 18, 19 |
| L24 head stays open behind a note | unit (the same two); frozen 10, 17, 18, 19 |
| L25 `create` is not the default cap | unit (bounds); frozen 02, 20 |
| L26 a short read is no error | **nothing** (F2) |
| D01 builder sets no cap, D02 absent cap written, D03 builder applies the bounds, D04 cap changes the grace | unit case 40 |
| C01 `log_stop` never | unit case 45; frozen 31 (real wrapper) |
| C02 `log_stop` always | unit case 45, unit case 68 of 120; frozen 30, 32, 33, 34, 35, 36 (real wrapper) |
| C03 `log_stop` inverted | unit case 45, unit case 68 of 120 |

## What I ran

On the clean tree, macOS:

- `scripts/check.sh`: green; 66 lines `test result: ok`, 3 172 passed, 0 failed, 0 ignored, as the developer reports.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean.
- The three process-free commands: 122, 49 and 22 passed.
- After the last fault was taken back: `cargo test -p pero-wrapper` 133 passed, `wrapper_logs_pure` 49, `wrapper_log_cap_pure` 22, `wrapper_log_cap` 7.
- Cases 65, 66 and 67 as written: no difference; six lines, all under `src/tests/`; 5. The freeze: `git diff --exit-code bb90e50 HEAD -- tests/acceptance/` prints nothing.

In a Linux container (`ubuntu:26.04`, aarch64, overlayfs, an ordinary user, the worktree read-only): unit without `real::` 122, `wrapper_logs_pure` 49, `wrapper_log_cap_pure` 22 twice, all unit tests 133, `wrapper_log_cap` 7 twice. So the code of this task has now run on Linux (CU1), and the whole target `wrapper_log_cap_pure`, case 20 included, takes under 9 seconds in a debug build on both systems (CU3).

Faults: 33 builds against the three process-free commands, case 10 twenty times against L08, and C01 and C02 against `wrapper_log_cap`, each test alone under an alarm of ten minutes. After every run with a wrapper, and 30 seconds after the container run, the looks of XC7 found nothing. I signalled nothing.

## What I did not run

- The time of a drop with a cold cache or on a slow disk: CU2 stays open for those.
- A fault outside the three allowed places, and a fault of `logfile.rs` or `document.rs` against a target with a real wrapper.
- The wrapper targets of 120 to 122 on their own and in the container; on macOS they ran inside `scripts/check.sh`.
- Case 71, ten runs in a row: it belongs to the integration tester.

## The tree and what is left

Before this file was written every source file was back at its committed state: `git status --porcelain` and `git diff` were empty. This file is the only change.

- Processes: none. Containers: none.
- Docker volume `pero-linux-target-123`, made by this review; I may not remove it.
- Scratch under `target/cr1-123/`, 162 MB, of which `probe-data/` is 160 MB of log files of the scratch program. The two build folders there were cleared with `cargo clean --target-dir`.
