Verdict: changes requested

# 158-api-stub-run-log: design review 1

Reviewed at `bfcc1d4` (the task branch, on main `462ada2`; main is at `a3b1d79`, with 123 and 230 merged): `spec.md`, `test-cases.md`, `notes.md` and the section `158-api-stub-run-log` of `docs/open-questions.md`. Read beside them: the concept (“API and MCP”, “Investigation commands”, “Logs”), `CLAUDE.md`, the contract code of the log (`crates/pero-contracts/src/api/log.rs`, `src/step_log/`), the stub as merged (`crates/pero-api/src/stub/`), the specifications of 013, 015, 019, 021, 112, 121, 150, 151, 154 and 156, and the specification of 123 as it stands on main.

One P2 and nine P3. No P0 and no P1. The P2 is one check of `test-cases.md` that fails on the tree as it is and that the developer cannot make pass. Everything else held: the model of section 6, every expected answer, the seeds and the sizes agree with what I computed and ran (below).

## Findings

### P2

**P2-1. Case 54 fails whatever the developer does, and its only fix breaks case 53.** `test-cases.md`, case 54 (kind C; LG7, D13) says: “`grep -n "pero-state\|pero_state" crates/pero-api/Cargo.toml` and `grep -rn "pero_state" crates/pero-api/src` find nothing, each with the exit status 1.” At `bfcc1d4` the second search prints one line and exits with the status 0:

```text
crates/pero-api/src/stub/change.rs:6://! and from `pero_state::ChangeWorkflowError`, the version of a name that returns after a
```

It is a doc comment of 156. `spec.md`, section 10 lists `stub/change.rs` under “Not touched”, and case 53 asks that `git diff --stat main...HEAD` names no change of that file. So the check cannot pass, and no file of this task can make it pass: whoever runs it by its letter reports a failure (`CLAUDE.md`, “Tests”: a failed integration check sends the task back to development), and development has nothing to fix. Case 50 of 151, which this case is taken from, has no search of `src`; the sentence is new here and was not run against the tree. To resolve: keep the search of `Cargo.toml`, which is what LG7 needs (without the dependency no code can name the crate), and either drop the search of `src` or word it as case 56 words the search of `validate(`: a line that it prints is a comment line, with a control that finds something.

### P3

**P3-1. Three clauses of frozen statements have no case that can fail.** `spec.md`, LR3, LR4, LX1 and LS5; the reviewer’s check “the test cases cover every behaviour statement”.

- LR3, “the stub does not follow `reused_from`” (112, N7, which the board gave this task by name): in `STEPS` the run that `reused_from` names, `RO`, is not seeded, and in `ORD` its step `fetch` has a missing log of an attempt that has ended. A stub that followed the reference is answered `not_found` in both, so case 31 passes with it. A seed in which `RO` has a log for `fetch`, for example `STEPS.run(run_done(E1(A)))`, with `log(alice, RR, fetch)` still not found naming `fetch`, closes it.
- LX1, “with and without requests”, and LR4, “not the requests of the run”: no seed of `test-cases.md` calls `RunSeed::request`. One run of `SIX` or of `STEPS` with a cancel request closes it.
- LS5, a log “of a command … of a notification”: `YL` has no `notify` block, so no case states such a log. A unit case is enough.

**P3-2. A1 of 112 is no longer open.** `spec.md`, section 12 (the third point for the main session: “still a question for the person”); `docs/open-questions.md`, the first paragraph of the section and the entry A6 (“with the person”); `notes.md`, “Proposed tasks”. The person closed the older open points on 2026-12-30, each to stand as designed and built, A1 of 112 among them: the bound of 112 stands, and A6 waits for nothing. Reword the four places in the next change; D6 and A6 of `spec.md`, which only name the assumption that they rest on, can stay.

**P3-3. The notes on the writer are behind 121 and 123 as merged.** `spec.md`, section 12, the notes for “121, 123”, for 303 and for 152 and 153; `test-cases.md`, “Safety and waiting” and the table of the logs. Nothing of it changes an answer of the stub, which compares none of it.

- The times of the notes. 123, CD11 gives the note the time of the entry that made the drop necessary: `g3` would carry 03:00:05.000, the time of `e6`, and `g4` 03:00:06.000, the time of `e7`. The fixtures have 05.100 and 06.100, as the examples of 015, section 7. Section 12 calls the log whose middle is dropped twice “a guess where the contract leaves you a choice”; 123 has decided it, and the fixture matches it in everything else (the head `e1` stays, one note with the sums 86/2 and 131/3 at the position of the head’s end, the next entry at that position plus `bytes`; 123, CF5, CF7, CF11 and CF12). Say that the two times are those of 015.
- `HELD1` and `HELD2`. 121, D4: “there is no flush on a pause”, so a line that has not ended is written only when it ends, fills an entry or its stream ends, and by its V4 the first part of a cut line has 16 381 to 16 384 bytes. A first part of 14 bytes with a `continued` entry after it is a log that 015 allows and that no wrapper writes today; with today’s wrapper a follower sees a prompt only when its line ends (121, section 12, the note for 152 and 161). `test-cases.md` says that the two logs “have the shape of a line that a mask held back”; the shape that the wrapper writes is the first entry of `LONG`. The note for 152 and 153 should say which of the two a client meets today.
- The cut. 123, CV8: the file of a log has at most `MAX_LOG_CAP` bytes, which is `LOG_SCAN_LIMIT`, so the store never cuts a read of a log that this wrapper wrote. The notes for 303 and for 152 and 153 say that daemon and stub differ in “where the cut falls”; for a log of the wrapper the daemon does not cut at all. The cut of the stub stays right: 013, B15 allows it and note 151.5 of 021 asks for it.

**P3-4. The list that ends LS5 is not “what no wrapper would write”, it is a part of it.** `spec.md`, LS5 and 5.8. The four items are what a later task may refuse. Other logs that no wrapper writes stay under the promise of 5.8: a note with more than 16 414 bytes for each of its lines (`gx` of `EDGE`, which the frozen cases 4, 6 and 15 give to a stub), and a short first part before a `continued` entry (`HELD2`). And the first item can be a log of a wrapper: 015, L16 says “the times in a file are not sorted”, and a wall clock that steps back gives a line an earlier time than the line before it. Word the list as the logs that a later task may refuse.

**P3-5. “Invalid naming `v`” checks nothing for some values.** `spec.md`, FS3; `test-cases.md`, cases 10 and 34 (`after 1`) and case 41 (`after 7` for `RS`). The message holds `1` in “attempt 1” and in the run id, and `7` in the run id `…_k7f2`, so the assertion passes for a message that does not name the position. Send positions whose digits stand nowhere else in the message (44 and 5 are such values, and `after 7` is one for `RR`).

**P3-6. One rule of `test-cases.md` leaves out case 13.** “What an acceptance case may check”: “No position is taken from an answer of the stub or computed from `AttemptSeed::log()`, except by the formulas of cases 21 to 25.” Case 13 encodes `L(A).log()` and reads positions through `LogMap`, which FS4 allows as its one case. Name it in the rule.

**P3-7. The backlog of 151 that the board places “best with 158 or 159” is neither taken nor answered.** Code review 1 of 151, P3-1: no test holds the order of the two checks of `set_run` (151, RV2 with RS9). Case 5, point 7 holds step 6 before step 8 and step 7 before step 8, and not step 6 before step 7; one more call with both faults, the space `ghost` and the copy `UNREAD`, expected as `NoSpace`, would hold it. Its P3-2 (three builders that change what they are given) is a matter of unit tests. Take them, or say in section 12 that they stay for 159.

**P3-8. The estimate of the acceptance tests is low.** `spec.md`, D17 and section 11. 42 cases, a table of 37 entries and 20 logs, and helpers that hold LT2 and bound every walk: 151 needed 5 007 lines for 39 cases. I count 4 500 to 5 000 lines, not 4 000. It does not change the ruling on the split.

**P3-9. A fourth frozen target uses the stub.** `spec.md`, section 2, section 10 and D18; `test-cases.md`, case 61. They name `api_stub`, `api_stub_apply` and `api_stub_runs`. `tests/acceptance/tests/dashboard_ui/forward.rs` (160) builds a `Stub` too. It asks the stub only for `daemon_status`, `workflow_list` and `run_list`, never for `run_log`, and names no variant of `SeedError`; the `unavailable` answers that it expects are those of `pero ui` for a socket without a daemon, not those of the stub. So no line of it has to change. Name it where the design says how the frozen lines were checked.

## The questions of the main session

**1. Does the stub answer as the real daemon must?** Yes, for every log that a seed can state. What the stub answers is always an answer that `LogStore::read_log` of 112, sent as note 151.1 of 021 says, can give; the stub never does what that read could not.

| Source | Where the design has it | Result |
| --- | --- | --- |
| 013, B12 to B20 and the row of `run_log` | LR1 to LR6, LT1, LT2, LF1 to LF5, LQ1 to LQ3, LE1, LX1; section 7 | Agrees. The order of the errors (attempt, log, position) is that of the store |
| 013, B13 and design review 2, finding 22 | LR5, LR6; D10: “has ended and has no log” | Agrees: true of a log that was removed and of one that was never written |
| 013, section 11 and 015, section 10, the fixtures | The logs `TXT`, `E2` to `E4`, `LONG`, `HELD1` and `HELD2`; cases 12, 16, 20, 26 and 28 | Taken; P3-3 on two of them |
| 019, `log_stop` | Section 1, out of scope, with its owner | Answered |
| 021, note 151.5 | D6, LF2 point 3, cases 22 to 25 | Taken: an answer with `after`, no entry and `more` true |
| 021, notes 151.2 and 151.3 | LS4 (the end at most `u64::MAX − 1`), LT1 | The check of a seed refuses the logs for which the daemon answers `internal` by the first check of 151.2 (a `next` or a position equal to `u64::MAX`); a tail is never cut |
| 112, N2, N3, N6 | LT2, 5.7, LG4 | Agrees |
| 112, N7 | LR3 | Agrees; P3-1 on its case |
| 112, A8 | LS4 | Agrees: `EDGE`, whose end is `u64::MAX − 1`, reads through the store as through the model |
| 112, the missing log | LR5; cases 34 and 35 | Agrees: `not_found` before the position |
| 150, section 12 and A11 | LT2 with the bound of 013, L7; LG4 | Agrees |
| 151, section 12, the note for 158, and 12.1 | D1 to D7, D10 | Every point taken |

Every note of the board line is taken. The backlog entry of 151 that names 158 or 159 is P3-7.

**2. The expected answers.** All recomputed, and none is wrong: the bytes of the 36 entries, the positions and ends of the logs, the 223 answers of cases 7 to 41 that reach the step, among them every answer that `notes.md` lists as not printed (`max_bytes 214` and `213` of case 9, `after 96` of case 10, `max_bytes 90` and `89` and `after 214` with a search of case 17, `after 34000` of case 21, cases 29 to 32), the counts of case 21 (15 entries with 246 210 bytes, 63 with 1 034 082, 62 below that), the note below the position that was sent (cases 12, 19 and 26), the two parts of the held line (44 and 43 bytes) and the formulas of cases 22 to 25, which hold for every slack from 0 on.

**3. Following.** A test sees a log grow without a wait: `set_run` between two requests on its own thread, `run_log` complete at its first poll, and no answer depends on the clock. What a follower does is determined by the answer: `attempt` of the first answer, `next` as the next `after`, and the whole log when `ended` is true and `more` is false. In every answer that I computed `next` is not below `after` and is above it when `more` is true, and a walk ends within one request more than the log has entries, for the slacks 0, 1, 2, 3, 5 and 32. Case 39 of 151, merged and green on Linux, already calls `set_run` beside a served stub, so case 42 uses nothing new of the harness.

**4. The seed check against the writer.** Every log that the wrapper of 121 and 123 can show a reader can be stated: no entry, a missing log, the note first (an empty head), the note last (an empty tail), the note alone (both empty, between a drop and the entry that caused it; 123, CF9 and CR6), a continued entry right after the note, a text of 16 384 bytes. Step 8 refuses no log of a wrapper: `LogEntry::encode` is what the wrapper writes with, 123 keeps one note with sums, and no file reaches the bound of the end. `gap` gives the note of 123 in its type, its place and its sums (123, CF5, CF11 and CF12); the time of the fixtures differs by 100 ms (P3-3). A seed can state logs that no wrapper writes; the design says so, promises to keep accepting most of them and reserves four (P3-4).

**5. The test cases.** Each case of kind A has exact inputs and an exact expected result; I wrote a model and the expectations from the two documents alone. No case waits for real time or sets a time limit, no case is skipped by a condition, and the two socket cases use `Served`, `Sandbox` and the user id of the test as the cases 38 and 39 of 151 do. Their seeds are accepted, and answer as the cases say, also for a test whose user id is 0 or 1001, the user id of `alice`. The seeds keep clear of the list that ends RS10 of 151. Of the checks of kind C, case 55 and the parts of case 56 that need no code of this task hold on the tree of today; case 54 does not (P2-1).

**The split: none.** The estimate is low (P3-8), but the task stays at the size of 151 as it was merged, which went through its reviews as one pull request. Its parts do not stand alone: the builders are seen only through the command, and the command needs the check; the cut read, which could be cut off, is four cases.

**6. Scope.** Nothing of the second or third wave. Nothing of 159 or of 155: the five other commands stay `unavailable`. No contract changes and no dependency is added. The task stays in `pero-api` and in a new acceptance target. No frozen line of 154, 156 or 151 has to change: I ran the searches of section 10 (one comment line; nine variants of `SeedError`, each `match` with an arm for any other), and the target `dashboard_ui`, which section 10 does not name, uses the stub for `daemon_status`, `workflow_list` and `run_list` only. With the variant `RunLog` as 5.3 writes it, `SeedError` has 112 bytes, `RunLog` 80 and `SeedLogError` 64; with the cause as a member it has 136.

The assumptions A1 to A12 are recorded in `docs/open-questions.md`, each with its question, and none contradicts the concept.

## What I ran

A prototype of my own, `target/dr1-158/proto/`, written from `spec.md`, section 6 and `test-cases.md`, without the designer’s model. Its output is `target/dr1-158/out/run-2.txt`: 0 failures.

- The tables: `log_entry_bytes` and `LogEntry::encode` for the 36 entries; the positions and the end of 21 logs, each also through `LogHeader` and `LogMap` as case 13 does; the four rules of “What an acceptance case may check” for each log.
- Step 8 for the 15 logs of case 4 and of case 5, point 6.
- The JSON texts: the 18 values `J`, `X_E1` (455 bytes) and `X_NONE` (64 bytes) byte for byte against `serde_json`, the example of 5.5, `SS_A`, and the texts of case 16 through `decode_response`.
- 223 expected answers of cases 7 to 41: each against my model with the slack 2, against the model without a window, and against `pero_state::FileStore::read_log` over the files with the same entries, attempts and missing logs. All equal; LT2 with the bound of the body holds on each.
- Cases 22 to 25 for `L` of 1, 2 and 3 and the slacks 0, 1, 2, 3, 5 and 32; the numbers of unit case 49; the walks of case 27.
- A sweep of generated logs: 1 186 320 reads, model against store, all equal; 8 640 walks with a window against one read without, all equal.
- The bodies of cases 18, 35, 37 and 41 through `decode_request::<RunLogRequest>`: 30 refused with 400, the large one with 413, 13 read.
- Through the stub of today, without logs: `USERS`, `one(A)`, `one_done(A)`, `RETRY`, the run with two steps of case 5, `STEPS`, `ORD`, `SIX`, `WF` and the seeds of cases 41 and 42 are accepted; the errors of case 5, points 1, 2 and 7; `set_run` of case 30; the callers of case 36 through `run_show`; `run_show` and `run_list` of case 39, point 2; `UNREAD` is refused by `pero_workflow::parse`. So the three items that `notes.md` lists as not verified by a run hold.
- The sizes, with the enums of 5.3 written out.
- The searches of `spec.md`, section 10, the same over `dashboard_ui`, and the searches of cases 54, 55 and 56 that need no code of this task, on the tree of today.

## What I did not run

- `scripts/check.sh`: the design changes no code, and the branch holds the design commit alone.
- Anything on Linux. The sizes are those of macOS on arm64; unit case 59 of 151 holds the bound on Linux.
- The `nm` part of case 54, which needs `cargo build -p pero`, and the designer’s prototype, whose build was cleared.
- The messages of 5.6 and the unit cases 43 to 51, beyond the numbers of case 49: they need the code.

## Leftovers

No tracked file was changed; this file is the only one added. Nothing was deleted with `rm`. The build output of the prototype (647 MiB) was cleared with `cargo clean`. The temporary folders of the prototype were made with `tempfile` in the system temp directory and removed by the prototype itself; none is left. What is left is under `target/dr1-158/` in this worktree, which git ignores, about 200 KiB, and goes with the worktree:

- `target/dr1-158/123-spec.md`: the specification of 123, printed from main with `git show`.
- `target/dr1-158/proto/`: `Cargo.toml`, `Cargo.lock`, `src/main.rs`, `src/expect.rs`.
- `target/dr1-158/out/`: `build-1.txt`, `build-2.txt`, `run-1.txt`, `run-2.txt`.

`target/design1-158/` was read and not touched.
