Verdict: changes requested

# 211-scheduler-limits: design review 1

Reviewed: `spec.md` and `test-cases.md` of design iteration 1 at 290b591, the section “211-scheduler-limits” of `docs/open-questions.md`, `notes.md`, the row of the board with its notes and the addition from 208, against `docs/concept.md`, `CLAUDE.md` and main at b160ce5.

One P1 and one P2 are open. Both are about one place: what the gate does at the moment it opens after a restart. Everything else in the design holds, and most of it was shown by a run (section 7).

## 1. Findings

### P1

**1. The opening of the held gate inside `Gate::run_again` admits steps before the run that opens it has told its own attempts.** `spec.md` L28, L29, the paragraph after L31, X8, D10, E3, K3, section 7. Against the row (“211 says how its counts stay right”), against X8 of the specification itself (“with the adoptions in any order … a step that is ready is not started while an attempt that was found running holds the only place of the global limit or of its pool”), and against the concept, “Resources and concurrency” (“Global limit on concurrent steps per daemon”, “the pool has a limit, and extra steps wait in a queue”).

L28 opens the gate “inside the call of `Gate::run_again` of the last awaited run, before that call completes”, and L29 makes the pass of L9 “inside the same call”. Serving gives a request its places at once (5.1). The run that opens the gate makes its `step_again` calls only after that `run_again` has returned (E2). So every step request that already waits on the held gate is served against counts that lack the open attempts of the last awaited run. The paragraph after L31 argues that those `step_again` calls come “before any request that the opening serves is polled”; that is true and does not help, because the places are taken when the request is served, not when it is polled.

It needs no store that gives way: it happens with the file store, in one poll, and so it is not K3. It needs only a run that was found `running` with a step that is ready and no open attempt, which is the state every run is in that waited for a place when the daemon stopped, adopted before a run with an open attempt.

Shown with the merged engine and a prototype written from section 4 and section 5 alone (section 7, probes p1 to p4). Two runs of `demo/w` with `max_runs: 2`: R1 found `running` with its step `a` waiting and never started, R2 found `running` with an open attempt of `a` whose process is alive; both adopted and handed to `adopted`, then `release()`, then the tasks settle.

| Adopted first | Limit | `steps()` as specified | Step `a` of R1 | X8 asks |
| --- | --- | --- | --- | --- |
| R1 | global 1 | `{1, 2, 0}` | launched | `{1, 1, 1}`, not launched |
| R2 | global 1 | `{1, 1, 1}` | not launched | the same |
| R1 | pool `db` 1, global 8 | `db {1, 2, 0}` | launched | `db {1, 1, 1}`, not launched |

The number of steps admitted too many is at most the number of open attempts of the last awaited run, at every restart of a loaded daemon. The run limit is not touched, as long as the place of that `run_again` is taken before anything is served: cases 53 and 54 hold that, and finding 4 asks the text to say it.

What resolves it: no step request is served inside the `run_again` call that opens the gate. One form that keeps D13 (no task, no timer): the opening inside `run_again` serves the run requests, wakes the waiting step requests and owes the pass of L9, which is then made at the first poll of a waiting step request, at the next step request that asks, or at the next place that is freed. Under E2 and E3 all of these come after the `step_again` calls of the opening run. The prototype with this one change gives `{1, 1, 1}` and no launch in both forms (probe p4), and fails with a gate that is never held (the seeded gross fault), so the probe is not empty. An opening inside `release()` may keep its pass in the call: every run that has asked `run_again` by then has also made its `step_again` calls (E3). With the change, L28, L29, the paragraph after L31, L48 (which number the opening logs), E3 and K3 need their text brought in line: K3, the open point of section 7 and the note for the main session in `docs/open-questions.md` must say that they are about a store that gives way and about nothing else.

### P2

**2. No case seeds a run that was found `running` with a step that is ready, so cases 53 to 56 pass against the fault of finding 1.** `test-cases.md` cases 55 and 56; `spec.md` X8. The ready step of those cases belongs to a run found `queued`, which asks `Gate::step` only after a later poll, so the counts are right by accident of the seed. Missing, for the global limit and for a pool, each with the adoptions in both orders: a run found `running` whose step is `waiting` with no attempt, beside a run found `running` with an open attempt that is alive; expected `{1, 1, 1}` (the pool: `{1, 1, 1}` in the pool and `{8, 1, 1}` overall), nothing launched, and the step launched after the end of the attempt that was found. The seed is one call of `seed_with` with a `NewRun`, no step state and one run state `running`; it is accepted by `adopt` as `Driven` (shown by the probes).

### P3, for the backlog

3. `spec.md` L27, second bullet. An `adopted` of a `queued` run that comes after the run has asked `Gate::run` leaves a bound reservation that nothing removes until the run task ends (it is L38): the workflow counts one waiting run too many. The text says “safe when it comes late” only for a run that already ran. Say it for a queued run too; the row of 212 already asks for the call before the next `await`, and this is the reason.
4. `spec.md` L28. Say that the place of the `run_again` that opens the gate is taken before anything is served. Case 53 holds it; the text does not.
5. `spec.md` L37, D4. The one poll of `StartedRun::end()` goes through a `JoinHandle` of Tokio, which answers `Pending` for a task that has ended when the cooperative budget of the calling task is used up. The consequence would be one more skipped start of a workflow whose last run was cancelled before it asked. It needs more than a hundred budgeted operations in one poll of the caller, which a turn of the scheduler does not come near. Not verified by a run. A poll outside the budget, or one sentence in K5, closes it.
6. `spec.md` L46. A skipped fire time is logged twice at `info`: the line of 210 (“the fire time … was skipped”, `crates/pero-scheduler/src/scheduler.rs`) and the line of L46. Under A2 with the defaults that is two lines for every fire time while a run needs attention. Keep L46, which holds the reason, and say so, or put it at `debug`.
7. `spec.md` L50. It does not name what L27 needs while the gate is held: which runs have asked `run_again` “since `new`”. Say that it is dropped at the opening.
8. Statements with no case that fails when they are broken (point 1 below has the list).
9. `test-cases.md`, section 9, against case 67. “A launcher of the target whose attempts never end” cannot give “the run of `k` is then cancelled and has ended”. The launcher ends an attempt when it is asked to stop, and never otherwise.
10. `test-cases.md` case 52. “Wait until the run reads `cancelled` and no run is active” does not say that the run task has ended, which is what L37 looks at. Add “and the tasks have settled”.
11. `crates/pero-contracts/src/api/daemon.rs`, `StepLoad` (“The steps that are running now”). With A1 the global numbers also count hook and notification commands. If A1 stands, one line of documentation for the contracts owner; nothing for this task.
12. `spec.md` section 16. Cases 44, 51, 58, 59, 60, 61 and 62 are no longer “not shown by any run” (section 7).

## 2. The ten points

**1. The scope, clause by clause, and a failing case for every statement.** Every clause of the row has its place, and the table in `notes.md` is right: the row itself (5.3, 5.4, 5.5, 5.7), 200 (section 4.2, D3, 4.5, A7, K2), 202 (D5, L7, A1, E4), 203 (L23 to L31, D10, D11), 205 (E4), 204 (L3, L16, L23, L24, L31, X5, X7, K7), 207 (D12, 4.5, A9), 208 (section 7, L31, K6), 210 and its code review (4.4, L39 to L43, 9.4). One clause is not met: “211 says how its counts stay right” of 203 holds for runs and not for steps (finding 1).

Statements and clauses that no case would catch when broken:

- X8 for a ready step of a run found `running` (finding 2, P2).
- L27 and L30: an `adopted` on an open gate does nothing and does not hold the gate again. No planned caller makes that call.
- L38: a `bind` after the run has asked.
- L3 for a request of a pool that was served and is dropped before its next poll; L37 for a run that broke or was given up. The same code path as cases 10 and 52.
- The clause of 205: a result check counts as part of its step under a limit. It rests on E4 and on the frozen tests of 205 (CK11); no case of this target runs a check.
- The clause of 204 for the `always` entries of a cancel that wait for a place (K7).
- The clause of 207: no case goes through `Engine::rerun` with `reserve` and `bind`. The gate cannot tell a rerun from a start, and `Engine::rerun` answers the same `StartedRun`.

All but the first are P3 (finding 8).

**2. Against the unchanged `Gate` and `StartRuns`.** Yes. A prototype of my own, written from section 4, compiles against `crates/pero-engine/src/gate.rs` and `crates/pero-scheduler/src/start.rs` as they are on main: the four methods as `async fn`, permits that hold the state, `LimitedStarts::new` over `Engine::with_gate`, no collision with `impl StartRuns for Engine`, and `Rc<LimitedStarts<…>>` as the starter of `Scheduler::load`. `Reservation::bind` fits both `Engine::start_run` and `Engine::rerun`, which answer the same `StartedRun`. `StartedRun` shows only `summary()`, `run_ref()` and `end(self)`, so L37 is built as the designer says: the future of `end()` is kept and polled once under a waker that does nothing.

**3. `start_scheduled` answers at once.** Yes. It awaits the one call of `Engine::start_run` and nothing else (L43); it never waits for a place. Through the real `Scheduler` with a run that never ends, three turns in a row complete, with `skip` (one run, one `create_run`) and with `queue` (two runs), and the last interval file is written each time. It uses the entropy value of the call and takes none. A fire time it does not want is `Ok(Started::Skipped)` with no call of the store (L40, shown); `Err` is only an error of `Engine::start_run`, handed on as 210 S48 expects.

**4. The recovery order.** The run counts are right in both orders: a run found `queued` that asks `run` first waits on the held gate, and the place of the `run_again` that opens the gate is taken before anything is served. The step counts are not (finding 1). K3 can stand as an open point once finding 1 is resolved and its text is corrected: it then names only a store that gives way inside a take-up, which the first version does not have (`CLAUDE.md`, “reading and writing small state files is done in place”; I read `take_up`, `cancel_turn` and `Pending` and found only store calls and a lock that nobody holds between `run_again` and the `step_again` calls, also for a run with a cancel request). For the backlog: a signal of the engine that an adopted run has told all its counts, as a task of `pero-engine`, when a store that gives way is built.

**5. The seam of 200 R9.** No window in which two starts pass a limit of one, as long as `bind` comes before the next `await`: the reservation counts as waiting from the answer of `reserve` through the `await` of `start_run`; bound, it counts until the run asks; then the request or the permit counts. `LimitedStarts` has no `await` between `Ok` and `bind`, and `Engine::start_run` awaits nothing after it has spawned the run task. Shown: a second start is `Skipped` between a start and the first poll of its run task, and again while the run runs. A `Reservation` that is dropped without `bind` gives back its one waiting place and nothing else (L35; cases 38 and 48). What stays open is recorded and is on the safe side or allowed: K2 (a version accepted in between, the allowance of R9), L38 (a late `bind` counts one too many), K5.

**6. The assumptions.** Section 3 below. None contradicts the concept. A1, A2 and A6 are for the person.

**7. Pools, the settings order, and a changed configuration.** The design reads them through `pero-config` as it is on main: `Spaces::get`, `Space::pools()`, and the key is the owner and the name that `pero-config` gives. The order (main file, parent, own file, a later one replaces an earlier one of the same name) is that of `pero-config`; the gate adds none. Shown on the setting S of the test cases: the pool of the parent is one pool for parent and child, a child with the same name has its own, a pool of the main file is one for all. The configuration is read once at the start of the daemon, so nothing changes while runs hold places. After a restart with other settings the attempts that were found are counted against the new limits, above them if need be, and nothing new is admitted under that limit until enough have ended (L25, cases 28 to 30); a pool that is gone is A6; a pool whose owner changed is counted in the new pool. No finding.

**8. The lightness budget.** Per workflow the gate holds nothing at rest and one small entry while the workflow has a permit, a request, a reservation or an awaited run; per pool only while a place is taken. No task, no timer, no clock, no sleep: a waiting request is a waker in a list, and nothing wakes while the daemon is idle. Two small things outlive their need and are bounded: a bound reservation of a run that ended without asking, until the next `reserve` of its workflow (K5), and the note of finding 7. The resolution of finding 1 must stay inside D13; the form named there does.

**9. The four frozen files, and the size.** They can be taken in together unchanged under the module names of 9.1. A target with exactly those four `#[path]` lines builds and passes `cargo clippy -- -D warnings` on macOS: no name clash, no warning. The kit of 204 refers only to `crate::support` and `crate::adopt_kit`, and the bench refers to nothing of the crate. `NoSecrets` and the launcher that never ends are in `scheduler_schedule/engine.rs`, not in the frozen support, so the target writes its own, as 9.1 says. The size fits one pull request: the product code is about 800 lines by the measure of my prototype, and the 68 cases are short, 41 of them on the gate alone.

**10. The rows and the split of the unit tests of 210.** The rows of section 8 are right. I add one clause to 212 (the reason for “before its next await”, and a test of the order of finding 1 through the recovery) and one to 300 (who calls `release`). Section 4 has the texts. The split is right: finding 2 (a start in flight) and finding 4 (`max_runs` and `on_overlap` follow a copy with another schedule) belong to what a start gets; findings 3, 5 and 6 have nothing to do with limits and stay on the follow-up list for 212 or the backlog.

## 3. The assumptions

| | Ruling |
| --- | --- |
| A1 | Stands, for the person. The concept calls hooks “ordinary steps with a command and a timeout”, and gives one global limit “on concurrent steps per daemon”; it does not say the other reading is wrong. Shown with the engine: under a limit of 1 a hook waits behind a step of another run that asked earlier. |
| A2 | Stands, for the person. It is one reading of several. The concept says of such a run that it “waits for one of two commands” and of the limit “how many runs at once”; it does not say whether a run that waits for a person is one of them. The design builds nothing for it: it counts the permit that 203 keeps (200 A18, 203 A2). Shown: the start after the run came to rest is skipped, the start after its cancel creates a run. |
| A3 | Stands. “The queue holds one run.” |
| A4 | Stands. “Extra steps wait in a queue”; the order of arrival within one pool and within the global limit is kept (L10). No request can starve: the oldest request is looked at first at every freed place. |
| A5 | Stands. The concept gives a global limit to steps only. |
| A6 | Stands, for the person. The preflight check refuses a workflow that names a pool its space does not have, so only a changed configuration brings it about. |
| A7 | Stands. It is the allowance of 200 R9. |
| A8 | Stands. |
| A9 | Stands. 013, rows `run_start` and `run_rerun`; a rerun runs the current accepted version (207 D3), so the values 304 reads are those of the copy the run gets. |
| A10 | Stands. It agrees with the contract (“ready to run and wait for a place”). |

## 4. Rows for the board

To be copied only after an approved verdict. The row of 212 depends on the resolution of finding 1 and is confirmed again in iteration 2.

For the row of 212:

“From 211 design 1: the gate of the daemon is pero_scheduler::Limits, and it starts held: it admits nothing through Gate::run and Gate::step and counts Gate::run_again and Gate::step_again at once. For every Adoption::Driven 212 hands the StartedRun to Limits::adopted in the turn in which adopt answered, before its next await, because a queued run that is handed over after it has asked Gate::run is counted twice until it ends; after the last adopt call, also when one failed, it calls Limits::release once, before Scheduler::release. The gate opens by itself when every adopted run whose status is not queued has asked Gate::run_again. A run whose adoption failed is not named to the gate, so no limit counts its steps; 212 says what becomes of it. Its tests with the real engine show that after the recovery Limits::is_open is true, that a run found queued does not overtake a run found running of the same workflow, and that a ready step of a run found running is not started while an attempt found running holds the only place, with the markers in both orders.”

For the row of 304:

“From 211 design 1: run_start and run_rerun call Limits::reserve with max_runs and on_overlap of the accepted copy they read, before Engine::start_run or Engine::rerun, and Reservation::bind with the StartedRun before their next await; a refusal of reserve is the conflict of 013 for both commands, with the text of the OverlapError, and the order of the checks of 013 (not found, invalid, conflict) is kept by 304, which answers the conflict only when the engine would not have refused the call for an earlier reason. A run that waits in the queue of one is answered as a run with the status queued. run_cancel and run_resume call nothing of 211. daemon_status takes DaemonStatus.steps from Limits::steps and the pools of each space from Limits::pools_of.”

For the row of 300:

“From 211 design 1: the assembly builds one Rc of Limits from Config::max_steps and the Rc of Spaces that the engine has, with the system space in it, and one LimitedStarts around the engine before the engine starts or adopts anything; Scheduler::load gets the LimitedStarts as its starter, and 212, 304 and every other user get the engine of LimitedStarts::engine and the gate of LimitedStarts::limits, never an engine with another gate. The gate starts held and admits nothing until Limits::release is called, which the recovery of 212 does; an assembly that runs no recovery calls it itself before the first start. Its acceptance tests show one scheduled run that is skipped because its workflow is at its limit, and one step that waits for a pool that a workflow of the parent space holds. The lightness tests run with the gate in place.”

For the follow-up list, not a row:

“Of the unit tests that the code review of 210 left for 211 and 212, 211 takes the findings 2 and 4; the findings 3, 5 and 6 stay on the list, for 212 or the backlog.”

## 5. For the person

Three decisions of this design are yours. Each is built as assumed and can be changed later.

- **Hooks and notifications count under the global limit (A1).** Every command the daemon starts for a run takes one of the `max_steps` places, not only steps. On a daemon that is full, a failure notification waits for a free place like everything else, and the cleanup of a cancelled run waits too, so a cancel can take longer. The other choice: only steps count, and hooks and notifications always run at once.
- **A run that needs attention blocks its workflow (A2).** Such a run keeps its place. With the defaults (`max_runs: 1`, `on_overlap: skip`) the workflow starts nothing more, by the schedule or by hand, until someone resumes or cancels that run: every fire time in between is skipped and never made up, and only the log and the one notification of that run say so. The other choice: the place is given back when the run comes to rest, and the next run starts beside a run whose state is unknown.
- **A step whose pool no longer exists runs without it (A6).** This happens only when a pool is removed from the configuration under a workflow that was already accepted. The step then runs under the global limit alone, and the daemon logs a warning at every start, so whatever the pool protected is unprotected until the workflow or the configuration is repaired. The other choices: the step waits until the pool is back, or the attempt fails, which needs a change of the engine.

Not a decision, but you should know it: after a restart the daemon counts what it found running even when that is more than a limit allows, and starts nothing new under that limit until enough has ended. Finding 1 is about making that count complete before anything new starts.

## 6. The acceptance test author

Not yet: the specification changes at L28 and L29 and gains the cases of finding 2. After iteration 2 the author may write from the two documents alone. These rulings hold in advance; each was tried in a probe unless it says otherwise.

- The four `#[path]` lines of 9.1 with `#[allow(dead_code)]` build together and are clean under `-D warnings`.
- `cancel_kit::Rig` serves every engine case, not only those with a cancel: `LimitedStarts::new(rig.engine(), limits)`, `launched_in` and `ends_in` by run id and key, an entry as `on_success.0`. With the clock of the fixture and the entropy 7 a scheduled start has the run id `RID` of the fixture, so the helpers that are tied to `RID` (`launched`, `ends_without`) serve it.
- Case 44: the launches come in the order `a` of R1, `a` of R2, the hook of R1, the hook of R2. `steps()` may be asserted after each stage: `{1, 1, 1}` three times, then `{1, 1, 0}`, then `{1, 0, 0}`.
- Case 51: “end the attempt without a result” is `ends_without("a", s, Wait::Exit0)`; after the tasks have settled the run reads `needs_attention` and `steps()` is back at zero running. The cancel of the resting run reaches `cancelled` by settling, with nothing more to do.
- Case 52: after the wait, let the tasks settle before the second start (finding 10). Allowed in addition: a `reserve` with `Skip` between the cancel and the first poll of the run task answers `Busy` (L37, K5).
- Case 59: `adopt` answers `Driven` for a queued run with a cancel request, with `summary().cancel_requested` true, so there is a `StartedRun` to hand to `adopted`.
- Case 61: the seed is `Kit::seed(body, RunStatus::NeedsAttention, &[kit.lost("a", s)])`; `is_open()` is false right after `release()` and true after the settling, and both may be asserted.
- Case 62: the attempt that was found ends by `stop_result`, `launcher.gone(process)` and one wait of the watch (`looked`, then `waits_pass(1)`); the answer of `cancel` is `Driven`.
- Cases 58 and 60: as written; in case 58 `steps()` is `{8, 1, 0}` after the release.
- Case 67: the launcher of the target ends an attempt when it is asked to stop and never otherwise (finding 9). Not tried.
- A case with a pool in the space file of `demo` stands on `Kit::with_space_file` or `Fixture::with_space_file` with `[pools]` and then `accept`.
- In every case with `start_scheduled`: the count of the calls of the store before and after a `Skipped` may be asserted equal.
- “Settled” is `Fixture::settle()`.

## 7. What ran and what was only read

All on macOS, offline, in a scratch copy of the tracked tree under `target/dr1-211/tree/` (made with `git checkout-index`), with a build folder of its own. No tracked file of the worktree was edited. The designer's scratch was not read.

Written there, from the specification alone: a prototype of `Limits`, `Reservation`, the permits, `OverlapError` and `LimitedStarts`, and a probe target `tests/acceptance/tests/probe_dr1/` that takes the four frozen support files in as 9.1 says.

| Run | Result |
| --- | --- |
| The probe target, first ten probes | 8 pass, 2 fail as predicted: p1 and p3, the two rows of finding 1 |
| `cargo clippy -p pero-acceptance --test probe_dr1 -- -D warnings` | clean |
| Seven more probes (cases 44, 51, 58, 59, 60, 61, 62) | all pass |
| The seeded gross fault, a gate that is open from the start | 6 of 16 fail: p1, p3, p4 (the resolved form of finding 1), p8 (case 1), p9 (case 35), p10 (case 33) |

The probes, by what they show:

- p1 to p4: finding 1 and its resolution, for the global limit and for a pool, in both orders of the adoptions.
- p5: X4, X7, L37, L40, E1: a skip with no call of the store, a run cancelled before it asked, `Busy` until its task has ended.
- p6: X5 and case 50: the queue of one, and a cancel of the run that waits.
- p7: X10 through the real `Scheduler` with a run that never ends, `skip` and `queue`.
- p8: cases 1, 16 and 17 on the setting S. p9: the twelve rows of L33, with reservations and, on a held gate, with waiting requests (cases 34 and 35), and the endings of the two error texts. p10: case 33.
- p11 to p16: the cases named in the table.

Only read: the engine (`gate.rs`, `engine.rs`, `run.rs`, `pending.rs`, `held.rs`, `launch.rs`, `adopt.rs`, the heads of `rerun.rs` and `cancel.rs`), `pero-scheduler`, the spaces of `pero-config`, the API contracts, the cited statements of 013, 200, 204, 207 and 210 with its code review, the four frozen support files, and the concept.

Not run: anything on Linux, `scripts/check.sh`, `cargo fmt`, the whole acceptance crate, any target with a real wrapper, the `pero` binary. `ls -d ~/.pero` found nothing at the start and at the end; `pgrep -fl "pero wrapper"` found nothing at the end.

## 8. What nobody has verified

- Anything on Linux. The gate has no code that differs by system, and the order of finding 1 is the order of polls on one thread.
- Cases 43, 45, 47, 48, 65, 66, 67 and 68, and cases 53 to 57 in their exact form by me (the designer ran the forms of 53, 55 and 57). The unit cases U1 to U9. L4, and the memory statements L50 and L51.
- A store that gives way (K3).
- Finding 5: the behaviour of Tokio's cooperative budget is stated from what I know of Tokio; I neither ran it nor read its source in this review.
- The numbers of section 15 of the specification.

## 9. Left on disk

Only `rm` could remove these; they lie in the worktree's `target/`, which git ignores:

- `target/dr1-211/tree/`: the scratch copy of the tree with the prototype and the probe target;
- `target/dr1-211/probe1.log`, `probe2.log`, `clippy1.log`, `fault1.log`: the outputs of the runs.

The build folder `target/dr1-211/build/` is gone: `cargo clean` removed it whole (8,327 files, 1.5 GiB).

## 10. Refused commands

None.
