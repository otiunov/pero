# 016-contracts-api-workflows-daemon: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 016-contracts-api-workflows-daemon` of `docs/open-questions.md` (assumptions A23 to A45, seven questions passed on, one note for the person). No split. No change outside `crates/pero-contracts/src/api/` is specified, and no edit of `CLAUDE.md`.

### How the values were checked

Every value that the specification and the test cases state comes from a throwaway implementation of the whole interface, built on the pinned toolchain (rustc 1.101.0) in a scratch workspace under `target/design-016/`:

- `pero-contracts/`: a copy of the crate from main at `7e5a6b6` with the twelve commands added in `src/api/` (`check.rs`, `workflows.rs`, `daemon.rs`, and the edits of `mod.rs`, `command.rs` and `backend.rs`).
- `probe/tests/statements.rs`: 19 tests, one group for each letter of section 6 of the specification. All pass.
- `probe/tests/extra.rs`: 9 more tests for the values that only the test cases state (the size limit at its border, the two orders with members that must play no part, a backend of one group, odd input, the derives, single optional members, sets and maps). All pass.
- `probe/tests/examples.rs`: prints every text of section 8 and checks that each shown value is valid against the schema of its type and reads back equal. The texts of section 8 were copied into `spec.md` by a script from this output, not typed.
- The frozen acceptance tests of 013, compiled by path against the prototype with nineteen commands (`[[test]] frozen013` in `probe/Cargo.toml`): 83 of 85 pass. The two that fail, cases 90 and 91, read `Cargo.toml` and `CLAUDE.md` two folders above the crate, which the scratch workspace does not have; this task changes neither file.
- The unit tests of the crate, `cargo test -p pero-contracts --lib api::` on the copy: 11 pass and one fails, `api::tests::the_table_holds_the_seven_run_commands_in_order`, the test that section 4 of the specification changes (case 162).

Commands, all with a time limit and offline, run in `target/design-016/`:

```text
timeout 500 cargo test --offline -p probe --test statements
timeout 500 cargo test --offline -p probe --test extra
timeout 500 cargo test --offline -p probe --test examples print_examples -- --nocapture
timeout 500 cargo test --offline -p probe --test frozen013
timeout 500 cargo test --offline -p pero-contracts --lib api::
```

### The frozen acceptance tests of 013

No file under `tests/acceptance/tests/contracts_api/` fixes the number or the list of the commands: case 11 takes the first seven entries of `COMMANDS`, case 12 walks every entry, and case 13 asks for names that this task does not use. So none of them has to change, and the acceptance tests of this task go into a folder of their own (decision D49).

### For the main session

- Board: 111-state-workflows and 131-config-spaces get 016 in “Depends on” (section 11 of the specification, “Board”). Nothing else changes.
- Section 11 of the specification holds notes for 100, 101, 111, 131, 132, 140, 150, 152, 153, 160, 161, 210, 211, 220, 221, 222, 231 and 300.
- `docs/open-questions.md` has one entry marked “For the person”: what `workflow_check` with probes lets a member of a folder-managed space do.

### Leftovers

Nothing was deleted with `rm`. These scratch files stay in place:

- `target/design-016/` in the task worktree: the sources of the prototype, kept for the design review. It is ignored by git, and `cargo clean` at the root of the worktree removes it with the rest of `target/`. Its own build output was cleared with `cargo clean --manifest-path target/design-016/Cargo.toml`.
- `/private/tmp/claude-502/s/192299795534/scratchpad/` in the system temp directory: the three parts of the specification (`spec016-a.md`, `spec016-b.md`, `spec016-c.md`), the output of the prototype (`examples.txt`, `examples2.txt`, `examples3.txt`, `schemas.txt`) and the script that rendered `spec.md` (`tools/render016.py`).

## Design review, iteration 1

Written: `design-review-1.md`. Verdict: changes requested, with one P2 finding (the rules of the reload when files and workflow names are not one to one) and twelve P3 findings.

The review changed no tracked file other than this one and built nothing in the source tree. It ran the designer’s prototype in `target/design-016/` and added one test file to it.

### Leftovers

Nothing was deleted with `rm`. The build output of the prototype, which the review created again by running it, was cleared with `cargo clean --manifest-path target/design-016/Cargo.toml`; the sources of the prototype are as the designer left them. These scratch files stay in place:

- `target/design-016/probe/tests/review1.rs` in the task worktree: the probe of the review, inside the designer’s scratch folder. It is ignored by git, and `cargo clean` at the root of the worktree removes it with the rest of `target/`.
- `/private/tmp/claude-502/s/192299795534/scratchpad/dr1-016/` in the system temp directory: `stable.rs` and its binary `stable`, the probe of the sort order.
- `/private/tmp/claude-502/s/192299795534/scratchpad/dr1-016-proto.log` in the system temp directory: the output of the prototype’s tests.

## Design, iteration 2

Changed: `spec.md`, `test-cases.md` and the section `## 016-contracts-api-workflows-daemon` of `docs/open-questions.md`. All 13 findings of `design-review-1.md` were taken; none is left for the backlog. Nothing that the review confirmed was reopened: the scope, the levels, rule B21, the secrets, apply, the traits, the forms of the types, the reading of the concept on `workflow_check`, and one pull request without a split. No type and no signature changed.

### What was done for each finding

1. P2, the reload when files and names are not one to one: changed. Rules B38 to B41 of section 7 are written out again, as four steps: a file that fails layer 1 is rejected; several files that name one workflow are all rejected, in one source or in several, and the file the workflow was accepted from has no priority; a file with the accepted bytes at another path or root keeps its version and the record follows it; a workflow is removed exactly when no file names it and the file of its record was not rejected. B40 says which entries the answer has and in which order two entries of one file come. Also D43, the comment of `ReloadOutcome::Removed` and of `ReloadedFile::workflow`, the example `Ex27`, the assumptions A46 to A48, and the cases 173 (kind A) and 174 to 204 (kind B) of `test-cases.md`.
2. P3, `daemon_version` against M3: changed. M3 says that a list is not an object and that only a member of the object itself counts; cases 135 and 136 have the bodies that show it (`["0.1.0"]` among them).
3. P3, gaps in the cases: changed. Cases 127, 134 and 137 give the equal keys in an order that a tie-break would turn round; the new cases 170 to 172 are lists of 60 entries, which an unstable sort does not keep; case 151 has a show request with `version`, and Q15 names it. O1, M2 and M4 say “in a list of any length”.
4. P3, `Ex22` without the inherited pool: changed. `sandbox` lists `browsers` and `db`; the text was printed by the prototype again, and case 138 names it.
5. P3, two documentation comments: changed in section 5, `WorkflowListResponse::new` and `DaemonReloadResponse::new`.
6. P3, pools of the main file: changed. B36 and B37 name them; whether such a pool is one pool of the daemon or one for each space is passed on to 131 and 211 (A40, the notes for 131 and 211, a question in `docs/open-questions.md`).
7. P3, two questions passed on: changed, in the notes for 111, 221 and 222 and in `docs/open-questions.md`. The question on the paused state names the removal by the reload, the version count and 222, with the advice of the review; the question on an unchanged apply says that it changes the source root and so what runs.
8. P3, the board: changed. The paragraph “Board” of section 11 gives the rule and a table with a row for each of 100, 101, 111, 131 and 140; the notes for 100, 101 and 140 are complete by themselves.
9. P3, two notes for the clients: changed, in the notes for 152 (`pero reload` says when no space was reloaded) and 153 (the two conflicts of an apply, `managed_by` read first).
10. P3, a file that is not UTF-8: changed. Assumption A49, in section 12 and in `docs/open-questions.md`; B23 and the note for 100 refer to it.
11. P3, the request of `daemon_status`: changed. B35 promises that every build reads a body of zero bytes and `{}` as a request of the command; D31 says the same, and the coverage table points to case 147.
12. P3, A44: changed. It says what of the audit record the first version shows and what no command reads: who deleted a workflow, and who accepted the versions before the previous one.
13. P3, the note for the person: changed, in `docs/open-questions.md`. It says in full what a probe is and reaches; D28 and the note for 220 use the same words.

### Numbers

No decision, statement, rule, assumption, example or case has a new number. New: the assumptions A46 to A49, the example `Ex27`, the cases 170 to 204 and the kind B of `test-cases.md`. Changed in place: rules B23 and B35 to B41; statements O1, M2, M3, M4, M5, Q15 and K11; cases 127, 134 to 138, 151 and 158; assumptions A40, A41 and A44.

Kind B is new: a case for a backend, which no function of this module can run. The cases 174 to 204 are not tests of this task; 150 owes them for its stub and 222 for the daemon. The acceptance test author of 016 writes the cases of kind A only, which now include 170 to 173.

### How the values were checked

In the scratch workspace `target/design-016/`, on the pinned toolchain, each command with a time limit and offline:

- The prototype of `daemon_version` was written again with a reader that takes an object only, so that it keeps M3; the documentation comments that section 5 changed are changed in the prototype too.
- `probe/tests/iteration2.rs`, new, 7 tests, all pass. Part 1: the bodies of cases 135 and 136; the orders of cases 127, 134 and 137; the lists of 60 of cases 170 to 172, with the check that `sort_unstable_by`, `sort_unstable_by_key` and a sort with a tie-break by the number each give another order; the message of the show request of case 151; the two orders of case 173. Part 2: a model of B38 to B41 with the cases 174 to 201, 203 and 204, and on each of the cases 174 to 201 and 204 the three checks of case 202.
- `probe/tests/examples.rs` prints `Ex22` and `Ex27`; both texts in `spec.md` are that output, and each value is valid against the schema of its type and reads back equal.
- `statements` (19 tests), `extra` (11), `review1` (4) and `examples` pass. `frozen013` and the unit tests of the copied crate give what iteration 1 recorded: 83 of 85, and 11 of 12 with the one test that case 162 changes.

```text
timeout 580 cargo test --offline -p probe --test iteration2
timeout 580 cargo test --offline -p probe --test statements
timeout 580 cargo test --offline -p probe --test extra
timeout 580 cargo test --offline -p probe --test review1
timeout 580 cargo test --offline -p probe --test examples print_examples -- --nocapture
```

### For the main session

- Board, “Depends on”: 111-state-workflows and 131-config-spaces get 016, as iteration 1 asked. No other row changes.
- Board, “Notes to pass to later tasks”: when the design is approved, record the notes for 100-workflow-parse, 101-workflow-validate and 140-access; the text of each is its bullet in “Notes for existing tasks” of section 11. These three get no dependency on 016, and the table in “Board” of section 11 says why.
- The notes of section 11 for 111, 131, 150, 152, 153, 211, 220, 221 and 222 changed. 150 and 222 owe the cases 174 to 204 as tests.
- `docs/open-questions.md`: the entry “For the person” is reworded and states the reach of a probe in full. Two questions passed on are new (a pool of the main file, for 131 and 211; a space whose management mode changes, for 131), and three are reworded (the audit record of an unchanged apply, which now also asks 222 about a record that follows its file; what a removal keeps; the notification for a rejected file).

### Leftovers

Nothing was deleted with `rm`. The build output of the prototype was cleared with `cargo clean --manifest-path target/design-016/Cargo.toml`. These scratch files stay in place:

- `target/design-016/` in the task worktree, as before, with what this iteration added or changed in it: `probe/tests/iteration2.rs` (new), `probe/tests/examples.rs`, `pero-contracts/src/api/daemon.rs` and `pero-contracts/src/api/workflows.rs`. The folder is ignored by git, and `cargo clean` at the root of the worktree removes it with the rest of `target/`.
- `/private/tmp/claude-502/s/192299795534/scratchpad/d2-016/` in the system temp directory: `examples-i2.txt`, `ex22.json` and `ex27.json`, the output of the prototype.

## Design review, iteration 2

Written: `design-review-2.md`. Verdict: approved. The P2 finding of review 1 is closed and its twelve P3 findings are resolved. Seven new P3 findings are listed for the backlog, in the table at the end of the review.

The review changed no tracked file other than this one and its own, and built nothing in the source tree. It ran the designer’s prototype and model in `target/design-016/` and wrote the rules of the reload a second time as a model in Python, in the system temp directory.

### For the main session

- The note for the person on `workflow_check` is quoted in full in point 5 of the review; finding 6 proposes one clause for it.
- Finding 2 asks for one sentence on the board with the notes for 150 and 222: their designs list the cases 174 to 204 as acceptance tests of their own, and their design reviews check it.
- Finding 4 asks for a note for 200 and a question in `docs/open-questions.md`; findings 3 and 7 for a sentence in the notes for 222 and 150.

### Leftovers

Nothing was deleted with `rm`. The build output of the prototype, which the review created again by running it, was cleared with `cargo clean --manifest-path target/design-016/Cargo.toml`; the sources of the prototype are as the designer left them. These scratch files stay in place:

- `/private/tmp/claude-502/s/192299795534/scratchpad/dr2-016/` in the system temp directory: `model.py`, `sequences.py` and `partial.py` (the model of the reload and its runs), a `__pycache__` folder, and the texts `ex22-proto.json`, `ex22-spec.json`, `ex27-proto.json` and `ex27-spec.json`.
- In `/private/tmp/claude-502/s/192299795534/scratchpad/` in the system temp directory: `dr2-016-spec.diff`, `dr2-016-tc.diff`, `dr2-016-oq.diff`, `dr2-016-board.md`, `dr2-016-iter2.log` and `dr2-016-examples.log`.
