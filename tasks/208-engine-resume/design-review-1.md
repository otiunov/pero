Verdict: changes requested

# 208-engine-resume: design review 1

Reviewed: `spec.md`, `test-cases.md` and `notes.md` of design 1 (head `8f1a112`), and the section `## 208-engine-resume` of `docs/open-questions.md`, against `docs/concept.md` (state files, runs that need attention, process tracking, hooks and notifications), `CLAUDE.md`, the specifications of 200 to 204, 013 and 159, the code reviews of 203 and 204, the merged engine, and 207 as it is on main (`6495c0f`).

One finding blocks: F1 (P2). Everything else is P3. The design is sound in its main lines: the order of the writes, the list and the lock, the work in a task of its own and the refusals all hold in my own prototype (see “What I ran”). Iteration 2 needs words, two cases and one fault, not a new design.

## Findings

### F1 (P2). A resume makes an uncertain loss count as certain, and a later cancel then writes `cancelled` without a stop request and without settling; the design does not say so and no case pins it

Statements: WR1, WD3, WD4, RC2, RC4, GP1, WR5, section 9, A2, A5, KL3, KL4, test case 28. Against: 200 C7 and C8 (“Before the run state `cancelled` is written, `wrapper_is_alive` of the `process` of every lost attempt says whether a wrapper of the run still lives”), 204 HO1, HO2 and RS4, and ruling 1 with P3 number 4 of `tasks/204-engine-cancel/code-review-1.md`.

What is wrong. The state `waiting_for_retry` with a last attempt lost has one meaning in what is merged: the loss was certain (203 LS1, LS2: the daemon restarts only after `is_alive` answered `Ok(false)`). The run task of 204 leans on that: it settles a command only while its state reads `lost`, and code review 1 of 204 accepted the narrowing of HO2 with exactly that reason (“a step that waits for its restart after a loss has no wrapper”). WR1 writes the same document for a step whose loss is not certain: one without a process, and one whose question answered an error (WD3). WD4 then says of every such step that “an earlier resume asked”, which is not true for these two.

The consequence, observed on the merged engine with the states that the design leaves (probe, cases a0 to a3, b, c1):

| State on disk | `cancel` on the merged engine |
| --- | --- |
| needs attention, `a` lost with the process P1, P1 alive | `request_stop P1`, one question, the run waits for P1; not `cancelled` |
| the same after WR1 (the state of GP1 and WR5: no request recorded; P1 can live there when the question of WD2 answered an error) | no question, no stop request, `a failed`, `run cancelled` at once |
| needs attention, `a` lost without a process | the wait of the time rule before `cancelled` (204 case 40) |
| the same after WR1 | `run cancelled` at once |
| `running` with the resume request, `a` written back, before its new attempt (RC2) | no question, no stop request, `a failed`, `run cancelled` at once |

So after a resume of a step that could not be asked about, and already after a resume that died or was refused between WR1 and WR2 and that is recorded nowhere (AU1: the request is the record), a cancel ends the run as `cancelled` while the earlier wrapper may live, where the same cancel one moment earlier would have asked it to stop and waited. That may well be the right behaviour under A2. But it narrows 200 C7 and C8 and 204 HO2 for a state that is now reachable, section 9 lists neither, RC4 says only that MK1 stands, the text of A2 that the person rules on does not carry it, and case 28 has Q gone, so nothing freezes it.

What resolves it. Decide and write it down; either is acceptable to me:

- (a) Keep the behaviour. Say in 5.2 or 5.8 that from the first write of WR1 on the loss of a step that a resume wrote back counts as certain, so a later cancel neither asks about the wrapper of its lost attempt, nor asks it to stop, nor waits for it; correct the parenthesis of WD4; add the rows for 200 C7, C8 and 204 HO2, RS4 to section 9; add it to A2 in `docs/open-questions.md` (it belongs to what the person rules on) and to the known limits, with the GP1 and WR5 form in which no request names anybody; add two cases with the exact lists (a cancel before the new attempt of a step whose lost attempt has no process: no stop request, no sleep, `a failed`, `run cancelled`; a cancel of the seeded GP1 state with P1 alive: no question of P1, no `request_stop P1`), and one fault to list O.
- (b) Make a cancel settle such a step. That changes the run task of 204 and its frozen case 30, so it is not a change for this task; if it is wanted, it is a task of its own and 208 takes (a) until then.

### P3 findings (for the backlog or for iteration 2, none blocks)

- P3-1. WD3 says of a step lost by the time rule that “its question answers an error now as it did then, or `Ok(false)`”. It can answer `Ok(true)` now, and WD2 then refuses. One clause. (203 WA4 to WA6.)
- P3-2. The row for 304 in section 10 does not say that the stub of 159 records a resume of a run that holds a cancel request (159 RE4, frozen) while the engine answers `CancelRequested`. 304 must take that frozen case through specification review; my row text below carries it.
- P3-3. 013 section 7 gives `run_resume` one cause of `conflict` (the status is not `needs_attention`), and 159 reads it so. Three further causes for a run whose status is `needs_attention` (A11) are within the concept and follow 204 RQ6 and TR3, but the words of the contract then mislead a client that reads them, an agent through MCP first of all. The words task is needed, not optional (see “Rows for the board”).
- P3-4. In the state of GP1 and WR5 no step reads `lost`. Say what `PERO_FAILED_STEP` names in a close that runs in that state, and that `run_show` then shows a run that needs attention with a step waiting for a retry whose time has passed. It needs two faults. (202, the environment of an entry; WR5.)
- P3-5. “R = the requests at the start of the run task” (HF1) does not say whether a cancel request counts. It changes no behaviour, because a cancel close does not run `on_failure` (HF7) and nothing follows it, but the definition should say “resume requests”.
- P3-6. NT5 does not say what a page of the history that is cut short, or that names a run that cannot be read (the members `cut` and `unlisted` of `RunPage`), does to the look ahead: as written such a later run is passed over and `recovered` can fire.
- P3-7. KL3 and KL4 should name what the earlier command can still touch: its own result file and log are those of its attempt and are never read (WD6), so one writer per state file holds, but the output folder of the step is shared with the new attempt.
- P3-8. D11 and KL9: `resume` leaves the marker of a finished run that `adopt` (203 AD5) and `cancel` (204 CA6.3) remove. It is recorded and harmless; say in RE7 that the permit of a resting run whose state was changed behind the engine is dropped while its marker stays.
- P3-9. Test gaps, each small: no case for the order of RE6 between its steps 3 to 4 and 6 (an unconfigured space with a finished status, and with a cancel request); none for an open attempt of `on_failure` that an adoption finds (HF6); none for UP5 “not restarted after two losses in a row” on a resumed `safe_to_restart` step; RE7 `NotFound` for a resting run is reachable only by removing files and has no case.

## The eight points

1. **The order of the writes and the gaps.** Holds. Steps before the run state is the right order. Seeded on the merged engine: the state between the step writes and the run write is adopted, nothing is written, nothing starts, and it rests (probes c1, c2, the second with one step written back and one still lost); the state after the run write is adopted and `a` starts once, as attempt 2, and the run ends `success` with one request (probe d). No step is started twice and none is left neither lost nor waiting. The one thing the gaps cost is F1.
2. **A2.** Within the concept (“resume, which runs that step again on the caller's responsibility”). The earlier wrapper cannot write into the place of the new attempt: result and log files are per attempt, and the step state has the daemon as its one writer. It can still write into the shared output folder of the step (P3-7). What A2 does not yet tell the person is F1.
3. **Races.** Hold, with the merged `held.rs` unchanged. Prototype: a resume and a cancel issued in one turn, the cancel takes the run and the resume answers `CancelRequested` (r3a); a cancel right after the answer of a resume is `Requested`, the state holds both requests, `a` becomes `failed` and the run `cancelled` (r3b); a resume while a cancel cancels is `CancelRequested`, and `NotWaiting` with `cancelled` afterwards (r3c); two resumes give one `Ok`, one `NotWaiting` with `running`, and one request (r4); a resume during the attention close is `NotAtRest` with no event, and `Ok` once the run rests (r5); a run queued for its run permit is `NotWaiting` with `queued` and no event (r8). The design never records through `held::Shared`, which the code review of 204 suggested; it reads under that lock (RE3) and writes only while no run task exists, and 204 RQ3 holds (r3b). A1 (`NotAtRest`) is the only choice that keeps 013 B6 without a contracts change.
4. **The dropped call.** Holds. A call dropped after its first poll has written nothing at the drop; afterwards the writes are made and the run is driven, `adopt` answers `Held`, and a second resume answers `NotWaiting` (r6). A dropped call that is refused lets the run rest again with its permit (r7). The work task holds the place in the list and the permit throughout. The caller learns nothing and reads `run_show`. The same remedy closes P3 number 1 of the code review of 204; it is a task of its own (row below).
5. **A3 and A4.** A3 agrees with the concept (“Entering this status fires the failure hook”, “hooks run every time”): once per resume, in the next close that runs the list. The count with R is sound on paper for one fault; its double run needs two (KL8, KL10). A4 is a rule on the state of the workflow, as the concept asks (“fires on a state change”). KL6 and KL7 are honest limits and belong to the person. Neither was run by me.
6. **The partial reading.** It cost F1 (ruling 1 and P3 number 4 of the code review of 204), P3-2 (159 RE4) and P3-1. Nothing else found.
7. **Size.** Fits one pull request; about 450 lines of product code is credible (my prototype of the call, without the hook rule, the notification and the typed errors, is about 180). No cut now. The fallback cut is the right one.
8. **The test cases.** Thorough; the statements map to cases and the expected lists are exact. Missing: the cases and the fault of F1, and P3-9.

## Assumptions

For the person: A1 to A4, and with A2 the decision of F1.

| | Ruling |
| --- | --- |
| A1 | Accepted as the default. For the person (KL1). |
| A2 | Accepted as the default, once F1 is written into it. For the person. |
| A3 | Accepted. For the person. |
| A4 | Accepted with KL6 and KL7. For the person. |
| A5 | Accepted; it is the cause of F1, which its text must carry. |
| A6 | Accepted (204 RQ6, TR3). |
| A7 | Accepted (203 LS6). |
| A8 | Accepted, with P3-8. |
| A9 | Accepted; verified (r6, r7). |
| A10 | Accepted, as `cancel` of 204 does the same. Read only: my probes resumed runs that rested. |
| A11 | Accepted, with the words task as a follow-up that is needed (P3-3). |
| A12 | Accepted. |
| A13 | Accepted; verified (r3a, r4). |

None contradicts the concept.

## Rows for the board

Nothing goes on the board before the design is approved. These are the texts as I would approve them, with F1 settled as its option (a).

- **304:** “From 208: run_resume calls Engine::resume with the address of the run and the actor of the admitted identity and answers RunResponse with the summary of the StartedRun for Ok, whose status is running and which holds no cancel request; ResumeError::NotFound is not_found with the message M2 of 159; NotWaiting is conflict with the message M10 of 159; CancelRequested, NotAtRest and StepAlive are conflict as well, each with a message of 304 that names its cause, and the message of NotAtRest says that the call can be repeated when nothing of the run runs any more; NotActive, Take, UnknownSpace, Read, NoRunState, NoContext, Workflow, StepState, Write and Gone are internal (208 section 4.5); every error but Write and Gone has written nothing, and after Write a lost step can already read waiting_for_retry while the run still needs attention and holds no request, which a later resume completes (208 WR5); the stub of 159 records a resume of a run that holds a cancel request (159 RE4) and the engine refuses it, so the design of 304 names the frozen cases of 159 that end with the stub and takes each change through specification review; the answer comes when the request is in the run state and waits for no step; the StartedRun may be dropped; a call that is dropped after its first poll still runs to its end, so a client that goes away has resumed the run all the same (208 DR1), while Engine::cancel is still awaited to its end (204 code review 1, P3 number 1); a cancel that follows a resume does not ask the wrapper of the attempt that was lost to stop and does not wait for it (208 design review 1, F1); the engine writes no audit event, because the request in the run state names who resumed (012 A19); the workflow record is not read, so a run of a deleted workflow is resumed (159 RE2); resume is there on an engine with a gate, a history and a checker (208 DC1); no contract type changes, and the words of run_resume change in the task 0NN-contracts-run-resume-words.”
- **211:** “From 208: a run that rests keeps its run permit through a resume, and no gate is asked for its place (208 PM1); a run that is resumed without having rested in this engine asks Gate::run_again once (208 PM2); every attempt that a resumed run starts asks Gate::step once with the pool of its step, also the new attempt of a step that was lost, whose earlier permit was dropped when the loss was recorded (208 PM3); while such a step waits for its permit it reads waiting_for_retry with a retry_at that has passed; a resumed run that comes to need attention again keeps its run permit and rests again (208 PM4); a resume that is refused asks no gate, and a resting run keeps its permit through the refusal (208 PM5).”
- **212:** “From 208: the recovery never calls Engine::resume; a run found in needs attention is adopted and rests, and a later resume finds it in the list (203 RG3; 208 RE4); a run found in needs attention with a step that already reads waiting_for_retry is such a run as well: nothing of it starts, a later resume completes it (208 GP1), and a cancel of it writes that step failed and asks no wrapper to stop (208 design review 1, F1); a run found running with a resume request is a run like any other, whose steps that wait for their restart start by 203 TU6 (208 GP2); a resume that arrives while a run is being adopted waits for the adoption, and answers NotAtRest while the adopted run task still watches an attempt or runs its attention close (208 RE2, RC6); a run whose adoption failed is not resumed either: resume answers UnknownSpace, NoContext, Workflow, StepState or Read for the same reason and leaves the marker (208 RE6).”
- **New, `0NN-contracts-run-resume-words` (needed; words only):** “From 208: in pero-contracts the documentation of run_resume and of RunResumeRequest, and the row of run_resume in section 7 of the specification of 013, name the three further causes of conflict that the engine answers for a run whose status is needs_attention: the run holds a cancel request, the run is not at rest yet, the wrapper of a lost step still runs; nothing is recorded then. No type changes. Where these words reach a published schema or a description of an MCP tool, the stored copy of that text changes with them, and the task names the frozen cases that compare it. Depends on 208 approved. 304 does not wait for it.”
- **New, backlog, `2NN-engine-cancel-dropped-call`:** “From 204 code review 1 (P3 number 1) and 208 DR1: the work of Engine::cancel runs in a task of its own, as that of Engine::resume does, so that a cancel call that is dropped after its first poll neither takes a resting run out of the list nor gives its run permit back; until then 304 awaits cancel to its end.”

A resume of a run that a run task still drives (KL1) gets a row only if the person asks for it; it needs a contracts task first (D2).

## What I ran and what I only read

Ran, in process, on macOS, in a scratch copy under `target/dr1-208/` with a build folder of its own; no process was started and no real wrapper:

- The tree of 207, exported before its branch was removed. Seven files of it (`adopt.rs`, `engine.rs`, `held.rs`, `rerun.rs`, `run.rs` of the engine, and the frozen kits of `engine_adopt` and `engine_cancel`) have the blob hashes of main `6495c0f`.
- `ops_wire_prune` case 67 alone, first: passed.
- Eight probes of the merged engine on seeded states (a0 to a3, b, c1, c2, d): all ran to their end; their observations are in F1 and in point 1.
- Ten probes (r1 to r8) of a prototype of `resume` that I wrote from the specification alone: RE1 to RE7, WD2, WR1, WR2 and DR1, through `Hold::take`, `Hold::take_back`, `Engine::spawn` and the store, with no change to `held.rs`, `engine.rs` or `run.rs`. All ran to their end; their observations are in points 3 and 4. Case 1 of the test cases came out as written, apart from the gate events that my engine without a gate does not have.

Only read: HF1 to HF7 and NT1 to NT8 and their cases (35 to 46, 58 to 60), the cases with a real wrapper (50, 51), case 49, the unit cases, the reading and command cases, the log lines, sections 4, 7, 8, 12 and 13, and the designer's notes. I did not read the designer's scratch.

## Left on disk

All under the ignored `target/` of the task worktree; none can be removed without `rm`, so they stay for the person: `target/dr1-208-207-spec.md`, `target/dr1-208/tree.tar`, `target/dr1-208/copy/` (the exported tree with the prototype in `crates/pero-engine/src/cancel.rs` and `lib.rs` and the probes in `tests/acceptance/tests/dr1_probe/`), `target/dr1-208/read/` and `target/dr1-208/logs/`. The build folder `target/dr1-208/build/` is gone: `cargo clean` removed it.

## What nobody has verified

- The rule of `on_failure` with R (HF2 to HF6) and the notification of a resumed run with its look ahead (NT3 to NT6) beyond “the start and the main expectation” of the designer's prototype; I ran neither.
- Cases 50 and 51 with a real wrapper, and TX1.
- Case 49 and RN2 on a tree that holds 207: the designer's prototype had no 207, mine did not run a rerun.
- Anything on Linux. I used no container.
- `Gate::run_again` and `Gate::step` of a resumed run with a recording gate (PM1 to PM5): my probes ran without a gate, except r8.
- A resume of a run that is not in the list (RE5, PM2), the answers of RE6 for a space that is not configured, and the log lines: by me read only.
