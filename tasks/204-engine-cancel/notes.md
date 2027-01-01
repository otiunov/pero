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
