Verdict: approved

# Design review 2 of 204-engine-cancel

Reviewed at the head 24410e5 (“Design 204-engine-cancel, iteration 2”), which stands on the merge 759d998 of main at 1133b0d: `spec.md`, `test-cases.md`, `notes.md` and the section `## 204-engine-cancel` of `docs/open-questions.md`, first as the change since fbe44fc and then in full, against `docs/concept.md`, `CLAUDE.md`, the specifications of 200 to 203 and 205, the merged code of `crates/pero-engine` and `crates/pero-wrapper`, and the frozen support file and kits that the new cases build on. Main has moved since the design was written: 206 is merged as d379afc (finding N7).

No P0, P1 or P2 finding is open. The three blocking findings of design review 1 are closed, its thirteen P3 findings are closed, and this iteration leaves seven new P3 findings for the backlog. None of them keeps the acceptance test author or the developer from working; where one touches how a statement is read, the reading is given in “Notes for the later steps”.

## The findings of design review 1

**F1, P2: closed.** The design is written against main with 205. The block of `cancel` has all six type parameters and the bounds of the block of `adopt`, and the specification says why a block without `C` is a trap (4.3, D15, DC1). The cancel with a check is this task's own: 5.15 (XC1 to XC6) follows 205 CC1 to CC6 statement for statement, the cases 88 to 91 are in the target of this task on the scripted checker of the frozen check kit, and unit case 105 calls `cancel` on an engine on which every `with_…` method was called. Sections 2, 8, 12, 13 and 17 are rewritten, and the follow-up row is withdrawn (D16). Checked by running: an engine with the recording gate, the recording history of the hooks kit, the scripted checker and a launcher of the target's own builds and drives a run on the merged engine, with the frozen support file and the three frozen kits in one target (see “Verified”).

**F2, P2: closed.** One rule, in so many words, with its price (D17, HK11), a table of every entry state that a take-up with the request finds (HK12), what follows a death of the daemon between two writes (6.3), and cases that seed each cell of the table (92 to 95, with 100 and 103). My judgement of the rule is in the next section.

**F3, P2: closed.** Each of the five statements has a case: CA4 is unit case 106; the second sentence of MK3 is case 96; GU3 and GU4 for a run that rested are case 97; CA7 after `Err(Write)` for such a run is case 98, with RQ4 in form (a) and GU5 in form (b); the last sentence of AP4 is case 99; the last sentence of HK9 is case 100. That CA4 is a unit case is right: the run-state calls of the file store and of the recording store complete at their first poll, so no acceptance test can find a run while it is being taken up. Each of these cases needs at most one refused write at a time, which is what the recording store can hold, and its order is used up by the first write of that name, which the second halves of the cases 96, 98, 99 and 100 rest on. A refused write of the state of an entry is `RunError::WriteStepState` in the merged close, as case 100 expects.

**F4 to F16, P3: all closed.**

- F4: ST1 drops no request to `Gate::step_again`; ST2.2 holds whether or not the permit is there; HO1 counts an attempt that still waits for its permit; RS2 says that the request does not end the wait at `Gate::run_again`; KL12 and A14 name the limit; case 101 has the gate by hand. The merged watch looks before it sleeps, so the last step of case 101 needs no wait on the clock.
- F5: EN9, case 102, and the line of section 10 for 200 A6 and 201 RT4.
- F6: the head of ST2 (“at most once in a run task, by ST2 and HO4 together”) and HO4.
- F7: HK9 takes 202 CU1 for every entry that a cancelling run task started, HO4 is for a step, and 202 CU2 is not applied to an attention close that the cancel cut short; case 103. 202 HC3 is kept: `cancelled` is not written before the entry is settled.
- F8: the last sentences of EN4, KL14, A12, case 104, and the lines of section 10 for 013 B6 and 200 C5, C6, C7 and C8.
- F9: section 9, the test cases and the open questions carry the exact form (see “The frozen test of 203”).
- F10: the design took the rule of a step for the start of an entry (D18, HK2, TR2.4, TR5), so no command of a hook starts after the look; HO7, KL13 and A11 say what such an entry reads; case 57 has both forms. The workflow SET of form (a) has no `always`, so the events it expects are complete.
- F11: RQ5 and section 7 put the looks under the order of the writes; reading case 80 says so, and says why unit case 69 cannot show it.
- F12: the last sentence of CA8, and case 37 names it as what it rests on.
- F13: sections 7 and 14 give both lines of the manifest: under `[dependencies]` the features become `macros`, `rt` and `sync`, and the line under `[dev-dependencies]` stays `macros` and `rt`. What they say of main agrees with `crates/pero-engine/Cargo.toml` on the branch.
- F14: case 83 and case 108 are two commands, in that order (TC12).
- F15: the second form of case 28 (a `StopFn` that answers an error), unit cases 74 (`Take`, and the count of the store calls) and 76 (the log), “the workflow record was not read” in the cases 1, 38 and 46 through `record_reads()` of the frozen store, and reading case 107 for the branch of the downcast.
- F16: A1 and A2 say what each choice does, what it costs and which cases freeze the default.

## F2: the rule and its price

The rule: an entry of `always` is asked to stop only by the run task that started it, through its `StopFn`, when the request found it running (HK1). No run task asks one to stop through its process. A run task that takes a run up with the request watches an open one to its end and settles a lost one.

**It is free of contradiction with the concept.** The concept says that a step gets a termination signal on cancel, that hooks run every time, and that steps survive a restart of the daemon. Under assumption A1 an `always` command runs after the request on purpose, in the cancel close, so “a cancel stops every command that runs” cannot hold for `always` entries in any design that keeps A1. The rule decides the one situation in which the documents of a run cannot tell the two kinds of `always` entry apart, and decides it for the cleanup. The choice is with the person (A1, point 4, and choice (d)).

**It is free of contradiction with 200 to 203, with one statement changed in the open.** 200 C3 and 202 HC1 speak of a `StopFn`, and HK1 keeps both. 200 C7, 202 HC3 and 203 AC4 are kept: HO1 holds the run open until the entry has ended or is settled, and `cancelled` is the last write. 203 AC2 (a watched attempt is asked to stop through its process) is not applied to an entry of `always`, and section 10 lists that.

**It cannot leave a run that never ends.** The concept asks a timeout of every step, and a hook is one; the wrapper of a watched entry enforces the timeout on its own clock, whatever the daemon does, so the watch ends with a result at the timeout and the grace at the latest. A wrapper that is gone ends the watch with a loss. An entry that cannot be asked about is settled by the time rule (HO3). A daemon that restarts once more only watches once more. What can hold such a run without a bound is what could hold it before this iteration: a gate that does not answer (KL12) and a start sequence that hangs (KL4).

**The price.** Of the three `always` entries that HK11 lets run to their end, two cannot be avoided once the cleanup of a cancelled run is not to be cut short by a restart: the documents of a run do not say whether an open `always` entry belongs to the cancel close. The third can be avoided (finding N5); it is the price of a rule of one line, and it is named for the person.

## New findings

All P3. Each goes to the backlog.

**N1. P3. The look inside a start sequence, and the cancel close.** Spec: TR2.4 (“inside a start sequence, of a step or of an entry, once”), TR5 (“At TR2.4 with the request: the start ends there”), TR3 (“no start sequence begins”), HK4; `CLAUDE.md`, “Hooks run every time”. Every start sequence of the cancel close runs while the state holds the request, so TR5, read to the letter, ends the start of every `always` entry that HK4 runs. Before D18 the sentence could not be misread, because a cancelling run started no step. The cases 50, 53 to 56, 93, 94 and 100 pin what is meant. What resolves it: TR2.4 and TR5 are for a start sequence that began before the cancel turn; a start sequence of the cancel close is not ended for the request, and is the one exception of TR3.

**N2. P3. A request that is recorded while a run task that started without it waits at `Gate::run_again`.** Spec: TR2.1 (“at its start, before it asks for its place and before the take-up”), TR2.2 (“The wait at `Gate::run_again` is not among them”), RS2, RS3 (“a run task that starts with the request”), RQ6, D7; 203 TU2, TU3. A run that `adopt` took up without the request is driven while its run task waits at `Gate::run_again`, so a `cancel` then records the request (CA2). Read as one look at the start, TR2.1 lets that run task make the take-up of 203 in full: TU2 writes `needs_attention` into a state that holds the request, which RQ6 rules out, and TU3 marks `step_failed` after the request, which D7 rules out. Read as a second look before the take-up, no statement says which take-up follows, because RS3 speaks of a run task that starts with the request. It is P3 and not P2 because the window needs a gate that gives way in `run_again`, which `Unlimited` does not and which 203 asks no gate to do for long; because the run still ends cancelled (the first wait of the run task, or the last look of RQ5, finds the request, and HK2 starts no entry); and because the resolution changes no case. What resolves it: the run task looks once more when `Gate::run_again` has answered, while the order of the writes is held, and with the request it makes the take-up of RS3; and one case with the gate by hand: a run seeded `running` with a lost step and no request; `adopt`; `ask run` was seen; `cancel`; `run` is granted. Expected: no `run needs_attention` is written, no step is `step_failed`, and the run ends cancelled.

**N3. P3. Three sentences that iteration 2 added have no case.** Rule: the role file of the design reviewer, “the test cases cover every behaviour statement, including failures”. Each statement they belong to has cases, so no statement is untested as a whole.

- HK2, “An entry of `always` that is left so is due in the cancel close”: no case ends the start of an `always` entry before its open attempt in the run task that then runs it. Form (a) of case 57 has an entry of `on_success`, and case 93 has the seeded state. A third form of case 57: a workflow of the kit whose one `always` entry names a secret; `a` ends with code 0; the `fetch` of `always.0` is held; `cancel`; the fetch is released. Expected: one `always.0 waiting` in the whole list; then the entry is launched told `cancelled`, with the attempt number 1; after its end the run ends cancelled.
- HK9, “202 CU2 is not applied to an entry of an attention close that the cancel cut short”: case 103 has a finish close. A second form of case 55: the wait of `on_failure.0` ends with an error and no result. Expected: `on_failure.0 lost`; `end()` answers `Err(RunError::Unsettled { .. })`; `always.0` has no state; no `run cancelled`; the marker stays.
- GU2, “A state of an entry of `always` is passed over”: the cases 34, 46, 47 and 97 to 99 seed states of steps only. A form of case 47 (a): HOOKS; `a: success(5)`; `on_success.0: success(6)`; `always.0: open(P1)`; the workflow copy removed. Expected: `GivenUp`; no `request_stop`; `run cancelled`. The same seed with the request and `adopt` answers `Finished(Cancelled)` with no `request_stop`.

**N4. P3. The entries A3 and A4 for the person do not say what the tests freeze.** Spec: section 16 (“The full entries, with the choices, what each costs and what the acceptance tests freeze”); `docs/open-questions.md`, the entries of A3 and A4; `CLAUDE.md`, “Source of truth”. A1 and A2 name their cases; A3 does not. The cases 34, 46 to 48 and 97 to 99 are written for its choice (a), so (b) or (c) after they are frozen is a specification review of those cases. The entry also leaves out that an `always` command of a run that is given up is not asked to stop (GU2). A4 freezes nothing of its default, which is right and could be said: the cases 32 and 49 show what the engine can do, and both choices keep it.

**N5. P3. The third price of HK11 is a choice, not a necessity.** Spec: HK11 (“one that an adoption had found open before the request came, because a run task that watches it did not start it”), case 92 (c), section 10 (203 AC2); concept, “On cancel or timeout a step first gets a termination signal”. A run task that adopted a run without the request knows that an open `always` entry which it watches is no entry of a cancel close, and could ask it to stop at the request as 203 AC2 asks of every other watched attempt. The design does not, for one rule without a second condition. The case is named in A1, so nothing changes now. Should the person want fewer commands to outlive a cancel without taking choice (d), the narrower rule is “no stop through the process for an `always` entry that a take-up with the request found”; it changes case 92 (c) alone. A word in passing: HK11 speaks of an `always` entry that a run task started “in a finish or attention close”, and an attention close runs no `always` (202 CL4).

**N6. P3. The acceptance tests are likely to be larger than estimated.** Spec: section 12 (“about 2 600 of acceptance tests in two new targets”); `CLAUDE.md`, “A task fits one pull request that a reviewer can read in one session”. The frozen target `engine_adopt` of 203 has 117 tests in about 4 700 lines, of which its kit is about 1 300. By that measure the 80 in-process cases, many with several forms, a kit with a launcher and a provider of its own, and the three real cases come to 3 000 to 3 500 lines. It changes nothing of the answer on the size below.

**N7. P3. Main moved after the design: 206 is merged.** Spec: section 8 (“206 is not on main”), section 17 (“the nine frozen engine targets”), command case 84 (the list of the frozen targets); `CLAUDE.md`, “Merge” (the branch is updated with the latest main). The merge of 206 (d379afc) adds `notice.rs` and the frozen targets `engine_notice` and `engine_notice_real`; it changes no file that the frozen change of section 9 touches and not the manifest of the engine, and the task branch merges with it without a conflict (checked, see “Verified”). Section 8 holds as it was reasoned: 204 adds no member to `Engine` (DC1). What is left is that case 84 does not name the two targets of 206. What resolves it: the integration tester runs them with the frozen targets of case 84, the in-process one first.

## What iteration 2 broke, and what it left without a case

Nothing is broken. The nine new statements (EN9, HK11, HK12, XC1 to XC6) each have a case, and the statements that were changed (CA8, RQ5, TR2, TR5, ST1, ST2, EN4, HO1, HO4, HO7, HK2, HK9, RS2, RS3, GU2, GU5, AP4) agree with one another but for the wording of N1 and the gap of N2. What has no case is in N3. The twenty-one new cases were read against the statements and against the frozen files that they name:

- The names of the check kit that the cases 88 to 91 use exist and are public (`Scripted::new`, `Instruction::Hold`, `held`, `answer`, `requests`, `drops`, `limit_after`, the workflows CHK, CHKR, CHKPAR and CHK2). `CHECK_TIME_LIMIT` is ten seconds; no case moves the clock past the limit of a check that it holds, except the second form of case 90, which means to.
- The seeds of the cases 92 to 95 are states that `adopt` takes up: the check of 203 AD8 passes for each (run, see “Verified”). So a run with the request and such a seed is driven, not given up.
- The stop handle of an attempt whose wrapper has ended (XC6, case 91) is safe in the product: `pero_wrapper` gives up the process of a step when its wait has the answer, and a stop request after that sends nothing and answers `NotSent`.

## The size

It still fits one pull request. The product code is one concern of about 700 lines with 350 of unit tests, about half of what 203 brought to `crates/pero-engine` (about 2 000 lines), and the pull request of 203 (about 9 500 lines with its task folder) was reviewed and merged as one. The acceptance tests are the larger part (N6); they are written and frozen before development, so the code review reads the product code against them. No split. The cut for a code review that does not converge stays the part “a run that no run task drives”.

## The frozen test of 203

The ruling of design review 1 stands as given: the removal stands, and no other frozen test of 200 to 203 or of 205 changes its meaning. Section 9 of the specification, the paragraph “One frozen test changes” of `test-cases.md` and the entry “contracts and frozen tests” of `docs/open-questions.md` each carry its exact form: lines 457 to 485 removed, line 8 and lines 17 and 18 as the formatter writes them, and the five checks. Neither 205 nor 206 changed `tests/acceptance/tests/engine_adopt/adopting.rs`, so the line numbers hold on the branch as it stands and on main at d379afc. The change was applied once more, word for word, in a scratch copy of this head and checked (see “Verified”). The acceptance test author can act on section 9 as it is written.

## The entries for the person

- **A1:** tells what is needed: the five points of the default, the price of point 4, four choices, and the cases that each choice changes.
- **A2:** tells what is needed: the silent recovery, a second `failed` with no `recovered` between, the two choices, and that case 58 freezes the default.
- **A3:** tells the default, its price (200 C7 is not held, and steps can read `running`) and three choices. It lacks the cases that freeze it (N4).
- **A4:** tells the default and the two choices. Nothing of the default is frozen, because calling `cancel` for such a run is left to 212.

## The rows of the board

The verdict is `approved`, so the rows may go on the board. Each of the six stands as the designer wrote it. The text of a row is the paragraph that begins with the words `From 204 design 2:` in `tasks/204-engine-cancel/spec.md`, section 11, “What other tasks get”, in the line of that row. None of the six holds the character `|`, a quotation mark or a backtick.

- **208:** stands. `tasks/204-engine-cancel/spec.md`, section 11, the line **208**.
- **207:** stands. `tasks/204-engine-cancel/spec.md`, section 11, the line **207**.
- **211:** stands. `tasks/204-engine-cancel/spec.md`, section 11, the line **211**.
- **212:** stands. `tasks/204-engine-cancel/spec.md`, section 11, the line **212**.
- **304:** stands. `tasks/204-engine-cancel/spec.md`, section 11, the line **304**.
- **300:** stands. `tasks/204-engine-cancel/spec.md`, section 11, the line **300**.

No word is needed for the rows of 205 and 206, which are merged. No follow-up row is proposed, and none is needed.

## Notes for the later steps

**For the acceptance test author.**

- Run `cargo test -p pero-acceptance --test ops_wire_prune case_67` alone before the first run of the acceptance crate on the tree.
- The frozen change of section 9 can be checked in step 2a, before any code of this task: after it `cargo fmt --all -- --check` passes, and `engine_adopt` builds without a warning and passes 116 tests against the merged engine. The two new targets cannot build until the developer has the interface, so every other target is run by its name with `--test`.
- No case of `engine_cancel` may reach the bodies of `StepLauncher::is_alive` and `StepLauncher::request_stop` in the trait: the launcher of the kit answers both from its script (TC3.2, TC3.3). The processes P1, P2 and Q are made up.
- In `engine_cancel_real` a step state names only the process of a wrapper that the test itself started through the launcher of the sandbox and still holds (TX2, case 66). No made-up process is seeded there, and no case of a run that is given up is written there, because GU2 asks every named process to stop through the real launcher.
- The recording store holds one order to refuse a write, and the first write of that name uses it up.
- `Fixture::end_without` and the ends of the frozen kits that go through it end an attempt of the run `RID` alone, and the wait of the recording launcher always answers the exit status 0. So the end of the kit (TC3.4) is the kit's own; for the second run of case 58 it names the run.
- The engines and the launchers of the frozen kits are used in no case (TC2): their stop fails the fixture when it is dropped. Their fixtures, histories, seeding and scripted checker are used, on an engine that the kit of this target builds.
- “The engine has looked” is `wait_for_pending(1)`, which is true as soon as one sleep is pending. A case with more than one watch or settle names how many sleeps it waits for.
- A held check runs out ten seconds of the clock after its call. Only the second form of case 90 lets it.
- The cases 20, 24 (second form) and 37 await nothing between the answer of `cancel` and the next action.
- The three forms of N3 rest on approved statements. They may be added as further forms of the cases 57, 55 and 47 and are then listed in `notes.md`; leaving them out does not hold up step 2a.

**For the developer.**

- Main holds 206 now. The branch merges with it without a conflict, and a tree that holds it has two more frozen engine targets to run, `engine_notice` and `engine_notice_real`.
- Every run of the engine tests is under a time limit. The order is `cargo test -p pero-engine --lib`, then the in-process engine targets, then, only when those are green on that tree, the targets with real wrappers in a command of their own, under ten minutes at least and never interrupted; afterwards no `pero wrapper` process is left.
- The prototype of the designer is a probe, not a base. It differs from the specification where section 17 says: it launches an entry whose first state is written (against HK2), settles every lost step (against HO2), asks for steps and waits for retries in a take-up with the request (against RS3), and has no EN8, no EN9, no AP4 and no look under the order of the writes.
- N1: TR2.4 and TR5 are for a start sequence that began before the cancel turn. The cancel close launches its entries.
- N2: RQ6 and D7 hold in every case. A look when `Gate::run_again` has answered, before the first write of the take-up, is what keeps them, and it contradicts no case.
- The stop handle of an attempt is kept until the end of the attempt is recorded, and may be called after its wait has answered (XC6).
- Statements that only a unit test can see: CA4 (case 106), RQ3 with a store that gives way (68), the last look against a `cancel` (69), the tie of QR1 (70), `NotActive`, `Take` and the count of the store calls (74), the lines of the log (76).

**For the code reviewer.**

- The reading cases 77 to 82 and 107, case 80 first: the looks of RQ5 and of TR2.1 are made while the order of the writes is held, and nothing but the store is awaited while it is held.
- For a driven run `cancel` awaits the order and one write, and nothing else (CA8). Case 37 fails otherwise, and only through the order of two tasks.
- No path calls `StepLauncher::request_stop` for a key of `always`: not the turn, not HO4, not the give-up of `cancel`, not the give-up of `adopt` (HK11, GU2). No case shows the two give-ups (N3).
- No branch of a `tokio::select!` drops the future of a check or of an end sequence (XC2, TR4).
- The statements that no run has shown (specification, section 17) deserve the closest reading: HK2 as D18 has it, EN8, EN9, RS3, HO2, HO4, the tie of QR1, AP4, the give-up of a run that rested.
- Nothing of this design has run on Linux. The first Linux run is the check on GitHub; the frozen case 20 of `wrapper_run` accepts both outcomes of a stop right after a launch, and EN4 is built for both.

**For the integration tester.** Case 83, then case 108 in a second command, then 84 to 87; with the frozen targets of case 84 also `engine_notice`, and `engine_notice_real` with the real ones (N7). The frozen change is checked as case 84 says.

## Verified

**By running**, in a scratch copy of the head 24410e5 under `target/dr2-204/` with a build folder of its own, on macOS, with `--locked --offline` and under a time limit:

- The frozen change of section 9, applied word for word: `git diff --no-index --numstat` against the committed file gives 3 added and 32 removed lines; `cargo fmt --all -- --check` passes; `engine_adopt` builds without a warning and passes 116 tests, none of them case 7.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: passed.
- A probe target of three tests against the merged engine, with the frozen support file and the three frozen kits (`engine_check`, `engine_hooks`, `engine_adopt`) taken in with `#[path]` and a launcher of its own around the recording launcher. All three passed. (1) An engine on the fixture of the hooks kit with that launcher, the recording gate, the recording history and the scripted checker, so with none of its six type parameters at its default, drives CHKPAR: while the check is held `a` is not written, the answer `Passed` writes `a success`, the run ends `success`, one check was asked and none dropped, and the history got no query. (2) A run seeded through the adopt kit with `always.0` open is adopted by an engine with that launcher, is watched with nothing written, and ends when the result is written, with no launch. (3) The seeds of the cases 92 (b), 93, 94 and 95 (a), (b) and (d), without the request, each answer `Driven` at `adopt`.

With git alone, in the worktree: `git merge-tree --write-tree` of the head and main at d379afc answers a tree and no conflict; `git diff --stat 1133b0d d379afc` shows that 206 changed no file under `tests/acceptance/tests/engine_adopt/` and not `crates/pero-engine/Cargo.toml`; the sizes of 203 are from `git diff --stat` of its merge.

**By reading:** the whole design and its change since review 1; `notes.md`; the entries of the open questions; the statements of 200 (C1 to C11), 202 (HC, CU, CL, CE), 203 (AC, AD, TU, WA, CT) and 205 (CK, CC) that the design cites; the concept on timeouts, stopping and hooks; `run.rs` (the main wait, the take-up, the end sequence with the check), `run/close.rs` for the two errors, `watch.rs`, and `launcher.rs` of the wrapper for the stop handle; the manifest of the engine; the frozen support file of `engine_core` (the recording store, launcher and fixture), the check kit where the cases use it, and the outlines of the hooks kit and the adopt kit; the probe target of the designer and the logs of its last two runs, which show what `notes.md` says: twelve cases passed, the frozen in-process engine targets passed, and `engine_adopt` failed in case 7 alone.

**By nobody:** anything of this design on Linux, and which outcome of EN4 Linux takes; the three cases with a real wrapper (64 to 66); the statements that the prototype does not build (specification, section 17) and the cases that rest on them (93, 94, 96 to 104, and the forms of 92 and 95 beyond the two of the designer's probe), which this review checked by reading alone; that `cancel` of a driven run completes without giving way in the product code; the sentence of the row of 300 on an ignored termination signal; the sizes of section 12; a build of anything of this task on a tree that holds 206. This review did not run the prototype of the designer, `cargo clippy`, the targets with real wrappers or `scripts/check.sh`.

## Left on disk, slips, refused commands

- Left under `target/dr2-204/` of the task worktree, which git ignores: `copy/` (the scratch copy, with the frozen change applied in `tests/acceptance/tests/engine_adopt/adopting.rs` and the probe `tests/acceptance/tests/dr2_probe/main.rs`), `tree.tar`, `design.diff`, `build-1.log`, `run-case67.log` and `run-inprocess.log`. The build folder was cleared with `cargo clean` (1.4 GiB) and is gone. What review 1 left under `target/dr1-204/` is still there. All of it can only be removed with `rm`, so it stays. `git merge-tree --write-tree` wrote the unreferenced objects of one merged tree into the object store of the repository and changed no reference and no file of a worktree.
- `~/.pero` did not exist at the start and does not exist at the end. No test with a real wrapper was run, and no container was started.
- No command was refused. What a reader may count as slips: the scratch of the designer under `target/design2-204/` was read (its probe target and two logs) and not written; the role file of the acceptance test author was read to word the notes; searches were made with `grep` in the shell and some printed more than was needed; the worktrees of 205 and 206 were not read in this iteration, so what is said of 206 rests on its specification as read in iteration 1 and on the list of files that its merge changed.

## Ruling on the acceptance tests of step 2a

Ruling: changes requested

Ruled on: the acceptance tests of step 2a at the branch head 473e9b8, which are the fifteen files of `tests/acceptance/tests/engine_cancel/` (105 tests for the cases 1 to 63 and 88 to 104) and the two files of `tests/acceptance/tests/engine_cancel_real/` (3 tests for the cases 64 to 66), 4 711 lines together; the change of the frozen file `tests/acceptance/tests/engine_adopt/adopting.rs`; and the section “Acceptance tests” of `notes.md`. The verdict of this review stands and the first line of this file does not change.

The tests assert nothing that the approved specification does not give. Every test has the start, the action and the expectations of its case, and no line that is there has to change. The change asked is four further tests in the in-process target, for three of the twelve faults that survived the author's seeding. Each is an instance of statements that are already approved and is built from what the kit already has. All four ran here against the author's stand-in: they pass, and each fails when its fault is put in. Nothing is removed. I need not see the result again; section 4 says what the main session checks.

### 1. The entries of the author's list

Every entry of the parts A to F follows from the approved specification and stands, and so do the deviation and the two late assertions. The rows follow the order of the list in `notes.md`; a row is named by the letter of its part and its place in it.

**Part A, the kit.**

| # | Entry | Given by | Ruling |
| --- | --- | --- | --- |
| A1 | Every engine has the gate `Unlimited`, `NoHistory` and `NoChecker` unless its case names another | The fixture of `engine_cancel` in `test-cases.md`; TC2a; TC10 | Stands |
| A2 | A clock that counts; “no sleep was made” is no call of `sleep_until` in the whole test (17, 22, 30, 55) | TM2. In none of the four does a conforming engine wait for a retry, watch an attempt or settle a loss at any moment of the test: EN5 and HO2 (17, 22, 55), RS3 (30) | Stands |
| A3 | The deviation: `is_alive` of the kit answers alive or gone and does not offer “unknown”, which TC3.3 names | See under the table | Stands |
| A4 | The answers that a case does not spell: the wait status of a signal, `WaitError::Wait`, `StartError::Spawn`, `StopError::Refused` | TC3.4; TC8; the words of case 28 | Stands |
| A5 | The merged list | TC4 | Stands |
| A6 | “The launch of `x`” is the second `x running` write; “after `run running`” is after the write that records the request | 200 (“launched”), as every engine target reads it; RQ1: the write that records the request changes nothing else, so it is a second `run running` | Stands |
| A7 | CANCELLED, STOPPED, EARLY and WAITING are compared whole | The fixture defines each as a whole document; EN2, EN4 (no `exit_code`, no `signal`, no `log_stop`), MK1, HO7 | Stands |
| A8 | “The run ends cancelled”: `end()`, the last write, the stored state, `active_runs`, no pending sleep; `drop run` only where the case lists it | HO5, HO6; HO1: nothing is watched or left to settle when the last write is made | Stands |
| A9 | A case that only lists the event `run cancelled` asserts `end()` = `Ok(Cancelled)` and nothing else of A8 | HO6 | Stands |
| A10 | “Seeded as another case” is its documents, not its gate | The words of the cases 46 to 48 and 63 | Stands |

**The deviation (A3) stands.** TC3.3 says what the kit offers to the cases. No case of this task says “P is unknown”: the word stands only in the paragraph of the fixture. A look that cannot ask is reached through an attempt without a process, in the cases 25 and 40 for the settle of HO3 and in case 27 for the watch of 203. A part of a kit that no test calls asserts nothing, so nothing is lost. A later case that needs the answer adds it to the kit, and that is a reviewed change of a frozen file like any other.

**Part B, times that a case leaves open.**

| # | Entry | Given by | Ruling |
| --- | --- | --- | --- |
| B1 | A `cancel` or an `adopt` without a time is made without moving the clock, and the request holds the time that the clock shows (27, 28, 41, 59; 4 to 8 and 47 assert no time; 49) | RQ1 | Stands |
| B2 | The wait of `a` in 25 ends at the time of its `cancel` | The case gives no time; nothing that it expects depends on one | Stands |
| B3 | The result of a watched attempt that was asked to stop, where the case gives no time (29, 61, 95 (c), 101) | TC8; the time is the author's to choose and is read back only from the result that the test wrote | Stands |
| B4 | The ends of the cases 43, 51, 52, 54 to 58, 60, 61, 95 and 103 | The same: each is a time that its case leaves open, and no expected value depends on the choice except `ended_at` of what the test itself ended (HO5) | Stands |
| B5 | 62: “moved by one hour” is T0 + 20 s + 3600 s | The words of the case | Stands |

**Part C, awaits that a case does not name.**

| # | Entry | Given by | Ruling |
| --- | --- | --- | --- |
| C1 | 2 and 42: events of the first request and 32 turns before the second call | TC7, TC9; CA2 and RQ2 are what the second call then shows | Stands |
| C2 | 13, 26, 39, 44: an event that the case expects, awaited before the next action | TC7 | Stands |
| C3 | 55, 61, 104: `b success`, `stop on_failure.0` and `request_stop P…` awaited before the next action | TC7 | Stands |
| C4 | 20, 24 (second form) and 37: nothing is awaited between the answer of `cancel` and the next action | The words of the three cases; the last sentence of CA8 for 37; the note of this review for the author | Stands |

**Part D, assertions beyond the words.**

| # | Entry | Given by | Ruling |
| --- | --- | --- | --- |
| D1 | 2, 42, 52: the events are compared at once and after 32 turns, with the records of the kit | RQ2, CA2, HK6; TC4, TC9 | Stands |
| D2 | 9: “no `stop a`” is read at the end of the test | RQ4 | Stands |
| D3 | 13: the three names after `run running` in the order of the case, the rest of the list not | The words of the case; EN2 | Stands |
| D4 | 21: `b` before the `cancel`, and unchanged with one `b not_run` after it | The start of the case; MK2, EN6 | Stands |
| D5 | 24, first form: the writes after `a lost` are exactly `run cancelled` | HO3 (“Nothing is written for it”), HO5 | Stands |
| D6 | 28: no `run cancelled` while the run stays open; in the second form the merged list is exactly `run running`, `stop a` | HO1; ST3, RQ2 | Stands |
| D7 | 34: `ended_at` and the requests of the one `run cancelled` write; no question to the launcher at all | GU3, GU6; CA8 | Stands |
| D8 | 35 (a): the records are exactly `request_stop P1`, the events exactly the two marks and `run cancelled`, and `a` equals its seeded state | ST2.3, MK1, MK2 | Stands |
| D9 | 36, 59, 38, 97, 46, 49: the write that records the request is the state before it with the request added | RQ1 | Stands |
| D10 | 43: one `ask run` before the call and two after | RS2; TC10 | Stands |
| D11 | 44: the stops are `stop a`, `stop b` in that order; the number of writes of `c` does not change | ST2 (“in the order of the workflow file”); MK3 | Stands; see 2.5 for what the second half can show |
| D12 | 47: `run cancelled` is written once; in the forms of N3 the kit recorded nothing, or no `request_stop` | GU2, GU3; AP4 | Stands |
| D13 | 50, 53: the events are exactly the four of `always.0` | HO1, HK3, HK4 | Stands |
| D14 | 55, first form: no `request_stop` was recorded at all (the first late assertion) | See under the table | Stands |
| D15 | 58: the wait ends with the exit status 0; launches and queries as before the call; of the second run only that `notify_recovered.0` has no state | The words of the case; HK7, HK8 | Stands |
| D16 | 62: the merged list is compared, so a late stop fails the test | HO6 | Stands |
| D17 | 92 (a): the merged list is empty before the result is written | HK11 | Stands |
| D18 | 96: `c` has no write before the second `cancel`; the writes after it are the two marks and `run cancelled` | MK3, RS5 | Stands |
| D19 | 97: the writes of step states and the questions are as before the call | GU3, GU6 | Stands |
| D20 | 98 (b): the last two events are `run cancelled`, `drop run`, and there is one `drop run` | GU3, GU5 | Stands |
| D21 | 99: the records as whole lists, once after the first call and twice after the second | GU2 (“in the order of the answer”), GU5 | Stands |
| D22 | 100: from the second `cancel` to the launch of `always.0` the events are the four of `always.0` | RQ2, HK12 | Stands |
| D23 | 101: the order between `ask a` and `request_stop P1` is not asserted; after the second `grant` the events are exactly `a failed`, `drop a`, `run cancelled`, `drop run` | RS3 (the turn does not wait for `Gate::step_again`); HO1, HO5, HO6, EN7 | Stands |
| D24 | 103: `on_success.0` equals its whole state before the second `cancel` | HO3 | Stands |
| D25 | An event that a statement lets happen once is asserted to be there exactly once | 200 E3, E4; HK2 | Stands |
| D26 | “Never launched”, “not launched” and “not launched again”, on the launches of the fixture or on a list without `start k` | TR3, TR5, EN5, HK7, HK10, as each case says | Stands |

**The first late assertion (D14) stands.** ST2.3 asks the process of a lost attempt to stop “unless this run task knows that the wrapper of that attempt has ended”, and HO2 says that it knows that for a loss which it recorded itself after a wait that answered `Ok`. In case 55 the wait of `a` ends with the exit status 0 and no result, so `a` is such a loss, and the one stop of the case is the `StopFn` of `on_failure.0`. The case itself says that `is_alive` was not asked for `a`; no `request_stop` is the other half of the same statement.

**Part E, the target with real wrappers.**

| # | Entry | Given by | Ruling |
| --- | --- | --- | --- |
| E1 | `by` is the made-up user `carol` | The case names no caller | Stands |
| E2 | 64: the requests of the stored run state equal the one request `{kind: cancel, by: carol, at: T0}` (the second late assertion); the signal of the attempt is that of the stored result | See under the table | Stands |
| E3 | 65: the answer of `cancel` is `Ok(Requested(_))` | CA2 | Stands |
| E4 | 66: the start of the frozen case 47 of `engine_adopt_real`, written again from the public functions of its kit, with the two waits for a pending sleep of the engine clock | TX2, TX6; the words of the case (“as the frozen case 47”) | Stands |
| E5 | `Real::started` is not used; the tests keep the engine that they start the run on | CA1, CA9: `cancel` finds a run in the list of the engine that drives it, or of a clone of it | Stands |

**The second late assertion (E2) stands.** Case 64 says “with one request”, and RQ1 gives its kind, its `by` and its `at`, with the clock of the engine at T0 as section J of `test-cases.md` says. The frozen `Real::start` of `tests/acceptance/tests/engine_core_real/support.rs` starts the run as the user `alice`, so a request that names the starter fails the comparison. That it catches the fault 05 is read, not run, by the rule that no fault is put against a target with real wrappers.

**Part F stands.** I read the seventeen files in full, each test against the text of its case, and found no case that is written otherwise than its text and no assertion beyond those of the parts A to E.

**The change of the frozen file of 203** is the one of the ruling of design review 1: `git diff origin/main -- tests/acceptance/tests/engine_adopt/adopting.rs` shows line 8 and the lines 17 and 18 as section 9 of the specification gives them and the test of case 7 with its section comment removed, 3 lines added and 32 removed, and nothing else.

**Not ruled:** the eight readings that the author's stand-in took. They are no part of the tests, and the developer does not see the stand-in.

### 2. The twelve faults that survived

Three get further tests in the frozen set now (2.1 to 2.3), two go to the developer as unit tests, and seven need nothing. A further form is worth its place in the frozen set when the fault does harm that a user sees, when it is an easy one to make, and when the form follows from a statement word for word; the three below are those. All four tests are in-process. They use no signal and no real process, and no wait status but the exit status 0, which the frozen kits build the same way, so they add nothing to what the first Linux run has to show.

This ruling is the specification review of the four forms, and the designer need not write them into `test-cases.md` first.

**2.1. Fault 49 (EN5, a lost step is not started again): a further form of case 17, now.**

> 17, third form. Start: SAFE; `a` is launched; `cancel` at T0 + 10 s; the turn was made; at T0 + 20 s the wait of `a` ends with the exit status 0 and no result. Expected: all that case 17 expects (`a` is `lost`, its attempt has the reason `lost` and the detail `DETAIL_NO_RESULT`; no run state `needs_attention` was written; the questions of Q are 0 and no sleep was made; the run ends cancelled at T0 + 20 s); `a waiting_for_retry` was not written; `a` was launched once; `b` is CANCELLED. Checks EN5, EN3, HO2, MK1, HO7.

The test is `case_17_a_step_that_is_safe_to_restart_is_not_started_again` in `steps.rs`, after the two tests of case 17, through the function `a_wrapper_that_ended_without_a_result` that is there.

Why now. In the merged engine (`crates/pero-engine/src/run.rs`) the restart of a lost step has two places: the question to `is_alive` for a loss after a wait that failed, and the decision after the loss is recorded. Case 23 ends its wait with an error, so an engine that only keeps `is_alive` from being asked, as EN5 says in so many words, passes it with the second place untouched; the cases 17 and 22 have steps that are not safe to restart. With the fault the stand-in wrote `a waiting_for_retry` and then ended the run as `cancelled`: a cancelled run with a step that waits for a retry for ever, against HO7. An engine without the look at the start would run the command again after the cancel.

**2.2. Fault 20 (GU2, an error of one stop request): a further form of case 47, now.**

> 47, a further form. Seeded as case 47 (a): PAR; run `running`; `a: open(P1)`; `c: lost(5, P2)`; the workflow copy of the run removed. `request_stop` of P1 answers an error. Action: `cancel`. Expected: `GivenUp`; the records are `request_stop P1`, `request_stop P2`; `run cancelled` is written once. Checks GU2, GU3, GU4.

The test is `case_47_a_stop_request_that_answers_an_error_does_not_end_the_others` in `undriven.rs`, after `case_47_given_up_for_its_workflow_copy`: the body of that test with `fail_request` of the launcher for P1 before the call of `a_seeded_run_is_given_up`.

Why now. GU2 asks “every step state” and says of an error only that it is logged. A run that is given up leaves the list with its one write, and after it `cancel` answers `Finished` and `adopt` answers `NotActive`, so a stop request that was not made is never made: the command runs on to its timeout with nothing of Pero watching it.

**2.3. Fault 64 (RQ6 and D7 while the run task waits at `Gate::run_again`, finding N2): two further forms of case 101, now.**

> 101, second form. Seeded: FAILB; run `running`, no request; `a: failed(5)`; `c: success(5)`. The gate by hand. Action: `adopt` at T0 + 8 s; `ask run` was seen; `cancel` at T0 + 10 s; then `run` is granted. Expected: `adopt` answers `Driven` and `cancel` answers `Ok(Requested(_))`; the run ends cancelled with the requests `[REQ(10)]`; no run state `needs_attention` was written; nothing was launched; `b` and `d` are CANCELLED, so `b` is not `step_failed`.
>
> 101, third form. Seeded: CHAIN; run `running`, no request; `a: lost(5, P1)`; P1 is gone. The gate by hand. The same action. Expected: the same answers; the run ends cancelled with the requests `[REQ(10)]`; no run state `needs_attention` was written; nothing was launched; `a` stays `lost`; `b` and `c` are CANCELLED.
>
> Both check RQ6, D7, MK1, TR3, HO3, HO5 to HO7, CA2, RS2.

The tests are `case_101_a_request_before_the_take_up_of_a_run_with_a_failed_step` and `case_101_a_request_before_the_take_up_of_a_run_with_a_lost_step` in `gate.rs`, after the test of case 101, with one function for what they share.

They do not decide how N2 is resolved. RQ6 and D7 hold in every case as the specification stands; N2 is the finding that the letter of TR2.1 lets a run task break them in this one window. Every expectation above is given by RQ6, D7 and the statements named, whichever way an engine keeps them. The forms assert nothing about requests to the gate for steps and nothing about `request_stop`.

Why two forms, and a correction of N2. The case as finding N2 gives it, with the lost step, is the third form. It ran here and does not fail for the author's fault 64: the stand-in looks at the requests once more before it writes `needs_attention`, so with the look after `Gate::run_again` taken away it still writes nothing wrong there. What its take-up then gets wrong is the mark `step_failed`, and that needs a failed step whose dependents are not marked: the second form, which is the seed of case 33 without the request. The third form fails for an engine that has neither look (the faults 64 and 43 together). So the second form holds D7 and the third holds RQ6, and the case of N2 alone would not have caught what it was written for.

**2.4. Fault 05 (RQ1, `by`): a unit test of the developer.** The frozen tests catch it in case 64 (row E2 above), in the target that runs last. The unit test brings it to the tests that run first: `cancel` called by another user than the one who started the run, and the recorded request names the caller. One assertion in a unit test that calls `cancel` is enough.

**2.5. Fault 34 (MK3, first sentence, a broken run makes no mark): a unit test of the developer.** The author is right that case 44 cannot show it: PAR has no step that waits, so an engine that holds `c` as running after the refused write has nothing to mark. The harm is small: the marks would be written once, in a run whose store had refused a write, and the `cancel` that takes the run up afterwards ends it the same way. A frozen form needs a start whose order of writes no case gives. The unit tests of the crate already break a run with a store that refuses a write. The test: four steps, `a`, `b` that needs `a`, `c`, and `d` that needs `c`; the store refuses the first write of the start of `c`; `a` runs; `cancel`. Expected: the `StopFn` of `a` is called once, and no state of `b` and none of `d` is written before the run task ends with `RunError::WriteStepState`. The code reviewer looks for the test. The test of case 44 stays as it is: its other expectations hold RS5.

**2.6. Nothing further for the other seven.**

| Fault | Statement | Ruling | Why |
| --- | --- | --- | --- |
| 18, 19 | GU2: only an open or a lost last attempt is asked to stop | Nothing | Harmless: the stop request of the product compares the process id and the start time and sends nothing to a wrapper that is gone (`crates/pero-wrapper/src/adopted.rs`), and the states of a run that is given up are not written. The code reviewer reads the condition |
| 29 | QR1, the tie | Nothing | Unit case 70 holds it, and no acceptance case can make the tie |
| 32 | ST2: the steps before the entries | Nothing | Two stop requests to two processes do not act on one another, so the order between a step and an entry has no effect that a user sees. The order among steps is held by case 44. The code reviewer reads the order |
| 43 | RQ5, RQ6, TR2.1: the looks before a write | Nothing | The unit cases 69 and 70 and reading case 80 hold it, and no store of the harness gives way. The third form of case 101 fails when this look and the one of N2 are both missing |
| 47 | EN5: `is_alive` is not asked for the restart decision | Nothing | One more question changes nothing that is written or started. What it could lead to, a restart, is held by case 23 and by the new form of case 17. The code reviewer reads it |
| 56 | HK2, HK3: the close that the cancel cut ends there | Nothing | With the fault one request to the gate is made and dropped and the history is asked once; no entry starts and nothing is notified. Case 54 holds that `always.1` runs told `cancelled`, and the cases 51 and 55 hold that the history is not asked, for a cancel while a step runs and for an attention close. The code reviewer reads HK3 for a finish close |

Three notes of the author need nothing either. Case 4 has the two forms that its text gives; a third for a run that ended `failed` is not asked. A form of case 56 with the permit and the `cancel` in one turn would pin whether such an entry is left without a state or with its first state, and a cancelled run may hold either (HO7). The six changes that the author tried and did not count break no statement.

### 3. The coverage, and the wait status of a signal

**The 105 and 3 tests cover the 83 acceptance cases.** Every case from 1 to 63 and from 88 to 104 has a test, and every form that a case names has a test of its own: 80 cases, 25 further tests for the forms of the cases 4, 15, 17, 24, 28, 32, 34, 35, 47, 55, 57, 60, 89, 90, 92, 95 and 98, four of them the forms of finding N3 as this review gives them (HK2 in case 57, HK9 in case 55, GU2 in case 47 by `cancel` and by `adopt`). The cases 64 to 66 have one test each. The numbers by file are those of `notes.md`. The other 25 cases of `test-cases.md` (12 unit, 7 reading, 6 command) belong to the developer, the code reviewer and the integration tester. With this ruling the in-process target has 109 tests.

**The wait status built with `ExitStatusExt::from_raw` is no risk to settle before the freeze. It can wait for the integration step.**

- On Linux as on macOS a wait status whose low seven bits hold a signal number, and nothing else, is the status of a process that this signal ended; `ExitStatus::signal()` of the standard library reads exactly that. The kit passes the number of the signal as the raw status.
- Merged code does the same and is green in the required Linux check: the unit tests of `crates/pero-wrapper/src/tests/sequence.rs` build `ExitStatus::from_raw(signal)` and assert that the product, which asks `ExitStatus::signal()`, records `Exit::Signaled { signal: 15 }`.
- Only two tests depend on the reading: `case_16_a_start_sequence_after_its_open_attempt` and `case_57_an_entry_after_its_open_attempt`, which expect EARLY after a wait that the signal 15 ended. Case 17 (b) expects `lost` whichever way the status reads. Were the reading different on Linux, the first Linux run would fail exactly these two, with a cause in the kit and not in the engine.

Nothing of these targets has run on Linux. That stays true at the freeze and is for the integration tester to close.

### 4. The changes, and the freeze

**The changes asked of the acceptance test author.** Exactly these, and nothing else under `tests/acceptance/`:

1. `tests/acceptance/tests/engine_cancel/steps.rs`: the test of 2.1, added after `case_17_a_wrapper_that_the_signal_9_ended_with_no_result`.
2. `tests/acceptance/tests/engine_cancel/undriven.rs`: the test of 2.2, added after `case_47_given_up_for_its_workflow_copy`.
3. `tests/acceptance/tests/engine_cancel/gate.rs`: the function and the two tests of 2.3, added after `case_101_the_permits_of_a_take_up_by_hand`.
4. `tasks/204-engine-cancel/notes.md`, the section “Acceptance tests”: the four tests in the table of the tests (109 tests: `steps.rs` 19, `undriven.rs` 11, `gate.rs` 6); the four named under the assertions beyond the words of the cases, with this ruling as their source; what became of each of the twelve faults; and what was run again.

No line that is there changes or goes, and no import is needed: the two workflows are named by their paths, `crate::kit::FAILB` and `crate::support::CHAIN`, as the test of case 33 names FAILB. The words of 2.1 to 2.3 bind. The form in which the four ran here, for the author to take or to write its own:

```rust
// steps.rs
#[tokio::test(flavor = "local")]
async fn case_17_a_step_that_is_safe_to_restart_is_not_started_again() {
    let rig = a_wrapper_that_ended_without_a_result(SAFE, Wait::Exit0).await;
    assert_eq!(rig.fx.count("a waiting_for_retry"), 0);
    assert_eq!(rig.launches("a").len(), 1);
    assert_cancelled(&rig.stored("b").await);
}

// undriven.rs
#[tokio::test(flavor = "local")]
async fn case_47_a_stop_request_that_answers_an_error_does_not_end_the_others() {
    let rig = Rig::bare();
    let states = states_that_can_be_taken_up(&rig);
    rig.seed(PAR, RunStatus::Running, &states).await;
    remove_file(&rig.workflow_copy());
    rig.launcher.fail_request(&p1());

    a_seeded_run_is_given_up(&rig, &["request_stop P1", "request_stop P2"]).await;
}

// gate.rs
/// A run that was seeded without the request is adopted with the gate by hand; `ask run`
/// was seen; `cancel` at T0 + 10 s; `run` is granted. The run ends cancelled with the
/// requests `[REQ(10)]`, no run state `needs_attention` was written and nothing was launched.
async fn a_request_while_the_run_task_waits_for_its_place_again(rig: &Rig) {
    let gate = rig.gate_by_hand();
    let engine = rig.engine().with_gate(gate.clone());

    let run = rig.driven_at(&engine, 8).await;
    rig.fx.seen("ask run").await;
    asked(rig.cancel_at(&engine, 10).await);
    gate.grant("run");

    rig.ends_cancelled(run, &[10]).await;
    rig.fx.settle().await;
    assert!(
        !rig.run_statuses_written()
            .contains(&RunStatus::NeedsAttention),
        "{:?}",
        rig.fx.names()
    );
    assert_eq!(rig.fx.launched_steps(), names(&[]));
}

#[tokio::test(flavor = "local")]
async fn case_101_a_request_before_the_take_up_of_a_run_with_a_failed_step() {
    let rig = Rig::bare();
    rig.seed(
        crate::kit::FAILB,
        RunStatus::Running,
        &[rig.failed("a", 5), rig.success("c", 5)],
    )
    .await;

    a_request_while_the_run_task_waits_for_its_place_again(&rig).await;

    // `b` is `cancelled`, and is not `step_failed`.
    assert_cancelled(&rig.stored("b").await);
    assert_cancelled(&rig.stored("d").await);
}

#[tokio::test(flavor = "local")]
async fn case_101_a_request_before_the_take_up_of_a_run_with_a_lost_step() {
    let rig = Rig::bare();
    // `P1` is gone.
    rig.seed(
        crate::support::CHAIN,
        RunStatus::Running,
        &[rig.lost_with("a", 5, &p1())],
    )
    .await;

    a_request_while_the_run_task_waits_for_its_place_again(&rig).await;

    assert_eq!(rig.stored("a").await.status, StepStatus::Lost);
    assert_cancelled(&rig.stored("b").await);
    assert_cancelled(&rig.stored("c").await);
}
```

The author runs the in-process target again against its stand-in, with `cargo test -p pero-acceptance --test ops_wire_prune case_67` alone first, then the formatter and the linter of the acceptance crate, and then the faults 49, 20 and 64, one at a time. The target with real wrappers need not run again: none of its files changes, and it takes in no file of `engine_cancel`.

**The freeze.** The tests are frozen at the commit of that change. I need not see it again when these hold, which the main session checks with git and the notes:

- `git diff --numstat 473e9b8 HEAD -- tests/acceptance` gives exactly three lines, for `steps.rs`, `undriven.rs` and `gate.rs` of `tests/acceptance/tests/engine_cancel/`, each with no removed line;
- in `git diff 473e9b8 HEAD -- tests/acceptance` the added lines stand at the three places named above and nowhere else;
- the lines that begin with `async fn case_` are 19 in `steps.rs`, 11 in `undriven.rs` and 6 in `gate.rs`;
- the notes report the in-process target green with 109 tests against the stand-in, `cargo fmt --all -- --check` and `cargo clippy -p pero-acceptance --all-targets -- -D warnings` clean, and each fault caught: the fault 49 by the new test of case 17, the fault 20 by the new test of case 47, the fault 64 by the new test of case 101 with the failed step.

The new test of case 101 with the lost step is not expected to fail for the fault 64 alone. It failed here for the faults 64 and 43 together, which the author may repeat and need not.

A removed or changed line, a change in another file under `tests/acceptance/` (the kit included), a form that the stand-in does not pass, a fault that its test does not catch, or a form that the author cannot write as given comes back to me.

### 5. What was run and read for this ruling

**Run**, in the scratch copy `target/dr2-204/standin/` of the worktree, which is not tracked: a copy of the author's scratch tree with links followed, so with the author's stand-in of the engine and the tests of the commit (a comparison of the folders showed the tests equal to the committed ones, and the stand-in equal to the author's baseline before the runs and after them). On the Mac only, in a debug build, `--locked --offline`, every run under a time limit, with the build folder `target/dr2-204/build`. No tracked file but this one changed.

1. `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: passed.
2. `engine_cancel` with the tests of 2.1 and 2.2 and the case of N2 as the finding gives it: 108 passed.
3. The same with the faults 49, 20 and 64 put into the stand-in as the author's own diffs give them, all three in one run: the tests of 2.1 and 2.2 failed and the case of N2 passed. That is what 2.3 corrects.
4. With the case of N2 in the two forms of 2.3 and the same three faults: exactly three tests failed and 106 passed. The test of 2.1 found `a` stored as `waiting_for_retry` in a run that had ended `cancelled`; the test of 2.2 found the records `request_stop P1` alone; the second form of case 101 found `b` as `not_run` with `step_failed` of `a`.
5. With the fault 43 as well: the four new tests failed and the 105 committed ones passed.
6. With the stand-in restored: 109 passed. `cargo fmt --all -- --check` and `cargo clippy -p pero-acceptance --all-targets -- -D warnings` on the copy with the four tests: clean.

**Read:** the seventeen new files in full, each test against its case; the change of `adopting.rs` against main; the section “Acceptance tests” of `notes.md`; the frozen support files of `engine_core` and `engine_core_real` where the entries touch them; in the merged code `crates/pero-engine/src/run.rs` where a lost step is started again, `crates/pero-wrapper/src/adopted.rs` for the stop request, and `crates/pero-wrapper/src/tests/sequence.rs` and `crates/pero-wrapper/src/command.rs` for the wait status; the author's diffs of the faults 20, 43, 49 and 64; the rulings of step 2a in the design reviews of 203 and 205 for the form.

**Not run:** anything on Linux or in a container; the target with real wrappers; the faults one at a time; any fault but those four; `scripts/check.sh`. Every run was against the author's stand-in and not against an engine of the developer, so a test that is wrong in the same way as the stand-in passes here too.

**Left on disk**, under `target/dr2-204/` of the worktree, beside what the earlier sections name: `standin/` (the scratch copy with the four tests) and the logs `ruling-case67.log`, `ruling-cancel-1.log`, `ruling-cancel-2-faults.log`, `ruling-cancel-3-faults.log`, `ruling-cancel-4-faults.log`, `ruling-cancel-5.log` and `ruling-clippy.log`. The build folder was cleared with `cargo clean` (1.9 GiB). They can only be removed with `rm`, so they stay. `~/.pero` does not exist, and no process of a wrapper is left.

**Slips.** No command was refused. Two searches with `grep` printed more than was needed. The author's scratch tree was copied with `cp` into this review's own scratch folder; nothing was written under `target/acc-204/`. The case that finding N2 of this review gave was not enough for its fault, which the run showed and 2.3 corrects.

### For the board

- For the acceptance test author: four further tests in the in-process target, as section 4 of the ruling in tasks/204-engine-cancel/design-review-2.md gives them: one form of case 17 with the workflow SAFE, one form of case 47 in which a stop request answers an error, and two forms of case 101 in which the request comes while the run task waits at the gate for its place again. No line that is there changes. The freeze is recorded at the commit of that change when the four conditions of that section hold.
- For the developer, a unit case: cancel called by another user than the one who started the run records that caller in the request (RQ1).
- For the developer, a unit case: a broken run in which a step still waits gets no mark at a cancel. The step that runs is asked to stop once, and no state of a waiting step is written before the run task ends with its error (MK3, first sentence; section 2.5 of the ruling gives the workflow).
- For the developer, a note: the merged run task starts a lost step again at two places, the question to is_alive after a wait that failed and the decision after the loss is recorded. With the request neither is made (EN5). The new form of case 17 holds the second.
- For the developer, a note: a run task that waited at Gate::run_again looks at the requests when the gate has answered, before the first write and the first mark of its take-up. The two new forms of case 101 hold RQ6 and D7 there, and this replaces the case that finding N2 described.
- For the code reviewer: no test holds these, so they are read in the code: the condition of GU2 that only an open or a lost last attempt is asked to stop; the order of ST2 between steps and entries; that is_alive is not asked for the restart decision (EN5); HK3 for a finish close that the cancel cut, which asks the gate for no further entry and reads no history. The two unit cases above are looked for.
- For the integration tester: nothing of the two new targets has run on Linux. If a wait status of a signal read differently there, exactly case_16_a_start_sequence_after_its_open_attempt and case_57_an_entry_after_its_open_attempt would fail; that is not expected.
- P3, for the backlog, in the files of the designer: test-cases.md lacks the four forms of this ruling and the four forms of finding N3; the text of case 44 cannot show the first sentence of MK3, because PAR has no step that waits; TC3.3 names an answer unknown that no case uses. Finding N2 stays open for the words of TR2.1 and RS3 only.
