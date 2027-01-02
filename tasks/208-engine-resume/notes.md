# 208-engine-resume: notes

## Design, iteration 2

After `design-review-1.md` (changes requested: one P2, nine P3). The task branch was updated first: `git fetch origin` and an ordinary merge of `origin/main` (6495c0f, with 207), merge commit f7d5745, with no conflict.

### Every finding of design review 1, and where it is answered

| Finding | How it is resolved | In `spec.md` | In `test-cases.md` |
| --- | --- | --- | --- |
| **F1 (P2):** a resume makes an uncertain loss count as certain; a later cancel neither stops nor waits for the old attempt; the design did not say so and no case pinned it | Resolution (a) of the review is taken: the behaviour stays and is stated, pinned and put before the person. It does not contradict the concept (“on the caller’s responsibility”); resolution (b) is weighed and left as a task of its own | D14 and “D14, weighed”; WD7; RC9; the parenthesis of WD4; RC2 (pointer); the new row of table 6.1 and the gaps of table 6.3; section 9, the rows for 200 C7, 200 C8, 204 HO2 and ST2.3, 204 RS4; KL15, with the form of GP1 and WR5 in which no request names anybody; A2 and A5 (section 15, and `docs/open-questions.md` with the plain words for an operator and choice (e)); section 1, out of scope; section 7, “The cancel path is not touched” | Cases 81 (a, b) and 82 (a, b, c), with exact lists; two assertions added to case 28; fault F35, which the designer seeded; the sentence added to the reading case 73; section N, the rows WD7 and RC9 |
| **P3-1:** WD3 omits that a loss by the time rule can answer `Ok(true)` now | Taken in | WD3; the first row of table 6.1 | Section N, row WD3 (cases 51 and 9) |
| **P3-2:** the row of 304 must say that the stub of 159 records a resume of a run with a cancel request | Taken in, with the reviewer's text | Section 4.5, last paragraph; section 9, the row for 159 RE4; section 10, the row of 304 | |
| **P3-3:** the task of words in the contracts is needed, not optional | Taken in | Section 4.5; section 9, the row for 013; section 10 (the new row and “needed, not optional”); A11 | |
| **P3-4:** what `PERO_FAILED_STEP` and `run_show` show in the state of GP1 and WR5 | Taken in, and that it takes two faults for a command to be told so | GP5; table 6.3; section 9, the row for 202 CV2 | Case 87; fault F40 |
| **P3-5:** R should say resume requests | Taken in | The words at the top (R); HF1 | |
| **P3-6:** NT5 is silent on pages that are cut and on addresses that are not listed | Taken in: both are read as the look-back reads them; the consequence is a known limit | The last paragraph of NT5; KL16 | Case 88 (an address that is not listed); the forms added to the unit case 60 (a cut page, an unlisted address); fault F41 |
| **P3-7:** KL3 and KL4 should name the shared output folder | Taken in | KL3, KL4 | |
| **P3-8:** say in RE7 that the permit is dropped while the marker of a finished run stays | Taken in | RE7; KL9; A8 | Case 19 (b), unchanged, already expects it |
| **P3-9 (i):** no case for the order of RE6, steps 3 and 4 before 6 | Taken in | | Case 83; fault F36 |
| **P3-9 (ii):** no case for an open attempt of `on_failure` that an adoption finds | Taken in | | Case 84; fault F37 |
| **P3-9 (iii):** no case for UP5 on a resumed step that is safe to restart | Taken in | | Case 85; fault F38 |
| **P3-9 (iv):** RE7 `NotFound` for a resting run has no case | Taken in, in another form than asked: see “Not taken in as asked” | RE7 (for which store the branch is there) | Case 86 (the answer that the file store gives, `NoRunState`); the form added to the unit case 58 (`NotFound`, with a bench store); fault F39 |
| **The note on point 3:** the design never records through `held::Shared`, although the row of the board expected it | Said in so many words | RC8; section 7, “`resume.rs` never records through `held::Shared`” | The sentence added to the reading case 66 |
| **The rows for the board** | The reviewer's texts, word for word: 304, 211, 212, the new `0NN-contracts-run-resume-words` (needed) and the new `2NN-engine-cancel-dropped-call` (backlog); the note on a resume of a driven run | Section 10 | |
| **207 is merged** | Section 8 is brought in line with the merged code, and the statements that said “before this task is developed” are changed | Section 8 (new title, “207, which is merged”); section 2; RN2; section 16 | Case 49, forms (a) and (b); the header; the reading case 74 |
| **“What nobody has verified”** | Case 49 and RN2 ran on the tree with 207, and so did every probe of design 1; what is still open is listed below and in section 16 | Sections 7 and 16 | |

### Not taken in as asked

- **Resolution (b) of F1** (the cancel settles a step that a resume wrote back) is not taken. It changes the run task of 204 and its frozen case 30; the seeded fault F35 showed that case failing. It is choice (e) of A2 for the person, and a task of its own if the person asks for it.
- **P3-9 (iv).** The review asked for a case of RE7 `NotFound` for a resting run, “reachable only by removing files”. The probe showed that it is not reachable so: the file store answers `Owned` for a run that its value holds, without a look at the files, so a resting run whose `run.json` is removed answers `NoRunState` and rests again. RE7 now says that, case 86 pins it, and the `NotFound` branch has a unit case with a store of the bench that loses a run (58).
- **P3-6, a page that was cut,** has a unit form only (60). An acceptance case would need more than thirty runs of a workflow whose state does not read.
- **No log line was added for D14.** The review did not ask for one, and the cancel path is not touched.

### Numbers

No statement and no case of iteration 1 has a new number. New: the decision D14; the statements WD7, GP5 and RC9; the limits KL15 and KL16; the acceptance cases 81 to 88 (section P of `test-cases.md`); the faults F35 to F42. Changed in place: case 28 (two assertions), case 49 (a second form), the unit cases 58 and 60 (forms), the reading cases 66 and 73 (one sentence each). “F1” is a finding in the review and a fault in list O of the test cases; the test cases say “F1 of design review 1” where they mean the finding.

### What ran in design 2

Everything ran in a scratch copy of the task branch at f7d5745 (main at 6495c0f, with 207): the tracked files, taken out of an archive into `target/design2-208/copy/`, with a build folder of its own, `target/design2-208/build/`, through `CARGO_TARGET_DIR`. Every cargo command had `--locked --offline`, ran in the background under a time limit of ten minutes, one at a time, and was awaited by its notification. On macOS only. In the test process only: no real wrapper was started, and the one fault was seeded against in-process targets. No cargo command ran in the crates of the worktree or in the main checkout. The `pero` binary was never started by hand. The scratch of the reviewer under `target/dr1-208/` was not read.

| What | Result |
| --- | --- |
| `ls -d ~/.pero` at the start and at the end | nothing found, both times |
| `df -h /System/Volumes/Data` before the first build | 89 GiB free |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked --offline`, alone, before any other run of the acceptance crate on that tree | 1 passed |
| The third probe target, `probe_resume3`, first run (11 cases) | 9 passed, 2 failed. Both were faults of the probe: one counted the sleeps from before the resume, and the wait of the take-up of the step that was written back is such a sleep; one read a launch through a helper of the frozen kit that is for a key that was launched once |
| `probe_resume3`, after the two corrections (11 cases), then with a case for a process that lives after all (12), then with a case for one step written back and one still lost and more assertions for case 49 (b) (13) | 11, 12 and 13 passed |
| `cargo test -p pero-engine --lib` against the prototype, with the 4 unit probes | 170 passed: the 166 of main and the 4 probes |
| The two probe targets of design 1 and the eight frozen in-process engine targets, in one command, first run | did not compile: one line of `probe_resume` matched `StepAlive` in the shape of the prototype of design 1 |
| The same after that line was changed: `probe_resume` (21), `probe_resume2` (25), `engine_core` (72), `engine_retries` (27), `engine_hooks` (64), `engine_adopt` (116), `engine_check` (48), `engine_cancel` (109), `engine_notice` (56), `engine_rerun` (75) | all passed: 46 probes and 567 frozen tests, no frozen file changed |
| The seeded fault F35 (in the scratch `run.rs`, `Driver::is_unsettled` also for the status `waiting_for_retry`): `probe_resume3`, `engine_cancel`, `probe_resume`, `probe_resume2` | `probe_resume3` (its 11 cases of that moment): `q1` (case 81 a) and `q2` (case 82, which ends at its form (a)) failed, each by the watchdog while it waited for the end of the run, and 9 passed; `engine_cancel`: case 30 failed in the same way, 108 passed; `probe_resume` and `probe_resume2`: 46 passed, so no case of design 1 caught it |
| After the fault was taken out: `probe_resume3` and `engine_cancel` | 12 and 109 passed |
| `cargo clean` with the scratch build folder | 16 023 files removed, 3.2 GiB |
| The fault F35 once more, after a new build, against the whole of `probe_resume3` (13 cases), because the probes of 81 (b) and 82 (c) were written after the first fault run | 4 failed, 9 passed: `q1` (81 a), `q1c` (81 b) and `q2` (82, at its form (a)) by the watchdog while they waited for the end of the run; `q2b` (82 c) on its stop requests, which were `request_stop P1` and `request_stop P2`. The form 82 (b) stands behind (a) in one probe and did not run against the fault. The fault was taken out of the scratch file again |
| `cargo clean` with the scratch build folder, a second time | 6 539 files removed, 1.3 GiB; the build folder is gone |

The prototype of design 2 is that of design 1, carried to the tree with 207, with `StepAlive { run, step: StepId }` as the specification has it. It still writes no log line and never answers `Gone`.

Which probe of `probe_resume3` ran which case (its start and the expectations that `test-cases.md` gives; the lists of events, the answers and the counts of questions, stop requests, sleeps and history queries of those cases were taken from what the probe printed or asserted):

| Cases | Probe |
| --- | --- |
| 81 (a) | `q1`; the contrast without a resume, `q1b` |
| 81 (b), and the assertions added to case 28 | `q1c` |
| 82 (a) and (b), and the contrast with the step still `lost` | `q2` |
| 82 (c) | `q2b` |
| 83 | `q4` |
| 84 | `q5` |
| 85 | `q6` |
| 86 | `q7` |
| 87 | `q8` |
| 88 | `q9` |
| 49 (a), also for a run that was adopted first; 49 (b) | `q3`, `q3b` |

### Where the probe of design 2 corrected what was written or read

- The wait of the take-up of a step that was written back is a sleep of the clock although its moment has passed. A case counts the sleeps from after the resume has been taken up (the fixture words of `test-cases.md`).
- An adoption makes the links of a rerun already. “Nothing stands at `OUT(RID, a)` before the call” holds for a run that is resumed from disk, which is what case 49 (a) is.
- With the file store a resting run is never answered `NotFound` (RE7, case 86).
- No case of design 1 failed under the fault F35: the cancel of case 28 meets a process that is gone, so the lists are the same with and without the settling. Case 28 now also asserts the stop requests and the questions.

### What was only read in design 2, and what was not run

- **Read:** `design-review-1.md` in full; of the merged 207, `run.rs` (`Driver::run`, `link_reused`, the check at a start), `error.rs` (`RerunError`), `lib.rs`, and the names of the functions of `attempt.rs`; of 204, the statements ST2, MK1, HO1 to HO3, RS4 and HK11, ruling 1 of its code review 1, and `Driver::is_unsettled`; 200 C7 and C8; 202 CV2 and HS3 to HS6; `notify.rs`; of `pero-state`, the page of the run list (`cut`, `unlisted`, the number of addresses that one call examines) and `take_run` of the file store; 159 RE1 to RE5, M2 and M10.
- **Searched only:** the specifications of 205 and 206, for a resume; neither names one. `rerun.rs` and `engine.rs` of 207, for the names that section 8 cites.
- **Not built in the prototype:** the log lines; `Gone`; an error of the history, a page that was cut and a row of unlisted addresses at the look ahead; the unit cases 53 (second form) and 55 to 63 as they are written.
- **Not run:** the two cases with a real wrapper (50 and 51) and TX1, of which nothing was prototyped; anything on Linux; `cargo clippy` and `cargo fmt` on the prototype; the whole acceptance crate; the targets with a real wrapper; `scripts/check.sh`; the faults F36 to F42.
- **Still verified by the designer's prototype alone:** the rule of the failure hook with R (HF2 to HF6) and the look ahead (NT3 to NT6). The reviewer of design 1 read them and did not run them.
- **Not read:** `docs/later.md`; the scratch of the reviewer.

### How the scratch was made, and slips

- The copy was made with `git archive` of the head of the task branch into `target/design2-208/tree.tar` and `tar -xf` into `target/design2-208/copy/`. The files of the prototype and the two probe targets of design 1 were carried over from `target/design1-208/copy/` with `cp`, and then changed with the file tools. `target/design2-208/base/` holds the engine sources of the tree of design 1, taken out of its archive for a comparison. Every new file and every change of a scratch file was made with the file tools; no content was written with a shell redirect. The output of the commands went to log files by a redirect.
- The logs were searched with `grep` through the shell, as in design 1, and read with the file tool where more than the result lines was needed.
- One slip: while the last run was under way, a waiting command with a shell loop and a sleep was started in the background, against the rules for commands (no shell loop, wait by the notification). It was stopped at once by its task id; it had touched nothing but read a log. The run itself was awaited by its notification.
- No command was refused.

### Left on disk by design 2

All of it under the git-ignored `target/` of the task worktree, beside what design 1 left (below); nothing of it can be removed without `rm`:

- `target/design2-208/copy/`: the scratch copy with the prototype and the three probe targets.
- `target/design2-208/base/`: engine sources of the tree of design 1.
- `target/design2-208/tree.tar`: the archive from which the copy was made.
- `target/design2-208/logs/`: ten logs of the runs above.

The scratch build folder was emptied with `cargo clean`, twice, and no longer exists. No process of this session is left: every run ended by itself, and the one waiting command of the slip above was stopped by its task id.

## Design, iteration 1

### What was written

- `tasks/208-engine-resume/spec.md` and `tasks/208-engine-resume/test-cases.md`.
- The section `## 208-engine-resume` at the end of `docs/open-questions.md`, with the assumptions A1 to A13; A1 to A4 are for the person.
- This file.

No product code, no test and no contract was changed. Nothing under `crates/` or `tests/` of the worktree was touched.

### What ran

Everything ran in a scratch copy of the task branch (main at a2f0d1e, without 207): the tracked files, taken out of an archive into `target/design1-208/copy/`, with a build folder of its own, `target/design1-208/build/`, through `CARGO_TARGET_DIR`. Every cargo command had `--locked --offline`, ran in the background under a time limit, and was awaited by its notification. On macOS only. In the test process only: no real wrapper was started by a probe, and no fault was seeded against a target with a real wrapper. No cargo command ran in the crates of the worktree or in the main checkout. The `pero` binary was never started by hand.

| What | Result |
| --- | --- |
| `ls -d ~/.pero` at the start and at the end | nothing found, both times |
| `df -h /System/Volumes/Data` | 127 GiB free at the start, 117 GiB before the first build |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone, before any other run of the acceptance crate on that tree | 1 passed |
| The probe target `probe_resume` (21 cases) against the prototype | 21 passed, after one case of the probe was corrected (below) |
| The probe target `probe_resume2` (25 cases) against the prototype | 25 passed: 21 in one run of the whole target together with `probe_resume`, the last 4 (added afterwards) in a run by their names. Two cases were corrected before (below) |
| 4 unit probes on the bench of the crate (`resume_probe`) | 4 passed, after one compile error of the probe was fixed |
| The seven frozen in-process engine targets against the prototype: `engine_core` (72), `engine_retries` (27), `engine_hooks` (64), `engine_adopt` (116), `engine_check` (48), `engine_cancel` (109), `engine_notice` (56) | 492 passed, no file of them changed |
| `cargo test -p pero-engine --lib` against the prototype, without the unit probes | 146 passed, as on main |
| `cargo clean` with the scratch build folder | 14 273 files removed, 2.9 GiB; the build folder is gone |

The prototype: `resume.rs` with the call in a task of its own, the loop over the four places of a run in the list and the take-up in the order of RE6; `ResumeError`; R in the run task with the rule of HF2; the branch of NT3 to NT5 in the close; the look ahead in `notify.rs`. It differs from the specification in one place: its `StepAlive` carries a `StepKey` and the number of the attempt, where the specification has a `StepId`. It writes no log line and never answers `Gone`.

Which probe ran which case of `test-cases.md` (its start and its main expectation; not every assertion of the case):

| Cases | Probe |
| --- | --- |
| 1 | `p1` |
| 2 | `p8`, `p45` |
| 3 | `p33` (a run that an adoption holds), `p40` (a clone) |
| 4 | `p10`, `p24` |
| 5 | `p12` |
| 6, 7 | `p27`, `p26` |
| 8 | `p2`, `p43` |
| 9, 10, 11 | `p10`, `p11`, `p30` |
| 12, 13 | `p39`, `p16` |
| 14 to 17 | `p6`, `p23` |
| 18 | `p29` |
| 19, 20 | `p14`, `p44`, `p42` |
| 21, 22 | `p23` |
| 23 | `p22` |
| 24, 25 | `p9`, `p24` |
| 26, 27 | `p6`, `p14`, `p42`, `u4` |
| 28, 29 | `p7`, `p28` |
| 30, 31 | `p40`, `u2`, `p4b`, `p41` |
| 32, 33 | `p3a`, `p3b` |
| 34 | `p4c`, `p37` |
| 35, 36 | `p4a`, `p4b`, `p32` |
| 37, 38, 39 | `p25`, `p36`, `p34` |
| 40, 41 | `p5a`, `p5b`, `p32` |
| 42, 43 | `p5c`, `p18`, `p20` |
| 44, 45, 46 | `p21`, `p19`, `p33` |
| 47 | `p31` |
| 48 | `p38` |
| 52, 53 (its first form), 54 | `u1`, `u2`, `u3` and `u4` |

Where a probe ran a case, the lists of events, the stored states, the answers and the counts of questions and of history queries that `test-cases.md` gives for it were taken from what the probe printed or asserted. What a case says beyond that, such as the bytes of the run context, was written from the specification and ran nowhere.

### Where the probe corrected the design

- The run task can act before `resume` answers. No statement says that nothing has happened at the answer (RE9), and a case asserts “at the answer” for the two writes of the call only (TC5).
- The steps that are ready ask the gate before the steps that were written back. No order is promised between the two groups (UP4).
- The seeding store removes the marker together with a finished state. Case 19 therefore seeds a running run and replaces `run.json`.
- The store removes a marker that a creation left by itself, in `take_run`. The engine removes no marker in `resume` (RE6.1, RE7).
- A workflow copy with other bytes than the context names is a read error of the store, not `Workflow`. `Workflow` needs a copy that has the hash and fails the check (RE6.8, case 22).
- Sixteen history queries take more turns of the runtime than `Fixture::settle` gives. A probe that counted turns ran into the watchdog; a case awaits the launch that it expects, or the end of the run when it expects none (TC5, the fixture words of `test-cases.md`).
- `StopError` and `StopRequest` are items of `pero_wrapper`, not of `pero_engine`. The launcher of case 11 names them from there.

### What was only read, and what was not run

- **207** is not on the task branch. Read through `git show task/207-engine-rerun-reuse:<path>`, without a checkout: its specification, its design review 2, its code review 1 (at eedabcf), and of its code the run task (`run.rs`: the links before the take-up in `Driver::run`, the check at a start). Its `rerun.rs`, `engine.rs`, `attempt.rs` and `error.rs` were not read; what the specification says of them is from the code review. Case 49 and RN2 lean on that code and ran nowhere. The prototype was not built on a tree with 207.
- **The two cases with a real wrapper** (50 and 51) were not prototyped. The two frozen kits that they take in were read: that `FileStore::new` over the data root of the sandbox and the public items of both kits are enough for the seeding of case 51 was read, not built.
- **Not built in the prototype:** `StepAlive` with a `StepId`; the log lines; `Gone`; an error of the history at the look ahead; the unit cases 53 (second form) and 55 to 63 as they are written.
- **Not run:** anything on Linux; `cargo clippy` and `cargo fmt` on the prototype; the whole acceptance crate; the targets with a real wrapper; `scripts/check.sh`.
- **Read:** the statements of the specifications of 200 to 204 that this task cites, section 9 of 203, the code review 1 of 204, design review 1 of 202 (F7) and code review 1 of 202 (finding 4), the code of `crates/pero-engine/src/` on main (`run.rs`, `held.rs`, `cancel.rs`, `adopt.rs`, `run/close.rs`, `engine.rs`, `error.rs`, `notice.rs`, `launch.rs`, `notify.rs`), the three frozen kits that the new target takes in, the contracts of the request, the run state and the answer, and the sections of the concept on runs that need attention, hooks and notifications.
- **Read in part only:** the design reviews 1 and 2 of 203 and of 204 (every place that names 208 or a resume, found by a search, and the rulings for the rows); the specifications of 205 and 206 (neither names a resume; 205 forbids a workflow with a `check` in the targets of this task, which TC9 keeps); `tasks/159-api-stub-run-changes/spec.md` (RE2, M2, M10); the test cases of 203 and of 207; the kits of `engine_hooks` and `engine_check`; the cases of `engine_cancel_real`.
- **Not read:** `docs/later.md`. No decision of this task touches a later feature.

### The notes of the main session on 207

The main session sent, during the design, what the code review of 207 found in the code as built. Each point was checked against the code review and the run task of 207 and is in the specification, section 8: the links of 207 LK1 in `Driver::run` directly before the take-up, also for the run task of a resumed run; the member `needs` of `Command`, which this task never sets because it builds no command; the check of 207 LK3 at every start, also of a resumed step (KL14); a `reused` state that is written once and never started (RN1, case 48); a run that needs attention as no base of a rerun (RN3); `create_run` as the one creation path, which this task does not use.

### Slips of this session

- Three probe cases were appended to a scratch file under `target/design1-208/copy/` with a shell redirect and not with the file tool. It was no file of the repository; every later change of that file was made with the file tool.
- Copies of files of the branch of 207 were written under `target/design1-208/read/` with `git show … > file`, and the logs were searched with `grep` through the shell.
- No command was refused. One search failed inside the search tool for the size of its pattern and was made again with a simpler one.

### Left on disk

All of it under the git-ignored `target/` of the task worktree; nothing of it can be removed without `rm`, so it stays for the main session's report:

- `target/design1-208/copy/`: the scratch copy with the prototype and the two probe targets.
- `target/design1-208/tree.tar`: the archive from which the copy was made, 34 MB.
- `target/design1-208/read/`: five files read from the branch of 207.
- `target/design1-208/logs/`: fifteen logs of the runs above.

The scratch build folder was emptied with `cargo clean` and no longer exists. No process of this session is left: every run ended by itself.
