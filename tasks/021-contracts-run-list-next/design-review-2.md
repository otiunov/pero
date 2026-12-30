Verdict: approved

# 021-contracts-run-list-next: design review 2

Reviewed at b94ba15, one commit on design review 1 (87b78de): the diff `git diff 87b78de b94ba15` in full (`spec.md`, `test-cases.md`, `notes.md`, the section `## 021-contracts-run-list-next` of `docs/open-questions.md`), then the whole of `spec.md` and `test-cases.md` once more, against `design-review-1.md`, the specification of 013 (B9, B10, B11, B14 to B19, D13, section 11), the specifications of 114 (D9, HS4, HO5, HO8, HO9, HU2, HB2, HB3, A12, A15, case 61) and of 112 (TL5, SC3, SC4, FW5 to FW7, N3, N5, N13, A8, A13, unit case 79), the merged code of `crates/pero-state/src/file/history.rs` (read in full), `file.rs` (`create`, `write_run`), `file/blocking.rs`, and of `crates/pero-contracts/src/api/log.rs` (`LogBudget`), `api/run.rs` (`RunRef::list_order`) and `ids.rs` (`RunId::new`), and the board (branch `board`, read only).

This review is also the specification review of the sentences of 013 that the task changes. The one blocking finding of review 1 is closed, by a text that every page of the merged store keeps; I measured that, also for the case that the designer left untried. The nine P3 findings of review 1 are closed. Two new findings are of level P3 and block nothing. No P0, P1 or P2 is open.

The sections “For the acceptance test author”, “For the main session: the freeze”, “For the developer”, “For the code reviewer”, “For the integration tester” and “For the person” below are in their final form: the later steps need this file and the specification, not review 1.

## The findings of review 1

1. **P2, the last sentence of point 5 of the reworded B11. Closed.** The sentence is gone. In its place stand four sentences (specification, section 3.1, RL1, from “A walk is not a picture of the list at one moment” on), and each says only what follows from B10 and from point 2 of the same rule, so a backend keeps them without knowing when a walk began. The details and the runs are in point 1 below.
2. **P3, W9 and “the one exception”. Closed.** W9 names the damaged log of A8 of 112 with its three faces, section 4.3 says which of its points the store does not keep for that log, note 151.2 has the check that catches each face at the first answer that shows it, and the other way out is passed on to `pero-state`.
3. **P3, A4 and the take-back of section 3.4. Closed.** Section 3.4 keeps one sentence of B11 and gives that B11 exactly; D6 says that it does not rest on A2 of 114; A4 is asked for itself, with the three choices.
4. **P3, case 11 and the hunks. Closed.** “Twelve changed places”: twelve hunks with `-U0`, nine with the default context. Counted again on a copy: 12 and 9.
5. **P3, a dropped half and the cases tagged “all”. Closed.** The table “A dropped half” of `test-cases.md`, the two forms of the pointer line in section 6, W4, W16 and case 34. Its numbers are right (point 4 below).
6. **P3, the condition of NT1. Closed in the specification; case 9 was not carried along**, which is the new finding 11.
7. **P3, “never sent” is too broad. Closed.** Section 4.3 (point 1), D7, W10, note 151.3, case 21 and item 2 of section 1.
8. **P3, the mark of B11 and the source of D10. Closed.** The mark says what is new, and D10 says in what the form differs from the one of 102. A quotation in that row is the new finding 12.
9. **P3, point 2 of B11 without `after`. Closed.**
10. **P3, for other tasks. Closed as far as this task can.** HO9 of 114 is passed on to `pero-state` in section 12 and in `docs/open-questions.md`; note 151.5 is on the board, as a note for 151, 152, 153 and 161.

## New findings

11. **P3. Case 9 still quotes the parenthesis of NT1 of iteration 1.** Test cases, case 9: the sentence is the new text of NT1 “with … “(114, assumption A12; the number is of 021)””. Specification, section 5, NT1 and statement W1: the parenthesis now reads “(114, statement HB3 and assumption A12; the number is of 021)”. `notes.md` lists case 9 among the byte-identical cases, and that is the fault: NT1 changed and its case did not. Measured on a copy with every edit applied (`target/dr2-021/case-commands.out`): the text that the case quotes is found 0 times in 013, the one of section 5 once. A reviewer who takes the quotation by its letter would ask for a wrong change. **Until the case is corrected, section 5 of the specification governs**, and the developer and the code reviewer are told so below. Resolved by the parenthesis of section 5 in case 9, with the next touch of `test-cases.md`.
12. **P3. D10 quotes the board line for words that the board does not hold.** Specification, section 2, D10, “Follows from”: “The board line (“in the way 102 marked its changes of 101”)”. `CLAUDE.md`, “Main session and the board”: the board is the record. The row of 021 on the branch `board` holds no such words, and a search of the whole board for “marked its changes” finds nothing. The decision itself is right and was ruled in review 1 (point 5). Resolved by naming the source as what it is, or by leaving the quotation marks out.

## The five points

**1. Is finding 1 closed?** Yes.

*The new text, sentence by sentence.* (a) “A walk is not a picture of the list at one moment”: says nothing of an answer. (b) “A run that is a run of the list for only a part of the walk … is in one answer of the walk or in none; no run is in two, and the answers, read one after the other, are in the order of B9”: every answer holds only runs that follow its `after` and do not follow its `next` (B10; point 2), and the `after` of a request is the `next` of the answer before, so the answers of a walk cover ranges of addresses that do not overlap and that follow each other. (c) “A run that starts during the walk is promised to no answer, and it is in no answer whose `after` its address does not follow; it can be in a later answer all the same”: the first half promises nothing, the second is B10, the third is a possibility. (d) “So a client may conclude neither …”: advice to a client. None of the four asks more of a backend than the points 1 and 2 already do. I checked that mechanically too, without the store: for every backend that keeps the points 1 to 4 for each answer, under a history that the adversary changes at will at every request, the claims of (b) and (c) hold (`target/dr2-021/model2.py`: every state of up to 3 addresses at every request, 84 948 walks; 300 000 sampled walks over up to 14 addresses; no check failed; of the addresses that became a run during a walk, 88 480 were in an answer and 53 127 in none).

*Against the merged store.* In `file/history.rs` the pass offers only addresses that follow `after` to a selection that holds each address once and in order, the examination keeps that order, and `next` is the last run of a full page or the last candidate of a cut one. So a page holds only addresses between its `after` and its `next`, whatever happens beside the call. That is the reading; three runs measured it:

- **My probe of review 1, run again** (`dr1-021-store list`, output `target/dr2-021/store-list-rerun.out`): the same output as in review 1. 12 000 walks, 50 654 pages, no failure; and the walk of finding 1, in which the run with the suffix `0005` is in the second answer. The new text allows that (“it can be in a later answer all the same”), and case 36 describes it rightly.
- **Changes between two answers** (`target/dr2-021/probe`, `dr2-021-walks between 3000`, output `walks-between.out`): 3 000 walks over data roots in temporary folders, three scopes, both modes, limits 1 to 20; 59 199 answers, of which 621 cut (91 with no run), the longest walk 302 answers. Between the answers runs started through `create_run`, finished, became active again, were taken away by a rename to a dot name, and were created again at the same address. Every answer was held against a checker written from the head and the points 1 to 4, and was exactly the runs of the list, as they were when the call was made, between its `after` and its `next`. Every walk was held against the end of point 5. No check failed.
  - Runs that started at an address that follows the cursor and matches the request, and were then left alone: 9 810, all in a later answer. Runs that started elsewhere: 20 020, none in an answer. Of 16 969 runs that started in the second of the address at the cursor, 6 177 followed the cursor and matched the request.
  - **A run that is removed and created again with the same id.** It can happen in the store: `create_run` takes every address whose run folder is not there. In the daemon it needs the same second on the clock again and the same suffix, one of 1 679 616, so it is a matter of a clock that stands or was set back, or of a test that fixes the entropy. The sentence holds either way, because it is the address that is in at most one answer: 8 081 runs were created at an address without a folder, 1 261 of them at an address that an earlier answer of the walk had held, and none of those was in a later answer.
  - **A run whose state changes under `active_only()`.** 13 659 runs of the request finished between two answers (5 801 ahead of the cursor, 7 858 behind it) and 6 723 finished ones became active again (3 093 ahead, 3 630 behind), counted over the walks of both modes, of which two in five asked for active runs only. No run was in two answers, and every answer of a walk that asked for active runs only held exactly the runs that were active when it was made.
- **A run that starts while a call is at work, which the designer did not try** (`dr2-021-walks during 40 6 6000`, output `walks-during.out`). In the daemon the pass of `list_runs` runs on a blocking thread (`blocking::off_thread`) while the one thread of the runtime goes on, and `create_run` runs in place on that thread; the probe does the same on a Tokio runtime of one thread, with 6 000 foreign entries in the folder of one workflow and 6 000 in the folder of the markers, so that the pass takes a while. 240 walks, 9 443 answers (6 of them cut), 8 618 runs that started during a call; no check failed. Of the 1 730 that started in the range of the answer of their own call, 1 307 were in that answer and 423 were in none: found or not, as the specification says. Of the 5 168 that started at an address that does not follow the `after` of their call, or outside the request, none was in an answer. All 1 720 that started beyond the `next` of that answer were in a later one. Every run that was there before the walk was in an answer, once.

*Which sentence covers the run that starts during a call.* Two: the head of B11 (“the runs that match the request (B9), as the backend finds them while it answers”), which makes such a run a run of the list for that answer only if the backend found it, and the third new sentence of point 5 (“is promised to no answer, and it is in no answer whose `after` its address does not follow”). For a backend the points 1 and 2 govern, for the list as it finds it; for a client the end of point 5 says how little that promises. Case 36 says both, and note 151.7 keeps tests from expecting either outcome.

*The client.* A client written from the rule alone still walks to the end without loss or repeat of the runs that are there through the whole walk. The first three sentences of point 5 and the points 1, 3 and 4 are byte for byte those of iteration 1, point 2 gained only “when the request has one”, and the search of review 1 (291 521 requests) holds as it stood. Progress is the second sentence of point 2: `after.list_order(&next)` is `Less`.

**2. Did the rework break anything that was right?** No.

- **Byte-identical, by a script of my own** (`target/dr2-021/apply2.py`, which reads the pairs of old and new text out of both versions of the specification): the old text of all nine items; the new text of RL2, RL3, RL4, SL1, SL2, SL3 and SL4; the pointer line; the two paragraphs under the code blocks. Changed: the new text of RL1 and of NT1, and nothing else that is prescribed. RL1 differs in three places and in no other (`rl1diff.out`): the mark at the end of the head, the clause “when the request has one” in point 2, and the end of point 5. NT1 differs in its condition and its parenthesis.
- **The sections and cases that `notes.md` reports as byte-identical are so** (`sections.py`): the head of section 3, 3.3, the head of section 4, 4.1, 4.2, 8, 9, 10, the head of section 12 and its notes for 123 and 202 and for a later wave; the notes 151.1, 151.5 and 151.6; 28 cases and the fenced block of commands. The one hunk of `docs/open-questions.md` lies inside the section of 021.
- **The four comments are those that review 1 built and measured.** The two source files with the new comments, written again from iteration 2, are byte for byte the copies of review 1, on which `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and the 161 unit tests passed and from which the schemas were generated. So the schema comparison stands: four `description` texts, nothing else.
- **Nothing is widened or narrowed beyond the correction.** The removed sentence was an obligation that no backend could keep; the four sentences in its place follow from the points 1 and 2 (the model above). The other changes of a prescribed text are a mark, a clause that says what point 1 already said, and a note on a number of files. The B11 of section 3.4 is prescribed only for a dropped half; its one new sentence says what the store does with either answer of the person.
- **Still wording only.** With every edit applied to copies: `requests.rs` 7 added and 2 removed lines, `log.rs` 6 and 2, every one a `///` line; 013 29 added and 9 removed lines in twelve places. The commands of the cases 30 to 33 give on the copies what the cases expect.

**3. The P3 findings of review 1.** In the list above: all nine closed, 6 with the remainder that is finding 11 and 8 with the remainder that is finding 12.

**4. What is new, against the merged code of 112 and 114.**

- **D16, A11, W17.** Right. `RunId::new` writes the start time to the second and a suffix from a value that the caller passes in; `RunRef::list_order` puts the later run id first, then the space, then the workflow, in rising order. HS4, HO5, HO8 and A15 of 114 say what W17 takes from them. The three ways in which a new run follows the cursor (section 3.2, point 8) are all there are: a lower run id is an earlier second or the same second with a lower suffix, and an equal run id is a later space or workflow. That A11 is not for the person is right: a stronger promise would need another run id or another order.
- **Case 36.** Right; it is the walk of the probe above, with the same ids.
- **Note 151.7 and the line for 152, 153 and 161.** Right. The numbers are those of the designer’s run (`target/design2-021/run-1.txt`: 1 449 of 3 645), and mine agree in kind (6 177 of 16 969). A run that starts in a later second than every address is before every cursor: none of them was in an answer, in the designer’s run and in mine; case 61 of 114 starts its run that way.
- **The table “A dropped half” and section 3.4.** Right. Applied to copies for each case (`apply2.out`): without the run list half, eight changed places of 013 and `log.rs` alone with 2 removed and 6 added lines; without the log half, seven places and `requests.rs` alone with 2 and 7; with both, twelve places and 4 and 13. The B11 of section 3.4 stands in the specification exactly once and replaces the old B11 as one changed place; “no matching run” fits the old second sentence, which counts matching runs, and D9 and HU2 of 114.
- **Note 151.2, the check for the largest number.** Right. Run again (`store-note-rerun.out`, the same as in review 1). A note of 18446744073709551615 bytes: with the limit 2 the first answer already has `next` equal to the largest number; with the default limits the first answer holds an entry at that position. A note of 18446744073709551515 bytes: the second answer with the limit 2, and the first with the default limits, have that `next`. A position that saturated is the largest number exactly, and an answer that holds no such position is exact, so the check catches each face at the first answer that shows it. No sound log has that position. On an answer without `after` it is needed as the note says: the `next` of a tail is where a follower starts. The second check is the last sentence of B15 itself.
- **Note 151.3, the cut read from the end that may be sent.** Right. `LogBudget::of(&request).limit()` exists and is the most entries that `take` takes; TL5 of 112 sets `cut` whenever the lines of the scan ran out and the budget refused nothing, also when the budget is full; A13 of 112 says that the answer is then exact. Measured in review 1 (`target/dr1-021/store-big.out`, lines 21 and 22): a search from the end for a text of one late line gives that line with `cut` true, with the limit 1 and with the default limit; only the first is full by count and may be sent, the second has 1 entry of 200 and is not sent, as case 21 says. The exception does not meet the new sentence of B15: such an answer ends at the budget and not at the bound.

**5. The sections for the later steps** follow, in their final form.

## For the acceptance test author

The step writes no test and changes no file under `tests/acceptance/`. It changes one file, `tasks/021-contracts-run-list-next/notes.md`.

1. Read sections 8 and 9 of the specification.
2. On the head of the task branch, in the task worktree, run these seven searches. They are the five of `notes.md` (“The searches of section 8”) and the two that review 1 added.

```sh
# 1
for t in 'The last run of this answer' 'Only the runs that follow this one' \
  'The position to send as' 'a limit ended the answer' 'holds entries from' \
  'when more runs follow'; do
  echo "== $t"
  grep -rl -F --exclude-dir=node_modules --exclude-dir=target -e "$t" tests crates scripts docs .github
done
# 2
grep -rn -E 'get\("description"\)|\["description"\]' tests/acceptance --include='*.rs'
# 3
grep -rn -E '\bnext\b|\bmore\b' --include='*.rs' \
  tests/acceptance/tests/contracts_api tests/acceptance/tests/contracts_api_workflows_daemon
# 4
grep -rn -E 'RunList|RunLog|run_list|run_log' \
  tests/acceptance/tests/api_stub tests/acceptance/tests/api_server \
  tests/acceptance/tests/skeleton tests/acceptance/src
# 5
git ls-files | grep -i schema
# 6
grep -rn -E 'runs\.len\(\) *(<|!=|==)|\.runs\.length|has_more|hasMore|last_page' crates tests \
  --include='*.rs' --include='*.ts' --include='*.tsx' --exclude-dir=node_modules --exclude-dir=target
# 7
grep -rn -E 'request_schema|response_schema' crates --include='*.rs'
```

3. What they give at b94ba15 (`target/dr2-021/searches.out`). The first, second and fourth to seventh give the same on the tree of main 5fd30e1, and main changed no file of the two folders of the third, so a branch that was updated with main gives the same.
   - **1.** One file under each of the six headings: `crates/pero-contracts/src/api/requests.rs` for “The last run of this answer”, “Only the runs that follow this one” and “when more runs follow”; `crates/pero-contracts/src/api/log.rs` for the other three. No file under `tests/`.
   - **2.** Ten lines. Seven ask that a description is a text (`is_a_text`, `is_text`): two in `contracts_api/schemas.rs`, two in `contracts_api_workflows_daemon/schemas.rs`, three in `contracts_workflow/schema.rs`. One takes it and asks that it is not empty (`contracts_workflow/params.rs`, line 342). Two ask that a workflow member has none (`contracts_api_workflows_daemon/views.rs`, `is_none()`). None compares a description with a text.
   - **3.** 36 lines: 27 in `contracts_api` (`support.rs` 10, `views.rs` 7, `log.rs` 4, `backend.rs` 2, `decode.rs` 2, `commands.rs` 1, `schemas.rs` 1) and 9 in `contracts_api_workflows_daemon` (`requests.rs` 3, `backend.rs` 2, `forms.rs` 2, `schemas.rs` 2). They are forms only: lists of member names, the texts and values of the examples, `next: None` of test backends and the checks that it is `None`, the strict reading of a `null`, one answer with `more` true and the largest positions that measures the size of its JSON (`contracts_api/log.rs`, lines 224 and 225), and lines in which “more” or “next” is a plain word. None says that a short page is the last, that `next` is the last run, or that `more` true means an entry at `next`.
   - **4.** No output.
   - **5.** Six paths: `crates/pero-contracts/src/workflow/schema.rs` and five test files (`contracts_api/schemas.rs`, `contracts_api_workflows_daemon/schemas.rs`, `contracts_state/schemas.rs`, `contracts_step_log/schemas.rs`, `contracts_workflow/schema.rs`). No stored schema.
   - **6.** Four lines: two in `crates/pero-state/src/file/history.rs` (lines 352 and 358, where the store builds a page), and two names of frozen cases that only hold the words: case 10 of `state_history` (“the last page has no next”) and case 29 of `contracts_api` (“has more than 512 characters”).
   - **7.** Eight lines in three files: `crates/pero-contracts/src/api/command.rs` (4), `tests.rs` (2) and `workflow_daemon_tests.rs` (2) beside it.
4. Write under “Acceptance tests” in `notes.md`: the head commit; that the seven searches gave the above, or what differed; that no test was added and none changed; and that the list of files under `tests/acceptance/` is empty. Commit locally.
5. If a search finds a test that holds an old text or the old meaning, change nothing: the task goes back to the designer with the name of the test.

## For the main session: the freeze

Record the head commit of the acceptance step and an empty file list. With an empty list the first command of the freeze check of `CLAUDE.md`, `git diff --exit-code <commit> HEAD -- <files>`, has no path and must not be run: without a path it compares the whole tree. The freeze check of this task is one command, which is also case 29:

```sh
git diff --exit-code main...HEAD -- tests/acceptance
```

It prints nothing and ends with the exit code 0.

## For the developer

- Copy the texts between the fence lines under “New:” in sections 3.1, 4.1 and 5 of the specification into their places, byte for byte: RL1, RL4, SL1, SL2 and NT1 in `tasks/013-contracts-api/spec.md`; RL2 and RL3 in section 5.8 of 013 and in `crates/pero-contracts/src/api/requests.rs`; SL3 and SL4 in section 5.9 of 013 and in `crates/pero-contracts/src/api/log.rs`. Add the three marks of section 6: the pointer line and the two paragraphs. Touch no file outside the table of section 11.
- Do it with a script and not by hand: each old text stands exactly once in its file, the four comments once in 013 and once in the source, and the script should refuse anything else.
- **NT1: section 5 of the specification governs**, with the parenthesis “(114, statement HB3 and assumption A12; the number is of 021)”. Case 9 quotes an older one (finding 11).
- What the result looks like: `requests.rs` 7 added and 2 removed lines, `log.rs` 6 and 2, every one a `///` line indented by four spaces; 013 29 added and 9 removed lines in twelve places (twelve hunks with `git diff -U0`, nine with the default context).
- Run the commands of the cases 30 to 33, as the fenced block of `test-cases.md` gives them, and `scripts/check.sh`. Write under “Development” in `notes.md` what was done.
- Write and change no test.
- If the main session says that a half is dropped, follow section 3.4 or 4.4 and the table “A dropped half” of `test-cases.md`: without the run list half, eight places of 013 and `log.rs` alone; without the log half, seven places and `requests.rs` alone.

## For the code reviewer

- Review the local diff `git diff main...HEAD` in the task worktree. Check the cases 1 to 27 and 36, and case 34 only if a half was dropped.
- Compare “character for character” by a script: take each new text out of the fence lines of the specification and find it exactly once in its file, and find no old text. `target/dr2-021/apply2.py` in the worktree shows one way, if `target/` is still there.
- **Case 9 is checked against section 5 of the specification**, not against the parenthesis that the case quotes (finding 11).
- Measure W14 and do not only reason it (case 25): generate the schemas of the commands and of the types on main and on the branch and compare them. They differ in four `description` texts and in nothing else: `RunListRequest.after` 80 to 245 bytes, `RunListResponse.next` 74 to 325, `RunLogResponse.next` 52 to 166, `RunLogResponse.more` 90 to 315.
- The cases 13 to 23 and 36 are read against the specifications of 114 and 112. The measurements of this review and of review 1 are in the two review files; they need not be run again, because the task changes no code of a store.

## For the integration tester

Run the cases 28 to 33 and 35 in the task worktree, with the commands of the fenced block of `test-cases.md` for 30 to 33, and write the output of everything that differs. Expected: case 28 names only the two source files, `docs/open-questions.md`, `tasks/013-contracts-api/spec.md` and files of the task folder; case 29 prints nothing; case 30 prints nothing and then two lines (6 and 2 for `log.rs`, 7 and 2 for `requests.rs`); the first commands of 31 and 32 print nothing and end with the exit code 1, the second print the count 2 for each file; case 33 prints `at most 1 002 files`; case 35, `scripts/check.sh`, ends with “all checks passed”. No command changes a tracked file. With a dropped half the table “A dropped half” has the values.

## For the person

Nothing new since review 1; the board already holds the first two.

1. **A4, a question of its own.** A run whose run state or run context cannot be read is silently absent from `pero runs`, from the dashboard and from the MCP tool; only the daemon’s log names it. This holds with either answer to A2 of 114: the store leaves such a run out in both cases, and if the run list half is taken back, one sentence of B11 stays that says so. The choices and what each costs:
   - **Leave it so**, as the design does. Nothing is built. An operator learns of damaged runs only from the daemon’s log, and an agent that works through MCP never does. A list that looks whole can lack runs.
   - **A member in the answer of `run_list`**: the number, or the addresses, of the runs in the range of the answer that could not be read. A contracts task of its own: it changes `RunListResponse`, its schema and an example of 013, and with them frozen cases through specification review; 151 fills the member from what the store already returns beside a page; 152 and 161 each show a line.
   - **Another place than the run list**, such as a count in the answer of the daemon’s status. Also a contracts task; it tells that damage exists, not where.

   The design goes on with the first: the other two add a member and take nothing of 021 back.
2. **A1, a consequence of A2 of 114 and A1 of 112.** No member says that an answer was cut. A view that wants 50 runs may get fewer, or none, with a `next`, and asks again; a search in a log above 64 MiB comes in several answers, some of them empty. No decision is needed unless the person wants a member `cut`, which changes two types.
3. **The two assumptions that the task rests on**, A2 of 114 and A1 of 112, are with the person already. Each half is taken back alone if one is refused: before development by a word of the main session to the developer (sections 3.4 and 4.4), after the merge by a contracts task of one small diff.
4. **A11 is not for the person**, and I agree: a walk through the run list is not a picture of one moment, because a run id holds the start time to the second and a random suffix. Nothing here could be decided otherwise without another run id or another order.

## For the main session: what to pass on

- **To 151:** section 12 of the specification, notes 151.1 to 151.7. They replace, for what 021 changes, the notes of 114 (its items 151.1 and 151.3) and of 112 (N1 and N5). What the board note of review 1 passed on as findings 2 and 7 is now in the notes 151.2 and 151.3. New is note 151.7: no test and no seed of the stub expects a run that starts between two answers of a walk to be absent from the later answers, or to be present in them.
- **To 152, 153 and 161:** the four bullets of section 12 under their heading, with note 151.5 (a stub seed that leads to cut answers) and the new bullet on runs that start during a walk.
- **To `pero-state`**, three points of level P3 (section 12): the comment of `LogRead::answer`; HO9 of 114; a note whose length makes the positions saturate could fail the call.
- **`023-contracts-reload-faults`** is on the board as review 1 ruled; nothing changes.
- **Backlog of this design:** findings 11 and 12.

## What was run, and what was not

Run for this review, all under `target/dr2-021/` in the task worktree, every command with a time limit, every binary under an alarm, none ended by it:

- `apply2.py` (output `apply2.out`): the prescribed texts of both iterations compared, and the development simulated on copies for both halves and for each dropped half. `rl1diff.py` and `sections.py`: what changed between the iterations, by sentence, by section and by case.
- The commands of the cases 30 to 33 on the copies, and the two parentheses of finding 11 (`case-commands.out`).
- `probe` (`dr2-021-walks`, built offline in release mode into `target/dr2-021/cargo-target/`): the parts `between` (3 000 walks, about four minutes) and `during` (240 walks) of point 1, both with the exit code 0, after short trials of each (`walks-*-trial*.out`).
- The probe of review 1 again, its parts `list` and `note` (`store-list-rerun.out`, `store-note-rerun.out`): the same output as in review 1.
- `model2.py` (output `model2.out`): the model of point 1.
- The seven searches, on the head (`searches.out`) and, with `git grep`, on the tree of main.
- `git merge-tree --write-tree main HEAD`: the merge with main 5fd30e1 is clean. The command wrote one tree object that nothing refers to and touched no ref, no index and no file.

Not run again, because the four comments are byte for byte those of iteration 1: the schema comparison and the lints and unit tests of the copy of `pero-contracts`. Not run again: the part `big` of the probe of review 1; its output of review 1 is cited.

Not checked:

- `scripts/check.sh` with the new comments on the whole workspace: I change no file of the tree.
- Anything on Linux. The promise for a run that stays through a walk rests on A15 of 114, which was tried on APFS only; so was the part `during`.
- By reading only, as in review 1: a refusal of the storage, a folder that cannot be listed, and `NoLineEnd`.

## Left under `target/`

`target/dr2-021/`, 109 MB, ignored by git, nothing of it committed: `cargo-target/` (build output), `probe/` (`Cargo.toml`, `Cargo.lock`, `src/main.rs`), `sim/` (the copies of 013 and of the two source files for the three cases), the scripts `apply2.py`, `rl1diff.py`, `sections.py`, `model2.py` and `searches.sh`, copies of the board and of the specification and test cases of iteration 1, and the output files (`*.out`, `*.txt`, `*.time`, `design2.diff`). `target/dr1-021/` (679 MB) is as review 1 left it; nothing of it was changed. `cargo clean` in the worktree removes all of it. The temporary folders of the probes were removed by the probes themselves; the 51 folders named `.tmp…` in the temporary directory of the system are older than this session’s first probe and are not mine. Nothing was deleted by a command, and no file of the tree other than this review was changed.
