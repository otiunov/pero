Verdict: approved

# Design review 2 of 200-engine-core

Reviewed: design iteration 2 at `1ac4eb6` (`spec.md`, `test-cases.md`, `notes.md` and the section `## 200-engine-core` of `docs/open-questions.md`), as the diff from `8dc207e` and as the documents stand now. Main was read at `40cd2fb`, read-only.

No P0, P1 or P2 finding is open. The fourteen findings of design review 1 are closed as they were asked. Seven P3 findings follow for the backlog; none needs a change of `spec.md` or `test-cases.md` before step 2a. The task still waits for `032-contracts-run-source-root` from step 2a on, as the board says.

## 1. The findings of design review 1

| # | Level | State | Where |
| --- | --- | --- | --- |
| 1 | P2 | Closed | The workflow texts are written out in full. LIMITS gives the grace on the step (`grace: 10s`), case 72 has none, and `test-cases.md` says that the format has no `grace` in `defaults`. The designer ran every text through `check_bytes` of main; I checked the members against `Defaults` and `Step` of `pero-contracts`. |
| 2 | P2 | Closed, and by a change of substance, not of words | The source root is no longer a value that only the run task holds. R5 writes it with the run through `create_run`; R11 forbids a second copy and a second reading of the record; W2 reads it from the run's document; Y6 says that nothing a later daemon needs goes with the run task. It is tested: case 96 (the document that `create` recorded holds it), case 37 (a changed record changes nothing), cases 35, 36 and 51, and the reading case 98 makes “no private copy” something a code reviewer checks. The member itself is 032's (section 4 below). |
| 3 | P3 | Closed | RC1 in section 6, D25, K1, A20. See finding 1 below for its measure. |
| 4 | P3 | Closed | Case 58 asserts nothing about the run permit; G4; A18 with both choices. |
| 5 | P3 | Closed | The four rules at the head of section 8; the note under 4.6; the rule at the head of `test-cases.md`. I compiled them (section 5 below). |
| 6 | P3 | Closed | D24 and section 8, “211”: R9 is the seam, with the reason why the caller can rely on it and the alternative that was weighed. |
| 7 | P3 | Closed | H5 to H7 and Q7. The four “today” texts of H6 match main `40cd2fb`, and the texts 3 and 4 are what 120, section 10.1, passed on; the wrapper is started with `process_group(0)` (`crates/pero-wrapper/src/launcher.rs`), so text 4 is true. |
| 8 | P3 | Closed | Case 72 has the default grace and accepts the signal 15 or 9; Q4 says why. |
| 9 | P3 | Closed | Cases 91 to 95, and the new row of the crash table for a lost step before the run state. |
| 10 | P3 | Closed | F4, E1, C8, A17. |
| 11 | P3 | Closed | Section 8, “223”; A2 says that such a workflow is accepted today and fails at its first run. |
| 12 | P3 | Closed | Section 8, “203”, the point on a reused step; A1 names the cost. |
| 13 | P3 | Closed | C9 to C11 and K7. |
| 14 | P3 | Closed | `StepStartError::NoTimeout` with D23, the first check of A2, A19 and case 97; K5 and A14 on the invocation; section 10 on the features of `tokio`. |

Section 4 of the specification changed by the one variant and by the two paragraphs that explain it (P1 and the note under 4.6), as the designer says.

## 2. The new text of iteration 2, read as a first reading

- **`StepStartError::NoTimeout` (D23, A2, A19, cases 75 and 97).** Sound. The text `the step {step} has no timeout` works: `StepKey` writes a step as its id (`step_key.rs`), so case 97 gets `the step a has no timeout`. The JSON of case 97 reads as a `Workflow` (`format`, `name` and `steps` are the only required members) and has no timeout, so the unit test can build the value that `check_bytes` refuses. It is the first of the five checks, so nothing is looked up or fetched for such a step; that agrees with A7.
- **Cases 91 and 92.** They follow from A7, A6, A8, N1, N3 and F3, and the place of `drop a` is given as a range (after the failed write, before the run state), which is all that A8 fixes. The refusal of case 92 is that of case 43, whose detail text matches `StartError::Spawn` on main.
- **Case 93.** Follows from Z1, points 1, 2 and 4, and G5. See finding 3 for the moment at which the two drops are read.
- **Case 94.** Follows from L3 with N1, and does not contradict L2: `c` needs the failed `b`, not the lost `a`. The run state is written once (L1).
- **Case 95.** Both texts match main: `StartRunError::ReadWorkflow` as 4.6 writes it and `ReadWorkflowError::CopyMissing` (“the accepted copy {path} is missing”).
- **Cases 96 and 98.** They test R5 and R11 for either place of the member; case 96 says what more holds if 032 chooses the run state.
- **The recording gate of the cases 13, 60 and 61.** With the mode *at once* each of the three can now fail: a gate that is asked records `ask`. Case 13 needs one turn of the runtime to be falsifiable (finding 4).
- **The choices (b) of A3 and A10.** Both are real alternatives with their price. The texts of A3 are right for `serde_json`: a number read from `1e3` is written `1000.0`, one read from `1000` is written `1000`.
- **Case 72 with the signal 9.** Right. After the timeout the wrapper kills the group only at the end of the grace, which is 60 moves of the clock by `GROUP_POLL`; a command that had not ended by then on a slow machine is killed, and its result names 9. The case ends its step either way, and `exec sleep 25` ends by itself inside the 30 seconds of 120 X5.
- **RC1, D24, D25, the four rules, H5 to H7, Q7.** Read as new text as well; findings 1, 3 and 6 are what I have against them, all P3.

Checked by reading main and found right: the JSON documents of the cases 1, 14, 19, 28, 33, 43 and 52 against the contract types; `WorkdirError::NoSourceRoot` and `WorkdirError::Read` for the cases 36 and 38; `ReadStateError::Misplaced` for case 31; `SecretsError::UnknownSpace` (“there is no space demo”) for case 40; `SecretValue::new` is public, so the stand-in provider can answer; `Config::load(option, env)` takes its environment as a value, so the fixture sets no variable of the test process; the run ids of the cases 11 and 12 (`000m` is 7 + 15 in base 36).

## 3. Findings

All are P3.

1. **P3. RC1 does not say how the time is measured, and its sum has no margin.** `spec.md`, section 6, RC1 (“have passed, one after the other, on the clock of the daemon that found it, counted from the start of that daemon”), K1, A20; `CLAUDE.md`, “Steps survive a daemon restart”; 122 GD4 and GL2; 121 H3. The clock of `pero-platform` reads the wall clock for `now` and waits with timers that do not follow it, and the wrapper measures its timeout with one such wait. A recovery that compares two readings of `now` ends the wait early when the system clock is set forward or the machine was suspended, and then a step that is safe to restart could start while its first command still runs: the case RC1 exists to exclude. Resolved in the design of 203: the wait of RC1 is one sleep of the clock for the sum, as the wrapper sleeps for its timeout; the sum is a lower bound (“at least”), with room for the last poll of the group (`GROUP_POLL`, 122 GL2) and the write of the result; and a clock that is set back during a grace is recorded as a limit. Nothing of this task changes: it builds no recovery.

2. **P3. The list of literal sites in section 11.2 leaves out the frozen acceptance files.** `spec.md`, 11.2, last paragraph; 024, D9, K1 and section 9. On main `40cd2fb` a search finds a complete literal of `RunContext` in eleven files of nine frozen targets under `tests/acceptance/tests/` (`state_runs`, `state_history`, `skeleton`, `state_logs`, `state_prune`, `ops_wire_prune`, `state_commands`, `ops_prune`, `contracts_state`) and of `RunState` in nine of them. The harness under `tests/acceptance/src/` holds none. Each needs the line `source_root: None,`, from the acceptance test author of 032, as a change that the design review of 032 passes; and the designer of 032 looks for a frozen schema case that lists the members of the type, as case 45 of 012 does for `Attempt`. Resolved when the designer of 032 runs the search, as 024, section 9.4, did; the paragraph of 11.2 is a pointer, not the list.

3. **P3. G5 does not say when a pending request is dropped, and the cases 58 and 93 read the drops after `end()`.** `spec.md`, L2, G5, Z1 point 1, and section 10 (“The run task can also be written … with a `tokio::task::JoinSet` of local tasks”); `test-cases.md`, cases 58 and 93. A run task that keeps its requests in tasks of their own and only aborts them drops them one turn of the runtime later. In my prototype (section 5) the two drops were recorded when the answer was read if the run was alone in the runtime, and were not yet recorded once 59 or more other tasks were ready at that moment; with the requests inside the run task, or aborted and awaited (`JoinSet::shutdown`), they were always recorded. The scenes of the cases have a handful of tasks, so both ways pass today. Resolved by either: G5 says that the requests are dropped before `end()` completes; or the acceptance test author awaits the two events through `within` before comparing, which the cases as worded allow. The second needs no change of the specification, and I recommend it for every case whose last listed event is a drop (56, 91, 92 as well).

4. **P3. Three wordings of `test-cases.md`.** (a) Case 13 expects that the gate is never asked, but after the error the test holds nothing to await, and a run task that was started by mistake is polled only when the test gives way to the runtime (R8, R10): one turn of the runtime through `within` before the comparison makes the statement falsifiable. (b) The event `grant` is defined as “the request named before it got its permit”, which is exact only in the mode *at once*; by hand with several pending requests (cases 57, 58, 93) the granted request is not the last one named. No case lists a `grant` there, so nothing breaks; the stand-in may carry the name. (c) Case 96 says “before the test awaits anything it reads the run's document from the store”, and that read is itself awaited; it means before the run task has worked, and the expectation holds at any moment.

5. **P3. The list for the person: A9 has no second choice, and A20 has a time limit that the head of the section hides.** `docs/open-questions.md`, `## 200-engine-core`; `CLAUDE.md`, “Source of truth”. A9 states its assumption and what follows, and gives the person nothing to choose from, although its counterpart A8 does; the choice a person would weigh is “(b) the steps that do not need the lost step go on, as after a failure, and the run needs attention when nothing else can run”. The head says that nothing waits for the person, which is right for the loop, but choice (b) of A20 is open only until step 2a, and the answers to A1, A2, A3, A8, A9 and A10 are frozen into the acceptance tests at that step: a different answer later is a change of frozen tests through specification review. Resolved by one sentence in each place; it changes no behaviour.

6. **P3. The frozen stand-in store implements `RunStore` and `WorkflowStore` whole, and the four rules of section 8 do not reach those traits.** `spec.md`, 9.3 and section 8, rules 1 to 4; `crates/pero-state/src/store.rs` and `workflow_store.rs`; `crates/pero-config/src/secrets.rs`. The rules bind 201 to 204 and 211 for the three traits of the engine. A later task of `pero-state` or `pero-config` that adds a required method to `RunStore`, `WorkflowStore` or `SecretProvider` breaks `engine_core/support.rs`, as it would break the frozen stand-in of 221 (`apply_versions/support.rs`). Neither store trait has changed since 110 and 111. Resolved by a note on the board: such a method gets a body, or the one line in the frozen stand-ins goes through that task's design review, as the lines of 024 did.

7. **P3. This design is approved against a member that has no design yet.** `spec.md`, R5, R11, W2, 11.2, U9; `test-cases.md`, the cases 35 to 37, 51, 96, 98. The statements name the member `source_root`, its type, its absent form and two possible places. If the design of 032 leaves that frame (another name, a base type, a third place, a value that is not the text of the record), the approved text of 200 is wrong and the task comes back for its third and last design iteration. Resolved by the main session: the designer and the design reviewer of 032 get section 11.2 as a requirement, and the review of 032 checks its design against it.

## 4. Ruling on section 11.2 and on 032

**The brief is sufficient, and it asks for nothing that a contracts task cannot give.** The table says what 200 needs: the name, the type, the absent form, where the value comes from, that it is written once and never changes, who reads it, and what is not needed. The lines on behaviour (“written once”, “never changes”) are what the engine tasks do, and for 032 they are the meaning that the comment of the member must carry. Its one inexact part is the list of literal sites (finding 2).

**032 can be a change of `pero-contracts` alone. No change of `pero-state` is needed, in no task.** 200's engine writes the member through the existing `RunStore::create_run` and reads it through the existing `run_context` or `run_state`. Checked on main `40cd2fb`:

- `NewRun { state, context, workflow, steps }` carries both documents whole, and `FileStore::create_run` writes `new.context.to_json()` and `new.state.to_json()`. It compares only the members that name the run, and the hash. `write_run_state` writes `to_json()` of the value it is given. The reads use `from_json` of the type.
- The product code of `pero-state` builds neither type: the only hits of a search there are the error variants `NoRunState` and `NoRunContext`.
- `RunSummary::new` and `RunDetail::new` copy chosen members of the context, so the new member reaches no API answer by itself.

What 032 carries outside its crate is what 024 carried: one line `source_root: None,` per complete literal of the chosen type, and nothing else. In product code these are, for the context, `crates/pero-api/src/stub/runs.rs` (line 311) and `crates/pero/src/backend.rs` (245); for the run state, `runs.rs` (301), `backend.rs` (272) and `crates/pero/src/engine.rs` (297). The unit tests of `pero-contracts`, `pero-state`, `pero-api` and `pero` have literals as well, and so have the frozen files of finding 2. No `format` number needs to change for 200.

**The place.** I agree with the preference of 11.2 for the run context. In the run state every writer must carry the member unchanged: the three writes of 200 (R11), the cancel request of 204, the resume of 203 and the stub engine of `crates/pero` until 300. In the context it is written once and nobody can drop it.

## 5. Claims that a later role would be the first to test

I looked for a claim of iteration 2 that the acceptance test author or the developer would meet first and that would force a change of the approved text. I found none. What I did to look:

- **The four rules of section 8 (U8).** Compiled. One body of “frozen” code (stand-ins for every seam, signatures that name `Engine<S, P, L>`, `Engine<S, P, L, RecGate>` and `Engine<S, P, L, G>`, a call of `Engine::new` without a type annotation, `with_gate`, `matches!` and `let … else` on an error) builds and runs unchanged against the interface of this task and against one with a fifth type parameter with a default and a `with_…` method, methods with a body in `StepLauncher`, `StartedAttempt` and `Gate` (two of them `async`), a new member of `StepLaunch` and a new variant of the error. The model is one crate, so `#[non_exhaustive]` across crates was not exercised; the frozen code only reads the members.
- **A gate with pending requests on one thread (U1).** Run in the same prototype, with the local runtime of tokio 1.55.1: requests that wait while another event of the run arrives, in both forms that section 10 names. The result on the moment of the drops is finding 3.
- **The texts and documents that the cases compare.** Read against main, as section 2 lists.

Still tested by nobody, and first met at step 2a or in development: the stand-ins of 9.3 as a whole; a store that fails a write; `within` and `poll_until`; the engine with a real wrapper; anything on Linux; the member of 032. Each is ordinary work of its step. The two that could cost a round are named as findings 3 and 7.

## 6. The list for the person

The nine entries (A1, A2, A3, A8, A9, A10, A15, A18, A20) are the right nine: each changes what a user sees or when a decision can still be taken cheaply, and no other assumption does. Each can be read without the specification: it has the question, the assumption and what it costs. Two gaps, both in finding 5: A9 offers no second choice, and the head of the section does not say that A20 (b) must be taken before step 2a, nor that the six behaviour answers are frozen at that step. In the order a person should read them: A20 first (the only one with a time limit that changes the interface), then A9 and A8 (what a run does after a lost and after a failed step), A1, A2, A3, A10, A18, A15.

## 7. Notes for the main session

- 032: section 4 above. Its designer and its reviewer get `spec.md`, section 11.2, as a requirement (finding 7), with the search for literals in frozen files (finding 2).
- Step 2a of 200: the acceptance test author awaits a drop event through `within` before comparing it (finding 3), gives case 13 one turn of the runtime (finding 4), and makes exactly the harness changes of H7.
- Row 203: RC1 with the measure of finding 1.
- The board: a later task that adds a required method to `RunStore`, `WorkflowStore` or `SecretProvider` breaks two frozen stand-ins (finding 6).
- The person: the order of section 6, and the time limit of A20.

## 8. What was run and what was not

Run:

- `git diff 8dc207e 1ac4eb6` for the four changed files, read in full; then `spec.md`, `test-cases.md` and the section of `docs/open-questions.md` read in full as they stand.
- Reads and searches of main `40cd2fb` (the contracts crate, `pero-state`, `pero-config`, `pero-wrapper`, `pero-platform`, `tests/acceptance`, the specifications of 013, 024, 120 and 122), read-only.
- A prototype of its own small package under `target/dr2-200/proto/` (no copy of the workspace; one dependency, `tokio` 1.55.1 from the local registry, built with `--offline`): `cargo test --offline`, 5 tests passed, the output in `target/dr2-200/proto-test.txt`; then `cargo clean` there (51.8 MiB removed). `df -h /System/Volumes/Data` before it: 137 GiB free.
- `ls -d ~/.pero` at the start and at the end: it does not exist. `pgrep -fl "pero wrapper"`: nothing.

Not run: no build and no test of the workspace, no acceptance target, no `scripts/check.sh`, no `pero` binary and no wrapper, nothing on Linux. The engine of this design does not exist yet, so no case of `test-cases.md` was run.

## Leftovers

In the worktree, ignored by git, not removable without `rm`:

- Mine, 176 KiB: `target/dr2-200/` with `spec.diff`, `cases.diff`, `other.diff`, `proto-test.txt` and `proto/` (`Cargo.toml`, `Cargo.lock`, `src/lib.rs`; its build output is removed).
- The designer's, as `notes.md` lists them: `target/design1-200/` (9.0 MiB) and `target/design2-200/` (18 MiB).
