Verdict: approved

# 211-scheduler-limits: design review 2

Reviewed: `spec.md` and `test-cases.md` of design iteration 2 at e35e7f8, with `notes.md` and the section “211-scheduler-limits” of `docs/open-questions.md`, against `design-review-1.md`, `docs/concept.md`, `CLAUDE.md` and the code of the branch, which stands on main at b160ce5. Main has moved since by task 167, which touches `pero-api` only; nothing was merged for this review.

No P0, P1 or P2 is open. Finding 1 (P1) and finding 2 (P2) of review 1 are closed, and both were checked by a run: a prototype of my own, written again from the revised text, on the merged engine (section 7). Five P3 findings are new. None blocks: two of them (13 and 15) are settled for the author of the tests by a ruling in section 6, two (14 and 16) are for the code review, and one (17) is about the record.

## 1. The findings of review 1

| Finding | Level | State | What closes it, and how it was checked |
| --- | --- | --- | --- |
| 1. The opening inside `Gate::run_again` admits steps before the run that opens has told its attempts | P1 | Closed | `spec.md` L52, L53, L54, E6, with D10, L28, L29 and the paragraph after L31 brought in line. The opening takes the place of its run, opens, serves the run requests, wakes the waiting step requests and serves none of them; the pass comes with the first poll of a waiting step request, the next step request or the next freed place. Run on the merged engine in both adoption orders: for the global limit `steps()` is `{1, 1, 1}` and nothing is launched (cases 69, 70); for a pool `db` is `{1, 1, 1}`, `steps()` is `{8, 1, 1}` and nothing is launched (cases 71, 72); the step is launched after the attempt that was found has ended. The behaviour of design 1, put back as a seeded fault, gives the old failure again: `{1, 2, 0}` and `a` of R1 launched. |
| 2. No case seeds a run found `running` with a step that is ready | P2 | Closed | `test-cases.md` section 1 (the seed) and cases 69 to 73, with 74 to 78, 89 and 90. Each of them fails under a fault that matches it (section 7). |
| 3. A late `adopted` of a `queued` run | P3 | Closed | L27, second bullet, and L38 say it; the row of 212 gives it as the reason. No case of its own: finding 15. |
| 4. The place of the `run_again` that opens is taken first | P3 | Closed | L28, L52. A fault that serves the run requests first fails case 74 and case 53 with the queued run adopted first. |
| 5. The look of L37 under the cooperative budget | P3 | Closed | L37 makes the one poll through `tokio::task::coop::unconstrained`; case 88. What review 1 stated without a run holds: in Tokio 1.55.1 the poll of a `JoinHandle` goes through the budget (read), and a look made under the budget fails case 88 and nothing else (run). |
| 6. Two lines at `info` for a skipped fire time | P3 | Closed | L46 stays at `info` and says why. |
| 7. L50 does not name the notes of `run_again` | P3 | Closed in the text | L50. No unit case names the new clause: finding 14. |
| 8. Statements with no case | P3 | Closed | Five of seven items taken: cases 84 to 87 and the corrected last sentence of L37. The two that were not taken are ruled as not owed (section 3.3). |
| 9. The launcher of section 9 against case 67 | P3 | Closed | `test-cases.md` section 9 and case 67; `spec.md` 9.1. I ran case 67 through the bench with such a launcher. |
| 10. Case 52 does not say that the run task has ended | P3 | Closed | Case 52. |
| 11. The documentation of `StepLoad` under A1 | P3 | Nothing for this task | A line for the contracts owner, section 4. |
| 12. Section 16 lists as not shown what was shown | P3 | Closed | Section 16 is rewritten by who ran what. What is left of it is finding 17. |

## 2. New findings

All P3, for the backlog.

**13. The wake of L52 is shown by one form of one case, and only through the watchdog.** `spec.md` L52 (“every step request that waits is woken”); `test-cases.md` case 73; `CLAUDE.md`, “Tests and time”. With the wake left out, the only case that fails is case 73 with the ready run adopted first, and it fails after 60 seconds at the watchdog with no word on what is wrong. Cases 74 to 78 poll by hand and so cannot see it. A waker that counts shows it at once: in the setting H(1), after the `run_again` of R the waker of B has been called. Ruled in advance as an allowed addition to case 74 (section 6); tried, and it fails at once under the same fault.

**14. The new clause of L50 has no unit case.** `spec.md` L50 (“These notes are dropped, all of them, when the gate opens, and none is made on an open gate”); `test-cases.md` U6, U7. U6 names permits, requests and reservations, not the notes. A gate that kept them would grow by one entry for every `run_again` on an open gate, which a cancel or a resume from outside the list makes (L31). U6 should also have runs that asked `run_again` before the opening and one that asks after it. For the developer, and for the code review to look for.

**15. Two clauses of 5.11 and 5.6 have no case.** `spec.md` L53 names `Gate::run_again` among the calls that serve no step request; case 78 makes no `run_again` after the opening. A late `adopted` of a `queued` run (L27, second bullet) has no case; it is the path of case 85, reached through `adopted` and not through `bind`. Neither matters for a limit: a pass at that `run_again` would be measured against complete counts, and L53 forbids here more than safety needs, which is harmless and keeps the rule simple to test. Ruled in advance as an allowed addition to case 78 (section 6).

**16. “At its first poll, always” is not tried with a caller whose budget is used up.** `spec.md` L23, L24, E3; `CLAUDE.md`, “Async runtime”. The argument of the paragraph after L31 needs every `step_again` of the run that opens to complete in the poll in which it is asked. That holds for a gate whose state is a plain cell. It would not hold for a gate whose `run_again` or `step_again` awaits something of Tokio that takes part in the cooperative budget: in Tokio 1.55.1 that is `Mutex`, `RwLock` and `Semaphore` of `tokio::sync` and the `oneshot` and `mpsc` channels, and `scheduler.rs` of the crate already uses such a `Mutex`. A run with more open attempts than the budget would then give way between two `step_again` calls. Reasoned, not run, and it needs an unusual implementation and more than a hundred open attempts in one run. For the code review: the two calls await nothing of that kind. The statements already say it; no text needs to change.

**17. The record of section 16 and the label of section 8.** `spec.md` 16.1, 16.4, section 8. Three small things, none of which asks for a change before development: 16.4 does not name the direct cases that nobody ran in their form (section 9 below has them), and after this review it is shorter (cases 43, 45, 48, 54 and 63 to 68 are shown); “a pass made inside `step_again`: two fail” in 16.1 holds for a pass made after the attempt is counted, and a pass made before it fails seven; and the row texts of section 8 say “design 1”, while the design that is approved is design 2. The rows of section 4 below are the ones for the board.

## 3. Rulings

### 3.1 L53 written as a pass at every poll of a waiting request

Accepted. The two forms cannot be told apart from outside: a pass over counts that have not changed serves nothing, a request that is polled and not served changes nothing, and dropping it frees nothing. By reasoning, cases 74 to 78 pass with either form; by a run, a prototype in the second form passes all of them. What the text leaves to the developer is only the cost, which section 15 names: without a mark, an opening inside `run_again` costs one pass for each waiting step request, once in the life of a daemon. The order of events is the one review 1 asked for. A gate that makes no pass at the poll of a waiting request, and so relies on the next request or the next freed place alone, fails cases 73, 75 and 78.

### 3.2 Finding 5 closed by acceptance case 88 and not by a unit test

Accepted. The case goes through the public interface (`start_scheduled`, `Engine::cancel`, a task that uses its budget up), it is deterministic, and it fails when the look is made under the budget. In my run the loop made 128 turns and the answer was `Started::Run`; under the fault it was `Started::Skipped`. A unit test would show nothing more.

### 3.3 The two items of finding 8 that were not taken

Both accepted as the designer reasons.

- A result check under a limit: it rests on E4 and on the frozen case CK11 of 205. The gate is asked once for an attempt and is not told that a check runs, so a case here would test the engine again, and it would need a fifth support file.
- A case through `Engine::rerun`: the gate cannot tell a rerun from a start, `Reservation::bind` takes the same `StartedRun`, and the caller is 304. The row of 304 names `run_rerun` and the conflict of 013 for both commands.

### 3.4 The feature `rt` of `tokio` in the manifest of `pero-scheduler`

Allowed by “Dependencies” of `CLAUDE.md`, as the design uses it. That decision says a crate “turns on only the features it uses”: `tokio::task::coop::unconstrained` is public only with `rt` (read in the source of Tokio 1.55.1), so the crate must name the feature and not lean on `pero-engine` having it. No crate is added, `[workspace.dependencies]` does not change, the lock file does not change, and `rt-multi-thread` and `full` stay off, which is what “Async runtime” asks. `rt` is already built into every binary of the workspace, so nothing new is compiled. The use itself does not go against the single thread: it is one poll of one handle, it does constant work, and it keeps nobody from running. `clippy.toml` forbids nothing of it, and the prototype with that line is clean under `cargo clippy -- -D warnings`. It is a manifest change of the task’s own crate and needs no contracts task.

### 3.5 The size

It still fits one pull request. The product code is about 900 lines by the measure of my prototype: 796 lines for the gate with nine fault switches in it, the rest in `start.rs` and `error.rs`. The 90 cases need no support file of their own beyond small helpers: 42 are on the gate alone, 42 with the engine in process and 6 through the real `Scheduler`. My 40 probes cover 38 of them in 1,355 lines, so the target comes to about 3,000 lines, which is the size of the target of 210 (3,439 lines for 78 cases). The code reviewer reads the 900 lines against the specification; the acceptance tests are frozen before that.

No cut is asked for now. If code review does not converge, the cut is the one section 11 names: the held gate as a task of its own before 212, which is `adopted`, `release`, `is_open`, 5.6 and 5.11 with cases 28 to 33, 53 to 62, 69 to 83, 86, 89 and 90. Cases 1, 2, 35 and 40 stand on a held gate too and would be reworded in that split, which is one more reason not to cut now.

### 3.6 K3 and the assumptions

K3 can stand as an open point. It now names a store that gives way inside a write of a take-up and nothing else, and the first version has no such store. I read the run task again for it: a run that was found running asks `run_again` first, also with a cancel request (E6); the watch of every open attempt asks `step_again` before it waits; these come before the request of any step that is ready, and the permit of an attempt that had ended while the daemon was down is dropped only after its end is recorded. Cases 89 and 90 hold this against the engine.

A1 to A10 are unchanged since review 1 and stand as ruled there (`design-review-1.md`, section 3). None contradicts the concept. A1, A2 and A6 are for the person.

### 3.7 The rest of iteration 2

- The neighbours the main session asked for hold, each by a run: the first opening with no run to wait for (case 79); `release` while requests already wait, in both orders (case 80); a cancel of an awaited run on a held gate, which opens all the same (case 81); a run that `adopt` gives up and a run that `cancel` gives up (cases 82, 83); the run that opens frees a place in the same poll (case 89, `{1, 1, 2}`, nothing launched); the run that opens has two open attempts (case 90, `{2, 2, 2}`, nothing launched).
- The interface of section 4 is unchanged, and the prototype of iteration 2 compiles against the unchanged `Gate` and `StartRuns`.
- Nothing waits, polls or wakes while the daemon is idle: the pass that an opening leaves out is made by a request that was woken, not by a task or a timer (D13).
- Nothing of the second or third wave is built, no frozen file changes, and the task stays in `pero-scheduler`.

## 4. Rows for the board

The three rows are those of review 1, which section 8 of the specification repeats word for word. Only the label changes, to the design that is approved.

For the row of 212:

“From 211 design 2: the gate of the daemon is pero_scheduler::Limits, and it starts held: it admits nothing through Gate::run and Gate::step and counts Gate::run_again and Gate::step_again at once. For every Adoption::Driven 212 hands the StartedRun to Limits::adopted in the turn in which adopt answered, before its next await, because a queued run that is handed over after it has asked Gate::run is counted twice until it ends; after the last adopt call, also when one failed, it calls Limits::release once, before Scheduler::release. The gate opens by itself when every adopted run whose status is not queued has asked Gate::run_again. A run whose adoption failed is not named to the gate, so no limit counts its steps; 212 says what becomes of it. Its tests with the real engine show that after the recovery Limits::is_open is true, that a run found queued does not overtake a run found running of the same workflow, and that a ready step of a run found running is not started while an attempt found running holds the only place, with the markers in both orders.”

For the row of 304:

“From 211 design 2: run_start and run_rerun call Limits::reserve with max_runs and on_overlap of the accepted copy they read, before Engine::start_run or Engine::rerun, and Reservation::bind with the StartedRun before their next await; a refusal of reserve is the conflict of 013 for both commands, with the text of the OverlapError, and the order of the checks of 013 (not found, invalid, conflict) is kept by 304, which answers the conflict only when the engine would not have refused the call for an earlier reason. A run that waits in the queue of one is answered as a run with the status queued. run_cancel and run_resume call nothing of 211. daemon_status takes DaemonStatus.steps from Limits::steps and the pools of each space from Limits::pools_of.”

For the row of 300:

“From 211 design 2: the assembly builds one Rc of Limits from Config::max_steps and the Rc of Spaces that the engine has, with the system space in it, and one LimitedStarts around the engine before the engine starts or adopts anything; Scheduler::load gets the LimitedStarts as its starter, and 212, 304 and every other user get the engine of LimitedStarts::engine and the gate of LimitedStarts::limits, never an engine with another gate. The gate starts held and admits nothing until Limits::release is called, which the recovery of 212 does; an assembly that runs no recovery calls it itself before the first start. Its acceptance tests show one scheduled run that is skipped because its workflow is at its limit, and one step that waits for a pool that a workflow of the parent space holds. The lightness tests run with the gate in place.”

For the follow-up list, not a row (the unit tests of 210):

“Of the unit tests that the code review of 210 left for 211 and 212, 211 takes the findings 2 and 4; the findings 3, 5 and 6 stay on the list, for 212 or the backlog.”

For the follow-up list, not a row (the contracts owner; it needs no row of its own and can ride with the next contracts task):

“If the person lets A1 of 211 stand, the contracts owner adds to the documentation of StepLoad in crates/pero-contracts/src/api/daemon.rs that the numbers of the daemon also count hook and notification commands; no behaviour changes.”

For the follow-up list, not a row (the code review of 211):

“From 211 design review 2, findings 14 and 16 (P3): the unit case U6 also shows that the notes of Gate::run_again are dropped when the gate opens and that none is made on an open gate (L50), and Gate::run_again and Gate::step_again await nothing that takes part in the cooperative budget of Tokio (L23, L24).”

For the follow-up list, not a row (the backlog, and not before a store that gives way is built):

“From 211 K3: a signal of pero-engine that an adopted run has told all its counts to the gate, so that the step counts after a restart no longer rest on the file store completing its writes in place.”

## 5. For the person

Nothing new since review 1. Three decisions of this design are yours; each is built as assumed and can be changed later.

- **Hooks and notifications count under the global limit (A1).** Every command the daemon starts for a run takes one of the `max_steps` places, not only steps. On a daemon that is full, a failure notification waits for a free place like everything else, and the cleanup of a cancelled run waits too, so a cancel can take longer. The other choice: only steps count, and hooks and notifications always run at once.
- **A run that needs attention blocks its workflow (A2).** Such a run keeps its place. With the defaults (`max_runs: 1`, `on_overlap: skip`) the workflow starts nothing more, by the schedule or by hand, until someone resumes or cancels that run: every fire time in between is skipped and never made up, and only the log and the one notification of that run say so. The concept does not say whether a run that waits for a person counts toward the limit; this is one reading of several. The other choice: the place is given back when the run comes to rest, and the next run starts beside a run whose state is unknown.
- **A step whose pool no longer exists runs without it (A6).** This happens only when a pool is removed from the configuration under a workflow that was already accepted. The step then runs under the global limit alone, and the daemon logs a warning at every start, so whatever the pool protected is unprotected until the workflow or the configuration is repaired. The other choices: the step waits until the pool is back, or the attempt fails, which needs a change of the engine.

Not a decision, but you should know it: after a restart the daemon counts what it found running even when that is more than a limit allows, and starts nothing new under that limit until enough has ended. The fault of review 1, that it could start a step too many right after a restart, is gone in this design.

## 6. The acceptance test author

The author may write from the two documents alone. Section 12 of `test-cases.md` stands. These rulings are added; each was tried in a probe of mine unless it says otherwise.

Allowed in addition to the case texts:

- Case 74: the waker of B counts its calls, and after the `run_again` of R it has been called at least once (finding 13).
- Case 78: between the drop of the run permit of Q and the poll of B, a run that nobody named asks `run_again` and is Ready, and `steps()` stays `{3, 2, 1}` (finding 15). Not tried; it follows from L23 and L53.
- Case 88: the number of turns of the loop is asserted as at least one and never as a fixed number; it was 128 with Tokio 1.55.1.
- Case 43: `steps()` is `{1, 1, 1}`, then `{1, 1, 0}` while `b` runs, then `{1, 0, 0}`. Case 45: `steps()` is `{8, 5, 1}`. Case 65: `{8, 2, 0}`. Case 68: `{1, 1, 1}`.

How the cases are built:

- R1, the run found running with a step that is ready: `seed_with` with a `NewRun` that carries its own id (for example `2026-12-25T03-00-00Z_0008`) in its state, its context and each of its step states, no step state beside it, and one run state `running` with that id. `adopt` answers `Driven` with a summary that says `running`.
- On the kit (cases 45, 56, 71, 72) the launch of a run other than `RID` is read from `Fixture::launches()`, after `waits_pass(1)` and a settling. The launcher of the kit keeps the new attempt open, so `db {1, 1, 0}` and `{8, 1, 0}` hold at the end of cases 71 and 72.
- Cases 74 to 78: a permit that the case counts later is bound with `let Poll::Ready(permit) = … else { panic!(…) }`; an `assert!` on `is_ready()` drops it at once and the numbers that follow are wrong. A future that the case drops before the end of its scope is boxed, every other one is pinned with `pin!`: under `-D warnings` clippy refuses a box that is not needed. The same holds for the direct cases that drop a future (3, 9, 10, 27, 87).
- Case 79: the seed is `seed(ONE, RunStatus::Queued, &[])`.
- Case 83: X is seeded with `seed(FAILB, RunStatus::Running, &rig.unusable())`; the two launches at the end are `a` and `c` of R1.
- Case 85: `Engine::start_run(support::start())` gives the run `RID`.
- Case 88: the starter is in an `Rc`, and a clone of it moves into the task.
- Case 89: the result of `a` is written after the seed of R2 and before the first adoption.
- Case 48: the error is `StartRunError::Create`; assert the variant and not its source, which is whatever `fail_create` makes the store answer. `fail_create` fails the next creation only.
- Cases 63 to 68: the launcher of the target answers its wait with the exit status 0 and writes no result once its stop function was called, and never ends otherwise. Case 66: two active runs after `Scheduler::changed` and the turn. Case 67: after `Engine::cancel` and a few rounds of `let_run` there is one active run and `steps()` is `{8, 1, 0}`; after the second turn the store has three calls of `create_run`.

## 7. What ran

All on macOS, offline, in a scratch copy of the tracked tree under `target/dr2-211/tree/` (made with `git checkout-index`), with a build folder of its own. No tracked file of the worktree was edited. The scratch of the designer was not read.

Written there, from the revised specification alone: a prototype of `Limits`, `Reservation`, the permits, `OverlapError` and `LimitedStarts`, with a switch for seeded faults that only the probes use, and a probe target `tests/acceptance/tests/probe_dr2/` on the four frozen support files taken in as 9.1 says.

| Run | Result |
| --- | --- |
| 32 probes, first run | 31 pass; the probe of case 78 fails by a mistake of the probe (a permit that was not bound was dropped at once) |
| 32 probes, corrected | 32 pass |
| The nine faults below, one at a time, the gross one first | each fails what the table says and nothing else |
| 40 probes (eight added), one thread, with their output | 40 pass |
| Fault 3 again, against the 40 | 2 fail: case 73 with the ready run first, at the watchdog, and the probe with the waker that counts, at once (“called 0 times”) |
| `cargo clippy -p pero-scheduler -p pero-acceptance --lib --test probe_dr2 -- -D warnings` | the prototype crate, with `unconstrained` and the feature `rt`, and the four `#[path]` lines are clean; two errors in my own probe (a box that was not needed), corrected, and the second run is clean |

The probes are the forms of cases 69 to 90 (73, 80, 89 and 90 in both orders, 75 in both forms) and of cases 33, 43, 45, 46, 48, 49, 52, 53, 54, 55 (both orders) and 63 to 68, with one more for finding 13.

| Fault seeded in the prototype | Probes that fail, of the 32 |
| --- | --- |
| 1, gross: the gate is open from the start | 21 |
| 2, design 1: the pass is made inside the `run_again` that opens | 9: cases 69, 71, 89 and 90 with the ready run adopted first, 74, 75, 77, 78 and 81; case 69 reads `{1, 2, 0}` with `a` of R1 launched, case 71 `db {1, 2, 0}`, case 90 `{2, 4, 0}` |
| 3: the wake of L52 is left out | 1: case 73 with the ready run first, at the watchdog |
| 4: a pass inside `step_again`, before the attempt is counted | 7: cases 69, 71, 89 and 90 with the ready run first, 74, 78 and 81 |
| 8: a pass inside `step_again`, after the attempt is counted | 2: case 78, and case 90 with the ready run first, which reads `{2, 3, 1}` |
| 5: the look of L37 under the budget | 1: case 88, which answers `Skipped` |
| 6: no pass at the poll of a waiting request | 3: case 73 with the ready run first, at the watchdog, and cases 75 and 78 |
| 7: the run requests are served before the place of the run that opens is taken | 2: case 74, and case 53 with the queued run first |
| 9: a step pass at the drop of a run permit | 1: case 78 |

The numbers of the designer in 16.1 agree with mine: ten for design 1 where I count nine, because both forms of case 75 are one probe here; one for the wake; two for a pass inside `step_again`; one for the budget.

`ls -d ~/.pero` found nothing at the start and at the end; `pgrep -fl "pero wrapper"` found nothing at the end. Free disk before the builds: 66 GiB. The scratch build was cleared with `cargo clean`.

## 8. Only read

The run task of the engine again for E2, E3 and E6 (`run.rs`, `pending.rs`, `launch.rs`, `lib.rs` of `pero-engine`); the four frozen support files; the manifests of `pero-scheduler`, `pero-engine` and the acceptance crate; `clippy.toml`; in the source of Tokio 1.55.1 the poll of a `JoinHandle`, the gate of `tokio::task::coop` by the feature `rt`, and which parts of `tokio::sync` take part in the budget; the two documents, the notes and the open questions, whole.

Not run: anything on Linux, a container, `scripts/check.sh`, `cargo fmt`, the whole acceptance crate, any target with a real wrapper, the `pero` binary.

## 9. What nobody has verified

- Anything on Linux. The gate has no code that differs by system, and the order that finding 1 was about is the order of polls on one thread.
- `scripts/check.sh` and `cargo fmt` on a prototype; the whole acceptance crate beside a target of this task.
- Case 47 and case 56 in their exact form. Of the direct cases, those that neither the designer nor I ran in their form: 2, 4, 8, 9, 11, 12, 13, 15, 18 to 25, 27 to 30, 32, 36, 37, 40 and 41. They are single statements on the gate alone.
- The unit cases U1 to U9, and with them L4, L50 and L51.
- A store that gives way (K3), and the reasoning of finding 16.
- The numbers of section 15 of the specification.

## 10. Left on disk

Only `rm` could remove these; they lie in the worktree’s `target/`, which git ignores.

- `target/dr2-211/tree/`: the scratch copy of the tree with the prototype and the probe target;
- `target/dr2-211/probe1.log` to `probe3.log`, `fault1.log` to `fault9.log`, `fault3b.log`, `clippy1.log`, `clippy2.log` and `diff-rest.txt`: the outputs of the runs and one diff;
- `target/dr2-211-diff-spec.txt`: a diff that I wrote one folder too high, directly under `target/`;
- from iteration 1, as listed there: `target/dr1-211/tree/` and `target/dr1-211/probe1.log`, `probe2.log`, `clippy1.log`, `fault1.log`.

The build folder `target/dr2-211/build/` is gone: `cargo clean` removed it whole (8,561 files, 1.6 GiB).

## 11. Slips and refused commands

Two slips of mine, neither of which touched a tracked file: the diff named above was written to `target/` and not to `target/dr2-211/`; and once I listed the result lines of a log with `grep` where the rule asks for the Read tool.

No command was refused.
