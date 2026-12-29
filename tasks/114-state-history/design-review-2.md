Verdict: approved

# Design review 2 of 114-state-history

Reviewed: the revision `65a875f..50cce62`, one commit, in `spec.md`, `test-cases.md`, `notes.md` and the section `## 114-state-history` of `docs/open-questions.md`, against `design-review-1.md`, the specifications of 110, 013 and 130, the contract types in `crates/pero-contracts/src/api/requests.rs` and the lines of 021, 113 and 151 on the board.

No P0, no P1 and no P2 is open. The two P2 findings of review 1 are closed in every place that review named. The revision changed sentences only: no statement of section 7, no value of section 5 and no case of kind A. Three new P3 findings go to the backlog; two of them come from wording that review 1 itself proposed.

## 1. The findings of review 1

| # | Level | State | What was checked |
| --- | --- | --- | --- |
| 1 | P2 | Closed | D3: `answer` is the answer of the command when `cut` is `false`, and no command sends the `answer` of a cut page before B11 of 013 is reworded. Section 12, “Contracts”: “Who waits” is replaced by “The order” (114, then 021, then the design of 151) and “Until B11 is reworded” (151 keeps B11 itself: it joins pages up to a bound of its own and answers `internal` beyond it, also for good if the person refuses A2). Notes 1 and 3 for 151 and A2 say the same. `docs/open-questions.md` has the order in the entry of the contracts task. No sentence is left that lets a command pass a cut page on. The board holds `021-contracts-run-list-next` (depends on 013), and 151 depends on 154, 114 and 021. The code `internal` is the one of 013 (B7, status 500) |
| 2 | P2 | Closed | Section 12, note for 113, item 4: the marker is out of the leftovers that only a cleanup removes; the daemon removes it with `take_run` (110, T1, answer 3, `Leftover`); a listing with `active_only` reports it until then (HE1, HE2); the three reasons agree with 110 (N5: the marker is step 4 and `run.json` step 8; K1). The last sentence of the item is wider than it should be: finding 9, P3 |
| 3 | P3 | Taken | D13 says that the time was measured with a warm cache only and that HC1 rests on G3 of 110; a new note of section 12 is for any task that makes a method of `RunStore` wait; the other choice, the reads on the blocking thread, is in the note for 301 as a later change of the specification; A9 is marked for the person. HT2 already names G3 and is unchanged |
| 4 | P3 | Partly, the rest is backlog | Case 53 says that its first verdict is the Linux check of the pull request and that its expected value was derived. Open: a unit case that gives the name conversion its bytes without a file, so that it runs on the Mac; and whether “the least in the order of its bytes” of HF1 compares the name as it is or as `first` writes it |
| 5 | P3 | Partly, the rest is backlog | Section 4 names the property, and it is assumption A15, with what was tested (APFS) and what was not (Linux). An address met twice is kept once (case 73, third round); an entry that is gone when its kind is asked is passed over (case 74, by reading). Open: the same words inside HO9 and HD7; a kind U case for the half of the helper that tells “nothing there” from an empty folder; a test of the property on Linux |
| 6 | P3 | Closed | D7 names the two ordinary ways to a cut page (110, N7: a failed start leaves the run folder; 130, A9: no retention by default; HC2). A2, A3 and section 12 follow |
| 7 | P3 | Closed | A11 is marked for the person, with the consequence and the other choice. D15 and HR1 are unchanged |
| 8 | P3 | Taken, two wordings are backlog | The note for 202 looks at `cut` and at `unlisted`; the contracts entry names the schema descriptions and the 1 002; A8 gives the reading of HO8, and section 4 lists the three other places of the 110 specification. The texts of HO8 and of HX5 themselves are unchanged, for the backlog |

## 2. New findings

### P3, for the backlog

**9. P3. “A cleanup never writes or removes anything in `active`” is wider than the rule it stands for.**

- Where: section 12, note for 113, item 4, the last sentence.
- Against: the first sentence of the same item (a temporary file `.` + name + `.tmp` that is old is a leftover that only a cleanup can remove); 110, K4 (such a file “can stay in any folder the store writes to”, so also in `active`); 110, design review 1, finding 4 (“temporary files in `active`, and in run folders that it removes, go with the cleanup”), which the board line of 113 passes on.
- What is wrong: a death inside step 4 of N5 leaves `.<marker name>.tmp` in `active`, and nothing writes that file again. By the last sentence of the item nobody ever removes it. The sentence is the wording that review 1 asked for in finding 2, and that wording was too wide: the rule is about markers.
- What resolves it: “a cleanup never writes or removes a marker; the one thing it may remove in `active` is a temporary file that is old”. Pass this finding to the designer of 113 with section 12.
- Why P3: both readings are harmless. Such a file is never listed (110, M2; HD5 here), and there is at most one for each crash. The P2 of review 1, the removal of markers by a second process, stays closed.

**10. P3. A cut page can hold as many runs as the limit, and the join of 151 then needs one more call.**

- Where: section 12, “Until B11 is reworded” and note 3 for 151; A2 (“fewer runs than the limit, also none”).
- Against: HO4, item 3 (“which can be `L` runs, fewer or none”); 013, B11.
- What is wrong: with `L` listed and 33 other addresses in one window the page is cut and holds `L` runs. A2 words the cut page as always shorter. For the join it matters: 151 has its `L` runs and still does not know whether a run follows, so it calls the store again, with the limit 1, only to decide `next`. A run that comes back is not part of the answer, and the `next` of the joined answer is the address of its own last run, not the `next` of the store. “Joins the pages”, taken by the word, gives `L + 1` runs.
- What resolves it: one sentence in note 3 for 151, or the designer of 151 gets this finding. B11 itself says what the answer must be, so it is P3.

**11. P3. Small things.**

- Section 12, “Contracts”, “What”: “the descriptions of the two members in the published schema of `run_list` (013, K1)”. K1 of 013 is about the seven request types, so it covers `after`. `next` is a member of the answer type, which derives `JsonSchema` too (`crates/pero-contracts/src/api/requests.rs`, line 235); whether anything publishes that schema is for 021 to look up. The sentence repeats finding 8 of review 1, so the imprecision is mine.
- D7: “as a full disk often does” says more than anyone measured; review 1 said “can”. Nothing depends on how often.
- Section 4, “The pass and what a folder listing gives”: “HO8, as HO9 carries it to a data root that changes” gives HO9 a promise that its text does not make. The reading is right, and its place is HO9, with the backlog part of finding 5.

## 3. What the main session asked

1. **Each P2 closed in every place that review 1 named.** Yes: the table of section 1. For finding 1: D3, section 12 (“Contracts”, the former “Who waits”, notes 1 and 3 for 151), A2 and the two entries of `docs/open-questions.md`. For finding 2: note 4 for 113. A search of `spec.md`, `test-cases.md` and the section of `docs/open-questions.md` for “as it is”, “cut page”, “healthy” and “damaged root” found no sentence of the old kind.
2. **Nothing new opened.**
   - Against section 7: the new point of section 4 agrees with HO1, HU1, HO3, HD5, HD7 and HR1. A second offer of an address is no offer, so a page still ends as End and not as Cut when a listing returns an entry twice, which is what the third round of case 73 checks. An entry that is gone when its kind is asked is no refusal of the listing; every other failure still is (HR1). D3, D7 and D13 agree with HO4, HO6, HC1, HC2 and HT2.
   - A15 against the behaviour statements: no contradiction. HO8 is written for a data root that does not change and needs no more than a listing of a quiet folder. A15 covers the folder that changes during a pass; HC1 already leaves open whether a run that is created during a pass is seen. The 306 passes that A15 cites are those of review 1 that overlapped with the second process.
   - The notes for other tasks: those for 151, 202, 300 and 301 and the new note on G3 are right. The 12 operations of the note for 202 are HB3 with the limit 1. The note for 113 has finding 9, and the note for 151 finding 10; both P3.
   - The numbers of the new sentences: 36 failed starts in six hours at one every ten minutes; 525 000 run folders after a year at one a minute, and 52 ms for 100 000 names gives about 273 ms; 20 to 27 ms is the figure of the measurement table of `notes.md`.
3. **No case of kind A changed.** `git diff 65a875f 50cce62 -- tasks/114-state-history/test-cases.md` changes the first line of the file, the rows 53 (U), 73 (U) and 74 (R), and two rows of the coverage table. Counted by kind in both versions: 88 cases, A 61, U 15, C 5, R 7.
4. **Sections 1 and 5 to 11 of `spec.md` are byte for byte those of iteration 1.** Compared with `cmp` on the cuts of the two versions: lines 5 to 25, and lines 100 to 441 against 98 to 439. `docs/open-questions.md` changed in one place only, inside the section of this task.
5. **The assumptions for the person are marked.** A1, A2, A5, A9 and A11 carry “For the person” and a consequence in section 13 of `spec.md` and “Question, for the person” in `docs/open-questions.md`; D13 and D15 name A9 and A11 as for the person.

## 4. For the person

Nothing new. The five marked assumptions stand as review 1 described them in its section 3:

- A1, no index: the cost of a page has no bound but the retention, and there is none by default. Grouping the run folders by month is cheap only before real data exists, so decide before 300.
- A2, the cut page: it will be seen in ordinary use. Accepting it means the contracts task 021; refusing it means 151 joins pages and answers `internal` beyond its bound, and 021 is dropped. The store and its frozen tests are the same either way.
- A5, no link followed: a link at `runs` itself fails every listing while `run_show` still works; one decision for the whole crate, with 113.
- A9, the documents of a page read on the daemon thread: measured with a warm cache only.
- A11, one folder that cannot be listed fails the listing of its space.

The contracts task and the order are unchanged: 114 first and it does not wait, then 021, then the design of 151.

## 5. What was run, and what was not

Run, all by reading and text comparison, on macOS:

- `git diff 65a875f 50cce62` for each of the four files, read in full.
- `cmp` of sections 1 and 5 to 11 of the two versions of `spec.md`: identical.
- A count of the test cases by kind in both versions, and a list of the rows that differ: 53, 73, 74.
- Searches of the 110 specification (N5, N7, T1, K1, K4, G3, Q4, D11, A9) and of its design review 1 (finding 4), of the 130 specification (A9, D13), of the 013 specification (K1, B7, B11, the code `internal`) and of `crates/pero-contracts/src/api/requests.rs` for what the new sentences cite.
- The board lines of 021, 113 and 151, read with `git show board:tasks/board.md`; nothing was written there.

Not run: no prototype and no model, because the revision changes no behaviour; `scripts/check.sh`, because no code changed; nothing on Linux.

## 6. What is left behind

- `target/dr2-114/` in the worktree, ignored by git: 15 small text files, about 330 KB together: the four diffs, the two files of iteration 1, the four cuts that `cmp` compared, and four files with search results. One of them, `spec-first-copy.diff`, was first written to `target/dr2-spec.diff` by a mistyped redirect and then moved into this folder with `mv`; nothing was deleted.
- `target/dr1-114/` from review 1 and `target/design-114/` of the designer are as they were.
- No process of this session is left running.
