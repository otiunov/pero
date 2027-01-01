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
