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
