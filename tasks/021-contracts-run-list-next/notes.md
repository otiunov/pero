# 021-contracts-run-list-next: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, this file, and the section `## 021-contracts-run-list-next` at the end of `docs/open-questions.md`. Nothing else is changed in this step: the edits of `tasks/013-contracts-api/spec.md` and of the four comments in `crates/pero-contracts/` are the development step’s, and the specification gives their exact text.

### What the design settles

- Nine places of 013 and four comments of the source, in two halves and one note. Run list (RL1 to RL4): rule B11, the comments of `RunListRequest::after` and `RunListResponse::next`, one word of D13. Step log (SL1 to SL4): rules B15 and B17, the comments of `RunLogResponse::next` and `RunLogResponse::more`. Neither half (NT1): the number of files in the note for 110 and 111.
- The old and the new text of each stand one under the other in sections 3.1, 4.1 and 5 of the specification, not in a table of two columns: the new B11 has five numbered points, and the developer copies the text between the fence lines as it is.
- Not changed, after a look at each: B9, B10, B12 to B14, B16, B18 to B20, D15, the comment of `ended`, every comment of `RunLogRequest`, the examples, and the module documentation of `pero_contracts::api`.
- The three additions to 016 of design review 1 of 134 (finding 3) are out; proposed `023-contracts-reload-faults` (specification, section 10).
- No frozen acceptance case changes and no schema file exists; four generated `description` texts change (specification, sections 8 and 9).
- No case of kind A or U. 35 cases: 28 of kind R, 7 of kind C.

### What came from a run

One scratch crate, `target/design1-021/probe/`, with a workspace of its own, a path dependency on `crates/pero-contracts`, and copies of `RunListRequest`, `RunListResponse` and `RunLogResponse` that differ from the source only in the four new comments. Built offline with a target folder of its own and run under an alarm, twice: once with a first wording of the two run list comments (`build-1.txt`, `run-1.txt`) and once with the wording of the specification (`build-2.txt`, `run-2.txt`). All four ended with the exit code 0, and the numbers below are those of the second run. It showed, with `schemars` 1.2.3:

- The description of a member is its comment without the `///` prefixes, with one line feed at each line break of the source. An empty `///` line gives two line feeds. The name of a type becomes its `title`.
- The four old descriptions have 80, 74, 52 and 90 bytes and one line each. The four new ones have 245, 325, 166 and 315 bytes and three, four, two and four lines.
- For each of the three types, the schema of the copy with the new comments and the schema that the crate generates today are equal as values but for these descriptions; no other member differs. The `diff` of the pretty-printed schemas has two changed lines for `RunListRequest`, two for `RunListResponse` and four for `RunLogResponse`: each old description line and its new one.
- Comments of several lines exist today (`RunLogRequest` and three of its members), and their descriptions hold line feeds.

Also run, as commands in the worktree:

- The searches of section 8 of the specification (below).
- A simulation of the development, `sim.py`: it reads the nine pairs of old and new text out of `spec.md`, finds every old text exactly once in the file it belongs to (the four comments once in 013 and once in the source), and writes copies of 013 and of the two source files with the new texts and the three marks to `sim/`. Against those copies the patterns of the cases 31 to 33 give what the cases expect: no old text, each new comment once in the source and once in 013, and `at most 1 002 files`. The copies differ from the files of the branch in 2 removed and 7 added lines of `requests.rs`, 2 removed and 6 added lines of `log.rs`, all `///` comments, and in twelve hunks of 013, the twelve of case 11.
- The commands of the cases 30 to 33 of `test-cases.md`, on the branch before development: the pipelines have no error; the patterns for the old texts find exactly the places that the task changes (the source lines 192 and 240 of `requests.rs`, 109 and 111 of `log.rs`; the lines 67, 607, 624, 694, 696, 919, 926, 928 and 1268 of 013), and the patterns for the new texts find nothing yet. The filter of case 30 lets a line through that is no `///` comment (tried on five made-up diff lines).
- The width of the new comment lines: at most 94 columns with their indent of four spaces. The workspace has no `rustfmt.toml`, so `cargo fmt` leaves comments as they are.

### What came from reading

- The specification of 013 (sections 2, 5.8, 5.9, 6 “Schemas” and “Workspace”, 7, 8, 11, 12) and its test cases; the merged source of `crates/pero-contracts/src/api/` (`requests.rs`, `log.rs`, `mod.rs`, `command.rs`, `tests.rs`).
- The specifications of 114 (D3, D7, D9, HS1 to HS4, HO1 to HO9, HE1 to HE7, HU1, HU2, HC1 to HC4, section 12, A2, A4, A12) and of 112 (D2, D8, section 6, FI, TL, FW, SR, SC and VR statements, section 12 with “Rulings”, “Contracts” and N1 to N15, A1, A8), their design reviews 1 and 2, and the test cases that the specification cites (114: 55 to 60; 112: 59 to 61, 79).
- That the store keeps the new rules: W6 and W9 of the specification were reasoned from those statements, not run. So was the one exception of W9 (a note whose length is near the largest number, 112, A8).
- Design review 1 of 134, finding 3, and B38 to B41 of 016, for section 10.
- `docs/concept.md` (“API and MCP”, “Investigation commands”, “Run folder”, “Logs”): it does not speak of pages of the run list or of a bound on a read; both are assumptions of 013, 114 and 112. `docs/later.md` only for the archive that continues the run list.
- The board, as a read-only copy of `git show board:tasks/board.md` under `target/`: 151 depends on 021; the id 022 is taken.

### The searches of section 8

Run in the worktree on the head of the branch. The acceptance step repeats them.

```sh
# 1. The old comment texts: expected in requests.rs and log.rs of pero-contracts only.
for t in 'The last run of this answer' 'Only the runs that follow this one' \
  'The position to send as' 'a limit ended the answer' 'holds entries from' \
  'when more runs follow'; do
  echo "== $t"
  grep -rl -F --exclude-dir=node_modules --exclude-dir=target -e "$t" tests crates scripts docs .github
done

# 2. Where a test takes a description out of a schema: expected only checks that it is
#    a text that is not empty (is_a_text, is_text, trim().is_empty()), and two
#    is_none() checks of a workflow member in contracts_api_workflows_daemon/views.rs.
grep -rn -E 'get\("description"\)|\["description"\]' tests/acceptance --include='*.rs'

# 3. Every use of next and more in the frozen tests of 013 and 016: expected forms only
#    (member lists, examples, next: None of test backends, the helper largest_answer).
grep -rn -E '\bnext\b|\bmore\b' --include='*.rs' \
  tests/acceptance/tests/contracts_api tests/acceptance/tests/contracts_api_workflows_daemon

# 4. The run list and the run log in the tests of the server, the stub and the skeleton:
#    expected no output.
grep -rn -E 'RunList|RunLog|run_list|run_log' \
  tests/acceptance/tests/api_stub tests/acceptance/tests/api_server \
  tests/acceptance/tests/skeleton tests/acceptance/src

# 5. Schema files in the repository: expected only Rust files that generate or test schemas.
git ls-files | grep -i schema
```

After development the first search still finds “The position to send as” in `log.rs`: the new comment of `next` begins with the same words.

### Left under `target/`

Everything is under `target/design1-021/` in the task worktree, which git ignores. Nothing was deleted, and nothing was written outside it.

- `probe/` (`Cargo.toml`, `Cargo.lock`, `src/main.rs`): the scratch crate.
- `probe-target/`: its build output.
- `build-1.txt`, `run-1.txt`, `build-2.txt`, `run-2.txt`: the output of the two builds and of the two runs.
- `out/`: the generated schemas, `old-*.json` and `new-*.json`, and `diff-*.txt`.
- `grep-description.txt`, `grep-next-more.txt`: search output.
- `sim.py`, `sim/`: the simulation of the development, with the three copies and their diffs.
- `case-commands.sh`, `case-commands.out`: the commands of the cases 30 to 33 as `test-cases.md` gives them, and their output before development.
- `102-marks-of-101.diff`: how 102 marked its changes of 101.
- `board.md`, `board.err`: the read-only copy of the board.

`cargo clean` in the worktree removes `target/` with all of it; the main session removes the worktree after the merge.

## Design 2

Design iteration 2, after `design-review-1.md` (one finding of level P2, nine of level P3). Changed: `spec.md`, `test-cases.md`, this section, and the section `## 021-contracts-run-list-next` of `docs/open-questions.md`. The task is still wording only: no type and no byte of the wire changes, and the four comments of the source are as iteration 1 gave them.

### How each finding was resolved

1. **P2, the last sentence of point 5 of B11. Resolved: the sentence is gone, and what stands in its place says only what every page keeps.** The end of point 5 now reads, after its unchanged third sentence: “A walk is not a picture of the list at one moment. A run that is a run of the list for only a part of the walk, for example because it starts, is removed or, when `active_only()` is true, finishes on the way, is in one answer of the walk or in none; no run is in two, and the answers, read one after the other, are in the order of B9. A run that starts during the walk is promised to no answer, and it is in no answer whose `after` its address does not follow; it can be in a later answer all the same, because the order of B9 is one of addresses and not of the moments at which runs start. So a client may conclude neither that every run of its answers was a run of the list when the walk began, nor that a run which is in none of them did not exist while the walk went on.”
   - *Why every page of the store keeps it.* The new sentences claim three things of a backend. No run is in two answers and the answers are in order: every answer holds only runs that follow its `after` and do not follow its `next` (point 2; 114, HS4 and HO5), and the `next` of one answer is the `after` of the following request. A run is in no answer whose `after` its address does not follow: the same statement HS4. And a run that starts during a walk *can* be in a later answer: that is a possibility and no promise, and it is what the store does. Nothing is claimed that needs the backend to know when a walk began, and nothing of the kind “exactly when”: a run that is created while the call that covers its address is at work is found or not, and “promised to no answer” leaves both open.
   - *What a client may conclude:* it has every run that was a run of the list from the first request to the last, once (the second sentence, unchanged); no run twice; the answers in the order of B9; every walk over a history that does not change ends (the third sentence, unchanged), and no walk loops, because `next` follows `after` (point 2). *What it may not conclude:* that a run of its answers was there when the walk began, or that a run which is in none did not exist.
   - *Around the rule:* decision D16 and assumption A11; point 8 of section 3.2 (the three ways in which a new run follows the cursor: the second of the address at the cursor with a lower suffix, the run id of that address in a later space or workflow, a clock that was set back; that a standing clock, as under `PERO_TEST_CLOCK`, makes the first common; how the sentence stands to point 2; why a walk over a changing history cannot loop); statement W17 and case 36, which holds the sentences against `RunId::new` and `RunRef::list_order`; note 151.7 and a line for 152, 153 and 161 (no client and no test expects such a run to be absent or present).
   - *The other sentences, checked for the same assumption* (run ids ordered by start time alone): the head and the points 1 to 4 of B11, the first three sentences of point 5, RL2, RL3, RL4, the points 1 to 7 of section 3.2, section 3.3, the notes of section 12 and the entries A1 to A10 of `docs/open-questions.md`. None says or needs it. The only other place that holds it is HO9 of 114, which is not this task’s (finding 10). Two old texts of 013 that this task leaves as they are speak of time more loosely than B9 does, and neither is a sentence about a walk: “Newest first” in the row D13, and “the names of the run folders …, which sort by time” in the note for 110 and 111. Both hold to the second; B9 and V1 are the rule.
   - *Measured this time, not reasoned:* see “What came from a run” below.
2. **P3, W9 and “the one exception”. Taken.** W9 names the one damaged kind of log (a note whose length brings the positions to the largest number) and its three faces; note 151.2 has two checks, of which the new one (`next`, or the position of an entry, equal to `u64::MAX` is answered `internal`) catches each face at the first answer that shows it; section 4.3 says which of its points the store does not keep for that log; A3 follows; and that the store could refuse such a note itself is passed on to `pero-state`.
3. **P3, A4 and A2 of 114. Taken.** Section 3.4 keeps one sentence of B11 when the run list half is taken back, and gives that B11 exactly; it does not say “no failure of the command”, because with a join that is the decision of 151. D6 says that the sentence does not rest on A2 of 114. A4 is asked for itself in `docs/open-questions.md`, with the three choices of the review.
4. **P3, case 11 and the hunks. Taken.** “Twelve changed places”: twelve hunks with `-U0`, nine with the default context (counted again, below).
5. **P3, a dropped half and the cases tagged “all”. Taken.** A table under “A dropped half” in `test-cases.md` gives the pointer line, the paragraphs, the changed places and the lines of `crates/` for each dropped half; section 6 gives the two forms of the pointer line; W4, W16 and case 34 follow.
6. **P3, the condition of NT1. Taken.** NT1 now reads “in a data root without foreign, unlisted and passed-over entries (114, statement HB3 and assumption A12; the number is of 021)”: the condition of 114 in its words.
7. **P3, “never sent” is too broad. Taken.** A cut read from the end whose answer holds `LogBudget::of(&request).limit()` entries is the answer that B14 and B17 ask for and may be sent; every other is not. Section 4.3 (point 1), W10, note 151.3 and case 21 say so, and item 2 of section 1 and decision D7 no longer say more than that.
8. **P3, the mark of B11 and the source of D10. Taken.** The mark reads “(Text of 021: everything after the first clause of this rule, the five points below included.)”, and D10 says in what the form differs from the one of 102.
9. **P3, point 2 of B11 without `after`. Taken.** “… every run of the list that follows `after`, when the request has one, and does not follow `next` …”.
10. **P3, for other tasks. A pointer only.** (a) HO9 of 114 is passed on to `pero-state` (specification, section 12; `docs/open-questions.md`). (b) Note 151.5 is on the board lines of 151, 152, 153 and 161, by the main session; its text here is unchanged.

### What changed, and what is byte-identical to iteration 1

Compared with commit 3d83b54 by a script (`target/design2-021/compare.py`, its output in `compare.out`).

`spec.md`:

- **Byte-identical:** the head of section 3; section 3.3; the head of section 4 and sections 4.1 and 4.2; sections 8, 9 and 10; the head of section 12 and its notes for 123 and 202 and for a later wave.
- **The prescribed texts.** Changed: RL1 (the mark at the end of the head, point 2, the end of point 5) and NT1 (its condition). Byte-identical: RL2, RL3, RL4, SL1, SL2, SL3, SL4, the pointer line and the two paragraphs under the code blocks. So the four comments, and with them the four schema descriptions of section 9, are those of iteration 1, and the schema probe of iteration 1 was not run again.
- **Changed sections:** the “Design pass” line; section 1 (one clause of item 2, for finding 7; the tables of what is in and out of scope as they were); section 2 (D6, D7 and D10 reworked, D16 new); 3.1 (RL1, and one paragraph after it); 3.2 (point 8 new, the points 1 to 7 as they were); 3.4; 4.3 (point 1, point 3 and a closing paragraph); 4.4 (the bullet of the pointer line and the last paragraph); 5 (NT1 and a paragraph after it); 6 (the forms of the pointer line for a dropped half; the description of the mark of B11); 7 (W4, W7, W9, W10 and W16 reworked, W17 new, one clause of the introduction); 11 (one clause under “Split”); 12 (151: the notes 2, 3 and 4 reworked and 7 new, the notes 1, 5 and 6 as they were; one new bullet for 152, 153 and 161; two new points for `pero-state`); 13 (A3 and A4 reworked, A11 new, one sentence of the introduction).

`test-cases.md`:

- **Changed cases:** 1 (the mark), 11 (changed places and hunks), 15 (eight points), 19 (the faces and the two checks), 21 (the cut answer that may be sent), 26 and 34 (the sentence that stays). **New:** 36. **Byte-identical:** the 28 other cases, the commands of the cases 30 to 33 and the fenced block of commands.
- Also changed: the first line, one clause of step 2 of the acceptance step, the new paragraph and table “A dropped half”, the coverage table (W17) and the counts.
- **Counts:** 36 cases. Kind R: 29 (1 to 27, 34 and 36). Kind C: 7 (28 to 33 and 35). Kind A: none. Kind U: none. By half: RL 12, SL 10, NT 2, all 11, and case 34.

`docs/open-questions.md`, section `021-contracts-run-list-next` only: A3, A4 and A10 reworked, A11 new, one sentence added to A8 (the task is on the board), two points added to what is passed on to `pero-state`, and the introduction says so. The entries A1, A2, A5, A6, A7 and A9 are as they were. No line outside that section changed.

### What came from a run

Everything is under `target/design2-021/` in the task worktree. Every command had a time limit, the built binary ran under an alarm, and nothing was ended by one.

- **A probe of the merged store, with runs that start between the answers** (`probe/`, a crate with a workspace of its own and path dependencies on `crates/pero-contracts` and `crates/pero-state`; built offline in release mode into `probe-target/`, `build-1.txt`; run once with 3 000 walks, `run-1.txt`, exit code 0). Each walk builds a data root in a temporary folder through `create_run`, walks it with `list_runs` in one of three scopes and both modes with the limit 1, 2, 3 or 7, sometimes over a stretch of 34 to 45 addresses that give no run, and starts runs between the answers: in the second of the address at the cursor, in an earlier second, in a later second than every address, and with the run id of the cursor in another workflow. The result:
  - 3 000 walks, 14 467 answers, 333 of them cut (36 with no run), the longest walk 45 answers; no check failed.
  - Checked for every answer: at most the limit of runs; the runs in order; every run follows `after`; no run follows `next`; `next` follows `after`; an answer with `next` that is not cut is full and its `next` is its last run; `next` is an address that the history holds. Checked for every walk: the answers one after the other are in order and hold no run twice; every run that was in the list before the walk is in an answer; a run that started during the walk is in at most one answer, never in an earlier one, and only in an answer whose `after` its address follows.
  - 11 621 runs started between two answers. In the second of the cursor: 3 645, of which 1 449 were in a later answer. In an earlier second, as after a clock that went back: 4 024, of which 3 367. In a later second than every address: 3 952, of which none. With the run id of the cursor in another workflow: 608.
  - Of the runs that started at an address that follows the cursor and matches the request, 4 816 of 4 816 were in a later answer. Of those that started elsewhere, 0 of 6 805 were in an answer. So the store does more than point 5 promises for a run that is created between two calls; the rule promises less on purpose, because a run that is created during a call is found or not, and that the probe did not try.
- **The simulation of the development** (`sim2.py`, output `sim2.out`, copies under `sim/`): the nine old texts of the specification stand exactly once in their files, the four comments once in 013 and once in the source. With every edit applied: 29 added and 9 removed lines of 013 in twelve changed places (twelve hunks with `-U0`, nine with the default context); 7 added and 2 removed lines of `requests.rs`, 6 and 2 of `log.rs`, every one a `///` line. Without the run list half: eight changed places of 013, `log.rs` alone. Without the log half: seven changed places, `requests.rs` alone. These are the numbers of the table “A dropped half”.
- **The commands of the cases 31 to 33** (`case-commands-31-33.sh`, `case-commands.out`): on the copy with every edit they give what the cases expect; on the branch before development the patterns for the old texts find exactly the places that the task changes.
- **The two searches that design review 1 added** (`searches-6-7.txt`), with the result that the review names; the commands are below.
- **The comparison with iteration 1** (`compare.py`, `compare.out`), for the lists above.

Not run again: the schema probe of iteration 1 (no comment changed), `scripts/check.sh` (no file of the tree outside this folder and `docs/open-questions.md` is changed in this step).

### What came from reading

- `design-review-1.md`, and the output files of its probe under `target/dr1-021/`, which were read and not changed: `store-list.out` (the run of finding 1), `model.out`, `store-note.out` (the three faces of finding 2) and `store-big.out` (finding 7).
- `RunId::new` in `crates/pero-contracts/src/ids.rs` and `RunRef::list_order` in `crates/pero-contracts/src/api/run.rs`; V1, B9 and B10 of 013.
- 114: HS4, HO5, HO8, HO9, HB2, HB3, A12, A15 and its frozen case 61. 112: TL5, SC4, A8, A13, N3, N5, its case 60 and its unit case 79.
- The three faces of the damaged note, and that a cut read from the end with as many entries as the limit is exact, are the reviewer’s measurements; this design did not run them again.

### The two searches that design review 1 added

The acceptance step runs them with the five of “The searches of section 8” above.

```sh
# 6. A walk that ends at a short page: expected four lines. Two in
#    crates/pero-state/src/file/history.rs, where a page is built and its length is
#    compared with the limit, and two names of frozen cases that only hold the words
#    (case 10 of state_history, case 29 of contracts_api).
grep -rn -E 'runs\.len\(\) *(<|!=|==)|\.runs\.length|has_more|hasMore|last_page' crates tests \
  --include='*.rs' --include='*.ts' --include='*.tsx' --exclude-dir=node_modules --exclude-dir=target

# 7. Who generates the schema of a command: expected only
#    crates/pero-contracts/src/api/command.rs and the two unit test files beside it,
#    tests.rs and workflow_daemon_tests.rs.
grep -rn -E 'request_schema|response_schema' crates --include='*.rs'
```

### Left under `target/`, from iteration 2

Everything is under `target/design2-021/` (108 MB), which git ignores. Nothing was deleted, nothing was written outside it, and nothing under `target/design1-021/` or `target/dr1-021/` was changed.

- `probe/` (`Cargo.toml`, `Cargo.lock`, `src/main.rs`) and `probe-target/`: the probe and its build output.
- `build-1.txt`, `run-1.txt`: the output of the build and of the run.
- `sim2.py`, `sim2.out`, `sim/` (`both/`, `no-runlist/`, `no-log/`): the simulation and its copies.
- `case-commands-31-33.sh`, `case-commands.out`, `searches-6-7.txt`: commands and their output.
- `compare.py`, `compare.out`, `spec-added.txt`: the comparison with iteration 1.

The temporary folders of the probe were removed by the probe itself, as a test does with its own. `cargo clean` in the worktree removes `target/` with all of it.

## Acceptance step

Step 2a, after design review 2 (approved at 992a235). **This task has no acceptance test, by the ruling of design review 2** (“For the acceptance test author”; `test-cases.md`: no case of kind A and none of kind U). The step wrote no test and changed no file under `tests/acceptance/`; it repeated the seven searches that prove that nothing frozen holds an old text or the old meaning. This section is the one change of the step.

### The tree that was searched

The branch held main d602b7c. It was first updated with main 5fd30e1 (`git fetch origin`, `git merge origin/main`): the merge commit is 1215159, without a conflict. The searches ran on that commit, in the task worktree, so they also cover the tests that 133 and 102 added to main. The commit that adds this section changes `notes.md` alone, and no search reads `tasks/`.

### Acceptance tests

- Tests added: none. Tests changed: none.
- Files added or changed under `tests/acceptance/`: none. The list for the freeze check is empty.
- No manifest, no `Cargo.lock`, no specification and no source file was changed.

### The seven searches

The commands are those of `design-review-2.md`, “For the acceptance test author”, character for character: the five of “The searches of section 8” above and the two that design review 1 added. Each ran under `timeout 120` with its output written to `target/acc-021/search-N.out`; none was ended by the limit. Every search gave the expected output.

1. **The old comment texts.**
   - Command: the loop of search 1 above, `grep -rl -F --exclude-dir=node_modules --exclude-dir=target -e "$t" tests crates scripts docs .github` for each of the six texts.
   - Expected: one file under each heading, `crates/pero-contracts/src/api/requests.rs` for “The last run of this answer”, “Only the runs that follow this one” and “when more runs follow”, `crates/pero-contracts/src/api/log.rs` for the other three; no file under `tests/`.
   - Found: exactly that, six headings with one file each. As expected.
2. **Where a test takes a description out of a schema.**
   - Command: `grep -rn -E 'get\("description"\)|\["description"\]' tests/acceptance --include='*.rs'`
   - Expected: ten lines; seven ask that a description is a text, one takes it and asks that it is not empty, two ask that a workflow member has none; none compares a description with a text.
   - Found: ten lines. `is_a_text` in `contracts_api/schemas.rs` (69, 80) and `contracts_api_workflows_daemon/schemas.rs` (78, 87); `is_text` in `contracts_workflow/schema.rs` (186, 201, 207); `contracts_workflow/params.rs` 342, followed by `assert!(!description.trim().is_empty())`; `is_none()` in `contracts_api_workflows_daemon/views.rs` (331, 379). As expected.
3. **Every use of `next` and `more` in the frozen tests of 013 and 016.**
   - Command: `grep -rn -E '\bnext\b|\bmore\b' --include='*.rs' tests/acceptance/tests/contracts_api tests/acceptance/tests/contracts_api_workflows_daemon`
   - Expected: 36 lines, 27 in `contracts_api` (`support.rs` 10, `views.rs` 7, `log.rs` 4, `backend.rs` 2, `decode.rs` 2, `commands.rs` 1, `schemas.rs` 1) and 9 in `contracts_api_workflows_daemon` (`requests.rs` 3, `backend.rs` 2, `forms.rs` 2, `schemas.rs` 2); forms only.
   - Found: 36 lines with that count per file. Every line was read: member lists, the texts and values of the examples, `next: None` of test backends and the checks that it is `None`, the strict reading of a `null`, the one answer with `more: true` and `pos(u64::MAX)` that measures a size (`contracts_api/log.rs`, 224 and 225), and lines in which “more” or “next” is a plain word (a message “more than the 1048576”, `chars().next()`). None says that a short page is the last, that `next` is the last run, or that `more` true means an entry at `next`. As expected.
4. **The run list and the run log in the tests of the server, the stub and the skeleton.**
   - Command: `grep -rn -E 'RunList|RunLog|run_list|run_log' tests/acceptance/tests/api_stub tests/acceptance/tests/api_server tests/acceptance/tests/skeleton tests/acceptance/src`
   - Expected: no output.
   - Found: no output, exit code 1. As expected.
5. **Schema files in the repository.**
   - Command: `git ls-files | grep -i schema`
   - Expected: six paths, `crates/pero-contracts/src/workflow/schema.rs` and five test files; no stored schema.
   - Found: those six: the source file and `schemas.rs` of `contracts_api`, `contracts_api_workflows_daemon`, `contracts_state` and `contracts_step_log`, and `contracts_workflow/schema.rs`. As expected.
6. **A walk that ends at a short page.**
   - Command: `grep -rn -E 'runs\.len\(\) *(<|!=|==)|\.runs\.length|has_more|hasMore|last_page' crates tests --include='*.rs' --include='*.ts' --include='*.tsx' --exclude-dir=node_modules --exclude-dir=target`
   - Expected: four lines, two in `crates/pero-state/src/file/history.rs` (352 and 358) and two names of frozen cases that only hold the words (case 10 of `state_history`, case 29 of `contracts_api`).
   - Found: those four lines: `history.rs` 352 and 358, `state_history/paging.rs` 20 and `contracts_api/decode.rs` 247. As expected.
7. **Who generates the schema of a command.**
   - Command: `grep -rn -E 'request_schema|response_schema' crates --include='*.rs'`
   - Expected: eight lines in three files, `crates/pero-contracts/src/api/command.rs` (4), `tests.rs` (2) and `workflow_daemon_tests.rs` (2) beside it.
   - Found: those eight lines, with that count per file. As expected.

Beside the reading: the 70 output lines of the seven searches, sorted, are the same as the 70 of the reviewer’s `target/dr2-021/searches.out`, which were taken at b94ba15 (`diff`, exit code 0, `target/acc-021/compare-with-dr2.out` is empty). So the merge of main changed no line that a search finds, and no line number.

### The freeze check of this task

One command, as design review 2 rules (“For the main session: the freeze”); it is also case 29. The command with a commit and a file list is not run for this task, because its list is empty.

```sh
git diff --exit-code main...HEAD -- tests/acceptance
```

Result now, at 1215159 with main at 5fd30e1: no output, exit code 0 (`target/acc-021/freeze.out` is empty). The same with `origin/main...HEAD`, and `git diff --name-status origin/main...HEAD -- tests/acceptance/` prints nothing.

### Left under `target/`, from the acceptance step

`target/acc-021/`, ignored by git, a few kilobytes: `head.txt`, `search-1.out` to `search-7.out`, `all-sorted.txt`, `acc-sorted.txt`, `dr2-sorted.txt`, `compare-with-dr2.out` and `freeze.out`. Nothing was built, no command of `cargo` ran, nothing was deleted, and nothing under `target/design1-021/`, `target/design2-021/`, `target/dr1-021/` or `target/dr2-021/` was changed. `cargo clean` in the worktree removes all of it.

## Development 1

Development, iteration 1, by the contracts owner session. Both halves are in; no half was dropped. Started at 40f70c5 (the branch holds main 5fd30e1). The edits are commit 8ecda80; this section is the commit after it.

### What was done

Every edit was made by one script, `target/dev1-021/apply.py`, and none by hand. It reads the nine pairs of old and new text out of the fence lines of sections 3.1, 4.1 and 5 of the specification and the three texts of section 6, and it writes nothing unless every old text stands exactly once in its file and no new text is there yet. Its dry run found each old text once (`apply-dry.out`); then it wrote (`apply-write.out`).

| Item | File | Place |
| --- | --- | --- |
| The pointer line | `tasks/013-contracts-api/spec.md` | A paragraph of its own, line 5, directly under the “Design pass 1, iteration 2. …” line, with an empty line before and after |
| RL4 | 013 | Section 2, the row D13, line 69 |
| RL2 | 013 | Section 5.8, the code block, the comment of `after` of `RunListRequest`, lines 609 to 611 |
| RL3 | 013 | Section 5.8, the code block, the comment of `next` of `RunListResponse`, lines 628 to 631 |
| The mark of 5.8 | 013 | Line 648, a paragraph after “`ParamName` and `ParamValue` are those of `pero_contracts::workflow`.” |
| SL3 | 013 | Section 5.9, the code block, the comment of `next` of `RunLogResponse`, lines 703 and 704 |
| SL4 | 013 | Section 5.9, the code block, the comment of `more`, lines 706 to 709 |
| The mark of 5.9 | 013 | Line 746, a paragraph after “`LogEntry` and `LogPosition` are those of `pero_contracts::step_log`.” |
| RL1 | 013 | Section 7, rule B11, lines 934 to 939: the head and the five points, each point indented by two spaces |
| SL1 | 013 | Section 7, rule B15, line 946 |
| SL2 | 013 | Section 7, rule B17, line 948 |
| NT1 | 013 | Section 11, the note for 110 and 111, line 1288, with the parenthesis of section 5 of the specification, “(114, statement HB3 and assumption A12; the number is of 021)” (design review 2, finding 11) |
| RL2 | `crates/pero-contracts/src/api/requests.rs` | The comment of `RunListRequest::after`, lines 192 to 194, directly above its `#[serde(…)]` attribute |
| RL3 | `requests.rs` | The comment of `RunListResponse::next`, lines 242 to 245, directly above its `#[serde(…)]` attribute |
| SL3 | `crates/pero-contracts/src/api/log.rs` | The comment of `RunLogResponse::next`, lines 109 and 110 |
| SL4 | `log.rs` | The comment of `RunLogResponse::more`, lines 112 to 115 |

The line counts against those of design review 2 (`git diff --numstat main...HEAD`): `requests.rs` 7 added and 2 removed, `log.rs` 6 and 2, 013 29 and 9. 013 has twelve hunks with `git diff -U0` and nine with the default context. No test was written or changed, and no file outside the table of section 11 of the specification was touched.

A second script, `target/dev1-021/verify.py`, written apart from the first, finds each new text of the specification exactly once in its file (the four comments once in 013 and once in the source), finds no old text, finds each of the three marks once as a whole line, and finds the pointer line at line 5 between two empty lines (`verify.out`, ends with `OK`). The added lines hold no number of a bound and no name of a constant of `pero-state` (W13; a search of the added lines for 32, 33, 533, “64 MiB”, “67 108 864”, `RUN_LIST_SLACK` and `LOG_SCAN_LIMIT` finds nothing).

### The schemas and the wire

A scratch crate, `target/dev1-021/probe/`, with a workspace of its own and a path dependency on `crates/pero-contracts` (built offline into `target/dev1-021/probe-target/`; its lock file is a copy of the workspace’s, which Cargo cut down to the probe’s own dependencies: `schemars` 1.2.3, `serde` 1.0.230, `serde_json` 1.0.157, as in the workspace). It writes the schema of the request and of the answer of every command of `pero_contracts::api::COMMANDS`, 38 schemas, pretty-printed, and one file `wire.txt` with six values read from JSON and written again: two `RunListRequest`, two `RunListResponse` (without `next` and with it) and two `RunLogResponse`. It ran on the tree at 40f70c5 before the first edit (`before/`) and again after the edits (`after/`); `git stash` was not used.

- `diff -r before after` (`schema-diff.txt`): three files differ, in four lines, each a `description`.
- Compared as values (`compare.py`, `compare.out`): 35 of the 38 schemas are equal, and the other three differ in these four texts and in no other keyword:

| Schema | Member | Before | After |
| --- | --- | --- | --- |
| `run_list`, request (`RunListRequest`) | `after` | 80 bytes, one line | 245 bytes, three lines |
| `run_list`, answer (`RunListResponse`) | `next` | 74 bytes, one line | 325 bytes, four lines |
| `run_log`, answer (`RunLogResponse`) | `next` | 52 bytes, one line | 166 bytes, two lines |
| `run_log`, answer (`RunLogResponse`) | `more` | 90 bytes, one line | 315 bytes, four lines |

  These are the numbers of section 9 of the specification. Each new description is its comment without the `///` prefixes, the lines joined by one line feed.
- `wire.txt` is byte for byte the same before and after.

### The kind C cases

Run in the worktree at 8ecda80, as the fenced block of `test-cases.md` gives the cases 30 to 33; the output is `target/dev1-021/cases-28-33.out`.

| Case | Result |
| --- | --- |
| 28 | Nine lines: `crates/pero-contracts/src/api/log.rs`, `crates/pero-contracts/src/api/requests.rs`, `docs/open-questions.md`, `tasks/013-contracts-api/spec.md` and five files of `tasks/021-contracts-run-list-next/` (the two design reviews, `notes.md`, `spec.md`, `test-cases.md`). As expected |
| 29 | No output, exit code 0. As expected. It is the freeze check of this task |
| 30 | The first command prints nothing (exit code 1 of `grep`). The second prints `6 2 crates/pero-contracts/src/api/log.rs` and `7 2 crates/pero-contracts/src/api/requests.rs`. As expected |
| 31 | The first command prints nothing (exit code 1). The second prints the count 2 for `requests.rs` and 2 for 013. As expected |
| 32 | The first command prints nothing (exit code 1). The second prints the count 2 for `log.rs` and 2 for 013. As expected |
| 33 | One line, `at most 1 002 files`. As expected |
| 35 | `scripts/check.sh` ends with “all checks passed”, exit code 0 (`check-1.out`): 2 602 tests passed in 59 test results, none failed, none ignored; main had 2 602. As expected |

### Also run

- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit code 0, no warning (`clippy-linux.out`).
- `cargo doc -p pero-contracts --no-deps --locked`: exit code 0, no warning (`doc.out`). The new comments hold no intra-doc link and no bare URL.
- `cargo fmt` (inside the check) leaves the comment lines as given; the longest has 94 columns.

### Departures

None from the specification. Two remarks on the means:

- The probe was first built with `--locked`, which Cargo refused because the copied lock file had to be cut down to the probe’s dependencies; it was then built with `--offline` alone. The versions are those of the workspace, as said above.
- Case 9 of `test-cases.md` still quotes the parenthesis of NT1 of iteration 1; section 5 of the specification was followed, as design review 2 rules. `test-cases.md` was not edited.

### For the reviewer

- Nothing but `///` lines changed in `crates/`: the first command of case 30 proves it.
- `Cargo.lock`, every manifest, everything under `tests/` and every other crate and specification are as on main.

### Left under `target/`, from development 1

`target/dev1-021/` (208 MB), ignored by git: `probe/` (`Cargo.toml`, `Cargo.lock`, `src/main.rs`), `probe-target/` (its build output), `before/` and `after/` (38 schemas and `wire.txt` each), `apply.py`, `verify.py`, `compare.py`, and the output files `apply-dry.out`, `apply-write.out`, `verify.out`, `compare.out`, `schema-diff.txt`, `cases-28-33.out`, `probe-build-1.txt`, `probe-build-2.txt`, `check-1.out`, `clippy-linux.out`, `doc.out`. Beside it, the build output of the check, of the Linux lint and of `cargo doc`: `target/debug/`, `target/tmp/`, `target/x86_64-unknown-linux-gnu/`, `target/doc/`; 3.8 GB in all. Nothing was deleted and nothing was written outside `target/` but the files of this task. `cargo clean` in the worktree removes all of it.

## Publish

Publish, attempt 1, at 133b56f (integration 1 approved). No code, no specification and no test was changed in this step; this section is its one commit, and the push follows it.

- **Merge:** none was needed. After `git fetch origin`, `origin/main` is 5fd30e1, which the branch already holds (merge commit 1215159).
- **`scripts/check.sh`:** ends with “all checks passed”, exit code 0: 2 602 tests passed in 59 test results, none failed, none ignored. That is the count of main; the task adds and removes no test.
- **`cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`:** exit code 0, no warning.
- **`cargo build --workspace --locked`:** exit code 0.
- **Freeze check:** `git diff --exit-code main...HEAD -- tests/acceptance` prints nothing and ends with 0; the same with `origin/main...HEAD`. `git diff --numstat origin/main...HEAD` names `crates/pero-contracts/src/api/log.rs` (6 added, 2 removed), `crates/pero-contracts/src/api/requests.rs` (7 and 2), `tasks/013-contracts-api/spec.md` (29 and 9), `docs/open-questions.md` (16 and 0) and the files of this task folder; no manifest, no `Cargo.lock`, nothing under `tests/`.
- **Not run before the pull request:** any test on Linux. The job `check (ubuntu-latest)` of the pull request is the first.

Left under `target/publish-021/`, ignored by git: `check.log`, `clippy-linux.log`, `build.log` and the body of the pull request. Nothing was deleted.
