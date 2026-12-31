Verdict: approved

# Code review 2 of 200-engine-core

Reviewed: the difference `9e96cbe..bc89cdf` of the branch `task/200-engine-core`: `8ea17a3` (unit tests, and one comment in `crates/pero-engine/src/run.rs`) and `bc89cdf` (notes, section “Development 2”). Against: `code-review-1.md`, `spec.md` and `CLAUDE.md`.

## Summary

- Both P2 findings of review 1 are closed. My own faults 21, 22, 67, 48 and 49, seeded again from my own scratch copy, each fail a named new test; so do five of six neighbours.
- The P3 findings 3, 4, 5, 6, 7 and 10 are closed too; each new test fails under the fault that the finding names.
- No product line changed except the comment of finding 10. Nothing under `tests/acceptance/` changed, and no manifest.
- The unit tests (44), both acceptance targets and `scripts/check.sh` are green.
- No P0, P1 or P2 is open. Five P3 stay for the backlog: 8, 9 and 11 of review 1, and two new ones below.

## The findings of review 1

| # | Level | State | What closes it, and what shows it |
| --- | --- | --- | --- |
| 1 | P2 | Closed | `crates/pero-engine/src/tests/halted.rs`, three tests: a step that becomes ready in a run that needs attention, the same in a broken run, and a permit that comes with the end of a lost attempt. Faults 21, 22 and 67 fail them, see below |
| 2 | P2 | Closed | `crates/pero-engine/src/tests/starting.rs`: `a_folder_under_both_apps_roots_is_taken_from_the_root_of_the_space` and `a_folder_under_one_apps_root_is_found_whichever_root_has_it`, on a bench whose space file names `apps_root`, so that `Space::apps_roots()` has two entries; the first test compares that list as well. Faults 48 and 49 fail them |
| 3 | P3 | Closed | `order::a_later_request_for_an_earlier_step_starts_first_when_both_permits_are_there`; fault 5 fails it |
| 4 | P3 | Closed | `broken::an_attempt_whose_process_write_is_refused_is_still_awaited`; fault 86 fails it |
| 5 | P3 | Closed | The third test of `halted.rs` compares the drop of the permit of the lost attempt; fault 66 fails it |
| 6 | P3 | Closed | `ends::the_result_of_an_attempt_is_read_once`, also after an error of the wait and without a result; fault 74 fails it |
| 7 | P3 | Closed | `starting::the_output_folder_is_not_created_when_the_working_directory_is_refused`; fault 112 fails it |
| 8 | P3 | Open, backlog | The grace on the real path. For the acceptance test author through specification review, as review 1 says |
| 9 | P3 | Open, backlog | A unit test that waits for an event that never comes still hangs; the waits of the bench are unchanged. The new tests are built so that a wrong start ends by itself (`TestLauncher::at_once`, a permit that is ready): all 17 fault runs of this review ended by themselves |
| 10 | P3 | Closed | The comment at `crates/pero-engine/src/run.rs:173-174` now says what the code does |
| 11 | P3 | Open, backlog | `Graph::new` is quadratic |

## Findings of this review

**1. P3. A permit that comes with an end whose write is refused.** `crates/pero-engine/src/run.rs:189`. Z1 point 1 (“No start sequence begins any more”). Found by trying the neighbours of fault 67: fault 122, in which the check of a permit looks at needs attention only, so that a permit that is there in the same poll as the end that breaks the run starts its step, passes the 44 unit tests and the 72 cases of `engine_core`. The third test of `halted.rs` is this scene for a lost attempt; its twin with `bench.store.refuse(…)` in place of the loss is missing. It does not reopen finding 1 of review 1: the three scenes it named are there, `halted` itself is held for both states (faults 21 and 22), and of the four pairs of a place and a state only this one is left.

**2. P3. The third test of `halted.rs` does not say that it pins a choice of the code.** `crates/pero-engine/src/tests/halted.rs:77-104`. Its comment names L2, Z1 point 1, E6 and A8. Two things in its compared list are in none of them: that the end of an attempt is handled before a permit of the same poll, and that the permit of the lost attempt is dropped before the run state is written. Only `notes.md` says so. See the ruling below; one sentence in the comment of the test would do, or a comparison of what L2 alone says: after the event `run needs_attention` no `ask`, no `start` and no state `running` follows.

## Ruling on the pinned order

**A unit test may pin it; no finding against the test itself.**

- What binds 201 to 204 is the specification, the frozen acceptance tests and the four rules of section 8. None of them names the order of two events that arrive in one poll, and the test changes none of them.
- The unit tests are not frozen. They belong to `crates/pero-engine`, which every one of 201 to 204 owns in its turn, so a developer who changes the choice changes this test in the same commit, and the reviewer of that task sees why.
- The scene cannot be had without the choice. A permit can be in hand for a halted run only when it came in the same poll as the end that halted it, because every pending request is dropped at that moment. With the other order the step would start before the run is halted, which the specification allows, and the check at `run.rs:189` would be dead code. So the test holds the choice together with what L2 and Z1 then ask: the end came first, so no start sequence begins. Review 1 asked for exactly this scene.
- With fault 68 (permits before ends) the test fails, as the developer read it. I ran it.
- What is missing is only that the test says so itself (finding 2, P3).

## Seeded faults

In a scratch copy of the head `bc89cdf` with a build folder of its own (`target/cr2-200/ws/`, never in the files of the worktree), with the product files of review 1 that hold the faults, and six new neighbours. One run of the unit tests per fault; without a fault 44 passed. Every run ended by itself.

| Fault | What it does | The tests that fail |
| --- | --- | --- |
| 21 | `halted` ignores needs attention | `halted::a_step_that_becomes_ready_in_a_run_that_needs_attention_is_not_asked_for`, `halted::a_permit_that_comes_with_the_end_of_a_lost_attempt_starts_nothing` |
| 22 | `halted` ignores a broken run | `halted::a_step_that_becomes_ready_in_a_broken_run_is_not_asked_for` |
| 67 | A permit for a halted run starts its step | `halted::a_permit_that_comes_with_the_end_of_a_lost_attempt_starts_nothing` |
| 48 | The apps roots reversed | `starting::a_folder_under_both_apps_roots_is_taken_from_the_root_of_the_space` |
| 49 | Only the last apps root | Both tests of the apps roots |
| 5 | Permits not sorted | `order::a_later_request_for_an_earlier_step_starts_first_when_both_permits_are_there` |
| 86 | The attempt dropped when the `process` write fails | `broken::an_attempt_whose_process_write_is_refused_is_still_awaited` |
| 66 | The permit of a lost attempt never dropped | `halted::a_permit_that_comes_with_the_end_of_a_lost_attempt_starts_nothing` |
| 74 | The result read twice | `ends::the_result_of_an_attempt_is_read_once` |
| 112 | The output folder before the lookup | `starting::the_output_folder_is_not_created_when_the_working_directory_is_refused` |
| 68 | Permits before ends in the same poll | `halted::a_permit_that_comes_with_the_end_of_a_lost_attempt_starts_nothing` (the pinned choice) |

The neighbours, new in this review:

| Fault | What it does | The tests that fail |
| --- | --- | --- |
| 118 | Only the first apps root | `starting::a_folder_under_one_apps_root_is_found_whichever_root_has_it` |
| 121 | No check before new requests after a success | Both tests of a step that becomes ready in a halted run |
| 124 | That check sees needs attention only | `halted::a_step_that_becomes_ready_in_a_broken_run_is_not_asked_for` |
| 125 | That check sees a broken run only | `halted::a_step_that_becomes_ready_in_a_run_that_needs_attention_is_not_asked_for` |
| 123 | The check of a permit sees a broken run only | `halted::a_permit_that_comes_with_the_end_of_a_lost_attempt_starts_nothing` |
| 122 | The check of a permit sees needs attention only | **None.** Also passes `engine_core`; `engine_core_real` has no gate by hand and was not run against it. Finding 1, P3 |

Of the twelve survivors of review 1, ten are caught by a unit test now (21, 22, 67, 48, 49, 5, 86, 66, 74, 112), 68 is the open choice that a test now pins, and 117 is finding 8 of review 1.

## What else changed

- `crates/pero-engine/src/run.rs`: two comment lines for one, nothing else.
- `crates/pero-engine/src/tests/support.rs`: the stand-in store can refuse a later write of a name (`refuse_after`) and records every call of `step_result`; the stand-in launcher can end the attempts of one step at once; the bench can be built with a space file that names `apps_root`. The new tests work in the temporary folder of the bench, wait for no real time and use no network.
- No file under `tests/acceptance/` and no manifest changed since the freeze commit `7bb5502` and since review 1.

## What was run

On macOS, in the worktree, at `bc89cdf`:

- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and before everything else: 1 passed.
- `cargo test -p pero-engine --lib`: 44 passed.
- `cargo test -p pero-acceptance --test engine_core`: 72 passed.
- `cargo test -p pero-acceptance --test engine_core_real -- --test-threads=1`, not interrupted: 8 passed; `pgrep -fl "pero wrapper|pero daemon"` after it: nothing.
- `scripts/check.sh`, whole, once: exit code 0, “all checks passed”, 82 test programs, no failure; `pgrep` after it: nothing.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean.

On Linux (aarch64, the container `pero-linux-cr2-200` of the image `ubuntu:26.04`, the worktree read-only, as an ordinary user, the temporary folder on a tmpfs): the unit tests of `pero-engine`, 44 passed. The two acceptance targets and the whole workspace were not run on Linux in this iteration; no product code changed since review 1, where both targets ran there.

In the scratch copy: the unit tests without a fault (44 passed), with each of the 17 faults above, and `engine_core` with fault 122.

## Leftovers

- `target/cr2-200/` in the worktree, ignored by git: `head.tar`, the scratch copy `ws/` with the seeded faults and without build output (removed with `cargo clean`, 1.7 GiB), the two scripts of the container run, and the outputs in `out/`. `target/cr1-200/` of review 1 is still there, without build output.
- In the docker volume `pero-linux-target-137`: the folder `u200`, empty after `cargo clean` inside the container. No container is left.
- No background command had to be stopped, and nothing was signalled.
- No folder `.pero` exists in the home folder, at the start and at the end.
- No tracked file was changed except this review.
