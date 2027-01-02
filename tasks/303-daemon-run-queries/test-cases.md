# 303-daemon-run-queries: test cases

Design iteration 1. The statements (G1, C1, L1, S1, R1, M1, W1, K1 and so on) are those of `spec.md`. Kind **A** is an acceptance test, **U** a unit test in `crates/pero-api`, **C** a point of the code review, **I** a command of the integration tester. Cases 1 to 57 are A, 58 to 60 are U, 61 to 65 are C, 66 is I.

## 1. The acceptance target

- A new target: the folder `tests/acceptance/tests/daemon_run_queries/` with `main.rs`, a `support.rs` and modules of the author's choice. A test function is named `case_<number>_<words>`; a case may have several functions with its number.
- **How the target takes earlier support files: it takes none.** No `#[path]`, no `include!`, no copy that is held in step with a file of another target. Every helper below is written anew in `support.rs` of this target. The library of the acceptance crate (`pero_acceptance::tree`) is used as it is.
- No frozen file changes, and `tests/acceptance/Cargo.toml` gets no line: the crate has `pero-api`, `pero-contracts`, `serde_json`, `tempfile` and `tokio` under `[dependencies]`, and `log`, `pero-access`, `pero-state` and `pero-workflow` under `[dev-dependencies]`.
- Every test runs in process. No test starts a process, opens a socket, reads a clock, sleeps or uses the network. Every file is below a `tempfile::tempdir()` of the test. The value needs no clock; the `Stub` of cases 49 to 52 and 57 gets a `ManualClock` at `2026-12-25T03:00:00.000Z` that no case moves.
- A case that needs an error of a runtime (`tokio::task::JoinError`) or that is marked *on a runtime* is `#[tokio::test(flavor = "local")]` and awaits `handle`. Every other case is a plain `#[test]` and calls `handle` through `ready` (below), so nearly every case also holds the first half of G5.

## 2. Names and helpers

### 2.1 Values

- `TMP`: the temporary folder of the test, its path resolved once with `canonicalize` (the temporary folder of macOS is reached through a link). `ROOT` is `TMP/data`; it does not exist when a test starts.
- `FS`: one `Rc<FileStore>` from `FileStore::new(ROOT)`. Every run of a case is made and written through this one value, because a store writes only the runs it owns (110).
- `T0` is `2026-12-10T03:00:00Z`. `rr(space, workflow, n)` is the address with the run id `RunId::new(T0 + n minutes, 0)`, written `2026-12-10T03-0n-00Z_0000` for n below 10 and `2026-12-10T03-nn-00Z_0000` above. `r(n)` is `rr("team", "portal-export", n)`. `tb(n)` is `rr("team", "billing", n)` and `ob(n)` is `rr("ops", "billing", n)`.
- `AT(run)` is the text `<run_id> of the workflow <workflow> of the space <space>`, for example `2026-12-10T03-03-00Z_0000 of the workflow portal-export of the space team` for `r(3)`.
- `YAML` (the workflow `portal-export`: the steps `fetch`, `transform`, `load` and one command of the hook `on_failure`):

  ```
  "format: 1\nname: portal-export\ndefaults:\n  timeout: 10m\nsteps:\n  - id: fetch\n    run: echo fetch\n  - id: transform\n    needs: [fetch]\n    run: echo transform\n  - id: load\n    needs: [transform]\n    run: echo load\non_failure:\n  - run: echo failed\n"
  ```

- `YAML_B` (the workflow `billing`): `"format: 1\nname: billing\ndefaults:\n  timeout: 10m\nsteps:\n  - id: fetch\n    run: echo fetch\n"`.
- `FETCH`, `TRANSFORM`, `LOAD` are the step keys of the three steps; `HOOK` is `StepKey::Entry { list: CommandList::OnFailure, index: 0 }`, written `on_failure.0`.
- `state(run, status)`: a `RunState` with `format: RunState::FORMAT`, the three names of the address, `started_at` the start of the run id, `ended_at` seven minutes later exactly when the status is finished, and no requests.
- `context(run, yaml)`: a `RunContext` with `format: RunContext::FORMAT`, the three names, `workflow_version: 7`, `workflow_hash: ContentHash::of(yaml)`, `trigger: Trigger::Manual`, `started_by: Actor::User { name: "alice" }`, `started_at` the start of the run id, the interval from `2026-12-09T03:00:00Z` to `2026-12-10T03:00:00Z`, `run_attempt: 1`, no parameters, nothing overridden, no variables and no source root.
- `made(run, status, yaml, steps)`: `FS.create_run(&NewRun { state: state(run, Queued), context: context(run, yaml), workflow: yaml bytes, steps })`, and then, when the status is not `queued`, `FS.write_run_state(&state(run, status))`. A run cannot be created finished (110), which is why there are two writes. Without `yaml` it is `YAML` for `portal-export` and `YAML_B` for `billing`; without `steps` there are none.
- `att(n, ended)`: an `Attempt` with the number `n`, `started_at` `T0 + n minutes`, and when `ended`: `ended_at` 30 seconds later and `exit_code: Some(0)`; every other member `None`.
- `step(run, key, status, [attempts])`: a `StepState` with `format: StepState::FORMAT`, the run id, the key, the status, the attempts and every other member `None`. `put_step(run, state)` is `FS.write_step_state(run, &state)`.
- `DIR(run)` is `FS.run_files(&run).dir`; `WF(run)` is the folder above it; `RUN(run)` is `DIR(run)/run.json`; `CONTEXT(run)` is `FS.run_files(&run).context_file`; `COPY(run)` is `DIR(run)/workflow.yaml`; `STATE(run, key)` is `FS.step_files(&run, &key).dir` followed by `/state.json`; `LOG(run, key, n)` is `FS.attempt_files(&run, &key, n).log_file`. The three file names are those of the layout of 110 (its D5), which the targets of 110, 112 and 114 use by name too. Damage is made by hand with `std::fs`; *damaged* means the two bytes of `{` are written over the file.
- `tree()` is `pero_acceptance::tree(TMP)`.

### 2.2 Logs

The entries, as section 7 of the specification of 015 has them:

| Name | Entry |
| --- | --- |
| `e1` | a line at `2026-12-10T03:00:02.500Z`, `out`, text `fetching page 1` |
| `e2` | a line at `2026-12-10T03:00:02.731Z`, `err`, text `warning: slow response` |
| `e3` | a line at `2026-12-10T03:00:03.004Z`, `out`, text `done` |
| `e4` | a line at `2026-12-10T03:00:04.000Z`, `out`, text `fetching page 2` |
| `e5` | a line at `2026-12-10T03:00:04.250Z`, `out`, continued, text ` (retry)` |
| `e6` | a line at `2026-12-10T03:00:05.000Z`, `err`, the empty text |
| `g3` | a note at `2026-12-10T03:00:05.100Z` with `bytes: 86` and `lines: 2` |

`log(gap_at, [entries])` is the bytes of `LogHeader { gap_at }.encode` followed by `LogEntry::encode` of every entry. `put(run, key, n, bytes)` writes the bytes to `LOG(run, key, n)`; the step state of the command is written before, so the folder is there.

| File | Bytes | Entries with their positions | End |
| --- | --- | --- | --- |
| `E1` | `log(None, [e1, e2, e3])` | e1@0, e2@45, e3@97 | 131 |
| `E2` | `log(None, [e1, e2, e3, e4, e5])` | e1@0, e2@45, e3@97, e4@131, e5@176 | 214 |
| `E3` | `log(Some(45), [e1, g3, e4, e5, e6])` | e1@0, g3@45, e4@131, e5@176, e6@214 | 244 |
| `D1` | `pero-log 1\n`, the line of e1, `garbage line\n`, the line of e4 | e1@0, a damaged line at 45, e4@58 | 103 |

An expected answer is written `attempt N [entries] next P`, with `more` false unless the word `more` follows, and `ended` as stated.

### 2.3 The scenes of the file store

- `HISTORY`: `made` in this order: `r(0)`, `r(1)`, `r(2)`, `r(3)` with the status `success`; `r(4)` `running`; `tb(2)` `failed`; `ob(1)` `queued`. The whole list in the order of the run list is `ALL` = `r(4)`, `r(3)`, `tb(2)`, `r(2)`, `ob(1)`, `r(1)`, `r(0)`, and without the space `ops` it is `TEAM` = `r(4)`, `r(3)`, `tb(2)`, `r(2)`, `r(1)`, `r(0)`. The expected summary of a run is `RunSummary::new(&state, &context)` of the two documents that `made` wrote.
- `LOGS`: `RUN` is `r(0)`, made `running` with the step states `step(RUN, FETCH, running, [att(1, true), att(2, true), att(3, false)])` and `step(RUN, HOOK, success, [att(1, true)])`; then `put(RUN, FETCH, 1, E1)`, `put(RUN, FETCH, 2, E3)`, `put(RUN, FETCH, 3, E2)` and `put(RUN, HOOK, 1, E1)`.
- A case that names both scenes builds `LOGS` and then the runs of `HISTORY` except `r(0)`; `r(0)` is then `running`.

### 2.4 The callers

- `Users`: an authenticator of the test. It holds the table 1001 `alice`, 1002 `bob`, 1003 `carol`, 1004 `dave`, a queue of staged errors and the list of its calls. `authenticate` records the caller; when an error is staged it returns that error; otherwise it returns `Identity::new(name, no groups)` for a user id of the table and `AuthenticationError::UnknownUser { uid }` for any other.
- `MAP`: `AccessMap::new` with the administrators `{Subject::user("carol")}` and the spaces `team` (`alice` member, `bob` reader) and `ops` (`bob` reader).
- `ALICE`, `BOB`, `CAROL`, `DAVE` are `Caller::Local` with the user ids 1001 to 1004; `NOBODY` has the user id 1999.
- `Recording`: an authorizer of the test that returns one fixed `Result<Scope, AuthorizationError>` and records every call as `(Identity, Option<SpaceName>, AccessLevel)`.
- `value(store)` is `RunQueries::new(store, Rc::new(Users), Rc::new(MAP))`. A case that stages something keeps its own `Rc` of the part.

### 2.5 The scripted store

`Script`: a type of the test that implements `RunStore`, `HistoryStore` and `LogStore`.

- For each of `list_runs`, `read_log`, `run_state`, `run_context`, `workflow_copy` and `step_states` it holds a queue of staged results. A call takes the first staged result; a call with an empty queue fails the test. `RunPage` and the errors of the store are not `Clone`, so a result is staged as a value and the case builds the expected answer beside it.
- Every call is recorded with its argument: `ListRuns(RunQuery)`, `ReadLog(RunLogRequest)`, `RunState(RunRef)`, `RunContext(RunRef)`, `WorkflowCopy(RunContext)`, `StepStates(RunRef)`.
- Each of the other ten methods of `RunStore` (`create_run`, `write_run_state`, `write_step_state`, `step_state`, `step_result`, `active_runs`, `take_run`, `run_files`, `step_files` and `attempt_files`) fails the test when it is called.
- At the end of every case with a `Script` the case asserts that every queue is empty: what was staged was asked for.
- *The calls are X* means that the recorded list equals X exactly, in order.
- A staged path is a text that starts with `/staged/`, for example `/staged/run.json`. A staged `std::io::Error` is `std::io::Error::other("staged")`.
- A staged `JoinError`, on a runtime: `let handle = tokio::task::spawn_local(std::future::pending::<()>()); handle.abort();` and the error of `handle.await`.

### 2.6 The daemon's log

- The target installs one listener for the `log` facade, once, with `log::set_max_level(LevelFilter::Trace)`. It keeps, for every record, the thread, the level, the target and the text. Only this target's process has it; a second `set_logger` fails the case.
- `heard(f)` runs `f` and returns the records that were written on the thread of the case while it ran, each as `(level, text)`, in order. It asserts that the target of each is `pero_api::queries` or starts with `pero_api::queries::` (section 7). Nothing else writes a record on that thread: `pero-state`, `pero-access`, `pero-workflow` and the stub write none.
- *The records are X* means that the list equals X exactly. *No record* means that the list is empty, at every level.
- `chain(error)`: the `Display` of the error, then for every `source()` in turn `: ` and its `Display` (section 7). A case computes the chain of a staged error before it hands the error to the `Script` or to `Users`.

### 2.7 Every answer

- `ready(future)`: one poll with `Waker::noop()`; a future that is not ready fails the case (G5).
- Every error answer of every case goes through one helper `checked(error)`, which asserts G7 and G8: the code is one of `bad_request`, `unauthenticated`, `forbidden`, `not_found`, `invalid`, `internal`; the message starts with a lower-case letter, does not end with a full stop, has no line break, has at most 512 characters, and holds neither the text of `TMP` nor the text `/staged`. `invalid` is accepted only from `run_log`.
- Two successes are compared as values (`==`) and, where a case says *as JSON*, as `serde_json::Value`.
- *The oracle* of a file-store case is the result of the store method that the test calls itself on `FS` with the argument of L1 or of R1: `FS.list_runs(&query)` or `FS.read_log(&request)`. It is named where a text of a record depends on what the store found.

## 3. General

**1. The surface (A; G1).** State: none. Action and expected: (a) `fn serves<B: Handle<RunListRequest> + Handle<RunShowRequest> + Handle<RunLogRequest>>(_: &B) {}` compiles for a `RunQueries<FileStore, Users, AccessMap>` and for a `RunQueries<Script, Users, Recording>`. (b) `RunQueries::new(Rc::new(()), Rc::new(()), Rc::new(()))` can be built, cloned and formatted, and `format!("{value:?}")` is `RunQueries { .. }`: neither `Clone` nor `Debug` asks anything of the parts. (c) A type of the test that implements `HistoryStore` and nothing else serves `Handle<RunListRequest>`: `fn lists<B: Handle<RunListRequest>>(_: &B) {}` compiles for a value over it. (d) `pero_api::queries::RunQueries` is the path of the type.

**2. Nothing is written and nothing is created (A; G3).** State: both scenes. Action: `tree()`; then by `BOB`: the list without a space, `run_show` of `r(0)`, `run_log` of `FETCH` of `RUN`, `run_show` of `r(9)`, `run_log` of `FETCH` of `RUN` with `attempt: 1, after: 10`; then `tree()`. Expected: the two trees are equal. Second state: a `TMP` without `ROOT`. Action: by `BOB` the list without a space, `run_show` of `r(0)`, `run_log` of `FETCH` of `r(0)`. Expected: the page without runs and without `next`; `not_found` with M1 for `r(0)`, twice; no record; and nothing is at `ROOT` afterwards.

**3. Nothing is kept (A; G2).** State: both scenes, one value `v`. Action and expected, each answer compared with the one before:
- The list of the space `team` by `ALICE`, twice: equal answers. Then `made(r(5), running)`: the next answer starts with `r(5)`. Then `FS.write_run_state(&state(r(5), success))`: the next answer has `r(5)` with the status `success` and its `ended_at`.
- `run_show` of `r(0)`, twice: equal. Then `put_step(RUN, step(RUN, TRANSFORM, waiting, []))`: the next answer is equal, because a waiting step without a state reads the same. Then `put_step(RUN, step(RUN, TRANSFORM, running, [att(1, false)]))`: the next answer has that attempt.
- `run_log` of `FETCH` of `RUN`, twice: equal, `attempt 3 [e1@0, e2@45, e3@97, e4@131, e5@176] next 214`. Then the line of `e6` is appended to `LOG(RUN, FETCH, 3)`: the next answer ends with e6@214 and has `next 244`.
- `v.clone()` and a second `RunQueries::new` over clones of the same three `Rc` give, for the three requests above, the answers that `v` gives.
- After `v` and every clone are dropped, `Rc::strong_count` of the case's own `Rc<FileStore>` is 1.

**4. Only six methods of the store (A; G3, L2, S6, R1).** State: a `Script` with one healthy result staged for each call below. Action: by `ALICE`, the list of `team`; `run_show` of `r(0)`; `run_log` of `FETCH` of `r(0)`. Expected: the calls are `ListRuns(q)`; then `RunState(r(0))`, `RunContext(r(0))`, `WorkflowCopy(c)`, `StepStates(r(0))`, `RunState(r(0))`; then `ReadLog(request)`. No other method was called, which the `Script` holds in every case that uses it.

**5. Ready at the first poll outside a runtime (A; G5).** State: both scenes. Action: through `ready`, by `BOB`, the seven requests of the table. Expected: every future is ready at its first poll, and the answers are these.

| Request | Answer |
| --- | --- |
| the list without a space | the seven summaries of `ALL`, no `next` |
| the list of `team` with `active: true` | `r(4)`, `r(0)`, no `next` |
| `run_show` of `r(0)` | `RunDetail::new(&state(RUN, running), &context(RUN, YAML), &pero_workflow::parse_bytes(YAML), [the two step states of LOGS, sorted by their key])` |
| `run_show` of `r(9)` | `not_found`, `the workflow portal-export of the space team has no run 2026-12-10T03-09-00Z_0000` |
| `run_log` of `FETCH` of `RUN` | `attempt 3 [e1@0, e2@45, e3@97, e4@131, e5@176] next 214`, not ended |
| the same with `attempt: 1, after: 0` | `attempt 1 [e1@0, e2@45, e3@97] next 131`, ended |
| `run_log` of `LOAD` of `RUN` | `not_found`, `the step load of the run 2026-12-10T03-00-00Z_0000 has no state` |

## 4. The caller

**6. `validate` comes first (A; G6, D3).** State: a `Script` with nothing staged, a `Users` and a `Recording` that answers `Ok`. Action, by `NOBODY` and by `ALICE`: a `RunListRequest` with `workflow: billing` and no `space`; a `RunLogRequest` for `FETCH` of `r(0)` with `after: 0` and no `attempt`; the same request with `search: ""` and nothing else. Expected: each answer is the error that `request.validate()` returns, equal in its code, `bad_request`, and in its message; `Users` and `Recording` have no call, the calls of the store are none, and there is no record.

**7. A user id without a user (A; C2).** State: a `Script` with nothing staged. Action: by `NOBODY`, the list without a space, `run_show` of `r(0)`, `run_log` of `FETCH` of `r(0)`. Expected: each is `unauthenticated` with the message `no user has the user id 1999`; no call of the store; no record.

**8. A space that the caller does not see (A; C2, C5).** State: both scenes. Action: by `DAVE`, the three commands in `team`; by `ALICE`, the list of `ops`, `run_show` of `ob(1)` and `run_log` of `FETCH` of `ob(1)`; by `CAROL`, the three commands in the space `nowhere`. Expected: each is `not_found` with `no space <space> is visible to the caller`, also for the run `ob(1)`, which exists: the message is that of the space and never M1. No record. With a `Script` in the place of `FS`, the same nine requests make no call of the store.

**9. Every level may read (A; C1, C2).** State: both scenes. Action: by `BOB` (reader), `ALICE` (member) and `CAROL` (administrator): the list of `team`, `run_show` of `r(0)`, `run_log` of `FETCH` of `RUN`. Expected: the three callers get equal answers for each request, and they are successes. No record.

**10. A `forbidden` of the authorizer is passed on (A; C2).** State: a `Script` with nothing staged, and a `Recording` that answers `Err(AuthorizationError::Forbidden { space: team, level: Reader, needed: Administrator })`. Action: by `ALICE`, the three commands in `team`. Expected: each answer equals `ApiError::from(AccessError::Forbidden { command, space: team, level: Reader, needed: Administrator })` with `command` the name of the command; for `run_show` that is `forbidden` with `run_show needs the level administrator in the space team, and the caller has the level reader`. No call of the store; no record.

**11. A lookup that fails is logged (A; C3, W1).** State: a `Script` with nothing staged; `Users` with a staged error. (a) `AuthenticationError::LookupStopped { uid: 1001, source: None }`, staged once for each of the three commands by `ALICE`. Expected: each answer is `internal` with `the lookup of the user id 1001 did not finish`; the records are one `error`, `<command> could not admit the caller: the lookup of the user id 1001 did not finish`, with `run_list`, `run_show` and `run_log` in turn; no call of the store. (b) On a runtime: `LookupStopped { uid: 1001, source: Some(join) }` with a staged `JoinError`, for `run_show`. Expected: the message of the answer is the same as in (a), without the cause; the one record is `run_show could not admit the caller: ` followed by the chain, which ends with `: ` and the `Display` of the `JoinError`.

**12. One `admit` with the arguments of the request (A; C1).** State: a `Script` with healthy results, a `Users`, and a `Recording` that answers `Ok(Scope::new({team: Reader}))`. Action: by `ALICE`: the list without a space; the list of `team`; `run_show` of `r(0)`; `run_log` of `FETCH` of `r(0)`. Expected after each command: `Users` has exactly one new call, with `ALICE`; `Recording` has exactly one new call, `(Identity::new("alice", no groups), None, Reader)` for the first and `(the same identity, Some(team), Reader)` for the other three.

## 5. `run_list`

**13. The query (A; L1, C4).** State: a `Script` whose `list_runs` answers a page without runs, not cut, with nothing unlisted and nothing foreign; `MAP`, unless a row names a `Recording`. Action and expected: for each row the one recorded call is `ListRuns` with exactly this query.

| Caller | Request | `scope` | `active_only` | `after` | `limit` |
| --- | --- | --- | --- | --- | --- |
| `BOB` | nothing set | `Spaces({ops, team})` | false | none | 50 |
| `CAROL` | nothing set | `Spaces({ops, team})` | false | none | 50 |
| `ALICE` | nothing set | `Spaces({team})` | false | none | 50 |
| `DAVE` | nothing set | `Spaces({})` | false | none | 50 |
| `ALICE`, with a `Recording` that answers the scope `{alpha: Reader, beta: Administrator, gamma: Member}` | nothing set | `Spaces({alpha, beta, gamma})` | false | none | 50 |
| `ALICE` | `space: team` | `Spaces({team})` | false | none | 50 |
| `ALICE` | `space: team, workflow: billing` | `Workflow { team, billing }` | false | none | 50 |
| `ALICE` | `space: team, workflow: gone` | `Workflow { team, gone }` | false | none | 50 |
| `BOB` | `active: true` | `Spaces({ops, team})` | true | none | 50 |
| `BOB` | `active: false` | `Spaces({ops, team})` | false | none | 50 |
| `BOB` | `limit: 1` | `Spaces({ops, team})` | false | none | 1 |
| `BOB` | `limit: 500` | `Spaces({ops, team})` | false | none | 500 |
| `ALICE` | `space: team, after: r(2)` | `Spaces({team})` | false | `r(2)` | 50 |
| `ALICE` | `space: team, after: ob(1)` | `Spaces({team})` | false | `ob(1)`, unchanged | 50 |

**14. One call, also for no space (A; L2).** In every row of case 13 the calls are exactly that one `ListRuns`, the row of `DAVE` included: the empty set is sent to the store and not answered by the value.

**15. The page is sent as it is (A; L3, A8).** State: a `Script`. Action: by `ALICE`, the list of `team`, once for each staged page. Expected: the answer equals the `answer` of the page, built a second time by the case. The pages: (a) two summaries and `next` the second; (b) `cut: true`, no runs, `next: Some(r(2))`; (c) three summaries and `next` the first of them; (d) a summary of a run of the space `ops`, which the scope does not hold; (e) one summary, `next: None`, two unlisted runs and `foreign` with the count 4.

**16. The spaces of the caller (A; C4, L1, L3).** State: `HISTORY`. Action: the list without a space by `BOB`, `CAROL`, `ALICE`, `DAVE`. Expected: `BOB` and `CAROL` get the seven summaries of `ALL` in that order and no `next`; `ALICE` the six of `TEAM`; `DAVE` the page without runs and without `next`. No record.

**17. A walk (A; L1, L3).** State: `HISTORY`. Action: by `BOB`, `limit: 3`, each page asked with `after` the `next` of the one before. Expected: `r(4)`, `r(3)`, `tb(2)` with `next` `tb(2)`; then `r(2)`, `ob(1)`, `r(1)` with `next` `r(1)`; then `r(0)` without `next`. With `limit: 7` and no `after`: the seven of `ALL` and no `next`. No record.

**18. The filters (A; L1).** State: `HISTORY`. Action and expected: `active: true` by `BOB` gives `r(4)`, `ob(1)`; `space: team, workflow: billing` by `ALICE` gives `tb(2)`; `space: team, workflow: gone` gives no runs; `space: team, after: r(2)` gives `r(1)`, `r(0)`; `space: team, after: tb(2)` gives `r(2)`, `r(1)`, `r(0)`. None has a `next`. No record.

**19. A run that cannot be listed is left out and logged (A; L6, L4, W3).** State: `HISTORY`, then `RUN(r(3))` damaged. Action: by `ALICE`, the list of `team`. Expected: a success with `r(4)`, `tb(2)`, `r(2)`, `r(1)`, `r(0)` and no `next`. The oracle has one element in `unlisted`, for `r(3)`. The records are one `warn`: `run_list left out runs that cannot be listed: 1, the first is <AT(r(3))>: <chain>` with the chain of that element's error, which names `RUN(r(3))`. The answer holds nothing of it.

**20. The count and the first of the unlisted (A; W3).** State: a `Script` with a page that has no runs, is not cut, and whose `unlisted` is, in this order: `r(3)` with `UnlistedRunError::Storage(StorageError::Read { path: "/staged/run.json", source: staged })`; `r(1)` with `NoRunState { path: "/staged/1/run.json" }`; `r(0)` with `NoRunContext { path: "/staged/0/context.json" }`. Action: by `ALICE`, the list of `team`. Expected: the records are one `warn`: `run_list left out runs that cannot be listed: 3, the first is 2026-12-10T03-03-00Z_0000 of the workflow portal-export of the space team: cannot read the file /staged/run.json: staged`.

**21. Entries that are no part of the layout (A; L4, W4).** (a) State: a `Script` with a clean page and `foreign: ForeignEntries { count: 5, first: Some("/staged/runs/team/portal-export/notes.txt") }`. Expected: the records are one `warn`: `run_list met entries that are no part of the layout: 5, the first is /staged/runs/team/portal-export/notes.txt`. (b) State: `HISTORY` and a file `notes.txt` in `WF(r(0))`. Action: by `ALICE`, `space: team, workflow: portal-export`. Expected: `r(4)`, `r(3)`, `r(2)`, `r(1)`, `r(0)`, no `next`; the records are one `warn` with the count 1 and the path `WF(r(0))/notes.txt`.

**22. A cut page, and the order of the three records (A; L3, L4, W5, W11).** (a) State: a `Script` with a page `cut: true`, no runs, `next: Some(r(2))`, nothing else. Expected: the answer is sent; the records are one `info`: `run_list ended a page at its bound, at 2026-12-10T03-02-00Z_0000 of the workflow portal-export of the space team`. (b) The same with `next: None`: the one record is `run_list ended a page at its bound`. (c) The page of (a) with the `unlisted` of case 20 and the `foreign` of case 21 (a): the records are exactly three, in this order: the `warn` of case 20, the `warn` of case 21 (a), the `info` of (a). (d) State: `r(0)`, `r(1)`, `r(2)` made `success`, and 40 empty folders made by hand at `DIR(r(10))` to `DIR(r(49))`. Action: by `ALICE`, `space: team, workflow: portal-export, limit: 2`. Expected: the oracle is cut; the answer has no runs and `next` `r(15)`; the records are two: a `warn`, `run_list left out runs that cannot be listed: 35, the first is <AT(r(49))>: the run has no run state: nothing is at <RUN(r(49))>`, and an `info`, `run_list ended a page at its bound, at <AT(r(15))>`. Then the same request with `after: r(15)`: the answer is `r(2)`, `r(1)` with `next` `r(1)`; the oracle is not cut; the records are one `warn` with the count 5 and the first `AT(r(14))`, and no `info`. Then with `after: r(1)`: the answer is `r(0)` without `next`, and no record.

**23. The list cannot be read (A; L5, W2).** State: a `Script`, one staged error for each row. Action: by `BOB`, the list without a space. Expected for each: `internal` with `the run list could not be read`, and the records are one `error`, `run_list failed: <chain>`:

| Staged `ListRunsError` | The text after `run_list failed: ` |
| --- | --- |
| `NotAFolder { path: "/staged/runs" }` | `the entry /staged/runs is not a folder` |
| `Storage(StorageError::ListFolder { path: "/staged/runs/team", source: staged })` | `cannot list the folder /staged/runs/team: staged` |
| `Worker { source: join }`, on a runtime | `the listing of the runs did not finish: ` and the `Display` of the `JoinError` |

And over the file store: `ROOT` is made as a folder and a file is written at `ROOT/runs`. Expected: `internal` with the same message, and one `error` record, `run_list failed: the entry <ROOT>/runs is not a folder`.

**24. A healthy page writes no record (A; L4, W10).** Every request of cases 16, 17 and 18 is made inside `heard`, and no record is written at any level.

## 6. `run_show`

**25. The view of a run (A; S4).** State: `made(r(1), failed, YAML, [hooked, reused, transform])` with `reused` = `step(r(1), FETCH, success, [])` whose `reused_from` is the run id of `r(0)`; `transform` = `step(r(1), TRANSFORM, failed, [a])` where `a` is `att(1, true)` with a `log_stop` of the author's choice; `hooked` = `step(r(1), HOOK, success, [att(2, true)])`. No workflow was ever accepted in this store: only `create_run` was called. Action: by `ALICE`, `run_show` of `r(1)`. Expected: the answer equals `RunDetail::new(&state(r(1), failed), &context(r(1), YAML), &pero_workflow::parse_bytes(YAML), [reused, transform, hooked])`, the step states sorted by their key. Its steps are `fetch`, `transform`, `load`, `on_failure.0`, in that order: `fetch` with `reused_from` and no attempts; `transform` with its attempt and the `log_stop`; `load` with the status `waiting`, no attempts and `needs` `transform`, though it has no state; `on_failure.0` with its attempt. `run.workflow_version` is 7. No record.

**26. No such run (A; S1).** (a) State: `HISTORY`. Action: by `ALICE`, `run_show` of `r(9)` and of `rr("team", "gone", 0)`. Expected: `not_found` with `the workflow portal-export of the space team has no run 2026-12-10T03-09-00Z_0000` and with `the workflow gone of the space team has no run 2026-12-10T03-00-00Z_0000`; no record. (b) State: a `Script` whose `run_state` answers `Ok(None)`. Expected: `not_found` with M1; the calls are `RunState(r(0))` alone; no record.

**27. The reads, in order (A; S2, S6, C5).** State: a `Script`: `run_state` answers `state(r(0), success)` twice; `run_context` answers `context(r(0), YAML)` with `workflow_version: 41`; `workflow_copy` answers the bytes of `YAML`; `step_states` answers one state. Action: by `ALICE`, `run_show` of `r(0)`. Expected: the calls are `RunState(r(0))`, `RunContext(r(0))`, `WorkflowCopy(c)` with `c` equal to the context that was answered (its version is 41), `StepStates(r(0))`, `RunState(r(0))`. The answer is `RunDetail::new` of the first state, that context, the parsed `YAML` and that one state.

**28. A run that is removed while it is read (A; S3).** State: a `Script`; in every row the first `run_state` answers a state and the last one `Ok(None)`. Action: by `ALICE`, `run_show` of `r(0)`. Expected for each row: `not_found` with M1 for `r(0)`, and no record.

| Staged between the two | The calls |
| --- | --- |
| a context, the bytes of `YAML`, one step state | `RunState`, `RunContext`, `WorkflowCopy`, `StepStates`, `RunState` |
| `run_context`: `Ok(None)` | `RunState`, `RunContext`, `RunState` |
| a context; `workflow_copy`: `Err(CopyMissing { path: "/staged/workflow.yaml" })` | `RunState`, `RunContext`, `WorkflowCopy`, `RunState` |
| a context, the bytes; `step_states`: `Err(Storage(ListFolder { path: "/staged/steps", source: staged }))` | `RunState`, `RunContext`, `WorkflowCopy`, `StepStates`, `RunState` |

**29. A run that is there and cannot be read (A; S5, W6).** State: a `Script`; in every row both `run_state` calls answer `state(r(0), success)`. Action: by `ALICE`, `run_show` of `r(0)`. Expected for each row: `internal` with `the run 2026-12-10T03-00-00Z_0000 of the workflow portal-export of the space team could not be read`; the records are one `error`, `run_show of the run <AT(r(0))> failed: <what>`; and the later reads of S2 are not called.

| Staged | `<what>` |
| --- | --- |
| `run_context`: `Ok(None)` | `the run has a run state and no run context` |
| `run_context`: `Err(Misplaced { path: "/staged/context.json", kind: "run context" })` | `the run context in the file /staged/context.json belongs to another place` |
| `workflow_copy`: `Err(CopyMissing { path: "/staged/workflow.yaml" })` | `the workflow copy /staged/workflow.yaml is missing` |
| `workflow_copy`: `Ok(b"steps: [")` | `the workflow copy cannot be read as a workflow: ` and the chain of the error that `pero_workflow::parse_bytes(b"steps: [")` returns |
| `step_states`: `Err(Storage(Read { path: "/staged/steps/fetch/state.json", source: staged }))` | `cannot read the file /staged/steps/fetch/state.json: staged` |

**30. The same over files (A; S1, S5, W6, G7).** State: `FS`; one run for each row. Action: by `ALICE`, `run_show` of the run. Expected for each row: `internal` with M2 for that run; the records are one `error` that starts with `run_show of the run <AT(run)> failed: ` and holds what the row names; the message holds no path.

| Run | Damage, after `made` | The record holds |
| --- | --- | --- |
| `r(2)`, `success` | `CONTEXT(r(2))` damaged | the path `CONTEXT(r(2))` |
| `r(2)` again | `CONTEXT(r(2))` removed | it ends with `the run has a run state and no run context` |
| `r(3)`, `success` | `COPY(r(3))` replaced by `other bytes\n` | the path `COPY(r(3))` |
| `r(3)` again | `COPY(r(3))` removed | it ends with `the workflow copy <COPY(r(3))> is missing` |
| `r(4)`, `success`, made with the workflow bytes `steps: [` | none: the copy has the hash of its context | `the workflow copy cannot be read as a workflow: ` |
| `r(5)`, `running`, with `step(r(5), FETCH, running, [att(1, false)])` | `STATE(r(5), FETCH)` damaged | the path `STATE(r(5), FETCH)` |
| `r(6)`, `success` | `RUN(r(6))` damaged | the path `RUN(r(6))` |

**31. The first read fails (A; S1, W6).** State: a `Script` whose `run_state` answers `Err(Misplaced { path: "/staged/run.json", kind: "run state" })`. Expected: `internal` with M2; the calls are `RunState(r(0))` alone; the records are one `error`: `run_show of the run <AT(r(0))> failed: the run state in the file /staged/run.json belongs to another place`.

**32. The second read fails (A; S3, W6).** State: a `Script`. (a) The four reads are healthy and the second `run_state` answers `Err(Storage(Read { path: "/staged/run.json", source: staged }))`. Expected: `internal` with M2; one `error` record with `<what>` `cannot read the file /staged/run.json: staged`. (b) `workflow_copy` answers `Err(CopyMissing { .. })` and the second `run_state` answers the same `Storage` error. Expected: `internal` with M2 and exactly one record, the one of (a): the record names the error of the second read.

**33. A run that is not finished, and a view without any step state (A; S4).** State: `made(r(4), running)` without step states. Action: by `BOB`, `run_show` of `r(4)`. Expected: the answer equals `RunDetail::new` of the documents and an empty list of step states; its steps are `fetch`, `transform`, `load`, each `waiting` and without attempts, and no entry of the hook; `run.status` is `running` and `run.ended_at` is absent. No record.

## 7. `run_log`

**34. The request as it came, one call, the answer unchanged (A; R1, R5.6, R6, C5, A8).** State: a `Script` whose `read_log` answers a clean `LogRead` (`cut: false`, no damaged lines). Action: by `ALICE`. (a) The request for `FETCH` of `r(0)` with nothing else set; the staged answer is `attempt 3 [e1@0, e2@45] next 97`, not ended. (b) The request for `HOOK` of `r(0)` with `attempt: 2, after: 45, search: "page", limit: 7, max_bytes: 120`; the staged answer is `attempt 9 [e4@131, e1@140] next 200 more`, ended: another attempt than the one asked for and entries out of order. Expected: the calls are one `ReadLog` whose request equals the request of the caller in every member; the answer equals the staged answer in every member; no record.

**35. The end of a log, a search and the attempts (A; R1, R5.6).** State: `LOGS`. Action: by `ALICE`, for `RUN`. Expected: each answer equals the `answer` of the oracle, and is:

| Request | Answer |
| --- | --- |
| `FETCH` | `attempt 3 [e1@0, e2@45, e3@97, e4@131, e5@176] next 214`, not ended |
| `FETCH`, `attempt: 1` | `attempt 1 [e1@0, e2@45, e3@97] next 131`, ended |
| `FETCH`, `attempt: 2` | `attempt 2 [e1@0, g3@45, e4@131, e5@176, e6@214] next 244`, ended |
| `FETCH`, `limit: 2` | `attempt 3 [e4@131, e5@176] next 214`, not ended |
| `FETCH`, `search: "page"` | `attempt 3 [e1@0, e4@131] next 214`, not ended |
| `FETCH`, `search: "page", limit: 1` | `attempt 3 [e4@131] next 214`, not ended |
| `FETCH`, `max_bytes: 1` | `attempt 3 [e5@176] next 214`, not ended |
| `HOOK` | `attempt 1 [e1@0, e2@45, e3@97] next 131`, ended |

No record.

**36. Following a log (A; R5.6, G5).** State: `LOGS`. Action: by `ALICE`, `FETCH` of `RUN`, `attempt: 3, limit: 2`, each request with `after` the `next` of the answer before, starting with `after: 0`. Expected: `[e1@0, e2@45] next 97 more`; `[e3@97, e4@131] next 176 more`; `[e5@176] next 214`; `[] next 214`, not ended. Then the line of `e6` is appended to `LOG(RUN, FETCH, 3)`, and `after: 214` gives `[e6@214] next 244`, not ended. Then `put_step(RUN, step(RUN, FETCH, success, [att(1, true), att(2, true), att(3, true)]))`, and `after: 244` gives `[] next 244`, ended. For the attempt 2, which has a note: `after: 0` gives the five entries of `E3`, `after: 45` gives `[g3@45, e4@131, e5@176, e6@214] next 244`, `after: 131` gives `[e4@131, e5@176, e6@214] next 244`, each ended. No call waits and no record is written.

**37. What is not found and what is invalid (A; R2, R3, M1, M4 to M8).** State: a `Script`. Action: by `ALICE`, a request for `FETCH` of `r(0)` unless the row says otherwise. Expected: the code and the message of the row, no record, and the calls of the row. `ID` is `2026-12-10T03-00-00Z_0000`.

| Staged `read_log` error | Staged `run_state` | Request | Answer | Calls |
| --- | --- | --- | --- | --- |
| `NoStepState { path: "/staged/state.json" }` | `Ok(None)` | | `not_found`, `the workflow portal-export of the space team has no run ID` | `ReadLog`, `RunState(r(0))` |
| the same | `Ok(Some(state(r(0), running)))` | | `not_found`, `the step fetch of the run ID has no state` | `ReadLog`, `RunState(r(0))` |
| the same | `Err(Misplaced { path: "/staged/run.json", kind: "run state" })` | | `not_found`, `the step fetch of the run ID has no state` | `ReadLog`, `RunState(r(0))` |
| the same | `Ok(Some(..))` | for `HOOK` | `not_found`, `the step on_failure.0 of the run ID has no state` | `ReadLog`, `RunState(r(0))` |
| `NoAttempt { run: r(0), step: FETCH, attempt: Some(4) }` | none | `attempt: 4` | `not_found`, `the step fetch of the run ID has no attempt 4` | `ReadLog` |
| `NoAttempt { .., attempt: None }` | none | | `not_found`, `the step fetch of the run ID has no attempt` | `ReadLog` |
| `NoLog { path: "/staged/attempt-2.log" }` | none | `attempt: 2` | `not_found`, `the attempt 2 of the step fetch of the run ID has ended and has no log` | `ReadLog` |
| the same | none | | `not_found`, `the latest attempt of the step fetch of the run ID has ended and has no log` | `ReadLog` |
| `NotAPosition { path: "/staged/attempt-1.log", after: 10 }` | none | `attempt: 1, after: 10` | `invalid`, `10 is not a position of the log of the attempt 1 of the step fetch of the run ID` | `ReadLog` |

**38. The same over files (A; R2, R3, R4).** State: `LOGS`, and then: `put_step(RUN, reused)` with `reused` = `step(RUN, TRANSFORM, success, [])` whose `reused_from` is the run id of `r(7)`; `put_step(RUN, step(RUN, LOAD, failed, [att(1, true), att(2, false)]))` with no log file for either attempt. Action: by `ALICE`. Expected, with `ID` as above, and no record in any row:

| Request | Answer |
| --- | --- |
| `FETCH` of `r(9)` | `not_found`, `the workflow portal-export of the space team has no run 2026-12-10T03-09-00Z_0000` |
| `StepKey::Entry { list: OnSuccess, index: 1 }` of `RUN` | `not_found`, `the step on_success.1 of the run ID has no state` |
| `FETCH`, `attempt: 4` | `not_found`, `the step fetch of the run ID has no attempt 4` |
| `FETCH`, `attempt: 0` | `not_found`, `the step fetch of the run ID has no attempt 0` |
| `TRANSFORM` (it reuses an earlier run) | `not_found`, `the step transform of the run ID has no attempt` |
| `TRANSFORM`, `attempt: 1` | `not_found`, `the step transform of the run ID has no attempt 1` |
| `LOAD`, `attempt: 1` (ended, no log) | `not_found`, `the attempt 1 of the step load of the run ID has ended and has no log` |
| `LOAD`, `attempt: 1, after: 0`, and `after: 999` | the same `not_found`, whatever `after` is |
| `LOAD` (the latest attempt runs and has no log yet) | a success: `attempt 2 [] next 0`, not ended |
| `LOAD`, `attempt: 2, after: 0` | the same success |
| `LOAD`, `attempt: 2, after: 5` | `invalid`, `5 is not a position of the log of the attempt 2 of the step load of the run ID` |
| `FETCH`, `attempt: 1, after: 10` | `invalid`, `10 is not a position of the log of the attempt 1 of the step fetch of the run ID` |
| `FETCH`, `attempt: 1, after: 131` (the end) | a success: `attempt 1 [] next 131`, ended |
| `FETCH`, `attempt: 1, after: 132`, and `after: 1000` | `invalid`, `132 is not a position …` and `1000 is not a position …` |

Then `put_step(RUN, step(RUN, LOAD, failed, [att(1, true)]))`, and `LOAD` without an attempt is `not_found` with `the latest attempt of the step load of the run ID has ended and has no log`.

**39. A log that cannot be read (A; R2, R4, W7).** Expected in every row: `internal` with `the log of the step fetch of the run 2026-12-10T03-00-00Z_0000 could not be read`; the records are one `error`, `run_log of the step fetch of the run <AT(r(0))> failed: <chain>`; `run_state` is not called.

(a) State: a `Script`. Action: by `ALICE`, `FETCH` of `r(0)`, `attempt: 1`.

| Staged `ReadLogError` | `<chain>` |
| --- | --- |
| `NotAFile { path: "/staged/attempt-1.log" }` | `the entry /staged/attempt-1.log is not a regular file` |
| `NotALog { path: "/staged/attempt-1.log" }` | `the file /staged/attempt-1.log does not begin with the header of a step log` |
| `NoNote { path: "/staged/attempt-1.log", at: 45 }` | `the step log /staged/attempt-1.log has no note at the position 45 that its header names` |
| `NoLineEnd { path: "/staged/attempt-1.log" }` | `the step log /staged/attempt-1.log has 67108864 bytes without a line feed` |
| `State(ReadStateError::Misplaced { path: "/staged/state.json", kind: "step state" })` | `the step state in the file /staged/state.json belongs to another place` |
| `Storage(StorageError::Read { path: "/staged/attempt-1.log", source: staged })` | `cannot read the file /staged/attempt-1.log: staged` |
| `Worker { source: join }`, on a runtime | `the reading of the step log did not finish: ` and the `Display` of the `JoinError` |

(b) State: `LOGS`; the file `LOG(RUN, FETCH, 1)` is replaced for each row. Action: by `ALICE`, `FETCH` of `RUN`, `attempt: 1`. The record starts with `run_log of the step fetch of the run <AT(RUN)> failed: ` and holds what the row names.

| The file | The record holds |
| --- | --- |
| the bytes `not a log\n` | `does not begin with the header of a step log`, and the path |
| the bytes `pero-log 2\n` | `has a format that this version of Pero does not read`, and the path |
| `log(Some(45), [e1, e2, e3])`: the header names a note and none is there | `has no note at the position 45 that its header names` |
| a folder in the place of the file | `is not a regular file` |
| `E1` again, and `STATE(RUN, FETCH)` damaged | the path `STATE(RUN, FETCH)` |

**40. A cut read that goes on from a position is sent (A; R5.2, R5.6, W9; 158, code review 1, P3-1).** State: a `Script`. Action: by `ALICE`, `FETCH` of `r(0)`, `attempt: 1, after: 0`. (a) Staged: `LogRead { answer: attempt 1 [e1@0] next 45 more, ended; cut: true; no damaged lines }`. (b) Staged: `answer: attempt 1 [] next 500 more, ended; cut: true`. Expected in both: the answer equals the staged answer, `ended` is true and `more` is true; the records are one `warn`: `run_log stopped at its bound in the log of the attempt 1 of the step fetch of the run <AT(r(0))>`.

**41. A cut read from the end (A; R5.5, M10, W7, W9).** State: a `Script`. Action: by `ALICE`, `FETCH` of `r(0)` without `after`; every staged read has `cut: true`, no damaged lines, and the answer `attempt 7`, not ended. `W9` is the `warn` `run_log stopped at its bound in the log of the attempt 7 of the step fetch of the run <AT(r(0))>`, and `W7` is the `error` `run_log of the step fetch of the run <AT(r(0))> failed: the log is too large to be read from its end`.

| Request | Entries in the staged answer | Expected |
| --- | --- | --- |
| `limit: 3` | 3 | the answer, unchanged; the records are `W9` |
| `limit: 3` | 2 | `internal`, `the log of the attempt 7 of the step fetch of the run 2026-12-10T03-00-00Z_0000 is too large to be read from its end`; the records are `W9`, `W7` in this order |
| `limit: 3` | 0 | the same `internal`; `W9`, `W7` |
| `limit: 3` | 4 | the same `internal`; `W9`, `W7` |
| no `limit` | 200 | the answer, unchanged; `W9` |
| no `limit` | 199 | the same `internal`; `W9`, `W7` |
| `search: "page", limit: 3` | 1 | the same `internal`; `W9`, `W7` |

An entry of a staged answer is `e1` at the position 45 times its index. In every row the calls are one `ReadLog`: nothing is read a second time (R6).

**42. The largest number (A; R5.3, W7).** State: a `Script`; every staged read is clean (`cut: false`). Action: by `ALICE`, `FETCH` of `r(0)`. `W7` is the `error` `run_log of the step fetch of the run <AT(r(0))> failed: a position of the answer is the largest number`.

| Request | Staged answer | Expected |
| --- | --- | --- |
| nothing set | `[] next 18446744073709551615` | `internal` with M9; the records are `W7` |
| nothing set | `[e1@18446744073709551615] next 0` | the same |
| `attempt: 1, after: 5` | `[] next 18446744073709551615 more` | the same: this check comes before the one of case 43 |
| nothing set | `[e1@18446744073709551614] next 18446744073709551614` | the answer, unchanged; no record |

M9 is `the log of the step fetch of the run 2026-12-10T03-00-00Z_0000 could not be read`.

**43. An answer that does not go on (A; R5.4, W7).** State: a `Script`; every staged read is clean. Action: by `ALICE`, `FETCH` of `r(0)`, `attempt: 1, after: 100` unless the row says otherwise.

| Staged answer | Expected |
| --- | --- |
| `[] next 99` | `internal` with M9; one `error`: `run_log of the step fetch of the run <AT(r(0))> failed: the answer for the position 100 goes on at the position 99` |
| `[] next 100 more` | `internal` with M9; one `error` that ends with `the answer for the position 100 goes on at the position 100` |
| `[] next 100`, not `more` | the answer, unchanged; no record: the end of a log that is followed |
| `[e1@100] next 145 more` | the answer, unchanged; no record |
| without `after` in the request: `[] next 0 more` | the answer, unchanged; no record |

**44. An attempt that a signal ended (A; R5.6; 158, code review 1, P3-1).** State: `LOGS`, then `put_step(RUN, step(RUN, TRANSFORM, failed, [k]))` where `k` is `att(1, true)` with `exit_code: None` and `signal: Some(15)`, and `put(RUN, TRANSFORM, 1, E1)`. Action: by `ALICE`. Expected: `TRANSFORM` gives `attempt 1 [e1@0, e2@45, e3@97] next 131`, ended; `TRANSFORM` with `attempt: 1, after: 131` gives `attempt 1 [] next 131`, ended. `FETCH`, whose attempt 3 has no `ended_at`, is not ended (case 35).

**45. One attempt number twice (A; R5.6; 158, code review 1, P3-3).** State: `LOGS`, then `put_step(RUN, step(RUN, LOAD, running, [att(1, true), att(1, false)]))` and `put(RUN, LOAD, 1, E1)`. Action: by `ALICE`, `LOAD` without an attempt and with `attempt: 1`. Expected: both give `attempt 1 [e1@0, e2@45, e3@97] next 131`, not ended: the last of the attempts with the number decides. Then `put_step(RUN, step(RUN, LOAD, running, [att(1, false), att(1, true)]))`: both requests give the same entries, ended. Each answer equals the `answer` of the oracle.

**46. Damaged lines (A; R5.1, W8, W11).** (a) State: a `Script` whose read has the answer `attempt 2 [e1@0] next 45`, `cut: false` and `damaged: DamagedLines { count: 3, first: Some(45) }`. Action: by `ALICE`, `FETCH` of `r(0)`. Expected: the answer, unchanged; the records are one `warn`: `the log of the attempt 2 of the step fetch of the run <AT(r(0))> has damaged lines: 3, the first is at the position 45`. (b) The same with `count: 2, first: None`: the one record ends with `has damaged lines: 2`. (c) The read of (a) with `cut: true` and the request `attempt: 2, after: 0`, the answer `[e1@0] next 45 more`: the records are the `warn` of (a) and then the `warn` of case 40 for the attempt 2. (d) State: `LOGS` with `put(RUN, FETCH, 1, D1)`. Action: `FETCH`, `attempt: 1`. Expected: `attempt 1 [e1@0, e4@58] next 103`, ended; the records are one `warn` with `has damaged lines: 1, the first is at the position 45` for the attempt 1 and `AT(RUN)`.

**47. The search text is in no record and no message (A; R8, W12).** The text is `tok-3f9a-needle`. State: a `Script`. Action: by `ALICE`, a request with `search` set to the text, for each of: the seven staged errors of case 39 (a); the second row of case 41; the first row of case 42; the first two rows of case 43, with `attempt: 1, after: 100`; cases 46 (a) and 46 (c); the rows of case 37. Expected: the code, the message and the records are those of the named case, and neither a message nor the text of a record holds `tok-3f9a-needle`. Over `LOGS`: the rows of case 38 with `search` set to the text give the same codes, and no message holds it.

**48. The limits, the size of the JSON and the text of a line (A; R7, section 9).** (a) State: `LOGS`, and `put(RUN, HOOK, 1, MANY)` where `MANY` is `log(None, [m(0) … m(1499)])` and `m(n)` is a line at `2026-12-10T03:00:00.000Z`, `out`, with the text `n` followed by the number in four digits: 35 bytes each. Action: by `ALICE`, `HOOK` of `RUN`. Expected: without a limit, the 200 entries `m(1300)` to `m(1499)` at the positions 35 times the number, `next 52500`; with `limit: 1000`, the entries `m(500)` to `m(1499)`; with `max_bytes: 1`, the one entry `m(1499)`; with `attempt: 1, after: 0, limit: 1000`, the entries `m(0)` to `m(999)`, `next 35000 more`. For each answer the JSON has at most `6 × bytes + 128` bytes, with `bytes` the sum of `log_entry_bytes` of its entries. (b) State: `put(RUN, HOOK, 1, log(None, [odd]))` where `odd` is a line at `2026-12-10T03:00:07.000Z`, `out`, with the text `token=*** "quoted" back\slash`, a tab, `tab é` and the character U+1F600. Expected: the one entry of the answer equals `odd`, its text byte for byte, at the position 0; `next` is the length of its line.

## 8. The stub and the value answer alike

The scene of these cases, `TWIN`, is given to a `Stub` as a `Seed` and to `FS` as files. The workflow texts are `YD` = `"format: 1\nname: portal-export\nsteps:\n  - id: fetch\n    run: echo hi\n    timeout: 1m\n  - id: load\n    run: echo load\n    timeout: 1m\n    needs: [fetch]\n"` and `YDB` = `"format: 1\nname: billing\nsteps:\n  - id: fetch\n    run: echo hi\n    timeout: 1m\n"`. The interval of every run is `2026-12-09T03:00:00Z` to `2026-12-10T03:00:00Z`.

- Twelve runs of `team`/`portal-export` with the run ids `2026-12-10T03-<mm>-00Z_k7f2`, `mm` from `00` to `11`: `RunSeed::new(&run, 3, YD, RunStatus::Success, interval).ended_at(2026-12-10T04:00:02Z).manual("alice").var("REGION", "eu")` with the step `StepSeed::new(fetch, StepStatus::Success)` and two attempts. Attempt 1: `AttemptSeed::new(1, start).ended_at(2026-12-10T04:00:00Z).signal(15)` with 40 lines `first <n>` (`n` from 0 to 39), `out`, at the start of the run. Attempt 2: `AttemptSeed::new(2, start).ended_at(2026-12-10T04:00:01Z).exit_code(0)` with 40 lines `row <n> of page <n mod 7>`, `err` when `n` is a multiple of 3 and `out` otherwise, and then one continued line ` (tail)`, `out`.
- One run `2026-12-10T05-00-00Z_aaaa` of `team`/`portal-export`, `Running`, with the step `fetch`, `Running`, and the attempt `AttemptSeed::new(1, start)` with the line `starting` at `2026-12-10T05:00:01Z`, the note `gap(2026-12-10T05:00:02Z, 86, 2)` and the line `still here` at `2026-12-10T05:00:03Z`.
- `2026-12-10T03-05-00Z_0001` of `team`/`billing`: `RunSeed::new(&run, 1, YDB, RunStatus::Failed, interval).ended_at(2026-12-10T03:06:00Z)`. `2026-12-10T03-05-00Z_0000` of `ops`/`billing`: `RunSeed::new(&run, 1, YDB, RunStatus::Queued, interval)`.
- The seed: `Seed::new()` with the users 1001 `alice`, 1002 `bob`, 1003 `carol`, 1004 `dave`, the administrator `carol`, the spaces `team` and `ops` (`ManagedBy::Api`), the grants of `MAP`, and the fifteen runs. The stub: `Stub::new(seed, Arc::new(ManualClock at 2026-12-25T03:00:00.000Z))`.
- The files: for each `RunSeed`, `FS.create_run(&NewRun { state, context: seed.context(), workflow: seed.yaml() bytes, steps: seed.step_states() })`, where `state` is `seed.state()` with the status `running` and no `ended_at` when the seed is finished; then, for each attempt, the file `LOG(run, key, number)` with `log(gap_at, entries)` of `AttemptSeed::log()`, where `gap_at` is the number of bytes of the lines before the note when the log has a note and `None` otherwise; then `FS.write_run_state(seed.state())` when the first state differed.
- The value is `value(FS)`; the callers are `ALICE`, `BOB`, `CAROL`, `DAVE` and `NOBODY`.
- *Alike* means: two successes that are equal as JSON, whole; or two errors with the same code. A success beside an error fails the case. The messages of two errors are not compared (specification, 11.4).
- The grids keep to the bounds of 11.4 of the specification. A changed grid is a change of this file.

**49. The lists are alike (A; L1 to L3, C2, C4, 11.4).** Action: for each of the five callers, every request of: `space` one of none, `team`, `ops`, `nowhere`; `workflow` one of none, `portal-export`, `billing`, `gone`, and only none without a space; `active` one of none, true, false; `limit` one of none, 1, 5, 500; `after` one of none and `2026-12-10T03-07-00Z_k7f2` of `team`/`portal-export`. That is 312 requests for a caller. Expected: every pair is alike.

**50. The views are alike (A; S1, S4, C2, 11.4).** Action: for each of the five callers, `run_show` of: `2026-12-10T03-07-00Z_k7f2` and `2026-12-10T05-00-00Z_aaaa` of `team`/`portal-export`; `2026-12-10T09-00-00Z_zzzz` of `team`/`portal-export`, which does not exist; the run of `team`/`billing`; the run of `ops`/`billing`; and `2026-12-10T03-05-00Z_0000` of `nowhere`/`billing`. Expected: every pair is alike.

**51. The logs are alike (A; R1 to R5, C2, 11.4).** Action: for each of the five callers, every request of: the first five runs of case 50; `step` one of `fetch`, `load`, `on_failure.0`; `attempt` one of none, 0, 1, 2, 3; `after` one of none, 0, 34, 35, 1000000, and only none without an attempt; `search` one of none, `page 3`, `nothing has this`; `limit` one of none, 1, 7; `max_bytes` one of none, 1, 120; leaving out every request that has `after`, `search` and `limit` together. That is 5 625 requests for a caller; with cases 49 and 50 the three grids have 29 715 requests, and the case asserts its own count. Expected: every pair is alike.

**52. Two walks are alike (A; R5.6, 11.4).** Action: by `BOB`, for the attempts 1 and 2 of `fetch` of `2026-12-10T03-07-00Z_k7f2` and the attempt 1 of `fetch` of the running run: requests with `limit: 7` and `after` starting at 0 and then the `next` of the answer before, until an answer has `more` false, sent to the stub and to the value. Expected: the two sequences of answers are equal as JSON, answer by answer, and the entries of a sequence, joined, are the entries of `AttemptSeed::log()` of that attempt.

## 9. Records, messages and the runtime

**53. The order of the records of one read (A; W11).** State: a `Script` whose read has `damaged: { count: 1, first: Some(45) }`, `cut: true`, and the answer `attempt 1 [] next 18446744073709551615`. Action: by `ALICE`, `FETCH` of `r(0)`. Expected: `internal` with M9, and the records are exactly three, in this order: the `warn` of W8, the `warn` of W9, the `error` of W7 that ends with `a position of the answer is the largest number`.

**54. An everyday answer writes no record (A; W10).** State: both scenes, and the two step states that case 38 adds. Action, inside one `heard`, by `BOB` where the named case does not fix the caller: the list without a space and the list of `team` (successes); `run_show` of `r(0)` (a success) and of `r(9)` (`not_found`); the eight requests of case 35 (successes); the three requests of case 6 by `ALICE` (`bad_request`); the three of case 7 (`unauthenticated`); the nine of case 8 (`not_found` for the space); and every row of the table of case 38 (`not_found`, `invalid` and three successes). Expected: the codes named here and in case 38, and no record, at any level.

**55. The form of a message with the longest names (A; G7, section 6).** State: a `Script`; the space and the workflow have 64 characters each (`s` and `w` repeated), the step id has 64 characters (`x` repeated), the run id is `2026-12-10T03-00-00Z_0000`. Action: by a caller whom a `Recording` admits: `run_show` with `run_state` staged `Ok(None)` (M1) and staged as an error (M2); `run_log` with the staged errors `NoStepState` and a run state (M4), `NoAttempt` with `Some(4294967295)` (M5), `NoLog` (M7) and `NotAPosition` with `after: 18446744073709551614` (M8); and the second row of case 41 (M10). Expected: each message is the text of section 6 with these names, whole: it has fewer than 260 characters, is not cut, and ends as its row of section 6 ends.

**56. The codes (A; G8).** Expected, over all the cases above through `checked`: no answer has a code other than the six of G8, and `invalid` comes from `run_log` alone. In this case itself, with a `Script`: every variant of `ListRunsError` staged in case 23 gives `internal`; every error staged for `run_show` in cases 28, 29, 31 and 32 gives `internal` or `not_found`; and no staged error of any of the three commands gives `conflict`, `unavailable`, `invalid` (for the list and the view) or `forbidden`.

**57. On a runtime (A; G5).** Every function of this case is `#[tokio::test(flavor = "local")]` and awaits. (a) State: both scenes, built with the same calls, awaited. Action: by `BOB`, the seven requests of case 5, the walk of case 17 and the eight requests of case 35. Expected: the answers that those cases state. (b) State: `TWIN`. Action: by `BOB`: every request of case 49 and of case 50 for one caller, and every seventh request of case 51 in the order of its grid. Expected: every pair is alike.

## 10. Unit tests, in `crates/pero-api/src/tests/queries.rs`

**58. What the module does not name (U; G3, G4, D1).** The test reads the source of the module at test time: `src/queries.rs`, or every `.rs` file below `src/queries/`, found from `CARGO_MANIFEST_DIR`; it fails when it finds neither. Lines whose first characters after the indentation are `//` are left out. Expected: no remaining line holds `FileStore`, `run_files`, `step_files`, `attempt_files`, `std::fs`, `std::path`, `tokio`, `std::thread`, `std::process`, `std::net`, `std::time`, `getrandom`, `create_run`, `write_run_state`, `write_step_state`, `take_run`, `active_runs`, `step_result`, `.step_state(`, `println!`, `eprintln!` or `dbg!`.

**59. What does not name the module or the store (U; D1).** The test reads every `.rs` file below `src/cli/`, `src/mcp/` and `src/stub/`, and the files `src/client.rs` and `src/mcp.rs`, found at test time; it fails when a folder has no file. Comment lines are left out as in case 58. Expected: no remaining line holds `pero_state`, `queries::` or `RunQueries`. And `src/lib.rs` holds the line `pub mod queries;`.

**60. The private helpers (U).** What the developer needs: the chain of an error with no source, one and two; the text of `AT`; W5 without `next`; W8 without `first`. A test that asserts “no record” hears every level with a listener of its own (specification, 11.5).

## 11. Code review

**61. The errors of a read are matched by name (C; R2).** The code that maps `ReadLogError` names every variant and has no arm for the rest.

**62. The bounds and the surface (C; G1, D14).** The three `impl` blocks have exactly the bounds of section 4; the module exports one name; no public error type, constant or function.

**63. Nothing kept, nothing started (C; G2, G4, K1 to K4, D11, D12).** The type has three `Rc` members and nothing else; the module has no `static`, no `thread_local!`, no `Cell`, `RefCell`, `Mutex` or `OnceLock`, and starts no task and no thread.

**64. The code rules (C; `CLAUDE.md`).** No `unwrap`, `expect` or `panic`, no `unsafe`, no `allow` attribute in the module; the lints of the workspace pass.

**65. What a record holds, and what changed (C; W12, section 9, 4.1).** No record is built from the text of a log entry, from a value of a parameter or a variable, or from the search text. The diff against main touches only the files of 4.1; `Cargo.lock` differs by the one line; no file of `stub`, `server`, `cli`, `client` or `mcp` and no file of the crate `pero` changed.

## 12. Integration

**66. The whole check (I).** `scripts/check.sh` is green on macOS and in the Linux container of the loop. `cargo test -p pero-acceptance --test daemon_run_queries --locked` passes, and so do the targets `api_stub_runs`, `api_stub_log`, `state_logs`, `state_history` and `access`, unchanged. `git diff --stat main -- tests/acceptance` names only the folder `tests/acceptance/tests/daemon_run_queries/`. Before the first run of the acceptance crate on the tree: `cargo test -p pero-acceptance --test ops_wire_prune case_67 --locked`, alone.

## 13. Where each statement is checked

| Statement | Cases |
| --- | --- |
| G1 | 1, 62 |
| G2 | 3, 63 |
| G3 | 2, 4, 58, and the `Script` in every case that uses it |
| G4 | 58, 63 |
| G5 | 5, 36, 57, and `ready` in every case outside a runtime |
| G6 | 6 |
| G7 | 55, and `checked` in every case |
| G8 | 56, and `checked` in every case |
| C1 | 9, 12 |
| C2 | 7, 8, 10, 49 to 51 |
| C3, W1 | 11 |
| C4 | 13, 16 |
| C5 | 8, 27, 34 |
| L1 | 13, 16 to 18, 49 |
| L2 | 4, 14 |
| L3 | 15, 16, 22 |
| L4, W3 to W5, W11 | 19 to 22, 24 |
| L5, W2 | 23 |
| L6 | 19 |
| S1 | 26, 30, 31 |
| S2, S6 | 4, 27 to 29 |
| S3 | 28, 32 |
| S4 | 25, 27, 33, 50 |
| S5, W6 | 29, 30, 32 |
| R1, R6 | 4, 34, 41 |
| R2, R3, M1, M4 to M8 | 37, 38, 61 |
| R2 (internal), W7, M9 | 39 |
| R4 | 38, 39 |
| R5.1, W8 | 46 |
| R5.2, W9 | 40, 41 |
| R5.3 | 42, 53 |
| R5.4 | 43 |
| R5.5, M10 | 41 |
| R5.6 | 34 to 36, 40, 44, 45, 52 |
| R7, section 9 | 48 |
| R8 | 47 |
| W10 | 24, 54 |
| W11 | 22, 53 |
| W12 | 47, 65 |
| K1 to K4 | 63; measured end to end by 301 (specification, section 13) |
| D1 | 58, 59, 65 |
| 11.4 | 49 to 52, 57 |
