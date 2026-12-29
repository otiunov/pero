# 114-state-history: notes

## Design, pass 1, iteration 1

Written: `spec.md`, `test-cases.md` (88 cases: 61 of kind A, 15 of kind U, 5 of kind C, 7 of kind R), this file, and the section `## 114-state-history` of `docs/open-questions.md`. No code and no test of the repository was changed.

### What the design answers

| Question of the task | Answer | Where |
| --- | --- | --- |
| The interface | The trait `HistoryStore` with the one method `list_runs(&RunQuery) -> Result<RunPage, ListRunsError>`, implemented for `FileStore`. Nothing of 110 and 111 changes | Specification, sections 5.1 to 5.3; D1 to D3 |
| Which order the contract asks for | `RunRef::list_order`: the later run id first, then the space, then the workflow, rising. `after` is exclusive and need not name a run. `next` is the last run of the answer, present exactly when a run follows | 013, V1, B9 to B11; statements HO1 to HO6, HS4 |
| The cost of one page, one workflow with 100 000 runs | 3 looks, 1 listing of the folder (100 000 entries, 52 ms measured), and 2 looks and 2 reads for each run of the page and for one more: 208 file operations for the limit 50, 2 008 for the limit 500. The memory of one page, whatever the folder holds | HB1 to HB5; “Measurements” below |
| The cost for a space with many workflows | 1 look at `runs`, 1 look and 1 listing for the space, 1 listing for every workflow folder, then the same 4 operations for each run. 100 workflows of 1 000 runs: 101 listings, 50 ms measured | HB3 |
| Where the work runs | The pass over the folders on a blocking thread of the runtime, because nothing bounds it; the documents of the page on the calling thread, at most 1 066 small files, about 20 ms for the largest page. Outside a runtime everything in place | D13, D14; HT1 to HT6 |
| The filters and their cost | Scope: one workflow, or a set of spaces. `active_only`: chosen from the markers, so the cost is the number of runs that are not finished, not the history. `after`: a comparison per name. `limit`: clamped to 1 to 500 | HS1 to HS4, HA1 to HA3, HB3 |
| Runs that are still active | Listed in the history like any other, with their status. With `active_only` they come from the markers; a marker whose run is finished is passed over, and a marker without a run is reported | HE4, HE7, HA2 |
| The bounds | The largest page: 500 runs. One call examines at most 533 addresses and reads at most 1 066 documents. The length of a folder has no bound from the store: the pass is linear in it | HB2, HB5, A1 |
| A link, or something that is not a run folder | Never followed and never opened. Without an address it is counted in `foreign` with one path; on the way to a run of a marker it makes that run unlisted. Something that is no folder at `runs` or at `active` fails the call | D10, D11; HD1 to HD5, HF1 to HF5, HE1 |
| A damaged or half written run, a name that is no run id | The run is left out of the page and returned beside it in `unlisted`, with its address and one of seven typed reasons; a name that is no run id is foreign. Neither fails the page | D9; HE1 to HE7, HU1, HU2 |
| An entry that disappears between the look at the folder and the read | Passed over, without a report: the page is the one that a call a moment later would have given | HC2, HE2 |
| What is left to 112, 113 and 151 | Specification, section 12 | |
| Does it fit one pull request | Yes. No split | Section 12 |
| A contracts task | One small one is proposed, for the wording of `next`; this task does not wait for it | Section 12, “Contracts”; A2 |

### The board notes

- **111, code review 1, findings 2 and 3** (mutant M21; the order inside the walks of case 79). 114 does not touch the code for workflows: the listing reads `runs` and `active` and needs nothing of the surviving count. Statement HX5 and case 84 keep `src/file/workflows.rs` and its tests unedited. The two findings, and finding 4, stay in the backlog as they are; no case of this task closes them.
- **111, code review 1, finding 1** (a link placed by hand is followed). Answered for the listing: it follows no link below the data root (D11, HF5), and the cases 31, 34, 44 and 46 to 49 pin it. The methods of 110 and 111 are not changed, so `run_state` still follows a link at `run.json`; the question for the changing methods is passed to 113 (section 12).
- **`pero prune` beside the daemon.** A run that goes between the pass and the read is passed over (HC2, case 63). A removal that is not one step can be seen in the middle and is then reported (HC3); the note for 113 says how to make it one step.

### Decisions a reviewer may want to question

1. The examination runs on the thread of the daemon and not on the blocking thread (D13). The first draft of this design ran the whole call on the blocking thread. That would let a listing see a run of its own daemon between the marker and `run.json`, and report it as a leftover; reading the documents in place removes the case, follows the rule of `CLAUDE.md` for small state files, and costs the daemon about 2 ms for a default page.
2. The cut page (D7, A2). The alternatives were to read on without a bound, or to hold every name of a folder in memory so that no second pass is needed. The first makes one call unbounded in a damaged root, the second holds the history of a workflow in memory for the length of a call (4.9 MB for 100 000 names, measured).
3. Foreign entries are a count and not a list, and a link whose name is a run id is foreign and not an unlisted run (D10): entries that someone linked in by the thousand would otherwise fill the window of every page.

### What was run

Everything on macOS (Apple silicon, APFS), with the pinned toolchain 1.101.0, in release builds. **Nothing was run on Linux.**

1. A measurement program, `target/design-114/proto/src/main.rs`, built with `cargo build --release --offline` into `target/design-114/build` and started under `perl -e 'alarm shift; exec @ARGV'`. `gen` created the folders of “What is left behind”; `measure` gave `target/design-114/measure-1.log`. Both ended with the exit code 0; `pgrep` found no process afterwards.
2. A throwaway implementation of the whole interface of the specification, `target/design-114/proto/src/lib.rs`, with a log of its file operations and a failure switch like the one of L4, and 22 probe tests over it, `target/design-114/proto/tests/probe.rs`. The probes build their data roots through the real `FileStore` of 110 where the store can make the state, and by hand otherwise. Built with `cargo test --release --offline --no-run`; the test binary was started under the alarm four times (`probe-1.log` to `probe-4.log`), the last time after the design had settled: 22 passed, 0 failed, exit code 0, no process left. The expected pages, reports and counts of the cases of kind A and of the cases 41 to 43, 63, 64 and 66 to 72 come from these runs; the exceptions are named below.

### Measurements

100 000 run folders in one workflow folder; five runs each, in milliseconds.

| What | Time |
| --- | --- |
| The names of the folder, in the order the system gives them, which is no order | 34 to 38 |
| Names and kinds: the kind costs nothing more | 34 |
| Names, kinds, every name checked as a run id, the first 533 of the order kept | 52 to 53 |
| The same, checking only the names that enter the 533 | 37 to 39 |
| Every name kept and sorted: at least 4 900 000 bytes held | 40 to 42 |
| 100 000 checks of a run id alone | 15 |
| 100 workflow folders of 1 000 runs, the first 533 kept | 50 to 52 |
| The documents of the largest page: 501 runs, 2 looks, 2 reads and the summary of each | 20 to 27 |

- The specification asks for the third row and not the fourth: a name that is no run id must be counted wherever it sorts (HF1).
- `Handle::try_current()` fails outside a runtime and succeeds on a `LocalRuntime`. `spawn_blocking` there runs on another thread; 1 000 round trips took 4.7 ms. During one pass over the 100 000 names on a blocking thread (53 ms), another task of the local thread made 412 734 turns. A blocking task that panics gives a `JoinError`.
- `RunRef` is 72 bytes and `RunSummary` 192. `ListRunsError` and `UnlistedRunError` are 80 bytes each, like `StorageError`; `RunPage` is 160.
- The file operations of a page, as counted by the prototype: 48 for the limit 10 and 208 for the limit 50, the same with 60 and with 300 runs in the folder and for a second page; 2 008 for the limit 500; 25 for the page of three spaces of case 68; 20 for the active page of case 69.

### What was not run

- `scripts/check.sh`: this session changed no code.
- Anything on Linux. The cost of a listing depends on the file system; on one that does not give the kind of an entry with its name, every entry costs one more call of the system.
- The cases 1, 2, 4, 5 and 77 assert what the prototype has no value for or did not check: the names and the bounds of the product, the unchanged tree, a second store value, a dropped future. Of case 76 only the first query was run on a runtime. Where a case removes a run folder (62, 63), the prototype renamed it away, because this session deletes nothing.
- The expected value of case 53 was derived from statement HF4 and not produced: the file system of macOS refuses a name that is not UTF-8. The cases 73 and 75 are unit tests of two private parts that the prototype has in another form; the measurement program showed what case 75 asserts.
- The prototype starts a blocking task also for the empty set of spaces; the specification asks for none there (HT1). The difference changes no page.

### What is left behind

Everything is below `target/design-114/` in the worktree, which git ignores; it goes with `cargo clean` in the worktree or with the worktree. Nothing was deleted, by `rm` or in any other way, and the prototype holds no call that removes a file or a folder: where a probe needed a run to go away, it renamed the folder.

| Path | What | Size |
| --- | --- | --- |
| `target/design-114/proto/` | The prototype: `Cargo.toml`, a copy of the lock file, `src/main.rs`, `src/lib.rs`, `tests/probe.rs` | 100 KB |
| `target/design-114/build/` | The build output of the prototype | 118 MB |
| `target/design-114/data/` | `one/runs/team/big/` with 100 000 run folders, the newest 600 with two documents each; `many/runs/team/wf-000` to `wf-099` with 1 000 empty run folders each. About 200 000 folders and 1 200 files | 4.7 MB |
| `target/design-114/probe-data/` | 126 folders, one per data root of a probe, from the four runs of the probes | 34 MB |
| `target/design-114/*.log` | `build.log`, `build-2.log` to `build-5.log`, `gen.log`, `measure-1.log`, `probe-1.log` to `probe-4.log` | small |

No process of this session is left running.

## Design, iteration 2

After `design-review-1.md` (verdict: changes requested; no P0 and no P1, two P2, six P3). Changed: sentences of `spec.md` in its sections 2 (the reasons of D3, D7 and D13, and the mark “for the person” in the last cell of D13 and of D15), 3, 4 (two new points), 12 and 13 (the marks and consequences, A2, A3, A8 and the new A15); the section `## 114-state-history` of `docs/open-questions.md`; and the wording of three cases of `test-cases.md`, none of kind A. **No statement of section 7 and no value of section 5 changed**: the sections 1 and 5 to 11 of the specification are byte for byte those of iteration 1, which `git diff 65a875f -- tasks/114-state-history/spec.md` shows and which was checked with `cmp` on the two cuts of the file. No code and no test of the repository was changed.

### The findings

| # | Level | Finding | What was done | Where |
| --- | --- | --- | --- | --- |
| 1 | P2 | The specification lets 151 send a cut page before the contract allows one | Closed. `answer` is the answer of the command when `cut` is `false`; no command sends a cut page before B11 of 013 is reworded; until then, and for good if the person refuses A2, 151 keeps B11 itself: it joins pages of the store up to a bound of its own and answers `internal` beyond it. The order is written down: 114 first and it does not wait, then the contracts task, then the design of 151. The task has the id of the board, `021-contracts-run-list-next` | `spec.md`: D3; section 3; section 12, “Contracts” (rewritten: what, the order, until B11 is reworded, how often); notes 1 and 3 for 151; A2. `docs/open-questions.md`: the entries of A2 and of the contracts task |
| 2 | P2 | Note 4 for 113 gives a cleanup the removal of markers | Closed. The marker is out of the list of what only a cleanup removes. The note says that the daemon removes a marker without a run with `take_run` (110, T1), that a listing reports it until then, and that a cleanup never writes or removes anything in `active`, with the three reasons of the review | `spec.md`, section 12, note for 113, item 4 |
| 3 | P3 | The documents are read on the daemon thread, and only a warm cache was measured | Taken as sentences. (a) That HC1 rests on G3 of 110 is said in D13 and in a new note of section 12 for any task that makes a method of `RunStore` wait. The text of HT2, which already names G3, is not touched. (b) The measurement is called what it was, with every file in the cache, in D13, in note 4 for 151 and in A9; the way out that the review names, the reads on the blocking thread, is in the note for 301 as a later change of the specification. A9 is marked for the person | `spec.md`: D13; section 12, notes for 151, for 300 and 301 and the new note; A9 |
| 4 | P3 | Case 53 cannot run where the loop runs | The case says that its first verdict is the Linux check of the pull request and that its expected value was derived. Its kind stays U. Not closed, for the backlog: the second unit case that gives the name conversion its bytes without a file, and the question whether “the least in the order of its bytes” of HF1 compares a name as it is or as `first` writes it. The second would change HF1 and the comment of `ForeignEntries::first`, a statement of section 7 and a value of section 5 | `test-cases.md`, case 53 |
| 5 | P3 | The pass relies on a property of a folder listing that no statement names | Taken as sentences outside section 7. The property is named in a new point of section 4 and is the new assumption A15, with what the reviewer tested (APFS) and what nobody tested (Linux). The same point says that an address met twice is kept once and that an entry that is gone when its kind is asked is passed over. Not closed, for the backlog: the same words inside HO9 and HD7, a kind U case for the half of the helper that tells “nothing there” from an empty folder, and a test of the property on Linux | `spec.md`: section 4, “The pass and what a folder listing gives”; A15. `docs/open-questions.md`: A15. `test-cases.md`: cases 73 and 74 |
| 6 | P3 | A cut page is not as rare as D7 says | Closed. D7 no longer says that a healthy root never sees a cut page: it names the two ordinary ways of the review, a full disk (110, N7; no retention by default, 130, A9) and a cleanup between the pass and the examination. A3, A2 and section 12 follow. HO6 said nothing of how often and is unchanged | `spec.md`: D7; A2; A3; section 12, “Contracts”, “How often”, and note 3 for 151. `docs/open-questions.md`: A2, A3 |
| 7 | P3 | One folder that cannot be listed fails every listing over it, and the person is not asked | Closed. A11 is marked for the person, with the consequence and the other choice, a third report beside the page. The behaviour, D15 and HR1, is unchanged | `spec.md`, A11; `docs/open-questions.md`, A11 |
| 8 | P3 | Small things | (1) HO8 and a candidate that is passed over: the reading is said in A8; the text of HO8 is not touched, for the backlog. (2) The note for 202 says that the engine looks at `cut` and at `unlisted` before it takes `runs[0]`, and that the 12 operations hold when nothing in the way is damaged. (3) HX5 and what changes in the 110 specification: section 4 lists the three places beside the sentence of L2; the text of HX5 is not touched, for the backlog. (4) The contracts task: its entry says that the two comments are descriptions in the published schema of `run_list` (013, K1) and that “at most 1 000 files” can become 1 002 | `spec.md`: A8; section 12, note for 202 and “Contracts”; section 4 |

### For the person

A1, A2, A5, A9 and A11 are marked in section 13 of the specification and in `docs/open-questions.md`, each with the consequence that section 3 of the review names. A9 and A11 are new marks.

### Test cases that changed

No case was added or removed, no kind changed, and no case of kind A changed: 88 cases, 61 of kind A, 15 of kind U, 5 of kind C, 7 of kind R, as in iteration 1.

| Case | Kind | What changed | Why |
| --- | --- | --- | --- |
| 53 | U | One sentence in its start: it gives no verdict on the Mac, and its first verdict is the Linux check of the pull request. Action and expected result are unchanged | Finding 4 |
| 73 | U | A third round: the same 35 addresses, one of them offered a second time; the selection holds the 35, each once, and says that there were no more | Finding 5: the sentence “an address that the pass meets twice is kept once” would otherwise have no check. The reviewer names this case for it |
| 74 | R | One more point to read: an entry that is gone when its kind is asked is passed over and is no error | Finding 5: no test can make a file system refuse the kind of an entry, so the sentence is checked by reading |

The coverage table got the case 73 in the row of HO1 and one row for the new point of section 4.

### Left for the backlog, with the reason

Each would change a statement of section 7 or a value of section 5, which this iteration was told to leave alone, or add a case.

- The words of the property of a folder listing inside HO9, and “an entry that is gone when its kind is asked” inside HD7 (finding 5). They stand in section 4 and in A15.
- HF1 and the comment of `ForeignEntries::first`: whether the least path is chosen by the name as it is or as `first` writes it; and a unit case of the name conversion that needs no file, so that it runs on the Mac (finding 4).
- The wording of HO8 (“every candidate that cannot”) and of HX5 (“the one sentence of L2”) themselves (finding 8). Their reading stands in A8 and in section 4.
- A kind U case for the helper of L4 that tells a path at which nothing is from an empty folder, and a test of A15 on Linux (finding 5).
- The reads of a page on the blocking thread (finding 3, b): a later change of the specification, if 301 or use shows the stretch.

### What was run, and what is left behind

Nothing was built and nothing was measured in this iteration: text searches of the specifications of 110, 013 and 130 for the statements that the new sentences cite (110: N5, N7, T1, G3, K1, K4, L2, X1, section 10; 013: B11, K1, the code `internal`, the note of section 11; 130: A9), the line of 021 on the board, a count of the cases by kind, and `git diff` with `cmp` to see that the sections 1 and 5 to 11 of the specification did not change. `scripts/check.sh` was not run: no code changed.

Left behind by this iteration: the folder `target/design-114/it2/` with six small text files, the old specification, the cuts of the two versions that `cmp` compared, and one diff. Nothing was deleted. What iteration 1 left in `target/design-114/` and what the reviewer left in `target/dr1-114/` is still there; all of it is ignored by git and goes with `cargo clean` or with the worktree. No process of this session is left running.
