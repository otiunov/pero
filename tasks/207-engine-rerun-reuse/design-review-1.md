Verdict: changes requested

# Design review 1 of 207-engine-rerun-reuse

Reviewed at the head da9edd9: `spec.md`, `test-cases.md`, `notes.md` and the section `## 207-engine-rerun-reuse` of `docs/open-questions.md`, against `docs/concept.md`, `docs/later.md` (for compatibility only), `CLAUDE.md`, the specifications of 200, 202, 203, 205, 110, 111, 113, 012, 013, 159 and 230, searches in those of 028, 033, 117 and 124, the merged code of `crates/pero-engine`, `crates/pero-state` and `crates/pero-contracts` at main 1133b0d, the frozen files of the targets `engine_core`, `engine_adopt`, `engine_check` and `state_prune`, and, read only, the designs of 204 and 206 in their own worktrees.

The design is sound in its main lines, and most of it can be built as written. One call reads the base and creates the run; the reuse rule is one pure function over the graph of the current version; nothing is copied and `reused_from` stays the record, with the link as a local convenience that every run task can make again; `adopt` is untouched; the cleanup, the store and the contracts need no change. One finding blocks it, and it is no fault of the design: 205 reached main after the design was written, and the specification still prints the engine of the main before it.

## Findings

### P2

**F1. P2. The specification describes the engine of a main that is gone: 205 is merged.**
Spec: section 4 (the `impl` block with five type parameters, and “section 8 says what 205 adds to them”), section 6 (the row “200 Y3, 203 DC1”), section 7 and 16 (“the eight frozen engine targets”), section 8 (“Not read: anything of 205 and 206”, “Whichever of 205 and 207 lands second adds `C`”), LK8, section 10 (the row of `lib.rs`), TR4, the entry A10. Rule: the role file of the design reviewer, “The interface is exact enough to write tests without reading the implementation” and “It stays compatible with what the tasks it depends on already merged”; `CLAUDE.md`, “Tests” (the acceptance tests are written from the approved specification).
Main is at 1133b0d and holds 205: `Engine<S, P, L, G = Unlimited, H = NoHistory, C = NoChecker>`, and `start_run`, `adopt` and the run task in blocks with `C: ResultChecker + 'static`. On that main the block that section 4 prints compiles and gives `rerun` only to an engine whose checker is `NoChecker`: a compile probe of this review gave `E0599` for `Engine<S, P, L, G, H, C>` and no error for `Engine<S, P, L, G, H>`. The daemon of 300 builds its engine with a checker, so it would have no `rerun`. No case would notice: every engine of the 57 cases is an alias of the frozen kits with five parameters (TR4; `Adopting<G, H>`, `Plain`, `Gated`), which are engines with `NoChecker`. 207 is now the second of the pair, so the sentence of section 8 is its own job. The text is stale in four more places: 205 DC1 already says that the crate touches the file system in three places (the third is `check_result`), so the output of a reused step is the fourth, in section 6, LK8, the row of `lib.rs` and the entry A10; main has nine frozen engine targets, not eight; and what section 8 says of the check rests on words, not on a reading.
What resolves it: the task branch is updated from main (the main session found the merge clean) and the design is written against it.
- Section 4: `impl<S, P, L, G, H, C> Engine<S, P, L, G, H, C>` with the bounds of the block of main that holds `start_run`, which are the five of today and `C: ResultChecker + 'static`.
- Section 8, for a main that holds 205, as statements of this task: a reused step is never checked, because the check is made in the end sequence of an attempt and a reused step has no attempt; a `success` state of the base is a state after its check, and a step whose check failed reads `failed` and runs again by RU2, so 205 changes nothing of RU1; the `check` that the current version gives a reused step is not applied to the old result, which belongs with A9 and KL3; a step that runs again is checked by the checker of the engine as in every run; the check opens files below the working directory of its own step and never goes through the link of LK1; with `NoChecker` a step with a `check` fails (205 CK13), so a case with a `check` builds its engine with `with_checker`.
- One acceptance case, in the new target, on an engine on which `with_gate`, `with_history` and `with_checker` were all called, so that none of the three defaulted parameters is at its default: a rerun of a base of `CHK2` whose `a` succeeded and whose `b` failed, from `b`; the scripted checker of the frozen file `tests/acceptance/tests/engine_check/kit.rs`, taken in with `#[path]`, is asked once, for `b`, and never for `a`. A unit case that calls `rerun` on such an engine, as unit case 33 of 206 does for its method, is the least that closes the trap.
- The counts: four places of the file system (in the place of 205 DC1), nine frozen engine targets, and TR9 with `engine_check` in its list.
- For 206: nothing. This task adds no member to `Engine` (D17), so the pattern of `notice.rs` needs no change, whichever is merged first.
- For 204, which is in design iteration 2 and not approved: section 8 stands as it is worded, on behaviour and not on the numbers of 204. It should add that the second of 204 and 207 to land brings the case with the sentence: a cancelling take-up of a rerun makes the links of LK1 before an `always` entry starts.

### P3

**F2. P3. The change of the frozen case has no exact form.** Spec: section 7; `test-cases.md`, “The frozen case that changes”; the entry “contracts and frozen tests” of `docs/open-questions.md`. Rule: `CLAUDE.md`, “Tests” (a frozen test changes through specification review). The three texts say that the case “creates the folder `OUT(R0, a)` with `std::fs::create_dir_all`”. `take_up.rs` has neither `RunStore` nor `run_of` nor `key` in scope, and no file of the target uses `unwrap` or `expect`. What resolves it: the three texts name the form of the ruling below, which changes no import line.

**F3. P3. KL9 names a way out that the first version does not have, and the entry A3 does not tell the person.** Spec: KL9 (“the interval is then run with `run_start`”), NR4; the entry A3. Rule: contract 013, `RunStartRequest` (no interval); `CLAUDE.md`, “Scope” (run for a period is not built). A run that `run_start` creates cannot be given the interval of the base. So a base whose carried value the current version refuses cannot be run again for its interval by any command, until a version is accepted that takes the value. Contract 012 also words `overridden` as “the names of the parameters whose value the caller gave”; under NR4 that caller is the caller of the first run of the chain. What resolves it: KL9 says what really remains, and the entry A3 says both points, because they weigh on the choice between (a) and (d).

**F4. P3. RR6 promises more than the engine can hold.** Spec: RR6 (“The base is never written, by `rerun` or by the new run”), LK5, KL2. Rule: concept, “Rerun from a step” (“The old run is not changed”). The engine and the store write nothing there. The link, though, gives every command of the new run a path that can be written: a command that writes below `$PERO_INPUTS_DIR/x/output` changes the files of the run that holds the output, which several reruns may share. In an ordinary run a command can do that to another step of its own run; here it crosses runs. What resolves it: RR6 is worded on the engine and the store; a known limit and a line of the entry A10 say that the output of a reused step is shared and is not protected from the commands; and the files of the base are compared after the new run has ended (case 2), not only after the call (case 1), together with everything else outside the folder of the new run, which also gives NR6 its case.

**F5. P3. What stands at the place of the link is trusted without a look.** Spec: LK2, LK3, KL5, KL8; the entry A8. A real folder at `OUT(run, x)` of a reused step passes LK3 and gives the step an empty input, which is what A8 is there to prevent (“a command that lists a folder and finds nothing can then succeed on no data”). A link with another text, left by a take-up before a data root was moved, is kept by LK2 and fails LK3 although the origin is there. What resolves it, as a suggestion: LK3 takes the place as reachable only when it is a link whose text is `OUT(origin, x)` and the folder opens, which is one `read_link` more; or KL5 says in so many words that a folder made by hand defeats A8.

**F6. P3. Statements of merged specifications that the link extends, and that section 6 does not list.** Spec: section 6. The row `…/steps/<step key>/output/` of the layout table of 110 (“The task that gives a step its output folder (200) creates it”) and the second point of 113 PK5 (“The daemon and the wrapper … create and remove what 110 and 121 say”) now have one more thing that the daemon makes: a symbolic link at `steps/<step>/output` of a reused step. Nothing of 113 breaks: that place is not in the list of PK5 where nobody puts a link, and no method of the store opens it. KL1 could also say that a finished rerun whose origin the cleanup removed keeps a link that names nothing, and that `reused_from` still says where the output was. What resolves it: two rows in section 6, and a word for the row of `116-state-links`, given below.

**F7. P3. Parts of statements without a case.** Spec: section 5; `test-cases.md`. Rule: the role file, “the test cases cover every behaviour statement, including failures”. Every behaviour statement but NR6 has a case; these parts have none:
- BA6, “no later step is asked about”, and the order of the workflow file: no case has two processes (for example `PAR`, both steps open and alive: `StepAlive` with `a`, and the second process asked 0 times).
- RR1, step 9 before step 10: no case has a wrapper that lives together with a refused value.
- LK3, “after the output folder of the step and before the secrets”: the cases 41, 43 and 44 say that the launcher was not called; none says that the output folder of the failing step is there and that the provider was not asked.
- RS3, “between the links”: no case has two reused steps of which one has its link (case 50 has one reused step).
- NR4, “A name of the base that the current version does not declare is dropped”: in case 37 the dropped name is not in `overridden` of the base.
- NR6: no case; F4 names one.
- LK1 and a `reused` state whose key is no step of the workflow copy, as the frozen case 21 seeds one that is `waiting`: “in the order of the workflow file” should say that such a state gets no link.
- Case 10 does not compare the text of `NoWorkflow`, as the cases 12, 14, 15 and 19 do for theirs.

**F8. P3. TR9 does not keep the two targets apart.** Spec: TR9 (“the engine targets only (200 Q6)”), 11.3; 200 Q5 to Q7. What resolves it: TR9 says that `engine_rerun` and the other in-process engine targets run first, and that `engine_rerun_real` runs only when they are green on that tree, as a command of its own under a limit of at least ten minutes, never interrupted, with `pgrep -fl "pero wrapper"` afterwards.

## The ruling on the frozen test of 203 (section 7)

**The change stands.** 113 A10, as the person decided it, asks that a step whose reused input is gone fails “with a reason that says so”, and 203 K9 left to 207 what reaches the output of a reused step. The frozen case seeds an origin that does not exist only because nothing looked at it then; what it checks is 203 TU8 and AD8, and it checks them as before once the origin has its folder. The other ways are worse: a check that is left out makes 113 A10 untrue; a check that is made only in a run whose trigger is `rerun` would be a rule made to spare a test. The scenario that the case had becomes case 44 of this task.

The exact change, which the acceptance test author makes in step 2a, in the file `tests/acceptance/tests/engine_adopt/take_up.rs` and in no other frozen file. In the test `case_21_a_reused_step_and_a_state_that_the_workflow_does_not_know` (the attribute is line 777, the `fn` line 778 and the closing brace line 816 on main 1133b0d), eight lines are put between line 791 (`.await;`) and line 792 (`let engine = kit.engine();`), as the formatter writes them:

```rust
    // 207 LK3: the run that `reused_from` names holds the output folder of `a`.
    let origin = crate::support::run_of("2026-12-24T03-00-00Z_0007");
    let output =
        pero_state::RunStore::step_files(&*kit.fx.store, &origin, &crate::support::key("a"))
            .output_dir;
    if let Err(error) = std::fs::create_dir_all(&output) {
        panic!("cannot create the folder {output}: {error}");
    }
```

Nothing else changes: no import line (the paths are written in full for that reason, so the formatter moves nothing), no expectation, no other test, and not the first line of the file or the doc comment of `main.rs`.

What is checked afterwards, by the main session when it records the frozen files of 207, and by whoever reviews the step:

- `git diff --numstat main -- tests/acceptance/tests/engine_adopt/take_up.rs` prints 8 added and 0 removed lines.
- `git diff --stat main -- tests/acceptance/` names that file and the two new folders of the task, `engine_rerun` and `engine_rerun_real`, and nothing else.
- `cargo fmt --all -- --check` passes, and `cargo clippy -p pero-acceptance --test engine_adopt -- -D warnings` passes.
- The target `engine_adopt` runs as many tests as on the main of that moment (117 at 1133b0d), and all pass, case 21 among them. At step 2a that is a tree whose product code is main, where the added lines change nothing; after development it is the tree with LK3.

The ruling does not depend on F1. It takes effect when the design is approved, and iteration 2 need not reopen it unless LK3 changes. The suggestion of F5 would not change it: the case makes no link itself, and the run task of the adopted run makes it by LK1 before `b` starts.

**No other frozen test of 200 to 203 or of 205 changes its meaning.** A search of all nine frozen engine targets finds one test that seeds a `reused` state, this one. LK1 does nothing in a run without such a state, and LK3 nothing for a step that names none. No frozen test reads the source of the engine crate. 205 changed no file of `engine_core`, `engine_retries`, `engine_hooks` or `engine_adopt`.

**The two changed statements of 159 touch no frozen test.** The second point of RR6 is tagged `[default: 5.7]` and RR8 `[shown]`; the tests that cite them, the target `api_stub_run_changes` and unit case 48 of `pero-api`, drive the stub, which this task does not change. They keep passing and keep their meaning, which is what the stub answers. What becomes of them when `run_rerun` is served by the engine is for the specification review of 304.

## The points that were asked

1. **The interface.** Enough for 304 with no contract change: `RunRerunRequest` gives the base and the step of `Rerun::new`, the actor is the admitted identity, the entropy comes from `getrandom`, and every variant has its answer. The order of RR1 keeps 013 B5 (`not_found`, then `invalid`, then `conflict`) and the order of 159 RR1; the texts are the messages of 159. `Param` as `conflict` fits the sentence of 013 for `run_rerun` (“cannot be the base of a rerun in its state”). The limit (M7) is 304's own answer; to keep it behind `not_found` and `invalid` 304 must itself see that the workflow, the run and the step exist before it answers a refused limit, as it must read the accepted definition for the limit in any case; the row says so. Typed errors with their sources, no `Send` bound, one writer for each state file: kept. State access goes through the store; what the engine does beside it is at the one place that 110 and 200 A3 already give to the engine, the output of a step. The interface needs the sixth type parameter (F1).
2. **The fit with main.** F1. A reused step is never checked and should not be: the result it stands on passed its check, or had none, in the run that made it, and the person names the step to start from. 205 does not change what a usable result is.
3. **The base and the reused steps.** Agrees with the concept. “Steps before the chosen one are not executed … and point to the results from the old run” presupposes that they have results; where they have none the design runs them, and the other choice, refusing, is a dead end in the first version (see the defaults). What a person may not expect, all stated in the design: a step beside the chosen one that failed runs again (A1); a step that succeeded runs again when its output is gone, with everything behind it, and the common cause is the retention, which removes the origin of a reused step before the rerun that names it (A2); a step whose command or whose `check` changed is reused (A9, KL3). A renamed step has no state under its new id and runs again with what needs it; a changed dependency is judged on the graph of the current version alone (case 34). No silent case beyond these was found.
4. **The outputs.** See “The links” below.
5. **The new run.** The interval, the trigger, `run_attempt` (that of the base plus 1, as contract 012 says, so it is the depth of the chain and not a count of the runs of an interval; A4 says so), the version, the hash, the copy, the source root and the variables of the moment: all as the concept and the contracts ask. The gate is asked as for every run, and the seam of 200 R9 is kept. Parameters: A3, below. **The audit record:** no finding. The concept says “History records who started or changed a workflow”; 111 D14 and A9, merged, settled that a started run gets no audit event and that its context is the record, and 200 does the same for `start_run`. The context of a rerun holds the actor, the base and the step.
6. **Restart and adoption.** Safe at every point. Inside `create_run` the store leaves what 110 K1 says; after it, a `queued` run without links; after `running`, some links or none. LK1 is one atomic call for each link, is made by every run task before the take-up, and leaves what is there, so it can be repeated at any point. `adopt`, `Graph` and `finish` already accept `reused` in the merged code. LK3 is the net under every failure of LK1.
7. **The frozen test.** See the ruling.
8. **Notifications.** 202 stays unchanged: HS1 asks for the newest earlier run by run id, and a run id begins with the time of creation. The default is sound and agrees with the concept (“on the first failure, then stays quiet, then fires once on recovery”) read over the order in which runs were created. One consequence the entry could name: a rerun of an old interval that succeeds while the newest scheduled run has failed fires `recovered`, and the next scheduled failure fires `failed` again.
9. **The defaults.** See below.
10. **The test cases.** Every statement but NR6 has a case; F7 lists the parts without one, F1 the case that the sixth parameter needs. A test author can work from the cases without guessing; the harness rules of TR1 to TR8 name real functions of the two frozen files. No test waits for real time (TR1). The two frozen files are taken in with `#[path]` and never copied (11.1). The order of the two targets should be said as F8 asks.
11. **Size.** One pull request. About 500 lines of product code over one concern, smaller than 203; F1 and F7 add about eight cases. No split: the call without the link would give a rerun whose steps cannot read their inputs.
12. **The rows.** See below.

## The links

The link is the right way, and no simpler one holds the same promise.

- **The data root.** The link lies below the data root and names a place below it. The daemon writes nothing outside.
- **One writer, and the rename.** The link is no state file: `reused_from` in the step state is the record, written once by the store. The link has one maker, the run task. It is made by one call that either leaves the whole link or nothing, so there is no half-written state for a rename to guard against.
- **The store.** Making the link is not a store operation, by the merged line: 110 gives the output folder to “the task that gives a step its output folder”, `StepFiles::output_dir` says “The store never creates it”, and 200 A3 lets the engine create it. The engine takes both paths from the store and knows nothing of the layout. No method of the store opens `output` or anything below it.
- **A later S3 store.** No door is closed. `docs/later.md` keeps a run on the local disk and the step files as local files, and 110 D14 makes the paths of the interface local places with every backend. If a later backend moves the files of finished runs away, RU1 finds no folder and the step runs again.
- **The cleanup.** `remove_run` removes a finished run whatever the time is (frozen case 25 of `state_prune`). It removes the tree with `std::fs::remove_dir_all`, which removes a link as a link; the weigher follows no link. A probe of this review on macOS, through `PruneStore::remove_run` of the file store: a run with a link at `steps/<step>/output` is removed, the freed weight counts the link as one entry, and the folder it names and its file stay; a base that is removed under another rerun leaves a link that names nothing, which `read_dir` refuses, as LK3 needs; a run with such a link is removed all the same. On Linux the same removal is shown by the frozen case 33 of `state_prune`, for links inside an output folder, in every check.
- **The other tasks on links.** 113 PK5 lists the places where nobody puts a link; `output` is not one of them (F6). 124 is about the names in an attempt folder, and a reused step has no attempt. 028 and 033 are the link walk of `pero-platform` for the scan and the lookup of `pero-config` and for a working directory; the attempt of 033 is an attempt of a walk, not of a step, its records are of links on such paths, and its specification does not name the data root. 117 and 235 are about other places of the data root. 116 and 126 have no specification on main; the word for 116 is below.
- **Restart, macOS and Linux.** Point 6. `symlink`, `symlink_metadata`, `read_link` and `read_dir` are `std` and behave alike on both systems, so the platform module is not needed.
- **Without a link.** A copy costs bytes and time, and 110 and 113 told 203 that nothing is copied. Hard links need a walk of the tree and one file system, and share the files just the same. A place that the engine resolves for each step needs a variable for each input, or another layout of `PERO_INPUTS_DIR`: both change 200 A1, which the person decided, and every command that reads `$PERO_INPUTS_DIR/x/output`.
- **What the link costs:** F4 (the shared output can be written by a command), F5 (what stands at the place is trusted), and KL1, KL2 and KL8, which the design names.

## The rows of the board

No finding changes the words of a row. The rows of 208, 211, 212, 300 and 232 can go on the board now. The row of 304 should wait for the approval: it carries the list of the answers, and iteration 2 touches section 4.

- **208:** stands.
- **211:** stands.
- **212:** stands.
- **304:** stands.
- **300:** stands.
- **232:** stands.

A word that section 9 lacks, offered for the row of `116-state-links` (F6): “From 207 design 1: the run task of the engine makes one symbolic link in a run folder, at steps/<step>/output of a reused step, whose text is the absolute path of the output folder of that step in another run of the same workflow (207 LK1); no method of the store opens that place or anything below it, the cleanup weighs it as one entry and removes it as a link, and the folder it names stays (113 PK3; a probe of 207 design review 1 on macOS); 116 keeps it so and does not count a link at that one place as a fault of a run folder.”

And one for the designer of 204, if the main session passes words to a task in design: “From 207 design 1: a cancelled run is the base of a rerun like a failed one, and what its steps read decides what is reused (207 BA4, RU1, RU2); a step of the base whose last attempt is open or lost and names a process refuses the rerun while its wrapper lives (207 BA6); the entries of a cancelled base take no part (207 RU6); a rerun is cancelled like every run, and a cancelling take-up of a rerun still makes the links of 207 LK1 before anything of the close starts, which the second of 204 and 207 to land writes into its take-up, with one case.”

## The defaults for the person

None contradicts the concept. Each entry names its choices; what an entry should add is said with it.

- **A1, the wider reuse rule.** Not the shortest rule, and still the right default: with the strict rule an interval whose two branches failed side by side could never be run again in the first version, because a rerun names one step and `run_start` cannot be given an interval. 203, merged, proposed the same rule. The entry could say the dead end in those words.
- **A2, an output that is gone.** The same reasoning: refusing is a dead end for two such steps, and trusting the state trades a clear start for a failure. The entry should say in plain words what it costs: a rerun can start a step that had succeeded, and every step behind it, and the usual cause is the retention.
- **A3, the overrides of the base.** Not the simplest: the defaults of the current version are, and the stub answers so. But the defaults would compute for another value than the reused steps did, in silence, and (a) refuses in the open. Acceptable as a default. The entry should add the two points of F3.
- **A5, `recovered` by the order of creation.** The simplest: nothing is built, and the state of a workflow stays one value. Sound; point 8 names the one consequence to add.
- **A7, a wrapper that lives.** Refusing is what “Steps survive a daemon restart” asks: two commands of one step side by side is the harm. Going on when the system cannot say is the weaker half, and 203 treats that answer with more care; here the command is a person's, and the warning reaches only the log of the daemon, which the entry could say. Acceptable as a default.
- **A8, the check at a start.** It follows from 113 A10 as the person decided it, so choice (b) would reopen that decision. What is left for the person is the price, the frozen case, and the ruling above settles its form.

## Verified

**By running**, in a scratch copy of main 1133b0d under `target/dr1-207/` with a build folder of its own, on macOS, every run under a time limit:

- A block `impl<S, P, L, G, H> Engine<S, P, L, G, H>` with a method, added to the engine crate: a call on `Engine<S, P, L, G, H>` compiles, a call on `Engine<S, P, L, G, H, C>` fails with `E0599` (`cargo build -p pero-engine`).
- The change of the ruling: `cargo fmt --all` leaves it as printed above and `cargo fmt --all -- --check` passes; `cargo clippy -p pero-acceptance --test engine_adopt --test state_prune -- -D warnings` passes.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: passed.
- `cargo test -p pero-acceptance --test engine_adopt` with the changed case on the product code of main: 117 passed, case 21 among them.
- The probe of the cleanup that “The links” describes, one test added to the scratch copy of `state_prune`: passed.
- The lock file of the copy is unchanged and no build downloaded anything.

**By reading:** the whole design; the concept sections on rerun, statuses, run folders, the run context, notifications and the audit record, and `docs/later.md`; `engine.rs`, `run.rs`, `attempt.rs`, `checker.rs` and `lib.rs` of the engine at 1133b0d; `store.rs`, `file/layout.rs` and the removal and the weigher of `pero-state`; `RunContext`, `RunStartRequest` and `RunRerunRequest` of the contracts; the statements of 110, 111, 113, 200, 202, 203, 205, 013, 159 and 230 that the design cites or that a link touches, and what 028, 033, 117 and 124 say of links, by search; the frozen support file of `engine_core`, the frozen kits of `engine_adopt` and `engine_check`, and the helpers of `state_prune`; that 205 changed no file of the two frozen files that the new target takes in; the design review 1 of 204 and searches in the designs of 204 and 206; the one changed test of the designer's prototype.

**By nobody:** anything of this design on Linux, beyond what the frozen case 33 of `state_prune` shows there; the designer's prototype, which this review did not run; BA6, NR4 beyond the defaults, the gate and the notifications of a rerun, which the prototype did not exercise; a new target that takes the two frozen files in on main 1133b0d (read only: 205 changed neither); the real-wrapper case 58 on that main; the fit with the code of 204 and 206; the sizes of section 10.

## Left on disk, slips, refused commands

- Left under `target/dr1-207/` of the task worktree, which git ignores: `copy/` (the scratch copy, with the change of the ruling in `tests/acceptance/tests/engine_adopt/take_up.rs`, one probe test added to `tests/acceptance/tests/state_prune/removing.rs`, and the probe file `crates/pero-engine/src/probe207.rs`, which no module names any more), `tree.tar`, `case67.log`, `engine_adopt.log`, `prune_probe.log` and `clippy.log`. The build folder was cleared with `cargo clean` (2.0 GiB) and is gone. Nothing was removed with `rm`. The scratch of the designer under `target/design1-207/` was read and not written.
- `~/.pero` did not exist at the start and does not exist at the end.
- No command was refused. Slips: two searches named a file that does not exist and ended with an error, with no effect; the builds ran without `--locked --offline`, and the lock file and the logs show that nothing was fetched or changed.
- No target with a real wrapper was run, and no container was started, so nothing ran on Linux.
