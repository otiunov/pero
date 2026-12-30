# 151-api-runs: notes

## Design 1

Design, iteration 1. The session was paused once by the person and resumed; the commit `8cf0bc9` holds the unfinished state of the pause, and this section replaces the notes of that commit. The design is complete and ready for review.

### What was written

- `tasks/151-api-runs/spec.md`: 13 sections, 18 decisions (D1 to D18), 48 statements, 13 assumptions (A1 to A13).
- `tasks/151-api-runs/test-cases.md`: 57 cases: 39 A, 8 U, 5 C, 4 R, 1 I. Every statement has a case; the table “Statements and their cases” at its end is the index.
- `docs/open-questions.md`, section `151-api-runs`: A1 to A13 with the same numbers, three points for the person to decide, one question passed on, and five points for information.
- No file under `crates/` or `tests/`, and no file of another task’s folder.

### The split, for the main session

The board line does not fit one pull request (`spec.md`, section 11, with the measurements). This task keeps the runs of the seed, `Stub::set_run`, `run_list` and `run_show`. Proposed, in the form of the board, to be added only after the design reviewer has agreed:

| Id | Part (crate) | Scope | Depends on |
| --- | --- | --- | --- |
| 158-api-stub-run-log | API, CLI, MCP | Split from 151 by its design: `run_log` of the stub engine of `pero-api` (the log of a seeded attempt, tail, search, the read from a position on, the cut forward read of note 151.5 of 021, following a log that a test lets grow) | 151 |
| 159-api-stub-run-changes | API, CLI, MCP | Split from 151 by its design: `run_start`, `run_rerun`, `run_resume` and `run_cancel` of the stub engine of `pero-api` (what the daemon records when it accepts each command and nothing after it) | 151 |

The full scope texts are in `spec.md`, section 11. 158 and 159 do not depend on each other. 152-cli would depend on `158, 159, 155` in the place of `151, 155`; 153 (`152`), 155 (`156, 023`) and 161 (`160, 016`) keep their lines; 300 depends on none of the three.

### The six points of the launch message, in short

1. **What a stub may model.** Runs do not execute (D1). A run is the documents that a test stated through three builders with private fields (D2, 5.2); the stub derives nothing from them. `Stub::set_run` is how a test moves a run on (D8). What `run_start`, `run_rerun`, `run_resume` and `run_cancel` change is 159’s; section 12 passes on what this design would say about them. Every statement carries a tag, `[frozen: …]`, `[shown]` or `[default: 5.7]` (FS1), and an acceptance case checks no shown statement (FS2).
2. **`run_list`, `run_show`, the log.** `run_list` is the page of 114 in memory, with the public constant `RUN_LIST_SLACK` and `Seed::unusable_run`, so that a seed of a few addresses leads to the cut answers of note 151.5 of 021 (D6, D7, RL1 to RL9). `run_show` answers from the copy that the run carries (D4, RH1 to RH4). The step log, with following in a model that has no time, is 158’s; the note for 158 says how a test drives a follow with `set_run` and without real time.
3. **Access.** Both commands need `reader` and pass `pero_access::admit` (D9, RC1 to RC5): `unauthenticated` for an unknown user id, `not_found` for a space that the caller does not see, never `forbidden`. The eight cells of the two rows are in section 4, each with its statements, and in the table “The cells, case by case” with its cases. Who started a run and who sent a request are what the seed states (RC5).
4. **The seed.** `Seed::run`, `Seed::unusable_run`, `Seed::run_seed`, and two more steps of the check with `SeedError::RunCopy` and `SeedError::RunName` (5.3, 5.4, RS7 to RS10). A seed without runs behaves as before (RG6; 154, Q10 stays: the loads of `daemon_status` are those of the seed). Later tasks build runs through the builders; 5.7 says what a later task may change and what it keeps.
5. **Time and randomness.** No code of this task reads the clock or needs a random number (D10): the run id of a seeded run is in the address that the test gives. The clock and the entropy of a run that a command creates come with 159, and the note for 159 says how they come in from the test.
6. **A test double.** D13 and RG7: 154, M1 to M3 hold as they stand, no file of the crate `pero` names the stub, and case 50 looks for its symbols in the built binary.

### What became of the notes that earlier tasks left for 151

| Note | What this design does with it |
| --- | --- |
| 021, notes 151.1 to 151.4 and 151.6 | Not carried out: they are about a backend over the state store, and the stub reads no file (D17, A12). Passed to 300, or to a task of its own if the person wants one. The stub answers as a daemon that follows 151.1 would |
| 021, note 151.5 | Kept for `run_list`: an answer with no run and a `next`, and one whose `next` is not its last run (cases 24 to 27). The cut forward read of `run_log` is 158’s |
| 021, note 151.7 | Kept: no case calls `set_run` between two answers of a walk, and none expects a run that appears in between to be absent or present (RL8, FS2, case 54) |
| 114, section 12; 112, N1 to N6; 110, section 12 | As 151.1 to 151.4: for the code over the state store (D17). Of 110, “an address can have no run, and one damaged document must not fail a list”, the stub shows the first half as an unusable address (D6) |
| 154, the note “151”, N1 to N3 and Q10 | N1 is replaced for `run_list` and `run_show` and stays for six commands (RG1). The runs come into the seed through new functions. Q10 stays (RG6, case 14) |
| 156, code review 2, finding 13 (the search of the source, with the counts 12 and 11) | RU3: comment lines are left out, the list of files is the folder, and the two numbers become a comparison with the number of served commands |
| 150, section 12 and code review 1 (waits without a bound) | RU2: the new unit tests poll a future once and call none of `until`, `rest` and `exchange`; the acceptance helper `walk` is bounded by the number of addresses plus 1 |
| 013, code review 1, finding 5 (nine unguarded places) | FS4: the views are compared with JSON texts of `test-cases.md`, which hold six of the nine places. One (the search `" "`) goes to 158, and two are about no run command |
| 016, B21, B33 and section 11 | B21 kept for `run_list` without a space (RC3). Of B33, “a pause stops no run” is case 35; “refuses no `run_start`” is 159’s |
| 019 and 024 | The stub builds no step result. An `Attempt` is built in one place, so a member that 024 adds is one line and one setter |

### No frozen line of another task must change

`spec.md`, section 10 has the check: no line of `tests/acceptance/tests/api_stub/` or `api_stub_apply/` names a run command, the answer of 154, N1 or a name that this task adds; the tests that expect a refused seed name their variant. The acceptance tests of this task are a new target, `tests/acceptance/tests/api_stub_runs/`. The check was made at the branch point e03e266 and repeated against main 18f3b9d: its one new commit, 019, touches none of the files that the design stands on.

### What the prototype showed

A scratch crate under `target/design1-151/proto/`, with `pero-contracts` and `pero-workflow` of the worktree as path dependencies and `serde_json`. It is a model written from the statements of `spec.md`, not the stub. Built offline five times and run five times, each with the exit code 0 and nothing on standard error; the last output is `target/design1-151/proto-out5.txt`.

- Every workflow text of the cases reads with `pero_workflow::parse` and has no finding of layer 1 with `check_bytes`; `UNREAD` does not read. The sizes and hashes of “Values” are those it printed, and a script compared them again with SHA-256 of the texts.
- The JSON texts of “Values” (29 spliced by a script, 4 written by hand and compared) are `RunSummary::new` and `RunDetail::new` of the documents that the prototype built from the builder calls of “Seeds”.
- The model of the list with the slack 2: the seven families of lines hold for the limits 1 to 5; the walk rule (RL8) holds for all 88 573 lines of up to ten marks over a run, an unusable address and an active run, in both modes, with the limits 1 to 4, and for the four lines of case 29 with the limits 1 to 5; the largest limit ends with three unusable addresses after 500 runs and is cut with four.
- The 18 runs that the cases give to a stub are none of the list that ends RS10.
- The 11 bodies of `run_list` and the 7 of `run_show` that cases 15 and 38 call bad are refused by `decode_request` with 400; a body of `MAX_REQUEST_BYTES + 1` letters is `too_large`; the 12 good bodies read, with the limits 50, 1 and 500.

What that does not show, for the reviewer: the texts were written by the same reading of RS1 to RS5 as the specification, so a statement that is wrong about what a builder gives would be wrong in the text too. The texts were checked against the contract functions, not against a second reading.

### What was run, and what was not

- Run, all in the task worktree, each under a time limit: `git status`, `git log`, `git diff --name-only e03e266 main`; `grep` and `wc` over the frozen targets `api_stub` and `api_stub_apply` and over `crates/pero-api/src`; the scratch prototype (above); the scratch scripts `values.py`, `splice.py`, `patch1.py` and `patch2.py`, which read the prototype output and rewrote `test-cases.md` and `spec.md`; a scratch check (`final_check.py`) that the cases are numbered 1 to 57 with the counts above, that the assumptions of `spec.md` and of `docs/open-questions.md` carry the same numbers, that every statement is named by a case and stands in the table, and that every named text is defined and used.
- Not run: `scripts/check.sh`, a build of the workspace, and every test target. The design changes no file under `crates/` or `tests/`.

### Leftovers

Scratch of this design, all inside the task worktree and ignored by git, under `target/design1-151/` (325 MB, of which 324 MB are build output): `board.md` and `board.err`; `gen/` with `values.py`, `splice.py`, `patch1.py`, `patch2.py` and `final_check.py`; `proto/` with `Cargo.toml`, `Cargo.lock` and `src/main.rs`; `build/`, the build output of the prototype; `proto-build.log` and `proto-build2.log` to `proto-build5.log`; `proto-out.txt` and `proto-out2.txt` to `proto-out5.txt`; the empty `proto-err.txt` and `proto-err2.txt` to `proto-err5.txt`; `splice.log`, `patch1.log`, `patch2.log`, `patch3.log`, `names.log` and `final-check.log`. Nothing of it was removed: no session runs `rm`. `cargo clean` in the worktree clears all of it. No process of this session is left running (`pgrep -fl design1-151` finds none).
