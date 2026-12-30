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

## Design 2

Design, iteration 2 of at most 3. It resolves `design-review-1.md` (commit bdfa944): 2 P2 and 3 P3. No statement and no case has a new number. Added: statement RL10, case 58 (kind A, placed after case 30), and part 12.1 of the specification. No assumption changed; the entry of A12 in `docs/open-questions.md` now names every specification whose notes it passes on.

### The findings, one line each

| Finding | What changed, and where |
| --- | --- |
| 1, P2: no case can fail for unusable addresses outside the scope of a request | New case 58 on the new seed `OUT` (`test-cases.md`, “Seeds”): `RUNS` with `S + 1` unusable addresses of `system` between `S1` and `PB` and `S + 2` of `nightly-sync` of `team` between `PB` and `PA`. Eight requests whose scope holds neither group are never cut (seven walks and the list of `dave`), two walks are cut by the group of `team` alone, and the walk of `carol` without a space is cut by both. New statement RL10 (`spec.md`, section 6): an address outside the scope is no candidate and never a `next`; RC3 points to it; sections 4 and 7 name it. `walk` is bounded by the addresses of the scope plus one, as RL8 says (`test-cases.md`, “Safety and waiting” and “Conventions”) |
| 2, P2: the notes addressed to “151” are not all passed on | New part 12.1 of `spec.md`: one table of every note that a merged specification addresses to “151”, 33 rows, each with the task it goes to (151, 158, 159, 300, or a task that the note names itself). The five that the review found missing are in it: 113, section 12; 150, section 12 with A11; 112, N7 and its open question; the NUL rule of 101; the two log notes of 013 and 015. The notes for 158, 159, 300, 152 and 153, 161 and the main session in section 12 got their items, and 12.1 ends with one clause for each of the board lines of 158 and 159. D17, the scope and A12 no longer say “four specifications”; `docs/open-questions.md` names the seven |
| 3, P3: a mark replaced by a run is checked only through its readers | Case 7 has `BASE.unusable_run(&Q1).run(R_Q1) == BASE.run(R_Q1)`; case 12, step 6 has `stub.snapshot() == mid.run(R_DEAD)` with `mid` taken before the call |
| 4, P3: two checks pass when they did not run | Cases 51 and 52 state the exit status that is expected (1; the status 2 fails the check) and each search has a control that must find something |
| 5, P3: `set_run` and 154, V3 | `spec.md`, 5.4 asks for it in the doc comment of `Stub::snapshot`; section 10 lists the comment among the changes of `stub/mod.rs` and says how the sentence of 154, 5.6 reads from this task on; case 56 (kind R) reads the comment |

Two details of finding 1 differ from the seed that the review named, both on purpose. The group of `system` stands between `S1` and `PB`, not right after `XR`: the 28 seconds between `XR` and `Q1` hold at most 27 addresses of a second each, so the group fits there only while the constant is below 27, and the cases promise to hold for any value of it (`OUT` holds below 50 000). The group of `team` has `S + 2` addresses, not `S + 1`: then it fills a window of the limit 1 alone, and a stub that forgets the workflow of a request is told from the right one by four requests, one of them with `active`, where `S + 1` gave one.

Three references of the review are other section numbers in the files: the notes of 101 are its section 10 (the review says 12), those of 015 its section 10 (the review says 12), and the note of 013 on the message of B13 is finding 22 of its design review 2.

### Counts, and what is new or changed

- Cases: 58, which are 40 A, 8 U, 5 C, 4 R, 1 I. New: 58. Changed in place: 7, 12, 51, 52, 56. The convention `walk` changed its bound, which touches no expected value of cases 22, 28 and 29.
- Statements: 49. New: RL10. Changed in place: RC3 (a clause that points to RL10). Decisions 18 and assumptions 13, as before.
- Sections of `spec.md` with other changes: the head; section 1 (out of scope) and D17 (which notes go away); 5.4; sections 4, 7, 10 and 11 (one line each); section 12, with the new 12.1; A12 in section 13.

### No frozen line of another task must change

As in design 1. Nothing of design 2 touches a target of another task: case 58 is in the new target `api_stub_runs`.

### What the prototype of design 2 showed

A second scratch crate, `target/design2-151/proto/` (441 lines, a path dependency on `pero-contracts` alone): the model of `run_list` with the scope of a request, written from RL2, RL4, RL6 and RL10, over the seed `OUT`, with `RunId::new` and `RunRef::list_order` of the contracts. It is a model, not the stub. Built offline three times and run three times, each with the exit code 0 and nothing on standard error; the last output is `target/design2-151/proto-out3.txt`.

- The expected values of case 58 are its output. The eleven requests of the case give those answers for the slack 0, 1, 2, 3, 5 and 32; the program asserts the formulas for each.
- For each of those values: the two groups stand where “Seeds” says; every `next` is an address of the scope of its request; no answer of the eight requests whose scope holds neither group is cut; and no walk has more answers than its scope has addresses, plus one.
- Two wrong stubs, compared by what is on the wire (the runs and the `next` of every answer). One that counts the unusable addresses of every space and workflow differs from the right one in ten of the eleven requests; one that keeps the space and forgets the workflow differs in four. With the slack of today, for example: `erin {"limit":1}` gets `[Q1]` next `far(2)` from the first, and `carol` for `portal-export` gets `[PB]` next `near(2)` from the second.

What that does not show: the wrong stubs are the two of the review as I read them, not every stub that could be wrong; and the program was not run against the reviewer’s model.

### How the notes for “151” were found

`grep` for “151” as a number of its own over every `.md` file under `tasks/` but this task’s folder (248 lines) and over `docs/open-questions.md` (27 lines), kept in `target/design2-151/mentions-tasks.txt` and `mentions-oq.txt`. Every line was read. What is no note: case numbers and line numbers (100, 101, 102, 016, 122, 135), a commit hash (011, 012), and dependency lines. Each note was then read at its place in the specification that holds it.

### What was run, and what was not

- Run, all in the task worktree, each under a time limit: the searches above; `git status`, `git log`, `git show board:tasks/board.md` into the scratch folder, to read the lines of 158 and 159; the prototype of design 2 (above); the scratch scripts `spec_patch.py`, `spec_patch2.py`, `cases_patch.py` and `oq_patch.py`, which made the edits by exact replacement and stop when a text is not found once; `final_check.py` (58 cases, each number once, with the counts above; 49 statements, each named by a case and in the table; the assumptions of `spec.md` and of the open questions with the same numbers; every named text defined and used); the `grep` commands of cases 51 and 52 on the tree of today, to see the statuses 1 and 2 and that the control of case 51 finds its five lines in `crates/pero-access/src/`.
- Not run: `scripts/check.sh`, a build of the workspace, and every test target. The design changes no file under `crates/` or `tests/`.

### Leftovers

Scratch, inside the task worktree and ignored by git. `target/design2-151/` (756 KB): `board.md` and `board.err`; `mentions-tasks.txt`, `mentions-oq.txt` and `mentions.err`; `gen/` with the five scripts named above; `proto/` with `Cargo.toml`, `Cargo.lock` and `src/main.rs`; `proto-build.log`, `proto-build2.log` and `proto-build3.log`; `proto-out.txt`, `proto-out2.txt` and `proto-out3.txt`; the empty `proto-err.txt`, `proto-err2.txt` and `proto-err3.txt`; and the logs `spec-patch.log`, `spec-patch2.log`, `cases-patch.log`, `oq-patch.log`, `oq-patch2.log`, `patch-proto.log`, `patch-proto2.log`, `final-check.log`, `clean.log` and `clean1.log`. `target/design1-151/` (808 KB) is as “Design 1” lists it, without its build output.

The build output of both prototypes was cleared with `cargo clean --manifest-path <its Cargo.toml> --target-dir <its build folder>`: 214 MiB of design 2 and 354 MiB of design 1. Nothing was removed in another way, and nothing of another session was touched: `target/dr1-151/` of the reviewer is as it was. `cargo clean` in the worktree clears the rest. No process of this session is left running (`pgrep -fl design2-151` and `pgrep -fl design1-151` find none).
