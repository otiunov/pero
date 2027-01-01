# 203-engine-rerun-attention: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, this file, and the section `## 203-engine-rerun-attention` of `docs/open-questions.md`. The tree is main `1b86457`.

### What the design decides, in short

- **The row is split** (spec, section 9). 203 keeps the engine's side of the adoption of a run after a restart, lost steps with `safe_to_restart`, and the list of runs that the engine holds. Rerun from a step is proposed as `207-engine-rerun-reuse`, resume as `208-engine-resume`. The critical path stays 203, 204, 212.
- **One new method of the engine**, `Engine::adopt(&RunRef) -> Result<Adoption, AdoptError>`; three trait methods with a body (`StepLauncher::is_alive`, `Gate::run_again`, `Gate::step_again`); three functions and two constants (`lost_after`, `waits_until_lost`, `restart_after_loss`, `WATCH_POLL`, `LOST_ROOM`); one new error enum. No contract changes, no new dependency, no new type parameter.
- **No frozen test changes.** There is no `frozen-change.diff`.

### Where the design does not follow the words of the row

One point, and the design reviewer may rule it the other way (spec D6, A10, K3).

The row asks that the rule RC1 “measures its time with one sleep of the clock for the sum … not by comparing two readings of `now` (a clock step or a suspend would end it early)”. The finding behind it (200 design review 2, finding 1) took the sleeps of the clock to be timers that do not follow the wall clock. Reading `crates/pero-platform/src/clock.rs` showed otherwise: a sleep of `SystemClock` is a deadline on the wall clock, read again at least every 30 seconds, so that it “notices a step of the system clock and a machine that was suspended”. With that clock, one sleep for the sum is itself ended early by a clock that is set forward. The design keeps the aim and changes the means: the time is counted in the waits of two seconds that the watch makes anyway. Case 24 of `test-cases.md` holds the property on the test clock.

What no design inside the engine can close is in K3: the wrapper holds its timeout as a moment on the wall clock, so a system clock that was set back while no daemon ran makes the wrapper's timeout later than the engine counts. The assumption A4 gives the person the cheap way out (a loss by the time rule never leads to a restart by the daemon).

### The notes of the row and of 202 code review 1

Spec, section 13, answers each. Of the two branches of `crates/pero-engine/src/run/close.rs` that 202 code review 1 found without a test: the start of an entry that already has a state is held by the cases 26, 31 and 33; an attempt of an entry with a number above 1 cannot be reached by this task either and passes to 208.

### For the design reviewer: where a ruling may be wanted

- The split, and whether 208 should be designed before or after 204 (spec, section 9).
- D6 and A10, above.
- A4: whether a loss by the time rule may lead to a restart by the daemon.
- CT5 and K4: a run found at rest in needs attention is not decided again, at the price of a notification that can be lost in one window.
- WA5 and K5: a command of yesterday's default list that today's list does not have is recorded as lost at once when its process cannot be asked.
- RG4: the run permit of a run at rest is held by the engine (200 A18, answer (a)); with answer (b) RG4 and TU1 change.

### For the acceptance test author

- The target `engine_adopt` takes the frozen `tests/acceptance/tests/engine_core/support.rs` in with `#[path]`, and may take `tests/acceptance/tests/engine_hooks/kit.rs` in the same way; both stay unchanged (TA2).
- The kit needs a launcher of its own (TA5) and a gate of its own (TA5a): the frozen recording gate cannot tell `run_again` from `run`, because it overrides neither.
- Read in the code, not run: a second `FileStore` over the same data root owns nothing, so `take_run` answers `Taken` for a seeded run; `create_run` checks the hash of the workflow bytes and does not read them, so a run can be created from bytes that no check accepts (case 6); the state file of a run is `run.json` in its folder, as the frozen cases 79, 81 and 82 of `state_runs` use it.
- Taken from 202 and not read again: that the first write of the state of an entry makes its folder.
- Every number of waits in the cases is also the answer of `pero_engine::waits_until_lost`; a test takes it from there and compares it with the number of the case.

### For the main session

- The two proposed rows are in the specification, section 9, and in `docs/open-questions.md`, each as one line.
- What 203 leaves to 204, 205, 206, 211, 212, 304 and 300 is in the specification, section 8, one line each.
- The unit bench of `pero-engine` still has no wait that gives up (202 code review 1, finding 5). This design adds no unit case that waits. A watchdog for the bench needs real time and so a ruling on `CLAUDE.md`, “Clock”; it is proposed as a small task of its own.
- Questions for the person, with their defaults: A2 to A6 of the specification, section 15.

### What was run, and what was not

- Run: `ls -d ~/.pero` at the start and at the end (it does not exist); `git status` and `git log` of the worktree; searches in the tracked files of the worktree. Nothing else.
- Not run: no build, no test, no prototype, no container, nothing on Linux. `df` was not needed, because nothing was built.
- Verified by reading, and listed in the specification, section 16: the ownership of the file store, the clocks, the wrapper's timeout, the order of the futures of a run task, the frozen cases that touch the run permit.
- Verified by nobody: that the three trait methods with a body compile against every frozen stand-in (reasoned from the language); the three real cases; everything K3 says about a real system clock; the sizes of section 9.

### Left on disk

Nothing beside the committed files. No scratch folder was created under `target/design1-203/`, and no build folder.

### Slips of the rules

Two small ones, with no effect.

- One search named a file that does not exist (`crates/pero-wrapper/src/run.rs`) and ended with an error of the search tool; nothing followed from it.
- One `git diff --output=…` named a scratch file directly under `target/` and not under `target/design1-203/`. The worktree has no `target` folder, so git refused and nothing was written. The command was not repeated in another form.
