# 211-scheduler-limits: notes

## Design, iteration 2: the findings of design review 1

`design-review-1.md` has one P1, one P2 and ten P3. Every one is listed, with where it is answered. “Spec” is `spec.md`, “cases” is `test-cases.md`. No statement and no case of iteration 1 was renumbered.

| Finding | Level | Answer | Where |
| --- | --- | --- | --- |
| 1. The opening inside `Gate::run_again` admits steps before the run that opens has told its own attempts | P1 | Resolved. That opening serves no step request: it takes the place of its run, opens, serves the run requests and wakes the step requests that wait. The pass is made by the first poll of a waiting step request, by the next step request that asks or by the next freed place, each of which comes after the `step_again` calls of the run that opened. An opening inside `release()` keeps its pass in the call. | Spec D10, E3, E6, L9, L28, L29, the paragraph after L31, L48, L52, L53, L54, X11, K3, section 7, section 15, section 16.1; `docs/open-questions.md`, the entry for the main session; cases 69 to 78, 89, 90 |
| 2. No case seeds a run found `running` with a step that is ready | P2 | Resolved. Four cases as asked (global limit and pool, both orders), one with a free place, five that show the opening call by call, and two for a run that opens with more than one open attempt. Section 1 of the cases says how the run is seeded. | Cases 69 to 73, 74 to 78, 89, 90; cases, section 1 |
| 3. A late `adopted` of a `queued` run leaves a reservation until the run task ends | P3 | Taken. | Spec L27 (second bullet), L38, section 8 (212, beyond the row); the row of 212 gives the reason |
| 4. L28 does not say that the place of the opening `run_again` is taken first | P3 | Taken. | Spec L28, L52; case 74 |
| 5. The look of L37 goes through a `JoinHandle`, which answers `Pending` under a used-up cooperative budget | P3 | Taken, and shown by a run: the handle of a task that has ended does answer as not ended there. The look is made outside the budget. It needs the feature `rt` of `tokio` in the manifest of the crate; no dependency is added. | Spec L37, D4, K5, section 10; case 88; `docs/open-questions.md` |
| 6. A skipped fire time is logged twice at `info` | P3 | Taken in the first form the review offers: L46 stays at `info` and says why, and that the line of 210 is not changed. | Spec L46 |
| 7. L50 does not name the note of the runs that have asked `run_again` | P3 | Taken. | Spec L50 |
| 8. Statements with no case that fails when they are broken | P3 | Five of seven taken, two not; the list follows this table. | Cases 84 to 87; spec L37 |
| 9. “A launcher whose attempts never end” against case 67 | P3 | Taken, and the launcher was tried. | Spec 9.1; cases, section 9 and case 67, section 12 |
| 10. Case 52 does not say that the run task has ended | P3 | Taken. | Case 52 |
| 11. The documentation of `StepLoad` under A1 | P3 | Nothing for this task. One line for the contracts owner. | Spec section 8, last paragraph; `docs/open-questions.md` |
| 12. Section 16 lists as not shown what the review has shown | P3 | Taken: the section is rewritten by who ran what. | Spec section 16 |

### Finding 8, item by item

| Statement | Answer |
| --- | --- |
| X8 for a ready step of a run found `running` | Finding 2. |
| L27 and L30: `adopted` on an open gate | Case 86. |
| L38: a `bind` after the run has asked | Case 85. |
| L3 for a served request of a pool that is dropped before its next poll | Case 87. |
| L37 for a run that broke or was given up | Not a case. The text of L37 is corrected: in the merged engine a run task of a queued run ends without asking only by a cancel request that is there at its first poll, which cases 52 and 88 cover; a run that is given up has no run task. |
| 205: a result check counts as part of its step under a limit | Not taken. It rests on E4 and on the frozen case CK11 of 205. A case here would need the checker of the check target, which is not among the four support files of this target, and it would show a property of the engine, not of the gate. |
| 204: the `always` entries of a cancel wait for a place (K7) | Case 84, with X13. |
| 207: no case goes through `Engine::rerun` with `reserve` and `bind` | Not taken. The gate cannot tell a rerun from a start, and `Engine::rerun` answers the same `StartedRun`; the path belongs to the tests of 304, which makes the calls. The row of 304 names `run_rerun`. |

### What was not taken as the review put it

- **The resolution of finding 1 has no state of its own in the text.** The review names “owes the pass of L9”. L53 says instead that a waiting step request makes a pass whenever it is polled. On a gate whose counts have not changed such a pass serves nothing, so the two are the same from outside; the specification says so after L54 and leaves the choice to the developer. The order of events is the one the review names.
- **Two neighbours were added that nobody asked for**, because the work on the others turned them up: the run that opens the gate can free a place in the same poll, when one of its attempts ended while the daemon was down (case 89), and it can have more than one open attempt, so that a pass between two `step_again` calls would be the fault again (cases 78 and 90). Both hold in the design; a seeded fault shows that cases 78 and 90 are the only ones that would catch a pass inside `step_again`.
- **Finding 5 is closed by a case, not by a unit test.** The case of the budget can be written against the public interface, so it is acceptance case 88, and no unit case was added.
- **Two items of finding 8 are not taken**, as the second table says.

### The neighbours of the fault, as the main session asked

| Neighbour | What holds | Where |
| --- | --- | --- |
| The first opening with no run to wait for | `release()` opens inside the call and serves inside the call; a run found `queued` that was adopted takes its place then. | L28, L29; cases 2, 31, 79 |
| A run that is cancelled while the gate is held for it | Its run task asks `run_again` at its first poll all the same (E6), so the gate opens; its attempt holds its place until it has ended. | L54, X12; case 81 |
| A run that is given up | `adopt` answers `Finished` and hands out no `StartedRun`, so the gate is never told of it; `cancel` gives up only a run that no task drives, and asks no gate. | L54, X12; cases 82, 83 |
| `release` called by 212 while requests already wait | It opens only when no run is awaited; then every adopted run has told its attempts, and the pass in the call is right. Otherwise the gate stays held until the last awaited run asks. | L28, L29; case 80 |
| The run that opens frees a place in the same poll | It does so only after all its `step_again` calls (E3). | The paragraph after L31; case 89 |
| The run that opens has several open attempts | `step_again` makes no pass. | L53; cases 78, 90 |

### What was read and what was run in iteration 2

Read: `design-review-1.md`, whole; in `pero-engine` again `run.rs` (`drive`, `Driver::run`, `wait`, `take_up`, `watch`, `write_step`, `cancel_turn`, `mark_cancelled`), `pending.rs`, and for the neighbours `adopt.rs`, `cancel.rs`, `watch.rs`, `held.rs`; the frozen support files `engine_core/support.rs`, `engine_adopt/kit.rs`, `engine_cancel/kit.rs` and `scheduler_schedule/engine.rs`; in the sources of Tokio 1.55.1 the poll of a `JoinHandle`. The scratch of the reviewer (`target/dr1-211/`) was not read.

Run, all on macOS, in a scratch copy of the tracked tree under `target/design2-211/tree/` (exported with `git checkout-index`), with the build folder `target/design2-211/build/` and `--offline`. Nothing was built or run in the worktree itself, and no tracked file was edited for a probe.

| Run | Result |
| --- | --- |
| `cargo test -p pero-scheduler --offline probe` | 11 passed |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67 --offline`, alone, before any other acceptance target on this tree | 1 passed |
| `cargo test -p pero-acceptance --test probe2 --offline`, first set | 22 passed |
| The same with three seeded faults, one at a time | 7, 1 and 1 failed, each as predicted |
| The same after the probes of the launcher of case 67, of `step_again` and of an attempt that had ended were added | 25 passed, 1 failed by a mistake of the probe: a permit that was not bound to a name was dropped at once. Corrected: 26 passed |
| The same after the probe with two open attempts was added: the final set | 28 passed |
| The final set with four seeded faults, one at a time | see below |
| `cargo test -p pero-scheduler --offline probe` again, on the prototype in its last form | 11 passed |
| `cargo clean` of the scratch build | 10,894 files, 1.9 GiB removed |

The seeded faults on the final set of 28 (the prototype reads them from an environment variable):

| Fault | Fails |
| --- | --- |
| A step is served inside the `run_again` that opens (design 1) | 10: the forms of cases 69, 71, 89 and 90 with the ready run adopted first, of 74, 75 (both forms), 77 and 78, and of 81 |
| The wake of L52 is left out | 1: the form of case 73 with the ready run first, at its watchdog |
| A pass is made inside `step_again` | 2: the forms of cases 78 and 90 |
| The look of L37 is made under the budget | 1: the form of case 88 |

The mistake of the probe went into the test cases: section 11 says that a permit which a case goes on to count is bound to a name.

Not run: anything on Linux, `scripts/check.sh`, `cargo fmt`, `cargo clippy`, the whole acceptance crate, any target with a real wrapper, the `pero` binary, `pero prune`, a container. Nothing was pushed. `ls -d ~/.pero` found nothing at the start and at the end; `pgrep -fl "pero wrapper"` found nothing at the end. Free disk before the builds: 80 GiB. No command was refused.

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section “211-scheduler-limits” of `docs/open-questions.md`.

The scope text was the row of the board with the notes of the code reviews, and the addition from the design of 208 that the main session sent while the design was in work.

### Where each part of the row went

| From | In the specification |
| --- | --- |
| The row itself: global limit, pools shared with the parent, parallel runs with skip or a queue of one | Sections 5.3, 5.4, 5.5 and 5.7 |
| 200 design review 1, finding 5: fill `Gate` without changing it | Section 4.2; section 7 |
| 200 design review 1, finding 6: the seam for skip on R9, values read apart from the run’s version | D3, section 4.5, A7, K2 |
| 202 design review 1: a request for every hook or notification command; does it take a global place | D5, L7, A1 |
| 203 design review 1: `run_again` and `step_again`; the kept run permit; the order at a recovery | L23 to L31, L52 to L54, D10, D11, K3 |
| 205 design review 1: a check is part of its step | E4 |
| 204 design 2: queued and cancelling runs, a run of a space that is not configured | L3, L16, L31, X5, X7, X12, X13, K7 |
| 207 design 1: a rerun is a queued run like any other; decided by the caller | D12, section 4.5, A9 |
| 208: a resume | Section 7 |
| 210: `StartRuns` around the engine, `Skipped` before `start_run`, `Run` for the queue | Section 4.4, L39 to L43 |
| Code review of 210: answer at once, `Skipped` and not `Err`, one entropy value, the unit tests of findings 2 to 6 | L40, L43; section 9.4 takes findings 2 and 4 |

### What was read and what was run

Read: `docs/concept.md` and `docs/later.md`; the crates `pero-engine` (gate, engine, run task, close, pending, held, adopt, cancel, the start of rerun), `pero-scheduler`, the spaces of `pero-config`, the API types of the contracts; the cited statements of the specifications of 200, 202, 203, 204, 207 and 210 and the code review of 210; the frozen support files of `engine_core`, `engine_adopt`, `engine_cancel` and `scheduler_schedule`. The specification of 208 was not read; the design rests on the text that the main session sent for the row.

Run, all on macOS and all in a scratch copy of the tracked tree under `target/design1-211/tree/` (exported with `git checkout-index`), with the build folder `target/design1-211/build/` and `--offline`; nothing was built or run in the worktree itself and no tracked file was edited for the prototype:

- `cargo test -p pero-scheduler --offline probe`: first run 4 passed and 4 failed, by a mistake of the probe (the workflow text had `max_runs` outside the block `concurrency`); second run 8 passed.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67 --offline`, alone and before any other acceptance target: 1 passed.
- `cargo test -p pero-acceptance --test probe211 --offline`: first run 1 passed and 2 failed, by a mistake of the probe (the step states of the second seeded run kept the first run id); second run 3 passed.
- `cargo clean` of the scratch build: 9,932 files, 1.8 GiB removed.

What the probes show and what nothing shows is section 16 of the specification. The two mistakes of the probe went into the documents: the specification and the test cases say that `max_runs` and `on_overlap` are members of the block `concurrency`, and the test cases say that a second seeded run carries its run id in its state, its context and each of its step states.

No `pero` binary was started by hand, `pero prune` was not run, no container was used, and nothing was pushed. `ls -d ~/.pero` found nothing at the start and at the end; `pgrep -fl "pero wrapper"` found nothing after the runs. Free disk before the builds: 96 GiB. No command was refused.

## Leftovers

Only `rm` could remove these; they lie in the worktree’s `target/`, which git ignores.

From iteration 2:

- `target/design2-211/tree/`: the scratch copy of the tree with the prototype (`crates/pero-scheduler/src/limits.rs`, the additions to `start.rs`, `error.rs`, `lib.rs` and `Cargo.toml` of that crate, and `tests/acceptance/tests/probe2/main.rs`);
- `target/design2-211/probe1.log` to `probe7.log`, `case67.log`, `fault-serve.log`, `fault-nowake.log`, `fault-budget.log`, and `fault2-serve.log`, `fault2-again.log`, `fault2-nowake.log`, `fault2-budget.log`: the outputs of the runs.

From iteration 1:

- `target/design1-211/tree/`: the scratch copy of the tree with the prototype (`crates/pero-scheduler/src/limits.rs`, the additions to `start.rs`, `error.rs` and `lib.rs`, and `tests/acceptance/tests/probe211/main.rs`);
- `target/design1-211/probe1.log` to `probe4.log` and `case67.log`: the outputs of the runs.

The build folders `target/design1-211/build/` and `target/design2-211/build/` are gone: `cargo clean` removed each whole.
