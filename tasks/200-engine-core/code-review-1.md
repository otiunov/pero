Verdict: changes requested

# Code review 1 of 200-engine-core

Reviewed: the local difference `origin/main...HEAD` of the branch `task/200-engine-core` at `7ed31e6`. The development is `8dfd5cc` (code, unit tests, `Cargo.lock`) and `7ed31e6` (notes). Against: `spec.md` (design iteration 2), sections 4 to 6, 8, 9.5 and 10; the concept; the design rules, the code rules and the technical decisions of `CLAUDE.md`.

## Summary

- The product code does what the specification says. Every statement of sections 4 to 6 was compared with the code (R1 to R11, O1 to O9, A1 to A8, V1 to V6, W1 to W5, S1 to S5, E1 to E7, N1 to N4, L1 to L5, F1 to F4, T1 to T6, G1 to G6, Z1 to Z6, I1, I2, Y1 to Y6, P1 to P3 and the texts of 4.6). No P0 and no P1 was found. No design rule and no code rule is broken.
- `scripts/check.sh` is green on macOS. The unit tests and both targets pass on macOS and in a Linux container.
- The verdict comes from the tests. Of 110 seeded faults, 12 survive the unit tests and both targets together. Two groups of survivors are rules that a person relies on and that no test at any level holds: that a run which needs attention or is broken starts nothing more (finding 1), and that a step gets the apps roots of its space, whole and in their order (finding 2). Both are P2. The code is right in both places; what is missing is unit tests in `crates/pero-engine/src/tests/`.

## Findings

### P2

**1. P2. Nothing holds that a halted run starts nothing more, beyond the drop of the requests that were pending.** `crates/pero-engine/src/run.rs:197` (`halted`), used at `run.rs:188` and `run.rs:556`. Specification L2 (“From then on no start sequence begins for the run”), Z1 point 1, G5 (“and makes no new one”), assumption A9; role rule “Unit tests cover the logic”.

The seeded faults 21 (`halted` ignores `needs_attention`), 22 (`halted` ignores `broken`) and 67 (a permit that is there for a halted run starts its step) pass all 35 unit tests, the 72 cases of `engine_core` and the 8 of `engine_core_real`. With fault 21 the engine asks the gate for a step and starts its command in a run that needs attention, and the whole check stays green. What the tests hold today is the drop of the pending requests only (faults 20 and 65 are caught). The scenes that no test has:

- A step is lost while another runs; the other then succeeds, and a third step needs only that one. The third step must not be asked for and must not start. Case 29 is the nearest, and it is on DIAMOND, where `d` needs `b` as well, so nothing becomes ready.
- The same with a refused write in place of the loss. Case 60 is on DIAMOND too, and in the unit test of Z1 point 2 the later attempt fails, so again nothing becomes ready.
- With the gate by hand: a permit that is granted in the same turn in which the end of a lost attempt arrives. The step must not start and its permit must be dropped. This is the developer's third open choice; no test would notice its opposite.

The functions that 201, 203 and 204 change next are these (`halted` gets a third state with cancel, and resume leaves the first), so the rule should be pinned before they do.

**2. P2. Nothing holds that the lookup gets the apps roots of the space, whole and in their order.** `crates/pero-engine/src/run.rs:384-389`; the fixture `crates/pero-engine/src/tests/support.rs:662-671`. Specification W3; `CLAUDE.md`, design rules: “A space's own apps root is searched first, then the main apps root.”

The seeded faults 48 (the list reversed) and 49 (only the last root handed over) pass all unit tests and both targets: the fixture of the unit tests and the fixtures of both acceptance targets have a space without an apps root of its own, so `Space::apps_roots()` has one entry everywhere. Case 34 names W3 among its checks and cannot tell the list from one of its entries. A regression here starts a command in the folder of the main apps root in place of the folder of the space, or refuses a folder that exists, with a green check. The order inside the lookup is tested in `pero-config`; that the engine hands over the list of the run's own space, unchanged, is tested nowhere. A space file with the key `apps_root` gives the second root; a unit test with the same folder name under both roots would hold the rule.

### P3

**3. P3. The sort of the permits is never visible.** `crates/pero-engine/src/run.rs:185`. O5 (“Steps whose permits are there at the same moment start in the order of the workflow file”). Fault 5 (no sort) survives everything: in `order::case_78_…` the requests are made in the order of the file, so the order of arrival is the order of the file already. Missing: two requests made at different moments, the later one for the earlier step, granted together.

**4. P3. An attempt whose `process` write is refused.** `crates/pero-engine/src/run.rs:342-345`. Z1 point 2 (“Attempts that run are awaited, and for each the engine still tries the one write of E6”). Fault 86 (the attempt is dropped when that write fails, so `end()` answers while its wrapper runs and its end is never written) survives everything. The unit test of Z1 point 2 refuses the write of an end; no test refuses the second write of A6.

**5. P3. The permit of a lost step.** `crates/pero-engine/src/run.rs:499-500`. E6, A8. Fault 66 (the permit of a lost attempt is never dropped) survives everything. Case 58 compares the drops of the requests, and no test compares the drop of the permit of the attempt that was lost.

**6. P3. The result is read once.** `crates/pero-engine/src/run.rs:473`. E2. Fault 74 (a second call of `step_result`) survives: no stand-in store counts that call.

**7. P3. The order of the third and the fourth check of a start.** `crates/pero-engine/src/run.rs:383-402`. A2. Fault 112 (the output folder is created before the working directory is looked up) survives: no test has a start in which both fail, and none looks for the output folder after a refused lookup. The other three pairs of neighbours in the order are held (faults 103, 111 and 110 are caught).

**8. P3, for the acceptance test author through specification review, not for the developer. The grace of a step is not held on the real path.** `crates/pero-engine/src/launch.rs:92`. P1 of section 4.2. Fault 117 (the adapter does not call `.grace(…)`) passes `engine_core_real`: every real case has the default grace, which is also what the wrapper takes when none is given. Case 16 holds the value in `StepLaunch`; nothing holds that the adapter passes it on. The other four calls of the adapter are held (faults 113 to 116 are caught, 115 by case 72 after 25 seconds).

**9. P3. A unit test that waits for an event that never comes hangs.** `crates/pero-engine/src/tests/support.rs:134-147` (`seen_times`, `seen`). `CLAUDE.md`, “Tests and time”, allows no real time in a unit test, so the bench has no watchdog, as the notes say. Seen here: with the seeded fault 1 two tests of `broken.rs` did not end, and the run had to be stopped by hand. In CI such a regression ends at the limit of the job, 30 minutes, without the name of a failed test. For the backlog: a wait of the bench that fails when the run task has ended without the event.

**10. P3. A comment that says more than the code.** `crates/pero-engine/src/run.rs:173`: “The ends of attempts first, then the permits, each in the order of the file.” The ends are handled in the order in which their attempts were started, which is the order of the file only among attempts that started together. The specification sets no order for ends that arrive together, so only the comment is to correct.

**11. P3. The graph of the needs is built in quadratic time on the thread of the runtime.** `crates/pero-engine/src/run.rs:64-84`: a search through all steps for every need (`position`) and a search through the needs seen so far (`contains`). With `MAX_STEPS` steps and as many needs as `MAX_WORKFLOW_BYTES` allows this is in the order of 10^8 comparisons of short texts at the start of one run, in the one thread of the daemon. O9 asks only for no recursion, which holds. For the backlog: a map from the id to the place.

## Rulings on the departure and the three choices

- **`tokio` with `rt` only, where section 10 names `rt` and `sync`: accepted, no finding.** The product code names `tokio::task::spawn_local`, `spawn_blocking` and `JoinHandle` and nothing else of Tokio; the answer of a run task comes through the `JoinHandle`, so no channel exists. `CLAUDE.md`, “Dependencies”, asks a crate to turn on only the features it uses, and section 10 calls its two features “what the design needs, not a closed list”. A manifest with `sync` would be the departure from the rule.
- **A set of futures inside the run task in place of `JoinSet` or `select!` (`pending.rs`): within the specification.** Section 10 names both only as ways. The set was read line by line: a wake before, during or after a poll is never lost (the flag is cleared before the poll, and the waker of the task is stored at every poll and called outside the lock); a request that is dropped is dropped at that moment, which G5 and finding 3 of design review 2 ask for; what is ready in one poll comes together in the order it was added. It has four tests of its own. It needs `Arc`, an atomic and a `Mutex` because a `Waker` must be `Send + Sync`; that asks nothing of a caller.
- **Ends of attempts before the permits that are ready in the same poll: allowed.** The specification sets no order between two events that arrive together. The choice is the careful one: an end may halt the run, and then L2 and Z1 let no start sequence begin. Its opposite (fault 68) passes every test, which is right for a choice that the specification leaves open.
- **A permit that arrives for a halted run is dropped: right, and not open.** L2, Z1 point 1 and G5 ask for it: from the moment the run needs attention or is broken no start sequence begins. No test holds it (finding 1).

## The rules that a change must not break

Checked by reading and by a search of the product code; all hold.

- State is read and written only through `RunStore` and `WorkflowStore`. The engine writes run states and step states and never a result; it reads a result once per attempt. The file system is touched in two places: the output folder (`attempt.rs`, `create_dir` and `symlink_metadata`) and the lookup of `pero-config` on a blocking thread (Y3).
- The environment of a step is built from nothing but the settings, the context and the places of the run: `PATH`, the `PERO_` variables and the secrets of the step. No function of `std::env` is named. `Invocation::env` is cloned before the secrets are added.
- A secret value is in `StepLaunch::env` and `StepLaunch::mask` only. The `Debug` of `StepLaunch` is written by hand and shows names and a count. No log line holds a command text, a variable or a parameter value; every error text goes through `error_line`. Nothing secret is an argument: the engine starts no process itself.
- Every attempt goes through `StepLauncher`, whose product implementation is `pero_wrapper::Launcher`; the engine names no signal, no `std::process::Command`, no `Launcher::new`, no `log_cap`, and calls no stop handle.
- Time comes from the clock of the engine: three reads in `run.rs`, two in `engine.rs`, no sleep, no timer.
- One thread: `spawn_local`, no `Send` bound on a caller, `async fn` in `StepLauncher`, `StartedAttempt` and `Gate`, used through generics.
- No `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `unreachable!` outside tests (only `unwrap_or…` forms); errors are `thiserror` enums without `anyhow`, `Box<dyn Error>` or a `String` as an error; nothing is printed; no `unsafe`; no `cfg(target_os)`.
- The developer's commits change `crates/pero-engine/`, `Cargo.lock` (the entries of `pero-engine`, no new crate) and `tasks/200-engine-core/notes.md`, and nothing under `tests/acceptance/`. The dependencies are those of section 10.

## Seeded faults

In a scratch copy of the head (`target/cr1-200/ws/`, never in the files of the worktree), each fault behind a switch that one environment variable turns on, one test run per fault. 110 faults, by area:

| Area | Faults | Numbers |
| --- | --- | --- |
| Order of steps from their needs | 5 | 1 to 5 |
| `not_run` after a failure | 9 | 6 to 14 |
| A lost attempt | 11 | 15 to 25 |
| The end of a run | 3 | 26 to 28 |
| The environment and the secrets | 16 | 30 to 45 |
| The working directory | 7 | 46 to 52 |
| The log stop of an attempt | 5 | 53 to 57 |
| The gate and its permits | 11 | 58 to 68 |
| The writes of one run and their order | 6 | 69 to 72, 74, 75 |
| Failures of the engine itself | 12 | 78 to 89 |
| The log, the texts | 4 | 90 to 93 |
| Starting a run | 9 | 94 to 102 |
| The checks of a start, the output folder | 7 | 103 to 106, 110 to 112 |
| The adapter of the real launcher | 5 | 113 to 117 |

- `engine_core` alone catches 78 of the 105 faults that it can see.
- The unit tests catch 16 of the 27 that `engine_core` lets through: 19, 25, 80, 82, 84, 85, 88, 89, 90, 91, 94, 95, 103, 104, 105, 111. The tests that catch them are the author's tests for L1, Z1 point 2 and R5, the cases 76, 77, 79, 80, 81 and 97, and the test of the order of the second and the third check.
- `engine_core_real` catches 113 to 116. The faults 113 to 117 are in the adapter that only this target uses, and were run against it alone.
- **12 survive everything:**

| Fault | What it does | Statement | Level |
| --- | --- | --- | --- |
| 21 | `halted` ignores needs attention | L2, G5 | P2, finding 1 |
| 22 | `halted` ignores a broken run | Z1 point 1, G5 | P2, finding 1 |
| 67 | A permit for a halted run starts its step | L2, Z1 point 1 | P2, finding 1 |
| 48 | The apps roots reversed | W3, design rule | P2, finding 2 |
| 49 | Only the last apps root | W3, design rule | P2, finding 2 |
| 5 | Permits not sorted by the order of the file | O5 | P3, finding 3 |
| 86 | The attempt dropped when the `process` write fails | Z1 point 2 | P3, finding 4 |
| 66 | The permit of a lost attempt never dropped | E6, A8 | P3, finding 5 |
| 74 | The result read twice | E2 | P3, finding 6 |
| 112 | The output folder before the lookup | A2 | P3, finding 7 |
| 117 | The adapter passes no grace | P1 of 4.2 | P3, finding 8 |
| 68 | Permits before ends in the same poll | none | No finding: the specification leaves the order open |

The areas that the main session named and in which nothing survives: `not_run` after a failure, the end of a run, the environment (a parameter, a variable, a secret, the context file, a name that starts with `PERO_`), `./` against the source root of the run, the log stop of 024, and the order of the writes of section 6.

## What the engine leaves for 201 to 204

The public interface is that of section 4, and the four rules of section 8 can be kept without reopening this task: `Engine<S, P, L, G = Unlimited>` with `with_gate` is the pattern for a new collaborator; `StepLauncher`, `StartedAttempt` and `Gate` are as specified, with `stopper(&self)` on the attempt; `StepLaunch` is `#[non_exhaustive]`; `RunStart`, `EngineSettings` and `StartedRun` have private members; the error enums are open to a new variant. `start_run` returns before the gate is asked (R9): nothing is awaited after `spawn_local`. `is_reserved`, `base_environment`, `step_environment`, `param_text` and `error_line` are exported for 202 and 223.

Inside the crate, later tasks will change private code, which the specification allows. For their designers:

- 204: the run task owns the `RunState` by value and awaits `Gate::run` plainly (`run.rs:151`), so a cancel request needs a shared place for the state (C9) and a way out of that wait (C2). The started attempt is moved into the future that waits for it (`run.rs:346`), so its `stopper()` must be taken before.
- 203: `Graph::new` counts every need as unmet (`run.rs:64-84`); adoption, resume and reuse need the count from the step states. The number of an attempt already comes from the state (`run.rs:293`).
- 202: `start_attempt`, `prepare` and `end_attempt` take a step by its place in the workflow; a hook command needs them to take a key and a command.
- 201: the place of the retry decision is `run.rs:508`, the place of the result check is `record_end`.

## A daemon that dies and starts again

The engine of this task reads nothing at its start and adopts no run; `start_run` reads the space, the accepted copy and nothing else. What it leaves on disk at every moment is a row of the table of section 6: the open attempt is written before the launcher is called and no launch follows a refused write (faults 69 and 78 are caught); the process is written after the launch (72); the end is written only after the wait has returned and the result was read, also after an error of the wait (25); `not_run` follows the failed step (10), `needs_attention` follows the lost step (17); a finished state is written only when nothing runs and nothing is pending (28). In one run task a step is asked for once and started once: its count of unmet needs reaches 0 once. A dropped attempt signals nothing (Z6). Nothing was found that would make a later daemon lose or repeat an attempt beyond K1 with RC1 (A20) and the needs attention of A9.

## The claims of the developer

- The seven tests that the acceptance test author asked for exist and, by reading, hold what they say (N1 in both forms, L1, Z1 point 2, G4 in two tests, R5, E3, G6), and so do the unit cases 73 to 82 and 97 and the scene N4. Three of the seven (L1, Z1 point 2, R5) were also shown by a seeded fault that only they catch; the other four were not seeded against alone. 35 unit tests: 31 in `src/tests/` and 4 in `pending.rs`.
- The results the developer reports were repeated here, see below. The whole workspace was not run on Linux here either.

## What was run

On macOS, in the worktree, at `7ed31e6`:

- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: 1 passed.
- `cargo test -p pero-engine --lib`: 35 passed.
- `cargo test -p pero-acceptance --test engine_core`: 72 passed.
- `cargo test -p pero-acceptance --test engine_core_real -- --test-threads=1`, not interrupted: 8 passed.
- `scripts/check.sh`, whole, once: exit code 0, “all checks passed”, 82 test programs, no failure.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean.
- `pgrep -fl "pero wrapper|pero daemon"` after every run that starts a wrapper, the fault runs included: nothing, every time.

On Linux (aarch64, the container `pero-linux-cr1-200` of the image `ubuntu:26.04`, the worktree read-only, as an ordinary user, the temporary folder on a tmpfs), one container run: the unit tests, 35 passed; `engine_core`, 72 passed; `engine_core_real` with one thread, 8 passed; `pgrep` found nothing.

In the scratch copy: the three programs without a fault (72, 35, 8), then, with one fault each, 105 runs of `engine_core`, 31 runs of the unit tests (the faults 1 to 4 and the 27 that `engine_core` lets through) and 16 runs of `engine_core_real` (the 11 that both let through and the 5 of the adapter). The unit tests were not run against the 74 other faults that `engine_core` catches.

## Leftovers and what else to know

- `target/cr1-200/` in the worktree, ignored by git: `head.tar`, the scratch copy `ws/` with the seeded faults and without build output (removed with `cargo clean`, 2.3 GiB), the two scripts of the container run, and the outputs in `out/`. Nothing in it was removed with `rm`.
- In the docker volume `pero-linux-target-137`: the folder `u200`, empty after `cargo clean` inside the container (2.6 GiB removed). No container is left.
- One background command of this session was stopped by its task id: the unit tests with the seeded fault 1, which hung (finding 9). The test program starts no process; nothing was signalled with `kill`.
- No folder `.pero` exists in the home folder, at the start and at the end.
- No tracked file was changed except this review.
