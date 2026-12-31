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

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` as design review 2 approved them, without reading `crates/pero-api/src/stub/`. The branch was first updated with main `a3b1d79` (merge commit `0e8c7b3`, no conflict).

### Files

All new, in the target `tests/acceptance/tests/api_stub_log/` (D14). No file under `tests/acceptance/` that exists on main is changed, and no manifest: Cargo finds the target by its folder, and it needs no dependency that `tests/acceptance/Cargo.toml` does not have.

- `main.rs`: the modules, and the rules of the target (FS1 to FS4, safety and waiting).
- `values.rs`: the texts of `test-cases.md`, “Values”: `YL`, the JSON of the entries, the bodies `X_E1` and `X_NONE`. Written by a script from the document, not typed.
- `support.rs`: the users, the requests (`Members`, `log_body`), the calls (`Started`, `log`, `rows`, `follow`), the holds of every answer (the statuses of 5.7 and LT2), the expected answers (`Expected`, `Outcome`), `form` and the two “naming” assertions of FS3, the refused seed (`refused_log`).
- `seeds.rs`: the entries, the logs with their positions and the seeds of `test-cases.md`, “Seeds”.
- Twelve files with the tests, one test per case:

| File | Tests |
| --- | --- |
| `builders.rs` | `case_01_the_three_functions_add_the_entries_in_the_order_of_the_calls`, `case_02_without_log_leaves_nothing_where_the_log_would_be`, `case_03_equality_takes_the_log_in` |
| `seed.rs` | `case_04_a_log_that_cannot_be_the_log_of_a_step_is_refused`, `case_05_the_check_of_a_log_comes_last_and_goes_in_the_order_of_the_seed`, `case_06_the_check_refuses_no_other_log` |
| `value.rs` | `case_07_set_run_puts_a_log_in_place_and_the_snapshot_holds_it` |
| `answer.rs` | `case_08_the_tail_holds_the_entries_with_their_positions_and_the_end`, `case_09_a_tail_takes_entries_from_the_end_within_the_limits`, `case_10_a_forward_read_starts_at_a_position_of_the_log_and_at_no_other`, `case_11_a_forward_read_ends_at_the_entry_that_a_limit_refuses`, `case_12_the_note_stands_at_the_position_of_the_first_dropped_entry`, `case_13_the_positions_are_those_of_the_file_with_the_same_entries`, `case_14_the_note_at_an_end_of_a_log`, `case_15_the_largest_log_keeps_its_positions_as_whole_numbers`, `case_16_the_text_of_an_entry_is_returned_byte_for_byte` |
| `search.rs` | `case_17_a_search_finds_the_lines_whose_text_holds_the_bytes`, `case_18_a_search_text_of_one_space_is_a_search_like_any_other`, `case_19_the_note_is_offered_whenever_a_search_comes_to_it` |
| `limits.rs` | `case_20_a_long_line_comes_in_entries_that_continue_each_other`, `case_21_an_answer_keeps_the_limits_of_the_contract` |
| `cut.rs` | `case_22_a_cut_answer_can_hold_no_entry_and_ask_to_read_on`, `case_23_a_cut_answer_can_hold_entries_and_a_next_that_is_not_right_after_them`, `case_24_nothing_may_follow_a_cut_and_a_log_of_the_size_of_the_window_is_not_cut`, `case_25_a_read_without_a_search_and_a_tail_are_never_cut` |
| `follow.rs` | `case_26_a_follower_gets_every_line_once_while_the_middle_is_dropped_twice`, `case_27_a_walk_gives_every_entry_once_and_in_order`, `case_28_a_line_stays_cut_short_until_its_stream_goes_on` |
| `attempts.rs` | `case_29_the_attempt_is_the_one_that_the_request_names_or_the_latest`, `case_30_a_new_attempt_beside_a_follower_of_the_first`, `case_31_a_step_without_a_state_or_without_the_attempt_is_not_found`, `case_32_the_command_of_a_hook_has_a_log_like_a_step`, `case_33_an_address_without_a_run_is_not_found`, `case_34_a_log_with_no_entry_and_a_missing_log` |
| `callers.rs` | `case_35_a_request_with_two_faults_is_answered_for_the_first`, `case_36_the_caller_and_the_space_are_decided_by_the_access_map`, `case_37_a_body_that_is_no_request_is_refused_before_the_caller_is_looked_at` |
| `codes.rs` | `case_38_the_command_answers_alike_whatever_the_run_and_its_workflow_are`, `case_39_the_command_is_read_only_and_a_log_changes_no_other_answer`, `case_40_no_message_holds_the_search_text_or_the_text_of_an_entry` |
| `socket.rs` | `case_41_the_command_answers_the_peer_of_the_connection_on_the_socket`, `case_42_a_log_that_the_test_lets_grow_is_followed_on_the_socket` |

42 tests, one for each case of kind A, 1 to 42, and the number of the case is in the name. 4 944 lines. No test is ignored, none sleeps, reads the system time or sets a time limit; the two tests on a socket use the harness (`Sandbox`, `Served`, `http_request`) and its watchdog.

### The names that the developer must provide

`cargo check -p pero-acceptance --test api_stub_log` on this branch fails with 59 errors, and every one of them is one of these missing names (`target/acc-158/out/real-check.txt`); nothing else stops the target from compiling. All in `pero_api::stub`, as `spec.md`, 5.1 to 5.4 gives them:

- `pub const RUN_LOG_SLACK: u32` (the tests read it and never write its value).
- `AttemptSeed::line(self, at: Timestamp, stream: LogStream, text: impl Into<String>) -> AttemptSeed`
- `AttemptSeed::continued(self, at: Timestamp, stream: LogStream, text: impl Into<String>) -> AttemptSeed`
- `AttemptSeed::gap(self, at: Timestamp, bytes: u64, lines: u64) -> AttemptSeed`
- `AttemptSeed::without_log(self) -> AttemptSeed`
- `AttemptSeed::log(&self) -> Option<&[LogEntry]>`
- `SeedError::RunLog { space, workflow, run_id, source: Box<SeedLogError> }`, with `std::error::Error::source()` present.
- `pub enum SeedLogError { Entry { step: StepKey, attempt: u32, index: usize, source: LogEncodeError }, SecondNote { step: StepKey, attempt: u32, index: usize }, End { step: StepKey, attempt: u32 } }`: `Clone + Debug + PartialEq + Eq + std::error::Error`, with `source()` present for `Entry`, where it downcasts to `LogEncodeError`, and absent for the two others.

And the behaviour, which a compiler does not ask for: `run_log` served by the stub through `Commands` and on the socket (section 6); step 8 of the check of a seed in `Stub::new` and in `set_run` (LS4, LS6); the equality of `AttemptSeed`, `StepSeed`, `RunSeed` and `Seed` taking the log in (LS3); and the snapshot holding the logs (LS7). The tests use the names of 154, 156 and 151 as they are on main.

### What was verified, and how

The stub of this task does not exist, so the tests were run against a throwaway model: a scratch workspace under `target/acc-158/ws/`, never committed, whose crate is named `pero-api`, gives the real crate back and puts wrapper types over the real stub that hold the logs and implement 5.1 to 5.4, step 8 of LS4 and section 6. The caller, the space and the run are checked by the real `run_show`, so the texts and the order of those three checks are the ones of main.

- The 42 tests against the model: 42 passed, 0 failed, 0 ignored, three runs in a row with the same list of tests.
- The same with `RUN_LOG_SLACK` set to 5 in the model: 42 passed. The cases 22 to 25 follow the constant, and no other case depends on it.
- 47 faults put into the model one at a time, each built and run (`target/acc-158/out/mut/`, `mutate-1.txt` to `mutate-3.txt`). 46 are noticed by at least one test: a tail cut by the window; the window one entry longer, one shorter, counted in offered entries only; a search that ignores the case; the note not offered to a search; the position after the note counted by the bytes of the note itself, in the read and in the end of the check; `ended` never said, in a tail and in a forward read, or not said in a cut answer; the missing log of an ended attempt read as empty, and of a running attempt not found; the second note looked for before `encode`; the bound of the end at `u64::MAX` and at `u64::MAX − 2`; a refused `set_run` that has put the run in place; equality without the log; the first attempt for a request that names none; the search text in a message; the steps, the attempts and the runs checked backwards; a wrong `next` of a cut; `max_bytes` ignored; `more` in a tail; `without_log` that keeps the log; `continued` that does not continue; a trimmed text; a position inside the dropped part refused, or read past the note; a position inside an entry or beyond the end accepted; step 8 before steps 6 and 7, in `new` and in `set_run`; an entry that a limit refuses dropped, or `next` at the end after it; a tail that does not search; the index of a refused entry one too far; `set_run` that keeps the old log; no log for the command of a hook; the note outside the limits of a tail; the attempt looked up by its place; and a position looked at before the missing log, before the attempt and before the state of the step.
- The one fault that no test notices is “an empty search finds nothing” through `Handle::handle`: LW1 is tagged *shown*, an empty search through `Commands` is `bad_request` (case 18 holds that), and the statement is the developer’s unit case, not an acceptance case (FS1).
- `values.rs` against the document: the script checks the 270 bytes and the hash of `YL`, the 455 bytes of `X_E1`, the 64 bytes of `X_NONE`, and that every JSON text reads.
- `cargo fmt --all -- --check` in the worktree: clean. `cargo clippy -p pero-acceptance --test api_stub_log -- -D warnings` in the scratch workspace, with `CLIPPY_CONF_DIR` set to the worktree so that `clippy.toml` applies: no warning. A probe file showed that the setting is honoured.
- Check 56 over the target: the search for the four texts of 5.6 prints nothing; `RUN_LOG_SLACK` is named in seven files and compared with no number; no `#[path]`, no `#[ignore]`, no sleep and no time limit.

No expected answer of `test-cases.md` disagreed with the model.

### Not verified

- Nothing ran against the real stub. A fault that the model and the tests share, both written from the same reading of the specification, would not show; the expected values themselves are those that the two design reviews checked against their own models.
- `cargo clippy` in the real workspace, which cannot compile the target yet: the lints of the acceptance crate were run through the scratch workspace only.
- Linux: everything ran on macOS.
- What the model does not hold: the sizes of LU5, `clippy::result_large_err`, and the variants of `SeedError` other than `NoSpace`, `RunCopy` and `RunLog`, which the tests do not name.

### For the designer

Nothing. No flaw was found in `spec.md` or `test-cases.md`, and no frozen test of 154, 156, 151 or 160 needs a change.

### Leftovers

Under `target/acc-158/` in this worktree, which git ignores, 1.8 MB; nothing was deleted with `rm`, and the build output of the scratch workspace was removed with `cargo clean`:

- `target/acc-158/scripts/`: `values.py`, which wrote `values.rs`, and `mutate.py`.
- `target/acc-158/ws/`: the scratch workspace with the model (`model-api/src/stub.rs` and its copy `stub.rs.orig`) and the copy of the manifest of the acceptance crate.
- `target/acc-158/out/`: the output of the builds and the runs.

`target/design1-158/`, `target/design2-158/`, `target/dr1-158/` and `target/dr2-158/` were not touched.

## Development 1

Development, iteration 1, from the head `7fefc5a` (the frozen acceptance tests). No code review and no integration report exists yet, so no finding was to close.

### What was built, and where

- `crates/pero-api/src/stub/runs.rs`: `AttemptSeed` holds its log beside the `Attempt` (a private `Option<Vec<LogEntry>>`, `Some` of no entry after `new`); `line`, `continued`, `gap`, `without_log` and `log` (5.2, LS1, LS2). `LogLine` and `LogGap` are built in the three functions that add an entry and nowhere else. `StepSeed` keeps `Vec<AttemptSeed>` in the place of `Vec<Attempt>`, so the derived equality of the three builders and of `Seed` takes the log in (LS3) and the snapshot holds it (LS7); `StepSeed::state` gives the attempts without their logs, as before. Three accessors for the sibling module, all `pub(super)`.
- `crates/pero-api/src/stub/log.rs` (new, 370 lines): `SeedLogError` (5.3); `check_logs`, step 8 for one run (LS4); the positions of 015, F2 (LP1, LP2); the tail (LT1), the forward read with its window of `limit() + 1 + RUN_LOG_SLACK` examined entries (LF2), the search (LQ1, LQ2); and `Handle<RunLogRequest>` with the checks in the order of 5.7 and the messages of 5.6.
- `crates/pero-api/src/stub/mod.rs`: `RUN_LOG_SLACK`; `SeedError::RunLog` with the boxed cause; step 8 as a pass of its own after step 7 in `Seed::check_runs`, so a failure of step 6 or 7 of any run comes first; `set_run` makes the steps 6, 7 and 8 before it changes the state (LS6); `RunLogRequest` is out of `not_served!`; the `mod` and `pub use` lines; the doc comment of the module, which names the fourteen commands.
- `crates/pero-api/src/lib.rs`: the doc comment of the crate only.
- `crates/pero-api/src/tests/stub.rs`: cases 43 (the lists hold five and fourteen commands, and the run of `with_a_run` has a step with one attempt), 44 (`log.rs` in the list of files; it names neither the clock nor a macro of the `log` facade) and 45 (`RunLog` in the table of the messages, and a test of its own for `SeedLogError`).
- `crates/pero-api/src/tests/stub_log.rs` (new) with its `mod` line in `tests.rs`: cases 46 to 51, one test each.

The command calls nothing but the contracts and `pero_access::admit`: no clock, no `log` facade, no file, no `validate`, no function of `pero-state`. It has one `await`, the one on `admit`, and takes the lock once after it. The sums of the positions are saturating; for a log that step 8 accepted they do not saturate. The end of step 8 is summed in a `u128`.

### Departures from the specification

None in behaviour or in a signature. Two points a reviewer may want to know:

- `source()` of `SeedError::RunLog` gives the `Box<SeedLogError>` as the `dyn Error`, which is what `thiserror` does for a boxed `#[source]` and what `RunCopy` of 151 does: it reads as the `SeedLogError`, and `downcast_ref::<SeedLogError>()` of it is `None`. 5.3 says “is the `SeedLogError`” and also “what 151, 5.4 says of `RunCopy`”; the frozen tests pass with it. Recorded as assumption A13 in `docs/open-questions.md`.
- An empty search text is filtered out before the read (LW1). `str::contains("")` is true for every text, so the answer would be the same without the filter; the filter says it in the code, and unit case 50 holds it in a tail, in a forward read and over a log that a real search is cut for. This is the one model fault that the acceptance tests leave unnoticed (“Acceptance tests”, above).

The four P3 of design review 2 are wording points and changed nothing here.

### Open points

None blocks. Nothing is proposed as a task. No acceptance test defect was found.

### What ran, on macOS

Output under `target/dev1-158/`. The counts are the sum of the numbers of the lines `test result: ok. N passed` and the number of those lines.

- `cargo fmt --all`: clean (`scripts/check.sh` checks it).
- `cargo test -p pero-api`: 91 passed in 1 line, plus the empty doc test line (`unit-2.txt`). Before this task the crate had 84.
- `cargo test -p pero-acceptance --test api_stub_log`: 42 passed, three runs with the same list of 42 tests (`acc-log-1.txt` to `acc-log-3.txt`; the second and third are the built test program under an alarm of 300 seconds).
- `scripts/check.sh` as a whole, exit 0, “all checks passed” (`check-1.txt`): 3 376 tests passed in 68 lines, none failed, none ignored. In it: `api_server` 48, `api_stub` 59, `api_stub_apply` 38, `api_stub_log` 42, `api_stub_runs` 40, `dashboard_ui` 49, the unit tests of `pero-api` 91.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0 (`clippy-linux.txt`).
- Case 53: the branch names only files of `tests/acceptance/tests/api_stub_log/` under `tests/acceptance`; `git diff --stat 7fefc5a HEAD -- tests/acceptance` is empty; the long list of untouched paths prints nothing; `tests.rs` gains the one line `mod stub_log;`.
- Case 54: the three searches print nothing with the status 1; the controls print 1 and 3 lines; after the build of the check, `nm target/debug/pero | grep -c 'pero_api4stub'` prints 0 and the control with `pero_api6server` prints 816.
- Case 55: no line, status 1; the control prints 5 lines.
- Case 56: `validate(` in no line of `stub/*.rs`; the four texts of 5.6 in no line of the target, and in 10 lines of `crates/pero-api/src/`; `RUN_LOG_SLACK` in 7 files of the target and compared with no number; each of the six files of `stub/` once in an `include_str!` of `tests/stub.rs` (`checks-c.txt`).

### What did not run

- Nothing ran on Linux: the lint for the Linux target is a check of the code, not a run. The sizes of 5.3 (64 and 112 bytes) are asserted in unit case 45 for a target with pointers of eight bytes, and held on macOS only.
- The three runs of `api_stub_log` were not three runs of `cargo test`: the first was, the two others ran the same test program directly.
- No fault was put into the code to see a unit test fail.

### Leftovers

Under `target/dev1-158/` in this worktree, which git ignores; nothing was deleted with `rm`, and `cargo clean` was not run: four small scripts that made the edits (`edit1.py` to `edit4.py`), the outputs named above, and three sorted lists of test names (`l1` to `l3`). `target/acc-158/` was not read; it and the four folders of the design sessions were not touched.

## Code review 1

The review is `code-review-1.md`. This section lists only what the session left behind.

### Leftovers

Nothing was deleted with `rm`, and `cargo clean` was not run. The source tree was put back after every seeded fault with `git checkout --`; `git status --porcelain` was empty after the last one. The folders of the other sessions under `target/` were not touched.

- `target/cr1-158/` in this worktree, which git ignores, 459 MB: `cmp/` (the program that compares the stub with `FileStore::read_log`, and a second program for A13), `cmp-target/` (its build, 315 MB), `data/` (36 data roots that its runs wrote, 140 MB), `mut/` (the driver of the seeded faults and the control of the comparison), `out/` (the outputs) and `linux/` (the script and the outputs of the Linux run).
- The Docker volume `pero-linux-target-158`, 2.2 GB: the build of the Linux run. It can only go with `docker volume rm`, which this session does not run. No container of the session is left; the image and the volume `pero-linux-cargo` were used and not changed otherwise.

## Integration 1

The report is `integration-1.md`. This section lists only what the session left behind.

### Leftovers

Nothing was deleted with `rm`, and `cargo clean` was not run. The folders of the other sessions under `target/` were not touched.

- `target/it1-158/` in this worktree, which git ignores, about 1 MB: `out/` (the outputs of the runs on macOS, with the empty test folders of the load rounds under `out/load/`) and `linux/` (the script, the log and the outputs of the container).
- The folder `/tgt/it1-158` in the Docker volume `pero-linux-target-158`: the build of the Linux run. It can only go with `docker volume rm`, which this session does not run. No container of the session is left.

## Publish

Publish, attempt 1, from the head `001d688`. No code and no test was changed. An earlier publish session was stopped before it had changed anything.

### The merge

`git fetch origin`, then `git merge origin/main --no-edit`: clean, a merge commit `026ace1` by the `ort` strategy, no conflict (`docs/open-questions.md` merged by itself). `origin/main` was `3276e18`, which holds 136-config-open (#45) and 124-wrapper-links (#46).

### What ran, on macOS, at `026ace1`

Output under `target/publish-158/`. The counts are the sum of the numbers of the lines `test result: ok. N passed` and the number of those lines.

- `scripts/check.sh`: exit 0, `==> all checks passed` (`check.txt`). 3 474 tests passed in 71 lines, one line for each of the 71 test targets (55 with at least one test; 14 are doc-test lines), 0 failed, 0 ignored, no `FAILED`. In it: `api_stub_log` 42, `api_stub` 59, `api_stub_apply` 38, `api_stub_runs` 40, `dashboard_ui` 49, `api_server` 48, `skeleton` 43, the unit tests of `pero-api` 91. Two `did not run` lines, both of merged tasks and both because the file system of the Mac refuses a name that is not UTF-8: case 26 of `config_sources` (part a), and a unit test of the scan in `pero-config`. Nothing was rerun.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0, no warning (`clippy-linux.txt`).
- `cargo build --workspace --locked`: exit 0 (`build.txt`).

### The freeze

- `git diff --exit-code 7fefc5a HEAD -- tests/acceptance/tests/api_stub_log/`: exit 0, no output.
- `git diff --name-status origin/main...HEAD -- tests/acceptance/`: 16 files, all `A`, all in `tests/acceptance/tests/api_stub_log/`. No other file under `tests/acceptance/` changes.

### Leftovers

Nothing was deleted with `rm`, and `cargo clean` was not run. The folders of the other sessions under `target/` were not touched.

- `target/publish-158/` in this worktree, which git ignores: `check.txt`, `clippy-linux.txt`, `build.txt`, `pr-body.txt`, and after the push the log of the Linux check, `ci-log.txt`.
