Verdict: approved

# 158-api-stub-run-log: code review 1

Reviewed at `56fd9bf`, the local diff `main...HEAD` (main at `a3b1d79`): `crates/pero-api/src/stub/log.rs` (new), `stub/mod.rs`, `stub/runs.rs`, `lib.rs`, `tests.rs`, `tests/stub.rs`, `tests/stub_log.rs` (new), the 16 files of `tests/acceptance/tests/api_stub_log/`, the section of the task in `docs/open-questions.md` and the task folder.

No P0, no P1 and no P2 is open. Five P3 go to the backlog: three are gaps of the tests that only a seeded fault shows, one is an assertion that cannot fail, one is wording of the specification. The code is the read of 112 in memory: 10 998 405 requests gave the answer of `pero_state::FileStore::read_log`, on macOS and on Linux, and the only difference is the one that the specification names.

## Findings

### P0, P1, P2

None.

### P3

**P3-1. `ended` is held only for attempts whose `ended_at` and `exit_code` go together.** `spec.md`, LR4 (“`ended` is true exactly when that attempt has an `ended_at`”, tagged frozen); `tests/acceptance/tests/api_stub_log/seeds.rs:123`, `:765`, `:796`, `:804`, `:895`, `:928`; `crates/pero-api/src/tests/stub_log.rs:120`, `:178`; `test-cases.md`, cases 22 to 24. Every ended attempt that a stub of the tests holds has an exit code, every running one has none, and every cut answer is for a running attempt. So `ended` read from `exit_code`, or from `exit_code` or `signal`, or left false in a cut answer without entries, passes every unit test of the stub and all 42 acceptance tests (seeded faults a07, a13, a12). The code is right (`stub/log.rs:331`). A unit case with an attempt that ended by a signal, and a cut answer for an ended attempt, close it.

**P3-2. No test holds that the check of the logs goes on after an attempt without a log.** `spec.md`, LS4, step 8 (“for every attempt of the step …; when the attempt has a log”, “An attempt with a missing log has nothing to check”); `test-cases.md`, cases 4, 5, 7 and 47; `crates/pero-api/src/stub/log.rs:127`. With `break` or `return Ok(())` in the place of `continue`, a refused log behind an attempt that called `without_log` is accepted, and no test fails (seeded faults c21, c22). No seed of a test states a refused log after a missing one in the same run.

**P3-3. “The last one of the attempts whose number is `n`” is tagged frozen and no case can hold it.** `spec.md`, LR3 and FS1; `test-cases.md`, line 22 (“No case gives a stub a run of the list that ends RS10 of 151”, which names attempts whose numbers repeat or do not rise from 1); `crates/pero-api/src/stub/log.rs:315`. The first attempt of a number in the place of the last, and the attempt taken by its place in the list, pass every test (seeded faults a03, a02). The code is right and is the line of the store (`.iter().rev().find(…)`): with repeated numbers, numbers that go back and a first number of 3 the stub answers as `FileStore::read_log` does (below, “The stub against the real read”). Either a unit case states such a run, as unit case 47 states logs that no wrapper writes, or the clause is tagged shown.

**P3-4. The level `Trace` of unit case 48 cannot fail.** `crates/pero-api/src/tests/stub_log.rs:549` to `:557`; `crates/pero-api/src/tests.rs:406`; `test-cases.md`, case 48 (“write no record”); `spec.md`, LG5 and D9. The helper `captured` of the earlier tasks sets the largest level to `Debug`, so a `trace!` record never reaches it, and the assertion for `Level::Trace` holds for any code. The search of the source of case 44 (`tests/stub.rs`, the loop over `trace!(` and the five other macros) holds the statement for `log.rs`, so nothing is unguarded today. The helper is a file that section 10 keeps untouched; the level belongs to a task that may change it.

**P3-5. 5.3 and LU4 say that `source()` “is the `SeedLogError`”; it is the `Box`.** `spec.md`, line 162 and LU4; `docs/open-questions.md`, A13 of this task; `crates/pero-api/src/tests/stub.rs:420` to `:435`. The same sentence of 5.3 refers to 151, 5.4, which says it rightly: a downcast of what `source()` returns names the `Box`. Unit case 45 holds the cause by its text, by its own cause and as the member, and could hold the type with `downcast_ref::<Box<SeedLogError>>()`. Wording for the designer; no code changes. The ruling on A13 is below.

Read and not a finding: the message for an address without a run stands a second time in `stub/log.rs:303`, beside the private `no_run` of `stub/list.rs`, because section 10 keeps `list.rs` untouched, and unit case 46 holds both texts; the module name `log` hides the `log` facade inside `stub/`, which the stub does not call (LG5), so a later task that writes a record there names it `::log`; and every request computes the positions of the whole log (`stub/log.rs:343`), one `u64` for each entry of a log that the test holds in memory already.

## What the main session asked

### 1. The stub against the real read

A scratch program of my own, `target/cr1-158/cmp/` (never committed). For each of 193 seeds it builds the stub, creates the same run in a `FileStore` below a data root under `target/cr1-158/data/`, writes every seeded log as a log file with `LogHeader::encode` and `LogEntry::encode`, and sends the same typed request to `Handle::handle` of the stub and to `FileStore::read_log`. Each call of the stub is polled once and must be ready.

- The seeds: the logs `EMPTY`, `E1` to `E4`, `TXT`, `HELD1`, `HELD2`, `LONG`, `EDGE`, `MANY`, a log that is only the note, with the note first and last, a `continued` entry alone, each for a running and an ended attempt; a log file of zero bytes and of half a header; a missing log, running and ended; `SCAN`, `NEAR`, `PART`, `FULL`, `DRY` and two with a note for the limits 1 to 3; two and three attempts with a missing log in the middle and at the end; 65 lines of 16 384 bytes; 120 random logs; and, in a second round, an attempt that ended by a signal without an exit code, an exit code without an end, and attempts whose numbers repeat, go back or start at 3.
- The requests: no attempt, every number that the step has, 0 and 99; the tail; `after` at the position of every entry and at the end, for a log of up to 1 200 bytes at every number from 0 to three beyond the end and for a longer one at one below and one above every position, at three places inside the dropped middle, at 1 000 beyond the end and at the three largest numbers; no search and 12 search texts, among them the empty one, one of 16 385 bytes, one space and a text with another case; the limit absent and with 6 values, the byte limit absent and with 5 values; a step without a state; typed requests that `validate` refuses (`after` without `attempt`, an empty `search`); and the walks of a follower through the stub and through the store. An address without a run is not in the comparison: the frozen case 33 and two seeded faults hold it.
- **10 998 405 requests compared, 0 differences**: 3 337 530 answered 200, 685 431 `not_found`, 6 975 444 `invalid`. On macOS in two runs (10 740 915 and 257 490), on Linux in one run of all 193 seeds with the same counts.
- The named difference, the cut forward read (LF2, D6): 577 198 answers, 346 536 without an entry and 230 662 with entries. Each is a request with `after` and a search that is not empty, and each equals what the store answers for a run whose log file holds only the entries of the window, `limit() + 1 + RUN_LOG_SLACK` from the start of the read, with `more` true and `next` at the first entry left. No other answer differs from the read of the whole file, so the difference is exactly the named one. The tail is never cut.
- 20 685 walks of a follower, 112 926 answers: each gives every offered entry once and in order, the same entries as the walk through the store, within one answer more than the log has entries.
- Control: with a seeded fault in the stub the program reports differences, for each of the seven that I tried: 2 616 to 86 688 differences each for a03, a07, a13, a12, p05 and s01, and for a02 differences in the seeds with repeated numbers and then a stop, at a walk of an attempt that the faulty stub does not find.

### 2. Seeded faults

135 faults, one at a time, by a driver (`target/cr1-158/mut/run.py`) that puts the file back with `git checkout --` and requires an empty `git status --porcelain` before and after each. Per fault: `cargo test -p pero-api --lib tests::stub`, which is the unit tests of the stub of 154, 156, 151 and of this task, and `cargo test -p pero-acceptance --test api_stub_log`. Two faults did not build and were seeded again in a form that does (n12, a12). The lists of failed tests are in `target/cr1-158/out/mut/results.txt`.

| Group | Seeded | Both suites | Unit only | Acceptance only | Survived | Not built |
| --- | --- | --- | --- | --- | --- | --- |
| Positions (p) | 8 | 5 | 0 | 3 | 0 | 0 |
| `next` and `more` (n) | 12 | 11 | 0 | 0 | 0 | 1 |
| Window, slack, cut (w) | 11 | 7 | 3 | 1 | 0 | 0 |
| Budget (b) | 8 | 5 | 0 | 3 | 0 | 0 |
| Search (s) | 13 | 2 | 1 | 9 | 1 | 0 |
| Tail (t) | 3 | 1 | 0 | 2 | 0 | 0 |
| Step 8 of the seed check (c) | 22 | 7 | 0 | 13 | 2 | 0 |
| Equality and snapshot (e) | 3 | 1 | 0 | 2 | 0 | 0 |
| The log of a seed, missing and empty (l) | 13 | 7 | 0 | 6 | 0 | 0 |
| Messages (g) | 19 | 11 | 8 | 0 | 0 | 0 |
| The attempt and `ended` (a) | 13 | 5 | 0 | 2 | 5 | 1 |
| Order of the checks, caller, address (o) | 4 | 3 | 0 | 1 | 0 | 0 |
| What an entry holds (x) | 6 | 4 | 0 | 2 | 0 | 0 |
| Sum | 135 | 69 | 12 | 44 | 8 | 2 |

Each of the 42 acceptance cases fails for at least 4 of the faults. The faults that the main session named:

- An off-by-one in a position: a line one byte longer fails 5 unit and 34 acceptance tests; the note at its position plus one fails 6 acceptance cases; the note taking room of its own fails unit case 47 and 9 cases.
- In `next`: after a refused entry (unit cases 48 and 50, 9 cases), after a cut (unit case 49, cases 22 to 24), at the end (4 unit, 23 cases), of the tail (3 unit, 26 cases).
- In the limit: `limit + 1` fails unit cases 48 to 50 and 14 cases; `max_bytes + 1` fails cases 9, 11, 17, 20, 21 and 27.
- In the slack: the values 3, 1 and 0 fail unit case 49 and no acceptance case, as FS2 wants; a window one shorter fails unit case 49 and cases 22 to 24, and one longer unit cases 48 and 49 and the same three cases.
- `cut` never: unit cases 48 and 49, cases 22 to 24. `more` true at the end: 4 unit, 24 cases. A window of one entry: 3 unit, 18 cases. A tail cut by the window: case 25.
- A search that ignores the case: case 17 alone. One that joins entries: cases 17, 19, 20 and 27.
- The tail counted from the wrong end: 7 acceptance cases.
- Step 8 skipped in `Stub::new`: unit case 48, cases 4 and 5. In `set_run`: unit case 48, cases 5 and 7. Step 8 before step 6 or 7, in either place: case 5.
- A second note accepted: unit case 48, cases 4 and 5.
- Equality without the log, and an empty log equal to a missing one: case 3. The snapshot without the logs: 4 unit, 38 cases.
- `without_log` as a log with no entry: unit cases 46 and 48, 5 cases. A missing log of an ended attempt read as empty: unit cases 46 and 48, cases 34, 35 and 40.
- A reworded message of 5.6, each of the six: unit case 46 alone, as FS2 wants. A message without the value that a case names: unit case 46 and 1 to 11 acceptance cases each. A message with the search text or the text of an entry: unit case 46 and case 40.
- An answer beyond the `LogBudget`: the refused entry taken (unit case 50 and 9 cases; in the tail 8 cases), `max_bytes` ignored (6 cases), `limit` ignored (3 unit, 15 cases), the largest limits for every request (3 unit, 17 cases).
- The empty search (LW1): one that finds nothing fails unit case 50 alone, as the developer said. Without the filter of `stub/log.rs:346` nothing fails, and nothing can: `str::contains("")` is true, the mutant is the same program.

Survived, 8: the equivalent one above, and seven that are the findings P3-1 (a07, a13, a12), P3-2 (c21, c22) and P3-3 (a02, a03).

### 3. Statement by statement

Read against 5.1 to 5.8 and the table of section 9. Each family holds, by reading and by the two runs above:

- 5.1, 5.2, LS1 to LS3, LS7: the five functions of `AttemptSeed`, the log beside the `Attempt`, `Some` of no entry after `new`, a missing log that starts anew with the next entry; the derived equality and the snapshot take the log in; `LogLine` and `LogGap` are built in the three functions only.
- 5.3, LS4 to LS6, LU5: step 8 in the order of LS4, after step 7 of every run in `Stub::new` and after steps 6 and 7 in `set_run`, before the state changes; `encode`, then the second note, then the end summed in a `u128` against `u64::MAX − 1`. `SeedError` has 112 bytes and `SeedLogError` 64, measured on macOS and asserted by unit case 45 on Linux too.
- LP1, LP2: the positions are those of the file that `LogMap` reads; a position inside the dropped middle starts at the note; inside a line and beyond the end is `invalid`.
- LG1 to LG7, LC1 to LC3: fourteen commands; `admit` first and the one `await`; the lock taken once after it; no clock, no record, no file, no `validate`, nothing of `pero-state`.
- LR1 to LR6, 5.7: the run, the step, the attempt, the log, then the position; the missing log of an ended attempt is `not_found` before the position is looked at; the log with no entry is 200.
- LT1, LT2, LF1 to LF5, LQ1 to LQ3, LE1, LX1, LW1: one `LogBudget::of(&request)`; the tail never cut; the window of `limit() + 1 + RUN_LOG_SLACK` examined entries with its three ends; the note always offered; `str::contains` on the text of one entry; entries given back as stated.
- 5.6: the five messages as written, lower case, no full stop, each value once, never the search text or the text of an entry; “has ended and has no log” for the missing log (013, design review 2, finding 22).
- The notes carried: 013, section 11 and 015, section 10 are the logs `TXT`, `E3`, `E4`, `LONG`, `HELD1` and `HELD2` of the frozen cases; 021, note 151.5 is the cut read; 112, N2, N3, N6 and N7 are the budget, the codes, no wait and the reused step; 112, A8 is the bound of the end; 150, section 12 and A11: `run_log` never waits, every one of the 10 998 405 calls was ready at its first poll, and following is the repeat of the read from `next`.

### 4. Section 10 and the command checks

- Case 52: `scripts/check.sh` at `56fd9bf`, exit 0, “all checks passed”, 3 376 tests in 68 result lines, none failed, none ignored.
- Case 53: under `tests/acceptance` the branch names only the 16 files of `api_stub_log/`; `git diff --exit-code 7fefc5a HEAD -- tests/acceptance/` is empty; the list of untouched paths prints nothing; `tests.rs` gains `mod stub_log;` and loses no line; no manifest and no `Cargo.lock` changed, so no dependency was added.
- Case 54: `stub::` in no line of `crates/pero/src`, `server/`, `client.rs` or `cli.rs`; `pero-state` not in the manifest of the crate; `pero_state` in one comment line of `stub/change.rs` and in no line of code; both controls find lines. After `cargo build -p pero`, `nm target/debug/pero` has 0 symbols with `pero_api4stub` and 816 with `pero_api6server`.
- Case 55: none of the three texts of `pero-access` in `stub/`, status 1; the control finds 5 lines.
- Case 56: `validate(` in no file of `stub/`; none of the four texts of 5.6 in the acceptance target, 10 lines in `crates/pero-api/src/`; `RUN_LOG_SLACK` in 7 files of the target and beside no number; each of the six files of `stub/` once in an `include_str!` of `tests/stub.rs`.

### 5. The other targets

Within the check: `api_stub` 59, `api_stub_apply` 38, `api_stub_runs` 40, `dashboard_ui` 49, `api_server` 48 and `api_stub_log` 42 passed, none of their files changed.

### 6. Code rules

No `unwrap`, `expect`, `panic`, `todo`, `unsafe`, `cfg(target_os)`, printing, system time, thread, process, file or environment in `stub/log.rs`, `stub/mod.rs` or `stub/runs.rs`. `SeedLogError` is a `thiserror` enum with the failing values in its fields and the cause of `Entry` under `#[source]`; its messages start in lower case, end without a full stop and hold numbers and names only. The stub defines no request type; `RunLogRequest` is the type of the contracts. An answer is bounded by the budget; a forward read examines at most the window; a tail with a search walks the whole log, as the store does.

FS3: the code and the frozen tests follow the rule and not its narrower clause. Each message of 5.6 holds the run id, the step key, the attempt number and the position once (`stub/log.rs:303` to `:356`), and the cases look for values that share digits with the run id or the attempt number, such as 46 and 18446744073709551615: a message without the position fails 11 acceptance cases, and one without the step key or the run id fails 1 to 4 each.

## The ruling on A13

The assumption stands. `source()` of `SeedError::RunLog` gives the `Box<SeedLogError>`; measured: `downcast_ref::<SeedLogError>()` of it is `None`, `downcast_ref::<Box<SeedLogError>>()` is `Some`, its text is the text of the `SeedLogError`, its own `source()` is the `LogEncodeError`, and the chain has three levels, none of them twice.

- The specification writes the member itself, `#[source] source: Box<SeedLogError>` (5.3), and says that a reader gets “what 151, 5.4 says of `RunCopy`”. 151, 5.4 says in plain words that a downcast of what `source()` returns names the `Box` and that a caller who wants the value reads the member.
- `CLAUDE.md`, “Errors”: the error is typed, the failing values are in the fields, the cause is kept as `#[source]`, and the public signature has no `Box<dyn Error>`. A `Box` of a typed error keeps each of these.
- The frozen tests compare the source by its text and never downcast it; they downcast only the `LogEncodeError` below it, which works. 303 serves `run_log` from the state store and does not use `SeedError`. A test of a client that wants the cause matches the variant and reads `**source`, as the frozen cases do.

What is loose is the sentence of 5.3 and of LU4, which is finding P3-5.

## What ran

On macOS, in the task worktree:

- `scripts/check.sh` at `56fd9bf`, green, once, before any fault was seeded.
- The unit tests of `pero-api` (91) and `api_stub_log` (42), before the seeded faults and again after the last one, with the tree equal to `HEAD`.
- The comparison with the real read, in two runs, and its control with seven faults.
- The 135 seeded faults.
- The command checks 53 to 56, the build of `pero` and `nm`.
- A scratch program for A13 and the two sizes.

On Linux, in a container of `ubuntu:26.04` on `aarch64` with rustc 1.101.0, the worktree mounted read-only, the tests as an ordinary user with the temporary folder on a `tmpfs`:

- The unit tests of `pero-api`: 91 passed. It is the first run of this code on Linux; the two sizes of unit case 45 hold there.
- `api_stub_log`: 42 passed.
- The comparison with the real read, all 193 seeds: 10 998 405 compared, 0 differences, the same 577 198 cut answers.

## What did not run

- `scripts/check.sh` as a whole on Linux, the other acceptance targets on Linux, and anything on `x86_64`: the check of GitHub does that at the publish.
- `scripts/check.sh` a second time after the seeded faults: `git status --porcelain` and `git diff HEAD` are empty, and the two suites of the task were run again.
- The seeded faults against the other targets of the stub (`api_stub`, `api_stub_apply`, `api_stub_runs`, `dashboard_ui`): each fault ran the unit tests `tests::stub*` and `api_stub_log` only.
- The integration tests of step 5.

## Leftovers

Nothing in the source tree: `git status --porcelain` showed only this file and `notes.md` before the commit. Nothing was deleted with `rm`, and `cargo clean` was not run. Listed in `notes.md` too:

- `target/cr1-158/` in this worktree, 459 MB, ignored by git: the comparison program (`cmp/`), its build (`cmp-target/`, 315 MB), 36 data roots of its runs (`data/`, 140 MB), the driver of the seeded faults and the control (`mut/`), the outputs (`out/`) and the outputs of the Linux run (`linux/`).
- The Docker volume `pero-linux-target-158`, 2.2 GB, the build of the Linux run. No container of mine is left.
