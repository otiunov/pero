Verdict: approved

# Design review 2 of 207-engine-rerun-reuse

Reviewed: `spec.md`, `test-cases.md`, `notes.md` and the section `## 207-engine-rerun-reuse` of `docs/open-questions.md` at the branch head `dfb4c7b` (the merge of main `1133b0d`, then the revision after design review 1), against main as it is now, `d379afc`, which holds 206, and against the approved design of 204 (its specification and `design-review-2.md`, read only).

No P0, P1 or P2 finding is open. Four P3 findings are new; none needs a third iteration, and what each asks of a later role is in “Notes for the later steps”.

## The findings of review 1

- **F1 (P2): closed.** Section 4 prints the block with six type parameters and the bounds of the block of main that holds `start_run`. 5.8 has RC1 to RC4, D18 the decision, section 8 the consequences; LK8, section 6, the row of `lib.rs` and the entry A10 say four places; case 59 and the unit case U13 call `rerun` on an engine on which `with_gate`, `with_history` and `with_checker` were all called. Shown by a run of this review on a copy of `d379afc`: the prototype compiles there beside `notice.rs`, and the probe case with a gate, a history and a checker passes.
- **F2 (P3): closed.** Section 7, the last section of `test-cases.md` and the entry “contracts and frozen tests” carry the eight lines and the four checks of the ruling, word for word.
- **F3 (P3): closed.** KL9 says what remains (no command runs that interval again until a version takes the value) and whose values `overridden` holds; the entry A3 says both.
- **F4 (P3): closed.** RR6 is worded on the engine and the store; KL10 and the entry A10 say that the output of a reused step is shared and not protected from the commands; case 2 compares the tree outside the new run after the run has ended, which is also the case of NR6.
- **F5 (P3): closed, by the stricter of the two ways.** LK3 accepts only the link whose text is the output place of the origin and whose folder opens; see “The stricter LK3” below.
- **F6 (P3): closed.** Section 6 has the row of the layout table of 110 and the second point of 113 PK5; KL1 and LK7 say what a finished rerun keeps when its origin is removed; section 9 has the paragraph for `116-state-links`.
- **F7 (P3): closed.** Every part has its case: two living wrappers (60), step 9 before step 10 of RR1 (61), LK3 after the output folder and before the secrets (62), one link of two (63), a `reused` state whose key is no step (64, and the last sentence of LK1), a dropped name that was in `overridden` (37), NR6 (2), the text of `NoWorkflow` (10).
- **F8 (P3): closed.** TR9 runs the targets in the test process first and the targets with a real wrapper only when those are green, as a command of its own, under a limit of at least ten minutes, never interrupted, with `pgrep -fl "pero wrapper"` afterwards.

## New findings

### P3

**F9. P3. Facts of the text that main has overtaken.** Spec: section 8, first paragraph (“206 is not on main; 204 is not approved”, “Not read: anything of 206”); D16 (“not approved”); section 7, TR9 and section 16 (“nine frozen engine targets”); the entries A7 and “204, 205 and 206” of `docs/open-questions.md`. Rule: `CLAUDE.md`, “Process” (sessions share no memory, so a later role reads the specification as the state of the tree); 200 Q5 to Q7 for the order of the runs. Main `d379afc` holds 206: there are eleven frozen engine targets, `engine_notice` belongs to the list of TR9 that runs first and `engine_notice_real` to the list that runs second. The design of 204 is approved. Nothing of the interface or of a behaviour statement is touched (“The fit with main” below). What resolves it: nothing in the design; the later roles take the lists from the notes of this review.

**F10. P3. The case for LK1 in a cancelling take-up has no author and no form.** Spec: section 8, the third point under 204 (“Whichever of 204 and 207 lands second writes that sentence into its take-up and brings the one case”); LK1; 204 RS3, HK4. Rule: `CLAUDE.md`, “Tests” (acceptance tests are frozen after step 2a; a change goes through specification review). LK1 as it is worded, “every run task … after … the permit of 203 TU1 and before anything else of the take-up”, already binds a take-up that starts with the request, so the behaviour is stated. The case cannot be an acceptance case of either task: step 2a of each ends before the code of the other is on main. What resolves it, without a design iteration: it is a unit case of `pero-engine`, written by the developer of the task that lands second and checked by its code reviewer; its form is in the notes below and in the paragraph for the row of 204. The harm of a forgotten case is small: the links are missing in such a take-up only when a daemon died between the write of `running` and LK1, and only an `always` entry of the cancel close reads them, because no step starts in a cancelling run.

**F11. P3. KL8 names a data root that is moved; a data root that stays and is named by another path does the same.** Spec: LK3 (last sentence), KL8; `crates/pero-state/src/file/layout.rs` (`Layout::new` trims trailing slashes and changes nothing else of the text). Rule: `CLAUDE.md`, design rules (the configuration names the data root; steps, and so runs, survive a restart of the daemon). After a restart with a configuration that names the same folder by another text, for example through a symbolic link, the links of an active rerun hold the old text, and LK3 answers `ReusedLink` although the link leads to the right folder. The `detail` shows the text that was found, and a rerun of that rerun repairs it, because RU1 looks through the store and the new run gets links with the new text. What resolves it: one clause in KL8.

**F12. P3. Small wordings.** Rule: the role file of the design reviewer (“the interface is exact enough to write tests without reading the implementation”). None of these changes a case.
- Spec, section 4: `found` is a `String`, and the text of a link need not be UTF-8. The conversion is not said; the prototype converts lossily, which is right.
- Spec, KL5: “a person removes what stands there and reruns”. A rerun is a new run with a new folder, so nothing need be removed.
- Spec, LK1 and LK3: a `reused` state without `reused_from` gets no link and no check, and 203 TU8 still counts it as a need that is met, so the step that needs it starts. Nothing of Pero writes such a state into a new run (NR2); a known limit could say it.
- `test-cases.md`, line 28: the sentence on `CHK2` stands between two items of the list of bodies.
- Spec, section 9: the paragraphs for 116 and 204 were written in iteration 2 and begin with the words of design 1.

## The stricter LK3 and the variant `ReusedLink`

Sound, and the better of the two ways that F5 offered.

- **The rule.** `read_link`, the comparison of the text with `OUT(origin, needed)` as the store gives it, then `read_dir`. A folder, a file or nothing at the place is `ReusedOutput`; a link with another text is `ReusedLink` with that text; the right link to nothing, or to something that is no folder, is `ReusedOutput`. So a step reads a reused output only through the link of LK1, and a folder made by hand no longer defeats A8.
- **The API.** `StepStartError` is no answer of a command. It ends an attempt with the reason `start_failed` and becomes its `detail` through `error_line`, which replaces control characters, so a text that someone planted in a link cannot break the line. Nothing is mapped for 304, and no contract changes. The enum is matched exhaustively nowhere in the workspace, so the two variants break no `match`; `notice.rs` of 206 builds values of the type and matches none. With both variants the type passes the bound of 128 bytes of `crates/pero-engine/src/tests/texts.rs` (run on the prototype).
- **The window between the two calls.** It does not matter. The engine makes a link once, at the start of the run task, and never replaces one. The cleanup removes whole runs: an origin that is moved aside between the calls fails `read_dir`, and one that is removed after both is KL1, as at any later moment of the command. Whoever else can replace the link has the rights of the daemon's user and can do the same after the check has passed. LK3 is a look at one moment, and the design promises no more (KL1, KL10).
- **Linux.** Probed in a container (kernel 7.0.12, `ubuntu:26.04`, an ordinary user, on tmpfs and on overlayfs): `readlink` answers `No such file or directory` for nothing and `Invalid argument` for a folder and for a file; the text of a link comes back as it was written, with a trailing slash, with `..` and relative ones included, so a comparison of texts is exact; a folder opened through a link to nothing answers `No such file or directory`, and through a link to a file `Not a directory`. These are the answers of macOS. Not probed: `std::fs::read_link` itself on Linux, which is a thin call of the same system call, and ext4 directly.

## The fit with main `d379afc` and with 204

- **206.** Nothing of 206 is touched and nothing of 207 is touched by it. 206 changed `lib.rs`, added `notice.rs`, unit tests and the targets `engine_notice` and `engine_notice_real`; it changed neither `engine.rs`, `run.rs`, `attempt.rs`, `error.rs` nor a file of `engine_adopt`, `engine_core` or `engine_check`. 207 adds no member to `Engine` (D17), so the pattern of `notice.rs` stands. Shown by a run: the prototype of iteration 2, put on a copy of `d379afc`, compiles, passes the linter of the library, and passes the unit tests of the crate (125), `engine_rerun` (15), `engine_adopt` with the eight lines (117), `engine_notice` (56), `engine_check` (48) and `engine_core` (72). The one file that both edit is `lib.rs`: 206 reworded the sentence of the places of the file system, which 207 changes from three to four, so the developer merges main first and edits the sentence as 206 left it. Neither target of 206 seeds a `reused` state, so case 21 of `take_up.rs` is still the only frozen engine case that does.
- **204.** BA4, BA6, RU1, RU2 and RU6 answer the row that 204 wrote for this task (204 HO7, GU3): a cancelled run is a base, its `success` and `reused` steps are reused, the others run again, and a living wrapper of a step that would start refuses the call. The statements of 204 that section 8 names (HO7, GU3, RS3, KL5, KL9) stand in its approved specification. The test cases of 204 seed no `reused` state, so the links of a cancelling take-up disturb no case of 204. The frozen changes do not meet: 204 changes `engine_adopt/adopting.rs` (3 added and 32 removed lines, 204 section 9), 207 changes `engine_adopt/take_up.rs`.
- **What the developer of 207 does when 204 is on main first.** Section 8 is enough to act on together with F10: the take-up of a run task that starts with the request (204 RS3) makes TU1, then the links of LK1, then TU4, for a run whose status is `running` or `needs_attention`; a run that is cancelled as a queued run (204 QR1) never writes `running` and gets no link, as LK1 says. One unit case shows it. `engine_adopt` then runs 116 tests, not 117; check 4 of section 7 already says “as on main of that moment”.

## What the second iteration broke or left without a case

Nothing is broken. Every statement that iteration 2 added or changed has a case: RC1 to RC4 (59, U13), the two calls of LK3 (41, 43, 44, 45, 62, 65, U6, U9, U11), LK1 and LK2 as reworded (40, 48, 49, 50, 51, 63, 64, U6, U10), RR6 and NR6 (1, 2). KL10 has no case by decision (11.3), which is right: a frozen case would turn a limit into a promise. The one thing without a case is F10.

The cases 45 and 65 rest on RR3: the run task has done nothing when `rerun` answers, so what the test puts at the place stands there before LK1. The prototype shows both.

## The frozen test of 203

The ruling of design review 1 stands as given, and the design carries its exact form in three places (F2): the file `tests/acceptance/tests/engine_adopt/take_up.rs`, the eight lines between line 791 and line 792, no other change, and the four checks.

The line numbers hold on `d379afc`: 206 changed no file of `engine_adopt`, so the attribute is line 777, the `fn` line 778 and the closing brace line 816 there as on `1133b0d`. Run on a copy of `d379afc`: the diff of the file is `791a792,799`, and `engine_adopt` passes with 117 tests. They will still hold when 204 is on main, because 204 changes `adopting.rs` and not `take_up.rs`.

One word on check 2 (`git diff --stat main -- tests/acceptance/`): it holds against the main that the branch contains. When main has moved past the branch, the check is made after the branch was updated from main, or against `git merge-base HEAD main`.

## The entries for the person

Each of the six now tells a person what they need to decide.

- **A1:** the default, the strict rule, and the dead end of the strict rule (two failed branches, or outputs that the cleanup removed).
- **A2:** said plainly that a rerun can start a step that had succeeded, and why; three choices.
- **A3:** the two consequences of F3 are there, and four choices; a rerun with other values is named as a contracts task.
- **A5:** the odd `recovered` is described, with what the other choice would cost.
- **A7:** says that the warning for an unknown answer reaches only the log of the daemon; three choices. Its words “204 (not yet approved)” are overtaken (F9).
- **A8:** the stricter rule, the price (one frozen case, eight lines), and that choice (b) would reopen 113 A10, which the person has decided.

None contradicts the concept, and each is the simplest that holds the promise it names.

## The rows of the board

No finding changes a row, and none waits.

Each of these rows stands as `tasks/207-engine-rerun-reuse/spec.md`, section 9, has it at `dfb4c7b`. The text to copy is what follows the row name and the colon on the line named, from the words `From 207 design 1:` to the end of the line; those words are right, because the text was fixed at design 1.

- **208:** stands. Section 9, line 319.
- **211:** stands. Section 9, line 320.
- **212:** stands. Section 9, line 321.
- **304:** stands. Section 9, line 322.
- **300:** stands. Section 9, line 323.
- **232:** stands. Section 9, line 324.
- **116:** stands. Section 9, line 325.

**204.** The paragraph of section 9, line 326, goes onto the row of 204 as a note for its developer and its code reviewer, in these words and not in those of line 326, which name neither the place nor the kind of the case:

“From 207 design 2: a cancelled run is the base of a rerun like a failed one, and what its steps read decides what is reused (207 BA4, RU1, RU2); a step of the base whose last attempt is open or lost and names a process refuses the rerun while its wrapper lives (207 BA6), also in a run that was given up (204 GU3); the entries of a cancelled base take no part (207 RU6); a rerun is cancelled like every run, and nothing of 204 marks or stops a reused step; the two tasks meet in one place, the take-up of a run task that starts with the request (204 RS3): for a run that is running or needs attention it makes the links of 207 LK1 after TU1 and before TU4, as every run task does, so that an always entry of the cancel close reads the reused outputs; the task that lands second writes that and adds one unit case in pero-engine for it, a seeded running rerun with the request, one reused step and no link, whose always entry is launched with the link in place, and its code reviewer checks the case; if 204 reaches main first, nothing of this is asked of 204; both tasks edit run.rs, engine.rs, error.rs and lib.rs, and the second to land merges by hand; of the frozen adopt target 207 changes take_up.rs and 204 changes adopting.rs, so the two changes do not meet.”

## Notes for the later steps

**The acceptance test author.**
- Before the first run of the acceptance crate on the tree: `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone.
- Make the change of section 7 and run its four checks; check 2 as said above when main has moved.
- `engine_rerun` takes in `engine_core/support.rs` as `support`, `engine_adopt/kit.rs` as `kit` and `engine_check/kit.rs` as `check_kit`, each with `#[path]` and never as a copy; `engine_rerun_real` takes in `engine_core_real/support.rs` the same way.
- No case for KL10, and no case with a cancel: `Engine::cancel` is not on main, and the launchers of the frozen kits fail the fixture on a stop. F10 is a unit case of a developer.
- No case compares the words of the system after the head of a `detail`; case 65 compares its `detail` whole, which holds no word of the system. The run folder of case 65 is `RunStore::run_files(…).dir`.
- The cases 45 and 65 put their folder or link at the place after `rerun` has answered and before the test awaits anything else.

**The developer.**
- Merge main first (`d379afc` or later). In `lib.rs`, keep the wording of 206 and change its count of places from three to four; rerun leaves the list of what the crate does not do yet.
- `rerun` stands in the block with six type parameters. No new member of `Engine`, no new type parameter, no new dependency.
- LK3 is two calls in this order: `read_link`, the comparison with the path of the store unchanged, `read_dir`. Neither side is canonicalised. A text that is not UTF-8 is another text, and `found` gets it lossily.
- The order of the runs, every run under an explicit time limit. First `cargo test -p pero-engine --lib` and the targets in the test process: `engine_rerun`, `engine_core`, `engine_retries`, `engine_hooks`, `engine_adopt`, `engine_check`, `engine_notice`, and `engine_cancel` when main holds 204. Only when all are green on that tree, as a command of its own, under a limit of at least ten minutes and never interrupted: `engine_rerun_real`, `engine_core_real`, `engine_retries_real`, `engine_adopt_real`, `engine_hooks_real`, `engine_notice_real`, and `engine_cancel_real` when main holds 204. Then `pgrep -fl "pero wrapper"` must list nothing.
- When main holds 204: F10. LK1 is made in the take-up that starts with the request, after TU1 and before TU4, and one unit case shows it: a seeded rerun with the status `running`, the request, one step `reused` with `reused_from` and no link, and a workflow with an `always` entry; at the launch of that entry the place of the output of the reused step holds the link of LK1. When main does not hold 204 at the end of development, `notes.md` says that this item is left to 204.
- What only a unit test sees, so these cases carry statements alone: RR2 (U12); RU5 (U3); `IdsTaken` of RR4 (U7); of NR4 a value that is no scalar and the first of two refused names (U4); `Workflow` of RR1 and the variables of the space of NR5 (U8); no link after a refused write of `running` (U10); a missing parent that is only logged, a file at the place and the right link to nothing (U6); LK3 with retries (U9); the texts and sizes (U5, U11, and the bound of `StepStartError` in `src/tests/texts.rs`); `rerun` on an engine with all three seams inside the crate (U13). The `warn` lines of BA6 and LK2 are compared by no case.

**The code reviewer.**
- The header of the block of `rerun`, and that case 59 and U13 call it on an engine with a gate, a history and a checker.
- The new calls of the file system are `symlink_metadata` (RU1), `symlink` (LK1), `read_link` and `read_dir` (LK3), and nothing else; the crate text says four places.
- `StepStartError` and `RerunError` stay within 128 bytes; no `match` over `StepStartError` was made exhaustive to handle the new variants.
- LK1 stands before TU2, LK3 between the output folder and the provider; no link is replaced anywhere (LK2).
- When main holds `Engine::cancel`: the unit case of F10 is there.
- The freeze: against main, `take_up.rs` has 8 added and 0 removed lines, and nothing else under `tests/acceptance/` differs but the two new folders.

**The integration tester.**
- Nothing of 207 has run on Linux. The probe of this review shows the answers of the system calls there, not the engine. If a Linux run is possible before the push, `engine_rerun` and then `engine_rerun_real` are the targets to run there; otherwise the check on GitHub is the first Linux run of this code.
- The order of the developer's note holds: the targets in the test process before those with a real wrapper, each under a time limit, and `pgrep -fl "pero wrapper"` after the second group.
- `scripts/check.sh` on the branch after it was updated from main, and the freeze checks of the code reviewer's note.

## Verified

By running, in this review, on macOS unless said, with `--locked --offline`, in a scratch copy of main `d379afc` with a build folder of its own:

- The prototype of design iteration 2 (`rerun.rs`, `error.rs` and `run.rs` copied; `mod rerun;` and the two exports added by hand to the `lib.rs` of 206), its two probe targets and the eight lines of the ruling build on `d379afc`; `cargo clippy -p pero-engine --lib -- -D warnings` passes.
- `cargo test -p pero-engine --lib`: 125 pass, the bound of `StepStartError` with both new variants among them.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first: passes.
- `engine_rerun`: 15 pass, among them the engine with all three seams, a folder at the place of the link, a link with another text, the check before the secrets, the order of BA6, a living wrapper before a refused value, one link of two at an adoption, and a `reused` state that is no step.
- `engine_adopt` with the eight lines: 117 pass. `engine_notice`: 56 pass. `engine_check`: 48 pass. `engine_core`: 72 pass.
- On Linux, in a container, as an ordinary user, on tmpfs and overlayfs: the answers of `readlink` and of opening a folder through a link, as “The stricter LK3” lists them.

Not run by this review: the targets with a real wrapper, `engine_retries`, `engine_hooks`, the whole acceptance crate, `scripts/check.sh`.

By reading: the revised specification whole; the changes of `test-cases.md`, `notes.md` and the section of `docs/open-questions.md`; what 206 changed on main; of 204 the statements RS1 to RS5, HK4, HK5, HO7, GU3, QR1, KL5, KL9, its harness statement TC2, its row for 207, its section 9 on the frozen file, its test cases for the word `reused`, and the verdict line of its design review 2; `Layout::new` of the file store; `error_line`.

By nobody:

- The engine, and `std::fs::read_link` and `read_dir` as Rust calls them, on Linux; ext4 directly.
- That 204 lands as its approved design says, and LK1 in a cancelling take-up (F10).
- What the prototype does not build: NR4 beyond the defaults and one refused value, RR4, the order of RR1 beyond four cases, the gate by hand (48), the notifications (52 to 54), U13.
- The line estimates of section 10.

## Left on disk, slips, refused commands

Left on disk, ignored by git, below the task worktree:

- `target/dr2-207/` (65 MB): `copy/`, the scratch copy of main `d379afc` with the prototype files; `tree.tar`; `linux/probe.sh`; `linux-probe.log`; `build.log`, `case67.log`, `clippy.log` and the logs of the five targets and of the unit tests. Its build folder was cleared with `cargo clean` (2.4 GiB) and is gone.
- `target/dr1-207/` (64 MB), from review 1, as that review lists it.

The container ran with `--rm` and touched no volume: its `/src` was the folder of the probe script, read only, and the probe wrote only to the tmpfs and to the container's own file system. Nothing is left of it. No tracked file and no file of another session was changed. `~/.pero` does not exist, at the start and at the end.

Slips:

- One search named a file that does not exist (`crates/pero-config/src/main_file.rs`), and one `which` asked for a command that is not installed; neither had an effect.
- Three read-only git commands (`log`, `show --stat`, `diff --stat`) and one search that lists file names were run on the worktree of 204 outside its task folder, which is more than the brief allowed to read there. Nothing was written. What they showed, that the branch of 204 changes `engine_adopt/adopting.rs` alone under `tests/acceptance/`, is also in section 9 of the specification of 204, and this review cites it from there.

No command was refused.
