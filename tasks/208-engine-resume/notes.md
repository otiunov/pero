# 208-engine-resume: notes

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
