Verdict: changes requested

# Code review 1 of 211-scheduler-limits

Branch `task/211-scheduler-limits` at 744a762, read as the local diff against `origin/main` (bffecbd). The product change is in `crates/pero-scheduler/` only: `src/limits.rs` and `src/limits/tests.rs` (new), `src/start.rs`, `src/error.rs`, `src/lib.rs`, `src/tests.rs`, and the feature `rt` of `tokio` in `Cargo.toml`. The developer’s two commits (0f97a71, 744a762) touch that crate and `notes.md` and nothing else; `git diff --exit-code 97e3eae HEAD -- tests/acceptance/tests/scheduler_limits` is empty.

## Result

- No P0 and no P1. `limits.rs` and `start.rs` were read whole against L1 to L54, and no statement was found broken. `scripts/check.sh` is green on macOS; the lint and the new target are green on Linux.
- Five P2 findings, all on the tests. Nine seeded faults that each break a numbered statement of the specification pass the 96 frozen cases and the 27 unit tests. The code is right in all nine places: the probe tests named below pass on the code of the branch and fail under the fault. What is missing is a test that would notice a later change of that code.
- Five P3 findings, for the backlog.

The developer cannot change the frozen cases. Each P2 is closed by a unit test in `crates/pero-scheduler/src/limits/tests.rs`; everything such a test needs is reachable through `Gate`, `reserve`, `release` and the private half `await_run`. No finding asks for a change of product code.

## Findings

### P2

**1. P2, tests. L9 and A4: the pass goes past a request whose pool is full.**
`crates/pero-scheduler/src/limits.rs:181-183`, the `continue` of `State::pass`; no test in `crates/pero-scheduler/src/limits/tests.rs`.
L9: “A request that cannot be served stays where it is in the order.” A4: “A step request whose pool is full is passed by later requests that can run.” With `continue` turned into `break` (fault `pass_blocks`) a later request that has a place stays behind a request of a full pool, both at a freed place and at its own poll after an opening inside `run_again`, and every test passes. The frozen cases show the rule only for a request that asks, which does not depend on the pass.
Closes it: a request of a full pool waits, a later request without a pool waits for the global limit, a permit is dropped, and `steps()` and the poll of the later request say it was served; the same once through the pass of L53.

**2. P2, tests. L19: the order of run requests with different `max_runs`, at the time of serving.**
`limits.rs:100-110` (`Flow::serve`) and `limits.rs:753-760` (`Drop for RunWait`).
(a) L19: “no later request of the workflow is served before it, whatever its own `max_runs`.” A `serve` that gives a place to every waiting request that fits its own `max_runs` (fault `serve_any`) passes everything. It shows at an opening (L29) with one place taken, a request with `max_runs` 1 and behind it one with `max_runs` 2. The frozen case for “whatever its own `max_runs`” covers the request that asks (the fault `run_overtakes` is caught), not the serving.
(b) Detail 3 of the developer’s notes: a waiting request that is dropped lets the one behind it be served. Without the `serve` for a dropped request that had not been served (fault `rundrop_waiting_no_serve`) everything passes, so the behaviour that the notes record has no test.
Closes it: one test for each, with two requests of one workflow whose `max_runs` differ.

**3. P2, tests. L26, L27, L29: a held gate when a place, a request or a reservation of the same workflow goes away.**
`limits.rs:244-251` (`Shared::free_run`), `limits.rs:750-762` (`Drop for RunWait`), `limits.rs:90-96` (`Flow::is_empty`).
L26: “While the gate is held, no `Gate::run` and no `Gate::step` completes.” L29: the opening serves the waiting run requests of every workflow. L27 with L33: an awaited run counts as holding until it asks. Four faults pass everything:
- `run_drop_serves_held`: the `if open` of `free_run` removed, so a run permit that is dropped on a held gate serves the waiting request of its workflow;
- `rundrop_serves_held`: the same `if open` in `Drop for RunWait`, for a request that is dropped on a held gate;
- `empty_waiting`: `is_empty` without its third line, so a workflow that has only a waiting request is tidied away when a permit or another request of it is dropped on a held gate; the request is then never served, not at the opening either;
- `empty_awaited`: `is_empty` without its second line, so a workflow that has only an awaited run is tidied away when a reservation of it is dropped; `reserve` then allows a run beside the awaited one, and the gate never opens, because the count of awaited runs keeps the run that was lost.
No frozen case of the held gate drops a permit, a request or a reservation of a workflow that still has something waiting or awaited.
Closes it, on a held gate: (i) a run asks `run_again`, a second run of the workflow asks `Gate::run`, the permit is dropped, the request is still Pending, and `release()` serves it; (ii) two requests of one workflow, the first is dropped, the second as in (i); (iii) an awaited run, a reservation of its workflow with `max_runs` 2 is allowed and dropped, `reserve` with `max_runs` 1 is then `Busy`, and the `run_again` of the run opens the released gate.

**4. P2, tests. L25 for a pool: nothing is served in a pool that holds more places than its limit.**
`limits.rs:145-148` (`State::has_room`).
L25: “While more places are taken than a limit allows, nothing is served under that limit.” The tests show it for the global limit and for the runs of a workflow (the faults `global_ne` and `run_ne` are caught). For a pool the `<` can be `!=` (fault `pool_ne`) and everything passes: after two `step_again` in a pool with the limit 1 a `Gate::step` of that pool is served at once.
Closes it: two `step_again` in a pool with the limit 1, a `Gate::step` of the pool waits, and still waits after one of the two permits is dropped.

**5. P2, tests. L28 and section 4.2: a second `release()` while a run is awaited.**
`limits.rs:465-467`.
Section 4.2: “The second call does nothing.” L28: the gate opens when `release()` has been called and no run is awaited. A second `release()` that opens a gate which still awaits a run (fault `release_second_opens`) passes everything; the only second calls in the tests are on a gate that is already open (`limits/tests.rs:308` and `:329`).
Closes it: `await_run`, `release()`, `release()`, and `is_open()` is still `false`.

### P3

**6. P3. The waker of a request that serves itself is dropped while the state is borrowed.**
`limits.rs:190-197`. The module documentation (`limits.rs:9-11`) says that no value of another crate is dropped while the state is borrowed, and every other place keeps to it (`old_waker`, `reservation`, `gone`, the `waiter` of both `Drop`s). In `State::pass`, for `own == Some(id)`, the `StepWaiter` with its `Waker` is dropped inside the `borrow_mut` of `StepWait::poll`. A probe with a waker whose last clone calls `steps()` when it is dropped panics with `RefCell already mutably borrowed`, in the poll that follows an opening inside `run_again`. It cannot happen with the engine as merged: `Pending` keeps the `Arc<Flag>` of every slot alive, and a task waker of Tokio runs no code of the gate when it is dropped. L4 speaks of calling a waker, so this is against the invariant the module states for itself and not against a statement of the specification.

**7. P3, tests. The waker of a later poll.**
`limits.rs:712-720` and `limits.rs:818-825`. A request that is polled again with another waker must be woken through that one, which is the contract of `std::future::Future`. With the replacement left out (faults `run_keeps_old_waker` and `step_keeps_old_waker`) everything passes. The engine polls a request with the same waker every time, so nothing shows today.

**8. P3. `Limits` implements `Debug`, which section 4.2 does not list.**
`limits.rs:286-294`. Recorded by the developer. It prints `max_steps` and `open`. Nothing needs it: the workspace with all its targets compiles without it (tried in the scratch copy).

**9. P3. The line of the opening reads “1 run places are taken” for one place.**
`limits.rs:611`, L48. Wording only.

**10. P3, tests. Finding 16 of design review 2 is not shown for `Gate::run`.**
`limits/tests.rs:643-669` polls `run_again`, `step_again` and a `Gate::step` with a free place in a task without budget. `Gate::run` with a free place (L18) is the fourth future of the gate and is not there. A probe shows that it completes at its first poll.

## The points of the brief

### 1. The three recorded details

- **(1) `Debug` by hand.** Not a departure for the permits and the reservation: section 4.2 asks for the trait, which is there, and says nothing of the text. The hand-written texts hold the names of the space, the workflow and the pool (with its owner) and end with `..`; no waker, no future, no state, nothing secret. No frozen test reads the text; all 96 compile against it and pass. `Limits: Debug` is outside section 4.2: finding 8.
- **(2) “the command” in the line of L47.** Carried by L47: the line has the space, the workflow, the run id, the key and the pool, at `warn`, once for each call (`limits.rs:540-548`; U2 and the faults `place_no_warn`, `place_warn_info`, `place_warn_no_run` hold it).
- **(3) Serving inside the drop of a waiting run request.** Carried by L3 with L19: L3 takes the dropped request out of the order, and L19 then asks that the first waiting request “is served when the places taken are fewer than” its `max_runs`; without the call a request with a larger `max_runs` would wait for a place that is free. It cannot serve out of order: it is the one `Flow::serve`, which only ever takes the first waiting request. It does not re-enter the gate under a borrow: the block of `limits.rs:747-764` ends before `drop(waiter)` and `wake(woken)`. A waker that calls back into `Limits` runs after the borrow, as U5 shows for the other wakes. On a held gate it serves nothing (`if open`). Its tests are missing: findings 2 (b) and 3.

### 2. The private halves

- `Reservation::bind` (`limits.rs:931-934`) takes the run id and calls `bind_ended(run_id, ended_of(started))`: nothing else.
- `LimitedStarts::start_scheduled` (`start.rs:125-145`) calls `start_limited` with two closures: the `start_run` of L41 and a `bind` that reads `run_ref()` and binds. The decision, the log line, the one `await` and the drop on an error are all in `start_limited`.
- `Limits::adopted` (`limits.rs:410-422`) is more than a pass: the choice by status of L27 is in the public half, and the unit tests reach only `await_run` and `expect_run`. It is held by the frozen cases: the faults `adopted_no_running`, `adopted_no_attention`, `adopted_cancel_counts` and `adopted_no_queued`, all seeded in the public half, are caught.
- A frozen case goes through each public half: besides the four above, `look_budget` (in `ended_of`, which only `bind` and `adopted` call), `starts_other_gate` (in `LimitedStarts::new`), `start_entropy` and `start_no_bind` (in the closures of `start_scheduled`) are caught by the frozen target.

### 3. The opening inside `run_again` (design review 1, finding 1)

`Limits::again` (`limits.rs:556-594`): the place of the run is taken first, then `open_up` serves the run requests against a count that holds it, then the wakers of the waiting step requests are cloned and woken after the borrow; no pass. `step_again` (`limits.rs:642-655`) takes its places and makes no pass. A waiting request makes the pass at its own poll (`limits.rs:809-814`). I could not break it: the faults `again_pass`, `again_no_wake`, `again_serves_first`, `again_ignores_released`, `step_again_pass_before`, `step_again_pass_after`, `step_again_nothing`, `step_again_no_pool`, `step_poll_no_pass` and `open_no_run_serve` are all caught by the frozen cases, and a probe of the pass of L53 with a full pool in front passes on the code.

### 4. No point at which a task gives way

The new code awaits in three places: `RunWait` (`limits.rs:618-627`), `StepWait` (`limits.rs:629-636`) and the one `create().await` of `start_limited` (`start.rs:174`). The two futures are written by hand, answer in the poll that asks when a place is free, and never read the cooperative budget. `run_again` and `step_again` have no `await` in their bodies, so they complete at the first poll whatever the budget of the caller. `ended_of` awaits `StartedRun::end()` inside `tokio::task::coop::unconstrained` and is polled only by the look of `reserve`, with `Waker::noop()`. The unit test of finding 16 and my probe for `Gate::run` pass in a task whose budget is used up; the faults `look_budget` and `start_yields_before_bind` are caught.

### 5. Memory

`State` has `step_waiting`, `step_served`, `pools`, `flows` and `told`; a `Flow` has `taken`, `awaited`, `waiting`, `served` and `reservations`. Every path that makes a workflow entry puts something into it in the same borrow, and every path that takes something out calls `tidy` (`free_run`, `look`, both `Drop`s of a request and of a reservation). A pool entry is removed at zero. `told` is filled only on a held gate and replaced by an empty set in `open_up`. U6 and U7 read all of it through `kept()`, and the faults `pool_entry_kept`, `open_keeps_told`, `again_told_open`, `rundrop_stays`, `stepdrop_stays`, `resdrop_keeps`, `empty_taken` and `empty_reservations` are caught. What stays by design is K5. No leak found.

### 6. The feature `rt`

`Cargo.toml:18` adds `rt` and nothing else; `Cargo.lock` is unchanged. Product code uses it once, `tokio::task::coop::unconstrained` at `limits.rs:275`. `spawn_local` is in one unit test (`limits/tests.rs:647`). No new signature has a `Send` bound: `Ended` is a boxed future without `Send`, `start_limited` is generic without it. Nothing of `rt-multi-thread`, `time` or `full`.

### 7. The tests as a product

In a scratch copy of the tracked tree, with its own build folder, each fault behind a switch that the environment variable `CR1_FAULT` names, so one build serves all of them and the code without the variable is the code of the branch (the scratch copy passes 96 and 27 without it).

- 109 faults, one at a time. The gross one first (`new_open`, a gate that starts open): 28 frozen cases fail.
- 94 were run against the frozen target: 82 caught, 12 pass.
- 15 that only the inside of the crate shows (the log lines of U1 to U4 and three of the memory statements) were run against the unit tests: all caught.
- The 12 that pass the frozen target were run against the unit tests: all 12 pass there too.
- Of these 12, nine break a numbered statement (findings 1 to 5), two break the contract of `Future` (finding 7), and one is equivalent: `empty_served`, `is_empty` without its fourth line, because a served request holds a place, so `served` is never filled while `taken` is 0.
- Each of the eleven is shown to be a real difference by a probe test in the scratch copy that passes without the fault and fails with it: `pass_blocks` (two probes), `serve_any`, `rundrop_waiting_no_serve`, `run_drop_serves_held`, `rundrop_serves_held`, `empty_waiting` (two probes), `empty_awaited`, `pool_ne`, `release_second_opens`, and one probe for both waker faults.

What the eleven change, for the reviewer of iteration 2:

- `pass_blocks`: `limits.rs:182`, `continue` becomes `break`.
- `serve_any`: `Flow::serve` gives a place to every waiting request with `taken < max_runs` of its own, in order, and does not stop at the first that does not fit.
- `rundrop_waiting_no_serve`: `limits.rs:758-760` runs only when the dropped request had been served.
- `run_drop_serves_held`: `limits.rs:247`, `if open` removed.
- `rundrop_serves_held`: `limits.rs:758`, `if open` removed.
- `empty_waiting`, `empty_awaited`: `limits.rs:93` or `limits.rs:92` removed.
- `pool_ne`: `limits.rs:147`, `<` becomes `!=`.
- `release_second_opens`: `limits.rs:465-467`, a second call on a gate that is not open opens it.
- `run_keeps_old_waker`, `step_keeps_old_waker`: the blocks at `limits.rs:712-720` and `limits.rs:818-825` removed.

The 82 that the frozen target catches: `new_open`, `release_nothing`, `global_plus_one`, `global_ne`, `pool_plus_one`, `run_plus_one`, `run_ne`, `take_no_pool`, `free_keeps_pool`, `pass_held`, `pass_reverse`, `pass_no_pool`, `pass_no_wake`, `serve_last`, `serve_first_max`, `serve_no_wake`, `open_no_run_serve`, `drop_no_pass`, `run_drop_keeps`, `run_drop_no_serve`, `run_drop_step_pass`, `look_budget`, `look_removes_unended`, `reserve_no_look`, `reserve_no_awaited`, `reserve_no_requests`, `reserve_no_reservations`, `reserve_queue_none`, `reserve_skip_queues`, `reserve_no_queue_above`, `reserve_off_by_one`, `reserve_held_refuses`, `reserve_refusal_leaves`, `reserve_swap_errors`, `adopted_no_running`, `adopted_no_attention`, `adopted_cancel_counts`, `adopted_no_queued`, `await_ignores_open`, `await_ignores_told`, `release_ignores_awaited`, `release_no_pass`, `is_open_released`, `steps_count_served`, `steps_held_zero`, `pools_all_waiting`, `pools_skip_idle`, `place_by_space`, `place_name_only`, `place_missing_blocks`, `again_serves_first`, `again_no_told`, `again_ignores_released`, `again_pass`, `again_no_wake`, `step_again_no_pool`, `step_again_pass_before`, `step_again_nothing`, `step_again_pass_after`, `run_keeps_reservation`, `run_ignores_held`, `run_overtakes`, `rundrop_stays`, `rundrop_served_keeps`, `rundrop_no_serve`, `step_ask_no_pass`, `step_ignores_held`, `step_poll_no_pass`, `stepdrop_stays`, `stepdrop_served_keeps`, `bind_live`, `resdrop_keeps`, `empty_taken`, `empty_reservations`, `starts_other_gate`, `start_entropy`, `start_no_bind`, `start_skip_always`, `start_creates_on_refusal`, `start_yields_before_bind`, `start_keeps_on_error`, `start_err_skipped`.

The 15 that the unit tests catch: `pool_entry_kept`, `open_keeps_told`, `again_told_open`, `place_no_warn`, `place_warn_info`, `place_warn_no_run`, `again_log_none`, `open_log_debug`, `open_log_steps`, `open_log_twice`, `start_no_log`, `start_log_debug`, `start_log_no_fire`, `start_log_no_reason`, `start_logs_run`.

No fault was seeded in a tracked file of the worktree, and none was run against a target with the real wrapper. The author’s matrix under `target/acc-211/` was not opened. The section “Acceptance tests” of `notes.md`, which the brief told me to read first, names the author’s faults in prose; my list was made from the code.

### 8. The code rules, by reading

- Errors: `OverlapError` (`error.rs:65-86`) is the text of section 4.3: named `…Error`, `thiserror`, the space, the workflow and `max_runs` in the fields, messages in lower case without a full stop, not `#[non_exhaustive]`. `LimitedStarts` hands on `StartRunError` unchanged. No `String`, `anyhow` or boxed error in a public signature.
- No `unwrap`, `expect`, `panic!`, `todo!`, `unreachable!` outside tests; `unwrap_or` and `saturating_sub` where a count could go wrong. The one index, `reservations[index]` at `limits.rs:389`, is under `while index < reservations.len()`.
- No print. Three log lines, through the `log` facade, each written after the borrow has ended: `limits.rs:540` (`warn`, L47), `limits.rs:611` (`info`, L48), `start.rs:164` (`info`, L46). They hold names, ids and numbers (L49).
- No clock, no timer, no task, no thread, no file (L2). No `unsafe`, no `cfg(target_os)`.
- Maps and sets are `BTreeMap` and `BTreeSet` wherever their order decides something (the order of arrival, `pools_of`). `told` is a `HashSet<RunRef>`: `RunRef` has `Hash` and no `Ord`, and the set is only asked `contains`, never walked, so no order reaches a log or a file.
- Comments and documentation are in English and say why.
- Unit tests: temporary folders, no network, no sleep, `#[tokio::test(flavor = "local")]`.

### 9. Linux

One container, `ubuntu:26.04`, an ordinary user, the source mounted read-only, my own build in the folder `u211c` of the shared target volume: `cargo clippy --workspace --all-targets --locked -- -D warnings` clean; `scheduler_limits` 96 passed three times and once more with one test thread; `pero-scheduler --lib` 27 passed. No race showed.

## Statement by statement

Read in the code and found as the specification says: L1 to L5 (`Limits::new`, the futures that hold nothing before the first poll, the wakes after the borrow, permits that own the shared state); L6 to L11 (`has_room`, `take_step`, `free_step`, `pass`); L12 to L17 (`place`, the pool key of owner and name, both places in one call); L18 to L22 (`RunWait::poll`, `Flow::serve`, `free_run`); L23 to L31 (`again`, `step_again`, `adopted`, `await_run`, `release`, `open_up`); L32 to L38 (`reserve` with the table of L33, `look`, `bind_ended`, `Drop for Reservation`); L39 to L43 (`LimitedStarts`, `start_limited`); L44 to L49 (`steps`, `pools_of`, the three log lines); L50 and L51 (`tidy`, `kept`); L52 to L54 (`again`, the pass at the poll of a waiting request). Nothing was found that the specification does not ask for, but finding 8.

## Runs

macOS, in the worktree, unchanged source, each its own command:

- `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone and first: 1 passed.
- `cargo test -p pero-scheduler --lib --locked`: 27 passed.
- `cargo test -p pero-acceptance --test scheduler_limits --locked`: 96 passed, four runs, the fourth with `--test-threads=1`.
- `cargo test -p pero-acceptance --test scheduler_schedule --locked`: 78 passed.
- `scripts/check.sh`: exit 0, 112 result lines `ok`, none failed, “all checks passed”. No `pero wrapper` process afterwards.

Linux: point 9 above. macOS, scratch copy, `--offline`: the frozen target without a fault twice (96 passed), the unit tests without a fault twice (the 27 of the branch passed), 94 runs of the frozen target under a fault, 27 runs of the unit tests under a fault, and the probes: twelve, of which eleven pass without a fault and the one of finding 6 fails on the code of the branch.

`~/.pero` did not exist at the start and does not exist at the end. No container is left.

## Notes for other tasks

For 212: nothing beyond the row in the specification, section 8.

For the backlog: findings 6 to 10.

For the main session: the gaps of findings 1 to 5 are gaps of the frozen target as well. Unit tests close them, and no change of a frozen file is asked for. If the cases are wanted in the frozen target too, that goes through specification review.

## Leftovers

Under `target/cr1-211/` of the worktree, ignored by git, which only `rm` could remove:

- `tree/`: the scratch copy of the tracked tree; three files differ from the branch, `crates/pero-scheduler/src/limits.rs` and `src/start.rs` (the fault switches) and `src/limits/tests.rs` (the probes at its end). It can serve iteration 2: `CR1_FAULT=<name>` chooses a fault.
- `linux/root.sh` and `linux/user.sh`: the scripts of the container.
- the logs of every run: `check-1.log`, `linux.log`, `lib-1.log`, `limits-1.log` to `limits-4.log`, `schedule-1.log`, `ops-case67.log`, `scratch-case67.log`, `base*.log`, `check-no-limits-debug.log`, and one `f-`, `u-` or `p-` log for each run under a fault.

Cleared with `cargo clean`: the scratch build folder `target/cr1-211/build` (12,741 files, 2.6 GiB) and the folder `u211c` of the volume `pero-linux-target-137` (7,470 files, 2.8 GiB). No volume was created.

## How the commands were run

- No command was refused by the permission check.
- Three slips against the brief: on three of my own log files I used `grep -c`, `grep -n` and `wc -l` before I went over to the Read tool for logs. Nothing was changed by them.
- Cargo has no option for an output file, so each run was one command with `> target/cr1-211/<name>.log 2>&1`. Files of the scratch copy were written with the file tools only.
