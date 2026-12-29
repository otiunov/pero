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

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` at commit a8730f2 (design review 2, approved), after `origin/main` (0e9756e) was merged into the task branch as a commit of its own, 02fe8cd, without a conflict. `crates/pero-state/src` was not read, and neither were `target/design-114/` and `target/dr1-114/`. Nothing in the specification was missing for a test, and no case contradicts a statement: there is no open question, and `docs/open-questions.md` is unchanged.

### Files to freeze

Added under `tests/acceptance/`, all in the one new test target `state_history`:

- `tests/acceptance/tests/state_history/main.rs`: the module list and the rules of the tests.
- `tests/acceptance/tests/state_history/support.rs`: the conventions of `test-cases.md` as helpers (`Tmp` with `TMP`, `ROOT`, `store()`, `tree()`, `WF`, `DIR`, `RUN`, `CONTEXT`, `MARKER`, `hand`, `hand_marker`, `list` and a walk; `ready`; `T0`, `id`, `r`, `rr`, `YAML`, `state`, `context`, `summary`, `made`, `wf`, `sp`, `.after`, `.active`, `refs`), `Said`, which names a reason by its variant, its path and the kind of its document, and `Shown`, the whole of a page in a form that can be compared. No tests.
- `tests/acceptance/tests/state_history/scenes.rs`: the states that more than one case starts from (`SIX`, `FIVE`, `MIXED`, `ANOMALIES`, `DAMAGED`, `FOREIGN`, the state of case 55) and the four pages that case 76 asks for again. No tests.
- `tests/acceptance/tests/state_history/interface.rs`: cases 1 to 7.
- `tests/acceptance/tests/state_history/paging.rs`: cases 9 to 16.
- `tests/acceptance/tests/state_history/spaces.rs`: cases 17 to 21.
- `tests/acceptance/tests/state_history/summary.rs`: cases 22 and 23.
- `tests/acceptance/tests/state_history/active.rs`: cases 24 to 33.
- `tests/acceptance/tests/state_history/unlisted.rs`: cases 34 to 40.
- `tests/acceptance/tests/state_history/foreign.rs`: cases 44 to 52.
- `tests/acceptance/tests/state_history/cut.rs`: cases 55 to 60.
- `tests/acceptance/tests/state_history/writers.rs`: cases 61, 62 and 65.
- `tests/acceptance/tests/state_history/thread.rs`: cases 76 to 78.
- `tests/acceptance/tests/state_history/messages.rs`: case 80.

Nothing else under `tests/acceptance/` changed: no file of another target, nothing in `tests/acceptance/src/`, and no line of `tests/acceptance/Cargo.toml`, which already has everything the target uses (`pero-state`, `pero-contracts`, `tempfile`, and `tokio` with `macros` and `rt`); Cargo finds the target by its folder. `Cargo.lock` is unchanged. The helper files of `state_runs` and `state_workflows` are not included: `support.rs` is the target's own.

Run them with `cargo test -p pero-acceptance --test state_history`.

### Until the crate is built

`scripts/check.sh` is red on this branch from this commit until development: the target `state_history` does not compile, because `pero_state` does not export the names of section 5 yet. That is the normal state of step 2a. `cargo check --offline --locked -p pero-acceptance --test state_history` gives seven errors, all `E0432`, unresolved imports of `HistoryStore`, `RunQuery`, `RunScope`, `RunPage`, `UnlistedRun`, `UnlistedRunError`, `ForeignEntries`, `ListRunsError` and `RUN_LIST_SLACK`, and no other error and no warning. The targets `state_runs` and `state_workflows` still compile, and `cargo fmt --all -- --check` is clean.

### The tests

62 tests for the 61 cases of kind A (1 to 7, 9 to 40, 44 to 52, 55 to 62, 65, 76 to 78 and 80). The number in a test name is the number of its case. Every case has one test; case 2 has two.

| Case | Test |
| --- | --- |
| 1 | `case_01_the_names_of_section_5_are_exported_with_their_members_and_variants` |
| 2 | `case_02_the_interface_is_used_through_generics`, `case_02_a_shared_store_is_used_through_generics_on_the_local_runtime` |
| 3 | `case_03_a_data_root_that_does_not_exist_gives_the_empty_page_and_is_not_created` |
| 4 | `case_04_a_listing_changes_nothing` |
| 5 | `case_05_the_store_keeps_nothing_of_the_history` |
| 6 | `case_06_a_listing_touches_only_the_folders_of_its_mode` |
| 7 | `case_07_of_a_run_only_its_two_documents_are_read_and_no_marker_is_opened` |
| 9 | `case_09_a_page_holds_the_newest_runs_and_names_the_last_one_as_next` |
| 10 | `case_10_after_continues_behind_the_address_and_the_last_page_has_no_next` |
| 11 | `case_11_next_is_present_exactly_when_a_run_follows_the_page` |
| 12 | `case_12_the_limit_0_is_taken_as_1` |
| 13 | `case_13_after_need_not_name_a_run` |
| 14 | `case_14_after_is_compared_by_the_list_order_alone` |
| 15 | `case_15_a_walk_gives_every_run_once_in_order_whatever_the_limit` |
| 16 | `case_16_the_largest_page_holds_500_runs_whatever_the_limit_above_it` |
| 17 | `case_17_a_set_of_spaces_is_listed_in_the_order_of_the_run_list` |
| 18 | `case_18_a_walk_over_a_set_of_spaces_gives_every_run_once` |
| 19 | `case_19_the_scope_decides_whose_runs_are_listed` |
| 20 | `case_20_the_empty_set_of_spaces_gives_the_empty_page_whatever_is_at_the_data_root` |
| 21 | `case_21_the_runs_of_a_workflow_that_was_never_accepted_are_listed` |
| 22 | `case_22_the_history_lists_a_run_of_every_status_with_its_summary` |
| 23 | `case_23_the_summary_says_that_a_cancel_was_requested` |
| 24 | `case_24_active_only_lists_the_runs_of_the_scope_that_are_not_finished` |
| 25 | `case_25_active_only_over_spaces_is_paged_like_the_history` |
| 26 | `case_26_a_run_that_finished_leaves_the_active_list_and_stays_in_the_history` |
| 27 | `case_27_the_markers_are_listed_in_the_order_of_the_run_list` |
| 28 | `case_28_what_is_not_a_run_that_is_not_finished_is_reported_beside_the_page` |
| 29 | `case_29_a_page_reports_the_unlisted_of_its_range_and_every_page_the_same_foreign` |
| 30 | `case_30_the_history_mode_does_not_look_at_the_markers` |
| 31 | `case_31_a_marker_whose_run_is_not_reached_through_folders_is_unlisted` |
| 32 | `case_32_something_that_is_no_folder_at_active_fails_the_active_mode_alone` |
| 33 | `case_33_more_markers_without_a_run_than_the_slack_cut_the_page` |
| 34 | `case_34_every_run_that_cannot_be_listed_is_reported_with_its_reason` |
| 35 | `case_35_an_unlisted_run_does_not_count_toward_the_limit` |
| 36 | `case_36_a_reason_has_the_message_of_section_5_3` |
| 37 | `case_37_the_first_reason_found_is_the_one_reported` |
| 38 | `case_38_a_page_reports_only_the_unlisted_runs_of_its_range` |
| 39 | `case_39_next_promises_a_run_that_can_be_listed` |
| 40 | `case_40_a_run_folder_without_a_run_state_is_reported_whatever_else_it_holds` |
| 44 | `case_44_what_is_no_run_folder_in_the_folder_of_a_workflow_is_counted_and_never_opened` |
| 45 | `case_45_every_page_reports_the_same_foreign_entries` |
| 46 | `case_46_what_is_no_workflow_folder_in_the_folder_of_a_space_is_counted` |
| 47 | `case_47_a_link_or_a_file_at_the_folder_of_the_workflow_gives_no_runs` |
| 48 | `case_48_a_link_at_the_folder_of_a_space_gives_no_runs` |
| 49 | `case_49_something_that_is_no_folder_at_runs_fails_the_history_mode` |
| 50 | `case_50_a_data_root_that_is_a_plain_file_is_a_refusal_of_the_storage` |
| 51 | `case_51_the_data_root_itself_may_be_reached_through_a_link` |
| 52 | `case_52_a_name_that_starts_with_a_dot_is_passed_over_in_every_folder` |
| 55 | `case_55_more_leftover_folders_than_the_slack_cut_the_page` |
| 56 | `case_56_a_page_is_cut_exactly_when_the_candidates_do_not_fit_the_window` |
| 57 | `case_57_a_cut_page_can_hold_as_many_runs_as_the_limit` |
| 58 | `case_58_a_window_that_holds_every_candidate_is_the_end_and_not_a_cut` |
| 59 | `case_59_as_many_leftovers_as_the_slack_do_not_cut_the_page` |
| 60 | `case_60_a_walk_over_cut_pages_gives_every_run_and_every_unlisted_address_once` |
| 61 | `case_61_a_run_that_is_created_during_a_walk_is_not_in_its_later_pages` |
| 62 | `case_62_a_run_that_is_removed_during_a_walk_is_not_in_its_later_pages` |
| 65 | `case_65_the_marker_of_a_finished_run_is_passed_over_and_stays` |
| 76 | `case_76_the_page_does_not_depend_on_whether_the_call_is_made_on_a_runtime` |
| 77 | `case_77_a_future_that_is_dropped_changes_nothing_and_harms_no_later_call` |
| 78 | `case_78_a_pass_that_did_not_finish_is_the_error_worker` |
| 80 | `case_80_the_errors_have_the_messages_and_the_sources_of_section_5_3` |

### Where a case was read in one of two ways

No expected value of a case was changed.

- **Case 2** is two tests. Its first half calls the store through `ready`, which must find the future ready, and that holds only outside a runtime (HG3); its second half runs under `#[tokio::test(flavor = "local")]`, where the same poll would be pending (HT1). So the count is 62 tests for 61 cases.
- **Case 57 and finding 10 of design review 2.** A2 words a cut page as one with “fewer runs than the limit, also none”. The first page of case 57 is cut and holds exactly the limit, 2 runs, with `next` `r(10)`. The test follows HO4, item 3 (“which can be `L` runs, fewer or none”), which is also what the case expects. The same holds for nothing else: the cut pages of the cases 33, 55 and 56 hold fewer.
- **Case 20 (a)**, “as 17”: the six runs are finished, as in case 17, so `active` is an empty folder. State (b), the plain file at `ROOT`, is the one that shows that no file operation is made.
- **Case 52.** “The two documents of `r(1)`” in the folder with the dot name are written with the status `Running`; the case names none. The folder `.hidden/` + `id(2)` is empty.
- **Cases 2, 76 and 77**, “`store.list_runs`”: a store value over the same data root; in case 2 on the runtime it is the one that made the run, in 76 a new one for each state, in 77 one value for the dropped call and the call after it.
- **Case 62**, “the test removes `DIR(r(2))`”: with `std::fs::remove_dir_all`, on a folder below the temporary folder of the test. It is the only removal in the target.
- **Case 36**, `r(4)`: the case names no source; the test asserts that there is none, as section 5.3 says of `Misplaced`.

### Where a test asserts more than the text of its case

Each follows from a statement of the specification and holds on the stand-in.

- **The whole page.** Every page is compared as a whole through `support::shown`: the addresses of the runs, `next`, `cut`, the unlisted entries with reason and path, and `foreign`. Where a case names only the addresses, or only some members of the page, the rest is what HO4, HO5, HO7 and HF1 give: `next` absent or the last run of a full page, `cut` `false`, nothing unlisted and `ForeignEntries::default()`. Examples: the cases 5 to 7, 13, 14, 19, 21 and 26 name only addresses; in case 31 the three states without runs have no `next` and are not cut; in the cases 45, 47 and 48 the pages have their `next` or none beside the `foreign` that the case names; the last page of case 16 and the second of case 57 are clean.
- **Nothing is changed (HG5).** `Tmp::list`, and the helper for a call that must fail, compare `tree()` before and after every call outside a runtime, so every listing of every case is checked, also the calls that fail (cases 32, 49, 50) and the ones that report a marker (cases 28, 29, 31, 33). The cases 4, 44, 65 and 77 compare the tree themselves as well; 77 once more after the awaited call.
- **The kind of a document.** Wherever a case names `Document`, the test compares the variant of `ReadError` and the `kind` that it carries, `run state` or `run context` (HE2, HE5: the file is read with `RunState::from_json` or `RunContext::from_json`). It never compares a cause.
- **Summaries.** The runs of a page are compared with `summary(r, status)` in the cases 5, 7, 17, 25 to 28 and 30 as well, beside the ones whose case names a summary (HE7).
- **Sources.** `NotAFolder` of `ListRunsError` has no source (cases 32, 49); `Storage` of case 50 has one and prints `cannot look at the file ` + path (section 5.3; 110, section 5.4); the source of `Worker` is a `JoinError` (case 78).
- **Case 1** also checks the derived traits of section 5.1 (`Debug`, `Clone`, `PartialEq`, `Eq` for `RunScope`, `RunQuery` and `ForeignEntries`; `Debug` for `RunPage` and `UnlistedRun`; `std::error::Error` for the two enums), takes a `RunPage` apart without `..`, and names the type of every member of every variant.
- **Case 2** also calls `f` with an implementation of the test's own, `OneRun`, which holds an `Rc` and implements nothing else: `HistoryStore` has no supertrait and asks for no `Send` (HG2; section 12, “a later wave”). It compares the two other answers of `g`: `active_runs` gives `[r(0)]` (110, M1) and `workflow_names` of `team` is empty (111, RD3).
- **Case 16** compares all 500 addresses, and the texts of `id(5)` and `id(519)` that the conventions give. **Case 24** first checks that the markers of the two other workflows are there.

### Not covered by a case of kind A

Found by the seeded faults below; no test was added, because each would be a new scenario and not a reading of a case.

- **HE7, “not `started_at` of the two documents or the time in the run id”.** In every state of the conventions the two documents carry the same `started_at`, and it is the time of the run id. A store that compares them passes all 62 tests. A scenario with a run state whose `started_at` differs from the one of its context would close it; that is a change of `test-cases.md`.
- **HT1, the pass on a blocking thread.** A store that runs the pass in place on a runtime passes: the cases 76 and 77 compare pages and the tree. This is case 75 (kind U) and case 79 (kind R). A test that asked for a pending first poll on a runtime would depend on which thread is faster.
- **HC2, a candidate that is gone when it is examined.** It needs a removal between the pass and the examination of one call: case 63 (kind U).

### How the tests were checked without the implementation

A stand-in under `target/at-114/ws/` of this worktree, a workspace of its own that is not committed and shadows nothing in the tree: the package `pero-state-standin`, whose library is named `pero_state`, re-exports everything of the real `crates/pero-state` by path (`FileStore`, `RunStore`, `WorkflowStore`, `StorageError`) and adds the interface of section 5, written by me from sections 5 to 7 of the specification; and the package `standin-accept`, whose one test target is `tests/acceptance/tests/state_history/main.rs` by path and whose library stands for `pero_acceptance` with the real `tests/acceptance/src/state.rs` by path. The prototype of the designer was not read. All of it on macOS, with the pinned toolchain, offline, every run under an alarm:

- `cargo check --offline -p standin-accept --tests`: compiles without a warning.
- `cargo clippy --offline -p standin-accept --all-targets -- -D warnings`, with `clippy.toml` of the workspace (`CLIPPY_CONF_DIR`), for the host and with `--target x86_64-unknown-linux-gnu`: no warning in the tests. The stand-in itself is under `#![allow(clippy::all)]`; it is no deliverable.
- The test binary against the stand-in: 62 passed, three runs of the final files, one of them with `--test-threads=1`. A run takes about one second.
- `cargo fmt --all -- --check` in the real workspace: clean.
- **80 seeded faults**, each switched on alone by the environment variable `AT114_FAULT`, which only the stand-in reads; `target/at-114/faults.sh` runs the binary once for each, and `target/at-114/faults-final/summary.txt` has the verdict and the failing cases of each. **77 are caught**: each makes at least one test fail. Among them, the ones the main session named: a wrong order (rising, or by the workflow first); an inclusive `after`, `after` by the run id alone, and an `after` that must name a run; a `next` that is not exact (no look-ahead; the last run named at the end of the list; the run beyond the page named); a link followed (by 13 tests: at `runs`, at `active`, at a space, a workflow, a run folder, a document and a marker); a damaged run that fails the whole page; `active_only` read from the run folders. And: the limit 0 and the limit above 500; the window one short, one long and without a bound; a cut page that does not say so, or names its last run as `next`; an unlisted run that counts toward the limit, is reported beyond `next`, in the wrong order or not at all; a finished run with a marker listed; a marker without a run passed over; the content of a marker read; a marker outside the scope taken in or counted as foreign; the scope of one workflow widened to its space; a leftover folder passed over; `NoRunState` with the path of the folder; a document that names another place listed; the context read before the state; a run without `workflow.yaml` refused; a name with a dot counted; each kind of foreign entry left out; `first` the greatest path; `foreign` dropped behind a cursor or on a runtime; the history mode looking at `active`, any mode at `workflows`; something that is no folder at `runs` taken as empty; a refusal of a look taken as nothing; the empty set of spaces touching the data root; a data root behind a link refused; the data root created; a reported marker and the marker of a finished run rewritten; a cache between calls; a future that is not ready at its first poll; a dropped future that blocks the next call; every message of section 5.3 with a full stop, one at a time; the sources dropped, added where there is none, or the `StorageError` itself as the source.
- **The three faults that no test catches** are the three points of “Not covered by a case of kind A” above: `times_are_compared`, `never_a_blocking_thread` and `vanished_reported_as_no_run_state`.
- Every test fails for at least one fault, except `case_01_the_names_of_section_5_are_exported_with_their_members_and_variants`, which the compiler checks.

Nothing ran on Linux; the tests were only linted for that target. No test compares a text or a kind of error that the system chooses, none changes a mode, and none needs a name that one of the two systems refuses: the links are symbolic links, and case 50 relies on HR1, by which a look below a plain file is a refusal on both systems. The committed tree was not compiled with the new target, for the reason given under “Until the crate is built”.

### For the developer

- The tests are frozen. They use the names and signatures of section 5 exactly, build `RunQuery`, `RunPage`, `UnlistedRun` and `ForeignEntries` from all their public members, and match every variant of `RunScope`, `UnlistedRunError`, `ListRunsError` and `StorageError` without a wildcard arm, so a member or a variant more or less does not compile.
- The paths in errors, in `unlisted` and in `foreign.first` are compared as text below a root that the test resolved with `canonicalize()`: `data_root()`, a slash and the rest (110, F3). The store must not resolve the root itself.
- Outside a runtime every call goes through one poll that must be ready (HG3), and the tree below the temporary folder is compared around every such call (HG5).
- `tests/acceptance/tests/state_history/support.rs` adds the methods `.after(&RunRef)` and `.active()` to `RunQuery` through a trait of its own, `QueryExt`. An inherent method of `RunQuery` with one of these names would take their place; section 5.1 gives `RunQuery` none.

### Leftover

Nothing was deleted, by `rm` or in any other way, and no deletion is inside a script. The stand-in holds no call that removes a file or a folder.

- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/114-state-history/target/at-114/`, under the ignored `target/` folder: `ws/` (the scratch workspace: `Cargo.toml`, a copy of the lock file, `standin-state/` and `accept/`), `faults.sh`, `faults.txt`, the folders `faults-1/`, `faults-2/` and `faults-final/` with one log for each fault and a `summary.txt`, and `logs/` with the logs of the builds, the runs, clippy and the format check. 8.4 MB. The build output of the scratch workspace, 597 MiB by the count of Cargo, was removed with `cargo clean --manifest-path target/at-114/ws/Cargo.toml`.
- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/114-state-history/target/debug/`: the build output of `cargo check -p pero-acceptance` in the real workspace, 186 MB, which the next build of the worktree uses.
- `target/design-114/`, `target/dr1-114/` and `target/dr2-114/` were not read and are as they were.

All of it goes with `cargo clean` in the worktree or with the worktree itself. The temporary folders of the test runs were removed by the tests themselves.

No process was left running: this step started only `cargo`, `rustfmt`, `perl` for the alarm, `python3` for text edits of its own files, and the test binary, which all ended by themselves; no run hit its time limit, and `pgrep -fl 'state_history-'` found nothing after the last one. No test starts a process or sends a signal.

## Development, iteration 1

`origin/main` (030dc41, with 121-wrapper-logs) was merged into the task branch first, as a commit of its own, 46aff83, without a conflict.

### What was built, and where

All in `crates/pero-state/`. No public item of 110 and 111 changed, and `src/file/workflows.rs`, `src/file/workflows/tests.rs`, `src/file/tests.rs`, `src/store.rs` and `src/workflow_store.rs` are untouched.

| File | What |
| --- | --- |
| `src/history_store.rs` (new) | The trait `HistoryStore` and the values of section 5.1: `RUN_LIST_SLACK`, `RunScope`, `RunQuery`, `RunPage`, `UnlistedRun`, `ForeignEntries`, with the comments of the specification |
| `src/error.rs` | The two enums of section 5.3, `UnlistedRunError` and `ListRunsError`, added at the end. Nothing above them changed |
| `src/file/history.rs` (new) | The implementation. `Selection` (the first `W` addresses of the order, in a vector that never grows beyond `W + 1`), `Foreign` (the count with its bound and the least path), `Pass` with the function `pass` (every look and listing of HD1 to HD7 and HA1 to HA3, no file opened), `FileStore::examine` with `examine_history`, `examine_active`, `folder_on_the_way`, `summary` and `listed_document` (HE1 to HE7, HO3 to HO5), and `impl HistoryStore for FileStore` |
| `src/file/history/tests.rs` (new) | The unit tests of the listing |
| `src/file/blocking.rs` (new) | The one private helper of HT1, `off_thread(local: &Io, work)`: `Handle::try_current`, then `spawn_blocking` on that handle with an `Io` of its own, or the work in place with the `Io` of the caller outside a runtime |
| `src/file/blocking/tests.rs` (new) | Case 75 and three more tests of the helper. They are in a file of their own so that the text search of case 88 for `std::thread` finds nothing in a file that holds product code |
| `src/file/io.rs` | The helper of L4, `Io::each_entry(path, each) -> Result<bool, StorageError>`, and, in the test build, `Io::calls()` |
| `src/file/layout.rs` | `Layout` is `Clone` (the pass on a blocking thread holds a copy); `runs_dir`, `runs_space_dir`, `runs_workflow_dir`; `run_of_folder_name`, `entry_of`, `is_hidden`; one unit test |
| `src/file.rs` | Two module lines, `mod blocking;` and `mod history;`. `FileStore` has no new member |
| `src/lib.rs` | The module line, the re-exports of section 5, and the crate documentation as L1 asks |
| `Cargo.toml`, `Cargo.lock` | Below |
| `docs/open-questions.md` | Two entries at the end of the section of 114, DV1 and DV2 (below). The file is not in the developer list of section 11 of the specification; the task message and the role ask for the entries there |

### The manifest and the lock, line by line

- `crates/pero-state/Cargo.toml`: `+tokio = { workspace = true, features = ["rt"] }` in `[dependencies]`, and `+tokio = { workspace = true, features = ["macros", "rt"] }` in `[dev-dependencies]`. The file is now the one of section 4 of the specification.
- `Cargo.lock`: `+ "tokio",` in the entry of `pero-state`. No other line, no package.
- No other manifest changed.

Tokio is named in product code in two places: the two `use` lines of `src/file/blocking.rs` (`tokio::runtime::Handle`, `tokio::task::JoinError`) and the type of the field of `ListRunsError::Worker` in `src/error.rs`. Test code names it for `#[tokio::test(flavor = "local")]` and, in one test, for a current-thread runtime built by hand (the dev features are `macros` and `rt`). The texts of case 81 of 010 are nowhere below `crates/pero-state/src`.

### How the code is laid out against the statements

- **The pass** (`pass`) gets an `&Io`, a `&Layout` and the query, and returns the candidates of the window, whether more follow, and `foreign`. `list_runs` gives it to `off_thread` as a closure that owns a copy of the layout and of the query; that closure holds every look and every listing of HD and HA. For the empty set of spaces `list_runs` returns before the helper is called (HS2, HT1).
- **The examination** (`FileStore::examine`) runs after the one `.await`, with `self.io`, and has no `.await` (HT2). It stops at the listed run number `L + 1`; it remembers how many unlisted entries it had when the page became full and cuts `unlisted` back to that when it finds the run beyond the page (HO5).
- **Links.** Every listing follows a look or a listing of the same call that gave `Kind::Folder`, and every read follows a look that gave `Kind::File`; both come from `symlink_metadata` or from the kind of the entry itself (HF5). A foreign entry is only ever turned into a path text.
- **Memory.** In a workflow folder the pass keeps one address, whose run id it replaces for every entry, and the selection copies it only when it takes it; in a space folder it keeps the workflow names of that space (HB4).
- **The switch.** `off_thread` hands the closure the `Io` of the store outside a runtime and a new `Io` on a blocking thread, as section 4 says. The switch is still a member of one store value; nothing is shared by the process.

### Where the specification was read in one of several ways

1. **`foreign.first` and a name that is not UTF-8 (DV1 in `docs/open-questions.md`).** The least path is chosen by the path as `first` writes it, with U+FFFD. `Io::each_entry` hands a name on only in that form (`to_string_lossy`), which also makes “its first byte is a dot” the same as “its first character is a dot”. The other reading, by the bytes of the name, was left open by design review 1, finding 4.
2. **A listing that the system refuses for another reason than “nothing there” (DV2).** A folder that turned into something else between the look and the listing, an error while the entries are read, and an entry whose kind the system refuses for another reason than that it is gone all fail the call with `StorageError::ListFolder` and the path of the folder (D15, HR1). Only a folder that is gone gives no entries (HD7), and only an entry that is gone is passed over (section 4).
3. **HE1, “a path that a look of this call has found to be a folder is not looked at again”.** Only a folder is remembered. A look on the way that found nothing, found something else or was refused is made again for the next candidate, which is what case 42 (b) expects for a refusal. The run folder itself is looked at once per candidate and not remembered.
4. **HE2, a run state that is gone at the read.** `Io::read` gives `None` for a file that is gone; the listing takes that as “nothing is there”, so in the history mode it looks at the run folder next, exactly as when the look found nothing.
5. **HD6, the order inside a set of spaces.** The spaces are visited in the order of the set; for each one the look, then its listing, then the listing of each of its workflow folders. The specification leaves the order open.
6. **HA2, the scope and the kind.** A marker name of a run outside the scope is neither a candidate nor foreign only when the entry is a regular file. A folder or a link with a marker name is foreign whatever run it names: HA2 lists it among “every other entry”.
7. **The helper of HT1 takes the `Io` of the caller.** Section 4 asks that the switch reach the pass outside a runtime and that a pass on a blocking thread use a helper value of its own. So the helper is `off_thread(local: &Io, work: impl FnOnce(&Io) -> T + Send + 'static)` and not a plain “run this closure”: 112 gets its file operations from the argument of its closure.
8. **`Layout` is `Clone`.** The closure of the pass must own what it uses; a copy of the layout is one text.

### The unit tests

In `src/file/history/tests.rs`, `src/file/blocking/tests.rs` and one test in `src/file/layout.rs`. The number in a name is the case.

| Case | Test |
| --- | --- |
| 41 | `case_41_a_refusal_for_one_run_makes_that_run_unlisted` |
| 42 | `case_42_a_refusal_for_a_folder_of_the_history_fails_the_call`, `case_42_a_refusal_in_the_active_mode` |
| 43 | `case_43_a_root_in_which_no_run_can_be_read_gives_a_cut_page` |
| 53 | `case_53_a_name_that_is_not_utf_8_is_foreign_unless_it_starts_with_a_dot` |
| 63 | `case_63_a_run_folder_that_is_gone_at_the_examination_is_passed_over`, `case_63_a_run_of_a_marker_that_is_gone_at_the_examination_is_unlisted` |
| 64 | `case_64_a_run_that_finishes_between_the_pass_and_the_examination_is_passed_over` |
| 66 to 72 | `case_66_…` to `case_72_…`, one each, with the counts of the cases: 48, 48, 208, 208; 24, 48, 208, 2 008; 25; 20, 33, 15; 1, 0, 1, 1, 2, 3; 10 and 8; 48 |
| 73 | `case_73_the_selection_keeps_the_first_of_the_order_in_bounded_memory` |
| 75 | `case_75_on_a_runtime_the_work_runs_on_another_thread`, `case_75_outside_a_runtime_the_work_runs_in_place` |

Beyond the cases:

- **HE7, the note of the acceptance test author.** `he7_the_times_of_the_two_documents_and_of_the_run_id_are_not_compared`: one run whose run state says `started_at` = `T0` + 3 minutes and whose context says `T0` + 5 minutes, while its run id is `id(0)`, so all three times differ. Expected, from HE7 (“nothing else is compared or checked: … not `started_at` of the two documents or the time in the run id”) and from the comment of `RunSummary::new` (“nothing of the two documents is compared”): the run is listed, in both modes and both scopes, with `RunSummary::new(&state, &context)`, whose `started_at` is the one of the state. A store that compares either pair of times reports the run as unlisted or passes it over and fails the test.
- `a_damaged_document_is_reported_with_its_path_and_the_kind_of_the_document`: `Document` carries the `ReadError` of the right document, also when the context is the damaged one.
- `a_document_that_is_gone_at_the_read_is_taken_as_nothing_there` (reading 4 above), `a_workflow_folder_that_is_gone_when_it_is_listed_gives_no_runs` (HD7) and `the_folder_listing_tells_nothing_there_from_an_empty_folder` (the half of L4 that design review 1, finding 5, left for the backlog).
- `the_count_of_foreign_entries_stops_at_its_bound_and_first_is_the_least_path` (case 54, HF1), `the_limit_is_clamped_and_the_window_is_the_page_one_run_and_the_slack` (HS1), `a_listing_writes_nothing` (HG5).
- `on_a_runtime_the_switch_of_the_store_reaches_the_examination_alone` (HT1, HT2: on a runtime the store counts 44 operations for a page that costs 48, and with every operation of the store failing the pass still finds its 43 candidates), `on_a_runtime_the_empty_set_is_ready_at_once`, `the_page_is_the_same_on_a_runtime_and_outside_one` (HT6), `a_task_that_panics_is_an_error` (HT4) and two tests of which `Io` the helper hands on.

No unit test sets a switch that is shared by the process, none sleeps, and each works in a temporary folder of its own. The only removals are `std::fs::remove_dir_all` and `remove_file` on run folders below the temporary folder of a test (cases 63 and reading 4), which is how those cases remove a run between the pass and the examination.

### Case 53

Written as the case says, and wider: beside the two names in `WF` it puts such names into the folder of a space and into `active`. It tries to create the entries and looks at the result; it uses no `cfg`. Where the file system refuses the name it prints one line on standard error, `case 53 DID NOT RUN and gives no verdict: …`, with the system that `pero_platform::Platform::current()` names and the error, and returns. **On this Mac it did not run**: APFS refused the name with “Illegal byte sequence”, so the test passes without a verdict here, and its first verdict is the Linux check of the pull request. Its expected values are derived from HF4, HD5 and DV1 and were never produced.

`a_name_that_is_not_utf_8_is_written_with_the_replacement_character` is the half that needs no file and runs everywhere: the written form of the two names of the case, that the dot of the first byte survives, and that such a name is the name of no run, no workflow and no marker.

### The frozen tests

`state_history` ran against real code for the first time: all 62 passed at the first run, and no test had to be held against the specification. I believe no frozen test contradicts the specification.

### Runs

All on macOS (Apple silicon, APFS), with the pinned toolchain, after the last change of a source file; the logs are in `target/dev1-114/`. No run hit a time limit.

| Command | Result |
| --- | --- |
| `scripts/check.sh` | Green, “all checks passed”, no warning: 1 847 tests passed, 0 failed, 0 ignored. That is the 1 751 of main, the 62 of `state_history` and 34 new unit tests of `pero-state` |
| `cargo test -p pero-state --locked` | 64 passed (30 before this task) |
| `cargo test -p pero-acceptance --locked --test state_history`, three times | 62 passed each time, in under a second; no test that passes only sometimes was seen |
| `cargo test -p pero-acceptance --locked --test state_runs` | 76 passed, unchanged |
| `cargo test -p pero-acceptance --locked --test state_workflows` | 95 passed, unchanged |
| `cargo test -p pero-acceptance --locked --test skeleton` | 43 passed |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Clean |
| `cargo build --workspace --locked` | Clean, no warning about an unused dependency |
| `cargo test -p pero-state --locked case_53 -- --nocapture` | Passed without a verdict: `case 53 DID NOT RUN and gives no verdict: the file system of this system (Macos) refuses a name that is not UTF-8: Illegal byte sequence (os error 92)` |

An earlier whole run of `scripts/check.sh` (`check1.log`) was green as well; it is not the one that counts, because the tests of the helper were moved into a file of their own while it ran.

The freeze: `git diff --exit-code e4077e96a12caf85a6f1c62e28bde6ced52785f0 HEAD -- tests/acceptance/tests/state_history` is empty, and this session changed nothing under `tests/acceptance/`.

### Not run

- Nothing ran on Linux: the code was only linted for `x86_64-unknown-linux-gnu`. Case 53 gives no verdict on the Mac. Assumption A15 (what a folder listing gives while the folder changes) is untested on Linux, as before.
- `cargo tree` of case 82 and the other commands of kind C are the integration tester's; the diff of the manifest and of the lock is above.

### Left behind

Nothing was deleted, by `rm` or in any other way. `target/dev1-114/` in the worktree holds the logs of this session (`build1.log`, `accept1.log`, `unit1.log`, `clippy-host.log`, `clippy-linux.log`, `check1.log`, `check2.log`, `final.txt`, `unit2.log`, `history-1.log` to `history-3.log`, `state_runs.log`, `state_workflows.log`, `skeleton.log`, `clippy-linux2.log`, `build2.log`, `case53.log`); it is ignored by git and goes with `cargo clean` or with the worktree. The build output of the worktree in `target/debug/` and `target/x86_64-unknown-linux-gnu/` stays for the next session. What the earlier steps left in `target/design-114/`, `target/dr1-114/`, `target/dr2-114/` and `target/at-114/` was not read and is as it was. No run hit a time limit and no process of this session is left running.

One slip of this session, repaired: a script of mine that added the two entries to `docs/open-questions.md` failed after it had opened the file for writing and left it empty; the file was restored with `git checkout -- docs/open-questions.md` and the entries were added again. Its diff against the branch is the two added lines.

## Publish

Attempt 1, before the push.

- `origin/main` was still `030dc41` after `git fetch`, already merged into the branch, so nothing was merged.
- The head that was checked is `24418c7`. `scripts/check.sh` passed on macOS: 1 847 tests passed, none failed, none ignored. `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` and `cargo build --workspace --locked` passed too.
- The freeze holds: `git diff --exit-code e4077e96a12caf85a6f1c62e28bde6ced52785f0 HEAD -- tests/acceptance/tests/state_history` is empty, and against `origin/main` the branch changes nothing under `tests/acceptance/` but the 14 added files of `tests/acceptance/tests/state_history/`.
- What did not run before the push: nothing ran on Linux. Case 53, the folder name that is not UTF-8, gives no verdict on the Mac and gets its first verdict from the Linux check on GitHub.
- Left behind: the logs of this session in `target/publish-114/`, ignored by git. Nothing was deleted.
