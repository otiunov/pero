# 207-engine-rerun-reuse: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, this file, and the section `## 207-engine-rerun-reuse` of `docs/open-questions.md`.

### What was read

- `docs/concept.md` (whole); `CLAUDE.md`.
- The specifications of 200, 203 and 159 (whole); of 013, 110, 111, 113 and 202 (the statements that this task cites).
- The code of `pero-engine` on main `5f5a608`: `engine.rs`, `run.rs`, `attempt.rs`, `error.rs`, `launch.rs`, `lib.rs`, the start of `adopt.rs`; of `pero-state`: the store trait, the layout, the file operations and the reading of step states; the contract types of a run, a step state and the rerun request.
- The frozen files `tests/acceptance/tests/engine_core/support.rs`, `engine_adopt/kit.rs`, `engine_adopt/main.rs`, `engine_core_real/support.rs` (the fixture) and the item list of `engine_adopt_real/kit.rs`.
- The specification of 204 in its own worktree, read only; it is not approved.
- Not read: anything of 205 and 206.

### The decisions, in short

- `Engine::rerun(Rerun) -> Result<StartedRun, RerunError>`; `Rerun::new(base, from_step, started_by, entropy)`.
- The base is a finished run of the same space and workflow; a run that is gone is not found.
- A step runs again when it is the chosen one, has no usable result, or needs a step that runs again; the rest is reused, and `reused_from` names the run that holds the output.
- The new run: the current accepted version, the interval of the base, its run attempt plus 1, the trigger `rerun`, the overrides of the base where the current version takes them, the source root and the variables of the moment.
- One symbolic link per reused step, made by the run task; a step whose reused input cannot be opened fails at its start.
- `adopt` is unchanged; every run task makes the missing links.

### The finding of the probe

The first run of the frozen targets against the prototype failed in one case: `engine_adopt`, `take_up::case_21_a_reused_step_and_a_state_that_the_workflow_does_not_know`, at the wait for the launch of `b`. The case seeds a reused step whose run does not exist. That is the check LK3 at work, and it is why `spec.md` has its section 7. With one more statement in the case, which creates the output folder of that run, all 117 cases of the target pass.

### What was run

All on macOS, in the scratch copy `target/design1-207/copy/` (the tracked files of main `5f5a608`, exported with `git checkout-index`), built into `target/design1-207/build/` through `CARGO_TARGET_DIR`. The prototype: a new `rerun.rs`, and changes of `engine.rs`, `error.rs`, `attempt.rs`, `run.rs` and `lib.rs` of the copy; two new test targets in the copy.

| Run | Result |
| --- | --- |
| `cargo build -p pero-engine` | built |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first | 1 passed |
| `--test engine_rerun` (the probe target, five cases) | 5 passed, after one fix of the probe's own code |
| `--test engine_core --test engine_retries --test engine_hooks --test engine_adopt`, first run | `engine_adopt`: 116 passed, 1 failed (case 21, by the watchdog of 60 seconds); the other three did not start, because cargo stops at the first failing target |
| The same four and `engine_rerun`, with the changed case 21 and `--no-fail-fast` | 117, 72, 64, 27 and 5 passed |
| `cargo test -p pero-engine --lib`, under a limit of five minutes | 99 passed; `RerunError` is 104 bytes |
| `--test engine_rerun_real` (one case), under a limit of ten minutes | 1 passed |
| `--test engine_core_real --test engine_retries_real`, then `--test engine_hooks_real --test engine_adopt_real`, each call under a limit of ten minutes | 8, 2, 3 and 3 passed |
| `cargo clippy -p pero-engine --lib -- -D warnings` | clean |
| `cargo clean` with the scratch build folder | 3.0 GiB removed |

Not run: anything on Linux, no container; `cargo clippy` for the tests; the whole acceptance crate; `scripts/check.sh`. Nothing was run in the worktree's own `target` or in the main checkout.

### Slips

- One shell call early in the session held two `&&` and started in the main checkout: it counted the lines of the two design files of 204 and listed that folder. It read only and changed nothing. Every later call kept to `cd <folder> && <one command>`.
- The first prototype edits of the scratch copy were made by one Python script passed to the shell, not with the file tools. They touched only files under `target/design1-207/copy/`. Every later edit used the file tools.
- No command was refused.

### Left on disk

Nothing of this can be removed without `rm`, so it stays, all under `target/design1-207/` of the task worktree, which git ignores:

- `copy/`: the scratch copy of the tracked tree with the prototype.
- `build/`: the scratch build folder, emptied by `cargo clean`.
- The outputs of the runs: `build1.txt`, `case67.txt`, `rerun1.txt`, `rerun2.txt`, `frozen-inproc.txt`, `frozen-inproc2.txt`, `unit.txt`, `rerun-real.txt`, `frozen-real1.txt`, `frozen-real2.txt`, `clippy.txt`.

The folder `.pero` in the home folder did not exist at the start of the session and does not exist at its end.

## Design iteration 2

After `design-review-1.md`: one P2 (F1) and seven P3 (F2 to F8). Before any edit, `origin/main` (`1133b0d`, with 205) was fetched and merged into the task branch with a merge commit, `96367b3`. 206 was not on main.

### How each finding was answered

| Finding | Level | Answer |
| --- | --- | --- |
| F1, the shape of `Engine` after 205 | P2 | Closed. Section 4 prints the block with six parameters and the bound `C: ResultChecker + 'static`. The new statements RC1 to RC4 (5.8) say what the result check means for a rerun, and decision D18 names them. Section 8 is rewritten for a main that holds 205. The counts are four places of the file system (LK8, section 6, the `lib.rs` row of section 10, entry A10) and nine frozen engine targets (sections 7, 8, 16, TR9). TR4 says that the alias of the kit of 203 means `NoChecker` and how the engine with a gate, a history and a checker is built. Case 59 and the unit case U13 are new. The probe built the six-parameter shape beside the nine frozen targets, and case 59 passes in it |
| F2, the form of the frozen change | P3 | Closed. The eight lines, the line numbers of main `1133b0d` and the four checks stand in `spec.md` section 7, in `test-cases.md` and in the entry of `docs/open-questions.md`. The probe applied the eight lines: 8 added and 0 removed, the format check reports nothing for the file, the linter of `engine_adopt` passes, 117 tests pass |
| F3, KL9 and `overridden` | P3 | Closed. KL9 no longer sends the person to `run_start`: it says that no command runs the interval again until a version takes the value, and what `overridden` means in a rerun. Entry A3 says both |
| F4, RR6 and the shared output | P3 | Closed. RR6 is worded on the engine and the store. KL10 is new: the output of a reused step is shared and not protected from the commands. Entry A10 has the line. Case 2 now compares the tree outside the new run before the call and after the end, which gives NR6 its case. A real probe case shows a command changing a file of the origin through the link; it is no acceptance case, because a frozen test would turn the limit into a promise |
| F5, what LK3 accepts | P3 | Closed by the stricter rule. LK3 reads the link first: the place is accepted only when it is a link whose text is the output folder of the origin and the folder opens. A folder, a file or a link with another text is refused; the new variant `StepStartError::ReusedLink` carries the text that was found. Case 45 changed (a folder at the place now fails the step), case 65 is new (a link with another text), case 50 stays (the right link made beforehand). KL5 and KL8 are reworded, U6 and U11 widened. The probe shows all four outcomes |
| F6, the rows of 110 and 113 | P3 | Closed. Section 6 has the row of the layout table of 110 and the second point of 113 PK5. KL1 and LK7 say what a finished rerun keeps when its origin is removed. Section 9 has the paragraph for `116-state-links` |
| F7, parts without a case | P3 | Closed. Case 60: the order of BA6 and that no later step is asked about. Case 61: step 9 of RR1 before step 10. Case 62: LK3 after the output folder and before the secrets. Case 63: a daemon that died between the links. Case 64 and the new sentence of LK1: a `reused` state whose key is no step of the workflow gets no link. Case 37: a dropped name that was in `overridden`. Case 2: NR6. Case 10: the text of `NoWorkflow`. The probe ran the cases 2 and 59 to 65, and 45 |
| F8, the order of the test runs | P3 | Closed. TR9 names the targets in the test process that run first and the real ones that run only after them, as a command of its own under a limit of at least ten minutes, never interrupted, with `pgrep -fl "pero wrapper"` afterwards |

No P3 finding stays open. The entries for the person were widened as the review asked: A1 (the dead end of the strict rule), A2 (a rerun can start a step that had succeeded), A3 (F3), A5 (the odd `recovered`), A7 (the warning reaches only the log), A8 (choice (b) would reopen 113 A10).

Section 9: the six paragraphs of iteration 1 are unchanged; the paragraphs for 116 and for 204 are new, in the words of the review. The counts: 48 statements (44 and RC1 to RC4), 65 acceptance cases (64 in `engine_rerun`, 1 in `engine_rerun_real`), 13 unit cases.

### Read and not read

Read of 205 on main: `engine.rs`, `checker.rs`, the frozen kit of `engine_check`, and the statements CK1 to CK3, CK13, CR3 and DC1 of its specification. Of the second iteration of the 204 design only that the statements HO7, GU3, RS3, KL5 and KL9 still stand; its text was not read again. Nothing of 206.

### What was run

All on macOS, with `--locked --offline`, in the scratch copy `target/design2-207/copy/` (the tracked files of the task branch after the merge, exported with `git checkout-index`), built into `target/design2-207/build/` through `CARGO_TARGET_DIR`. The prototype: a new `rerun.rs` with the creation of the run inside it, and changes of `error.rs`, `run.rs` and `lib.rs` of the copy; two new test targets; the eight lines of the ruling in `take_up.rs` of the copy. Every edit of the copy was made with the file tools.

| Run | Result |
| --- | --- |
| `cargo clippy -p pero-engine --lib -- -D warnings` | clean, after one fix of the prototype (a missing import) |
| `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and first | 1 passed |
| `--test engine_rerun`, first with ten cases, then with fifteen | 10 passed; 15 passed |
| `--no-fail-fast --test engine_core --test engine_retries --test engine_hooks --test engine_adopt --test engine_check`, under a limit of ten minutes | 72, 27, 64, 117 and 48 passed |
| `cargo fmt --all -- --check` | reports only the prototype files of the copy (`error.rs`, `lib.rs`, the probe target); nothing for `take_up.rs` |
| `cargo clippy -p pero-acceptance --test engine_adopt --test engine_rerun --test engine_rerun_real -- -D warnings` | clean |
| `cargo test -p pero-engine --lib`, under a limit of ten minutes | 114 passed: the 113 of main and one that bounds `RerunError` at 128 bytes |
| `--no-fail-fast --test engine_core_real --test engine_retries_real --test engine_adopt_real --test engine_hooks_real --test engine_rerun_real`, after the targets in the test process were green, one command under a limit of ten minutes, not interrupted | 8, 2, 3, 3 and 2 passed; `pgrep -fl "pero wrapper"` listed nothing afterwards |
| `git diff --no-index --numstat` of `take_up.rs` of the worktree against the copy | 8 added, 0 removed |
| `cargo clean` with the scratch build folder | 3.3 GiB removed; the folder `build/` is gone |

Not run: anything on Linux, no container; the whole acceptance crate; `scripts/check.sh`. Nothing was run in the worktree's own `target` or in the main checkout.

### Slips

None in this iteration. No command was refused. Two searches ended with an error of the search tool itself (a pattern that was too wide) and were run again with a plain pattern.

### Left on disk

Nothing of this can be removed without `rm`, so it stays, under `target/` of the task worktree, which git ignores:

- `target/design2-207/copy/`: the scratch copy of the tracked tree with the prototype of iteration 2.
- `target/design2-207/`: the outputs of the runs, `clippy-lib.txt`, `build-tests.txt`, `case67.txt`, `rerun.txt`, `rerun2.txt`, `frozen-inproc.txt`, `fmt.txt`, `clippy-tests.txt`, `clippy-tests2.txt`, `unit.txt`, `build-real.txt`, `real.txt`.
- `target/design1-207/`: what iteration 1 left, as listed above.
- `target/dr1-207/` is not of the designer: the design review left it.

The folder `.pero` in the home folder did not exist at the start of iteration 2 and does not exist at its end.
