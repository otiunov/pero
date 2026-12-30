# 158-api-stub-run-log: notes

## Design 1

Written: `spec.md`, `test-cases.md`, this file, and the section `## 158-api-stub-run-log` of `docs/open-questions.md` with the assumptions A1 to A12. Base: main at 462ada2. No production code and no test was written. `scripts/check.sh` was not run: the design changes no code.

### The decisions in short

- The log of an attempt is part of the seed: `AttemptSeed::line`, `continued`, `gap`, `without_log` and `log` (`spec.md`, 5.2). An attempt has a log with no entry by default, so every seed of 151 is answered 200.
- The check of a seed gets step 8: what `LogEntry::encode` refuses, a second note, and an end beyond `u64::MAX − 1`. A refused log is `SeedError::RunLog` with a boxed `SeedLogError` (5.3).
- `run_log` of the stub is the read of 112 in memory, with the positions of 015, F2. The stub calls no function of `pero-state`.
- The cut forward read of note 151.5 of 021 is a window of `limit() + 1 + RUN_LOG_SLACK` entries, with the public constant 2. Only a search is ever cut, and a tail never.
- Following: a test calls `Stub::set_run` with a later version of the log, and `run_log` never waits. No test sleeps and none needs a runtime, except the two cases on a socket.
- The acceptance tests are a new target, `tests/acceptance/tests/api_stub_log/`. No frozen line of 154, 156 or 151 changes (`spec.md`, section 10).
- No split and no contracts task. The estimate is about 450 lines of product code, 600 of unit tests and 4 000 of acceptance tests; design 2 corrected the last number to 4 500 to 5 000.

### What the prototype showed

A scratch crate, `target/design1-158/proto/` (not committed), held a model of `spec.md`, section 6 and ran against the merged crates. Two runs, exit status 0, nothing on standard error, every assertion passed.

- **The model against the store.** The model without its window and `pero_state::FileStore::read_log` over the file with the same entries gave the same result for 681 120 reads: the logs `E1` to `E4`, `TXT`, `LONG`, `HELD1`, `HELD2`, `NOTE_ONLY`, `NOTE_FIRST`, `NOTE_LAST`, a log with no entry and a missing log; attempts that have ended and that have not; every `after` from 0 to the end plus 3 for the small logs; nine search texts, four limits and five values of `max_bytes`.
- **Positions.** The positions of every log of `test-cases.md`, section “Seeds” equal those that `LogMap` gives for the file of the same entries.
- **The window.** 1 680 walks with the window for the slack 0, 1, 2, 3, 5 and 32: each gave the entries of one read without a window, every answer with `more` moved on, and a walk took at most one answer more than the log has entries. The formulas of the logs `SCAN`, `NEAR`, `PART`, `FULL` and `DRY` held for the limits 1, 2, 3 and 200. No read without a search was cut, and no tail.
- **The check of a log.** The rows of case 4 and the order of case 5: a line feed gives `LineFeed { index: 3 }`, 16 385 bytes `TextTooLong { len: 16385 }` and 16 384 bytes are accepted; `gap(…, 0, 2)` and `gap(…, 86, 0)` give `EmptyGap`; a second note gives `SecondNote`, and an empty second note the error of `encode` first; an end of `u64::MAX` or beyond gives `End`, and an end of `u64::MAX − 1` is accepted.
- **Sizes**, printed by a run on macOS: `SeedError` of the crate today 112 bytes; with `RunLog` as in 5.3 still 112, the variant itself 80; with the cause as a member, without the `Box`, 136. `SeedLogError` 64, `StepKey` 24, `LogEncodeError` 24, `LogEntry` 40.
- **Requests.** Every body that cases 35 and 37 call refused is refused by `decode_request::<RunLogRequest>` with the status 400, and every body that they say reads does read: among them `"after":null`, which reads as no `after`, the search `" "`, `"attempt":0`, the step `"on_failure"` and the `limit` 4294967295. The one body that was not run is `{…,"attempt":1,"after":"0","search":""}`, which `validate` refuses for its empty search like the body without `after`.
- **Seeds.** `YL` has 270 bytes and the hash that `test-cases.md` gives, and `pero_workflow::parse` reads it. `USERS`, `one(A)`, `STEPS`, `SIX` and `WF`, built without the functions of this task, are accepted by the stub of today; `run_show` answers 200 for their runs; `workflow_resume` of `team` and `workflow_delete` of `sandbox` by `carol` answer 200 and the runs stay shown; `run_log` answers 503 today.
- **The answers.** Every answer of cases 8 to 34 is what the model printed, except these, which follow from the same rules by arithmetic and were not printed: `max_bytes 214` and `213` of case 9; `after 96` of case 10; `max_bytes 90` and `89` and `after 214` with a search of case 17; `after 34000` of case 21; and the answers of cases 29 to 32, whose logs have one or two lines.

### Not verified by a run

- `UNREAD` is the text that 151 uses for a copy that does not read; its frozen case 9 holds that `pero_workflow::parse` refuses it.
- The seeds `RETRY` (case 6) and the run with two steps of case 5, point 4 were written after the last run of the prototype. Both hold only what 151, RS10 accepts.
- The sizes were printed on macOS only. Unit case 59 of 151 holds the bound of 128 on Linux through the check on GitHub.

### For the next sessions

- **Design reviewer.** `spec.md`, section 10 says how the frozen lines were checked. The numbers of `test-cases.md` come from the prototype, whose source is `target/design1-158/proto/src/main.rs` in this worktree as long as nobody clears it.
- **Acceptance test author.** The target is new; `tests/acceptance/tests/api_stub_runs/` shows the helpers (`call`, `route`, `Served`) to write again here, not to share by `#[path]`. Every position of an answer is a number of `test-cases.md`; the logs of cases 21 to 25 give formulas. `RUN_LOG_SLACK` is named and never written as a number.
- **Developer.** `StepSeed` keeps `Vec<Attempt>` today; it has to keep the log of each attempt beside it (LS3). Unit case 59 of 151 fails when `SeedLogError` is put into `RunLog` without the `Box`.

### Proposed tasks

None: no split and no contracts task. The cut read rests on assumption A1 of 112 (one read of the store is bounded, so a read with `after` may be cut), which the person closed on 2026-12-30 to stand as designed and built: nothing waits for an answer.

### Leftovers

Scratch files of this session, all under `target/design1-158/` in this worktree, which git ignores. Nothing was deleted with `rm`. The build output of the prototype (645 MiB) was cleared with `cargo clean`; what is left has 844 KiB and goes with the worktree:

- `target/design1-158/board.md`, `board.err`: a copy of the board that the session read.
- `target/design1-158/proto/`: `Cargo.toml`, `Cargo.lock`, `src/main.rs`.
- `target/design1-158/out/`: the logs of the three builds, the output of the two runs, and a few small files of searches and of `cargo clean`.
- `target/design1-158/scripts/`: the scripts that edited and checked the two documents.

## Design 2

Answers design review 1 (`design-review-1.md`, at 32a8a1a): one P2 and nine P3. The branch is still on main 462ada2; main is at a3b1d79 and was not merged in. Changed: `spec.md`, `test-cases.md`, this file, and the wording of three entries of the section in `docs/open-questions.md`. No decision, no signature and no message changed. One statement is worded anew, LS5 (P3-4), and one rule of the acceptance cases is sharper, FS3 (P3-5).

### The findings, one by one

| Finding | What was done | Where |
| --- | --- | --- |
| P2-1, case 54 cannot pass | The case is written anew. The search of `Cargo.toml` stays. The search of `src` now leaves comment lines out: `grep -rn "pero_state" crates/pero-api/src \| grep -v "^[^:]*:[0-9]*:[[:space:]]*//"` prints no line. Two controls with `pero-access` and `pero_access` show that the paths exist and that the filter keeps lines of code. A build that calls the state store fails both searches. Run on the tree of today: see “What was run” | `test-cases.md`, case 54 |
| P3-1, LR3: `reused_from` is not followed | Taken. A seed `REUSE`, in which the run that `RR` reuses `fetch` from has a log for that step; `run_log` of `fetch` of `RR` is still `not_found` | `test-cases.md`, “Seeds” and case 31 |
| P3-1, LX1 and LR4: requests of a run | Taken. A seed `REQ`, the run of `one(E2(A))` with a cancel request; two answers, the same as without the request | `test-cases.md`, “Seeds” and case 38; LR4 in its header and in the table of statements |
| P3-1, LS5: a log of a command of a notification | Taken, as a unit case | `test-cases.md`, case 47 |
| P3-2, A1 of 112 is closed | Reworded in the four places and in D6 and A6 of `spec.md`: the person closed it on 2026-12-30 to stand as designed and built, and A6 waits for nothing | `spec.md`, D6, section 12 (the main session) and section 13; `docs/open-questions.md`, the first paragraph and A6; this file, “Proposed tasks” |
| P3-3, the times of the notes | Said: `g3` and `g4` carry the times of 015, and 123, CD11 would give 05.000 and 06.000. The fixtures are not changed, so no expected answer changes | `spec.md`, section 12 (121, 123) and section 7; `test-cases.md`, “Seeds” |
| P3-3, `HELD1` and `HELD2` | Said: a log that 015 allows and that today’s wrapper does not write (121, D4 and V4); the shape that it writes is the first entry of `LONG`. The note for 152 and 153 says which of the two a client meets today. The same is said of `e5` after `e4` in the examples of 015. The sentence about a mask is gone | `spec.md`, section 12 (152 and 153; 121, 123) and section 7; `test-cases.md`, “Safety and waiting” and “Seeds” |
| P3-3, the cut | Said: the store cuts no read of a log that the wrapper of 123 wrote (123, CV8); the stub cuts because 013, B15 allows it and note 151.5 of 021 asks for it | `spec.md`, section 12 (303; 152 and 153); `docs/open-questions.md`, A6 |
| P3-4, the list that ends LS5 | Worded as the logs that a later task may refuse, and no longer as “what no wrapper would write”. Two of its four items are taken out and put under the promise of 5.8, because a wrapper can write them when the wall clock steps back and 015, L16 says that the times of a file are not sorted: a line earlier than the line before it, and an entry earlier than the start of its attempt. The list keeps the two kinds that no writer that keeps 015 produces. LS5 now also says that the promise is wider than what a wrapper writes, with `EDGE` and `HELD2` as its examples | `spec.md`, LS5 and A4; `test-cases.md`, the rule on the list and case 47; `docs/open-questions.md`, A4 |
| P3-5, “invalid naming `v`” | Taken. FS3 asks for a value that stands nowhere else in the message. `after 1` is `after 5` in cases 10 and 34, and `after 7` is `after 5` in case 41 | `spec.md`, FS3; `test-cases.md`, “Conventions”, cases 10, 34, 41 and 58 |
| P3-6, the rule leaves out case 13 | Taken: the rule names it | `test-cases.md`, “What an acceptance case may check” |
| P3-7, the backlog of 151 | Finding 1 of code review 1 of 151 is taken: one more call of `set_run`, with a run that has the faults of step 6 and of step 7, expected as `NoSpace`. Finding 2 is not taken and is passed to 159, with the reason | `test-cases.md`, case 5, point 7; `spec.md`, section 12 (the main session; 159) |
| P3-8, the estimate | Corrected to 4 500 to 5 000 lines of acceptance tests: the size of 151 as it was merged. The ruling on the split stays | `spec.md`, D17 and section 11 |
| P3-9, a fourth frozen target | Named: `dashboard_ui` of 160, with what it asks of the stub and why no line of it changes. Case 61 runs it | `spec.md`, section 2, D18, section 10 and section 12; `test-cases.md`, case 61 |

Why finding 2 of code review 1 of 151 stays for 159: it is about `RunSeed::rerun`, `RunSeed::ended_at` and the status of a step, which this task does not touch and which the commands of 159 write; and its fix is in unit case 44 of 151, in `crates/pero-api/src/tests/stub_runs.rs`, a file that this task does not change (`spec.md`, section 10; case 53).

### The cases that changed

No case was added or removed: 42 A, 9 U, 5 C, 4 R, 1 I, as before.

Expected answers that design review 1 confirmed and that are replaced, each because P3-5 asks for another position:

- Case 10: the position 1 in the row of the positions that are refused is 5. `after 5` → invalid naming `5`: 5 lies inside `e1`, which has the positions 0 to 44 (LP2).
- Case 34, two rows, for `one(A)` and for `one_done(A)`: `after 1` is `after 5` → invalid naming `5`: a log with no entry has the one position 0 (LR6).
- Case 41: `plog(RS, fetch; attempt 1, after 7)` is `after 5` → invalid naming `5`: 5 lies inside `s1`, the one entry of that log, which has 41 bytes.

Expected answers that are new; none came from a run, each follows from the statement named:

- Case 5, point 7: `stub.set_run(RunSeed::new(&addr(ghost, portal-export, RZ.run_id), 1, UNREAD, Queued, DAY))` → `NoSpace` with `ghost` (151, RV2 with RS9; LS6). “Unchanged after the three” is “after the four”.
- Case 31, with `REUSE`: `log(alice, RO, fetch)` → all of `E1`, ended (the run of case 8); `log(alice, RR, fetch)` and `log(alice, RR, fetch; attempt 1)` → not found naming `fetch` (LR3).
- Case 38, with `REQ`: `log(alice, RO, fetch)` → all of `E2`, and `log(alice, RO, fetch; attempt 1, after 97, limit 2)` → `[e3@97, e4@131]`, next 176, more: the answers of cases 8 and 11 (LR4, LX1).

Other cases whose text changed, without an expected answer of an acceptance case:

- Case 47 (U): the two logs with times that go back or lie before the start of the attempt are now under the promise of 5.8; a log of `notify_failed.0` is added; the two kinds of the list of LS5 stay.
- Case 54 (C): P2-1.
- Case 58 (R): one clause, that a value which a test looks for in a message stands nowhere else in it.
- Case 61 (I): `--test dashboard_ui` is run too.

Every other expected answer stands as design review 1 confirmed it. No entry, no log and no seed of design 1 changed: `STEPS`, `SIX`, `WF` and `ORD` are as they were, and `REUSE` and `REQ` are new seeds beside them.

### What was run

- The filter of case 54 on five sample lines: it takes out a doc comment, an indented comment and a comment after a tab, and keeps a `use pero_state::…` line and a line of code with a comment at its end.
- The searches of case 54 on the tree of this branch: `grep -n "pero-state\|pero_state" crates/pero-api/Cargo.toml` prints nothing, status 1; `grep -rn "pero_state" crates/pero-api/src` prints the one line of `stub/change.rs`, and with the filter of the case nothing; `grep -c "pero-access" crates/pero-api/Cargo.toml` prints 1; the search of `pero_access` with the same filter prints lines of code (`stub/mod.rs:39`, `stub/list.rs:12` among them).
- Which acceptance targets name the stub, on this branch and at a3b1d79: files of `api_stub`, `api_stub_apply`, `api_stub_runs` and `dashboard_ui`, and of no other. Main at a3b1d79 changes no file of `crates/pero-api`.
- The search of `spec.md`, section 10 over `tests/acceptance/tests/dashboard_ui`: lines about the status 503 and the code `unavailable` of `pero ui` and of a daemon of the test, and no line about `run_log` or `SeedError`.
- The check of the two documents against each other: 61 cases, numbered once each; every statement of `spec.md`, sections 6 and 8 has a row in the table of statements, and every statement that a case names in its header has that case in its row; the assumptions A1 to A12 stand in both places.
- No prototype was built. No answer of the model changed, and the new expected answers are those listed above.

### Not verified by a run

- `REUSE` and `REQ` were given to no stub. They hold only what 151, RS10 promises to accept: one more run at an address of its own, and a request in a run of any status.
- The copy with a `notify` block of unit case 47 was not parsed; the block is written as the concept writes it, and the case is the developer’s.

### Leftovers

Under `target/design2-158/` in this worktree, which git ignores; nothing was deleted with `rm`, nothing was built, and nothing was written outside the worktree:

- `target/design2-158/scripts/`: the scripts that edited and checked the documents.
- `target/design2-158/out/`: the text of this section before it was appended, and the five sample lines for the filter of case 54.

`target/design1-158/` and `target/dr1-158/` were read and not touched.
