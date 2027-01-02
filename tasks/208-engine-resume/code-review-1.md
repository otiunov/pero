Verdict: approved

# Code review 1 of 208-engine-resume

Reviewed: the local diff `git diff b160ce5 HEAD` of the branch `task/208-engine-resume` at 13713a2, against `tasks/208-engine-resume/spec.md` (design 2), `test-cases.md`, the two design reviews with their rulings, the concept and `CLAUDE.md`. Main has moved to 57ee0d5 since; nothing was merged for this review.

No P0, P1 or P2 finding. Eleven P3 findings for the backlog: four for the documents (1, 2, 3, 10), four gaps of the tests that seeded faults showed (4 to 7), three for comments (8, 9, 11).

`scripts/check.sh` is green on the Mac: 109 lines `test result: ok`, no `FAILED`, "all checks passed".

## 1. Findings

### P3

1. **`tasks/208-engine-resume/test-cases.md:155`, unit case 55 (a): the case text is wrong, the code is right.** Reference: RE2, RE3.3, RC6, RC7, decision D2, the text of the row 212 in the specification. The case says that a `resume` that waited for an `adopt` answers `Ok` when "the adopt answers `Driven` and its run comes to rest". A call that waits is woken by the change of the list (RE2), and the list changes when the adoption hands the run to its run task, not when that task rests. The call then finds the run driven, in needs attention and without a cancel request, and RE3.3 and RC6 ("while the run task of its adoption has not come to rest, answers `NotAtRest`") give `NotAtRest`. `Ok` would need the call to wait for the rest, which D2 rejects. The unit test `case_55_a_resume_waits_for_an_adopt_and_is_answered_by_what_it_left` asserts `NotAtRest` for the call that waited and `Ok` for a call made after the run rests; both are what the specification says. The case text should read so.
2. **`tasks/208-engine-resume/test-cases.md:295`, row F15 of the fault list names case 41 (a), which cannot fail under F15.** Reference: NT1, 203 CT3. In case 41 the run has notified `failed`, so the close returns at 203 CT3 before any look-back. Seeded: F15 fails the cases 40, 42 (three), 43 (three), 44 (a), 44 (b), 45, 46 (a), 46 (b), 88 and the unit test of the close, and neither form of case 41. The row should name 40 and 46 (a). The neighbour N14 (only the close that says `failing` makes the look-back) fails case 46 (a) and the unit test, and not case 41.
3. **`tasks/208-engine-resume/test-cases.md:317` and `:333`, row F37 and the words *Catches* of case 84.** Reference: HF6, 203 TU4. "A count that takes ended attempts alone" is not a fault that a case at the boundary of the engine can show: an open attempt of an entry is watched to its end before any close decides, so at the close every attempt has ended. Seeded in that form, F37 passes all 86 acceptance cases and fails the unit tests `run::tests::case_59_…` and `case_53_…`. The second half of the row (the attempt that was open when the run task began is left out of the count) fails case 84. The row should say which half case 84 catches.
4. **Gap of the tests: RE7 for a resting run is pinned for `failed` and `NotFound` only.** `crates/pero-engine/src/resume.rs:284-293`. Two seeded faults pass every test: N81, a resting run whose state on disk reads a status that is not finished (`running`, `queued`) is answered `NotWaiting` and leaves the list with its permit dropped, where RE7 says that it rests again; N82, a resting run whose state on disk reads `cancelled` rests again, where RE7 says that it leaves the list. Case 19 (b) has the form `failed` alone. Forms of case 19 (b) with `success`, `cancelled` and `running` would catch both.
5. **Gap of the tests: WD2 "whose last attempt has a process".** `crates/pero-engine/src/resume.rs:192`. The seeded fault N31 (the question is asked about the process of the first attempt of the step, not the last) passes every test. The cases with a lost step of several attempts (6, 31, 85) give every attempt the same answer. A seeded form would catch it: `a` lost with two attempts, the first with a process that lives and the last with a process that is gone; `resume` answers `Ok`, and the first process was asked about zero times. It is the one check of the engine on whose word a step starts again (D3), so it is the first of the four gaps to close.
6. **Gap of the tests: the order of RE3.1 and RE3.2.** `crates/pero-engine/src/resume.rs:270-279`. The seeded fault N26 (a driven run that holds a cancel request and whose status is not `needs_attention` is answered `CancelRequested`) passes every test. No case calls `resume` for a run that is `running` with a cancel request. One more step in case 29, a `resume` between the cancel and the stop that answers `NotWaiting` with `running`, would catch it.
7. **Gap of the tests: NT1 in a resumed run.** `crates/pero-engine/src/run/close.rs:91-111`. The seeded fault N9 (the branch for R above 0 stands before the rules of 203 CT3 and CT5) passes every test: no case has a resumed run whose notification list has fired in part. A form of case 41 would catch it: `notify.failed` with two entries, the first with an attempt and the second without a state, the run resumed from disk and failing again; the second entry runs once and the history is not asked. The order in the code is the one of reading case 70.
8. **`crates/pero-engine/src/run.rs:1149-1152`: the comment of `Driver::is_unsettled` gives a reason that no longer holds.** Reference: D14, WD7, KL3, KL15. It says of a step that waits for its restart after a loss that "a restart is decided only for a loss that is certain, so its wrapper has ended". After a resume the loss counts as certain on the word of the caller, and the wrapper may live (the question answered an error, or the attempt has no process). The code is as the specification wants it (reading case 73); only the comment is behind.
9. **Comments in files that the specification keeps unchanged name `adopt` and `cancel` alone.** Reference: DC6, reading case 73. `crates/pero-engine/src/held.rs:5`, `:26`, `:88`, `:199-200` (who reads the documents of a run that is being taken up, who shares the run state, who takes a resting run back); `crates/pero-engine/src/engine.rs:117-118` (`StartedRun::summary`: a resumed run answers the run state as the resume wrote it) and `:143-144` ("until a cancel takes the run up again"). The developer could not touch these files in this task. For the task that next changes them.
10. **`tasks/208-engine-resume/spec.md:228`, WR1: "A lost state always has an ended last attempt (203 AD8), so `retry_at` is there".** The check of 203 AD8 as the code has it (`crates/pero-engine/src/adopt.rs:178-184`) passes a state `lost` without any attempt. Such a state, which the engine never writes, is not asked about, is written back with no `retry_at` (`resume.rs:300`) and is started at once by the run task (`run.rs:811-815`). Harmless; the sentence of WR1 claims more than the check gives.
11. **`crates/pero-engine/src/run/close.rs:215`: a comment line of 117 columns** in a file whose comments are wrapped at 100. `cargo fmt` does not wrap comments.

## 2. The specification, statement by statement

Read against the code, with no difference found:

- RE1 to RE10 (`resume.rs:50-120`, `:126-258`): the four places of the list; the wait of RE2 on `HeldRuns::changed` with nothing awaited between the look and the wait; the three answers of RE3 in their order under the lock, and the new look when the run task has ended; `Hold::take_back` and `Hold::take` before anything is awaited; the eleven steps of RE6 in their order, with the status and the cancel request before the marker and the space; RE7 in `resume_held` and `leaves_the_list`.
- WD1 to WD7 (`resume.rs:188-218`): `is_alive` once for each step with the status `lost` whose last attempt has a process, in the order of the file, before the first write; `Ok(true)` alone refuses, with the first such step; an error is logged at `warn` with the run, the step and the number of the attempt, and goes on; entries and steps that wait are not asked about.
- WR1 to WR7 (`resume.rs:220-247`, `:297-302`): the lost steps in the order of the file, then the run state once, with the request at the end of `requests` and the one reading of the clock; a refused write ends the call with what was written left in place.
- UP, PM, GP: the run task is that of every run (`Engine::spawn`); the permit of a resting run is handed over and the gate is not asked by the call; the state of GP1 is resumed with the write of the run state alone.
- HF1 to HF7 (`run.rs:232-253`, `:432`, `run/close.rs:226`): R is read once from the state with which the run task begins; only `on_failure` is decided with it; an open attempt counts.
- NT1 to NT8 (`run/close.rs:91-111`, `:154-187`, `notify.rs:179-214`): the branch for R above 0 after 203 CT3 and CT5 and before the look-back; the four rules of NT5 in their order; the bound and an error claim no recovery, with one `warn` line each, and rule 2 logs one `info` line.
- RC, DR, AU, TM, DC: below, and in the reading cases.
- Section 4.3: fifteen variants of `ResumeError` (`error.rs`), each with the run, the cause as `#[source]` where there is one, and a text in the form of the crate.

Rules of `CLAUDE.md`: every state access goes through the store traits; the call writes step states and the run state only, through the store, which writes through a temporary file and a rename; the liveness question is `StepLauncher::is_alive` on the recorded process (PID and start time are the launcher's); one thread, `spawn_local`; the time comes from the clock of the engine, once; errors are typed with `thiserror`; nothing prints; outside tests the diff has no `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `unreachable!`; no new dependency, no manifest and no lock file changed; nothing under `tests/acceptance/` changed since 96f6c9a; the diff under `crates/` is in `crates/pero-engine/src/` alone.

## 3. The run task of 200 to 207 with R = 0

No path of the diff changes what a run that was never resumed does.

- `entry_is_due(.., 0)` is `attempts.len() <= 0`, which is the `attempts.is_empty()` that stood there. Its one caller is `run_list`.
- The new branch of `close` is guarded by `self.resumes > 0`.
- R counts the requests of the kind `resume`, which `resume` alone writes; a created run has no request, and a cancel request does not count (neighbour N7, caught by a unit test).
- The line of the log for a notification that fires moved into `log_fires` with the same text and level.
- `look_ahead` is new and is called from the new branch alone; `look_back` is unchanged.
- The frozen in-process targets of 200 to 207 pass on the Mac and on Linux, and the real-wrapper targets on the Mac.

## 4. D14 and the decision on F1 of design review 1

- **A run that is resumed and then cancelled.** Nothing of the cancel changed: `Driver::is_unsettled` still asks for the status `lost` (`run.rs:1153-1162`), so a step that a resume wrote back is written `failed` by the cancel with no stop request, no question and no wait. Seeded F35 (the cancel settles such a step) fails the cases 28, 81 (a), 81 (b), 82 (a), 82 (b), 82 (c), the unit case 54 (a) and the frozen case 30 of `engine_cancel`.
- **A resume that fails half way.** A refused write leaves the steps that were written back, the run state `needs_attention` without a request, and the run at rest with its permit or out of the list (WR5, RE7); nothing of the run names who resumed. Cases 24, 25, 82 (b), 87, 32. Both halves of F40 were seeded: the close that names the step written back as the failed one fails case 87; the adoption that starts that step fails the cases 32 and 87 and the unit test `f40_an_adoption_of_a_half_done_resume_starts_nothing`.
- **The work in a task of its own.** `resume` starts `resume_run` with `spawn_local` and awaits the handle alone (`resume.rs:50-59`); the `Hold` and the kept permit are owned by that task, so a dropped call loses neither. A future that was never polled has started nothing. An error of the join is `Gone`, and nothing else answers `Gone`. Seeded F19 (the work in the call) passes all acceptance cases, as the design says, and fails the two unit tests of case 52 that drop a polled call.
- **The question.** Once for each lost step with a process, before any write; `Ok(true)` alone refuses. Seeded F1, F2, F3, F4, F25, F26 (both halves), F33 (both halves), N32 (asked twice), N33 (no `warn` line): all caught.
- **Nothing is recorded through `held::Shared`.** `refusal_of_driven` reads the status and the requests under the lock and writes nothing; the one write of the run state is `RunStore::write_run_state` while the `Hold` of the call notes the run as being taken up; nothing is awaited between that write and `Engine::spawn`. Seeded F12 in both halves (a driven run resumed with a second run task; the request recorded through the shared state with the answer `NotAtRest`): each fails the cases 17 and 18 and the unit cases 55 (a) and 56 (a).
- No spin in the loop of `resume_run`: every end of a run task takes the run out of the list, or puts it to rest, and sets `ended` with nothing awaited in between (`run.rs:463-467`, `:641-653`).

## 5. Ruling on unit case 55 (a)

`NotAtRest` is what the specification says for that order; the case text is wrong (finding 1). The answer of the test does depend on the order of two tasks on the one thread: the waiting call is woken by `Hold::drive` inside `Engine::spawn`, before the run task of the adoption has had a turn. That order is fixed on the local runtime, and the other order, in which the run already rests and the call answers `Ok`, is also what RC7 allows. A caller cannot tell which it gets and repeats the call on `NotAtRest` (notes for 304 and 212).

## 6. The tests as the product

### The unit cases 52 to 63

Each is covered as written, but for 55 (a) as ruled above: 52 (three tests: a dropped call runs to its end, a dropped call that is refused lets the run rest again, a call that was never polled), 53 (a, b), 54 (a, b), 55 (a, b), 56 (a, b), 57 (two tests), 58 (two tests, with `NotActive` and `Leftover`), 59 (`run::tests::case_59_…`, `case_53_…` and the count of the requests), 60 (three tests: the four rules, the bound with an error and pages that are not whole, the close with its log), 61, 62 (two tests), 63. Beyond the cases: `f30_the_store_calls_of_every_refusal`, `f40_an_adoption_of_a_half_done_resume_starts_nothing`, `a_lost_step_is_written_back_with_the_end_of_its_last_attempt`. The unit tests use the manual clock, temporary folders and no network.

### Seeded faults

85 faults, each a switch in a scratch copy of the tree, each run against `engine_resume` (86 cases) and `pero-engine --lib` (193 tests), some also against `engine_cancel`, `engine_adopt` and `engine_hooks`. No fault was run against a real-wrapper target. 80 are caught, 5 pass every test.

The gross fault first: `resume` answers `NotFound` at once. 76 of the 86 acceptance cases fail, and 12 unit tests fail before others no longer end.

The list O of the test cases. "acc" names acceptance cases, "unit" unit tests.

| Fault | Caught by |
| --- | --- |
| F1 | 23 tests, the cases 8 and 9 among them |
| F2 | 9, 11 (b), unit 62 |
| F3 | 9 |
| F4 | 11 (a), 11 (b), unit 62 |
| F5 | 32 tests, the cases 4 and 25 among them |
| F6 | 33 tests, the cases 1 and 28 among them |
| F7 | 1, 4, 6, 24, 31, unit 57 |
| F8 | 18 tests, the cases 1, 3 and 47 among them |
| F9 | 8, 23, 24, 82 (b), 86, three unit tests |
| F10 | the same eight tests as F9 |
| F11, a request on disk | 20 (b), 26, 83 (b), unit `f30_…` |
| F11, a driven run | 27, unit 54 (b) |
| F12, a second run task | 17, 18, unit 55 (a), 56 (a) |
| F12, the request recorded for later | 17, 18, unit 55 (a), 56 (a) |
| F13 | 13, 34 (b), 34 (d), 35, 36, 38, 87, unit 59 |
| F14 | 34 (c), 41 (a), 41 (b), unit 59 |
| F15 | 40, 42, 43, 44, 45, 46, 88, unit 60; not 41 (finding 2) |
| F16 | 12 tests, the three forms of case 42 among them |
| F17 | 43 (three), 44 (a), 44 (b), unit 60 |
| F18, no bound (four times the bound) | 44 (b), unit 60 |
| F18, fires at the bound | 44 (b), unit 60 |
| F19 | unit 52 (two tests); no acceptance case, as designed |
| F20 | 19 (a), 19 (b), 83 (a) |
| F21 | 15 (a, b, c), 20 (b), 27, unit 54 (b), 56 (b) |
| F22 | 22 (d), unit `f30_…` |
| F23, the request with `needs_attention` | 29 tests, then the unit tests no longer end |
| F23, `running` without the request | 41 tests |
| F24 (the daemon is named) | 22 tests, case 1 among them |
| F25 | 9 |
| F26, a lost entry is asked about and refuses | 13 |
| F26, a lost entry is written by the call | 13 |
| F27, in its full words: the second resume is accepted and recorded | 30, unit 53 (a), 56 (a), 57, 62 |
| F28, the call waits for the run permit | 2 (b) |
| F28, the call waits for the permit of the step | 16 tests, case 28 among them |
| F29 | 37 |
| F30 | 21, 22 (a), 22 (c), 22 (d), 23, unit `f30_…` |
| F31, the budget counts anew after a resume | 6 |
| F32 | 5 |
| F33, asked about again | 12, 24, 25, 32, 87, unit 53 (b) |
| F33, written again | 5, 12, 24, 25, 32, 87, unit 53 (b) |
| F34 | 48, 49 (a), 49 (b) |
| F35 | 28, 81 (a), 81 (b), 82 (a), 82 (b), 82 (c), unit 54 (a), and the frozen case 30 of `engine_cancel` |
| F36 | 83 (a), 83 (b) |
| F37, ended attempts alone | unit 59 and `case_53_…`; no acceptance case (finding 3) |
| F37, the attempt that was open at the start is left out | 84 |
| F38, the restart rule forgets the earlier attempts | 85 |
| F38, the resume clears the reason of the lost attempt | 1, 28, 29, 49 (b), 81 (a), 81 (b), 85, unit |
| F39 | 86, 22 (a) |
| F40, the close names the step written back | 87 |
| F40, the adoption starts that step | 32, 87, unit `f40_…` |
| F41, an unlisted address read as a run that has spoken | 88, unit 60 |
| F41, an error for it | 88, unit 60 |
| F42 | 49 (b) |

What was asked about in particular: F19, F30 and both halves of F40 are caught as the table shows. F15 does not fail case 41 (a), and it does fail 40 and 46 (a). F12, F26, F27 and F38 were seeded in their full words, each half by itself, and every half is caught.

Not seeded from the list: the first half of F31 (the new attempt is refused by the budget). With the default of one attempt every step that a resume starts is beyond its budget, so every case that sees a second start would fail; it is a gross fault. F24 was seeded with the daemon as the one who is named; the form that names who started the run is compared by the same assertions.

Neighbours of my own, 31:

| Fault | Caught by |
| --- | --- |
| N1, a resting run never leaves the list | 19 (b), unit 58 |
| N2, `take_run` is not asked for a resting run | four unit tests (53 (a), 57, 58 twice); no acceptance case |
| N5, the `info` line also for a refused call | unit 62 |
| N6, the summary of the answer reads `needs_attention` | 1, four unit tests |
| N7, a cancel request counts for R | unit, the count of the requests |
| N9, the branch for R above 0 before 203 CT3 | **nothing** (finding 7) |
| N11, the look ahead starts behind this run | ten cases of section G, unit 60 |
| N12, `next` is followed past this run | unit 60 |
| N14, the close that says `failing` makes the look-back | 46 (a), unit 60 |
| N16, `active_only: true` | ten cases of section G, unit 60 |
| N20, earlier requests are cleared | 31, 36, 85 |
| N22, R + 1 | 34 (a), 34 (c), 34 (e), 84, unit 59 |
| N22, R − 1 | 13, 34 (b), 34 (d), 35, 36, 38, 87, unit 59 |
| N26, RE3.2 before RE3.1 | **nothing** (finding 6) |
| N30, `retry_at` is left out | 1, 4, 6, 24, 31, two unit tests |
| N31, the first attempt is asked about | **nothing** (finding 5) |
| N32, each step is asked about twice | 21 tests |
| N33, no `warn` line for an error of the question | unit 62 |
| N34, an error of a step write is passed over | 25 |
| N36, a marker that a creation left counts as the run | 16 (b), unit 58 |
| N39, no wait for a run that is being taken up | five unit tests (53, 54 (b), 55) |
| N41, the run task gets the state without the request | 35 tests |
| N43, the steps are written in the reverse order | 4, 9, 11 (a), 25, unit 57 |
| N54, the run task has no place in the list | nine cases, five unit tests |
| N57, an error of the history claims the recovery | unit 60 |
| N58, rule 2 is logged at `warn` | unit 60 |
| N67, R is at most 1 | 36, unit 59 |
| N70, rule 1 for this run alone | unit 60 |
| N80, no new look when the run task has ended | unit 56 (b) |
| N81, every `NotWaiting` takes a resting run out of the list | **nothing** (finding 4) |
| N82, a resting run that reads `cancelled` rests again | **nothing** (finding 4) |

## 7. The reading cases 64 to 74

All hold. 64: six type parameters and the bounds of `adopt` and `cancel`; `notice.rs` is untouched. 65: `Hold::take_back` and `Hold::take` alone; `held.rs` is unchanged. 66: nothing is awaited between the write of the run state and `Engine::spawn`; nothing is recorded through `Shared`. 67: `spawn_local`, the handle alone, `Gone` for the join error alone. 68: R is read once in `drive`; only `on_failure` is decided with it; no time is compared. 69: the question before the first write, for lost steps alone, and `is_alive` nowhere else in `resume.rs`. 70: the branch stands after 203 CT3 and CT5 and before the look-back. 71: one reading of the clock, no sleep, no file system, no gate, no provider, no history in `resume.rs`. 72: the names of a caller go through `one_line`, errors through `error_line`; no value of a launch or of a secret is logged. 73: `git diff --stat b160ce5 HEAD` names eleven files under `crates/pero-engine/src/` and none of the files that must stay. 74: the resumed run takes the path of every run task; `resume.rs` makes no link and builds no command.

## 8. What I ran

On the Mac, in the worktree, with `--locked`, each command under a time limit:

| Run | Result |
| --- | --- |
| `ops_wire_prune`, case 67 alone, first | 1 passed |
| `cargo test -p pero-engine --lib` | 193 passed |
| In-process targets | `engine_adopt` 116, `engine_cancel` 109, `engine_check` 48, `engine_core` 72, `engine_hooks` 64, `engine_notice` 56, `engine_rerun` 75, `engine_resume` 86, `engine_retries` 27 |
| Real-wrapper targets, each its own command under 600 s, none interrupted | `engine_resume_real` 2, `engine_core_real` 8, `engine_retries_real` 2, `engine_hooks_real` 3, `engine_adopt_real` 3, `engine_cancel_real` 3, `engine_notice_real` 2, `engine_rerun_real` 1 |
| `pgrep -fl "pero wrapper"` after them, and after the whole check | nothing |
| `cargo fmt --all --check` | clean |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |
| `scripts/check.sh`, whole | green: 109 lines `test result: ok`, no `FAILED`, "all checks passed" |
| The scratch copy with every switch off | as the worktree: 86, 193, and the frozen in-process targets at their numbers |

On Linux, one container of `ubuntu:26.04` (aarch64, `rustc 1.101.0`), the source read-only, builds and tests as an ordinary user with `--locked --offline`:

| Run | Result |
| --- | --- |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo test -p pero-engine --lib` | 193 passed |
| `engine_resume` | 86 passed |
| Frozen in-process targets | `engine_adopt` 116, `engine_cancel` 109, `engine_check` 48, `engine_core` 72, `engine_hooks` 64, `engine_notice` 56, `engine_rerun` 75, `engine_retries` 27 |
| `engine_resume_real`, its own command | 2 passed |
| `pgrep -fl "pero wrapper"` in the container afterwards | nothing |

`ls -d ~/.pero` found nothing at the start and at the end.

What I only read: the developer's log of its check; the acceptance tests; the first half of F31 and the second form of F24 (above).

What nobody has verified: the whole `scripts/check.sh` on Linux, which the pull request runs; the frozen real-wrapper targets of 200 to 207 on Linux; any fault against a real-wrapper target, which the rules of this review forbid; the branch together with main at 57ee0d5.

Slips of my own against the rules of the session, with no effect on a result: for a short time five test programs ran at once, because three fault runs that no longer ended were still in the background when two more were started; I read result lines out of the logs with `grep` and not with the file tool; the later fault runs waited in the foreground under their time limit; the whole check ran while four short fault runs and one scratch build ran beside it.

## 9. Notes for the tasks that follow

- For 304: `Engine::resume(&self, run: &RunRef, by: Actor) -> Result<StartedRun, ResumeError>` must be called on the local runtime; it starts its work with `spawn_local`. A call that was polled once resumes the run also when the request is dropped (DR1), so a client that goes away has still resumed; only the answer is lost.
- For 304: `NotAtRest` and `StepAlive` pass by themselves. A `resume` right after a daemon start, while the adoption of the run has not come to rest, answers `NotAtRest` (finding 1), also when it waited for that adoption. The client repeats the call.
- For 304: the engine logs one `info` line "resumed by" for a request that is recorded and nothing for a refusal; the API need not log it again. `Gone` is answered only when the runtime is shut down under the call. The sources of `Take`, `Read` and `Write` are store errors, which name files of the data root: they are for the log of the daemon, not for the body of an answer.
- For 304: `StepAlive` names the first living step in the order of the file, not every one.
- For 212: the recovery never calls `resume`. A `resume` that arrives while the recovery adopts the run waits, and is answered `NotAtRest` until the adopted run task rests.
- For 212: an adoption reads R from the run state on disk. Its attention close runs an entry of `on_failure` that has at most R attempts (case 34 (d)), and for a run that missed a close before it was resumed from disk that can be once more than a person expects (KL8, KL10). In the state of GP1 (a step that waits with a moment that has passed, in a run that needs attention) an adoption starts nothing, and its attention close tells the empty text as the failed step (case 87).
- For 211: `resume` asks no gate. A resting run brings its run permit to the run task as `Box<dyn Any>`, which is downcast to `G::RunPermit` (`run.rs:517`). A run that is resumed from disk asks `Gate::run_again` with the status `running` (`run.rs:531`): the gate that counts overrides `run_again` and does not make the run wait. A refused resume of a resting run keeps the permit, but for `NotFound` and a finished `NotWaiting`, where the permit is dropped while the marker stays (KL9).
- For 300: the binary builds the engine with `with_history`: the look ahead of a resumed run reads the run list, and with `NoHistory` a resumed run that succeeds always sends `recovered` (NT6). `resume` is there on an engine with a gate, a history and a checker (unit case 63).
- For 041-contracts-run-resume-words: the engine refuses with `CancelRequested`, `NotAtRest` and `StepAlive { step }` beside `NotWaiting { status }`; these are the three further causes of `conflict`. `StepAlive` carries the step, `NotWaiting` the status.
- For 216-engine-cancel-dropped-call: `resume.rs:50-59` is the pattern: the work in a `spawn_local` task that owns the `Hold` and the kept permit, the call awaits the handle, an error of the join is `Gone`. The task touches `cancel.rs` and may bring the comments of finding 9 and finding 8 up to date. The unit case 52 shows how to test a dropped call.
- For the backlog of the tests (a change of frozen tests goes through specification review): the four forms of the findings 4 to 7.

## 10. Left on disk

Under `target/cr1-208/` of the worktree, which git ignores: `copy/` (the scratch copy of the tree with the fault switches), `tree.tar`, `logs/` (the logs of every run, the fault runs as `f-<fault>.log`), `linux/` (two scripts and `out/` with the logs of the container). The scratch build folder was cleared with `cargo clean` and is gone. In the Docker volume `pero-linux-target-137`: the empty folder `u208c`, cleared with `cargo clean`. No container and no process of mine is left.

## 11. Refused commands

None.
