# 204-engine-cancel: notes

## Design 1

Written by the designer: `spec.md`, `test-cases.md`, this section, and the section `## 204-engine-cancel` of `docs/open-questions.md`. No production code and no test was written in the tracked tree.

### What was read

`CLAUDE.md`; the concept on stopping, run statuses, needs attention, lost steps, hooks and notifications; sections 7, 8 and 10 of the 200 specification; section 7 of the 201 specification; sections 5 and 7 of the 202 specification; the 203 specification with its statements AD, TU, WA, LS, CT, RG, AC and K; the merged engine (`engine.rs`, `held.rs`, `adopt.rs`, `run.rs`, `run/close.rs`, `pending.rs`, `watch.rs`, `launch.rs`, `error.rs`); `crates/pero-wrapper/src/adopted.rs` and `launcher.rs`; the store interface; the contract types of the run state and of the request; the stub of `run_cancel` in `pero-api`; the frozen support files and kits of `engine_core`, `engine_hooks`, `engine_adopt`, `engine_core_real`, `engine_adopt_real` and the stop case of `wrapper_grace_group`.

Not read: the worktrees of 205 and 206. What the design knows of them is on the row.

### The ten points of the start message, and where each is settled

| Point | Where |
| --- | --- |
| 1. The interface, the answer, the errors, 304, who writes the request, a restart | spec 4.3, 4.4, 4.7; 5.1; 5.2 (RQ1 to RQ7) |
| 2. The table of the states of a step | spec 6.1, with 5.3 to 5.6 |
| 3. The table of the states of a run, the final states, the order of the writes | spec 6.2, 6.3, with 5.7 to 5.10 |
| 4. Hooks and notifications | spec 5.11; D9, D10; A1 and A2 in the open questions |
| 5. Time | spec 5.12; TC1 and TX1 for “no test may only hang” |
| 6. The replacement of 203 AD6 and the frozen tests | spec 5.10 and section 9 |
| 7. The shape in the code and the probe | spec section 7; below |
| 8. The rows of later tasks | spec section 11 |
| 9. The test cases | `test-cases.md`; spec section 13 |
| 10. Size | spec section 12: not split; one follow-up row |

### The notes of the row, and how each is answered

| Note | Answer |
| --- | --- |
| 200 design review 1, finding 13: a start sequence that waits holds the whole run, including recording a cancel | `cancel` records and answers without the run task (CA8, RQ1); the run task acts when the sequence has ended (TR4); cases 10, 15, 16 |
| Finding 10: `wrapper_is_alive` before `cancelled` for a lost attempt | HO1 to HO3, through `StepLauncher::is_alive`; cases 24, 25, 38 to 40 |
| Finding 5: no wider bounds, no new required trait methods | DC1, DC2; the probe ran the eight frozen targets |
| 201: CN1, CN2, CN7 bind; CN3, CN4, CN6 are proposals | all confirmed: ST1, ST2.4, HO1; MK1, EN3, RS3 |
| 202: HC1 to HC3 bind, HC2 as F8; HC4 to HC6 are proposals | HK1 to HK3; HC4 and HC6 confirmed (HK7, HK3); HC5: `always` runs (HK4) |
| 202 F3: a run that notified `failed` and is then cancelled | it says nothing (HK8); a question for the person (A2) |
| `always` against “hooks run every time” | D9, HK4 to HK6; a question for the person (A1) |
| 203 design review 1: the list, AC1 to AC6, AD6, a watched attempt, a restart after a loss, a run that `adopt` refuses | section 7; ST2.2, ST5, HO1; 5.10; MK1; 5.8, 5.9, KL6, KL7 |
| 203 design review 2: a lost step whose wrapper may live | its process is asked to stop before the run is written `cancelled`, and it is settled (ST2.3, HO2, HO3) |
| 205 design review 1: CC1 to CC4 bind, CC5 and CC6 are proposals, how long | spec section 8; both confirmed (D14); up to the limit of a check for each ended attempt |
| 203 code review 1: the list cannot hand a resting run back; the permit has no type; unit tests hang | section 7; 13.4 and case 85 (a time limit on every run) |

### The probe

A scratch copy of main at 5f5a608 under `target/design1-204/copy` (a `git archive` of the head, unpacked), with a build folder of its own under `target/design1-204/build`. Every build and test ran with `--locked --offline`, on macOS.

What was built in the copy, in `crates/pero-engine/`: `cancel.rs` (new); `held.rs` rewritten with the three places and the take-back; `launch.rs` with `StepLauncher::request_stop`; `engine.rs`, `run.rs` and `run/close.rs` with the shared run state, the turns, the cancel turn, the cancel close and the last look; `adopt.rs` without the refusal of AD6; `Cargo.toml` with the feature `sync`. And one test target, `tests/acceptance/tests/engine_cancel_probe/main.rs`, with six cases and a launcher of its own around the recording launcher of the frozen support file.

What ran, and what it showed:

| Command | Result |
| --- | --- |
| `cargo build -p pero-engine` | passed, no warning |
| `cargo test -p pero-acceptance --test engine_cancel_probe` | first run: 4 passed, 2 failed, both on wrong expectations of the probe's own tests (the helper `names_after` leaves out the named event; a test ended an attempt before the run task had made its turn); after the two corrections: 6 passed |
| `cargo test -p pero-acceptance --no-fail-fast --test engine_core --test engine_retries --test engine_hooks --test engine_adopt` | `engine_core` 72 passed; `engine_retries` 27 passed; `engine_hooks` 64 passed; `engine_adopt` 116 passed and 1 failed: `adopting::case_07_a_run_with_a_cancel_request_is_not_adopted`, at its assertion, because the prototype answers `Ok(Driven)` |
| `cargo test -p pero-acceptance --no-fail-fast --test engine_core_real --test engine_retries_real --test engine_hooks_real --test engine_adopt_real`, under a time limit of 40 minutes, not interrupted | 8, 2, 3 and 3 passed |

Two things the probe taught the design:

- The fixture of the frozen support file fails, when it is dropped, every test whose list of events holds a stop. So a launcher that records a stop through the recording launcher cannot be used in a cancel test; the launcher of the new target keeps its own list (TC3).
- After `cancel` has answered, the run task has not acted yet. A test that ends an attempt at once tests the end before the turn (case 20), and a test about a stop must await the stop first (TC7).

### A note for the acceptance test author

The processes of the frozen support file and of the frozen kits have start texts that are valid for `pero_platform::ProcessStart` (`stand-in`, `seed-1`, `kit`). So the body of `StepLauncher::request_stop` would ask the operating system about them. Their ids cannot be those of a process with such a start, so nothing would be signalled, but no case of `engine_cancel` may rest on that: the launcher of the kit overrides the method (TC3.2).

### For the design reviewer

- **A ruling is asked on section 9 of the specification:** the removal of case 7 of 203 from `tests/acceptance/tests/engine_adopt/adopting.rs` (lines 457 to 485, and the imports in lines 8 and 17), made by the acceptance test author of this task.
- **The follow-up row** of section 12 (`2NN-engine-cancel-check-cases`) goes on the board only when the review confirms it.
- Four assumptions are questions for the person (A1 to A4). None blocks the task: each has a default, and another answer changes the statements that the entry names.

### Left on disk

Under `target/design1-204/` of the task worktree, which git ignores: the scratch copy `copy/`, the archive `tree.tar`, the logs `build-engine.log`, `probe-1.log`, `probe-2.log`, `probe-3.log`, `probe-real.log`, and `run.diff`. The build folder `build/` was cleared with `cargo clean` and is gone. Nothing was removed with `rm`. No process of a test run was left: a look at the process list for the scratch folder found none.

### What was run, what was not, and what nobody has verified

**Run:** the four commands of the table above, in the scratch copy, on macOS; `cargo clean` of the scratch build folder; `git status` of the task worktree; a look for `~/.pero` at the start and at the end of the session, which did not exist either time. The run of the real targets and the last run of the probe target were started under `timeout`; the first runs of the in-process targets ran in the foreground under the limit of the command tool, and each ended by itself in under a minute.

**Not run:** anything on Linux, and no container; `cargo clippy` and `cargo fmt` on the prototype; the unit tests of `pero-engine` against the prototype (the prototype dropped the unit tests of `held.rs`, and those of `adopt.rs` that name AD6 would fail); the whole acceptance crate; `scripts/check.sh`; the `pero` binary by hand.

**Not built in the prototype**, so shown by no run: 200 C5 for an entry (EN8); the give-up in `adopt` (AP4); the exception of HO2 (the prototype settles every lost step); the take-up of RS3 in full (the prototype asks for steps and waits for retries, and drops both at the turn); the tie of QR1; CA3 after a refused last write; “`is_alive` is not asked” of EN5; HO4; `CancelError::NotActive`; the give-up of a run that rested. Of the 66 acceptance cases, only what the six cases of the probe cover ran in any form (about the cases 1 to 4, 11, 16, 18, 36, 38, 50 and 52, each in a shorter form); the others were written from the design and ran nowhere.

**Verified by nobody:**

- That a real wrapper that receives the termination signal before it has installed its handling ends by the signal 15 without a result, on macOS and on Linux. 120 section 10 says so; EN4 rests on it; no test of this design starts such a wrapper.
- The three cases with a real wrapper (64 to 66): nothing of them was prototyped. In particular whether the command of case 65, which ignores the termination signal, is ended by the kill of the group within the watchdog of the harness on a slow machine.
- That the design stays right beside 205 and 206 as they are in code: the designer did not read them. Section 8 of the specification rests on the row alone.
- That `within` of the harness returns without giving way once its future is ready, on which the cases 20, 24 (second form) and 37 rest. The probe saw it once, by accident (its sixth case), on macOS.
- The line numbers of section 9 of the specification were read from the file at 5f5a608; a change of that file on main before step 2a moves them.
- The sizes of section 12 are estimates.

## Design 2

Written by the designer after `design-review-1.md` (changes requested: three P2, thirteen P3): `spec.md`, `test-cases.md`, this section, and the section `## 204-engine-cancel` of `docs/open-questions.md`. No production code and no test was written in the tracked tree, and no file under `tests/acceptance/` was changed.

### The update from main

Before any edit the task branch was updated from main at 1133b0d, which holds 205: `git fetch origin`, then `git merge --no-ff origin/main`, a merge commit (759d998), no rebase. The merge was clean; `docs/open-questions.md` merged by itself.

### The findings of design review 1, and how each is answered

| Finding | Answer |
| --- | --- |
| F1, P2: the engine of a main that is gone | Answered. The design is written against main with 205: six type parameters in 4.3 and DC1, with the sentence on the trap of a block that leaves `C` out; section 2 and section 8 rewritten; the behaviour of a cancel with a check is this task's own (5.15, XC1 to XC6; D14, TR4, EN1, EN3), with the cases 88 to 91 in `engine_cancel`, on the scripted checker of the frozen check kit taken in with `#[path]` (TC2, TC2a); unit case 105 calls `cancel` on an engine with every `with_…` called, and case 88 does so in the acceptance target with no type parameter at its default. The follow-up row is withdrawn, and none is proposed. |
| F2, P2: a cancel close that a restart interrupts | Answered with one rule and its price (D17, HK11): an `always` entry is asked to stop only by the run task that started it, when the request found it running (HK1); no run task asks one to stop through its process, so a take-up with the request watches an open one to its end and settles a lost one. The price, in HK11, KL2 and the entry A1: an `always` entry of a cut-short close whose stop had not gone out runs to its end. HK12 is the table of every entry state that a take-up with the request finds; the cases 92 to 95 seed each of them; 6.3 says what follows a death in each step. |
| F3, P2: five statements without a case | Answered, a case for each: CA4 is unit case 106 (a store whose reads give way; the case says why no acceptance test can see it); MK3, second sentence, is case 96; GU3 and GU4 for a run that rested are case 97; CA7 after `Err(Write)` for such a run is case 98, with RQ4 in form (a) and GU5 in form (b); AP4, last sentence, is case 99; HK9, last sentence, is case 100. |
| F4, P3: the gate while `run_again` or `step_again` has not answered | Answered: ST1 drops no request of `step_again`; ST2.2 holds for every open attempt that the take-up found, permit or not; HO1 counts an attempt that still waits for its permit; RS2 says that the request does not end the wait at `Gate::run_again`; KL12 is the limit; case 101 has the gate by hand. |
| F5, P3: a launch that fails after the request | Answered: EN9, and case 102. |
| F6, P3: one stop request for a command | Answered: the head of ST2 and HO4 say that the two together ask a command at most once in a run task. |
| F7, P3: an entry that HK1 stopped and whose wait answers an error | Answered: 202 CU1 holds for every entry that a cancelling run task started (HK9), HO4 is for steps only, 202 CU2 is not applied to a cut-short attention close; case 103. |
| F8, P3: the boundary of 200 C5, and section 10 | Answered: EN4 says that a watched attempt whose wrapper is gone without a result is `lost`, and why (KL14, A12); case 104; section 10 has the lines for 200 C5, C6 and C7, C8, and 013 B6, with 4.7 for what 304 carries. |
| F9, P3: the exact form of the frozen change | Answered: section 9 of the specification, the paragraph “One frozen test changes” of the test cases and the entry of the open questions each have the form of the ruling, lines 8, 17 and 18, with the five checks. |
| F10, P3: an entry that stays `waiting` | Answered by taking the rule of a step (D18, HK2, TR2.4, TR5): the start of an entry is ended after its lookups and before its open attempt, so no hook command starts after that look; the entry keeps `waiting` with no attempt, which HO7 names for 207 and the dashboard (KL13, A11); case 57 (a), and 57 (b) for an entry whose open attempt is written. |
| F11, P3: the last look and the budget of a task | Answered: RQ5 and section 7 say that the looks are made while the order of the writes is held; reading case 80 says so and says why unit case 69 cannot show it. |
| F12, P3: `cancel` of a driven run completes without giving way | Answered: the last sentence of CA8, with the budget named; case 37 asserts it and says that it rests on it. |
| F13, P3: the features of `tokio` | Answered: the product code uses `tokio::select!`, so `macros` and `sync` move under `[dependencies]`; section 7, section 14 and reading case 79 give the two lines of the manifest. |
| F14, P3: command case 83 | Answered: case 83 runs the in-process target, case 108 the target with real wrappers in a second command with its own limit; TC12 says the order. |
| F15, P3: smaller gaps | Answered: a `StopFn` that answers an error is the second form of case 28; `CancelError::Take` is unit case 74; LG3 is unit case 76; “the workflow record was not read” is asserted in the cases 1, 38 and 46, and “each at most once” in unit case 74 with a counting store, because the recording store of the harness counts only the reads of the record; the branch of the downcast is in section 7 and is reading case 107. |
| F16, P3: the entries A1 and A2 | Answered: each entry says what every choice does, its price, and which cases freeze the default. A1 says that an `always` command that runs at the cancel is stopped and not run again, and has the rule of F2 with its price and a choice (d) for the opposite rule. A2 says that the next failure notifies `failed` again and that case 58 freezes the default. |

No finding stays open.

### What else changed

- GU5 and AP4 say what follows a refused write of a run that is given up: a later call gives it up again, with the stop requests once more. 4.6 says that `AdoptError::Write` also covers that write.
- HK11 names a third `always` entry that the rule leaves running: one that an adoption had found open before the request came (case 92, form (c)).
- The statements TR1, TR3 and DC3 are now named by a case (1, 13 and 78).

### Counts

94 behaviour statements in section 5 (85 in iteration 1; new: EN9, HK11, HK12, XC1 to XC6), 13 statements on the harness (TC) and 6 on real processes (TX), 14 known limits, 18 decisions, 14 assumptions of which 4 are for the person. 108 cases: 80 acceptance cases in the test process (1 to 63, 88 to 104), 3 with a real wrapper (64 to 66), 12 unit (67 to 76, 105, 106), 7 reading (77 to 82, 107), 6 command (83 to 87, 108). Iteration 1 had 87.

### The probe of iteration 2

A scratch copy of the task branch at 759d998 under `target/design2-204/copy` (a `git archive` of the head, unpacked), with a build folder of its own under `target/design2-204/build`. The prototype of iteration 1 was carried over to the engine with six type parameters: each changed file by a three-way merge of main's file, the old main's file and the prototype's file (`git merge-file -p`, its output written to the file of the copy; four conflicts, in `run.rs` and `lib.rs`, resolved by hand), and the new files by copying them. Then, by hand: the `impl` block of `cancel` with six parameters; in the end sequence, the read of the request after the await of the check; the exception of HK11 in the stops of the turn. The probe target got six more cases: three of a cancel with a check on the scripted checker of the frozen check kit; one on an engine with the recording gate, the recording history of the frozen hooks kit and the scripted checker; two that seed a run with the request through the seeding of the frozen adopt kit.

Every build and test ran with `--locked --offline`, on macOS, under `timeout`, with its output in a file.

| Command | Result |
| --- | --- |
| `cargo build -p pero-engine` | passed, no warning |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first | passed |
| `cargo test -p pero-acceptance --test engine_cancel_probe`, first run | 8 passed, 1 failed, on a wrong expectation of the probe's own ninth case: it expected no stop, and the turn calls the stop handle of an attempt whose wrapper has ended and whose end is not recorded yet. The design says so now (XC6, ST2.1) |
| `cargo test -p pero-acceptance --no-fail-fast --test engine_cancel_probe --test engine_core --test engine_retries --test engine_hooks --test engine_adopt --test engine_check` | probe 9 passed; `engine_core` 72; `engine_retries` 27; `engine_hooks` 64; `engine_check` 48; `engine_adopt` 116 passed and 1 failed, `adopting::case_07_a_run_with_a_cancel_request_is_not_adopted`, the test that the ruling withdraws |
| `cargo test -p pero-acceptance --no-fail-fast --test engine_core_real --test engine_retries_real --test engine_hooks_real --test engine_adopt_real`, under a time limit of 40 minutes, not interrupted | 8, 2, 3 and 3 passed |
| `cargo test -p pero-acceptance --test engine_cancel_probe`, after the exception of HK11 and the three last cases | 12 passed, no warning |
| `cargo test -p pero-acceptance --no-fail-fast --test engine_core --test engine_retries --test engine_hooks --test engine_adopt --test engine_check`, after that change | 72, 27, 64 and 48 passed; `engine_adopt` 116 passed and case 7 failed, as before |

What the probe showed: the shape with six type parameters compiles beside the nine frozen engine targets, and no frozen case but case 7 of 203 sees it; the frozen support file and the three frozen kits (`engine_check`, `engine_hooks`, `engine_adopt`) can be taken in with `#[path]` in one target, and an engine of that target can be built on the fixture of a frozen kit with a launcher of its own; `cancel` is there on an engine with none of its type parameters at its default; nothing is stopped or marked while a check is held; an attempt whose check fails after the request is `failed` with no wait for a retry; two ended attempts are checked one after another before `cancelled`; an `always` entry that a take-up with the request finds open is watched to its end with no stop request, and an open entry of `on_success` is asked once.

### A note for the acceptance test author

- The recording history and the seeding are reached through the public members of the frozen kits: `Bench { fx, history, .. }` of the hooks kit and `Kit { fx, history, .. }` with `seed_with` of the adopt kit. An engine of `engine_cancel` is built on that `fx` with the launcher of this target's kit; the launchers and the engines of the frozen kits are not used (TC2).
- The engines of the frozen check kit have the recording launcher. The cases 88 to 91 build their engine with the launcher of this target's kit and give it `Scripted::new(&fx, …)` with `with_checker` (TC2a).
- A seeded run state with the request is `run_state(status, None)` of the frozen support file with one `RunRequest` pushed, written through `seed_with`.
- The change of the frozen file of 203 is in section 9 of the specification, word for word as design review 1 ruled it.

### Left on disk

Under `target/design2-204/` of the task worktree, which git ignores: the scratch copy `copy/` (with the prototype and the probe target), `base/` (six files of the old main, the bases of the three-way merge), the archive `tree.tar`, and the logs `build-engine.log`, `run-case67.log`, `probe-1.log`, `probe-2.log`, `probe-3.log`, `probe-4.log` and `probe-real.log`. The build folder `build/` was cleared with `cargo clean` (3.1 GiB) and is gone. What iteration 1 left under `target/design1-204/` is still there. Nothing was removed with `rm`. No process of a test run was left: a look at the process list for the scratch folder found none.

### What was run, what was not, and what nobody has verified

**Run:** `git fetch origin` and the merge of `origin/main`; the seven commands of the table above, in the scratch copy, on macOS, each under `timeout`, the targets with real wrappers only after the in-process targets were green but for the one expected failure; `df` before the builds (68 to 70 GB free); `cargo clean` of the scratch build folder; a look for `~/.pero` at the start and at the end of the session, which did not exist either time.

**Not run:** anything on Linux, and no container; `cargo clippy` and `cargo fmt` on the prototype; the unit tests of `pero-engine` against the prototype; the whole acceptance crate; `scripts/check.sh`; the `pero` binary by hand. The four targets with real wrappers were not run again after the exception of HK11 was added to the prototype; that change is in the stops of the cancel turn, which no frozen target reaches.

**Not built in the prototype**, so shown by no run. Of iteration 2: the cells of the table of HK12 other than an open `always` entry and an open entry of `on_success`; the end of an entry's start (HK2 as D18 has it: the prototype still launches an entry whose first state is written); EN9; the watched attempt of EN4 that reads `lost`; the stop before the answer of `Gate::step_again`; 202 CU1 in a cancelling run (HK9); the look under the order of the writes as RQ5 now has it. Of iteration 1, still: EN8; AP4; the exception of HO2; RS3 in full; the tie of QR1; CA3 after a refused last write; “`is_alive` is not asked” of EN5; HO4; `CancelError::NotActive`; the give-up of a run that rested. Of the 80 acceptance cases in the test process, what the twelve cases of the probe cover ran in a shorter form (about the cases 1 to 4, 11, 16, 18, 36, 38, 50, 52, 88, 90, 91, 92 (a) and 95 (c)); the others were written from the design and ran nowhere.

**Verified by nobody:**

- The three cases with a real wrapper (64 to 66): nothing of them was prototyped.
- The cases 93, 94 and 96 to 104, and the forms of 92 and 95 that the probe does not have: they rest on statements that the prototype does not build.
- That `cancel` of a driven run completes without giving way in product code (CA8), on which case 37 rests. Design review 1 measured a lock of `tokio` and `within`; the probe passed the short forms of the cases that rest on it.
- Linux. Design review 1 saw on macOS that a wrapper that gets the termination signal before it handles it ends by the signal 15 without a result; which of the two outcomes Linux takes nobody has seen.
- The sentence in the row of 300 on an ignored termination signal: design review 1 reasoned it and did not test it.
- The fit with 206 in code, beyond its pattern and its unit case 33, which were read on its branch.
- The sizes of section 12 are estimates.

### Slips and refused commands

No command was refused. Three things that a reader may count as slips: the scratch copy was built with `git merge-file -p` and `cp`, whose output went into new files of the scratch folder, and not with the file tools alone; the in-process targets were green but for case 7 of 203, which must fail against the prototype, when the targets with real wrappers were started; one look at the process list (`pgrep -fl`) was made at the end, and it signalled nothing.

## Acceptance tests

Written by the acceptance test author in step 2a, from `spec.md`, `test-cases.md`, `design-review-1.md` and `design-review-2.md`. No product code was written on the branch: nothing under `crates/` changes in these commits. No implementation of this task was read: not the prototypes of the designer under `target/design1-204/` and `target/design2-204/`, and not the probes of the reviewers under `target/dr1-204/` and `target/dr2-204/`.

### The update from main

`git fetch origin` and a merge of `origin/main` (d379afc, with task 206) into the task branch: the merge commit is 3e80118, and it was clean.

### Files

Changed, one frozen file of task 203, by the ruling of design review 1 that design review 2 confirmed (specification, section 9):

- `tests/acceptance/tests/engine_adopt/adopting.rs`: the test `case_07_a_run_with_a_cancel_request_is_not_adopted` and its section comment are removed (lines 457 to 485 of the file on main), and the import lines 8, 17 and 18 are as section 9 gives them. Commit 6ca5751.

Added, the in-process target `engine_cancel` (105 tests):

- `tests/acceptance/tests/engine_cancel/main.rs`
- `tests/acceptance/tests/engine_cancel/kit.rs`
- `tests/acceptance/tests/engine_cancel/answers.rs`
- `tests/acceptance/tests/engine_cancel/steps.rs`
- `tests/acceptance/tests/engine_cancel/watched.rs`
- `tests/acceptance/tests/engine_cancel/found.rs`
- `tests/acceptance/tests/engine_cancel/queued.rs`
- `tests/acceptance/tests/engine_cancel/resting.rs`
- `tests/acceptance/tests/engine_cancel/undriven.rs`
- `tests/acceptance/tests/engine_cancel/hooks.rs`
- `tests/acceptance/tests/engine_cancel/rest.rs`
- `tests/acceptance/tests/engine_cancel/checks.rs`
- `tests/acceptance/tests/engine_cancel/entries.rs`
- `tests/acceptance/tests/engine_cancel/refused.rs`
- `tests/acceptance/tests/engine_cancel/gate.rs`

Added, the target with real wrappers `engine_cancel_real` (3 tests):

- `tests/acceptance/tests/engine_cancel_real/main.rs`
- `tests/acceptance/tests/engine_cancel_real/cases.rs`

`tests/acceptance/Cargo.toml` does not change, and no file of the harness in `tests/acceptance/src/` does: the manifest names no test target, Cargo finds `tests/<name>/main.rs` by itself, as it does for the earlier engine targets (specification 13.1, “no entry of `Cargo.toml`”).

### How the two targets are built

- `engine_cancel` takes in, each with `#[path]` and `#[allow(dead_code)]` on its one `mod` line, unchanged and never copied: `engine_core/support.rs` as `support`, `engine_adopt/kit.rs` as `adopt_kit`, `engine_hooks/kit.rs` as `hooks_kit` and `engine_check/kit.rs` as `check_kit`. `engine_cancel_real` takes in `engine_core_real/support.rs` as `support` and `engine_adopt_real/kit.rs` as `seeding` (TX6).
- Of the frozen kits the fixtures, the recording history, the earlier runs, the seeding, the expected documents, the waits of a watch and the scripted checker are used. Their launchers and their engines are used in no case (TC2): every engine of `engine_cancel` is built by `Rig::engine` of the kit of this target, with the launcher and the provider of that kit.
- The launcher of the kit overrides `StepLauncher::is_alive` and `StepLauncher::request_stop` and answers both from its script, so no case of `engine_cancel` reaches the bodies of the trait. The processes P1, P2 and Q are made up.
- The end of an attempt is the kit's own (`Launcher::end`, with `Rig::ends`, `Rig::ends_in`, `Rig::stopped`, `Rig::ends_without`): it names the run, and it answers the wait with the exit status 0, an exit by a signal or an error, as the case says. `Fixture::end_without` and the ends of the frozen kits are not used.
- None of the names `pero_exe`, `get_program`, `get_envs`, `current_exe` stands in a new target.
- In `engine_cancel` every await goes through `pero_acceptance::within`, directly or through a function of the frozen files or of the kit; no test uses `poll_until` and none sleeps. In `engine_cancel_real` a state that a real process brings is awaited with `poll_until` and a future with `within`; the grace passes on the clock file of the sandbox, which the test moves.
- In `engine_cancel_real` the only process that a state names is the wrapper that case 66 starts itself through the launcher of the sandbox and holds until `wait_wrapper`. No made-up process is seeded there and no run is given up there.
- The secret value of the cases is made up: `tok-204-not-real`.

### The tests, and the case each one covers

`engine_cancel`, 105 tests for the 80 cases 1 to 63 and 88 to 104:

| File | Test | Case |
| --- | --- | --- |
| `answers.rs` | `case_01_a_run_that_runs` | 1 |
| | `case_02_a_second_cancel` | 2 |
| | `case_03_a_run_that_is_not_known` | 3 |
| | `case_04_a_run_that_ended_as_success_is_finished` | 4 (a) |
| | `case_04_a_run_that_ended_as_cancelled_is_finished` | 4 (b) |
| | `case_05_a_run_that_is_finished_and_still_has_its_marker` | 5 |
| | `case_06_a_marker_that_a_creation_left` | 6 |
| | `case_07_a_run_without_its_context_and_then_without_its_run_state` | 7 |
| | `case_08_a_run_state_that_does_not_read` | 8 |
| | `case_09_the_store_refuses_the_write_of_the_request` | 9 |
| | `case_10_cancel_answers_while_a_start_sequence_waits` | 10 |
| `steps.rs` | `case_11_a_step_that_runs_and_the_steps_after_it` | 11 |
| | `case_12_a_step_that_ended_by_itself_after_the_stop` | 12 |
| | `case_13_two_steps_that_run` | 13 |
| | `case_14_a_step_that_waits_for_its_permit` | 14 |
| | `case_15_a_start_sequence_before_its_open_attempt` | 15, first form |
| | `case_15_a_start_sequence_whose_lookup_fails` | 15, second form |
| | `case_16_a_start_sequence_after_its_open_attempt` | 16 |
| | `case_17_a_wrapper_that_ended_with_the_exit_status_0_and_no_result` | 17 (a) |
| | `case_17_a_wrapper_that_the_signal_9_ended_with_no_result` | 17 (b) |
| | `case_18_a_step_that_waits_for_its_retry` | 18 |
| | `case_19_an_attempt_that_fails_after_the_request_with_retries_left` | 19 |
| | `case_20_an_attempt_that_ends_before_the_turn` | 20 |
| | `case_21_a_step_that_failed_before_the_request` | 21 |
| | `case_22_a_lost_attempt_does_not_bring_the_run_to_need_attention` | 22 |
| | `case_23_a_lost_attempt_of_a_step_that_is_safe_to_restart` | 23 |
| | `case_24_a_loss_after_a_wait_that_failed_is_settled` | 24, first form |
| | `case_24_a_loss_after_a_wait_that_failed_before_the_turn` | 24, second form |
| | `case_25_a_loss_that_cannot_be_asked_about` | 25 |
| `watched.rs` | `case_26_a_watched_attempt_with_a_process` | 26 |
| | `case_27_a_watched_attempt_without_a_process` | 27 |
| | `case_28_a_stop_request_that_answers_an_error` | 28, first form |
| | `case_28_a_stop_fn_that_answers_an_error` | 28, second form |
| `found.rs` | `case_29_the_run_of_the_withdrawn_case_7_of_203` | 29 |
| | `case_30_steps_that_wait_for_a_retry` | 30 |
| | `case_31_a_run_that_is_queued` | 31 |
| | `case_32_a_run_of_a_space_that_is_not_configured` | 32, first form |
| | `case_32_a_run_of_a_space_that_is_not_configured_without_the_request` | 32, second form |
| | `case_33_a_failed_step_whose_dependents_were_not_marked` | 33 |
| | `case_34_a_run_whose_step_state_cannot_be_taken_up` | 34, first form |
| | `case_34_a_run_whose_step_state_cannot_be_taken_up_without_the_request` | 34, second form |
| | `case_35_a_lost_step` | 35 (a) |
| | `case_35_a_run_without_its_context` | 35 (b) |
| `queued.rs` | `case_36_a_run_that_waits_for_its_place` | 36 |
| | `case_37_a_cancel_before_the_run_task_has_run` | 37 |
| `resting.rs` | `case_38_the_run_is_driven_again_and_cancelled` | 38 |
| | `case_39_the_wrapper_of_the_lost_attempt_still_runs` | 39 |
| | `case_40_the_lost_attempt_has_no_process` | 40 |
| | `case_41_after_an_error_the_run_rests_again` | 41 |
| | `case_42_a_second_call_while_the_run_task_of_the_first_one_works` | 42 |
| `undriven.rs` | `case_43_a_run_that_was_broken_and_whose_run_task_has_ended` | 43 |
| | `case_44_a_run_that_is_broken_and_still_has_a_run_task` | 44 |
| | `case_45_the_store_refuses_the_last_write` | 45 |
| | `case_46_a_run_that_is_given_up` | 46 |
| | `case_47_given_up_for_its_workflow_copy` | 47 (a) |
| | `case_47_given_up_for_states_that_do_not_read` | 47 (b) |
| | `case_47_given_up_with_an_open_always_entry` | 47, the form of N3 for GU2, by `cancel` |
| | `case_47_adopt_gives_up_a_run_with_an_open_always_entry` | 47, the form of N3 for GU2, by `adopt` |
| | `case_48_the_store_refuses_the_write_of_a_run_that_is_given_up` | 48 |
| | `case_49_a_run_of_a_space_that_is_not_configured_without_the_request` | 49 |
| `hooks.rs` | `case_50_always_runs_and_the_other_hooks_do_not` | 50 |
| | `case_51_no_notification` | 51 |
| | `case_52_a_second_cancel_during_the_cancel_close` | 52 |
| | `case_53_a_cancel_during_a_finish_close` | 53 |
| | `case_54_a_cancel_while_an_always_entry_of_the_finish_close_runs` | 54 |
| | `case_55_a_cancel_during_the_attention_close` | 55 |
| | `case_55_an_entry_of_the_attention_close_whose_wait_answers_an_error` | 55, the form of N3 for HK9 |
| | `case_56_an_entry_that_waits_for_its_permit` | 56 |
| | `case_57_an_entry_before_its_open_attempt` | 57 (a) |
| | `case_57_an_entry_whose_lookup_fails` | 57 (a), with a provider that refuses |
| | `case_57_an_entry_after_its_open_attempt` | 57 (b) |
| | `case_57_an_always_entry_before_its_open_attempt` | 57, the form of N3 for HK2 |
| | `case_58_a_run_that_notified_failed_and_is_then_cancelled` | 58 |
| | `case_59_a_queued_run_with_hooks` | 59 |
| | `case_60_an_entry_of_the_cancel_close_whose_wait_answers_an_error` | 60 (a) |
| | `case_60_an_entry_of_the_cancel_close_that_ended_without_a_result` | 60 (b) |
| | `case_61_a_watched_entry` | 61 |
| `rest.rs` | `case_62_nothing_follows_a_cancelled_run` | 62 |
| | `case_63_a_clone_of_the_engine` | 63 |
| `checks.rs` | `case_88_a_request_while_a_check_is_held` | 88 |
| | `case_89_a_check_that_passes_after_the_request` | 89 (a) |
| | `case_89_a_check_that_fails_for_an_attempt_that_ended_after_the_request` | 89 (b) |
| | `case_89_an_attempt_that_the_cancel_stopped_is_not_checked` | 89 (c) |
| | `case_90_a_check_that_fails_after_the_request_with_retries_left` | 90, first form |
| | `case_90_a_check_that_runs_out_of_its_time_after_the_request` | 90, second form |
| | `case_91_two_attempts_that_have_ended_are_checked_one_after_the_other` | 91 |
| `entries.rs` | `case_92_an_always_entry_with_an_open_attempt` | 92 (a) |
| | `case_92_an_always_entry_that_is_lost` | 92 (b) |
| | `case_92_an_always_entry_that_an_adoption_found_open_before_the_request` | 92 (c) |
| | `case_93_an_always_entry_with_its_first_state_and_no_attempt` | 93 |
| | `case_94_an_always_entry_that_ended_and_one_without_a_state` | 94 |
| | `case_95_an_entry_of_on_failure_with_its_first_state` | 95 (a) |
| | `case_95_an_entry_of_notify_failed_with_its_first_state` | 95 (b) |
| | `case_95_an_entry_of_on_success_with_an_open_attempt` | 95 (c) |
| | `case_95_an_entry_of_on_failure_that_is_lost` | 95 (d) |
| `refused.rs` | `case_96_the_store_refuses_a_mark` | 96 |
| | `case_97_a_run_that_rested_is_given_up` | 97 |
| | `case_98_a_refused_request_lets_a_run_that_rested_rest_again` | 98 (a) |
| | `case_98_a_refused_give_up_lets_a_run_that_rested_rest_again` | 98 (b) |
| | `case_99_adopt_gives_a_run_up_and_the_write_is_refused` | 99 |
| | `case_100_the_store_refuses_a_write_in_the_cancel_close` | 100 |
| `gate.rs` | `case_101_the_permits_of_a_take_up_by_hand` | 101 |
| | `case_102_a_launch_that_fails_after_the_request` | 102 |
| | `case_103_an_entry_that_was_stopped_and_whose_wait_answers_an_error` | 103 |
| | `case_104_a_watched_attempt_that_was_asked_to_stop_and_is_gone_without_a_result` | 104 |

Per file: `answers.rs` 11, `steps.rs` 18, `watched.rs` 4, `found.rs` 10, `queued.rs` 2, `resting.rs` 5, `undriven.rs` 10, `hooks.rs` 17, `rest.rs` 2, `checks.rs` 7, `entries.rs` 9, `refused.rs` 6, `gate.rs` 4.

`engine_cancel_real`, 3 tests, all in `cases.rs`:

| Test | Case |
| --- | --- |
| `case_64_the_stop_reaches_the_command` | 64 |
| `case_65_the_grace` | 65 |
| `case_66_a_watched_attempt_is_stopped_through_its_process` | 66 |

**Cases with several tests**, one test for each form: 4 (2), 15 (2), 17 (2), 24 (2), 28 (2), 32 (2), 34 (2), 35 (2), 47 (4), 55 (2), 57 (4), 60 (2), 89 (3), 90 (2), 92 (3), 95 (4), 98 (2). That is 25 tests beyond one for each of the 80 cases.

**The three forms of finding N3 of design review 2**, as the review gives them: for HK2 `case_57_an_always_entry_before_its_open_attempt`, with the workflow `ENDSEC` of the kit (one step `a`, one `always` entry that names the secret `TOKEN`); for HK9 `case_55_an_entry_of_the_attention_close_whose_wait_answers_an_error`; for GU2 `case_47_given_up_with_an_open_always_entry` and, for its last sentence, `case_47_adopt_gives_up_a_run_with_an_open_always_entry`.

### For the design reviewer: decisions, and assertions beyond the words of the cases

Everything that a test does or asserts and that the text of its case does not say word for word, with the statement it rests on. Nothing was written that no statement gives. Numbers are case numbers; “the fixture” is the section “The fixture of `engine_cancel`” of `test-cases.md`.

**A. The kit.**

1. *The engines.* `Rig::engine` gives `Engine::new` with the gate `Unlimited`, `NoHistory` and `NoChecker`. A case gets the recording gate, the recording history or the scripted checker only where it names it: the history in 51, 55 (both forms), 58, 88 and 95 (b); the checker in 88 to 91. Rests on the fixture (“Its gate is `Unlimited` unless the case names *the gate*”), TC2a, TC10.
2. *A clock that counts.* The engine of the kit gets the `ManualClock` of the fixture behind a clock of the kit that counts the calls of `sleep_until`. “No sleep was made” (17, 22, 30, 55) is that count at 0 for the whole test. Rests on TM2, EN5, HO2.
3. *`is_alive` of the kit* answers alive or gone and counts the questions by process. It does not offer “unknown”, which TC3.3 names: no case of this task uses it, and a `ProcessRefError` is not built by the kit. A process that no case scripts is gone (the fixture: “Q is gone unless the case says otherwise”).
4. *The answers of the kit that a case does not spell.* A wait that “ends by the signal g” answers `Ok` with the wait status of a process that the signal g ended; a wait that “ends with an error” answers `Err(WaitError::Wait { pid: 0, .. })`; a start that is released *refused* answers `Err(StartError::Spawn { .. })` with a made-up path; a `StopFn` that is told to fail answers `Err(StopError::Refused { pid: 4000009 })` and `request_stop` of P1 `Err(StopError::Refused { pid: 4000001 })`, as case 28 gives them. Rests on TC3.4, TC8.
5. *The merged list* (TC4): a record of the kit stands after the events that the fixture held when the record was made. `stop k` and `request_stop P…` are the only records.
6. *“The launch of `x`”* is the second `x running` write of the start, the one with the process (200, “launched”); a list “after the launch of `a`” begins after it (11, 28 second form). *“After `run running`”* in a run that `start_run` started is after the second event of that name, the write that records the request (13, 14, 89 (a)).
7. *CANCELLED, STOPPED(s), EARLY(s), WAITING* are compared as the fixture defines them. For STOPPED and EARLY the whole attempt is compared, with `started_at` taken from the attempt itself, so a further field (`exit_code`, `detail`, `log_stop`) fails the test. WAITING is the status `waiting`, no attempt and no invocation.
8. *“The run ends cancelled”* is `Rig::ends_cancelled` and `Rig::ends_cancelled_at`: `end()` answers `Ok(Cancelled)`; the last write of the list of the fixture is `run cancelled`; the stored run state has the status `cancelled`, the requests of the case and an `ended_at` (compared where the case gives a time); `active_runs` is empty; no sleep is pending. `drop run` after it is asserted where the case lists it (11, 15, 38, 57 (a), 97, 98, 101) and in no other case.
9. *Where a case does not say “the run ends cancelled”* and only lists the event `run cancelled` (16, 18, 30, 32, 33, 35 (a), 49, 95 (b)), the test asserts `end()` = `Ok(Cancelled)` and the events of the case, and nothing else of item 8. The answer of `end()` rests on HO6.
10. *Seeded as another case* means the documents of that case, not its gate: 47 (a) and 48 are “seeded as case 46” and have the gate `Unlimited`; 46 itself has the gate by hand, as it says. 63 has the gate at once, so that “as in case 11” compares the list of case 11.

**B. Times that a case leaves open.** A call for which the case gives no time is made without moving the clock, and a request then holds the time that the clock shows (RQ1):

- `cancel` in 27 at T0, so the requests are `[REQ(0)]`; in 28 (first form) at T0 + 100 s, `[REQ(100)]`; in 41 both calls at T0 + 5 s, `[REQ(5)]`; in 59 at T0, `[REQ(0)]`; in 4 to 8 and in the forms of 47 the time is not asserted. `adopt` in 27, 32, 33 and 35 at T0. In 49 the clock is set to T0 + 100 s, as the case says.
- The wait of `a` in 25 ends at T0 + 10 s, the time of its `cancel`.
- The result of a watched attempt that was asked to stop, where the case gives no time: `ended_at` T0 + 101 s and the signal 15 in 29, 95 (c) and 101; T0 + 111 s in 61 (in 26 and 28 the case gives it).
- 43: `a` ends at T0 + 5 s and `b` at T0 + 6 s. 51: `cancel` at T0 + 10 s, `a` is stopped at T0 + 20 s. 52: `always.0` ends at T0 + 30 s. 54: `on_failure.0` ends at T0 + 6 s, `on_failure.1` at T0 + 7 s, `always.1` at T0 + 30 s. 55: `b` ends at T0 + 4 s, `always.0` at T0 + 30 s; in its second form the wait of `on_failure.0` ends at T0 + 20 s. 56: `a` ends at T0 + 5 s, `always.0` at T0 + 20 s. 57 (b): `always.0` ends at T0 + 30 s. 57, the form of N3: `a` ends at T0 + 5 s, `cancel` at T0 + 10 s, `always.0` ends at T0 + 20 s. 58: `notify_failed.0` ends at T0 + 6 s, and `a` of the second run at T0 + 105 s. 60: the wait of `always.0` ends at T0 + 30 s. 61: `always.0` ends at T0 + 120 s. 95 (a), (c), (d): `always.0` ends at T0 + 110 s. 103: `always.0` ends at T0 + 40 s.
- 62: “the clock is moved by one hour” sets it to T0 + 20 s + 3600 s.

**C. Awaits that a case does not name.** Each is an event that the case expects, awaited so that the next action comes after it (TC7, TC9); none of them is a bare number of turns in the place of an event.

- 2: `stop a` and `c not_run` of the first request, then 32 turns, before the second call. 42: `c not_run`, a look of the engine and 32 turns before the second call.
- 13: `b failed` before the 32 turns of the case (EN2). 26 and 39: `c not_run` before the look. 44: the refused write `c running` before the `cancel`.
- 55: `b success` before the wait of `a` ends; in its second form `stop on_failure.0` before the wait of the entry ends. 61 and 104: `request_stop P…` before the look.
- In 20, 24 (second form) and 37 nothing is awaited between the answer of `cancel` and the next action, as the note of design review 2 says: the answer is kept and matched afterwards.

**D. Assertions beyond the words, case by case.**

- 2, 42, 52: after the second call the names of the events are compared at once and again after 32 turns, and the records of the kit are compared too, so a second stop fails the test (RQ2, CA2, HK6, TC4).
- 9: “no `stop a`” is read at the end of the test (RQ4).
- 13: the three names after `run running` are compared in the order of the case; the rest of the list is not.
- 21: before the `cancel` the test asserts that `b` is `not_run` with `step_failed` of `a`, which the start of the case states; afterwards the stored `b` equals that state and the list holds one `b not_run` (MK2, EN6).
- 24, first form: the writes after `a lost` are exactly `run cancelled`; the case says that nothing was written for `a` (HO3, HO5).
- 28, first form: “the run stays open” is asserted as no event `run cancelled` (HO1). Second form: the merged list after the launch of `a` is exactly `run running`, `stop a` after both calls (ST3, RQ2).
- 34: `ended_at` and the requests are read from the one `run cancelled` write; “`is_alive` was not asked” is no question to the launcher of the kit at all (GU3, GU6).
- 35 (a): the records are exactly `request_stop P1` and the events exactly `b not_run`, `c not_run`, `run cancelled`; the order between the record and the events is not asserted, though ST2 and MK1 give it. `a` is compared with its seeded state (MK2).
- 36, 59: the first write of the run state is `run_state(queued, None)` with the request and nothing else changed (RQ1). 38, 97: the second `run needs_attention` write equals the state of the first with the request added (RQ1). 46: the first write of the run state equals `run_state(running, None)` with `[REQ(100)]` (RQ1). 49: the first write of the run state holds `[REQ(100)]`.
- 43: one `ask run` before the call and two after the end of the run task that the call started (RS2).
- 44: the stops are `stop a`, `stop b` in that order (ST2, “in the order of the workflow file”); “no write of `c`” is that the number of writes of `c` is what it was before the `cancel`, the refused one included (MK3).
- 47: `run cancelled` is written once. In the form of N3 by `cancel` the kit recorded nothing at all; in the form by `adopt` the run is seeded with `[REQ(50)]`, the request of the sections D and O, and no `request_stop` was recorded (GU2, AP4).
- 50: “no `run cancelled` was written yet” is that the events after `a failed` are exactly the quartet of `always.0` (HO1, HK4). 53: at the launch of `always.0` the events after `on_success.0 failed` are exactly its quartet (HK3, HK4).
- 58: “the wait of `a` ends with no result” is the exit status 0. “The cancel starts no entry and makes no query” is that the number of launches of the fixture and the number of queries of the history are what they were before the call. The second run is addressed through `run_ref()` of its `StartedRun`, and the test asserts of it only that `notify_recovered.0` has no state (HK7, HK8).
- 62: the merged list is compared, so a late stop fails the test too (HO6).
- 92 (a): “no `request_stop` and no `stop` at any time; nothing was written” is that the merged list is empty before the result is written (HK11).
- 96: before the second `cancel`, `c` has no write at all; after it the writes of the list, not all its events, are `b not_run`, `c not_run`, `run cancelled` (MK3, RS5).
- 97: “no step state was written” is that the number of writes of step states is what it was before the call; “`is_alive` was not asked by the call” is that the number of questions is the same when the call has answered (GU3, GU6).
- 98 (b): the last two events are `run cancelled`, `drop run`, and the list holds one `drop run` (GU3, GU5).
- 99: the records are compared as whole lists, `request_stop P1`, `request_stop P2` after the first call and twice that after the second (GU2, “in the order of the answer”; GU5); “no step state was written” is no write of a step state in the list.
- 100: the events from the second `cancel` to the launch of `always.0` are exactly the quartet of `always.0`, so the call wrote no run state (RQ2, HK12).
- 101: the order between `ask a` and `request_stop P1` is not asserted (RS3: the turn does not wait for `Gate::step_again`). After the second `grant` the events are exactly `a failed`, `drop a`, `run cancelled`, `drop run`.
- 103: `on_success.0` is compared after the end with its whole state before the second `cancel` (HO3, “Nothing is written for it”).
- An event that a statement lets happen once is asserted to be there exactly once where the case only names it: `a success` (27, 28), `a lost` (24 second form, 104), `a failed` (100), `on_success.0 failed` (61), `always.0 success` (92 (c)), `always.0 lost` (60), `on_failure.0 lost` (55 second form), `on_success.0 lost` (103), `drop ask on_success.0` (56). Rests on 200 E3 and E4 (one write for the end of an attempt) and HK2.
- “Never launched”, “not launched” and “not launched again” are asserted on `launched_steps` of the fixture, the list of all launches (12, 13, 14, 18, 30, 32, 49, 89 (a), 92, 94, 95 (a) and (d), 100), on the number of launches of the key (23, 54, 90), or on a list of events that holds no `start k` (15, 31, 36, 95 (b)).

**E. The target with real wrappers.**

- `by` is the made-up user `carol`.
- 64: “one request” is `requests.len() == 1`. The signal of the attempt is compared with the signal of the stored result, whichever of 15 and 9 it is.
- 65: the answer of `cancel` is asserted to be `Ok(Requested(_))`, which the case does not list among what it expects (CA2).
- 66: the start is that of the frozen case 47 of `engine_adopt_real`, written again from the public functions of its kit (`Seeding::create`, `create_folder`, `att`, `start_wrapper`, `Seeding::running_with`, `adopted`), because the helper of that case is private to its file. Before the `cancel` the test waits for the first pending sleep of the engine clock, the look of the watch, and after the result file is there it waits for the next one before it moves the engine clock by `WATCH_POLL`.
- `Real::started` is not used: it builds and drops an engine of its own, and `cancel` must be called on the engine that drives the run. The tests call `start_run` on `real.engine()` and keep that engine.

**F. What could not be written as given.** Nothing. Every case from 1 to 66 and from 88 to 104 is written with the start, the action and the expectations of its text.

### Paused

The person paused the loop while step 2a was being finished. The commit that holds this section begins with “WIP, not frozen:” and freezes nothing.

**Written.** Both new targets, complete: the 105 tests of `engine_cancel` and the 3 of `engine_cancel_real`, as the tables above list them. The change of the frozen file of 203 is complete as the ruling gives it, in the earlier commit 6ca5751; the commit of the pause does not touch that file. The sections of these notes above, up to “What could not be written as given”. Two assertions were added after the fault run and are not yet in the list for the design reviewer: in `case_55_a_cancel_during_the_attention_close`, no `request_stop` was recorded (ST2.3, HO2); in `case_64_the_stop_reaches_the_command`, the one request equals the cancel by `by` at T0 (RQ1), in the place of the count of the requests.

**Not written.** In these notes: the stand-in and what was read for it; what was run and what was not; the faults with the survivors and the proposals; what is left on disk; slips. The list for the design reviewer lacks the two assertions named above, and its entry for case 64 still says `requests.len() == 1`.

**What ran**, all in the scratch copy `target/acc-204/copy` with a stand-in of the engine change that was written from the specification alone, on macOS, with the build folder `target/acc-204/build`:

- `ops_wire_prune case_67` first and alone: 1 passed.
- `engine_adopt` with the frozen change against the merged engine: 116 passed, no case 7.
- `engine_cancel`: 105 passed, last in `logs/cancel-run-5.log`, after the two added assertions.
- `engine_cancel_real`, as a command of its own after the in-process target was green: 3 passed (`logs/cancel-real-2.log`); `pgrep -fl "pero wrapper"` found nothing afterwards.
- `cargo fmt --all -- --check` in the worktree and in the copy: clean. `cargo clippy -p pero-acceptance --all-targets -- -D warnings` on the copy: clean (`logs/clippy-2.log`).
- Faults, against `engine_cancel` only: 62 seeded, 49 caught, 13 survived; the table is `target/acc-204/logs/faults.txt`. The known gross fault failed 61 tests first. Fault 39 was seeded again after the added assertion of case 55 and is now caught (`logs/fault-39b.log`), so 50 are caught and 12 survive: 05, 18, 19, 20, 29, 32, 34, 43, 47, 49, 56, 64. The stand-in is back at its baseline: `diff -r target/acc-204/standin-base target/acc-204/copy/crates/pero-engine/src` prints nothing.

**Not run.** Nothing on Linux: the scripts `target/acc-204/linux/outer.sh` and `inner.sh` are written, and no container was started. The checks of the frozen change that need the commit (`git diff --stat origin/main -- tests/acceptance/`) were not repeated after the new folders were added.

**The exact next step.**

1. Optional: the run on Linux, one container named `pero-linux-acc-204` with the scripts above (the scratch copy read-only at `/src`, the two new folders read-only at `/cases/engine_cancel` and `/cases/engine_cancel_real`, `target/acc-204/linux` at `/out`, the build folder `/tgt/u204a/t`), after `df`.
2. Finish these notes: add the two assertions to the list for the design reviewer and correct its entry for case 64; write the sections on the stand-in, the runs, the faults with a proposal for each of the twelve survivors, what was not run, what is left on disk, and slips.
3. Show the five checks of the frozen change on the commit, clear the scratch build folder with `cargo clean`, look for `~/.pero`, and commit. That commit, not this one, is the one the freeze names, and the design reviewer rules on the list before the freeze is recorded.

**On disk**, all under `target/acc-204/`, which git ignores, and left as it is for the continuation: `tree.tar`, `copy/` (with two links to the new folders of the worktree), `build/`, `standin-base/`, `logs/`, `linux/`, `fault.sh`, `fault2.sh`, `fault3.sh`. No process and no container of this session is left.
