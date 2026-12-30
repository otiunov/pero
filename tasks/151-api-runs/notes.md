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

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` as design review 2 approved them. **The tests have never run against an implementation**: none of the items that the task adds exists, the target does not compile in the workspace, and that is expected. What they did run against is a stand-in of my own (below), which is no implementation.

### One point for the main session before development: a frozen line of 154 and the linter

The design says that no frozen line of another task must change. I found one that does not survive the specification as it stands, and I stopped on it: I changed nothing for it and decided nothing.

- `SeedError::RunCopy` of `spec.md`, 5.4 has the members `space`, `workflow`, `run_id` and `source: pero_workflow::ParseError`. That is 24 + 24 + 24 + 56 = 128 bytes, and it makes `SeedError` 128 bytes; today it is 112 (measured with `size_of` in the scratch stand-in: `target/acc-151/out/standin-sizes.txt`).
- 128 bytes is the default threshold of the lint `clippy::result_large_err`, and the workspace sets no other (`clippy.toml` has no `large-error-threshold`). `scripts/check.sh` runs `cargo clippy --workspace --all-targets --locked -- -D warnings`, so every function that returns `Result<_, SeedError>` becomes an error of the check.
- One such function is frozen by 154: `tests/acceptance/tests/api_stub/support.rs`, line 313, `pub fn new_stub(seed: Seed) -> Result<Stub, SeedError>`. Linted against an error type with the two variants of 5.4, that target has exactly this one error (`target/acc-151/out/standin-clippy-154.txt`); it has none today. The target of 156 has no such function.
- In `crates/pero-api/src/stub/mod.rs` the same lint will name `Stub::new`, the private `check` and the new `set_run`. That is the developer's file, but the specification says nothing of it.

So with 5.4 as approved the check cannot be green unless something outside what section 10 lets the task touch changes. The ways that I see, none of them mine to take: the variant gets a smaller shape (for example a boxed source), which changes 5.4 and the tests that name `source`; or the workspace `clippy.toml` gets a `large-error-threshold`; or `tests/acceptance/Cargo.toml` allows the lint for the acceptance crate; or the line of 154 changes through a specification review of 154. The new target of this task is clear of it either way: no function of it returns `Result<_, SeedError>`.

### The merge of main

`git merge origin/main` (main 18f3b9d, task 019) into the branch at 4cc2577: clean, commit af3731f, 26 files, none of them of this task. After it the branch differs from main in no file under `tests/acceptance/` but those listed below.

### Files, for the freeze

All new, all under `tests/acceptance/tests/api_stub_runs/`; the target is found by Cargo from the folder.

- `main.rs`: the rules of the target and the list of the modules.
- `support.rs`: the conventions of the test cases.
- `values.rs`: the texts of “Values”.
- `seeds.rs`: the section “Seeds”.
- `builders.rs`, `seed.rs`, `value.rs`, `callers.rs`, `list.rs`, `cut.rs`, `scope.rs`, `show.rs`, `socket.rs`: the tests.

Nothing else under `tests/acceptance/` changed: not `Cargo.toml`, nothing under `src/`, no line of `api_stub/` or of `api_stub_apply/`. `Cargo.lock` did not change. `values.rs` was written by a scratch script (`target/acc-151/gen/values.py`) that takes the 36 named texts from `test-cases.md` as they stand, checks every size and hash that the test cases state, and copies the eight values of 154 and 156 from the frozen files line for line; run again at the end, it gives the committed file.

### The cases and their tests

Kind A in `test-cases.md`: the cases 1 to 39 and 58, which is 40, the designer's count. One test each, 40 tests, none left out.

| Case | Test | File |
| --- | --- | --- |
| 1 | `case_01_a_new_run_is_a_scheduled_run_with_the_documents_of_rs1` | `builders.rs` |
| 2 | `case_02_the_setters_of_a_run_set_their_members_and_the_last_shape_decides` | `builders.rs` |
| 3 | `case_03_parameters_and_variables_are_set_by_name_and_the_later_call_wins` | `builders.rs` |
| 4 | `case_04_requests_stand_in_the_order_of_the_calls_and_steps_in_the_order_of_their_keys` | `builders.rs` |
| 5 | `case_05_a_step_and_an_attempt_hold_what_their_setters_were_given` | `builders.rs` |
| 6 | `case_06_two_builder_values_are_equal_exactly_when_they_were_given_the_same_values` | `builders.rs` |
| 7 | `case_07_a_seed_holds_a_run_a_mark_or_nothing_at_an_address` | `seed.rs` |
| 8 | `case_08_a_run_in_a_space_that_is_not_defined_is_refused_after_the_steps_of_154` | `seed.rs` |
| 9 | `case_09_a_run_whose_copy_does_not_read_or_names_another_workflow_is_refused` | `seed.rs` |
| 10 | `case_10_a_seed_with_what_the_two_steps_do_not_check_is_accepted` | `seed.rs` |
| 11 | `case_11_a_stub_made_from_a_snapshot_answers_as_the_stub_does` | `value.rs` |
| 12 | `case_12_set_run_puts_a_run_in_the_place_of_what_the_state_holds_at_its_address` | `value.rs` |
| 13 | `case_13_a_refused_call_of_set_run_changes_nothing` | `value.rs` |
| 14 | `case_14_the_runs_of_a_seed_change_nothing_that_the_other_commands_answer` | `value.rs` |
| 15 | `case_15_the_request_is_read_before_the_caller_and_the_space_before_the_run` | `callers.rs` |
| 16 | `case_16_a_space_that_the_caller_does_not_see_is_not_found_and_any_level_passes` | `callers.rs` |
| 17 | `case_17_without_a_space_the_list_holds_the_runs_of_the_spaces_of_the_caller` | `list.rs` |
| 18 | `case_18_the_scope_is_the_space_and_the_workflow_of_the_request` | `list.rs` |
| 19 | `case_19_with_active_the_list_holds_only_the_runs_that_are_not_finished` | `list.rs` |
| 20 | `case_20_after_is_compared_by_the_list_order_alone` | `list.rs` |
| 21 | `case_21_an_answer_holds_at_most_the_limit_which_is_50_without_one_and_never_above_500` | `list.rs` |
| 22 | `case_22_a_seed_without_an_unusable_address_leads_to_full_answers_and_an_end` | `list.rs` |
| 23 | `case_23_as_many_unusable_addresses_as_the_slack_bring_no_cut` | `cut.rs` |
| 24 | `case_24_a_cut_answer_can_hold_no_run_and_a_next` | `cut.rs` |
| 25 | `case_25_the_next_of_a_cut_answer_need_not_be_its_last_run` | `cut.rs` |
| 26 | `case_26_a_cut_answer_can_hold_fewer_runs_than_the_limit_or_look_full` | `cut.rs` |
| 27 | `case_27_a_walk_can_end_with_an_answer_that_holds_no_run` | `cut.rs` |
| 28 | `case_28_with_active_unusable_addresses_are_candidates_and_finished_runs_are_not` | `cut.rs` |
| 29 | `case_29_a_walk_gives_every_run_of_the_request_once_in_the_list_order` | `cut.rs` |
| 30 | `case_30_run_list_has_no_error_of_its_own_and_changes_nothing` | `list.rs` |
| 58 | `case_58_addresses_outside_the_scope_of_a_request_have_no_part_in_its_answer` | `scope.rs` |
| 31 | `case_31_a_run_is_shown_from_its_documents_its_copy_and_its_step_states` | `show.rs` |
| 32 | `case_32_every_run_is_shown_with_the_steps_of_its_own_copy` | `show.rs` |
| 33 | `case_33_a_run_keeps_its_copy_after_an_apply_of_its_workflow` | `show.rs` |
| 34 | `case_34_the_runs_of_a_deleted_workflow_stay_and_are_shown_and_listed` | `show.rs` |
| 35 | `case_35_a_pause_and_a_resume_change_nothing_that_the_two_commands_answer` | `show.rs` |
| 36 | `case_36_an_address_without_a_run_is_not_found_with_a_message_that_names_the_run_id` | `show.rs` |
| 37 | `case_37_a_run_is_shown_in_each_of_the_six_statuses` | `show.rs` |
| 38 | `case_38_the_two_commands_answer_the_peer_of_the_connection_on_the_socket` | `socket.rs` |
| 39 | `case_39_a_run_that_the_test_puts_in_place_is_answered_by_the_server` | `socket.rs` |

The value of `RUN_LIST_SLACK` stands nowhere in the target: `support::slack()` is the one place that names the constant, and every line, family and expected page of the cases 23 to 29 and 58 is computed from it. The message of 5.5 stands nowhere either.

### Where I read the specification one way

1. *The state after a pause (cases 11, 14 and 35).* “The snapshot differs by the paused state” is asserted as a whole snapshot: the seed with `.paused(…)` of the state that 154, W7 fixes for a pause or a resume at `T(0)` by that user. The frozen tests of 154 compare the same way.
2. *The state after an apply and after a delete (cases 33 and 34).* “`RUNS` with the record and the text of the apply” and “`RUNS` without the two workflows” are read through the readers of the snapshot, and not as one equality: the record (the one of 156, AP5: version 4, the hash of `YM2B`, `accepted_at` `T(100)`, `bob`, through `apply`), the text, every one of the nine runs with `run_seed`, and the other workflows as they were seeded. This follows 156, F2: the snapshot after a delete holds a removed version that no public function of the seed builds, and nothing is said of a paused state after a delete.
3. *Case 29, “the same for `RUNS_U`”.* Taken with and without `"active":true`, as for the lines.
4. *Case 24.* Beside what the case lists, the answer after the cut answer of `NONE(50)` is asked for too (one run, no next), as for the three small limits.
5. *Case 5.* A few setter checks beyond those that the case lists, all under RS5 and all on values that are given to no stub: for example `not_run`, `reused_from` and `retry_at` each beside a status that does not go with it, where the status must stay as it was given.
6. *`set_run` in a test.* The helper asserts `Ok(())` and, every time, what RV2 says: the snapshot afterwards equals the snapshot before with `.run(run)` applied.
7. *“No next”.* The body has no member `next`; a `next` that is `null` fails the test.
8. *The bound of a walk.* The helper fails before it would send request number `n + 2`, with `n` counted from the addresses that the helpers of the target gave the seed; a walk on a seed that was built without them is a failure, not an unbounded walk.
9. *The statuses of the two commands.* `list`, `show` and `post` of the socket cases fail on a status outside 200, 400, 401, 404 and 413, also where the case then expects something else.

### What was checked

- `cargo metadata --locked`: the manifest reads, `Cargo.lock` is unchanged, and the acceptance crate has the test target `api_stub_runs` beside `api_stub` and `api_stub_apply`.
- `cargo fmt --all -- --check`: clean.
- `cargo build --workspace --all-targets --locked --keep-going`: one target fails, `pero-acceptance` (test "api_stub_runs"), with 80 errors, and every other target builds. The errors, all for items that the task adds: unresolved imports of `RunSeed`, `StepSeed`, `AttemptSeed` and `RUN_LIST_SLACK` (4); no method `run` (38), `unusable_run` (10) and `run_seed` (16) of `Seed`; no method `set_run` of `Stub` (7); no variant `RunCopy` (3) and `RunName` (2) of `SeedError`. Output: `target/acc-151/out/build-workspace.txt`.
- `scripts/check.sh`: the dashboard steps and the formatting pass; it stops at “rust: linter” with the same 80 errors of the same target and no other (`target/acc-151/out/check.txt`).
- Searches of the target: no `todo!`, `unimplemented!`, `unreachable!`, `println!`, `eprintln!`, `dbg!`, `#[ignore]`, sleep, thread, file or process call; `RUN_LIST_SLACK` is named in `support.rs` alone.

### The stand-in, and what it showed

Scratch, not committed, and no source for the developer: `target/acc-151/standin/`, a small workspace of its own. Its crate `standin-api` re-exports the merged `pero_api` and adds a module `stub` that wraps the merged seed and stub of 154 and 156 and holds the items of this task, written from sections 5 and 6 of the specification alone: the three builders, the runs and marks of a seed, the two checks, `set_run`, and the two commands with the page rule of RL6. Its test crate points at the committed `main.rs` of the new target. I read no prototype of the designer or of the reviewer and no code of the task, which does not exist. It shares my reading of the specification, so it shows that the tests are consistent with that reading and with the texts of “Values”; it does not show that the stub is right.

- The 40 tests compile against it and pass, with the slack of the specification and with the values 0, 1 and 5 in its place, which the stand-in takes as a feature.
- The linter of the workspace, with its `clippy.toml`, is clean on the target as committed (`cargo clippy … --tests -- -D warnings` in the stand-in). It first found eight things in my files, which I changed; one of them is the point about `result_large_err` above.
- 31 faults, each switched on alone in the stand-in: every one fails at least one test with every value of the slack (but the fault “no slack” with the slack 0, which is no fault then), and every one of the 40 tests fails for at least one fault. Among them the two wrong stubs of design review 1: one that counts the unusable addresses of every space fails case 58 alone, and one that forgets the workflow of a request fails case 58 and seven others. The lists are in `target/acc-151/out/faults-*.txt`.
- One thing for information: a stub that shows a run with the steps of the accepted text and not of its copy fails case 12 alone. The cases 32 and 33 do not tell the two apart, because `YM2`, `YM2A` and `YM2B` have the same one step.

### What was not done

No test ran against an implementation of the task. No push, no pull request. I did not read `target/design1-151/`, `target/design2-151/`, `target/dr1-151/` or `target/dr2-151/`.

### Leftovers

Scratch under `target/acc-151/` (2.1 MB), ignored by git: `merge.txt`; `gen/` with `values.py` and `faults.sh`; `standin/` with its three manifests, a copy of `Cargo.lock` and of `clippy.toml`, and two source files; `out/` with the outputs of every command named above. The build folder of the stand-in, `target/acc-151/build/`, was cleared with `cargo clean --manifest-path target/acc-151/standin/Cargo.toml --target-dir target/acc-151/build` (1.8 GiB), and it is gone. Nothing was removed in another way, and nothing of another session was touched. The builds and the check of this step also wrote into the worktree's own `target/`, which `cargo clean` in the worktree clears. No process of this session is left running (`pgrep -fl "api_stub_runs|standin"` finds none).

## Design 3

Step 1 once more, iteration 3 of 3, for the one point of the section “Acceptance tests” above. The branch was at 17479f8 with a clean tree. Nothing under `crates/` or `tests/` was changed.

### The point, in one line

| Point | What changed | Where |
| --- | --- | --- |
| `SeedError::RunCopy` of 5.4 brought `SeedError` from 112 bytes to 128, the size at which `clippy::result_large_err` reports every function that returns the error, a frozen line of 154 among them | The member is `source: Box<pero_workflow::ParseError>`, and the type keeps its 112 bytes. Statement RU5 gives the bound, and unit case 59 holds it | `spec.md`: the head, D19 (new), 5.4 (the member and a paragraph), 5.7 (a clause), RS9 step 7 (three words), RU5 (new), section 10 (the file of RU5 and one more point of the check), section 12 (one point for the main session). `test-cases.md`: the head, the counts, case 9 (a sentence), case 59 (new), the table of statements, the closing section (a point) |

### The decision, and why not the others

The cause of `RunCopy` stands behind a `Box`. It is the one way that stays inside `crates/pero-api`, keeps the cause as `#[source]` and the names in the fields (CLAUDE.md, “Errors”), and leaves the size of the type as main has it, so nothing that returns the error today is touched. Code review 1 of 110 (point 5) names the same shape for a crate that keeps a large error of another crate.

- A `large-error-threshold` in `clippy.toml`, or a lint line in the root `Cargo.toml`: a decision of the whole workspace, so a contracts task, and it moves the line for every error of the daemon to make room for one variant of a test double.
- A lint line in `tests/acceptance/Cargo.toml`: a file that section 10 does not give the task; it takes the lint from the tests of every task and does not reach `Stub::new`, `check` and `set_run` in the crate.
- A change of the frozen line of 154: a specification review of 154, the same three functions left over, and the lint again at every later test helper that returns the error.

`RunName` keeps its shape: it has 96 bytes. `Workflow` of 154 is not touched.

### Measured

The scratch is a small workspace of its own, `target/design3-151/sizes/`, with the pinned toolchain (rustc 1.101.0, clippy 0.1.101) and the versions of the `Cargo.lock` of the worktree, built offline. Its crate `stub` stands for `crates/pero-api`: it holds `SeedError` as lines 441 to 513 of `crates/pero-api/src/stub/mod.rs`, byte for byte, with the two variants of 5.4 after them, and four functions that return `Result<_, SeedError>`: a `Stub::new`, a private `check` and a `set_run`, as the stub has them, and a helper that they call. It has the lint tables of the root `Cargo.toml`. Its crate `acc` stands for `tests/acceptance`: the enum is the enum of another crate there.

| | macOS, `aarch64-apple-darwin` | Linux, `x86_64-unknown-linux-gnu` |
| --- | --- | --- |
| `SeedError` of main, seven variants | 112 | 112 |
| With `RunCopy { …, source: pero_workflow::ParseError }`, design 2 | 128 | 128 |
| With `RunCopy { …, source: Box<pero_workflow::ParseError> }`, design 3 | 112 | 112 |
| Room below 128, design 3 | 16 | 16 |
| `pero_workflow::ParseError`; its `Box` | 56; 8 | 56; 8 |
| `SpaceName`, `WorkflowName`, `RunId`; `ContentHash`; `pero_access::AccessMapError` | 24 each; 32; 56 | 24 each; 32; 56 |

- The sizes for macOS are printed by `std::mem::size_of` in a program that ran (`out/host-sizes-boxed.txt`, `out/host-sizes-unboxed.txt`). A program for Linux does not run on this machine, so for Linux the size is held by `const _: () = assert!(size_of::<SeedError>() == 112)`, which the check for that target compiles, and it is printed by the compiler in a line that does not compile on purpose (`out/linux-probe-boxed.txt`: “found one with a size of 112”; `out/linux-probe-unboxed.txt`: 128). The same two ways give the same numbers for macOS.
- The measurement of the acceptance test author holds: 128 bytes with the shape of design 2, 112 today.
- The largest variant is `Hash` of 154: two names of 24 bytes and two hashes of 32. `RunCopy` has 80 bytes with the `Box`, `RunName` 96, `Workflow` 104. The type may grow to 120 bytes. `Workflow` holds a `ParseError` without a `Box`, so a `ParseError` of 80 bytes, 24 more than today, would bring the type to 128 with no change in this crate; case 59 would then fail here, which is where to look.

The linter, each with `-D warnings`, with `CLIPPY_CONF_DIR` set to the worktree, for the two targets (`cargo clippy --offline --workspace --all-targets`, and the same with `--target x86_64-unknown-linux-gnu`):

- Design 3: clean, exit 0, for both crates and both targets, with no mention of the lint in the output.
- The control, design 2: reported, exit 101, on both targets. In `stub`, four functions (“the largest variant contains at least 128 bytes”); in `acc`, exactly one line, the line of 154 (“the `Err`-variant is at least 128 bytes”), which is what the author found.
- Where the line is: an error of 120 bytes is clean in both crates, and 128 is reported.
- The lint has two measures. An enum of 128 bytes whose largest variant has 120 bytes of members is clean in the crate that defines it and reported in another crate, on both targets. So RU5 bounds the size of the type, which covers both.
- `clippy.toml` of the worktree is read: a call of `std::time::Instant::now` in the scratch is refused as a disallowed method.

The unit test of RU5, as case 59 states it, passes with the shape of design 3 and fails with the shape of design 2, with the message that names 128 bytes (`out/host-test-boxed.txt`, `out/host-test-unboxed.txt`).

### The lines of the written tests: none must change

Checked by compiling the lines themselves, not by reading them. The scratch test `acc/tests/lines.rs` includes, byte for byte as `sed -n` took them at 17479f8 and as `cmp` confirmed at the end:

- `tests/acceptance/tests/api_stub_runs/seed.rs`, lines 158 to 201: `assert_run_copy` and `assert_run_name`.
- `tests/acceptance/tests/api_stub_runs/support.rs`, lines 325 to 352: `chain`, `assert_accepted` and `refused_seed`.
- `tests/acceptance/tests/api_stub/support.rs`, lines 312 to 315: `new_stub`, the line that 154 froze.

Against the enum with the shape of design 3 they compile, the five tests of the file pass, four of which call them, and the linter is clean on them, for both targets. They compile and pass with the shape of design 2 as well, so they are written the same for both.

One correction of the search that the main session passed on: the tests do not reach the cause only through `std::error::Error::source()`. `seed.rs`, line 172 binds the member `source` in the pattern, and line 177 reads `source.to_string()`. With a `Box` that line is unchanged and gives the same text, because a `Box` of an error shows as the error does. The other places skip the member: `value.rs`, lines 235 to 240 and 267, have `..`. Those lines call helpers of the target and could not be included; the scratch has the same three patterns written again by hand. No test builds a value of the variant, and none makes a downcast.

What the `Box` changes for a reader, shown by a test of the scratch: `Error::source()` is present with the text of the `ParseError`; the chain of `chain` is the same text; the member gives the value through a dereference; and a downcast of what `Error::source()` returns names `Box<pero_workflow::ParseError>`, not `ParseError`. `spec.md`, 5.4 says so.

### New and changed

- New: decision D19, statement RU5, case 59 (kind U). No number changed.
- Changed in place: 5.4, 5.7, RS9 step 7 and sections 10 and 12 of `spec.md`; case 9 of `test-cases.md`, which got one sentence and checks what it checked.
- Counts now: 19 decisions, 50 statements, 13 assumptions; 59 cases: 40 A, 9 U, 5 C, 4 R, 1 I.
- `docs/open-questions.md` is unchanged: no assumption changed, and the point is no question of the concept.
- No frozen line of another task must change, now also under the linter (`spec.md`, section 10).
- For the tasks that follow in this crate (155, 158, 159): a variant that one of them adds to `SeedError` keeps RU5 (`spec.md`, 5.7 and section 12).

### What was run, and what was not

- `target/design3-151/gen/run_all.sh`: eighteen commands, one after the other, each under a time limit, with the output of each in `target/design3-151/out/` and the exit status of each in `out/summary.txt`. All eighteen ended as expected: seven with the status 0 and eleven with the status 101, which are the controls and the lines that do not compile on purpose.
- `target/design3-151/gen/patch_design3.py`, `patch_design3b.py` and `patch_design3c.py` made the edits of the two files, each old text found exactly once. `gen/final_check.py`, the check of design 2, gives: 59 cases, each number once; the kinds as the counts line has them; 50 statements, each in the head of a case and in the table; 19 decisions; the assumptions of `spec.md` and of `docs/open-questions.md` equal.
- Not run: `scripts/check.sh`, a build of the workspace, and any test target of the repository. The 40 written tests did not run: the task has no implementation. I did not read `target/acc-151/`, the stand-in of the acceptance test author.

### Leftovers

Scratch under `target/design3-151/` (240 KB), ignored by git: `gen/` with `make_seed_error.sh`, `run_all.sh`, the three patch scripts, `final_check.py` and three text files that `make_seed_error.sh` joins; `sizes/` with the manifests of the scratch workspace, a copy of `Cargo.lock`, the two crates and `acc/tests/extract/` with the lines taken from the repository; `out/` with the outputs. Two files of it are not what a name suggests: `sizes/acc/tests/extract/api_stub_runs_seed_158_200.rs` is a first cut that ended one line early and is used by nothing, and `sizes/stub/src/seed_error_today.rs` was written by a script that was typed into the shell and is not in `gen/`.

The build output, `target/design3-151/build/`, was cleared with `cargo clean --manifest-path target/design3-151/sizes/Cargo.toml --target-dir <worktree>/target/design3-151/build` (5154 files, 648.7 MiB), and it is gone. Nothing was removed in another way, and nothing of another session was touched: `target/acc-151/`, `target/dr1-151/` and `target/dr2-151/` are as they were. No process of this session is left running.

## Development 1

Step 3, iteration 1, on the branch at b2f15f0 (main 18f3b9d merged). Everything is inside the files of `spec.md`, section 10.

### Files

| File | Lines | What |
| --- | --- | --- |
| `crates/pero-api/src/stub/runs.rs` (new) | 380 | The three builders `AttemptSeed`, `StepSeed`, `RunSeed` (5.2, RS1 to RS6) |
| `crates/pero-api/src/stub/list.rs` (new) | 154 | `run_list` and `run_show` (RL1 to RL10, RH1 to RH4), the message of 5.5 |
| `crates/pero-api/src/stub/mod.rs` | 1092 (was 915) | `RUN_LIST_SLACK`; the runs of the seed with `Seed::run`, `unusable_run`, `run_seed`; steps 6 and 7 of the check; `SeedError::RunCopy` and `RunName`; the definitions of the copies in the state; `Stub::set_run`; the list of `not_served!` (six); the doc comments of the module and of `Stub::snapshot` |
| `crates/pero-api/src/lib.rs` | 19 | The doc comment of the crate |
| `crates/pero-api/src/tests/stub.rs` | 1790 (was 1687) | RU1 (six and thirteen), RU3 (the search of the source), RU4 (nine messages), RU5 (case 59) |
| `crates/pero-api/src/tests/stub_runs.rs` (new) | 608 | The unit cases 43 to 47 and three tests for finding 6 of design review 2 |
| `crates/pero-api/src/tests.rs` | 843 | One line, `mod stub_runs;` |

No manifest and no line of `Cargo.lock` changed. Nothing under `tests/acceptance/` changed.

### Structure

- A builder holds the documents themselves. `AttemptSeed` holds an `Attempt`; `StepSeed` holds the members of a step state and builds the `StepState` for a run id in one private function; `RunSeed` holds a `RunState`, a `RunContext`, the text of the copy and a map of `StepSeed` by `StepKey`. Each of the six documents is built in one place of `runs.rs`, named at the head of the file (case 56). `StepResult` is not named. Equality is derived, which is RS6 because every setter overwrites or appends a member.
- The seed holds one map from `(space, workflow, run id)` to a run or a mark. That order is the order of step 7 of RS9; the list order is made in `list.rs` with `RunRef::list_order`. A run is boxed inside the map so the two forms of an entry do not differ much in size.
- `Seed::check` of 154 is unchanged. A second function, `check_runs`, makes steps 6 and 7 after it and returns the definition of every copy; `Stub::new` calls one after the other (RS8). One function, `read_copy`, parses a copy and compares its name, for `Stub::new` and for `set_run`: `pero_workflow::parse(` stands in two places of the module.
- The state keeps the definitions of the copies beside the seed. `set_run` takes the lock once, checks the space, reads the copy and only then inserts both (RV2 to RV4). `run_show` reads the kept definition and parses nothing.
- `run_list`: one function, `in_scope`, decides whether an address is in the scope, for runs and for marks alike and before the window is counted; `active` then drops finished runs only; `after` is compared by the list order; the candidates are sorted and `page` examines the window and ends full, end or cut (RL6). The window is computed in `usize` with saturating additions.

### Departures from the specification

None in behaviour or interface. Two things a reader may ask about:

- `json_of` in `runs.rs` turns a `ParamValue` into its JSON value by matching its three variants and does not call `serde_json::to_value`, which returns a `Result` that the code could only unwrap. The value is the same: the `Serialize` of `ParamValue` writes exactly these three.
- For a request that names a space the scope that `admit` returns holds that space alone, so the comparison with `request.space` in `in_scope` is redundant today. It is kept so that the function is the whole rule of RL2 by itself.

### Where a test and the specification disagreed

Nowhere. The 40 frozen tests passed on their first run against the implementation.

### Finding 6 of design review 2: the three narrower wrong stubs

Three unit tests in `stub_runs.rs`, each built from `RUN_LIST_SLACK` so they hold at any value of it:

- `unusable_addresses_of_the_named_workflow_in_another_space_have_no_part` (the first stub);
- `the_addresses_of_another_workflow_of_the_named_space_do_not_count_toward_the_window`, with runs and with marks, with `active` and without it (the second stub, also in its `active`-only form);
- `with_active_the_unusable_addresses_of_the_other_spaces_of_the_caller_have_no_part`, with a control that the same seed does cut an answer without a space (the third stub).

Checked by switching each wrong stub on in `list.rs` (scratch: `target/dev1-151/mutate.py`; the file was put back from a copy and compared byte for byte): the first and the third pass all 40 acceptance tests and fail two of these unit tests each; the second, always and only with `active`, fails its unit test (and case 58 at the slack of today). The sentence that the review asked for in case 53 is at the head of `list.rs`.

### What ran

All on the final tree; outputs under `target/dev1-151/`.

- `scripts/check.sh`: green, 2 916 tests, none failed, none ignored (main has 2 866; plus the 40 and ten unit tests). `api_stub_runs` 40, `api_stub` 59, `api_stub_apply` 38, `api_server` 48, unit tests of `pero-api` 84 (were 74). No flaky test showed; `platform_open` and case 41 of `dashboard_ui` passed.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean.
- `api_stub_runs` five times in a row and three rounds of four copies at once: 40 passed every time.
- `git diff --exit-code 17479f8 HEAD -- tests/acceptance/` prints nothing, and `git status` names no file under `tests/acceptance/`, no manifest and no `Cargo.lock`.

### What did not run

The checks 50 to 52 of `test-cases.md` (the `nm` and `grep` commands) were not run as commands; they are the reviewer's. Nothing ran on a Linux machine: for Linux only the lint was run, for the target.

### Leftovers

Scratch under `target/dev1-151/` (outputs, `mutate.py`, `list.rs.orig`), ignored by git; `cargo clean` clears it. No process of this session is left (`pgrep -fl "api_stub|target/debug/pero"` finds none).

## Publish

Step publish, attempt 1. No file under `crates/` or `tests/` and no specification was changed.

- **Merge.** `git fetch origin`, then `git merge origin/main` (main 3baf8b5, which gained 026, 160, 023 and 220) into the branch at 6e17c11: clean, no conflict, merge commit 9ce3757.
- **Check.** `scripts/check.sh` on the merged tree: green, exit 0, “all checks passed”. 3 132 tests passed in 64 lines `test result: `, all 64 of them `ok`, none failed, none ignored. `api_stub_runs` 40, `api_stub` 59, `api_stub_apply` 38, `api_server` 48. No test was rerun: case 41 of `dashboard_ui` and `platform_open` passed on the one run.
- **Linter for Linux.** `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: clean, exit 0.
- **Build.** `cargo build --workspace --locked`: exit 0.
- **Freeze.** `git diff --exit-code 17479f8 HEAD -- tests/acceptance/tests/api_stub_runs/` prints nothing, exit 0. `git diff --name-status origin/main...HEAD -- tests/acceptance/` lists the 13 added files of `api_stub_runs` and nothing else.
- **What the branch changes against origin/main.** `crates/pero-api/src/`: 7 files (`lib.rs`, `tests.rs`, `stub/mod.rs`, `stub/list.rs`, `stub/runs.rs`, `tests/stub.rs`, `tests/stub_runs.rs`). `docs/`: `open-questions.md`. `tasks/151-api-runs/`: 8 files. `tests/acceptance/tests/api_stub_runs/`: 13 files. No manifest and no `Cargo.lock`.
- **Leftovers.** Scratch under `target/publish-151/`, ignored by git: `fetch.txt`, `merge.txt`, `check.txt`, `clippy-linux.txt`, `build.txt`, and the body of the pull request and the log of the Linux run, which are written after this commit. Nothing was removed; `cargo clean` in the worktree clears it. No process of this session is left running.
