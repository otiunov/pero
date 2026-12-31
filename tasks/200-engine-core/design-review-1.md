Verdict: changes requested

# 200-engine-core: design review 1

Reviewed: `spec.md` and `test-cases.md` at `a9eff5c` (design 1), with `notes.md` and the section `## 200-engine-core` of `docs/open-questions.md`. Read against `docs/concept.md`, `CLAUDE.md`, the contracts and the crates on main, and the specifications of 012, 013, 016, 024, 101, 110, 113, 120, 122, 131, 132, 134 and 137.

Two findings of level P2 are open, so the design is not approved. Neither touches the public interface of section 4: the interface, the order of the writes, the split of cancel and the two readings U6 and U7 stand, with the conditions written below. Twelve findings of level P3 follow; several cost one sentence and are worth taking in iteration 2, because that iteration comes anyway.

## Findings

### 1. P2: the cases 16 and 72 use a field that the workflow format does not have

- Test cases: 16 (“`defaults: {timeout: 1m, grace: 10s}`”, “the launch of `b` has … `grace` 10 s”) and 72 (the same `defaults`). Specification: A4, R3.
- Rules: `pero_contracts::workflow::Defaults` has the members `timeout` and `retries` only and rejects unknown fields (`crates/pero-contracts/src/workflow/definition.rs`, with the unit test `unknown_and_later_wave_fields_fail_in_every_block`); `Workflow::step_settings` takes the grace from the step alone, `step.grace.unwrap_or(DEFAULT_GRACE)`; concept, “Reliability” (“1 minute by default, configurable per step”); `CLAUDE.md`, “Validation rejects unknown fields”.

A copy with `defaults.grace` fails `check_bytes`, so by R3 both cases end with `StartRunError::Workflow` and reach no launch. The acceptance test author cannot write them as they stand without deciding alone what was meant, and case 16 expects a grace for `b` that no workflow can give it.

Resolved by putting `grace` on the steps: in case 16 `a` with `grace: 10s` and `b` without, so `b` shows the default of 60 s; in case 72 on `a`, or left out (see finding 8).

### 2. P2: the source root of a run is decided and stored nowhere, and the reason given for that does not hold under the design's own rules

- Specification: D16, R5, R11, W2, L5, Y6, section 11 (“Proposed contract task, not needed by this task”), section 12, A7; `docs/open-questions.md`, A7 (“That is enough while a run lives in one daemon”).
- Rules: `CLAUDE.md`, design rules (“Steps survive a daemon restart”, “After a restart the daemon reads only the active run markers”, a working directory that starts with `./` is relative to the workflow's own source); concept, “Process tracking”; 016 design review 2, finding 4 (“If the answer is the root that the run started with, the run context needs it, and that is a contracts task”); 013, the row `run_resume`.

D16 gives the answer that 016 asked for: the root that the run started with. By the finding it answers, that answer needs the run context, and the design puts the consequence off. The reason it gives is wrong for this task already: L5 ends the run task of a run that needs attention and Y6 frees what the task held, so such a run has lost its source root while the same daemon still runs. A resume in that daemon (203) and every adoption after a restart (203, 212) then find the root in no document, and the only root left is that of the current record, which 016 says the run must not take. Nothing a run needs for its later steps is missing from the documents except this one value: the workflow is the copy of the run, the parameters and the variables are in the context, the working directory of a started step is in its invocation.

There is a second, practical point. If `RunContext` gains the member while 200 is in development, R5 does not say what the engine writes, and a literal with `source_root: None` compiles.

Resolved in one of two ways; the first is the one this review asks for.

1. `032-contracts-run-source-root` becomes a task now. R5 writes the member from the record that R2 read, R11 and W2 read it from the context, and the run task keeps no copy that is the only one. The designer writes iteration 2 against the proposed member, as iteration 1 was written against 024; step 2a waits for 032.
2. If the main session cannot place 032 before step 2a: D16 and A7 say that the memory of the run task is a stopgap that does not outlive needs attention, section 8 names 032 as a dependency of 203 without which resume and adoption are not designed, and R5 says what the engine writes once the member exists. No frozen case of this task breaks when the member comes later: the fixture has no source root, and the cases 35, 37 and 51 do not compare the context. That was checked case by case.

Whether the member belongs in the context or in the run state is for the designer of 032. The context is written once and never again, which fits a value “as the run started”; it is also the file a step reads, so the member becomes visible to steps.

### 3. P3: K1 leaves a rule to “whoever” and leaves open a change that would reopen this task

- Specification: K1, the row “After 3, before the launcher returned” of section 6, A6 (“When it is `None` it writes nothing”); `docs/open-questions.md`, the known limit (“203 and 212 decide whether they need it”).
- Rules: concept, “Process tracking” (the three cases after a restart); 113 design review 2.

K1 is acceptable as a limit of this task. Two things should be written as decisions and not left open.

- The state “an open attempt without a process and without a result” exists without any crash: a launcher that cannot read the start of the process gives none (case 44). So the recovery needs a rule for it whatever becomes of K1, and there is one safe rule: such an attempt is lost only when no result has appeared after the timeout, the grace and the bound of the log drain of the step have passed on the clock of the daemon that found it, counted from the start of that daemon. A wrapper that has the attempt writes its result within that time; one that never got it writes none. The rule binds 203 (the engine's side of adoption) and 212.
- A launcher that names the process before it hands the attempt over is a launch in two phases. It would change `StepLauncher`, the stand-in launcher and the frozen order `a running`, `start a`, `a running` of the cases 14, 15, 17, 43, 44 and 56. So “203 and 212 decide” means a rework of this task. This review's answer is that it is not needed: the rule above makes the window safe, at the price of a late verdict for one attempt after a crash that falls into a few milliseconds. If the person wants the window closed all the same, that is a task of `pero-wrapper` before step 2a of this task, not after.

### 4. P3: case 58 freezes what a run that needs attention holds, and the question is recorded nowhere

- Specification: G4, L5, section 8, “211” (“What a run that needs attention holds is 211's and 203's to say; in this task its permit is dropped”); case 58 (“then the `drop` of the run permit”).
- Rules: concept, “Resources and concurrency” (parallel runs of one workflow), “State files” (a run that needs attention waits for resume or cancel); `CLAUDE.md`, “Source of truth” (what the concept does not define is recorded as a question).

With `max_runs: 1` and `on_overlap: skip`, the defaults, a dropped run permit lets the next scheduled run of the workflow start beside a run that needs attention; a kept one holds the schedule of that workflow until a person acts. The concept decides neither. The design says the question is not its own and then fixes one answer in a frozen case. Resolved by leaving the drop of the run permit out of case 58 (the two pending requests stay), and by recording the question in `docs/open-questions.md` for 203 and 211, marked for the person.

### 5. P3: nothing tells later tasks how to add to the engine without breaking the frozen stand-ins

- Specification: section 8; 9.3 (the stand-ins implement `RunStore`, `WorkflowStore`, `StepLauncher`, `StartedAttempt`, `Gate` and `SecretProvider`); P3.
- Rules: `CLAUDE.md`, “Tests” (frozen acceptance tests).

The interface can take what 201 to 204 and 211 need, but only in one way. A wider bound on `S`, `P`, `L` or `G` (202 will want the history of 114 for “recovered”), or a new required method of `StepLauncher`, `StartedAttempt` or `Gate` (203 for an attempt it has no child handle for, 211 for a run it re-admits), stops `engine_core/support.rs` from compiling. Resolved by one rule in section 8: a later task adds a collaborator as a new type parameter with a default and a `with_…` method, as `G` is added here, and adds to a seam only methods with a body. Not compiled by this review; it follows from how defaulted type parameters and provided methods work.

### 6. P3: the seam for “skip” rests on R9, and the design does not say so

- Specification: R9, G1, section 8, “211” and “304”.
- Rules: 013, the row `run_start` and A12 (`conflict`, “No run is created”), B6.

The skip is decided before `start_run`, and `Gate::run` is asked after the run exists. So 211 must tie a place it reserved before `start_run` to the run that asks later. That works because of R9: when `start_run` returns, the gate has not been asked, so the caller can bind its reservation to `run_ref()` first. Section 8 should say that R9 is this seam, and that the caller reads `max_runs` and `on_overlap` from a reading of its own, which may be another version than the one the run gets. The alternative, a method of `Gate` that `start_run` calls between R3 and R7 with the checked workflow and that may refuse (one reading, no binding, a `StartRunError` that 304 answers as `conflict`), is cheaper to take now than later; the designer may weigh it. Either is sound.

### 7. P3: the harness rules for the second target are not complete

- Specification: 9.2, H1 to H4, Q1 to Q6, section 10.
- Rules: 122, XG7 (“a session never interrupts a running test binary”, “ten minutes at least”) and section 11.1 (“The next task whose acceptance test author changes the harness”); 120, section 10.1, the last point.

Three things are missing. (a) A session never interrupts a running `engine_core_real` binary, and a time limit around it is ten minutes at least: case 72 can pass through the state in which a wrapper waits for a poll on a clock that only the test moves. (b) `within.rs` reuses `WATCHDOG` and `POLL_PAUSE` of `wait.rs`, and no test file carries an `allow` of `clippy::disallowed_methods` of its own. (c) This task is the next one whose acceptance test author changes the harness. Four texts are then out of date: the module comment and the `reason` of `wait_for` in `wait.rs` (“the one place of the harness and of the tests”), `lib.rs` line 13 and `daemon.rs` line 119. The specification either lets the author correct exactly these texts, or passes them on in words.

### 8. P3: case 72 spends its grace in real milliseconds

- Test case 72; Q4. Rules: 122, section 11.1 (a step that is one process needs no move; the note on about one stop in twenty); `CLAUDE.md`, “Tests” (flaky tests).

The test moves the clock by `GROUP_POLL` at every poll of 5 ms, so a grace of 10 s is over after about 50 ms of real time, and the kill of the group follows. `signal: 15` then depends on `sleep` having died of the termination signal within that time on a loaded machine. Resolved by leaving the grace at its default in this case, which gives 300 ms, or by asserting the reason `timeout` and a signal of 15 or 9.

### 9. P3: five behaviours have no case

- A8 for a start that failed: no case with the recording gate shows the drop of a step permit after A6 or A7.
- Z1 (1) and G5 for a broken run: the cases 59 to 62 use `Unlimited`, so “no `ask`” in case 60 can never fail, and the drop of pending requests of a broken run is not shown.
- L3 with 5.8: an attempt that fails after the run needs attention marks what needs it; case 29 ends its attempt with success only.
- `StartRunError::ReadWorkflow` (R2): reachable with a record that does not read.
- The table of section 6 has no row for a daemon that died between the write of a lost step and the write of `needs_attention`; L1 can be applied again.

### 10. P3: F4 and A17 need one sentence each for 203 and 204

- Specification: F4, E1, A6, A17, C8. Rules: 113 design review 2; `pero_wrapper::StartError::Handover`.

After `StartError::Handover` a wrapper process lives for a moment while the step is already `failed`, and the run can finish. It has no document and writes nothing, so the rule of 113 is not hurt, but F4 as written is not true for it. And an attempt whose wait failed (E1) is `lost` while its wrapper may still live: before 203 starts such a step again and before 204 writes `cancelled`, `pero_wrapper::wrapper_is_alive` of its `process` decides.

### 11. P3: a reserved secret name is found at the first run, and no task is named that finds it earlier

- Specification: S4, section 8, “223” (“until a preflight task adds that check”). Rules: concept, “Preflight check”; 101, the note for 200.

223 depends on 200 and can use `is_reserved`. Name it, so that the board can carry the note.

### 12. P3: A1 meets rerun, and the design does not say where

- Specification: D13, A1, section 8, “203”. Rules: concept, “Rerun from a step” (“They get the status “reused” and point to the results from the old run”); 110, section 12.

Under A1 a step reads `$PERO_INPUTS_DIR/x/output`. For a reused step that folder is in the old run. 203 must make it reachable under that path in the new run, or steps after a rerun find nothing. Choice (b) of the open question would not have this point. One sentence in section 8, and the person should see it with A1.

### 13. P3: a start sequence that waits holds the whole run

- Specification: O5, W5 (`WorkdirLookup` is a task that did not return, not a time limit), C1, C2. Rules: 013, B6; 134, section 10 (the roots may be on a network drive).

While a lookup or a fetch waits, the ends of other attempts of the run are not recorded, and a cancel that goes through the run task is not recorded either. Nothing to change here; a note for 204: the request is recorded without waiting for a start sequence, and a run with a recorded request that a later daemon adopts is cancelled.

### 14. P3: three small points

- P1 starts a command without a timeout when `StepLaunch::timeout` is `None`. W5 of 101 rules that out; a start failure in its place would keep the concept's “required” true whatever the engine is handed.
- A7 leaves a step without `invocation` also when the lookup succeeded and a later check failed (K5 says the directory “was not resolved”, which is true of one of the four checks only).
- Section 10 writes the features of `tokio` as a closed list. Product code of other crates uses `select!` with `macros`; say that the developer may add it, or how the run task waits.

## The points that were asked

### 1. The interface against the later tasks

- **201.** A retry is a new attempt through A1 to A8, numbered from the state; the wait is a sleep of the clock inside the run task; `Gate::step` is asked per attempt, so a step that waits for its retry holds no place. No acceptance workflow has `retries`, so no frozen case changes. Sound.
- **202.** Hooks before F2 keep the rule of 113 for their wrappers; the point on entering needs attention matches the concept (“Entering this status fires the failure hook”). No acceptance workflow has a hook, and no space of a case has default notifications. Sound, with finding 5 for the history that “recovered” needs.
- **203.** A rerun is a new constructor of `RunStart`; `RunStart` has private members, so that breaks nothing. Resume and adoption rebuild a run from its documents; the one value they cannot find is the source root (finding 2). The watch of an attempt without a child handle and the bounded wait are findings 5 and 3. The output of a reused step is finding 12.
- **204.** `stopper(&self)` is taken before `wait(self)`; a stop of an adopted attempt has the same type, a `StopFn` over `pero_wrapper::request_stop`. A run that waits at `Gate::run` can leave the wait, because a dropped request holds nothing (4.3). Nothing public changes. Sound.
- **210 to 212.** `RunStart::scheduled` is enough for 210. 211 fills `Gate`; finding 6 for the skip, finding 4 for needs attention. 212 lives in `pero-scheduler` and cannot add to the engine: the methods it calls are 203's (see “Board”).
- **303, 304.** `start_run` returns after `create_run`, so 304 answers with the effect recorded (013 B6) and before the run ends. The mapping of the errors agrees with the table of 013.
- **300.** The frozen cases of 020 read single variables of `invocation.env`, not the whole map; V1 keeps them true.

### 2. The split of cancel: sound

The board should take it as proposed. No binary is assembled between 200 and 204: 300 needs 304, and 304 would need 204. Cancel is designed once over a retry wait, a running hook and needs attention, in place of three times. It is off the path to the scheduler. Section 7 binds 201 to 203 in the meantime; each of them should say in its own specification how C2 and C3 apply to the wait it adds.

### 3. The source root and 032

Finding 2. 032 must be merged before the design of 203 at the latest; this review asks for it before step 2a of 200.

### 4. State documents and their order

Every write and its writer was checked against the one-writer rule: the store in `create_run`, the engine through the store for the run state and the step states, the wrapper for the result and the log. The engine's only own action on the file system is one `create_dir` of the output folder, inside the data root. Every row of the crash table leaves documents that read. The two rules of 113 hold: R7 reads the clock before every `create_run`, with unit case 76; F4 holds with the sentence of finding 10. K1: finding 3.

### 5. The environment

V1 was compared with the concept's table, variable by variable, and with “Parameters, context and variables” and “Environments”: the five variables of the table, `PERO_CONTEXT_FILE`, `PERO_VAR_`, `PERO_PARAM_`, `PATH` from the configuration, the secrets under their own names, nothing else. The engine reads no variable of its process, and the launcher clears the environment of the wrapper. The context file is written once, by the store, and case 68 compares its bytes. No value that reaches `exec` can hold a NUL: W6 and W7 of 101, R4, 131 D15, 132 E10. Secrets are in `StepLaunch::env` and `mask` only; `Invocation::env` leaves them out; `Debug` of a `StepLaunch` is written by hand. A control character in a source root stays in `workdir`, is escaped by JSON, and is replaced in every text that the engine builds from an error; case 51 covers it. The hook variables are 202's.

### 6. W1 to W7

`check_bytes` on the accepted copy at every start, with the workflow of that check as the workflow of the run, is what finding 6 of 101 design review 1 asked for. Its cost is a few milliseconds for an ordinary file and stays in place on the thread of the runtime; that is within “small files are done in place”.

### 7. The thread rule

One task per run with `spawn_local`, `Rc` throughout, no `Send` bound, the lookup of 137 on a blocking thread, time from the clock alone and no sleep. Agrees with `CLAUDE.md`.

### 8. The test plan, U6 and U7

The in-process cases name their workflow, the state before, the documents as JSON and the order of events; apart from finding 1 they can be written from the text. The texts that the cases 40 and 43 expect were compared with `SecretsError::UnknownSpace` and `StartError::Spawn` on main, the id of case 12 with `RunId::new`, case 47 with `spaces.d`, case 4 with W1 of 101, case 50 with W6.

- **U6: allowed.** The purpose of 120 X10 is that a wrapper that hangs ends one test on the watchdog, and that no test holds anything that could signal. Both hold: the test awaits only through `within` and `poll_until`, and the engine names no sender and calls no stop handle (Y1, Y2). The conditions are Q1 to Q6 and finding 7 (a).
- **U7: allowed.** `CLAUDE.md`, “Clock”, lists “the watchdog of the acceptance test harness” as one of the three places that may use real time; `within` and `poll_until` are that watchdog for a test whose product code runs on the thread of the test. In `engine_core` it only ends a test that hangs. The conditions are those of finding 7 (b).
- **What an approved specification lets the acceptance test author do:** add `tests/acceptance/src/within.rs`; add the two lines in `lib.rs`; add `pero-engine` under `[dev-dependencies]` and the feature `time` to `tokio` under `[dependencies]`; add the two targets, each with its own `main.rs` and `support.rs`; and the texts of finding 7 (c) if the specification names them. Nothing else under `tests/acceptance/` changes. This iteration approves nothing yet.
- **Does each real-wrapper case end its step:** yes. The commands of 65 to 71 end at once and are never stopped, so their wrappers never wait on the clock. In case 72 the command is one process after `exec` and ends by itself after 25 s if the clock never moves; from the moment the timeout is set off, the test moves the clock at every poll until its own watchdog, so the wrapper gets every move it can need without the function of 122 TR2.

### 9. Size

Without cancel it fits one pull request. If a code reviewer finds otherwise, the cut is the target `engine_core_real` with P1 to P3 and section 9.4, not the gate: the gate fixes the shape of the run task and the order of the events.

### 10. The assumptions

None of the seventeen contradicts the concept. A7 is finding 2. Sound as written: A4, A5, A6, A11, A12, A13, A14, A16, A17 (with finding 10). The person should see the five that the designer marks (A1, A2, A8, A9, A15) and four things more: A3, since the text of a number in `PERO_PARAM_` is what a user's script reads (`1e3` arrives as `1000.0`); A10, since after a failed state write, a full disk for one, a run is driven by nobody until the daemon is restarted; the question of finding 4; and the choice of finding 3.

### 11. What neither 200 nor a named row covers

- The engine's side of adoption after a restart: board row 203 does not name it, and 212 is another crate.
- The check of reserved secret names at acceptance (finding 11).
- The notification of the gate on reload starts a command without a run (concept, “Notifications”; 134, section 10, point 4): 202 must offer that start to 222, with `base_environment`.

## Board

- New row `204-engine-cancel`, crate `pero-engine`, depends on 203, scope as section 11. 304 gets 204 in “Depends on”. 212 does not depend on 204.
- New row `032-contracts-run-source-root`. 200 depends on it from step 2a on (finding 2, way 1), or 203 does (way 2).
- Row 203: add the engine's side of adoption and the rule of finding 3; notes from findings 4, 10 and 12.
- Notes: finding 5 for 201 to 204 and 211; finding 6 for 211 and 304; finding 13 for 204; finding 11 for 223.

## How this was checked

Read in full: the specification, the test cases, the concept. Read in the parts named above: the specifications and the code of the tasks this one builds on, in the main checkout, without a change there. Ran: `git log` and `git status` in the worktree, searches and reads, `ls -d ~/.pero` at the start and at the end (it does not exist).

Not run: no build, no test, no prototype, no `pero` binary and no wrapper. The claims of findings 3 and 5 and of point 8 are reasoned from the code and the specifications that were read, not from a run. Nothing was checked on Linux.

## Leftovers

None of this review: nothing was written outside this file. `target/design1-200/` in the worktree is the designer's (`notes.md`) and was left as it is.
