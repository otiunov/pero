Verdict: approved

# Code review 1 of 207-engine-rerun-reuse

Reviewed: the local diff between main and the task branch at `baf41e5` (the code is `6ddb848`, on the merge `5f741c8` of main `a2f0d1e`). The change under `crates/` is nine files of `crates/pero-engine/src/`; no manifest and no `Cargo.lock` changed; under `tests/acceptance/` the branch differs from main only in the two new folders and the eight added lines of `engine_adopt/take_up.rs`, which the developer did not touch.

No finding of level P0, P1 or P2. Four findings of level P3, for the backlog.

## Findings

### P3

**F1. P3. No test calls `rerun` from a step that the base has no state of.** `crates/pero-engine/src/rerun.rs:123` (the check of `NoStep`), `crates/pero-engine/src/tests/rerun.rs:271`. Spec: BA5 (“Steps that the current version added … are answered by 5.3 alone”), RU2 (a step that has no state in the base), RU7 (`from_step` always runs again), RR1 point 4. The code is right: it asks only whether the current version has the step. But a seeded fault that answers `NoStep` when the base holds no state of `from_step` passes every unit test and all of `engine_rerun`: U1 has the row for `plan_reuse` alone, and case 34 reruns from `b`, not from the added step `d`. One row is enough: the base of case 34, `rerun(B, d)`, answers `Ok` and `d` is `waiting`.

**F2. P3. No test holds the place of LK1 before the take-up.** `crates/pero-engine/src/run.rs:516`. Spec: LK1 (“before anything else of the take-up (203 TU2 to TU7)”), section 6, the row “203, take-up: TU1, then LK1, then TU2”. The code has the links before `take_up()`. A seeded fault that makes them after `take_up()` and before the first look passes every test, because nothing of a take-up starts a command. Nothing can be observed today but the order of a link and a write of the take-up; the statement is held by reading alone.

**F3. P3. The origin of a `success` state is taken from the document, not from the address of the base.** `crates/pero-engine/src/rerun.rs:287` (`StepStatus::Success => &state.run_id`). Spec: RU1 (“the status `success`, with the base as the origin”). The two are equal for the file store, which refuses a step state whose `run_id` is not that of the run it was asked for (`crates/pero-state/src/file.rs:278`), so no run can show a difference. The closure of `plan_reuse` could take the run id of the base as an argument and ask nothing of the document.

**F4. P3. The `warn` line of BA6 is compared by no test.** `crates/pero-engine/src/rerun.rs:189`. Spec: BA6 (“An error goes on as well and is logged at the level `warn`, with the base and the step”). That the call goes on is held by case 23 (fault 25 fails it); the level and the words of the line are not. Design review 2 noted it for both lines; the developer then compared the line of LK2 (`u6_a_link_that_cannot_be_made_is_only_logged`), and this one is left.

## The check

`scripts/check.sh` ran once, on the Mac, in the worktree. The dashboard step, the formatting, the linter and the build passed. Of the 106 test programs 105 passed and one failed, in one test:

```
test time_limits::case_41_an_answer_that_its_client_does_not_take_is_cut_after_the_answer_time ... FAILED

---- time_limits::case_41_an_answer_that_its_client_does_not_take_is_cut_after_the_answer_time stdout ----
thread 'time_limits::case_41_an_answer_that_its_client_does_not_take_is_cut_after_the_answer_time' panicked at tests/acceptance/tests/dashboard_ui/time_limits.rs:120:5:
16777585 bytes

test result: FAILED. 48 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s
error: 1 target failed:
    `-p pero-acceptance --test dashboard_ui`
```

The target was run again once, alone, without a change of the tree: `cargo test -p pero-acceptance --test dashboard_ui --locked`, 49 passed. By `CLAUDE.md`, “Tests”, a test that fails and then passes on a rerun without code changes is flaky and not a finding. It is the known flake of 160 (its code review 2, finding 10; its integration 1 names it). The branch changes nothing of the dashboard, of the API crate or of that target. It is in “For the board”.

## The statements against the code

Read statement by statement; all 48 hold. From here on a file name without a folder is a file of `crates/pero-engine/src/`, and `tests/rerun.rs` is `crates/pero-engine/src/tests/rerun.rs`.

- RR1 to RR7: `rerun.rs:75-240`. The order is the space, the accepted version with its check, the run state, `NoStep`, `NotFinished`, the context with `LastAttempt`, the step states, the plan, the question of BA6, the parameters, the creation. Each of the four reads is made once; nothing of the base is written; `workflow_copy` is never asked. The run is put into the list by `Hold::take` in `create_run` (`engine.rs:582`).
- BA1 to BA7: the address of the new run is that of the base; `success`, `failed` and `cancelled` are accepted, `ended_at` and `requests` are not looked at; BA6 asks about the last attempt only, when it names a process and is open or lost (`rerun.rs:253-257`), in the order of the file, and stops at the first wrapper that lives.
- RU1 to RU7: `plan_reuse`, `rerun.rs:272-322`. The third rule of RU3 is a loop to a fixed point.
- NR1 to NR9: `engine.rs:480-585`. A reused state is `reused` with `reused_from` and nothing else; the parameters are `rerun_params`, `rerun.rs:337-363`.
- LK1 to LK8: `run.rs:516-519` and `671-690` (the links), `run.rs:1428-1441` (the check at a start, between `ensure_output_dir` and the secrets), `attempt.rs:85-131`. Nothing is replaced at the place of a link. The new calls of the file system are `symlink_metadata`, `symlink`, `read_link` and `read_dir`, all in `attempt.rs`, and the crate text says four places.
- RS1 to RS4: `adopt.rs` is not in the diff. HN1: the command of an entry has no needs (`run/close.rs:240`). RC1 to RC4: nothing of the check changed.
- Section 4: `rerun` stands in a block with the six parameters; `Rerun` and `RerunError` are exported; the fourteen texts of `RerunError` and the two of `StepStartError` are those of the specification, word for word; U5 bounds the size at 128 bytes.
- The rules of `CLAUDE.md`: no `unwrap`, `expect`, panic or print in the product code; no `unsafe`; time only from the clock; errors typed; no new dependency; nothing outside the data root is written; the new log lines and the `detail` of a start failure hold ids and paths, no secret. The unit tests use `ManualClock`, temporary folders and no network.

## The nine readings of the developer

1. **LK1 in `Driver::run` before `take_up()`.** No departure. The engine as 204 left it has no `run_admitted`; the specification names a function that is gone. `run.rs:516` is the place LK1 describes for every run task: after the write of `running` of a queued run, after `run_again` of an adopted run, and after the permit that a run kept at rest, and not when the write of `running` was refused. A run that is cancelled while queued returns at `run.rs:464` or `473`, before this place, as design review 2 asks.
2. **The line in `run/close.rs`.** No departure. The file is a submodule of `run.rs` in the crate that the task owns, and the line is what HN1 and LK4 ask: an entry names no step. Section 12 is short by one file name.
3. **More shared in `engine.rs`.** No departure. D3, D9 and NR5 ask for the read and the check “exactly as” `start_run` makes them; one function for both is the plain way. `start_run` keeps its order and its answers: the diff shows it, `engine_core` passes, and the faults 43, 105, 106, 107, 109, 111 and 123 in the shared code are all caught. `json_value` is visible in the crate only.
4. **The looks of `plan_reuse`.** No departure. RU5 limits the look to a state that is `success` or `reused` with a `reused_from` and never `from_step`. U3 holds that.
5. **NR4 without the NUL check.** No departure. NR4 names `check_value` alone. A value with a NUL byte cannot be in `overridden` of a base: `start_run` refuses it (`engine.rs:615`), and a rerun carries only what its base holds.
6. **“A missing parent is only logged”.** No departure. LK2 asks for a `warn` line and a run that goes on; the helper returns the error and `link_reused` logs it. One test holds the helper, the other the line and the end of the run.
7. **The place of the unit tests.** No departure. Section 12 allows the unit tests in `crates/pero-engine/src/`; `pub(crate)` opens nothing outside the crate.
8. **The size.** No departure. Section 10 gives estimates. The unit tests are five times the estimate and are the cases U1 to U13 and F10, nothing else.
9. **116 tests in `engine_adopt`.** No departure. Design review 2 says so for a tree with 204; of that target the branch changes `take_up.rs` alone, by 8 added lines.

## U12, U1 and U2 of the ruling

All three are there as the ruling of design review 2 describes them, and each fails under its fault and under no acceptance test:

- U12, `u12_the_reads_of_a_rerun_and_their_order` (`tests/rerun.rs:852`): a bench with no accepted version and no run answers `NoWorkflow`, and the only read is `accepted_workflow`. Fault 4 fails it, with `u12_no_read_follows_a_refusal` and `u8_an_accepted_copy_that_is_not_valid`.
- U1, `u1_the_table_of_plan_reuse` (`tests/rerun.rs:237`): 72 rows and one more; the row of a `reused` state without `reused_from` with a folder at the place answers “runs again”. Fault 18 fails it, and U3.
- U2, `u2_the_closure_reaches_a_step_that_stands_before_the_step_it_needs` (`tests/rerun.rs:280`): `d` needs `b` needs `c`, written against the order of the file. Fault 21 fails it.

## F10 and the engine as 204 left it

204 landed first, so the part of section 8 for the second to land is in this change, and it is right. A take-up that starts with the request (204 RS3) comes through the same place as every take-up: the permit, then the links, then `take_up()`, which with the request only watches the open attempts. That holds for a run that `adopt` found as `running` or `needs_attention`, for one that `cancel` took up (`cancel.rs`), and for one that rested with its permit. A queued run with the request goes to `cancel_queued` and gets no link (204 QR1). `mark_cancelled` (`run.rs:1193`) leaves a `reused` state as it is. Two unit tests hold it, in the form design review 2 gave: `f10_a_cancelling_take_up_makes_the_links_before_the_always_entry_starts` (fault 101 fails it) and `f10_a_rerun_that_is_cancelled_as_a_queued_run_gets_no_link` (fault 102 fails it).

## What the partial reading cost

Nothing that I found. Of 204 I checked RS1 to RS5, QR1 to QR3, HK4, HK5, HO7, GU3, its row for 207 and the note “For 207” of its code review 1 (`Engine::spawn` has a third argument, the run state lives in `held::Shared`): the creation uses `Hold::take` and `spawn(plan, hold, None)`, and the rest is above. The findings of design review 1 went into iteration 2 of the specification, and the notes of design review 2 for this step hold: the block with six parameters, the four calls of the file system, the bound of the error enums, LK1 before TU2, LK3 between the output folder and the provider, no link replaced. One trace is left: the specification still names `run_admitted` (sections 8 and 10), which the developer reported as reading 1.

## Seeded faults

In a scratch copy of the tree under `target/cr1-207/`, with a build folder of its own, `--locked --offline`, on the Mac. One build serves every fault: the fault is switched on by an environment variable of the test process. Each fault ran against the unit tests of the engine and the targets `engine_rerun`, `engine_adopt`, `engine_cancel` and `engine_core`, never against a target with a real wrapper. Without a fault: 166, 75, 116, 109 and 72 passed, before the series. The known gross fault 1 failed first (7 unit tests, 26 tests of `engine_rerun`).

100 faults seeded: 78 of the 79 of the table of the test author in `notes.md` (fault 81 cannot be written, because the plan of a run task holds no state that is no step of the workflow), and 22 of my own. 98 caught, 2 survive. Fault 42 has another form here than in that table, because the creation builds a reused state from nothing and has no attempt of the base at hand: the reused state gets a `retry_at`.

The table of the test author, by number:

- Caught by unit tests only: 4, 18, 21 (the three that the ruling left to U12, U1 and U2).
- Caught by acceptance tests only: 2, 6, 8, 9, 13, 16, 22 to 29, 36, 47, 49, 63, 65, 70, 71, 72, 74, 82, 93, 96, 98.
- Caught by both: 1, 3, 5, 7, 10, 11, 12, 14, 15, 17, 19, 20, 31 to 35, 37 to 46, 48, 50, 51, 60, 61, 62, 64, 66 to 69, 73, 75 to 80, 85, 90, 94.

My own:

| Fault | Caught by |
| --- | --- |
| 101. no link in a take-up that starts with the request | the first F10 unit test |
| 102. a link also for a run that is cancelled while queued | the second F10 unit test |
| 103. the links are made although the write of `running` was refused | U10 |
| 104. the links are made after the take-up | **survives** (F2); not blocking |
| 105. `start_run` gives the run attempt 2 | `engine_core`, 4 tests |
| 106. `start_run` reads the accepted version before it looks up the space | `engine_core`, case 95 |
| 107. an accepted version that does not read is answered as none | `engine_core` case 95, `engine_rerun` case 11 |
| 109. `start_run` answers a refused creation as `IdsTaken` | `engine_core`, case 13 |
| 111. `Workflow` names the version 0 | U8, `engine_core` case 4 |
| 112. a carried number is written as a string | U4, cases 36 and 37 |
| 118. LK3 compares the canonical paths | U6 |
| 121. the variables are those of the base | U8 |
| 123. the next try of an id has the time of the first | U7, and the unit test `starting::case_76_a_second_try_of_a_run_id_has_the_time_of_its_own_moment` |
| 125. `NoStep` when the base has no state of `from_step` | **survives** (F1); not blocking |
| 129. LK3 is made for the first attempt only | U9 |
| 131. an error of the link is swallowed | U6, two tests |
| 132. something at the place of the link is an error | U6 |
| 133. of two refused values the last name is answered | U4 |
| 134. a value that is no scalar is carried as a text | U4 |
| 140. a copy that is not valid is answered as `NoWorkflow` | U8 |
| 141. a context that does not read is answered as `NoContext` | case 18 |
| 143. `IdsTaken` names 0 tries | U7 |

Neither survivor is a blocking gap: the code is right in both places, one is an order that nothing observes, and the other is one row that no case of the approved test cases asks for.

## What ran

On the Mac, in the worktree, every run under a time limit and with `--locked`:

| Command | Result |
| --- | --- |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67`, first and alone | 1 passed |
| `cargo test -p pero-engine --lib` | 166 passed |
| `engine_adopt`, `engine_cancel`, `engine_check`, `engine_core`, `engine_hooks`, `engine_notice`, `engine_rerun`, `engine_retries` | 116, 109, 48, 72, 64, 56, 75, 27 passed |
| `engine_rerun_real`, alone under 600 s, not interrupted | 1 passed; `pgrep -fl "pero wrapper"` found nothing |
| `scripts/check.sh`, once | red by one flaky test, see “The check”; 105 of 106 test programs passed |
| `dashboard_ui`, the one rerun | 49 passed |

On Linux, one container `pero-linux-cr1-207` (`ubuntu:26.04`, arm64, Rust 1.101.0, `--rm --init`, the source read-only, the build in a folder of its own, `--locked --offline`, the tests as an ordinary user):

| Command | Result |
| --- | --- |
| `cargo test -p pero-engine --lib` | 166 passed |
| `engine_adopt`, `engine_cancel`, `engine_check`, `engine_core`, `engine_hooks`, `engine_notice`, `engine_rerun`, `engine_retries` | 116, 109, 48, 72, 64, 56, 75, 27 passed |
| `engine_rerun_real`, alone | 1 passed; `pgrep` found nothing |
| `cargo clean` of the build folder | 8529 files removed, the folder is gone |

## Verified by nobody

- The whole workspace on Linux at this commit. Only the engine targets ran there, in the developer's container and in mine.
- The faults on Linux: the series ran on the Mac only.
- The words and the level of the `warn` line of BA6 (F4).
- A rerun from a step that the base has no state of, through `Engine::rerun` (F1), and the order of LK1 and the take-up (F2): by reading only.
- KL10, a command that writes through a link into the folder of the origin: it has no case, by the decision of the specification.
- `scripts/check.sh` has no fully green run of mine: one run, with the flaky test of the dashboard; the developer reports a green one.

## For the board

- **208 (resume):** From 207 code review 1: the links of 207 LK1 are made in `Driver::run` directly before `take_up()`, whenever the run is not broken, so every run task that goes through `Engine::spawn` makes the missing ones, also that of a run that rested and is driven again, and a second pass changes nothing; `Command` has the field `needs`, which every place that builds a command must set (a step its own needs, an entry none), and the check of 207 LK3 runs at every start of an attempt of a step, also one that a resume starts; a `reused` state is closed and is written once, at the creation, and `ensure_output_dir` refuses a link at an output place, so a resume must never start a reused step; a run that needs attention is no base (`NotFinished`) until it is resumed or cancelled; a new run is created only through `create_run(Creation, Accepted)` in `engine.rs`, with one origin for every step in the order of the file.
- **304 (the API):** From 207 code review 1: the interface and the table of answers of 207 section 4 hold as built; `RerunError` has fourteen variants and is not `non_exhaustive`; the order of the refusals is that of 207 RR1; the text of `Param` names the run, the parameter and the workflow and not the value, which is in its source; `StepAlive` and `Param` have no message of 159, their own text is the answer; `rerun` must be called on the local runtime, makes its looks at the output folders and its `is_alive` questions in place, and keeps the seam of 200 R9: when it answers, the run is `queued` and its task has done nothing; no audit event is written and no contract changed.
- **The integration tester:** the order of 207 TR9: the in-process engine targets first, then the real-wrapper targets as commands of their own under at least 600 s, with `pgrep -fl "pero wrapper"` after each. The counts at `baf41e5`: unit tests of the engine 166, `engine_rerun` 75, `engine_adopt` 116, `engine_cancel` 109, `engine_core` 72, `engine_hooks` 64, `engine_notice` 56, `engine_check` 48, `engine_retries` 27, `engine_rerun_real` 1; 106 test programs in the whole check on the Mac. The whole workspace on Linux is still open.
- **A flake, as a task of its own:** `dashboard_ui`, `time_limits::case_41_an_answer_that_its_client_does_not_take_is_cut_after_the_answer_time` failed once in the whole check on the Mac at `baf41e5` (the client got all 16777585 bytes) and passed in the one rerun of its target. It is the flake that code review 2 of 160 recorded. Not a finding of 207.
- **For the designer, when the specification of 207 is next touched:** sections 8 and 10 name `run_admitted`, which 204 removed, and section 12 does not list `run/close.rs`.
- **Backlog:** F1 to F4 above. F1 and F2 are one row and one case of tests; F3 is one argument of a closure; F4 is one assertion.

## Left on disk

In the worktree, under `target/cr1-207/` (ignored by git; it can only be removed with `rm`):

- `copy/`: the scratch copy of the tree with the seeded faults.
- `build/`: the build folder of the scratch copy, emptied with `cargo clean` at the end (10463 files, 2.4 GiB removed).
- `faults.sh`, `faults2.sh`, `linux.sh`: the scripts of the fault runs and of the container.
- `logs/`: the logs of the runs in the worktree and of the container.
- `faults/`: one log per fault and test program, and the summaries.

The build output of the worktree's own `target/` grew by the runs and was not cleaned. In the Docker volume `pero-linux-target-137` nothing is left: `cargo clean` removed the folder `u207c`. No container is left, and no volume and no image was made. `pgrep -fl "pero wrapper"` found nothing at the end. The folder `.pero` in the home folder did not exist at the start and does not exist at the end.

## Slips and refused commands

No command was refused.

- Two containers ran with the name of this step, one after the other, not one: a first, short one listed the folders of the two volumes, which it had mounted read-only, and it ran as root; the second ran the tests.
- In the second container the first part ran as root inside the container: it installed `build-essential`, `procps`, `tzdata` and `ca-certificates` from the package mirrors of the image. Everything of the build and of the tests ran as an ordinary user.
- My own scratch script `faults2.sh` was changed once with `sed` through the shell and not with the file tool.
- Some logs were read with `grep`, once with `cat` and once with `tail`, through the shell and not with the file tools. Two searches named files that do not exist.
- The first fault script ran every test program through `cargo` with long limits, so the gross fault alone took about eleven minutes. It was replaced by a script that starts the built test programs directly, with a limit of 45 s for the unit tests, which hang where they should fail, and 150 s for an acceptance target. A test counts as not passed when its `ok` line is missing.
- The logs of the fault runs are in `target/cr1-207/faults/` and not in `logs/`.
