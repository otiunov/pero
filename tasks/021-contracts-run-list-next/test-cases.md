# 021-contracts-run-list-next: test cases

Design pass 1, iteration 2; `notes.md`, “Design 2”, lists the cases that changed. The statement numbers W1 to W17 refer to `spec.md`, section 7; RL1 to RL4, SL1 to SL4 and NT1 are the items of its sections 3.1, 4.1 and 5.

Kinds:

- **R**: checked by the code reviewer by reading; no automated test. The reviewer reads the local diff between main and the task branch, `git diff main...HEAD` in the task worktree, the files of that worktree, and the statements of the specifications of 112 and 114 that a case names. There is no pull request at that step.
- **C**: a command that the integration tester runs in the task worktree; it changes no tracked file.

**There is no case of kind A and none of kind U.** The task changes sentences. No function of the crate can check a rule of section 7 of 013, as its own test cases say (“The rules of section 7 … have no case here”), and no test of the repository holds the text of a comment or of a schema description (specification, section 8). A test that held one of the new sentences would be a test of a sentence and would freeze its wording; none is written.

**The task needs no acceptance target.** The acceptance step consists of this, and of nothing else:

1. Read sections 8 and 9 of the specification.
2. Repeat the searches of section 8 on the head of the task branch; `notes.md` has the commands, the five of the design and the two that design review 1 added (“For the acceptance test author”). They must show what section 8 says: no test holds one of the old texts, no test compares a description, no test asserts the old meaning.
3. Write under “Acceptance tests” in `notes.md`: no test was added, none was changed, and the list of files under `tests/acceptance/` is empty. The main session records the head commit and that empty list for the freeze check.
4. If a search finds a test that holds an old text or the old meaning, that is a finding against the specification. The author changes no test: the task goes back to the designer with the name of the case.

**The tags.** Every case carries the half it belongs to: RL (the run list, assumption A2 of 114), SL (the step log, assumption A1 of 112), NT (the note, which stays with either answer of the person) or “all”. When the main session says that a half is dropped before development, its cases are not checked and case 34 is checked for that half in their place.

**A dropped half and the cases tagged “all”.** The cases tagged “all” are written for both halves. With one half dropped they are checked with the values of this table, which follow from sections 3.4, 4.4 and 6 of the specification; the numbers were counted on copies with the edits applied (`notes.md`, “Design 2”).

| What | Both halves | Without the run list half | Without the log half |
| --- | --- | --- | --- |
| The pointer line (case 10) | As section 6 gives it | Its second sentence reads “For the run list: the last sentence of B11.”, and it names “sections 3.4, 4 and 5” | No sentence “For the step log: …”, and it names “sections 3 and 5” |
| The paragraphs after the code blocks (case 10) | After 5.8 and after 5.9 | After 5.9 only | After 5.8 only |
| The changed places of 013 (case 11) | Twelve | Eight: the pointer line; B11, with the one sentence of section 3.4 behind its two old ones; the two comments of section 5.9 and the paragraph after its block; B15; B17; the note | Seven: the pointer line; the row D13; the two comments of section 5.8 and the paragraph after its block; B11; the note |
| The diff of `crates/` (cases 12 and 30, statement W4) | Two files, 4 removed and 13 added lines | `src/api/log.rs` alone: 2 removed, 6 added | `src/api/requests.rs` alone: 2 removed, 7 added |
| The files of case 28 | As the case says | Without `requests.rs` | Without `log.rs` |
| Cases 24 to 27, 29 and 35 | As written | As written, for the places that remain | As written, for the places that remain |

## Cases

### The texts in their places

| # | Half | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | RL | The task worktree after development | Read rule B11 in section 7 of `tasks/013-contracts-api/spec.md` | It is the new text of RL1, character for character: the head, which ends with the mark “(Text of 021: everything after the first clause of this rule, the five points below included.)”, and the five numbered points, each indented by two spaces. The old second sentence (“`next` is present exactly when at least one more matching run follows …”) is gone | W1 | R |
| 2 | RL | The same | Read the row D13 in section 2 of 013 | The clause reads “and names the address to continue after (“the address” is of 021)”. The rest of the row is as on main | W1 | R |
| 3 | RL | The same | Read the code block of section 5.8 of 013 | The comment of `after` of `RunListRequest` is the three lines of RL2 and the comment of `next` of `RunListResponse` the four lines of RL3, each line indented by four spaces. Nothing else of the block differs from main | W2 | R |
| 4 | RL | The same | Read `crates/pero-contracts/src/api/requests.rs` | The comments of `RunListRequest::after` and of `RunListResponse::next` are those of case 3, line for line. Each stands directly above the `#[serde(…)]` attribute of its member. The attributes and the members are as on main | W3 | R |
| 5 | SL | The same | Read rule B15 in section 7 of 013 | It is the new text of SL1, character for character. Its first sentence is the first sentence of main. It ends with the mark that names what 021 changed | W1 | R |
| 6 | SL | The same | Read rule B17 | It is the new text of SL2. The second and the third sentence are those of main, word for word: “The note is offered …” and “Without `after` the search goes from the end of the log backwards and stops when the budget refuses an entry or the start of the log is reached …” | W1, W10 | R |
| 7 | SL | The same | Read the code block of section 5.9 of 013 | The comment of `next` of `RunLogResponse` is the two lines of SL3 and the comment of `more` the four lines of SL4. The comment of `ended` and every comment of `RunLogRequest` are as on main | W2 | R |
| 8 | SL | The same | Read `crates/pero-contracts/src/api/log.rs` | The comments of `RunLogResponse::next` and of `RunLogResponse::more` are those of case 7, line for line. The comment of `ended`, the derives and the members are as on main | W3 | R |
| 9 | NT | The same | Read the note for 110 and 111 in section 11 of 013 | The sentence is the new text of NT1, with “at most 1 002 files” and “(114, assumption A12; the number is of 021)”. The rest of the note is as on main | W1 | R |
| 10 | all | The same | Read the head of 013 and the paragraphs after the code blocks of sections 5.8 and 5.9 | The pointer line of section 6 of the specification stands as a paragraph of its own directly under the line “Design pass 1, iteration 2. …”. One paragraph follows the sentence about `ParamName` and `ParamValue`, and one the sentence about `LogEntry` and `LogPosition`, with the two texts of section 6 | W1 | R |
| 11 | all | The local diff of `tasks/013-contracts-api/spec.md` | Read every hunk | Twelve changed places, these and no other. They are twelve hunks with `git diff -U0` and nine with the default context, where the two comments of section 5.9 join into one hunk and B11, B15 and B17 into one. The places: the pointer line; the row D13; the two comments of section 5.8 and the paragraph after its block; the two comments of section 5.9 and the paragraph after its block; B11; B15; B17; the note for 110 and 111. B9, B10, B12 to B14, B16 and B18 to B20, the table of the run commands, K1, X6 and the examples of section 8 are untouched | W1 | R |
| 12 | all | The local diff of `crates/` | Read it | Two files, `src/api/requests.rs` and `src/api/log.rs`. Four removed lines, the four old comments, and thirteen added lines, all `///` comments. No type, member, attribute, constant, function or test changes; `src/api/mod.rs` and every `Cargo.toml` are not in the diff | W4 | R |

### What the new texts say

| # | Half | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| 13 | RL | The new B11, and HO3 to HO6 of the specification of 114 | Hold each of the three ends of a page of the store (HO4) against the head and the points 1 to 4 of B11 | The last page (no `next`) keeps point 1. The full page keeps points 2 and 3 as “full”: the limit of runs, a further run found, `next` the last run. The cut page keeps points 2 and 3 as “cut” and point 4 by HO6: `next` is the last address examined, the runs are all the listed ones up to it, and more than the slack of addresses gave no run. Every page keeps the head: at most the limit, and an unlisted candidate is in no answer and fails no call (HU2) | W6 | R |
| 14 | RL | The new B11, and the cases 55, 56 and 57 of the test cases of 114 | Read the first page of each case as an answer of the command | Case 55, limit 2: no run and `next` `r(15)`: allowed, by point 3 “none” and point 4 (35 addresses gave no run). Case 56 with the limit 8: one run, `next` that run, and runs follow: allowed as cut, with fewer runs than the limit. Case 57, limit 2: two runs and `next` `r(10)`, which is not the last run and is the address of no usable run: allowed, by points 2 and 3. Under the old B11 the first and the third were not allowed. The second kept the old letter, which did not ask for a full page; the new B11 allows it only as a cut answer | W6 | R |
| 15 | RL | The new B11 and the two comments of RL2 and RL3 | Read the eight points of section 3.2 of the specification, each against the sentence it names | Each point follows from that sentence; point 8 is the end of point 5 of B11, from “A walk is not a picture” on, read with B9 and V1 of 013. No sentence of the two comments says more than B11: “Without it the answer holds the list to its end” is point 1; “with it, nothing says that a run follows” is point 2; “unless the daemon ended the answer early” is the cut answer of point 3 | W7 | R |
| 16 | RL | Point 5 of the new B11, with HO8 of 114 and case 60 of its test cases | Read why a walk ends | Every `next` follows the `after` of its request (point 2) and is an address that the history holds (point 3), so no two requests of a walk have the same `after`, and a history that does not change is walked in finitely many answers. Case 60 of 114 is such a walk over 40 damaged folders: three calls, every run once | W7 | R |
| 17 | RL | The new B11 | Try each of the seven answers of section 3.3 against it | None is allowed, each by the sentence that section 3.3 names. In particular: an answer with `next` and fewer runs than the limit that is not cut; a cut answer of a backend that met no address without a run; a `next` equal to `after` | W8 | R |
| 18 | RL | The comment of RL2 alone, as an agent reads it in the request schema of `run_list` | Read it without B11 and without the answer type | It says what to send (“the `next` of the answer before”), how long (“until an answer has no `next`”) and that a short or an empty answer is not the end (“only an answer without `next` ends the list”) | W7, decision D8 | R |
| 19 | SL | The new B15 and B17, and FW2 to FW6 of the specification of 112 | Hold each of the three ends of a read with `after` (FW3, FW4, FW5) against B15, with a search and without one | FW3 is the second sentence, first half: the refused entry, `more` true. FW4 is its second half: no refusal, the log read to its end, `more` false. FW5 is the third sentence: no refusal, the bound reached, `next` the position after the last whole line, `more` true, with entries or without. FW6 is the first half of the last sentence. The second half of the last sentence holds in all three for a log whose note is sound, and the specification names the one damaged kind of log that is the exception, with its three faces (W9), and the two checks of 151 for it (note 151.2) | W9 | R |
| 20 | SL | The new B15, and the cases 59 and 61 of the test cases of 112 | Read the cut answers of those cases as answers of the command | `[b(67107)@67107000] next 67108000 more`: allowed, an entry and the bound. `[] next 67108000 more` and `[] next 71999000 more`: allowed, no entry and the bound; `next` is above `after` in each. Under the old B15 none was allowed, because no entry was refused | W9 | R |
| 21 | SL | B14, B17 and the new B15, and case 60 of the test cases of 112 | Read the cut answers of that case, which have no `after`, as answers of the command | `[] next 72000000` for the search of a line that lies before the part that was read: not allowed. It is not “the last matching lines” of a search that went on until “the start of the log is reached” (B17, third sentence): the log holds a matching line. The other two cut answers of the case happen to hold the last matching line of the log, but the store did not look before the part it read and says `cut`; a search from the end has no end at the bound (B17, third sentence; B15, fourth sentence), so the command sends neither on the word of the store. Each holds one entry where the request allows 200. A cut answer from the end that holds as many entries as the request allows is another matter, and the case has none: it is full by count, no entry before those could be taken, and it is the answer that B14 and B17 ask for (112, A13; in unit case 79 of 112 the request without `after`, with the limit 2 and a scan of 100 bytes, gives `[e4@131, e5@176] next 214`, cut). The command may send that one, and no other | W10 | R |
| 22 | SL | B14, B19, B20, the new B15 and the comments of SL3 and SL4 | Read the nine points of section 4.2 of the specification, each against the sentence it names | Each point follows. No sentence of the two comments says more than the rules: “an entry need not follow `next`” is the third sentence of B15. The comment of `ended` (“With `more` false, the answer then reaches the end of the whole log”) is still right | W11 | R |
| 23 | SL | B14 to B19 as they stand after the task | Try each of the seven answers of section 4.3 against them | None is allowed, each by the sentence that section 4.3 names | W12 | R |
| 24 | all | 013 and the two source files, after development | Look for a number of a bound | The new texts hold none: not 32, 33, 533, 64 MiB or 67 108 864, and no name of a constant of `pero-state`. B11 says “(114 sets it)” and B15 “(112 sets it)” | W13 | R |
| 25 | all | The local diff of `crates/` and section 9 of the specification | Read what can change in a generated schema | Only documentation comments changed, and `schemars` takes nothing else of a schema from a comment, so the schemas of `RunListRequest`, `RunListResponse` and `RunLogResponse` differ from those of main in the four `description` texts of section 9 and in nothing else. No attribute `#[schemars(…)]` or `#[serde(…)]` is in the diff | W14 | R |
| 26 | all | Sections 3.4 and 4.4 of the specification and the local diff | Sort every hunk of the diff into a half | Every hunk belongs to RL, to SL or to NT1. The pointer line has one sentence for each. Putting back the old texts of one list leaves every sentence of the other half and NT1 as it is. Of the run list half one sentence of B11 stays when the half is taken back, the one that section 3.4 gives, and it names neither the log nor the note | W16 | R |
| 27 | all | Section 8 of the specification | Read its five points against the tests under `tests/acceptance/` | No frozen case holds a text that changed or asserts the old meaning | W15 | R |
| 36 | RL | Point 5 of the new B11; `RunId::new` in `crates/pero-contracts/src/ids.rs` and `RunRef::list_order` in `crates/pero-contracts/src/api/run.rs`; HS4, HO5 and HO8 of 114 | Read the end of point 5, from “A walk is not a picture” on, against them. Then take the walk of design review 1, finding 1: one workflow, the newest run at `03:05:00` with the suffix `lfls`, the limit 1, and after the first answer a run that starts in the same second with the suffix `0005` | A run id is the start time to the second and a suffix taken from a value that the caller passes in, and `list_order` puts the greater run id first, then the space, then the workflow: the order is one of addresses. In the walk, the address with `0005` follows the cursor, which is the address with `lfls`; the second answer of the store holds it, and point 2 demands it there. Point 5 allows that (“it can be in a later answer all the same”) and would allow its absence too (“is promised to no answer”). The other sentences hold of every page: a page holds only addresses that follow its `after` (HS4), so no run is in two answers, the answers are in order one after the other, and a run is in no answer whose `after` its address does not follow. No sentence of RL1 to RL4, of section 3.2 or of section 12 of the specification says that a run which starts during a walk is absent from the later answers, or that run ids are in the order in which runs start | W17 | R |

### Commands

| # | Half | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| 28 | all | The task worktree, after development | `git diff --name-only main...HEAD` | Every line is `crates/pero-contracts/src/api/log.rs`, `crates/pero-contracts/src/api/requests.rs`, `docs/open-questions.md`, `tasks/013-contracts-api/spec.md` or a file of `tasks/021-contracts-run-list-next/` | W1, W4, W5 | C |
| 29 | all | The same | `git diff --exit-code main...HEAD -- tests/acceptance` | No output and the exit code 0 | W5, W15 | C |
| 30 | all | The same | `git diff -U0 main...HEAD -- crates \| grep -E '^[+-]' \| grep -vE '^(\+\+\+\|---) ' \| grep -vE '^[+-]    /// '`, and then `git diff --numstat main...HEAD -- crates` | The first prints nothing: every changed line of `crates/` is a `///` comment indented by four spaces. The second prints two lines: 6 added and 2 removed in `crates/pero-contracts/src/api/log.rs`, 7 added and 2 removed in `crates/pero-contracts/src/api/requests.rs` | W4 | C |
| 31 | RL | The same | ``grep -rn -F -e 'The last run of this answer' -e 'Only the runs that follow this one' -e 'names the run to continue after' -e 'one more matching run follows' crates tasks/013-contracts-api/spec.md``, and then ``grep -c -F -e 'Only the runs that follow this address in the list: send the `next` of the answer' -e 'The address at which this answer stopped: send it as `after` to read on. Without it' crates/pero-contracts/src/api/requests.rs tasks/013-contracts-api/spec.md`` | The first prints nothing. The second prints the count 2 for each of the two files | W1, W2, W3 | C |
| 32 | SL | The same | ``grep -rn -F -e 'a limit ended the answer' -e 'in order to read on.' -e 'was refused, `next`' -e 'never below `after`.' -e 'or the log ends, and' -e 'count against no limit. ' crates tasks/013-contracts-api/spec.md``, and then ``grep -c -F -e 'The position to send as `after` in order to read on: the end of the log, as it was' -e 'True when the answer stopped before the daemon had read the log to its end: read on' crates/pero-contracts/src/api/log.rs tasks/013-contracts-api/spec.md`` | The first prints nothing. The second prints the count 2 for each of the two files | W1, W2, W3 | C |
| 33 | NT | The same | `grep -o -F -e 'at most 1 000 files' -e 'at most 1 002 files' tasks/013-contracts-api/spec.md` | One line: `at most 1 002 files` | W1 | C |
| 34 | RL or SL | The task worktree, after a development in which the main session dropped one half | `git diff main...HEAD -- tasks/013-contracts-api/spec.md crates`, read for the places of the dropped half | Without the log half, no place of it differs from main: B15, B17, the two comments in section 5.9 of 013 and in `log.rs`; the pointer line has no sentence “For the step log: …” and there is no paragraph after the block of section 5.9. Without the run list half, D13 and the two comments in section 5.8 of 013 and in `requests.rs` are as on main, there is no paragraph after the block of section 5.8, and B11 is the text of section 3.4, character for character: the two sentences of main, the one sentence on a run that cannot be used and the mark “(The last sentence is of 021.)”; the pointer line names it as “the last sentence of B11”. In case 30 the file of the dropped half is then missing from both outputs, and the case 31 or 32 of the dropped half is not run. The table under “A dropped half” has the numbers | W16 | R |
| 35 | all | The task worktree, after development | `scripts/check.sh` | It ends with “all checks passed” and the exit code 0. The frozen schema cases of 013 (78 to 82) and of 016 run in it and pass: every description is still a text that is not empty, and no member of a schema moved | W5, W14 | C |

In the table a `\|` stands for the character `|` of the command. The commands of the cases 30 to 33 as they are typed, with the patterns in single quotes so that the shell does not read the backticks:

```sh
# case 30
git diff -U0 main...HEAD -- crates | grep -E '^[+-]' | grep -vE '^(\+\+\+|---) ' | grep -vE '^[+-]    /// '
git diff --numstat main...HEAD -- crates

# case 31
grep -rn -F -e 'The last run of this answer' -e 'Only the runs that follow this one' \
  -e 'names the run to continue after' -e 'one more matching run follows' \
  crates tasks/013-contracts-api/spec.md
grep -c -F -e 'Only the runs that follow this address in the list: send the `next` of the answer' \
  -e 'The address at which this answer stopped: send it as `after` to read on. Without it' \
  crates/pero-contracts/src/api/requests.rs tasks/013-contracts-api/spec.md

# case 32
grep -rn -F -e 'a limit ended the answer' -e 'in order to read on.' -e 'was refused, `next`' \
  -e 'never below `after`.' -e 'or the log ends, and' -e 'count against no limit. ' \
  crates tasks/013-contracts-api/spec.md
grep -c -F -e 'The position to send as `after` in order to read on: the end of the log, as it was' \
  -e 'True when the answer stopped before the daemon had read the log to its end: read on' \
  crates/pero-contracts/src/api/log.rs tasks/013-contracts-api/spec.md

# case 33
grep -o -F -e 'at most 1 000 files' -e 'at most 1 002 files' tasks/013-contracts-api/spec.md
```

A `grep` that finds nothing ends with the exit code 1; that is the expected end of the first command of the cases 30, 31 and 32.

## Coverage

| Statement | Cases |
| --- | --- |
| W1 | 1, 2, 5, 6, 9, 10, 11, 28, 31, 32, 33 |
| W2 | 3, 7, 31, 32 |
| W3 | 4, 8, 31, 32 |
| W4 | 12, 28, 30 |
| W5 | 28, 29, 35 |
| W6 | 13, 14 |
| W7 | 15, 16, 18 |
| W8 | 17 |
| W9 | 19, 20 |
| W10 | 6, 21 |
| W11 | 22 |
| W12 | 23 |
| W13 | 24 |
| W14 | 25, 35 |
| W15 | 27, 29 |
| W16 | 26, 34 |
| W17 | 36 |

Counts: 36 cases. Kind R: 29 (the cases 1 to 27, 34 and 36). Kind C: 7 (the cases 28 to 33 and 35). Kind A: none. Kind U: none.

By half: RL 12 (1 to 4, 13 to 18, 31, 36), SL 10 (5 to 8, 19 to 23, 32), NT 2 (9, 33), all 11 (10 to 12, 24 to 30, 35), and case 34 for a dropped half.
