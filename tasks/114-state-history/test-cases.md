# 114-state-history: test cases

Design pass 1, iteration 2: the wording of the cases 53 (kind U), 73 (kind U) and 74 (kind R) changed after design review 1, as `notes.md` lists; no case of kind A changed, and the numbers and the kinds are those of iteration 1. The statements are those of `spec.md`, section 7 (HG, HS, HD, HA, HO, HE, HU, HF, HR, HT, HC, HB, HX), its sections 4 and 5 and its examples E1 to E6.

There are 88 cases. Kind A: 1 to 7, 9 to 40, 44 to 52, 55 to 62, 65, 76 to 78 and 80. Kind U: 41 to 43, 53, 63, 64, 66 to 73 and 75. Kind C: 81 to 84 and 88. Kind R: 8, 54, 74, 79 and 85 to 87. That is 61 of kind A, 15 of kind U, 5 of kind C and 7 of kind R.

Kinds:

- **A**: acceptance test, in the new target `tests/acceptance/tests/state_history/`, written from this file and the specification before development. The target needs no line in `tests/acceptance/Cargo.toml`, and no file of another target changes: `state_runs` and `state_workflows` stay as they are frozen, and their helper files are not shared.
- **U**: unit test in `crates/pero-state`, written by the developer; it may use the failure switch of L4 of 110 and the count of calls that section 4 of the specification adds to it.
- **C**: a command that the integration tester runs.
- **R**: a point that the code reviewer checks by reading.

There is no case of kind I: nothing of this task is reachable through the socket before 151.

The expected pages, reports and counts of the cases of kind A and of the cases 41 to 43, 63, 64 and 66 to 72 were produced once by the prototype of the design, which is not the product; `notes.md` names the exceptions.

## Conventions for the tests

- `TMP` is a `tempfile::tempdir()` of the test, with its path resolved once by `canonicalize()`. `ROOT` is `TMP/data`; it does not exist when a test starts. `store()` is `FileStore::new(ROOT)`. `tree()` is `pero_acceptance::tree(TMP)`.
- `ready(future)` polls the future once with `Waker::noop()` and fails the test when it is not ready. Every call of a store method outside a runtime goes through it.
- `T0` is `2026-12-10T03:00:00Z`. `id(n)` is `RunId::new(T0 + n minutes, 0)`; its text is the start time in the form of a run id and `_0000`, so `id(5)` is `2026-12-10T03-05-00Z_0000` and `id(519)` is `2026-12-10T11-39-00Z_0000`. A greater `n` is a later run, which comes earlier in the list.
- `r(n)` is the address of the run `id(n)` of the workflow `portal-export` in the space `team`. `rr(space, workflow, n)` is the address of `id(n)` in another workflow.
- `WF` is `ROOT/runs/team/portal-export`. `DIR(r)` is `ROOT/runs/<space>/<workflow>/<run id>`, `RUN(r)` is `DIR(r)/run.json`, `CONTEXT(r)` is `DIR(r)/context.json`, and `MARKER(r)` is `ROOT/active/<space>.<workflow>.<run id>.json`.
- `YAML` is the bytes `format: 1\nname: portal-export\nsteps:\n  - id: fetch\n    run: echo hi\n    timeout: 1m\n`.
- `state(r, status)` is the `RunState` of the newest format for the address, with that status, `started_at` equal to `r.run_id.start()`, `ended_at` equal to that time plus 7 minutes when the status is finished and absent otherwise, and no requests.
- `context(r)` is the `RunContext` of the newest format for the address, with the workflow version 7, the hash of `YAML`, the trigger `Manual`, started by the user `alice`, `started_at` equal to `r.run_id.start()`, the interval from `2026-12-09T03:00:00Z` to `2026-12-10T03:00:00Z`, the run attempt 1 and no parameters, overrides or variables.
- `summary(r, status)` is `RunSummary::new(&state(r, status), &context(r))`.
- `made(r, status)` makes the run through the store: `create_run` with `state(r, Queued)`, `context(r)`, `YAML` and no steps, and then, when the status is not `Queued`, `write_run_state(&state(r, status))`. A test uses one store value for everything it makes.
- “By hand” means with `std::fs`, outside the store, with the folders above the entry. `hand(r, status)` is by hand the folder `DIR(r)` with two files, `run.json` holding the bytes of `state(r, status).to_json()` and `context.json` holding those of `context(r).to_json()`, and nothing else. `hand_marker(r)` is by hand the file `MARKER(r)` with the bytes of the `ActiveRunMarker` of the address. “No bytes” is a file of length 0. A link is a symbolic link.
- `wf(L)` is the `RunQuery` with the scope of the workflow `portal-export` of `team`, `active_only: false`, no `after` and the limit `L`. `sp([a, b], L)` is the same with the scope `Spaces` of the named spaces. `.after(x)` sets `after` to the address `x`, and `.active()` sets `active_only` to `true`.
- `list(q)` is `ready(store().list_runs(&q))` on a new store value, and it must be `Ok`. `refs(page)` is the list of `run_ref()` of `page.answer.runs`. A page is *clean* when `cut` is `false`, `unlisted` is empty and `foreign` is `ForeignEntries::default()`. The *empty page* is clean, with no runs and no `next`.
- An unlisted entry is written as the address and the reason with its path, for example `(r(6), NoRunState { RUN(r(6)) })`. For `Document` the case names the variant of `ReadError`.
- A *walk* of a query calls `list` without `after` and then with the `next` of the page before, until a page has no `next`.
- `SIX` is the six addresses of section 8 of 013, in the order of its table: `s1` = `2026-12-11T03-00-02Z_aaaa` of `z/z`, `s2` = `2026-12-10T03-00-02Z_k7f3` of `a/v`, `s3` = `2026-12-10T03-00-02Z_k7f2` of `a/v`, `s4` = the same id of `a/w`, `s5` = the same id of `b/w`, `s6` = `2025-01-01T00-00-00Z_zzzz` of `a/a`.
- `FIVE` is the state after `made(r(n), Success)` for n from 0 to 4.
- `MIXED` is the state after `made(r(0), Success)`, `made(r(1), Running)`, `made(r(2), Failed)`, `made(r(3), NeedsAttention)`, `made(r(4), Cancelled)`, `made(r(5), Queued)`, `made(rr(team, billing, 6), Running)` and `made(rr(sandbox, portal-export, 7), Queued)`.
- Where the operating system or `serde_json` names the cause of a failure, a test compares the variant and the path of the error, never the text of the cause. No test changes permissions, no test sleeps, and no test uses the network or a clock.
- A unit test that counts operations sets the switch to “no failure”, makes one call outside a runtime and reads the count. “The n-th call fails” is the switch set to fail at that call alone.

## The interface

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | A test file | Import from the crate root `HistoryStore`, `RunQuery`, `RunScope`, `RunPage`, `UnlistedRun`, `UnlistedRunError`, `ForeignEntries`, `ListRunsError` and `RUN_LIST_SLACK`. Build a `RunQuery` and a `RunPage` by naming every member, and match every variant of the two error enums and of `RunScope` without a wildcard | It compiles. `RUN_LIST_SLACK` is 32. `ForeignEntries::default()` has the count 0 and no `first`. A `RunQuery` equals its clone | HG1, sections 5.1 and 5.3 | A |
| 2 | `made(r(0), Running)` | A function `async fn f<S: HistoryStore>(store: &S, q: &RunQuery)` that calls `list_runs`, and one with the bound `S: RunStore + WorkflowStore + HistoryStore` that calls `list_runs`, `active_runs` and `workflow_names`. Both are called with a `FileStore` through `ready`. Under `#[tokio::test(flavor = "local")]` an `Rc<FileStore>` is moved into `tokio::task::spawn_local`, and `f` is awaited there with `wf(5)` | Every call of `list_runs` gives the page with `refs` `[r(0)]` | HG2 | A |
| 3 | `ROOT` does not exist | `list` of `wf(10)`, `sp([team], 10)`, `sp([], 10)`, `wf(10).active()` and `sp([team, sandbox], 10).active()` | Each is the empty page. `ROOT` does not exist afterwards | HG3, HG5, HD1, HA1, HO7 | A |
| 4 | `made(r(0), Success)`, `made(r(1), Running)`; by hand an empty folder `DIR(r(2))`, a file `WF/notes.txt` and a file `RUN(r(0))` of no bytes in place of the one that was there | `tree()`; `list` of `wf(1)`, `wf(50)`, `sp([team], 50)`, `wf(50).active()`; `tree()` | The two trees are equal; `MARKER(r(1))` is still a file | HG5 | A |
| 5 | A store value `a`: `made(r(0), Running)`, `made(r(1), Success)` with it | `wf(5)` and `wf(5).active()`, each through `a` and through a second, new store value | Both values give `refs` `[r(1), r(0)]` for the first query and `[r(0)]` for the second, with `summary(r(1), Success)` and `summary(r(0), Running)` | HG6 | A |
| 6 | (a) By hand: `hand(r(0), Success)`, a plain file `ROOT/active` and a plain file `ROOT/workflows`. (b) By hand: `hand(r(1), Running)`, `hand_marker(r(1))` and a plain file `ROOT/workflows` | (a) `list(wf(5))`, `list(sp([team], 5))`. (b) `list(wf(5).active())` | (a) Both: `refs` `[r(0)]`, clean. (b) `refs` `[r(1)]`, clean | HG7 | A |
| 7 | By hand: `hand(r(0), Running)` and a file `MARKER(r(0))` of no bytes; `hand(r(1), Running)` and a file `MARKER(r(1))` that holds the bytes of the marker of `r(0)` | `list(wf(5))`, `list(wf(5).active())` | Both: `refs` `[r(1), r(0)]`, the summaries are `summary(r(1), Running)` and `summary(r(0), Running)`, clean. The runs have no `workflow.yaml` and no `steps` | HG8 | A |
| 8 | The diff of the branch | Read the new code | Nothing reads a clock, starts a process, sends a signal, logs or prints; of a run only `run.json` and `context.json` are opened; no marker is opened; `FileStore` has no new member that keeps a name, an address or a document between calls | HG4, HG6, HG8 | R |

## One workflow, page by page

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 9 | `FIVE` | `list(wf(2))` | `refs` `[r(4), r(3)]`; `next` is `r(3)`; the first run equals `summary(r(4), Success)`; clean | HO1, HO2, HO4, HE7, E1 | A |
| 10 | `FIVE` | `list` of `wf(2).after(r(3))`, `wf(2).after(r(1))`, `wf(2).after(r(0))` | `[r(2), r(1)]` with `next` `r(1)`; `[r(0)]` without `next`; the empty page | HS4, HO4, E1 | A |
| 11 | `FIVE` | `list` of `wf(5)`, `wf(6)`, `wf(4)` | Five runs and no `next`; the same; `[r(4), r(3), r(2), r(1)]` with `next` `r(1)` | HO4, HO6 | A |
| 12 | `FIVE` | `list(wf(0))` | `[r(4)]` with `next` `r(4)` | HS1 | A |
| 13 | `FIVE` | `list(wf(10).after(x))` for `x` the address of `team/portal-export` with the run id `2026-12-10T03-02-30Z_zzzz`, and for `x` = `r(99)` | `[r(2), r(1), r(0)]` without `next`; all five runs | HS4 | A |
| 14 | `FIVE` | `list(wf(10).after(x))` for four addresses with the run id `id(2)`: `team/a`, `team/z`, `zzz/portal-export`, `aaa/zzz` | `[r(2), r(1), r(0)]`; `[r(1), r(0)]`; `[r(1), r(0)]`; `[r(2), r(1), r(0)]` | HS4 | A |
| 15 | `FIVE` | A walk of `wf(2)`, of `wf(1)` and of `wf(500)` | 3, 5 and 1 calls. In each walk the `refs` of the pages, joined, are `[r(4), r(3), r(2), r(1), r(0)]`, and every page is clean | HO8 | A |
| 16 | By hand: `hand(r(n), Success)` for n from 0 to 519 | `list` of `wf(500)`, `wf(501)`, `wf(4000000000)`; then `list(wf(500).after(r(20)))` | Each of the three: 500 runs, the first `r(519)`, the last `r(20)`, `next` `r(20)`, clean. The last call: 20 runs, `r(19)` to `r(0)`, no `next` | HS1, HO2, HB2 | A |

## Several workflows and spaces

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 17 | `made(x, Success)` for the six addresses of `SIX`, from `s6` to `s1` | `list(sp([a, b, z], 50))` | `refs` `[s1, s2, s3, s4, s5, s6]`, no `next`, clean | HO1, HS2, E2 | A |
| 18 | As 17 | A walk of `sp([a, b, z], 1)` | 6 calls, each with one run; joined they are `SIX` in its order | HO8 | A |
| 19 | As 17 | `list` of `sp([a], 50)`, `sp([b, nowhere], 50)`, `sp([z, b], 50)`, and of the queries with the limit 50 and the scope of the workflow `a/v`, `a/nowhere` and `nowhere/v` | `[s2, s3, s4, s6]`; `[s5]`; `[s1, s5]`; `[s2, s3]`; the empty page; the empty page | HS2, HS3 | A |
| 20 | (a) As 17. (b) By hand a plain file at `ROOT` | `list(sp([], 5))`, `list(sp([], 5).active())` | The empty page in both states | HS2 | A |
| 21 | `FIVE`. Nothing is at `ROOT/workflows`: no workflow was ever accepted | `list(wf(50))` | The five runs | HS3 | A |

## Status and summary

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 22 | `MIXED` | `list(wf(50))` | `refs` `[r(5), r(4), r(3), r(2), r(1), r(0)]`; the runs equal `summary` with `Queued`, `Cancelled`, `NeedsAttention`, `Failed`, `Running` and `Success`; `ended_at` is absent in the first and present in the second; clean | HE7 | A |
| 23 | `made(r(0), Running)`, then `write_run_state(&s)` with `s` = `state(r(0), Running)` and one request in it: a cancel by `alice` at `T0` plus 1 minute | `list(wf(5))` | One run, equal to `RunSummary::new(&s, &context(r(0)))`, with `cancel_requested` `true` | HE7 | A |

## Runs that are not finished

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 24 | `MIXED` | `list(wf(50).active())` | `refs` `[r(5), r(3), r(1)]`; the second run equals `summary(r(3), NeedsAttention)`; clean, though markers of two other workflows are in `active` | HA2, HE7 | A |
| 25 | `MIXED` | `list` of `sp([team], 50).active()`; `sp([team, sandbox], 2).active()`; the same `.after(rr(team, billing, 6))`; the same `.after(r(3))`; `sp([other], 2).active()` | `[rr(team, billing, 6), r(5), r(3), r(1)]`; `[rr(sandbox, portal-export, 7), rr(team, billing, 6)]` with `next` the second; `[r(5), r(3)]` with `next` `r(3)`; `[r(1)]` without `next`; the empty page | HA2, HO4, HS4 | A |
| 26 | `MIXED`, then `write_run_state(&state(r(3), Success))` with the store that made it | `list(wf(50).active())`, `list(wf(50))` | `[r(5), r(1)]`; six runs, the third equal to `summary(r(3), Success)` | HA2, HE7 | A |
| 27 | `made(x, Queued)` for the six addresses of `SIX` | `list(sp([a, b, z], 50).active())`; `list(sp([a, b, z], 2).active().after(s3))`; the query with the scope of the workflow `a/v`, the limit 50 and `.active()` | `SIX` in its order; `[s4, s5]` with `next` `s5`; `[s2, s3]` | HA2, HO1 | A |
| 28 | `ANOMALIES`, by hand: `hand(r(n), Running)` and `hand_marker(r(n))` for n = 0, 1, 2, 3 and 5; then `RUN(r(3))` holds the bytes of `state(r(3), Success)`, `RUN(r(2))` has no bytes and `MARKER(r(1))` has no bytes. For `r(4)`: the folder `DIR(r(4))` with `context.json` of `context(r(4))`, no `run.json`, and `hand_marker(r(4))`. `hand_marker(r(9))` and no folder of `r(9)`. In `ROOT/active` also: a file whose name is a dot, the marker name of `r(8)` and `.tmp`; a folder with the marker name of `r(7)`; a link with the marker name of `r(6)` that leads to `MARKER(r(5))`; a file `notes.txt` | `list(wf(50).active())` | `refs` `[r(5), r(1), r(0)]`. `unlisted`, in this order: `(r(9), NoRunState { RUN(r(9)) })`, `(r(4), NoRunState { RUN(r(4)) })`, `(r(2), Document { RUN(r(2)) })` with `ReadError::Invalid`. `foreign` has the count 3 and `first` `ROOT/active/notes.txt`. `cut` is `false` and there is no `next`. `r(3)`, finished with its marker, is in neither list | HA2, HD5, HE1 to HE4, HF1, HG8 | A |
| 29 | `ANOMALIES` | A walk of `wf(1).active()` | Three pages. `[r(5)]`, `next` `r(5)`, `unlisted` `r(9)`. `[r(1)]`, `next` `r(1)`, `unlisted` `r(4)` and `r(2)`. `[r(0)]`, no `next`, no `unlisted`. `foreign` is the same in all three: the count 3 and `ROOT/active/notes.txt` | HO5, HF2 | A |
| 30 | `ANOMALIES` | `list(wf(50))` | `refs` `[r(5), r(3), r(1), r(0)]`, the second equal to `summary(r(3), Success)`. `unlisted`: `(r(4), NoRunState { RUN(r(4)) })`, `(r(2), Document { RUN(r(2)) })`. `foreign` has the count 0: the history mode does not look at `active`. No `next` | HD4, HE2, HG7 | A |
| 31 | Four states by hand. (a) `hand_marker(r(0))` alone; nothing is at `ROOT/runs`. (b) As (a), and a plain file `ROOT/runs`. (c) `hand(rr(team, billing, 1), Running)`, `hand_marker(r(1))`, `hand_marker(r(2))`, and a link at `WF` that leads to `ROOT/runs/team/billing`. (d) `hand(r(0), Running)`, `hand_marker(r(0))`; a folder `TMP/elsewhere` with `run.json` of `state(r(3), Running)` and `context.json` of `context(r(3))`; a link at `DIR(r(3))` that leads to `TMP/elsewhere`; `hand_marker(r(3))` | In each: `list(wf(5).active())`. In (d) also `list(wf(5))` | (a) No runs; `unlisted` `(r(0), NoRunState { RUN(r(0)) })`. (b) No runs; `(r(0), NotAFolder { ROOT/runs })`. (c) No runs; `(r(2), NotAFolder { WF })`, `(r(1), NotAFolder { WF })`; `foreign` has the count 0. (d) Active: `refs` `[r(0)]`, `unlisted` `(r(3), NotAFolder { DIR(r(3)) })`, `foreign` with the count 0. History: `refs` `[r(0)]`, no `unlisted`, `foreign` with the count 1 and `first` `DIR(r(3))` | HE1, HF5, HD4 | A |
| 32 | (a) By hand the folder `ROOT`, a plain file `ROOT/active` and `hand(r(0), Success)`. (b) By hand `hand(r(0), Running)`, a folder `TMP/elsewhere/active` with a file of the marker name of `r(0)`, and a link at `ROOT/active` that leads to it | `list_runs` with `wf(5).active()` and with `sp([team], 5).active()`; then `list(wf(5))` | Both active calls, in both states: `Err(ListRunsError::NotAFolder { path })` with the path `ROOT/active`, and the message `the entry ` + path + ` is not a folder`. The history call gives `[r(0)]` | HA1, HG7 | A |
| 33 | By hand: `hand(r(n), Running)` and `hand_marker(r(n))` for n from 0 to 2; `hand_marker(r(n))` alone for n from 10 to 49 | `list(wf(2).active())`; then `.after(r(15))`; then `.after(r(1))` | No runs, `cut` `true`, `next` `r(15)`, and 35 unlisted, `r(49)` to `r(15)`, each `NoRunState` with its `RUN`. Then `[r(2), r(1)]`, `cut` `false`, `next` `r(1)`, and 5 unlisted, `r(14)` to `r(10)`. Then `[r(0)]`, no `next`, none unlisted | HO3, HO4, HO5 | A |

## Runs that cannot be listed

`DAMAGED` is made by hand. `hand(r(n), Success)` for n = 0, 4, 5, 7, 8, 9, 10 and 11, and then: `RUN(r(11))` has no bytes; `RUN(r(10))` holds the first 20 bytes of the state that was there; `RUN(r(9))` holds the two bytes `{}`; `RUN(r(8))` holds its text with `"format": 1` replaced by `"format": 2`; `RUN(r(7))` holds the bytes of `state(r(0), Success)`; `CONTEXT(r(5))` has no bytes; `CONTEXT(r(4))` holds the bytes of `context(rr(team, billing, 4))`. `DIR(r(6))` holds `run.json` of `state(r(6), Success)` and no `context.json`. `DIR(r(3))` holds `context.json` of `context(r(3))` and a folder named `run.json`. `DIR(r(2))` holds `context.json` of `context(r(2))` and a link named `run.json` that leads to the file `TMP/outside.json`, which holds the bytes of `state(r(2), Success)`. `DIR(r(1))` holds `run.json` of `state(r(1), Success)` and a link named `context.json` that leads to `TMP/outside-context.json`, which holds the bytes of `context(r(1))`.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 34 | `DAMAGED` | `list(wf(50))` | `refs` `[r(0)]`. `unlisted` has 11 entries, in this order: `r(11)`, `r(10)` and `r(9)` with `Document { RUN }` and `ReadError::Invalid`; `r(8)` with `Document { RUN }` and `ReadError::Unsupported`; `r(7)` with `Misplaced { RUN, kind: "run state" }`; `r(6)` with `NoRunContext { CONTEXT }`; `r(5)` with `Document { CONTEXT }` and `Invalid`; `r(4)` with `Misplaced { CONTEXT, kind: "run context" }`; `r(3)` and `r(2)` with `NotAFile { RUN }`; `r(1)` with `NotAFile { CONTEXT }`. `cut` is `false`, there is no `next`, and `foreign` has the count 0 | HE2, HE3, HE5, HE7, HU1, HF5 | A |
| 35 | `DAMAGED` | `list(wf(1))` | `refs` `[r(0)]`, no `next`, `cut` `false`, and the same 11 unlisted entries | HO4, HU2 | A |
| 36 | `DAMAGED` | `list(wf(50))`; the message and the source of five of its reasons | `r(11)`: `the file ` + `RUN(r(11))` + ` cannot be used`, with a source. `r(7)`: `the run state in the file ` + `RUN(r(7))` + ` belongs to another place`, no source. `r(6)`: `the run has no run context: nothing is at ` + `CONTEXT(r(6))`, no source. `r(4)`: `the run context in the file ` + `CONTEXT(r(4))` + ` belongs to another place`. `r(3)`: `the entry ` + `RUN(r(3))` + ` is not a regular file`, no source | Section 5.3 | A |
| 37 | By hand: `hand(r(n), Success)` for n from 0 to 4; then `RUN(r(4))` and `CONTEXT(r(4))` have no bytes | `list(wf(2))` | `refs` `[r(3), r(2)]`, `next` `r(2)`, and one unlisted entry, `(r(4), Document { RUN(r(4)) })` | HE7 | A |
| 38 | By hand: `hand(r(n), Success)` for n from 0 to 5; `RUN(r(3))` has no bytes; `DIR(r(6))` is an empty folder | `list(wf(2))`; `.after(r(4))`; `.after(r(1))` | `[r(5), r(4)]`, `next` `r(4)`, `unlisted` `(r(6), NoRunState { RUN(r(6)) })` and nothing of `r(3)`. `[r(2), r(1)]`, `next` `r(1)`, `unlisted` `(r(3), Document { RUN(r(3)) })`. `[r(0)]`, no `next`, none unlisted. `cut` is `false` in all three | HO5, HO6, E3 | A |
| 39 | As 38, and `RUN(r(0))` has no bytes | `list(wf(2).after(r(4)))`; `list(wf(1).after(r(4)))` | `[r(2), r(1)]`, no `next`, `unlisted` `r(3)` and `r(0)`, both `Document`. `[r(2)]`, `next` `r(2)`, `unlisted` `r(3)` alone | HO4, HO5, HO6 | A |
| 40 | By hand: `hand(r(0), Success)`; `DIR(r(1))` with a file `workflow.yaml` of `YAML`, `context.json` of `context(r(1))` and an empty folder `steps`, and no `run.json`; an empty folder `DIR(r(2))` | `list(wf(5))` | `refs` `[r(0)]`; `unlisted` `(r(2), NoRunState { RUN(r(2)) })`, `(r(1), NoRunState { RUN(r(1)) })`. The message of the first is `the run has no run state: nothing is at ` + `RUN(r(2))` | HE2, HC3 | A |
| 41 | A unit test: `r(0)`, `r(1)` and `r(2)` exist, finished. The n-th call fails, for n = 5, 6, 7 and 8 | `list_runs(&wf(5))` | Each is `Ok` with `refs` `[r(1), r(0)]` and one unlisted entry for `r(2)`: `Storage(Inspect { RUN(r(2)) })`, `Storage(Read { RUN(r(2)) })`, `Storage(Inspect { CONTEXT(r(2)) })`, `Storage(Read { CONTEXT(r(2)) })` | HE6, HD6 | U |
| 42 | A unit test. (a) The root of 41; the n-th call fails, for n = 1, 2, 3 and 4. (b) `r(0)` and `r(1)` exist and are running; the n-th call fails, for n = 1, 2 and 3 | (a) `list_runs(&wf(5))`. (b) `list_runs(&wf(5).active())` | (a) `Err(Storage(Inspect { path }))` with the path `ROOT/runs`, then `ROOT/runs/team`, then `WF`; for n = 4 `Err(Storage(ListFolder { WF }))`. (b) `Err(Storage(Inspect { ROOT/active }))`; `Err(Storage(ListFolder { ROOT/active }))`; for n = 3 `Ok` with `refs` `[r(0)]` and the unlisted entry `(r(1), Storage(Inspect { ROOT/runs }))` | HR1, HD6, HE1, HE6 | U |
| 43 | A unit test: `r(0)` to `r(59)` exist, finished. Every call from the fifth on fails | `list_runs(&wf(10))` | `Ok`: no runs, `cut` `true`, `next` `r(17)`, and 43 unlisted entries, `r(59)` to `r(17)`, each `Storage(Inspect { RUN })` | HE6, HO4 | U |

## Foreign entries and links

`FOREIGN` is made by hand: `hand(r(n), Success)` for n from 0 to 2, `hand(rr(team, billing, 3), Success)` and `hand(rr(sandbox, adhoc, 4), Success)`; and in `WF`: a file `notes.txt`, a folder `not-a-run-id`, a folder `2026-13-40T25-61-61Z_k7f2`, a file whose name is the text of `id(7)`, a link whose name is the text of `id(8)` and that leads to `DIR(rr(team, billing, 3))`, and a file whose name is a dot, the text of `id(9)` and `.tmp`.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 44 | `FOREIGN` | `list(wf(50))` | `refs` `[r(2), r(1), r(0)]`, no `unlisted`, `cut` `false`, and `foreign` with the count 5 and `first` `WF/` + the text of `id(7)` | HD4, HD5, HF1, HF3, E6 | A |
| 45 | `FOREIGN` | `list(wf(1))`, `list(wf(1).after(r(2)))` | `[r(2)]` and `[r(1)]`; `foreign` of both pages is the one of case 44 | HF2 | A |
| 46 | `FOREIGN`, and by hand in `ROOT/runs/team`: a file `reports`, a link `linked` that leads to `ROOT/runs/team/billing`, and a folder `Bad.Name` | `list(sp([team], 50))` | `refs` `[rr(team, billing, 3), r(2), r(1), r(0)]`; `foreign` with the count 8 and `first` `ROOT/runs/team/Bad.Name` | HD3, HF1 | A |
| 47 | As 46 | `list` of the queries with the limit 50 and the scope of the workflow `team/linked` and of `team/reports` | Both: no runs, no `unlisted`, and `foreign` with the count 1 and the path `ROOT/runs/team/linked`, or `ROOT/runs/team/reports` | HD2, HF5 | A |
| 48 | `FOREIGN`, and by hand a link `ROOT/runs/mirror` that leads to `ROOT/runs/sandbox` | `list(sp([mirror, sandbox], 50))`; the query with the limit 50 and the scope of the workflow `mirror/adhoc` | `refs` `[rr(sandbox, adhoc, 4)]` and `foreign` with the count 1 and `first` `ROOT/runs/mirror`; no runs and the same `foreign` | HD2, HF5 | A |
| 49 | (a) By hand the folder `ROOT` and a plain file `ROOT/runs`. (b) By hand a folder `TMP/elsewhere/runs/team/portal-export/` + `id(0)` with the two documents of `r(0)`, and a link at `ROOT/runs` that leads to `TMP/elsewhere/runs` | `list_runs` with `wf(5)` and with `sp([team], 5)`; in (a) also `list(sp([], 5))` | In both states both calls give `Err(ListRunsError::NotAFolder { path })` with the path `ROOT/runs` and the message `the entry ` + path + ` is not a folder`. The empty set gives the empty page | HD1, HS2, HF5 | A |
| 50 | By hand a plain file at `ROOT` | `list_runs` with `wf(5)` and with `wf(5).active()` | `Err(Storage(StorageError::Inspect { path, .. }))` with the path `ROOT/runs`, and with `ROOT/active` | HR1 | A |
| 51 | By hand a folder `TMP/real` and a link at `ROOT` that leads to it; then `made(r(0), Running)` | `list(wf(5))`, `list(wf(5).active())` | Both: `refs` `[r(0)]`, clean | HF5 | A |
| 52 | By hand: `hand(r(0), Running)`, `hand_marker(r(0))`; a folder `WF/.` + `id(1)` with the two documents of `r(1)`; a folder `ROOT/runs/team/.hidden/` + `id(2)`; the files `ROOT/runs/team/.DS_Store` and `WF/.DS_Store`; a file in `ROOT/active` whose name is a dot, the marker name of `r(0)` and `.tmp` | `list` of `wf(5)`, `sp([team], 5)`, `wf(5).active()`, `sp([team], 5).active()` | Each: `refs` `[r(0)]`, no `next`, clean | HD5 | A |
| 53 | A unit test: `r(0)` exists; in `WF` an entry whose name is the bytes `0xFF` and `x`, and one whose name is a dot and the byte `0xFF`. The test ends without a verdict when the file system refuses such a name, as the one of macOS does. So it gives no verdict where the loop runs: its first verdict is the Linux check of the pull request, after the one push, and the expected value was derived from HF4 and not produced | `list_runs(&wf(5))` | `refs` `[r(0)]`; `foreign` with the count 1 and `first` `WF/` + U+FFFD + `x` | HF4 | U |
| 54 | The diff of the branch | Read the code that counts foreign entries | The count is added with a bound at `u32::MAX`; `first` is replaced only by a path that is less by the order of its bytes; a foreign entry is never passed to a look, a read or a listing | HF1, HF3 | R |

## Cut pages

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 55 | By hand: `hand(r(n), Success)` for n from 0 to 2, and an empty folder `DIR(r(n))` for n from 10 to 49 | `list(wf(2))`; `.after(r(15))`; `.after(r(1))` | No runs, `cut` `true`, `next` `r(15)`, 35 unlisted, `r(49)` to `r(15)`, each `NoRunState`. Then `[r(2), r(1)]`, `cut` `false`, `next` `r(1)`, 5 unlisted, `r(14)` to `r(10)`. Then `[r(0)]`, no `next`, none unlisted | HO3, HO4, HO5, E4 | A |
| 56 | As 55 | `list` of `wf(10)`, `wf(8)`, `wf(9)` | `[r(2), r(1), r(0)]`, `cut` `false`, no `next`, 40 unlisted. `[r(2)]`, `cut` `true`, `next` `r(2)`, 40 unlisted. `[r(2), r(1)]`, `cut` `true`, `next` `r(1)`, 40 unlisted | HO3, HO4, HU1 | A |
| 57 | By hand: `hand(r(0), Success)`, `hand(r(50), Success)`, `hand(r(51), Success)`, and an empty folder `DIR(r(n))` for n from 10 to 42 | `list(wf(2))`; `.after(r(10))` | `[r(51), r(50)]`, `cut` `true`, `next` `r(10)`, 33 unlisted. Then `[r(0)]`, `cut` `false`, no `next` | HO4 | A |
| 58 | As 57 without `r(0)` | `list(wf(2))` | `[r(51), r(50)]`, `cut` `false`, no `next`, 33 unlisted | HO4 | A |
| 59 | As 57 with the empty folders for n from 10 to 41 only | `list(wf(2))`; `.after(r(50))` | `[r(51), r(50)]`, `cut` `false`, `next` `r(50)`, none unlisted. Then `[r(0)]`, no `next`, 32 unlisted | HO4, HO5, HO6 | A |
| 60 | As 55 | A walk of `wf(2)` | 3 calls. The `refs`, joined, are `[r(2), r(1), r(0)]`. The unlisted addresses, joined, are `r(49)` to `r(10)` in order, each once | HO8 | A |

## Other writers

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 61 | `FIVE` | `list(wf(2))`; then `made(r(9), Running)`; `list(wf(2).after(r(3)))`; `list(wf(2))` | `[r(4), r(3)]`; `[r(2), r(1)]` with `next` `r(1)`; `[r(9), r(4)]` with `next` `r(4)` | HO9 | A |
| 62 | By hand: `hand(r(n), Success)` for n from 0 to 4 | `list(wf(2))`; the test removes `DIR(r(2))` with what is in it; `list(wf(2).after(r(3)))`; the test removes `DIR(r(1))`; `list(wf(2).after(r(1)))` | `[r(4), r(3)]`; `[r(1), r(0)]` without `next`, clean; `[r(0)]`, clean | HO9, HS4 | A |
| 63 | A unit test that runs the pass and the examination apart. (a) `r(0)` to `r(3)` exist, finished; after the pass of `wf(2)` the folders `DIR(r(3))` and `DIR(r(1))` are removed. (b) `r(0)`, `r(1)` and `r(2)` exist and are running; after the pass of `wf(5).active()` the folder `DIR(r(1))` is removed | The examination | (a) `refs` `[r(2), r(0)]`, no `next`, clean; the examination made 12 file operations: 2 looks for each run that is gone, 2 looks and 2 reads for each of the others. (b) `refs` `[r(2), r(0)]`, `unlisted` `(r(1), NoRunState { RUN(r(1)) })` | HC2, HE2, HE1 | U |
| 64 | A unit test that runs the pass and the examination apart: `r(0)` and `r(1)` exist and are running; after the pass of `wf(5).active()` the store writes `state(r(1), Success)` | The examination | `refs` `[r(0)]`, clean | HC1, HE4 | U |
| 65 | By hand: `hand(r(0), Running)`, `hand_marker(r(0))`; `hand(r(1), Failed)`, `hand_marker(r(1))`, which is what a death of the daemon between the finished state and the removal of the marker leaves | `list(wf(5).active())`, `list(wf(5))`; `tree()` before and after | `[r(0)]`, clean; `[r(1), r(0)]`, clean; `MARKER(r(1))` is still there | HE4, HG5 | A |

## Cost

All of kind U, in a data root without foreign entries unless the case says otherwise.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 66 | `r(0)` to `r(59)` exist, finished | `list_runs` with `wf(10)`, `wf(10).after(r(59))`, `wf(50)`, `wf(50).after(r(59))` | 48, 48, 208 and 208 operations | HB3, E1 | U |
| 67 | (a) `r(0)` to `r(299)` exist. (b) `r(0)` to `r(4)` exist. (c) `r(0)` to `r(599)` exist | (a) `wf(10)`, `wf(50)`. (b) `wf(50)`. (c) `wf(500)` | (a) 48 and 208, as with 60 runs. (b) 24. (c) 2 008 | HB3, HB5 | U |
| 68 | `r(0)` to `r(59)`, `rr(team, billing, n)` for n from 100 to 106 and `rr(sandbox, adhoc, 200)` exist | `list_runs(&sp([team, sandbox, other], 3))` | `refs` `[rr(sandbox, adhoc, 200), rr(team, billing, 106), rr(team, billing, 105)]`, and 25 operations: 4 looks and 5 listings for the folders, 16 for the four runs | HB1, HB3 | U |
| 69 | (a) `MIXED`. (b) `r(0)` finished, `r(1)` running, `r(5)` queued | (a) `wf(50).active()`; `sp([team, sandbox], 50).active()`. (b) `wf(50).active()` | (a) 20 operations; 33 operations, for 5 runs of 3 workflows in 2 spaces. (b) 15 | HB3, E5 | U |
| 70 | (a) `ROOT` does not exist. (b) The folder `ROOT/runs` alone. (c) The folder `ROOT/runs/team` alone | `wf(5)` in each; in (a) also `sp([], 5)`, `sp([team, sandbox], 5)` and `wf(5).active()` | (a) 1, 0, 1 and 1. (b) 2. (c) 3 | HB3, HS2 | U |
| 71 | `r(0)` exists, finished, and its marker is put back by hand; `DIR(r(1))` is an empty folder | `wf(5)`; `wf(5).active()` | 10 operations: 4 for the folders, 2 looks for `r(1)`, 4 for `r(0)`. 8 operations: 2 for `active`, 3 looks on the way, and for `r(0)` a look at its folder, a look and a read of its state | HB2, HE2, HE4 | U |
| 72 | `r(0)` to `r(59)` exist; `run.json` of `r(0)` to `r(39)` is then emptied by hand | `list_runs(&wf(10))` | 10 runs, `next` `r(50)`, clean, and 48 operations: nothing beyond the page and its look-ahead is opened | HB3, HO5 | U |
| 73 | A unit test of the selection that the pass fills | 10 000 addresses are offered in an order that is not the list order, with the size 35; then exactly 35 are offered; then the same 35, and one of them a second time | It holds the first 35 of the list order and says that there were more; with 35 it holds all of them and says that there were no more; with the second offer of an address it holds, it holds the 35, each once, and says that there were no more. At no time does it hold more than one address beyond its size | HB4, HO3, HO1; section 4, “The pass and what a folder listing gives” | U |
| 74 | The diff of the branch | Read the pass | No collection grows with the number of entries of a workflow folder; every folder of the scope is listed once; the workflow names of one space are the most that is kept beside the selection; a folder that is gone when it is listed gives no entries and no error; an entry that is gone when its kind is asked is passed over and is no error; in the active mode no folder below `runs` is listed | HB1, HB4, HD7, HA3; section 4, “The pass and what a folder listing gives” | R |

## The thread

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 75 | A unit test of the helper that runs a closure for the pass | Under `#[tokio::test(flavor = "local")]` the closure returns the id of its thread; the same through `ready`, outside a runtime | On the runtime the id is not the id of the test thread; outside it is; the value of the closure is returned in both | HT1, HT3 | U |
| 76 | Under `#[tokio::test(flavor = "local")]`: `FIVE`; `MIXED`; `ANOMALIES`; the state of case 55 | `store.list_runs(&q).await` for `wf(2)`; `wf(50).active()`; `wf(50).active()`; `wf(2)` | The pages of the cases 9, 24, 28 and of the first call of 55 | HT6, HG3 | A |
| 77 | Under `#[tokio::test(flavor = "local")]`: `FIVE` | `tree()`; the future of `list_runs(&wf(2))` is polled once by hand and dropped, whatever the poll gave; `tree()`; then `store.list_runs(&wf(2)).await` | The two trees are equal, and the last call gives the page of case 9 | HT5 | A |
| 78 | Under `#[tokio::test(flavor = "local")]`: a `JoinError` of the test’s own, from a task started with `spawn_local` that waits for ever and is aborted | `ListRunsError::Worker { source }` is built with it | Its message is `the listing of the runs did not finish`, and it has a source | HT4, section 5.3 | A |
| 79 | The diff of the branch | Read `list_runs` | Every look and listing of the pass is inside the closure given to the helper; the helper calls `spawn_blocking` on the handle of `try_current` and runs the closure in place when there is no runtime; a call makes at most one such task and none for the empty set; after the pass returns there is no `.await` before the page is returned; `JoinError` becomes `Worker` | HT1, HT2, HT4 | R |

## Messages

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 80 | Values built in the test, with the paths `/d/x` and `/d/runs` | The message and the source of `UnlistedRunError::NoRunState`, `NotAFolder` and `NotAFile`; of `UnlistedRunError::Storage` holding `StorageError::Read { path: "/d/x", source }` with a cause whose text is `boom`; of `ListRunsError::Storage` holding `StorageError::ListFolder { path: "/d/runs", source }` with the same cause; `UnlistedRunError::from` and `ListRunsError::from` of a `StorageError` | `the run has no run state: nothing is at /d/x`; `the entry /d/x is not a folder`; `the entry /d/x is not a regular file`; these three have no source. `cannot read the file /d/x` with the source `boom`. `cannot list the folder /d/runs` with the source `boom`. Both conversions give the variant `Storage` | Section 5.3 | A |

## Workspace

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 81 | The task branch | `scripts/check.sh` | It passes, with the acceptance targets of the earlier tasks, and Cargo prints no warning about an unused dependency | HX2, HX3 | C |
| 82 | The task branch | `cargo tree --locked -p pero-state --edges normal --depth 1` | Below `pero-state` exactly four lines: `pero-contracts`, `pero-platform`, `thiserror`, `tokio` | HX1 | C |
| 83 | The task branch | `git diff --name-only main...HEAD`; `git diff main...HEAD -- Cargo.lock` | Every changed path is one of section 11 of the specification. The diff of `Cargo.lock` adds the one line `"tokio",` in the entry of `pero-state` and no line that starts with `[[package]]` | HX3, HX4 | C |
| 84 | The task branch | `git diff --stat main...HEAD -- crates/pero crates/pero-contracts crates/pero-platform tests/acceptance/src tests/acceptance/Cargo.toml tests/acceptance/tests/state_runs tests/acceptance/tests/state_workflows crates/pero-state/src/store.rs crates/pero-state/src/workflow_store.rs crates/pero-state/src/file/workflows.rs crates/pero-state/src/file/workflows crates/pero-state/src/file/tests.rs` | No output | HX3, HX5 | C |
| 85 | The diff of the branch | Read `crates/pero-state/Cargo.toml` and `src/lib.rs` | The manifest is the one of section 4. `lib.rs` declares no public module, re-exports the names of section 5 beside those of 110 and 111, and its documentation names `HistoryStore` and says which work leaves the calling thread | HX1, L1 | R |
| 86 | The diff of the branch | Read `error.rs` and the types of the interface | The two new enums have the variants, the fields and the messages of section 5.3 and are not `#[non_exhaustive]`; `StorageError` has its six variants; no enum, value or signature of 110 and 111 is changed; `HistoryStore` has the one method of section 5.2 | HX5, sections 5.1 to 5.3 | R |
| 87 | The diff of the branch | Read the new code | Every path is built in the layout module; every file operation goes through the helpers of L4, the new one included, and the switch counts it as one call; no public signature holds a `Path`; nothing follows a link below the data root: every listing and every read comes after a look or a listing of the same call that showed a folder or a regular file | L3, L4, L5, HF5 | R |
| 88 | The task branch | A text search below `crates/pero-state/src` for the two texts of case 81 of 010, for `tokio::` and for `std::thread` outside test code | No hit for the two texts and for `std::thread`. `tokio::` is found only in the one private helper of HT1 and in the type of the field of `ListRunsError::Worker` | L2 | C |

## Coverage

| Statements | Cases |
| --- | --- |
| HG1 to HG8 | 1; 2; 3, 76; 8; 3, 4, 65; 5, 8; 6, 30, 32; 7, 8, 28 |
| HS1 to HS4 | 12, 16; 17, 19, 20, 70; 19, 21; 10, 13, 14, 25, 62 |
| HD1 to HD7 | 3, 49; 47, 48; 46; 30, 31, 44; 28, 44, 52; 41, 42; 74 |
| HA1 to HA3 | 3, 32; 24, 25, 27, 28; 69, 74 |
| HO1 to HO9 | 9, 17, 27, 73; 9, 16; 33, 55, 56, 73; 9 to 11, 33, 35, 39, 55 to 59; 29, 38, 39, 59, 72; 11, 38, 39, 59; 3; 15, 18, 60; 61, 62 |
| HE1 to HE7 | 28, 31, 42, 63; 28, 30, 34, 40, 63, 71; 28, 34; 28, 64, 65, 71; 34; 41, 42, 43; 9, 22, 23, 34, 37 |
| HU1, HU2 | 34, 56; 35 |
| HF1 to HF5 | 28, 44, 46, 54; 29, 45; 44, 54; 53; 31, 34, 47 to 49, 51, 87 |
| HR1 | 42, 50 |
| HT1 to HT6 | 75, 79; 79; 75; 78, 79; 77; 76 |
| HC1 to HC4 | 64; 63; 40; 34 |
| HB1 to HB5 | 68, 74; 16, 43, 56, 71; 66 to 70, 72; 73, 74; 67 |
| HX1 to HX5 | 82, 85, 88; 81; 81, 83, 84; 83; 84, 86 |
| L1 to L5, as section 4 has them | 85; 88; 87; 87; 87 |
| Section 4, “The pass and what a folder listing gives” | 73 (an address met twice); 74 (an entry that is gone when its kind is asked). The property itself, assumption A15, has no case: no test changes a folder while a pass lists it |
| Sections 5.1 to 5.3 | 1, 36, 78, 80, 86 |
| E1 to E6 | 9, 10, 66; 17; 38; 55; 69; 44 |
