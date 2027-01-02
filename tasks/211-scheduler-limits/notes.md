# 211-scheduler-limits: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section “211-scheduler-limits” of `docs/open-questions.md`.

The scope text was the row of the board with the notes of the code reviews, and the addition from the design of 208 that the main session sent while the design was in work.

### Where each part of the row went

| From | In the specification |
| --- | --- |
| The row itself: global limit, pools shared with the parent, parallel runs with skip or a queue of one | Sections 5.3, 5.4, 5.5 and 5.7 |
| 200 design review 1, finding 5: fill `Gate` without changing it | Section 4.2; section 7 |
| 200 design review 1, finding 6: the seam for skip on R9, values read apart from the run’s version | D3, section 4.5, A7, K2 |
| 202 design review 1: a request for every hook or notification command; does it take a global place | D5, L7, A1 |
| 203 design review 1: `run_again` and `step_again`; the kept run permit; the order at a recovery | L23 to L31, D10, D11, K3 |
| 205 design review 1: a check is part of its step | E4 |
| 204 design 2: queued and cancelling runs, a run of a space that is not configured | L3, L16, L31, X5, X7, K7 |
| 207 design 1: a rerun is a queued run like any other; decided by the caller | D12, section 4.5, A9 |
| 208: a resume | Section 7 |
| 210: `StartRuns` around the engine, `Skipped` before `start_run`, `Run` for the queue | Section 4.4, L39 to L43 |
| Code review of 210: answer at once, `Skipped` and not `Err`, one entropy value, the unit tests of findings 2 to 6 | L40, L43; section 9.4 takes findings 2 and 4 |

### What was read and what was run

Read: `docs/concept.md` and `docs/later.md`; the crates `pero-engine` (gate, engine, run task, close, pending, held, adopt, cancel, the start of rerun), `pero-scheduler`, the spaces of `pero-config`, the API types of the contracts; the cited statements of the specifications of 200, 202, 203, 204, 207 and 210 and the code review of 210; the frozen support files of `engine_core`, `engine_adopt`, `engine_cancel` and `scheduler_schedule`. The specification of 208 was not read; the design rests on the text that the main session sent for the row.

Run, all on macOS and all in a scratch copy of the tracked tree under `target/design1-211/tree/` (exported with `git checkout-index`), with the build folder `target/design1-211/build/` and `--offline`; nothing was built or run in the worktree itself and no tracked file was edited for the prototype:

- `cargo test -p pero-scheduler --offline probe`: first run 4 passed and 4 failed, by a mistake of the probe (the workflow text had `max_runs` outside the block `concurrency`); second run 8 passed.
- `cargo test -p pero-acceptance --test ops_wire_prune case_67 --offline`, alone and before any other acceptance target: 1 passed.
- `cargo test -p pero-acceptance --test probe211 --offline`: first run 1 passed and 2 failed, by a mistake of the probe (the step states of the second seeded run kept the first run id); second run 3 passed.
- `cargo clean` of the scratch build: 9,932 files, 1.8 GiB removed.

What the probes show and what nothing shows is section 16 of the specification. The two mistakes of the probe went into the documents: the specification and the test cases say that `max_runs` and `on_overlap` are members of the block `concurrency`, and the test cases say that a second seeded run carries its run id in its state, its context and each of its step states.

No `pero` binary was started by hand, `pero prune` was not run, no container was used, and nothing was pushed. `ls -d ~/.pero` found nothing at the start and at the end; `pgrep -fl "pero wrapper"` found nothing after the runs. Free disk before the builds: 96 GiB. No command was refused.

## Leftovers

Only `rm` could remove these; they lie in the worktree’s `target/`, which git ignores:

- `target/design1-211/tree/`: the scratch copy of the tree with the prototype (`crates/pero-scheduler/src/limits.rs`, the additions to `start.rs`, `error.rs` and `lib.rs`, and `tests/acceptance/tests/probe211/main.rs`);
- `target/design1-211/probe1.log` to `probe4.log` and `case67.log`: the outputs of the runs.

The build folder `target/design1-211/build/` is gone: `cargo clean` removed it whole.
