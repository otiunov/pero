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
