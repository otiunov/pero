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
- No split and no contracts task. The estimate is about 450 lines of product code, 600 of unit tests and 4 000 of acceptance tests.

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

None: no split and no contracts task. One dependency on a question that is with the person: assumption A1 of 112 (a read with `after` may be cut). If the answer is no, one small task of `pero-api` takes the cut out of the stub (`spec.md`, section 12).

### Leftovers

Scratch files of this session, all under `target/design1-158/` in this worktree, which git ignores. Nothing was deleted with `rm`. The build output of the prototype (645 MiB) was cleared with `cargo clean`; what is left has 844 KiB and goes with the worktree:

- `target/design1-158/board.md`, `board.err`: a copy of the board that the session read.
- `target/design1-158/proto/`: `Cargo.toml`, `Cargo.lock`, `src/main.rs`.
- `target/design1-158/out/`: the logs of the three builds, the output of the two runs, and a few small files of searches and of `cargo clean`.
- `target/design1-158/scripts/`: the scripts that edited and checked the two documents.
