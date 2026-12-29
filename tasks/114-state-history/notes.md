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
