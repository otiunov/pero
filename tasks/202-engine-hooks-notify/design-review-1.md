Verdict: approved

# 202-engine-hooks-notify: design review 1

Reviewed: `spec.md`, `test-cases.md`, `notes.md` and the section `## 202-engine-hooks-notify` of `docs/open-questions.md`, as the commit 7f18db8 has them, on main e354354.

No P0, P1 or P2 finding is open. Fourteen P3 findings follow; four of them are read "on the word of this review" by the next roles until the text is changed (the list is in "For the next roles").

The design agrees with the concept and with the design rules. It builds nothing of a later wave, adds no dependency, stays in `pero-engine`, and the frozen targets of 200 and 201 run unchanged against an engine with the fifth type parameter (run in a scratch copy, see "How this was checked").

## Findings

All are P3.

**F1. Cases 45 and 47 compare with the tip of main.** `test-cases.md`, cases 45 and 47; `CLAUDE.md`, "Tests" (a failed integration test sends the task back to development). `git diff --exit-code main -- …` also shows, turned round, what other tasks merged. Run today: `git diff --stat HEAD main -- Cargo.lock tests/acceptance/Cargo.toml` names both files, one line each, from 152, so both cases fail as written on a branch that has changed neither file. Cases 41 and 42 of 201 use `main...HEAD`. Resolved by three dots in both cases. Until then the code reviewer and the integration tester read both cases with `main...HEAD`.

**F2. TK3 promises more than the frozen file gives, and case 20 needs it.** Specification TK3 ("`end_without("on_success.0", s)` ends the wait of that entry"; "what the frozen files lack is added in a module of the new target"); case 20. In `tests/acceptance/tests/engine_core/support.rs`, `end_without` ends a wait only in the run `RID`; `RecLauncher::end`, which takes a run id, is private; and `end_of` goes through `launch_of`, which builds the key with `key(x)`, a `StepKey::Step`, and `step_id` panics on a name with a dot. So nothing public ends the wait of an entry of a later run, and run 3 of case 20 launches `notify_recovered.0`. A module beside the file taken in unchanged cannot add it, because the list of open attempts is private too. Resolved inside TK3 itself: the target has a support file of its own, or an own launcher stand-in around `RecLauncher` that can end any wait; the specification should say so for case 20. No other case ends an entry outside `RID`.

**F3. A run that notified `failed` and is then cancelled says nothing afterwards, so no `recovered` follows.** Specification HC4 ("so it also changes nothing for the runs after it"), HC6, NF2, A5, A7; concept, "Notifications" ("on the first failure, then stays quiet, then fires once on recovery"). The clause is not true of a run whose attention close fired `failed` and which is then cancelled, which is one of the two ways out of needs attention, nor of a run that a cancel ends during the notification of its finish close (HC6). Such a run is `cancelled`, `Health::of` gives it nothing, the next success finds a run before that was not failing and sends no `recovered`, and the next failure notifies again. Nothing of this task's build is wrong: cancel is 204. It is missing from section 14 and from A5 and A7. Resolved by a known limit here, and by the design of 204, which decides it for the person. One rule that the frozen cases of this task would survive: a cancelled run that holds a state of a `notify_failed` entry counts as failing.

**F4. Section 8 says that an entry is due when it has no state; section 6 says that an entry with the state `waiting` did not start.** Specification, section 8, "203", fifth bullet; section 6, row "After the `waiting` write of an entry"; `CLAUDE.md` ("Hooks run every time"). An entry that the daemon left between the write of CE4 and the start has a state and no attempt. By the bullet it is never started, and a hook is skipped. Resolved by "an entry is due when it has no attempt".

**F5. RC1 for an entry that is a default command of the space has no timeout to wait for.** Specification, section 6, row "After the `running` write of an entry"; D14, A14, K7. The rule of 200 for an open attempt without a process and without a result waits for the timeout, the grace and the log drain. For an entry of the workflow the timeout is in the workflow copy of the run. For a default command it is in no document of the run: `Invocation` holds no timeout, and the list is read from the `Spaces` of the daemon that runs (NL1), which after a restart with another configuration may have another command under the key, or none. Resolved by one sentence for 203: which time it waits for such an entry, and what it does with a key that names no command of today's list.

**F6. An attention close that is done and one that has not run can look the same, and deciding again costs a read of the history at every restart.** Specification, section 6 (no row after an attention close); section 8, "203"; `CLAUDE.md` ("After a restart the daemon reads only the active run markers, never the whole history"). For a workflow without `on_failure` whose notification did not fire, the two states are the same on disk. For the hooks that is harmless, since an entry with an attempt is not started again. For the notification it means that an adoption which "decides again from the history" makes one pass over the run folders of the workflow for every run that rests in needs attention, at every restart, and can send late a notification that was silenced when the run entered the status, if the cleanup removed the failing run before it in between. Resolved by two sentences for 203: when an entry of a notification list has a state in the run, that event has fired and no look-back is made; and whether a run that is found at rest in needs attention is decided again at all.

**F7. Two things are not said to 203.** Specification, section 8, "203"; CL6. (a) What a resume or a cancel does that arrives while an attention close runs: CL6 says that the engine does nothing else for the run, and D6 makes that window as long as the hook and the notification. (b) The reading "for a run that was in needs attention the state before is failing, without a look-back" reports a recovery twice when a later run of the workflow has already recovered while this one waited. Both are 203's to decide; the text should name them.

**F8. HC2 binds more than HC5 allows.** Specification HC2 ("from the cancel request on, no further entry starts") and HC5 (if a cancelled run runs `always`, those entries run before the write of `cancelled`). As worded, the binding rule forbids what the proposal leaves open. Resolved by "no further entry of the close that was under way". 204 weighs `always` for a cancelled run against the design rule that hooks run every time; the concept's example of `always` is a cleanup.

**F9. The cost of the look-back is not stated.** Specification D12, HS1 to HS4, section 14; `CLAUDE.md` (the lightness budget is the first criterion); 114, section 12 and A1. One look-back is one pass over the run folders of the workflow on a blocking thread, linear in their number (52 ms for 100 000 as 114 measured, and no retention by default), and about a dozen file operations in place; at the bound it is sixteen passes. It is paid at every close whose notification list is not empty, so with a default notification in the main file at every run end of every workflow. An idle daemon pays nothing and nothing is kept in memory, so the budget holds. Resolved by a limit in section 14 that says this. If the budget tests or use show it, the ways out are the one 114 names (the last status kept in memory) or one larger page after the first miss; both change HS1 and case 19.

**F10. K3 meets the concept's own example, and A3 does not say so.** Specification A3, K3; concept, "Notifications" ("another starts an agent that investigates the problem. The investigating agent may read and, possibly, rerun"). An agent that a notification command starts finds its run `running`, and with one run at a time a rerun that it asks for waits for, or is refused because of, the run whose close it is part of. The design has no free choice here: the finished state is the last write of a run, and after it the store answers `NotOwned` (110 D9 and its note for 201 and 202; 200 design review 1). Resolved by naming the example in A3, so that the person decides with it in view.

**F11. Case 31 moves only the clock of the engine.** `test-cases.md`, case 31; the frozen `tests/acceptance/tests/engine_retries_real/retries.rs` moves the clock of the wrappers first and then that of the engine. With the wrapper clock left at T0, every attempt of runs 2 to 4 is recorded with an `ended_at` one to three hours before its `started_at`. No assertion of the case reads those times, and no check was found in the contracts or on the write path of the store that refuses such an attempt, so nothing known fails the case; the states it leaves are not ones a daemon writes. Resolved by moving both clocks.

**F12. What a test could hold and no case does.** Specification 10.3; cases 32, 34, 39. CU1 and CU2 have a unit case only, although a target with a launcher of its own (F2) could make a wait fail. No case refuses a write inside an attention close, nor the second `running` write of an entry (CL7: "the entry that runs is awaited and the write of its end is tried once"). Reading case 39 ("awaits no sleep") can be a comparison: the clock holds no pending sleep while an entry of case 1 or case 8 runs. HS3 for an unlisted run can be seeded in the real `FileStore` as a run folder without a run state. None of these leaves a decision without a case: D1 to D19 each have one that fails when the decision is broken.

**F13. One entropy value, several commands.** Specification, section 9, NR3 and the shape `Notice::new(space, text, entropy)`; 117 (`IdTaken`: a new id from new randomness). A list of default commands needs one place after the other. The commands run one at a time and each place is removed first, so one id can serve, unless a removal failed. For the designer of 206.

**F14. The comment of `StepKey::Entry` still reads the other way.** `crates/pero-contracts/src/state/step_key.rs` ("the default of the space extended or replaced by the workflow"); specification D13, NL2; board row 025. The sentence can be read as the defaults first. D13, 220 D7 and case 16 fix the commands of the workflow first, so nothing here waits for 025; it should merge before 300, and its row no longer needs "before the design of 202".

## Rulings on the ten points

**1. The place of the attention close: D6 stands.** The close runs after the write of `needs_attention`, when no attempt of the run runs any more. Against the concept: "Entering this status fires the failure hook" names the cause and no moment, and hooks "run at the end"; a close at rest fits both, while a hook beside running steps fits the second less. Against the frozen cases: no workflow and no space file of `engine_core`, `engine_core_real`, `engine_retries` or `engine_retries_real` has a hook or a `notify` table (searched), so by CL8 they decide nothing for either place; 200 L1, L3 and L5 keep their wording, and the merged code writes the status once, right after the lost step, as case 12 expects. The sentence of 200, section 8, was a note for this task and is answered in section 13. The price, K2, is real: a long step beside the lost one delays the hook and the notification. It is before the person as A6 with the two other places as choices.

**2. The row `206-engine-notify-without-run`: confirmed.** The notification without a run has another store interface, keeps nothing, has no run, and is not on the way to 203. The shape of section 9 was compiled in the scratch copy: an `impl` block of its own whose store also is a `CommandStore`, with the frozen targets passing beside it. 222 depends on 206; its row names "200 or 202" in its text only, and that becomes 206. 300 needs no new dependency: it reaches 206 through 222, and 231, section 7, calls its own use of it a possibility. The wording is in "For the board".

**3. The second cut: not needed.** About 550 product lines with one subject, the close of a run, is the size of 201 and is readable in one session. A cut between hooks and notifications would go through the one sequence that 203 has to take up, and would hold 203 back. `207-engine-notify-runs` is not created.

**4. The fifth type parameter: compatible, and the frozen targets stand.** `HistoryStore` is a trait with `async fn`, used through a generic parameter, with no `Send` bound and no trait object: "Interfaces that wait" as written. It is rule 1 of 200, section 8, and finding 5 of 200 design review 1: a parameter after `G` with a default and `with_history`, no wider bound, no new trait method, `Engine::new` unchanged. Run, not only type-checked: against the designer's prototype, `engine_core` passes with 72 tests and `engine_retries` with 27, unchanged; `engine_core_real` and `engine_retries_real` build. What the close itself does to them is held by CL8 and case 45 once it is built.

**5. The state before from the run history: it holds.** The look-back is no read at a restart: it is made at the close of one run, for one workflow, and only when a notification list is not empty (NF3). It adds no state file and keeps nothing in memory. Its cost is F9; an idle daemon pays nothing. At the bound (K6, A9) a failure notifies and a recovery is not reported, which errs to the side of telling. Pruned runs (K5, A7): the next failure notifies again, and a recovery after every failing run was removed is lost; the run just before is almost never what a retention removes. Overlapping runs (K4, A8): a notification can come twice or be left out; only with more than one run at a time. These three are honest limits and are before the person. Two things to carry: F3, and F6 for the adoption of 203, which is where the rule about restarts could be touched.

**6. A run that reads `running` until its close ends: no state is left that cannot be told apart or closed.** Every state of section 6 can be taken up from the documents of the run: the verdict from the steps, the hook lists from the verdict, an entry from its attempts, the notification from the states of its entries or from the history. With 202 alone a daemon restarted in a hook does nothing, which is true of every run until 203 and 212; no binary is assembled before them. What is handed on agrees with the rows of 203, 204, 211 and 300 and contradicts none. It is not complete: F4, F5, F6 and F7 for 203, F3 and F8 for 204. F10 is the one consequence of A3 that the person should see first.

**7. The six names.** The concept names three values in words and gives none a name: the workflow name (`PERO_WORKFLOW`), the failed step (`PERO_FAILED_STEP`) and the path to the run folder (`PERO_RUN_DIR`). The design's own are `PERO_SPACE`, `PERO_EVENT` and `PERO_RUN_STATUS`. The concept says "hooks also receive"; the design gives all six to notification commands too, which the concept's example needs, since it uses one script for `failed` and `recovered`. All names are working names in the concept, and A1 puts them before the person. None collides with a variable of a step, with `PERO_VAR_…` or with `PERO_PARAM_…`. No secret reaches a place the concept forbids: a value is in `StepLaunch::env` and `StepLaunch::mask` only; `Invocation::env` is the map without secrets; a secret named like one of the six is refused as reserved before anything starts (case 6); the wrapper masks the log (case 30); and the run folder that `PERO_RUN_DIR` opens holds no secret value.

**8. Hooks run every time, and no hook has a space default.** No case lets the history silence a hook (NF7; cases 19 and 28). A hook does not run only where the run has not ended or cannot go on: a broken run (CL7), CU1, `always` in the attention close (it runs at the end of the resumed run), and a cancelled run, which is 204's (F8). A hook that cannot start is recorded as failed and the next one starts. The engine reads `Space::notify_failed()` and `Space::notify_recovered()` and nothing else of a space, and `Space` has no hook; a space-default hook cannot appear. The one way a hook could be skipped is the wording of F4, in a text for 203.

**9. The test cases.** Every decision has a case that fails when it is broken (the map is in "How this was checked"). Every "nothing follows" is either before a write that is made in place, or is followed by `end()`, which a wrong engine never answers, so the 32 turns of TK7 do not have to outlast a blocking thread. Cases 29 to 31 are safe: every command ends at once, the product sends no signal, each command has its own group through the wrapper, the engine awaits every wait before the run ends, the wrapper takes its time from the clock file of the sandbox and the engine from its `ManualClock`, and nothing sleeps. Open: F1, F2, F11, F12.

**10. What the design takes for granted: all of it is true of the merged code.** Checked in the code: `Hook`, `Notify`, `NotifyMode`, `Workflow::notify_mode`, `Workflow::hook_timeout` and `DEFAULT_GRACE`; the texts of `StepKey::Entry` and that a step id has no dot; `Space::notify_failed` and `notify_recovered` as slices of `Hook`, the space's own table or the main file's; `resolve_workdir`; `HistoryStore`, `RunQuery`, `RunPage` with public members and `ListRunsError::NotAFolder` with a public member; `CommandStore`; the wrapper's `StepStart` taking a `StepKey`; the order of the start sequence in `run.rs`, which the rows of case 6 follow; one write of `needs_attention` for several lost steps; `is_reserved`, which refuses `PATH` and every name that starts with `PERO_`. `RunError` is matched in no crate but `pero-engine`, so the new variant breaks no other build. The two exceptions are texts, not code: F2 and F14.

## For the board

Each text is one line and holds no bar character.

**New row.** Id `206-engine-notify-without-run`. Part: Run engine. Depends on: 202, 117. Text:

> Split from 202 by its design, confirmed by 202 design review 1. The default failed notification of a space for something that is no run: one method of `Engine`, in an `impl` block of its own whose store also is a `CommandStore` (117), with `base_environment`; nothing is kept, and there is no gate and no history. Its callers are the gate on reload (222) and the refused built-in definition at the start of the daemon (300; 231, section 7). Its input is section 9 of `tasks/202-engine-hooks-notify/spec.md`: NR1 to NR10 are fixed there; its designer settles the names, the signature, the name of the variable that carries the text, and whether the variables of a run are set to the empty text. It adds to the engine without wider bounds in the existing `impl` blocks and without new required trait methods, so the frozen stand-ins of 200, 201 and 202 stand (200 design review 1, finding 5; the shape was compiled beside the frozen targets in the reviewer's scratch copy). From 202 design review 1 (F13): its design says how every command of the list gets a place of its own from one entropy value.

**Row 222.** Depends on: add `206 (from step 2a on)`. In its text, "(200 or 202)" becomes:

> (206: section 9 of the 202 specification, NR1 to NR10; its design may start before 206 is merged)

**Row 300.** No new dependency: it reaches 206 through 222. In its text, "once 202 offers a notification without a run" becomes "once 206 offers a notification without a run". Add:

> From 202 design review 1: it builds the engine with `with_history` and the one `FileStore` of the daemon; without that call every failed run notifies and no recovery is reported (202 K9). It owes one end-to-end case in which two failing runs of one workflow notify once and the next success reports the recovery, so that an assembly without `with_history` cannot be green.

**Row 203.** Add:

> From 202 design review 1: sections 6 and 8 ("203") of the 202 specification are its input, read with these findings of that review. F4: an entry is due when it has no attempt; a state `waiting` without an attempt did not start. F5: the rule for an open attempt without process and result needs a time for an entry that is a default command of the space, whose timeout no document of the run holds, and a rule for a key that names no command of today's list. F6: when an entry of a notification list has a state the event has fired and no look-back is made; its design says whether a run found at rest in needs attention is decided again, so that a restart does not read the history for every such run. F7: what a resume or a cancel does that arrives while an attention close runs; and the reading "the state before is failing, without a look-back" for a resumed run, weighed against a later run that already recovered.

**Row 204.** Add:

> From 202 design review 1: HC1 to HC3 of the 202 specification (section 7) bind, HC2 read as "no further entry of the close that was under way" (F8); HC4 to HC6 are proposals. F3: its design decides, for the person, what a run says that notified `failed` and is then cancelled, out of needs attention or during its finish close; by NF2 of 202 it says nothing, so no `recovered` follows. It weighs `always` for a cancelled run against the design rule that hooks run every time.

**Row 211.** Add:

> From 202 design review 1: section 8 ("211") of the 202 specification. The gate is asked once for every start of a hook or notification command, with its `StepKey::Entry` and no pool, also in a run that needs attention; whether such a request takes a place of the global limit is decided here; the run permit is held through the close.

**Row 025.** The words "Before the design of 202" no longer hold: 202 fixes the order itself (D13, NL2, case 16). It stays a wording task, before 300 (F14).

**Not created:** `207-engine-notify-runs`.

**For the person,** beside the eight marked entries of `docs/open-questions.md`: F3 (a cancelled run that had notified) and F10 (the investigating agent of the concept's example inside a run that is not finished).

## For the next roles, on the word of this review

- **Acceptance test author.** Case 20 cannot end the entry of run 3 through the frozen support file taken in unchanged (F2): use a support file of the target's own, or a launcher stand-in of its own around `RecLauncher`. TK2 stands: only the two new folders change. The helpers of `engine_core_real/support.rs` that start or read (`Real::started`, `Real::run_to_its_end`, `stored_step`, `stored_result`, `log_texts`) build an engine without a history or a step key, so the new target has its own, from the public members of `Real`.
- **Code reviewer and integration tester.** Cases 45 and 47 are read with `main...HEAD` (F1).
- **Developer.** Nothing beyond the specification.

## How this was checked

Read in full: the four files of the commit; `docs/concept.md`; `CLAUDE.md`; the specifications of 200, 201 and 114, and design review 1 of 200; `crates/pero-engine/src/` (`run.rs`, `engine.rs`, `attempt.rs`, `pending.rs`, `environment.rs`, `lib.rs`); `crates/pero-state/src/history_store.rs`, `store.rs` and `command_store.rs`; the two frozen support files of `engine_core` and `engine_core_real`. Read in part: the workflow and state contracts; `crates/pero-config/src/spaces.rs`; the notes for 202 in 101 (section 10), 110 (D9, W8, section 12), 134 (section 10), 220 (D7, D8, section 13) and 012; sections 3, 5.3 and 7 of the specification of 231, on its branch; the rows of 025, 117, 200 to 205, 210 to 212, 222, 223, 231 and 300 on the board.

Cases 1 to 31 were worked through by hand against the merged run task and the frozen support: the order of events, the clock values, the documents, the rows of case 6 against the order of the start sequence (timeout, reserved name, lookup, output folder, secrets), and the query counts against the page rules of 114.

The decisions and their cases: D2: 1, 29. D3: 1, 2, 18, 27. D4: 3, 4, 24. D5: 1, 9. D6: 12, 14. D7: 12. D8: 1, 6, 8. D9: 1, 5, 21, 33. D10: 1, 2, 12, 13, 17, 29. D11: 15, 19, 28. D12: 19, 20, 25, 26, 27, 34. D13: 16, 21, 22. D14: 21, 23. D15: 32. D16: 8, 13. D17: 5, 23, 30. D18: 15, 42, 45.

Run, in a scratch copy of the designer's prototype (`target/dr1-202/tree`, copied from `target/design1-202/tree`: main e354354 with the fifth type parameter, `NoHistory` and the look-back; it differs from the worktree only under `crates/pero-engine/src`), with the build folder `target/dr1-202/build`:

| # | Command, in the scratch copy | Result |
| --- | --- | --- |
| 1 | `cargo test -p pero-acceptance --test engine_core --test engine_retries` | 72 passed and 27 passed |
| 2 | `cargo test -p pero-acceptance --test engine_core_real --test engine_retries_real --no-run` | Both executables are built |
| 3 | Command 1 again, after an `impl` block of its own was added to the engine of the copy, with the store bound `RunStore + WorkflowStore + CommandStore` and one method that calls `sweep_commands` | 72 passed and 27 passed |
| 4 | `cargo clean` | Removed 8161 files, 1.4 GiB |

In the worktree, reading only: `git diff --stat HEAD main` over the paths of cases 45 and 47 (F1); a search of the four frozen engine folders for `notify`, `on_success`, `on_failure` and `always:` (nothing found); `git status` and `git log`. 87 GiB of the disk were free before the build.

## Not verified

- The close was not built: no case of `test-cases.md` ran as a test. The rulings on cases 1 to 31 are from reading.
- The targets with a real wrapper were built and not run. No `pero` process was started.
- The query counts of cases 19, 22, 26 and 27 are the designer's measurement on the `FileStore` of main; they were reasoned, not measured again.
- Nothing ran on Linux. No ruling rests on a difference between the two systems.
- The designer's claim that every workflow text and space file of the cases is read by the readers of main (section 16) was not repeated.
- The trial merge of main d19ed58 into the branch was not repeated; the main session reports it clean.

## Left on disk

Not tracked; `target/` is ignored by git. It can only be removed with `rm`, so it stays for the person:

- `target/dr1-202/tree/`: the scratch copy, the size of the designer's (about 29 MB), with the probe block in `crates/pero-engine/src/engine.rs`.
- `target/dr1-202/test-frozen.txt`, `target/dr1-202/build-real.txt`, `target/dr1-202/test-frozen-probe.txt`: the output of the commands 1 to 3.

The build folder `target/dr1-202/build` was removed by `cargo clean`. The designer's folder `target/design1-202/` was read and not written. Nothing was changed in the tracked tree but this file.
