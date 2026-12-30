Verdict: approved

# Code review 2 of 102-workflow-cron

Reviewed: `git diff 606ac86 37eb0aa` (tests in 70d1de0, notes in 37eb0aa): +57 lines in the test module of `crates/pero-workflow/src/timetable.rs`, +16 in that of `cron.rs`, +6 in that of `validate.rs` and +50 in `tasks/102-workflow-cron/notes.md`. Nothing was removed. The branch holds main 9e0a27d and was reviewed as it is.

No P0, P1 or P2 finding is open. The P2 of review 1 is closed, and so are two of its four P3. Two P3 stay open for the backlog. The 129 lines open nothing new.

**The product code is what I reviewed.** For `cron.rs`, `timetable.rs` and `validate.rs` the part before the first `#[cfg(test)]` (line 467, 249 and 556; each file has one) is byte for byte the same at 606ac86 and at 37eb0aa: 15,349, 10,164 and 18,186 bytes with equal SHA-256. `zone.rs`, `fault.rs`, `lib.rs`, `check.rs`, `error.rs`, `read.rs`, the manifest of the crate, the root `Cargo.toml` and `Cargo.lock` are the same blobs. No file under `tests/`, `docs/` or `scripts/` changed.

## The findings of review 1

| Finding | Level | State |
| --- | --- | --- |
| 1. The test for design review finding 8 does not fail for its fault | P2 | Closed |
| 2. No test holds the order of E1 between the range of the second number and `Backwards` | P3 | Closed |
| 3. One unit test that needs a zone fails without a text that names `tzdata` | P3 | Closed |
| 4. Nothing observes that only the three characters `UTC` skip the lookup | P3 | Open, rightly left (below) |
| 5. The cost in bytes is about five times the figure of the specification | P3 | Open, for the owner of the specification and the person; untouched as told |

### 1. Closed

The new test `timetable::tests::a_change_that_is_no_fire_time_bounds_the_search_on_both_sides` (`timetable.rs:577-632`) asks at two changes whose moment is no fire time.

- **The values are right.** My reference of iteration 1 (written from section 5, zone tables from Python's `zoneinfo`) was asked for every moment of the test and for the example of review 1: 12 rows, 62 comparisons of the test's value, the reference and the product, 0 differences (`target/cr2-102/out/refcheck.txt`). The values of Lord Howe are also printed by the specification: LHI-3 lists 13:30, 14:30 and 16:00 UTC for `0 * * * *` on that day. The change of Sao Paulo is the one section 6.4 states (“2018-11-04, from 00:00 to 01:00 at 03:00 UTC”).
- **The test fails for the fault.** With `let probe = from;` at `timetable.rs:220`, seeded by me: 63 unit tests pass and this one fails, at its first assertion, with `left: 2024-10-05T15:00:00.000Z`, `right: 2024-10-05T14:30:00.000Z`. No other unit test fails, and the 195 frozen tests still pass, as in review 1.
- **Both halves of the test work.** The first assertion ends the test, so I asked a build with the fault through my reference as well: it answers 15:00 for Lord Howe at the change and 999 ms after it, and `2018-11-04T02:30:00.000Z` for `30 * 4 11 *` in Sao Paulo at the change, where the test expects `2017-11-05T01:30:00.000Z`. That is the value review 1 gave by reading; it is now run.
- **The mirror in `next_after`.** The developer is right that the slip itself cannot be made forwards: `following(t)` leaves out a change at t, and that is what the search forwards needs. The faults of the class are in the comparison at `timetable.rs:207`. Seeded by me:

  | Fault | Unit tests that fail | Frozen tests that fail |
  | --- | --- | --- |
  | A: `preceding(from)` at `:220` | the new test | none |
  | B: `candidate > end` at `:207` | the new test (`next_after(14:30)` gives 15:30, not 16:00) and the walk of case 200 | 2 (LHI-3, LHI-4) |
  | C: the restart at the change with `inclusive` false at `:207` | the walk of case 200 and the older test at the moment of a change | 17 |
  | D: `candidate <= start` at `:229` | the same two | 18 |

  This is the developer's table, line for line.

### 2. Closed

Three assertions in `cron::tests::the_form_of_an_entry_is_judged_before_its_numbers` (`cron.rs:715-730`): `* * 5-0 * *`, `* * * 12-0 *` and `* * 31-00/2 * *` are `OutOfRange` with the second number as written (`0`, `0`, `00`). My own reader of the dialect gives the same variant, field, value and message for the three and for five neighbours (`5-4` is `Backwards`, `5-32`, `32-0`, `0-5` and `31-00/0` are `OutOfRange`): 0 differences. With `Backwards` judged before the range of the second number the test fails at `* * 5-0 * *`. A row of section 6.2 for the frozen tests remains a matter for the next review of the specification; the frozen tests still pass with the fault.

### 3. Closed

`validate::tests::the_example_with_its_schedule_has_no_fault` (`validate.rs:859-864`) looks `Europe/Warsaw` up first. With `TZDIR` at a folder that holds only `Europe/Kyiv`, 57 unit tests pass and 7 fail, and each of the 7 texts names its zone and `tzdata`. This one reads: `the time zone "Europe/Warsaw" is not in the time zone database of the system: the tests need the IANA time zone database of the system, 2022b or newer (the package tzdata on Linux)`.

### 4. Open at P3, and that is right

`crates/pero-workflow/src/zone.rs:59`; specification Z2, Z7, X1; test case 199. The developer's reason holds. On a system with a database `Zone::named("utc")` is the same value whether it is looked up or not. A test could see the difference only by changing the environment of the process, which the rules for tests forbid and which would fall back to `/usr/share/zoneinfo` on a Mac and on Ubuntu anyway, or through a private function in product code that takes the database. The second is a change of product code, and an iteration that was to change tests only was right not to make it.

The level stays P3. The committed comparison is `name == UTC` and is right by reading. A regression would show only on a system without a time zone database, where `utc` in lower case would be accepted instead of refused with `NoDatabase`: no wrong fire time, no lost data. For the backlog: the three-line split of `named`, when the file is next touched.

### 5. Open at P3

`tasks/102-workflow-cron/spec.md:1472` and assumption A14 at `:1588`. Nothing changed and nothing was to change. No product code changed, so the sizes of review 1 stand: +207,744 bytes for a caller of `check_bytes`, +506,000 with a timetable, against the 97 KB of the specification.

## The 129 lines

Nothing wrong in them.

- **Values the specification does not give:** none. Every expected moment follows from F1, F3, T1 to T3 and E1, E2. The Lord Howe values stand in LHI-3. The one value from outside the printed tables is `2017-11-05T01:30:00.000Z` (23:30 of 4 November 2017 in Sao Paulo, in summer time); my reference agrees with it.
- **The version of the database:** within what section 7 pins. The two zones are among its nine, and the moments lie in 2017, 2018 and 2024, “between 1970 and the end of 2025, in years whose rules are settled”, which holds from 2022b on. The frozen tests already rest on the same two changes.
- **`TZ`:** the 64 unit tests pass with `TZ=Pacific/Apia`, and `workflow_cron` passes with `TZ=America/New_York`. No new line reads the environment.
- **The order of tests:** the 64 pass on one thread, and the new test and the changed test of `validate.rs` each pass alone. The new lines share no state.
- **The rules:** the new lines use `panic!` and `unwrap` in tests only, read no time, write no file and print nothing. The lints pass, also for the Linux target.
- **`notes.md`:** the section “Development, iteration 2” says what the tree shows: only tests changed, 64 unit tests, 2,461 in the check, the table of seeded faults.

## What was run

All on macOS (aarch64), Rust 1.101.0, on the committed tree 37eb0aa, every program under an alarm, the output under `target/cr2-102/out/`.

| Check | Result |
| --- | --- |
| `scripts/check.sh`, whole | exit 0, “all checks passed”, 57 result lines, 2,461 passed, 0 failed, 0 ignored |
| `cargo test -p pero-workflow` | 64 passed, 0 doc-tests |
| `cargo test -p pero-acceptance --test workflow_cron` | 195 passed |
| `--test workflow_validate` | 161 passed |
| `--test workflow_parse`, `--test api_stub`, `--test skeleton` | 196, 59, 43 passed |
| Unit tests with `TZ=Pacific/Apia`; `workflow_cron` with `TZ=America/New_York` | 64 passed; 195 passed |
| Unit tests on one thread; the new test alone; the changed test of `validate.rs` alone | 64 passed; 1 passed; 1 passed |
| Unit tests with `TZDIR` at a folder with one zone | 57 passed, 7 failed, 7 texts with `tzdata` |
| `cargo clippy --workspace --all-targets --locked --offline --target x86_64-unknown-linux-gnu -- -D warnings` | exit 0 |
| `cargo build --workspace --locked --offline` | exit 0 |
| `git diff --exit-code 6f3bca4465cf2236ed41baabd5a12da15edb6632 HEAD -- tests/acceptance/tests/workflow_cron` | empty, exit 0 |
| `git diff --name-status origin/main...HEAD -- tests/acceptance/` | the 15 files of `workflow_cron/`, all added, nothing else |
| The new values against my reference | 12 rows, 62 comparisons, 0 differences; 8 differences with fault A seeded |
| The three new texts of the dialect and five neighbours against my reader | 0 differences |
| Five seeded faults (A to D above, and E for finding 2), one at a time, unit and frozen tests each time | as the tables above say; no run hit its limit |
| After the last fault, on the restored tree | 64 unit tests and 195 frozen tests pass; `git status --porcelain` empty |

Every seeded file was put back with `git checkout -- <file>`, and `git status --porcelain` was empty before the next.

## The backlog in one place

Open P3, none of them blocks:

1. (Review 1, finding 4.) No test observes that only the exact text `UTC` skips the lookup. `crates/pero-workflow/src/zone.rs:59`; Z2, Z7, X1. Closed by a private function that takes the database, when the file is next touched.
2. (Review 1, finding 5.) The specification says `croner` adds 97 KB; measured, a caller of `check_bytes` grows by 207,744 bytes and one with a timetable by 506,000. `tasks/102-workflow-cron/spec.md:1472`, A14 at `:1588`. For the owner of the specification, the person, and the plans of 210 and 220.
3. (Review 1, finding 2, the rest of it.) Section 6.2 has no row with a second number that is out of range and smaller than the first, so the frozen tests do not hold that order; a unit test now does. For the next review of the specification.

## For the main session

- A trial merge of main c9908ff into the branch, made with `git merge-tree` without touching the worktree, has no conflict. Main changed 48 files since 9e0a27d, none in `crates/pero-workflow/`, no manifest and not `Cargo.lock`. After the merge the check counts more than 2,461 tests, because main brought tests of its own.
- Nothing ran on Linux, as in review 1. The first run of `check (ubuntu-latest)` shows whether the image has the nine zones; a failure would now name the zone and `tzdata` in every test.

## Left under `target/`

`target/cr2-102/` in the worktree (235 MB), ignored by git: two scripts (`bin/`), the scratch crate `refcheck/` that asks the reference of `target/cr1-102/harness/`, the outputs (`out/`, among them a few empty files of a mistyped command) and two build folders (`tgt`, `tgt-fault`). `target/cr1-102/` of review 1 is still there and was only read. My runs rebuilt `target/debug` and `target/x86_64-unknown-linux-gnu`. Nothing was deleted, and nothing was written to the source tree, to the system temp directory or to a session scratchpad. `cargo clean` or the removal of the worktree takes all of it.

No process is left: `pgrep -fl 'workflow_cron|/out/pero_workflow-|cr2-102|cr1-102'` finds nothing.
