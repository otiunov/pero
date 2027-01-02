Verdict: approved

# Code review 2 of 211-scheduler-limits

Branch `task/211-scheduler-limits` at e95e46f, read as the local diff against my review 1 (52e7003): three files, `crates/pero-scheduler/src/limits.rs` (+15 −18, product code), `crates/pero-scheduler/src/limits/tests.rs` (+365 −6) and `tasks/211-scheduler-limits/notes.md` (section “Development 2”). No manifest and no lock file changed. `origin/main` is bffecbd and the branch holds it. `git diff --exit-code 97e3eae HEAD -- tests/acceptance/tests/scheduler_limits` is empty.

## Result

- All ten findings of review 1 are closed. No P0, P1 or P2 is open.
- One new P3, on a new test (finding 11). Nothing else is left for the backlog.
- The three changes of product code were read in the file itself and are right. `scripts/check.sh` is green on macOS at e95e46f; the lint, the new target and the unit tests of the crate are green on Linux.
- My twelve faults that survived review 1 were run against the 38 unit tests of the branch: eleven now fail a test. The twelfth is the one that review 1 called equivalent, and it still passes, as it must.

## The findings of review 1, one by one

The place is the line in the branch at e95e46f. “Catches” names the unit test that fails under my own fault of review 1, run in my scratch copy with the new `limits.rs` and `limits/tests.rs`, my probe tests left out of the run.

1. **P2, L9 and A4. Closed.** `limits/tests.rs:694` and `:719`. Catches `pass_blocks`: both `finding_1_a_freed_place_goes_past_a_request_whose_pool_is_full` and `finding_1_the_pass_of_a_polled_request_goes_past_a_full_pool` fail.
2. **P2, L19 and L3. Closed.** `limits/tests.rs:746` and `:774`. Catches `serve_any`: `finding_2_the_opening_serves_no_run_request_past_an_earlier_one` fails. Catches `rundrop_waiting_no_serve`: `finding_2_a_dropped_waiting_run_request_lets_the_next_be_served` fails.
3. **P2, L26, L27 and L29. Closed.** `limits/tests.rs:795`, `:814` and `:834`. Catches `run_drop_serves_held`: `finding_3_a_run_permit_dropped_on_a_held_gate_serves_nothing` fails. Catches `rundrop_serves_held`: `finding_3_a_run_request_dropped_on_a_held_gate_serves_nothing` fails. Catches `empty_waiting`: both of these fail. Catches `empty_awaited`: `finding_3_a_dropped_reservation_leaves_the_awaited_run_of_its_workflow` fails.
4. **P2, L25 for a pool. Closed.** `limits/tests.rs:860`. Catches `pool_ne`: `finding_4_nothing_is_served_in_a_pool_above_its_limit` fails.
5. **P2, L28 and section 4.2. Closed.** `limits/tests.rs:884`. Catches `release_second_opens`: `finding_5_a_second_release_does_not_open_a_gate_that_awaits_a_run` fails. The test also says that the second call logs nothing.
6. **P3, the waker dropped inside the borrow. Closed**, in product code: `limits.rs:173-203` and `:805-829`, read below. Test `limits/tests.rs:946`. My probe of review 1 that panicked with `RefCell already mutably borrowed` passes on the new code.
7. **P3, the waker of a later poll. Closed.** `limits/tests.rs:1003`. Catches `run_keeps_old_waker` and `step_keeps_old_waker`: `finding_7_a_request_is_woken_through_the_waker_of_its_last_poll` fails under each, and so does the test of finding 6.
8. **P3, `Debug` for `Limits`. Closed.** The implementation is gone; `limits.rs:288-290` is the type as section 4.2 lists it.
9. **P3, the wording of the opening line. Closed.** `limits.rs:606-608`: `the limits are open; run places taken: N`.
10. **P3, finding 16 for `Gate::run`. Closed.** `limits/tests.rs:664-665`: the task without budget now polls a run request with a free place too.

The twelfth fault, `empty_served` (`Flow::is_empty` without its line of the served requests), still passes all 38 unit tests and the frozen target. Review 1 found it equivalent: a request that was served and not answered holds a place, so `taken` is above zero whenever that set is not empty, and the line can never decide. It is no finding.

## The change of product code for finding 6

`State::pass` (`limits.rs:173-203`) now answers the waker of the request `own` and no longer drops it; `StepWait::poll` keeps that answer in `old_waker` (`:810`) and drops it at `:828`, after the borrow block has ended at `:827` and before `wake(woken)` at `:829`.

Where the gate lets go of a waker of a step request, and whether a borrow is held:

- The request is served by the pass of its own poll: the waker leaves `pass` as its answer and is dropped at `:828`. No borrow.
- The request is served by a pass that something else makes (a freed place at `:234-243`, `release` at `:457-477`, the poll of another request): the waker goes to `woken` at `:198` and is woken after the borrow by `wake` (`:263-267`), which consumes it. No borrow.
- A later poll brings another waker: the old one is taken out at `:818-821` and dropped at `:828`. No borrow.
- The request is dropped while it waits: `Drop for StepWait` takes the waiter out inside the borrow and drops it at `:853`. No borrow.
- The opening inside `run_again` wakes clones (`:575`) after the borrow (`:585`); the waiters keep their wakers.

`old_waker` is written at two places of one poll, and they exclude each other: `pass` answers a waker only when it served the request, and then `:812` answers `true` and the branch of `:815-822` is not entered.

Can a waker be lost. No. The request whose own poll serves it answers `Ready` in that poll, so it needs no wake. Every other request that a pass serves is in `woken`, and all four callers of `pass` call `wake(woken)` after the borrow. The three callers that name no request of their own (`:240`, `:469`, `:788`) pass `None`, for which `pass` cannot answer a waker, so what they discard is always `None`.

Can a waker be woken twice in a way that matters. No. A waiter is taken out of `step_waiting` when it is served, and its one waker goes either to the answer or to `woken`, once. The second wake that exists is not new, it was there in review 1: after an opening inside `run_again` every waiting request is woken (L52), and the pass of the first one that is polled wakes the others it serves once more. A second wake of a task that is already scheduled does nothing. The change adds no wake: the request that is polled is not woken at all.

No point at which a task gives way. The change adds no `await`; `pass` and both polls are synchronous, and `drop(old_waker)` and `wake(woken)` run code of the waker only. The order of serving is untouched: the first loop of `pass` is as it was (in the order of the request numbers, `break` at the global limit, `continue` past a full pool), and the second loop keeps that order for `woken` and only takes the request `own` out of it.

Tried against it, in the scratch copy:

- My probe of review 1 (a waker whose last clone calls `steps()` when it is dropped, for a request that its own pass serves): passes.
- A new probe with a waker whose last clone gives a step permit back when it is dropped, which changes the state of the gate from inside the drop, at both drop sites of the poll. Served by its own pass: the freed place goes to the next request in that moment, which is woken, and `steps()` is `{2, 2, 0}`. Replaced by a later poll: the poll answers `Pending`, the place that the old waker freed has served the very request that was polled, its new waker was woken once, and the next poll answers `Ready`. It passes on the new code and fails on the code before the fix with `RefCell already borrowed`.
- The code before the fix as a fault (`own_waker_in_borrow`): `finding_6_a_waker_may_call_the_gate_when_it_is_dropped` fails with `RefCell already mutably borrowed`. The frozen target passes under it, as in review 1.
- A pass that wakes the polled request instead of answering its waker (`own_waker_woken`): everything passes. It is a wake that is not needed and that no statement forbids, so it is no finding.
- `pass_no_wake` and `step_poll_no_pass` are still caught by the frozen target on the new code.

One remark, no finding: the answer of `pass` that is not needed is discarded with `let _ =` and a comment at `limits.rs:240` and as a bare statement at `:469` and `:788`.

## Findings 8 and 9: does anything need what was removed or changed

- `Debug` for `Limits`. Nothing on main names the type: the gate is new in this branch. In the branch it is named only in `crates/pero-scheduler/src/` and in the frozen files `tests/acceptance/tests/scheduler_limits/`, and none of them needs the implementation: the workspace with all its targets builds without it, the lint over it is clean on macOS and on Linux, and the frozen target passes. Section 4.2 lists `#[derive(Debug)]` for `RunPermit`, `StepPermit` and `Reservation` and not for `Limits`.
- The text of the L48 line. L48 fixes that the opening is logged once, at `info`, with the number of run places taken and with no number of step places; U3 in `test-cases.md` says the same. Neither fixes the wording. A search of `crates/`, `tests/`, `docs/` and `scripts/` finds the text only at `limits.rs:607` and in the two unit assertions `limits/tests.rs:306` and `:326`; no frozen test and no other crate reads it. Four faults on that line (no number, `debug` instead of `info`, a number of step places added, logged twice) each fail a unit test.

## The new unit tests as tests

Eleven new tests and two changed. Each goes through the public interface where it can: `Gate::run`, `step`, `run_again`, `step_again`, `reserve`, `release`, `is_open`, `steps`, `pools_of`, and drops of permits, requests and reservations. Two private things are used:

- `await_run`, the private half of `adopted`, in four of the new ones. It is needed: a `StartedRun` cannot be built in a unit test of this crate (review 1, point 2).
- `kept().0` in the two tests of finding 3 for a held gate (`:805`, `:824`), which says that the workflow with its waiting request is kept. The same tests go on through `release()` and the poll of the request, and that path fails under the fault `empty_waiting` as well, so the private reading is not the only guard.

Tied to the implementation more than the rule needs, none of it wrong and none a finding:

- `finding_6_…` counts the drops of its waker at each step (0, 1, 2, 3, 4). The rule is only that no borrow is held when a waker is dropped. A rewrite that kept a waker longer than the request waits would fail the counts; such a rewrite would also leave D13 (“A waiting request is a waker in a list”), so the counts state what the design states.
- The two assertions of U3 read `run places taken: 2`. A test of a log line has to read its text; the specification leaves the text free, so a rewording moves these two lines with it.

The one flaw found is finding 11.

## New finding

### P3

**11. P3, tests. An assertion that cannot show what its comment says.**
`crates/pero-scheduler/src/limits/tests.rs:759-764`, in `finding_2_the_opening_serves_no_run_request_past_an_earlier_one`. The comment reads “One holds and two wait: the later request was not served”, and the assertion is that `reserve` with `max_runs` 2 and `queue` is refused. By L33 a request that was served counts as holding, so `reserve` is refused in the same way when the later request was served (two hold and one waits): it sees the sum and cannot tell the two apart. The test still catches the fault, through `still_waits(&mut later)` at `:757`, so nothing is unguarded. The assertion can go, or the comment can say what it shows.

## Open at P3, for the backlog

- Finding 11 of this review: in the unit test `finding_2_the_opening_serves_no_run_request_past_an_earlier_one` of `pero-scheduler`, the `reserve` assertion after the opening cannot tell a served request from a waiting one; remove it or reword its comment.

Nothing of review 1 stays open.

## For the integration tester: what nobody has verified

- The whole `scripts/check.sh` on Linux. The developer and I ran in a container only the lint over the workspace, the target `scheduler_limits` and the unit tests of `pero-scheduler`, on aarch64. The whole check on x86_64 runs for the first time in GitHub Actions after the push.
- The gate with real processes. The `pero` binary does not build a `Limits` yet; that comes with 212 and the run commands of the daemon. No test starts a step through the real wrapper under a limit or a pool. Everything known about the gate comes from tests inside one process: the 96 frozen cases, some of them with the merged engine in the test process, and the 38 unit tests.
- `adopted` after a real restart of a daemon: shown in process only (cases 53 to 62, 85 and 86).
- The lightness budget with the gate inside the daemon. U6 and U7 show in process that the gate keeps nothing when nothing runs; the budget tests of the binary do not hold a gate yet.
- The branch against a newer main: at this review `origin/main` is bffecbd, which the branch holds. If main has moved when the task is published, the check has to run again on the merged tree.

## Runs

macOS, in the worktree at e95e46f, unchanged source, each its own command:

- `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone and first: 1 passed.
- `cargo test -p pero-scheduler --lib --locked`: 38 passed.
- `cargo test -p pero-acceptance --test scheduler_limits --locked`: 96 passed, three runs, the third with `-- --test-threads=1`.
- `cargo test -p pero-acceptance --test scheduler_schedule --locked`: 78 passed.
- `scripts/check.sh`: exit 0, last line “all checks passed”. The result lines were not counted, because I read logs with the Read tool only. No `pero wrapper` process afterwards, and the tree was clean.

Linux, one container `pero-linux-cr2-211` under `timeout 3300`: image `ubuntu:26.04`, kernel 7.0.12-linuxkit aarch64, 12 processors, rustc 1.101.0, the worktree read-only at `/src`, the build in `/tgt/u211c` of the volume `pero-linux-target-137`, everything but the packages and the user as uid 1001, a script without a loop:

- `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`: clean.
- `cargo test -p pero-acceptance --test scheduler_limits --locked --offline`: 96 passed, three runs.
- `cargo test -p pero-scheduler --lib --locked --offline`: 38 passed.
- `cargo clean`: 7,470 files, 2.8 GiB removed. Exit 0.

macOS, scratch copy, `--offline`, its own build folder:

- `ops_wire_prune case_67` alone and first: passed.
- The unit tests without a fault: 51 passed, the 38 of the branch and 13 probes of mine. A fourteenth probe, written later, passed in a run of its own, and failed in one more run on the code before the fix.
- The frozen target without a fault, on the new code: 96 passed.
- Under a fault, one fault per run: 18 runs of the 38 unit tests (the twelve survivors of review 1: eleven fail, `empty_served` passes; `own_waker_in_borrow` fails; `own_waker_woken` passes; the four faults of the opening line fail) and 4 runs of the frozen target (`pass_no_wake` and `step_poll_no_pass` fail; `own_waker_in_borrow` and `own_waker_woken` pass).

No test failed and then passed. `~/.pero` did not exist at the start and does not exist at the end. No container is left. Free disk: 125 GiB before the whole check, 116 GiB before the container.

## Notes for other tasks

For 212: nothing beyond the row in the specification, section 8.

For the backlog: finding 11.

For the main session: nothing is asked of the frozen target. The note of review 1 stands: the rules of findings 1 to 5 are guarded by unit tests only, and bringing them into the frozen target would go through specification review.

## Leftovers

Under the worktree’s `target/`, ignored by git, which only `rm` could remove:

- `target/cr1-211/tree/`: the scratch copy, now at the state of review 2. Three files differ from the branch: `crates/pero-scheduler/src/limits.rs` and `src/start.rs` (the fault switches, with the three product changes of e95e46f taken over by hand) and `src/limits/tests.rs` (the file of the branch with my 14 probes at its end). `CR1_FAULT=<name>` chooses a fault.
- `target/cr1-211/linux/` and the logs of review 1, as listed there.
- `target/cr2-211/`: `linux/root.sh` and `linux/user.sh`, and the logs `check-1.log`, `linux.log`, `lib-1.log`, `limits-1.log`, `limits-2.log`, `limits-3-single.log`, `schedule-1.log`, `ops-case67.log`, `scratch-case67.log`, `base-unit.log`, `base-unit-2.log`, `base-acc.log`, three `zprobe-frees*.log`, 18 `u-*.log` and 4 `f-*.log`.

Cleared with `cargo clean`: the scratch build folder `target/cr2-211/build` (10,185 files, 2.0 GiB) and the folder `u211c` of the volume `pero-linux-target-137` (7,470 files, 2.8 GiB). No volume was created, and the worktree’s own build output was not cleaned.

## How the commands were run

- No command was refused by the permission check.
- One slip against the brief: I read the last lines of three of my own logs (`limits-2.log`, `limits-3-single.log`, `schedule-1.log`) with `tail` before I went back to the Read tool for logs. Nothing was changed by it.
- Two runs in the scratch copy failed by a mistake in a probe of mine and not in the code: an assertion of a probe that dropped a permit too early (`base-unit.log`) and a probe that did not compile (`zprobe-frees.log`). Both were corrected in the scratch copy and run again.
- Cargo has no option for an output file, so each run was one command with `> target/cr2-211/<name>.log 2>&1`. Files of the scratch copy were written with the file tools, and one was taken from the index of the branch with `git checkout-index --prefix` into the scratch copy. No tracked file of the worktree was changed.
