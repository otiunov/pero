# 159-api-stub-run-changes: notes

## Design 1

Written by the designer, step 1, iteration 1. The result is `spec.md`, `test-cases.md` and the section `159-api-stub-run-changes` of `docs/open-questions.md`.

### The decisions in short

- The four commands record what the daemon records on accepting them, and nothing happens after: a start and a rerun add one run, a resume and a cancel add one request (`spec.md`, D1).
- A created run is `queued`, has its two documents and its copy, no step state and no `source_root` (D2, D3, D10).
- The run id is `RunId::new(now, entropy)`: the clock is read once, the entropy comes from the new `Seed::entropy` and counts up; after `RUN_ID_TRIES` (16) taken addresses the answer is `internal` (D4, D5).
- The interval of a started run is the empty interval at its creation, for every workflow (D6). The limit on parallel runs is a count of unfinished runs (D7). A finished run is the base of a rerun, and a rerun gets the defaults of the parameters (D8, D9). These three are models of what 210, 211 and 203 own: *shown*, with *default* points for the seeds of clients.
- A resume and a cancel follow the letter of 013 (D12). No variant of `SeedError`, no dependency, no split (D16, D18, D21).
- Unit case 44 of 151 is extended in this task (D20; `spec.md`, UT5).

### Unmerged work

- 032 was merged on main (723da82) while this design was written. The task branch is still at dcafbb5. The design is written on the contract of 723da82; the branch has to be updated with main before step 2a. This session did not merge and did not switch a branch.
- 200 (`task/200-engine-core`, e8d493b) was read, not needed: `spec.md`, section 7 lists where the stub does less than it.

### What was run

All of it in the task worktree or in the scratch copy below it. Nothing ran in the main checkout.

- `ls -d ~/.pero` at the start and at the end: no such directory, both times.
- `df -h` of the data volume before the build: 58 GB free.
- A scratch copy of main 723da82: `git archive --format=tar origin/main` into `target/design1-159/main.tar`, unpacked into `target/design1-159/copy/`. One file was added there, `crates/pero-api/src/tests/proto159.rs`, with one `mod` line in `tests.rs` of the copy.
- `cargo test -p pero-api --lib proto159 -- --nocapture` in the copy, twice (the second time for the test `proto159_more`); both passed. The outputs are `target/design1-159/proto-run-1.txt` and `proto-run-2.txt`. What the prototype did:
  - printed `RunId::new` for the entropies of the cases (0, 1, 2, 15, 16, 35, 36, 942 734 gives `k7f2`, 1 679 616 gives `0000` again, `u32::MAX` gives `41z3`);
  - put every workflow text of `test-cases.md` through `pero_workflow::parse` and `pero_workflow::check_bytes`: each reads, has no finding, and has the size, the hash, the limit and the parameters that the file states;
  - called `ParamDef::check_value` for the values of the cases: the two messages of `ParamValueError` are those of unit case 46, a NUL in a text value is accepted by it, and `2.5` is accepted for a number;
  - built every run that the cases expect through the builders of 151 and printed `RunSummary::new` and `RunDetail::new` of each: the texts and the formulas of “Values” are those outputs;
  - put every body of case 5 through `decode_request`: each is refused with the status 400, and the bodies that the other cases send read;
  - printed `size_of::<SeedError>()`: 112.
- `cargo clean` in the copy, at the end: 640.6 MiB removed.
- Searches with `grep` over `tests/acceptance/tests/` for the names of the four commands, `does not serve`, `unavailable`, `503`, `entropy`, `SeedError::` and `COMMANDS` (`spec.md`, section 10), and `git diff --stat dcafbb5 origin/main` for what 032 changed.

### What was only read

- The four commands themselves were not prototyped: no code of them was written or run. The model of `spec.md`, section 6 was walked by hand for every case of `test-cases.md`.
- That the search of the source counts five places that read the clock (UT3) follows from the structure that the specification asks for, not from a run.
- 200, 032, 151, 154, 155, 156, 158, 013, 016, 012, 020, 101, 110, 140 and the concept were read; `docs/later.md` only for the two lines that name a run for a period and `run_after`.
- The values of the vars of `sandbox` in a created run (`VS` of `test-cases.md`) follow 154, Q8 and the run `Q1` of 151; no stub computed them in the prototype.

### One command that went wrong

One `grep` call had a pattern with backticks inside double quotes, so the shell ran the words between the backticks as commands. Five were not found. The sixth, `PP`, is a program that the system has on its path: it ran without arguments, printed `No input files specified` and changed nothing. The search was repeated with the pattern in single quotes.

### Leftovers

- `target/design1-159/` in the task worktree: `main.tar`, the unpacked `copy/` with the prototype file, and the two output files. It is under `target/`, which git ignores, and nothing of it is committed. `cargo clean` in the worktree removes it with the rest of `target/`; this session ran no `rm`.
- A file that the harness of the session wrote outside the repository for a long command output is not under the control of this session.

### For the design reviewer

- The points for the person are at the end of the section of `docs/open-questions.md`: the interval of a manual run, the parameters of a rerun, the limit and a run that needs attention, `internal` from the stub, and 032.
- No row of the board is asked for: no split and no contracts task.

## Design review 1

Written by the design reviewer, step 2, iteration 1. The result is `design-review-1.md`, which also says what was run.

### Leftovers

- `target/dr1-159/` in the task worktree: `main.tar` (main at 5390cdd), the unpacked `copy/` with the scratch test `crates/pero-api/src/tests/dr159.rs` and its `mod` line, `200-spec.md`, `forward.rs` and `unit-stub.rs` (files read from other branches with `git show`), and `test-1.txt` (the output of the one test run). The build output of the copy was removed with `cargo clean`. The folder is under `target/`, which git ignores, and nothing of it is committed. `cargo clean` in the worktree removes it with the rest of `target/`; this session ran no `rm`.
