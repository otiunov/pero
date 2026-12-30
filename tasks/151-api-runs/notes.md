# 151-api-runs: notes

## Work in progress (paused)

Design, iteration 1. The person paused the loop before the design was finished. Nothing here is ready for review: `spec.md` and `test-cases.md` both say so in their first lines. The design reviewer is not started on this commit.

### What is settled

In `spec.md`, complete as a draft (sections 1 to 13):

- **The split.** The board line does not fit one pull request. This task keeps the runs of the seed, `Stub::set_run`, `run_list` and `run_show`. Proposed: 158-api-stub-run-log (`run_log`) and 159-api-stub-run-changes (`run_start`, `run_rerun`, `run_resume`, `run_cancel`), both depending on 151 and not on each other; 152 then depends on 158, 159 and 155. Section 11 has the table for the board and the measurements behind it.
- **Runs do not execute** (D1). A run is what the test stated through three builders with private fields, `RunSeed`, `StepSeed` and `AttemptSeed` (D2, section 5.2); `Stub::set_run` is how a test moves a run on (D8). The stub builds no `StepResult`, so 019 changes nothing here.
- **The check of a seed** gets two steps after those of 154, with two new variants of `SeedError`, `RunCopy` and `RunName` (D5, RS9). A seed without runs behaves as before.
- **`run_list`** is the page of 114 in memory with the public constant `RUN_LIST_SLACK` (value 2) and `Seed::unusable_run`, so that a small seed leads to the cut answers of note 151.5 of 021 (D6, D7, RL1 to RL9). **`run_show`** answers from the copy that the run carries (D4, RH1 to RH4).
- **Access** goes through `pero_access::admit`; both commands need `reader`, so `forbidden` cannot occur (D9, RC1 to RC5).
- **No clock and no randomness** in the code of this task (D10). Both come with 159.
- **No frozen line of 154 or 156 changes** (D18, section 10, with how it was checked). The acceptance tests are a new target, `api_stub_runs` (D14).
- **The unit tests**: the lists of served commands become six and thirteen, and the search of the source is put on the footing of code review 2 of 156, finding 13 (section 8).
- **The real run commands over the state store are not this task** (D17): the notes that 021, 114, 112 and 110 address to “151” are passed to 300 or to a task of their own (section 12, the note for the main session). This is for the person to confirm.

Changed in the last session before the pause, and consistent across the file: FS2 (which comparisons of two answers are allowed, among them RG6), RS10 with point 3 of section 5.7 (the promise is “no refusal beyond the two steps”, with one closed list that a later task may refuse), the last sentence of RL8, and the note for 200 to 203 about the fixture.

In `test-cases.md`, as a draft: the kinds and the planned counts (39 A, 8 U, 5 C, 4 R, 1 I), what an acceptance case may check, safety and waiting, the conventions, the seeds with every builder call of the nine runs and the families of lines, the workflow texts with their sizes and hashes, four of the JSON texts, all 57 cases in short, the table of the cells, and the table of statements and cases.

### What is still open

1. **The long JSON texts of `test-cases.md`, section “Values”.** The section names each one that is missing and the line of the prototype output that holds it. They are in `target/design1-151/proto-out4.txt` of the task worktree, which is scratch and is lost with `cargo clean`. If it is gone, the prototype is written again from the builder calls of the section “Seeds”: it needs `pero-contracts`, `pero-workflow` and `serde_json` only, and prints `RunSummary::new` and `RunDetail::new` of the documents.
2. **A second reading of every case against `spec.md`**, statement by statement, was not made. Known points to look at:
   - case 8: that `BASE.parent(archive, zzz)` is the right call for “a space that step 1 of 154 finds”, and that `.workflow(AA, YM2A)` gives `SeedError::Hash` and not `Name` (the order inside step 5 of 154);
   - case 14: which level `secret_names` and `space_vars` need, so that every call named there is 200;
   - case 15: that `Commands::dispatch` in the test process answers a body above `MAX_REQUEST_BYTES` with 413 (through `decode_request`), as the server does;
   - cases 33 to 35: the helpers `apply`, `delete`, `pause`, `resume` are those of the frozen target of 156, written again here; their bodies must be stated in the conventions;
   - case 10 and FS2: that no run given to a stub falls into the list that ends RS10 (the fixture was checked by hand, not by the prototype).
3. **`docs/open-questions.md`, section `151-api-runs`, is not written.** `spec.md`, section 13, lists the assumptions A1 to A13 that go there with the same numbers. For the person to decide: A1 (the split), A12 (who builds the run commands of the daemon over the state store), and that A8 rests on assumption A2 of 114. Passed on without a decision: the interval of a manual run of a workflow without a schedule (for 159 and 210). For information: the stub never answers `internal`; an unusable address is `not_found` for `run_show`; the guesses in the fixture.
4. **The section “Design 1” of this file** is not written: the answers to the six points of the launch message in short, what became of each note that earlier tasks left for 151 (021, notes 151.1 to 151.7; 114, 112 and 110; the note of 154 with Q10; the notes of 156 with the search of the source; 150, section 12; 013, code review 1, finding 5), what the prototype showed, and what was run and not run.
5. Not decided yet, small: whether case 41 also checks its list of files against the folder at run time, or leaves that to case 52.

### Next steps, in order

1. Splice the missing JSON texts into `test-cases.md` from the prototype output, by a script and not by hand, and take the list “Still to be spliced in” out.
2. Read every case against its statements; settle the points of item 2 above from the code and the specifications of 154, 156 and 140; correct `spec.md` where a case shows a gap.
3. Write the section `151-api-runs` of `docs/open-questions.md`.
4. Write “Design 1” in this file, and take this section and the two marks “Work in progress” out.
5. Commit, and report: the decisions, the cases by kind, that no frozen line changes, the assumptions, what is for the person, the split, what was run.

### What was run, and what was not

- Run, all in the task worktree: `git status` and `git log`; `grep` and `wc` over the frozen targets `api_stub` and `api_stub_apply` (no frozen line names a run command, the answer of 154, N1, or a name of this task); the scratch prototype under `target/design1-151/proto/`, built offline with `CARGO_TARGET_DIR=target/design1-151/build` and run four times, each with the exit code 0 and nothing on standard error. Its last output, `proto-out4.txt`, holds: the nine runs with their documents, summaries and details; the model of the list with the slack 2 (the seven families hold for the limits 1 to 5; the walk rule holds for all 88 573 lines of up to ten marks over `r`, `u` and `a`, in both modes, with the limits 1 to 4, and for the four lines of case 29 with the limits 1 to 5); that every workflow text of the cases reads and has no finding of layer 1; that `UNREAD` does not read.
- Not run: `scripts/check.sh`, a build of the workspace, and every test target. The design changes no file under `crates/` or `tests/`.

### Leftovers

Scratch of this design, all inside the task worktree and ignored by git, under `target/design1-151/`: `board.md`, `board.err`, `gen/values.py`, `proto/` (a scratch crate: `Cargo.toml`, `Cargo.lock`, `src/main.rs`), `build/` (its build output), `proto-build.log`, `proto-build2.log`, `proto-build3.log`, `proto-build4.log`, `proto-out.txt`, `proto-out2.txt`, `proto-out3.txt`, `proto-out4.txt` and the empty `proto-err*.txt`. Nothing of it was removed: no session runs `rm`. `cargo clean` in the worktree clears all of it, and it should not be run before step 1 above is done. No process of this session is left running.
