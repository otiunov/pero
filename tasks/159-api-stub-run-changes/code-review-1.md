Verdict: approved

# Code review 1 of 159-api-stub-run-changes

Reviewed: the local diff `origin/main...HEAD` of the branch `task/159-api-stub-run-changes` at the head `81518fb` (development 1). The branch holds main `f0ba9cf`.

No P0, P1 or P2 finding. Five P3 findings for the backlog, three of them the deliberate faults that no test catches.

## Findings

### F1 (P3). No test shows the steps of a rerun whose base has a copy with other steps

- Where: `crates/pero-api/src/tests/stub_run_changes.rs`, lines 916 to 946 (unit case 48); the frozen acceptance cases 20 to 22 in `tests/acceptance/tests/api_stub_run_changes/rerun.rs`.
- Reference: `spec.md`, RR7 (“its copy, `workflow_version` and `workflow_hash` are those of the accepted version, not of the base”), *frozen*; `test-cases.md`, case 48.
- What: the code is right (`crates/pero-api/src/stub/start.rs`, line 231, keeps the accepted definition). But fault 21 below, which keeps the parsed copy of the base for the new run, passes both suites: unit case 48 compares the text, the version and the snapshot of the new run and never asks `run_show` for it, and the bases of the acceptance cases have copies with the same steps as the accepted version. One `run_show` of the new run at line 946 would close it.

### F2 (P3). No test cancels a run that has only a resume request

- Where: `crates/pero-api/src/tests/stub_run_changes.rs`, line 1060 (unit case 50); acceptance case 27 does the other order, a cancel and then a resume.
- Reference: `spec.md`, CA3 (“has no cancel request”) and CA5 (“a request of the kind `cancel`”), both *frozen*.
- What: the code is right (`crates/pero-api/src/stub/request.rs`, lines 93 to 97, looks at the kind). Fault 46 below, which takes any request of the run for a cancel request, passes both suites, so a cancel after a resume could be dropped without a red test.

### F3 (P3). No test has unfinished runs of one workflow name in two spaces

- Where: `crates/pero-api/src/tests/stub_run_changes.rs`, lines 508 to 563 (unit case 45).
- Reference: `spec.md`, LM1 (“the number of runs of the space and the workflow of the request”), *shown*; the design rule “Workflow names are unique within a space” of `CLAUDE.md`, which allows the same name in two spaces.
- What: the code is right (`crates/pero-api/src/stub/start.rs`, line 145, compares the space and the workflow). Fault 7 below, which drops the comparison of the space, passes both suites. The opposite fault, which drops the comparison of the workflow, is caught.

### F4 (P3). Unit case 44 makes one refused call of each kind, not every refused call that the case lists

- Where: `crates/pero-api/src/tests/stub_run_changes.rs`, lines 414 to 502.
- Reference: `test-cases.md`, case 44 (“every refused call of cases 2, 4, 12, 13, 14, 23 to 25, 28, 29, 33 and 34”); `spec.md`, CG5.
- What: the test makes 31 refused calls, one for every kind of refusal of each command, and the developer says so in `notes.md`. A value with a NUL character (M5) and a base with the largest run attempt (M9) are not among them. It is enough for CG5, because the clock is read in two places, each behind every check, and the search of the source holds one read for each file; fault 12 below is caught by this test alone.

### F5 (P3). A second place builds an answer `internal`, behind an error that cannot happen

- Where: `crates/pero-api/src/stub/start.rs`, lines 196 to 201.
- Reference: `spec.md`, section 5.6 (the `internal` of a start and of a rerun is M12) and section 12 (“The stub never answers `internal` otherwise”); `CLAUDE.md`, “Code rules” and “Errors”.
- What: nothing to change in this task; see the first ruling below. For the backlog of the contracts owner: a constructor of `pero_contracts::Interval` for the empty interval at one moment that returns no `Result` would take the dead branch away, here and in the engine.

## Rulings on the three notes of the developer

1. **The error of `Interval::new(now, now)` answered as `internal`. Allowed; not a finding against the task (F5 is a backlog note).**
   - It cannot be reached. `Interval::new` (`crates/pero-contracts/src/time.rs`, line 489) returns `Ok` when `start <= end`, `Timestamp` is a whole number with the derived order, and both arguments are the same value of one read of the clock. No seed, no request and no clock reaches the branch.
   - So the behaviour does not leave the specification: the only `internal` that a caller can get is M12, as section 5.6 and section 12 say.
   - The code rules are kept: no `unwrap`, `expect` or panic, the error is the typed `ApiError`, the message is the text of the typed `IntervalError`, which holds two timestamps and nothing secret. The other ways to write the line would break a rule (`expect`) or invent a value (a default interval), so this is the right one with the contract as it is.
2. **The assertion that the text of the removed macro is absent. Of value, small; not a finding.** `test-cases.md`, case 40 says itself that the list and the text “stand nowhere in `crates/pero-api/src`”. The assertion (`crates/pero-api/src/tests/stub.rs`, line 1452) holds it for the code lines of the files of the stub inside the check that runs on every push, while check 55 is a command that a person runs. The two `concat!` calls are the price of keeping check 55 silent and are explained in `notes.md`.
3. **The extra unit test `the_later_name_of_a_user_id_is_the_caller_that_a_command_records`. Accepted; not a finding.** It holds 154, S2 for what a command records as `started_by`, which the acceptance cases 38 and 39 rest on. It adds no behaviour and no public function.

## The specification against the code

Read statement by statement; every one holds.

- **Callers (CC1 to CC3, CG3).** Each of the four commands calls `admit` once, before the state is read, and takes `by` and `started_by` from the admitted identity. No message of the access crate is written in the stub (check 55).
- **The run id (ID1 to ID5, CS1 to CS3).** One read of the clock; `RunId::new(now, entropy.wrapping_add(k))` for `k` below `RUN_ID_TRIES`, which is 16; a run and an unusable mark both take an address, and only those of the same space and workflow; the entropy becomes the one used plus one, wrapping; behind sixteen taken addresses the answer is M12 and nothing changes. `Seed::entropy` replaces the value and is part of the snapshot.
- **The limit (LM1, LM2).** A count of the runs of the space and the workflow whose status is not finished, by the status alone; an unusable address is no run; `skip` has `max_runs` places and `queue` one more.
- **`run_start` (ST1 to ST10).** The order is the workflow, the parameters, the limit. The least undeclared name first, then the declared names in their order, `check_value` before the NUL character. The run is `queued`, manual, run attempt 1, the empty interval at `now` with its milliseconds, the accepted version and text, every declared parameter with the given value or the default, the variables of the space with those it inherits, no step state and no `source_root`.
- **`run_rerun` (RR1 to RR8).** The order is the workflow, the run, the step of the accepted version, the state of the base, the next run attempt, the limit. The new run has the interval of the base, its run attempt plus one, the defaults of the accepted version, the caller as `started_by`; the base is unchanged.
- **`run_resume` (RE1 to RE5) and `run_cancel` (CA1 to CA6).** Neither needs the record of the workflow. A resume is recorded for a run that needs attention, a second time too. A cancel answers a finished run first, then records once; a second cancel records nothing and reads no clock.
- **The messages M1 to M12** are those of section 5.5, each in one place.
- **Nothing more is served than asked.** The public additions are `RUN_ID_TRIES` and `Seed::entropy`; no builder got a public function; no `SeedError` variant was added; no dependency, manifest or lock file changed.

Nothing of a deliberate fault of the developer is left in the product files: the files were read whole, and every one of the 57 faults below is a change against them that a test catches or that this review names.

## The bindings of design review 1

1. The limit is a count by status, with no mark of what made a run: held (`start.rs`, lines 140 to 156).
2. The orders of ST1 and of CA1 are as written: held, and faults 27 and 44 below, which swap them, are caught.
3. No merged specification is edited: held. The diff changes `crates/pero-api/src`, `docs/open-questions.md`, `tasks/159-api-stub-run-changes/` and the new acceptance target, and nothing else.
4. The search of the source writes no number of `.await` and names the five reads of the clock in a comment: held (`crates/pero-api/src/tests/stub.rs`, lines 1443 to 1479).
5. The list of files of section 10; `stub/reload.rs` untouched: held (check 53 prints nothing).

## The rules of CLAUDE.md

- The change stays in `pero-api`; contracts, access and the other crates are unchanged.
- The frozen acceptance tests are unchanged: `git diff --exit-code 228982f1f1322a4497fb55b518dd8ec66ee2b4a0 HEAD -- tests/acceptance/` is silent.
- No `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!` or `unreachable!` outside tests; no `unsafe`; no printing; errors are `ApiError` only.
- Time comes from the clock of the stub alone, in two new places; no random number is asked for, the entropy is given by the seed.
- No request type is defined here; the four are the contract types, which reject unknown fields.
- No guard of the state is held across an `await`; nothing is spawned; no file, no socket, no environment variable.
- The new unit tests poll each future once, wait for no time, open no socket and write no file.

## The tests as a product: deliberate faults

57 faults, one at a time, in a scratch copy of the head under `target/cr1-159/copy/` with its own build folder; the files of the worktree were never changed. Each run: the unit tests of `pero-api` and the acceptance target `api_stub_run_changes`. Without a fault: 112 and 40 passed.

54 are caught, 3 survive. `U` is a unit case of `test-cases.md`, `A` an acceptance case, `AF6` the acceptance test of finding F6 of the design review.

| # | Fault | Caught by |
| --- | --- | --- |
| 1 | The greatest undeclared name is named | U47 |
| 2 | The values are checked before the undeclared names | U47 |
| 3 | The NUL character is checked before `check_value` | U47 |
| 4 | A NUL character is accepted | U46, U47 |
| 5 | A run that needs attention takes no place | U44, U45 |
| 6 | Every run of the space counts | U43, U44; A3, A14, A17, A37, A38 |
| 7 | Runs of the same workflow name in every space count | **survives** (F3) |
| 8 | An unusable address counts as a run | U44, U45, U46, U49; A10, A11 |
| 9 | `>` in place of `>=` | U44, U45, U46; A14 to A17, A25, A36 |
| 10 | `queue` adds no place | U45; A16, A17 |
| 11 | `skip` has one place more | U45, U46; A14, A15, A17, A25, A36 |
| 12 | The clock is read before the limit | U44 |
| 13 | An unusable address is free | U44, U46, U49; A10, A11 |
| 14 | The entropy stays at the one used | U43, U48, U49; twelve acceptance cases |
| 15 | The entropy is the first plus one | U49; A10, A11 |
| 16 | The entropy saturates | U49 |
| 17 | One try fewer | U49; A11 |
| 18 | The entropy moves behind `internal` | U44, U46, U49; A11 |
| 19 | The interval of a start loses its milliseconds | A7 |
| 20 | `started_at` is not `now` | A7 |
| 21 | The parsed copy of a rerun is that of its base | **survives** (F1) |
| 22 | No copy is kept | A6 to A9, A18, A20, A21, A36, A38 |
| 23 | Only the own variables of the space | U48, U49; twelve acceptance cases |
| 24 | The given parameters are ignored | U47; A7, A8 |
| 25 | A given value equal to the default is not `overridden` | A8 |
| 26 | A created run is `running` | U48, U49; twenty acceptance cases |
| 27 | A start checks the limit before the parameters | A13 |
| 28 | A rerun looks for the run before the workflow | U46, U48 |
| 29 | A rerun checks the state of the base before the step | A24 |
| 30 | A rerun checks the limit before the base | U43, U46, U48 |
| 31 | The step is checked against the copy of the base | U48; A24 |
| 32 | The run attempt of the base, not plus one | U46, U48; A20, A21 |
| 33 | The run attempt saturates, no M9 | U46, U48 |
| 34 | A rerun gets the empty interval at `now` | U48; A20, A21, A22, AF6 |
| 35 | A rerun gets the parameters of the base | U48 |
| 36 | A rerun gets the version of the base | U48; A20, A21 |
| 37 | A base that needs attention is accepted | U48 |
| 38 | A `queued` base is accepted | U48 |
| 39 | `started_by` of a rerun is that of the base | A20, A21 |
| 40 | The trigger names the first step | A22 |
| 41 | Every unfinished run is resumed | U43, U44, U46; A28, A39 |
| 42 | A resume is refused for a run with a cancel request | A27 |
| 43 | A second resume is a conflict | U50 |
| 44 | A cancel looks at the request before the finished state | U50; A33, A39 |
| 45 | A second cancel is recorded | U44, U50; A31 |
| 46 | Any request counts as a cancel request | **survives** (F2) |
| 47 | A cancel answers with the summary from before | U43, U50; seven acceptance cases |
| 48 | `by` is the starter of the run | U50; A27, A30, A31, A37, A38 |
| 49 | A cancel refuses a run that needs attention | A27, A32 |
| 50 | A cancel refuses a `queued` run | U40; A32, A36, A38 |
| 51 | A resume needs the record of the workflow | A29 |
| 52 | A resumed run becomes `running` | U43, U50; A26, A27, A28, A37, A38 |
| 53 | The time of a request is `started_at` of the run | U50; eight acceptance cases |
| 54 | `Seed::entropy` adds to the value | U49; A1, A10 |
| 56 | The builder raises a run attempt to 2 (UT5) | U42 |
| 57 | An end time sets the status (UT5) | U42 |
| 58 | The status of a step comes from its attempt (UT5) | U42 |

(There is no fault 55.) Eleven faults are caught by acceptance cases alone (19, 20, 22, 25, 27, 29, 39, 40, 42, 49, 51) and seventeen by unit cases alone (1 to 5, 12, 16, 28, 30, 33, 35, 37, 38, 43, 56 to 58); both suites are in the check, so that is no finding.

## What was run

On macOS, in the worktree at the head `81518fb`, with a clean tree:

- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed.
- `scripts/check.sh`, whole: exit code 0, `==> all checks passed`, 83 test programs, each `test result: ok`. Among them: `pero-api` unit tests 112 passed; `api_stub_run_changes` 40; `api_stub` 59; `api_stub_apply` 38; `api_stub_log` 42; `api_stub_reload` 83; `api_stub_runs` 40; `contracts_run_source_root` 33; `contracts_attempt_log_stop` 39; `dashboard_ui` 49; `skeleton` 43.
- Checks 53, 54 and 55 of `test-cases.md`, with their controls: each as the case says. `nm target/debug/pero` has no symbol of the stub.

On Linux, in a container of `ubuntu:26.04`, the worktree mounted read-only, as an ordinary user. The result lines of the run, word for word; the build lines, the line of each single test and the result of the empty doc tests of `pero-api` are left out:

```
system: Linux 7.0.12-linuxkit aarch64, 12 processors
user: 1001, rustc 1.101.0 (4fe83d837 2026-12-22), cargo 1.101.0 (6b5fa4792 2026-12-16)
== 1. the unit tests of pero-api
test result: ok. 112 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.78s
exit code of 1: 0
== 2. the acceptance target api_stub_run_changes
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
exit code of 2: 0
== 3. the other targets that use the stub
test result: ok. 59 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 38 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 42 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.50s
test result: ok. 83 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 33 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
exit code of 3: 0
== 4. the build folder is cleared
     Removed 6728 files, 3.1GiB total
exit code of 4: 0
```

The seven results of part 3 are, in this order, `api_stub`, `api_stub_apply`, `api_stub_log`, `api_stub_reload`, `api_stub_runs`, `contracts_attempt_log_stop` and `contracts_run_source_root`.

## What was not run

- On Linux: the whole `scripts/check.sh`, the formatter and the linter, `dashboard_ui`, the skeleton and the lightness budget. Only the three parts above ran there. The developer's “Linux lint clean” was not repeated.
- Case 59, three runs of the target in a row, is the step of the integration tester.
- main has moved by one commit since the branch took it (200-engine-core, which changes `pero-engine`, the acceptance harness in `tests/acceptance/src` and `docs/open-questions.md`, and nothing in `pero-api`). The merge was not made or tested in this review. Both sides add a section to `docs/open-questions.md`, so the publish step may have to merge that file by hand.

## Leftovers

Nothing in the source tree. `~/.pero` does not exist, at the start and at the end. No container and no process of this review is left.

Scratch that only `rm` would remove, all ignored by git:

- `target/cr1-159/` in the task worktree: `head.tar`, `copy/` (the scratch copy of the head with the fault switches; its build folder is cleared with `cargo clean`), `out/`, `summ.py`, `linux.sh`, `linux-user.sh`.
- On the volume `pero-linux-target-137`: the folder `/tgt/u159`, emptied by `cargo clean`.
- On the volume `pero-linux-ext4`: the empty folder `/e/cr1-159`.
