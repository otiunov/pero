# 303-daemon-run-queries: specification

Design iteration 1. Crate: `pero-api` (decision D1). Depends on 110, 112, 114, 021, 140, 151 and 158, all merged; the design was written on main at 57ee0d5. 304-daemon-run-changes and 300 depend on this task.

Board line: “Added by the main session on 2026-12-30 as its recommendation on A12 of 151, which the person asked for and agreed to on the same day. The daemon's real `run_list`, `run_show` and `run_log` over the state store, behind the same interface the stub engine of 151 and 158 serves, so that 300 only wires. It takes the notes that 021, 114, 112 and 110 address to "151" about that code (table 12.1 of the 151 specification) and the access check by space. Its design says which crate holds the code”.

Names used below. *The value* is a `pero_api::queries::RunQueries`. *The store* is the value's first part, a type that implements the store interfaces of `pero-state`. *The stub* is `pero_api::stub::Stub`. *The seam* is `pero_contracts::api::Handle`. “013, B5” is rule B5 of the specification of 013; a statement without a task number is one of this file. *A record* is one record of the `log` facade.

## 1. Scope

In scope:

- A new module `pero_api::queries` with one public type, `RunQueries<S, N, Z>`, which implements the seam for `RunListRequest`, `RunShowRequest` and `RunLogRequest` over a state store, an authenticator and an authorizer.
- The access check of the three commands: the caller through `pero_access::admit`, and the spaces of a list without a space from the answer of the authorizer.
- Everything that table 12.1 of 151 sends to “300” about the code of the three commands: what one page of the store becomes, the checks on a read of a log, the cut tail, a run that disappears, which errors of the store are `not_found`, `invalid` and `internal`, and what is written to the daemon's log. Section 10 lists each row with the statement that carries it.
- One new edge of the workspace: `pero-api` depends on `pero-state`.

Out of scope:

- `run_start`, `run_rerun`, `run_resume` and `run_cancel` of the daemon: 304.
- The wiring: the crate `pero` is not touched. `pero daemon` answers the three commands `unavailable` until 300 (150, A15). Building the `FileStore`, the `LocalUsers` and the `AccessMap` of the process is 300's.
- The stub. No file of `crates/pero-api/src/stub/` changes, and no statement of 151 or 158 changes.
- The clients: the CLI commands that call the three (168, 169), the MCP tools (153) and the dashboard.
- Any change of `pero-state`, `pero-access`, `pero-workflow` or `pero-contracts`. No contracts task is needed.
- A case with a real `pero` process, a socket or a real wrapper: 301 (section 14).
- Joining several reads of a log into one answer (assumption A3).

## 2. What the task stands on

Read on main at 57ee0d5. Nothing of it changes.

- The seam, `pero_contracts::api` (013): `trait Handle<C: Command> { async fn handle(&self, caller: &Caller, request: C) -> Result<C::Response, ApiError>; }`. `Command::validate`, `Command::space`, `Command::LEVEL` and `Command::NAME`. The three commands have `LEVEL == AccessLevel::Reader`. `RunListRequest::active_only()` and `effective_limit()`, `RunSummary::new`, `RunDetail::new(&RunState, &RunContext, &Workflow, Vec<StepState>)`, `RunLogResponse`, `LogItem`, `LogBudget::of`, `ApiError::new`, `MAX_MESSAGE_CHARS`.
- The server, `pero_api::server` (150): `Commands<B: Backend>` gives every command to `Handle::handle` of one backend and reads the request with `decode_request`, which calls `validate`, before that.
- The stub (151, 158): `impl Handle<RunListRequest>`, `impl Handle<RunShowRequest>` and `impl Handle<RunLogRequest>` for `Stub`. These three are “the same interface” of the board line.
- The state store, `pero-state` (110, 112, 114): the traits `RunStore`, `HistoryStore` and `LogStore`, each with `async fn` methods and without a supertrait; `FileStore` implements all three. `RunQuery`, `RunScope`, `RunPage`, `UnlistedRun`, `ForeignEntries`, `LogRead`, `DamagedLines`, and the errors `ReadStateError`, `ListRunsError` and `ReadLogError`. Every future of these methods is ready at its first poll outside a runtime (110, G3; 114, HG3; 112, TH1); on a runtime `list_runs` and `read_log` wait once for a blocking task of their own.
- Access, `pero-access` (140): `admit(&authenticator, &authorizer, caller, &request) -> Result<Admitted, AccessError>`, `Admitted { identity, scope }`, `Scope::levels()`, `AccessError::code()`, `impl From<AccessError> for ApiError`, the traits `Authenticator` and `Authorizer`. 140, section 14: whoever calls `admit` logs an `AccessError` whose `code()` is `Internal` with its chain of sources.
- `pero_workflow::parse_bytes(&[u8]) -> Result<Workflow, ParseError>`, which `pero-api` already depends on.

## 3. Decisions

- **D1. The code lives in `pero-api`, in a new module `pero_api::queries`.** Reasons, by the rules of `CLAUDE.md`:
  - *One crate per part of the build plan.* The concept's build plan gives the part “API, CLI, MCP” the server on the socket and “the investigation commands; first against a stub engine”. The three commands are the investigation commands (show a run, step logs with tail, search and following), and the crate already holds the seam's server and the stub that the real code must match. A new crate would be a part that the table does not have.
  - *Not the crate `pero`.* It is a binary without a library target, so nothing in it can be called in process by an acceptance test, and 300 is to “only wire”. A library target in the assembly crate for one module would change the shape of the crate that 300 rebuilds.
  - *Not `pero-state`.* That crate logs nothing (110, G4; 114, L2), knows no caller and does not depend on `pero-access` or `pero-workflow`; the command needs all three.
  - *Only the daemon knows the file layout; all state access goes through the state store interface.* The module is generic over the three store traits and names no `FileStore`, no path function and no file operation (statement G4, unit case 58). The layout stays inside `pero-state`. The clients of the crate (`cli`, `client`, `mcp`) stay thin: no source file of theirs names `pero_state` or the module (unit case 59).
  - *The dependency graph.* `pero-state` depends on `pero-contracts`, `pero-platform`, `thiserror` and `tokio`, and on nothing that depends on `pero-api`; only `pero-dashboard` and `pero` depend on `pero-api`. So the edge makes no cycle. It adds no package: `Cargo.lock` gains one line, `"pero-state",` in the dependency list of `pero-api` (seen in the prototype, section 16). The binary links `pero-state` from 300 on in any case.
  - 151, D17 said that this code “has no place in `pero-api` today”, because the crate did not depend on `pero-state`. That was a statement about 151's own branch; the board line leaves the crate to this design. Assumption A1, for the person.
- **D2. One value with three implementations of the seam.** `RunQueries<S, N, Z>` holds `Rc<S>`, `Rc<N>` and `Rc<Z>` and implements `Handle` for the three requests. 300 builds it from the one `Rc<FileStore>` (110, section 12), the one `LocalUsers` and the one `AccessMap` of the process (140, section 14) and delegates three `handle` calls. The generic parts are used through generics, as `CLAUDE.md`, “Interfaces that wait” asks; they also let a test put a scripted store or a scripted authenticator in their place. The parts are `Rc`, as `Engine` holds its store (200), because the backend of a served daemon is `'static`.
- **D3. The value calls `validate` itself, first.** 112, N1 and 114, section 12 ask the command to call `request.validate()` before the access check and the store; 013, B8 lets a backend rely on the server for it. Calling it costs nothing and makes the value safe for a caller that does not come through `Commands`. The error of `validate` is returned unchanged, so the order is the one a client sees on the socket: a request that is no request of the command is `bad_request` whoever calls (151, RG2). Assumption A2.
- **D4. The value admits the caller itself and logs a failed lookup.** `admit` is called once per command, after `validate`. A refusal becomes the `ApiError` that 140 defines. An `AccessError` whose code is `internal` is logged at `error` with its chain (140, section 14); the other refusals are everyday answers and write nothing.
- **D5. `run_list` is one call of `list_runs`, sent as it is.** 021, note 151.1. `cut`, `unlisted` and `foreign` go to the daemon's log, one record per kind and call, and never to the client.
- **D6. The scope of a list.** 114, section 12, item 1, and 013, B9: a workflow of a space, one space, or every space of the authorizer's answer.
- **D7. `run_show` is the four reads of 110, between two reads of the run state.** 110, section 12 names the four reads. 113, section 12 says that a cleanup, a second process, can remove a run between two reads, and that this is “not found” and no fault; 110, design review 1, finding 8 says that a damaged run is `internal`. A missing context or a missing copy looks the same in both cases, and a removal in the middle of `step_states` gives a shorter list without any error, so a view could show steps as waiting that had run. The value therefore reads the run state once more after the other reads: a cleanup removes a run as one rename of its folder (113), so a run that is still there at the end was there for every read between. Gone at the end is `not_found`; still there with a read that failed is `internal`. The cost is one more read of a small file per request. Assumption A4.
- **D8. `run_log` is one call of `read_log`, sent as it is after the two checks of 021.** 021, notes 151.2 and 151.3; 112, N1 to N7. A cut read with `after` is sent. A cut read without `after` is sent when it is full by the count of entries, and is `internal` otherwise: the value joins nothing. 021 calls this “the choice that needs no argument”, and since 123 no log that the wrapper writes is ever cut (123, CV8: its file has at most `MAX_LOG_CAP` bytes, which is `LOG_SCAN_LIMIT`). Assumption A3.
- **D9. The messages are this task's, and none holds a path.** 112, N3: the paths in the errors of the store are for the daemon's log. The texts are in section 6. Where the stub has a true text for the same case (158, 5.6) this task uses the same words, so a client reads one wording from both; no test holds the two together (section 11.4). A `NoStepState` is told apart by one read of the run state, so that a wrong run id is answered as in `run_show`. Assumption A5.
- **D10. The daemon's log.** Section 7 has every record with its level and its text. One record per call and kind is what 114, section 12, item 2 gives as the way that does not flood; nothing is remembered between two calls to write less (D11). The search text of a log request is in no record (112, N4). Assumption A6, for the person.
- **D11. Nothing is kept between two requests.** The value holds its three parts and no cache, no counter and no cursor. `CLAUDE.md`, lightness budget: nothing is cached that the budget has not been shown to carry. Section 8 has the cost of each command.
- **D12. No blocking work of its own.** The long work, the pass over the folders of a list and the read of a log, is sent to a blocking thread by the store (114, HT1; 112, TH1). The value reads only small state files in place, through `RunStore`, as `CLAUDE.md`, “Async runtime” allows, and it starts no task, no thread and no timer.
- **D13. A log is passed through unchanged.** Section 9.
- **D14. No public error type.** The three functions of the seam return `ApiError`, the error type of the contract. What failed inside is the typed error of the store or of `pero-access`; it is logged with its chain and is not returned. A private error type for the reads of `run_show` is the developer's choice.
- **D15. The tests.** A new acceptance target in process, with a file store in a temporary folder and a scripted store, written without a file of another target. The same requests are sent to the stub and to the value over the same documents (section 11).
- **D16. No split.** Section 12.

## 4. The interface

`crates/pero-api/src/lib.rs` gets `pub mod queries;`. The module exports exactly one name.

```rust
use std::rc::Rc;

use pero_access::{Authenticator, Authorizer};
use pero_contracts::api::{Handle, RunListRequest, RunLogRequest, RunShowRequest};
use pero_state::{HistoryStore, LogStore, RunStore};

/// The run queries of the daemon: `run_list`, `run_show` and `run_log` over a state store.
pub struct RunQueries<S, N, Z> { /* private: Rc<S>, Rc<N>, Rc<Z> */ }

impl<S, N, Z> RunQueries<S, N, Z> {
    /// The queries over this store, for the callers that the two interfaces admit.
    pub fn new(store: Rc<S>, authenticator: Rc<N>, authorizer: Rc<Z>) -> RunQueries<S, N, Z>;
}

/// The clone shares the three parts. No bound on `S`, `N` or `Z`.
impl<S, N, Z> Clone for RunQueries<S, N, Z> { /* ... */ }

/// Writes `RunQueries { .. }` and nothing of the parts. No bound on `S`, `N` or `Z`.
impl<S, N, Z> std::fmt::Debug for RunQueries<S, N, Z> { /* ... */ }

impl<S, N, Z> Handle<RunListRequest> for RunQueries<S, N, Z>
where
    S: HistoryStore,
    N: Authenticator,
    Z: Authorizer;

impl<S, N, Z> Handle<RunShowRequest> for RunQueries<S, N, Z>
where
    S: RunStore,
    N: Authenticator,
    Z: Authorizer;

impl<S, N, Z> Handle<RunLogRequest> for RunQueries<S, N, Z>
where
    S: RunStore + LogStore,
    N: Authenticator,
    Z: Authorizer;
```

The signatures of the three `handle` functions are those of the trait:

```rust
async fn handle(&self, caller: &Caller, request: RunListRequest) -> Result<RunListResponse, ApiError>;
async fn handle(&self, caller: &Caller, request: RunShowRequest) -> Result<RunDetail, ApiError>;
async fn handle(&self, caller: &Caller, request: RunLogRequest) -> Result<RunLogResponse, ApiError>;
```

The module has no other public item, no public error type (D14), no constant and no function. No command of the binary, no exit code and no file format belongs to the task.

### 4.1 Crate, files and dependencies

The task owns the module `queries` of the crate `pero-api`. The developer may touch:

- `crates/pero-api/Cargo.toml`: one line under `[dependencies]`, `pero-state = { workspace = true }`.
- `Cargo.lock`: the one line `"pero-state",` in the dependency list of `pero-api`.
- `crates/pero-api/src/lib.rs`: the line `pub mod queries;` and a sentence about the module in the documentation of the crate.
- `crates/pero-api/src/queries.rs`, or a folder `crates/pero-api/src/queries/` with files of the developer's choice.
- `crates/pero-api/src/tests.rs`, by one `mod` line, and a new file `crates/pero-api/src/tests/queries.rs` for the unit tests.
- `tasks/303-daemon-run-queries/notes.md`.

Nothing else: no file of `stub`, `server`, `cli`, `client` or `mcp`, no other crate, and not the root `Cargo.toml`, which already lists `pero-state` in `[workspace.dependencies]`. The acceptance test author adds the folder `tests/acceptance/tests/daemon_run_queries/` and touches nothing else under `tests/acceptance/`.

One dependency is new for the crate: `pero-state`, a crate of the workspace, for the three store traits and the values that pass through them (D1). It brings no package that the binary does not already build, and the features of `tokio` in `pero-api` stay as they are: the module uses nothing of Tokio. No change is needed in another crate; what other tasks should know is in section 14.

## 5. Behaviour

In this section `run` is the address `RunRef { space, workflow, run_id }` of a request of `run_show` or `run_log`.

### 5.1 General

- G1. The names and the bounds are those of section 4. A function `fn f<B: Handle<RunListRequest> + Handle<RunShowRequest> + Handle<RunLogRequest>>(backend: &B)` accepts a `RunQueries<FileStore, N, AccessMap>` for every authenticator `N`. `Clone` and `Debug` need nothing of the parts, and `format!("{value:?}")` is `RunQueries { .. }`.
- G2. The value keeps nothing between two calls. Two calls with equal requests over unchanged files give equal answers, a change of a file between two calls is in the answer of the second, and a second value over the same parts answers as the first.
- G3. The value calls six methods of the store and no other: `list_runs`, `read_log`, `run_state`, `run_context`, `workflow_copy` and `step_states`. It changes nothing: over a `FileStore`, everything below the data root is the same after a call as before it, and a data root that does not exist is not created.
- G4. The module reads no clock, uses no randomness, starts no process, no task and no thread, opens no file and no connection, and prints nothing. It names no `FileStore`, no `run_files`, `step_files` or `attempt_files`, no `std::fs`, no `std::path` and no `tokio`.
- G5. The future of `handle` waits only where the future of `authenticate` or a future of the store waits. Outside a runtime, over a `FileStore` and with an authenticator whose future is ready, it is ready at its first poll. On a runtime `run_list` and `run_log` wait for the blocking task of the store, and the answer is the one that the same call gives outside a runtime (114, HT6; 112, TH4). No command waits for an event: a log is followed by asking again (013, B20; 150, A11).
- G6. The order of the checks is: `request.validate()`; then the caller (C1); then the store. The first that fails gives the answer (013, B5). A request that `validate` refuses is answered with the error of `validate`, unchanged, and neither the authenticator nor the authorizer nor the store is called.
- G7. Every message that the value writes itself is one of section 6. It starts in lower case, has no full stop at its end and no line break, has at most `MAX_MESSAGE_CHARS` characters, and is built from the members of the request and from numbers of the store's answer alone: never from a `path` member and never from the text of an error of the store. So no answer holds a path of the data root.
- G8. The codes of an answer are `bad_request` (G6), the codes of a refused caller (C2), `not_found`, `invalid` (only `run_log`, R3) and `internal`. No answer has `conflict` or `unavailable`.

### 5.2 The caller

- C1. After `validate`, the value calls `pero_access::admit(&*authenticator, &*authorizer, caller, &request)` once. So one command asks `authenticate` once and `check` once, with the identity, `request.space()` and `AccessLevel::Reader`.
- C2. When `admit` refuses, the answer is `ApiError::from(error)`: the code and the text of 140. The store is not called. With the local implementation this is `unauthenticated` for a user id without a user, and `not_found` with `no space <space> is visible to the caller` for a space in which the caller has no level or that the map does not hold. A `Forbidden` of an authorizer is passed on as `forbidden`; `AccessMap` gives none for these commands, whose level is the lowest.
- C3. When the code of the refusal is `internal`, the value writes record W1 (section 7), once. Every other refusal writes no record.
- C4. For `run_list` without `space`, the spaces of the query are exactly the keys of `admitted.scope.levels()`: the spaces that the authorizer answered for the level `reader`. The value has no other source of spaces.
- C5. `run_show` and `run_log` read only the run at the address of the request, whose space is the one that was admitted.

### 5.3 `run_list`

- L1. The value builds one `RunQuery`:

  | Member | Value |
  | --- | --- |
  | `scope` | `Workflow { space, workflow }` when the request has both; `Spaces` of the one space when it has `space` alone; `Spaces` of the keys of `admitted.scope.levels()` when it has no `space` (C4) |
  | `active_only` | `request.active_only()` |
  | `after` | `request.after`, unchanged |
  | `limit` | `request.effective_limit()` |

- L2. It calls `list_runs(&query)` exactly once and calls no other method of the store, also when the set of spaces is empty.
- L3. On `Ok(page)` the answer is `page.answer`, unchanged, whatever `page.cut`, `page.unlisted` and `page.foreign` hold: a cut page, a page without a run and a page whose `next` is not its last run are sent as they are (013, B11 as 021 reworded it).
- L4. Then, in this order and each at most once: record W3 when `page.unlisted` is not empty, record W4 when `page.foreign.first` is `Some`, record W5 when `page.cut` is `true`. A page with none of the three writes no record.
- L5. On `Err(error)` the answer is `internal` with message M3, and record W2 is written. Every variant of `ListRunsError` is answered so.
- L6. A run that cannot be listed never fails the command (021, note 151.6): it is in `page.unlisted`, which L3 and L4 cover.

### 5.4 `run_show`

- S1. The value calls `run_state(&run)`. `Ok(None)` is `not_found` with message M1, and nothing else is read. `Err(error)` is `internal` with message M2 and record W6, and nothing else is read.
- S2. With the run state, it calls in this order: `run_context(&run)`; with the context that it returned, `workflow_copy(&context)`; with the bytes, `pero_workflow::parse_bytes(&bytes)`; with the workflow, `step_states(&run)`. The first of the four that does not give its value ends the stretch, and the later ones are not called. “Does not give its value” is: `Ok(None)` of `run_context`, and an `Err` of any of the four.
- S3. Then, whatever S2 gave, it calls `run_state(&run)` once more. `Ok(None)` is `not_found` with message M1 and no record: the run was removed while it was read (113, section 12). `Err(error)` is `internal` with message M2 and record W6 for that error.
- S4. Otherwise, when S2 gave all four values, the answer is `RunDetail::new(&state, &context, &workflow, steps)` with the run state of S1. The steps are those of the copy of the run, never of the accepted workflow (016, B31), and every member of a step state, `log_stop` and `reused_from` among them, is in the answer as the contract function puts it there (024, 032).
- S5. Otherwise the answer is `internal` with message M2, and record W6 names what ended S2: the error of the store, the error of `parse_bytes`, or the missing context.
- S6. So the calls of one `run_show` are, in order: `run_state` alone (S1); or `run_state`, the calls of S2 as far as they went, and `run_state`. The value reads no step result, no log, no accepted workflow and no marker.

### 5.5 `run_log`

- R1. The value calls `read_log(&request)` exactly once, with the request as it came: every member is the caller's, the search text among them.
- R2. The errors of that call:

  | `ReadLogError` | Answer |
  | --- | --- |
  | `NoStepState` | `not_found`, after R3 |
  | `NoAttempt { attempt: Some(n), .. }` | `not_found`, message M5 with `n` |
  | `NoAttempt { attempt: None, .. }` | `not_found`, message M6 |
  | `NoLog` | `not_found`, message M7 |
  | `NotAPosition { after, .. }` | `invalid`, message M8 with `after` |
  | `NotAFile`, `NotALog`, `Unsupported`, `NoNote`, `NoLineEnd`, `State`, `Worker`, `Storage` | `internal`, message M9, and record W7 with the chain of the error |

  Only the last row writes a record. The code that maps the errors names every variant and has no arm for “the rest”, so a variant that `pero-state` adds does not compile until it has a row.
- R3. On `NoStepState` the value calls `run_state(&run)` once. `Ok(None)` gives message M1: there is no such run. Every other result, a run state or an error, gives message M4: the run exists (110, Q4) and the command has no state in it. No record is written in either case.
- R4. So a step that reuses an earlier run, which has no attempt, is `not_found` (112, N7); a missing log of an attempt that has ended is `not_found` whatever `after` is (112, FI3); and a header that is not one, a newer format and a note that is not at its place are `internal` (013, B13; 112, A8).
- R5. On `Ok(LogRead { answer, cut, damaged })`, in this order:
  1. When `damaged.count` is not 0, record W8 is written.
  2. When `cut` is `true`, record W9 is written.
  3. *The largest number.* When `answer.next`, or the position of an entry of `answer`, is `u64::MAX`, the answer is `internal` with message M9, and record W7 is written. This check is made with `after` and without it (021, note 151.2).
  4. *Progress.* When the request has `after`: when `answer.next` is below `after`, or `answer.more` is `true` and `answer.next` equals `after`, the answer is `internal` with message M9, and record W7 is written. That is the last sentence of 013, B15, held whatever the store returns.
  5. *The cut tail.* When the request has no `after` and `cut` is `true`: when `answer.entries` holds exactly `LogBudget::of(&request).limit()` entries, the answer is sent (step 6); otherwise the answer is `internal` with message M10, and record W7 is written (021, note 151.3).
  6. Otherwise the answer is `answer`, unchanged: the entries with their positions, `next`, `more`, `attempt` and `ended` as the store gave them. A cut read with `after` is sent so, with entries or with none.
- R6. The value calls `read_log` once and never again in one command: it joins nothing and reads nothing forwards in the place of a tail.
- R7. An answer that is sent keeps the limits of its request, because it is the store's (112, BD2): at most `LogBudget::of(&request).limit()` entries, and at most `max_bytes()` bytes of log or one entry alone. Its JSON has at most `6 × bytes + 128` bytes, with `bytes` the sum of `log_entry_bytes` of its entries (013, L7).
- R8. No record of any call holds the search text of the request, and no message does.

## 6. The messages

`<space>`, `<workflow>` and `<run_id>` are the members of the request, and `<step>` is `request.step`, each as its `Display` writes it. A number is written in decimal. `<which>` is `the attempt <n>` when the request names the attempt `n`, and `the latest attempt` when it names none.

| Id | Code | Text |
| --- | --- | --- |
| M1 | `not_found` | `the workflow <workflow> of the space <space> has no run <run_id>` |
| M2 | `internal` | `the run <run_id> of the workflow <workflow> of the space <space> could not be read` |
| M3 | `internal` | `the run list could not be read` |
| M4 | `not_found` | `the step <step> of the run <run_id> has no state` |
| M5 | `not_found` | `the step <step> of the run <run_id> has no attempt <n>` |
| M6 | `not_found` | `the step <step> of the run <run_id> has no attempt` |
| M7 | `not_found` | `<which> of the step <step> of the run <run_id> has ended and has no log` |
| M8 | `invalid` | `<after> is not a position of the log of <which> of the step <step> of the run <run_id>` |
| M9 | `internal` | `the log of the step <step> of the run <run_id> could not be read` |
| M10 | `internal` | `the log of the attempt <n> of the step <step> of the run <run_id> is too large to be read from its end`, with `n` the `attempt` of the store's answer |

M7 is true of a log that was removed and of one that was never written (013, design review 2, finding 22). In M7 the number of the latest attempt is not named, because `ReadLogError::NoLog` carries only a path (section 14, the note for `pero-state`). The longest of these texts, with names of 64 characters, stays under 260 characters.

The messages of a refused caller and of `validate` are those of `pero-access` and of `pero-contracts`, unchanged.

## 7. The records of the daemon's log

Every record goes through the `log` facade with the default target of the module, so the target of a record is `pero_api::queries` or begins with `pero_api::queries::`. `<at>` is `<run_id> of the workflow <workflow> of the space <space>` of an address. `<chain>` of an error is its `Display`, then for every `source()` in turn `: ` and the `Display` of that source. `<command>` is `Command::NAME`.

| Id | Level | When | Text |
| --- | --- | --- | --- |
| W1 | `error` | C3 | `<command> could not admit the caller: <chain>` |
| W2 | `error` | L5 | `run_list failed: <chain>` |
| W3 | `warn` | L4 | `run_list left out runs that cannot be listed: <count>, the first is <at>: <chain>`, with `<count>` the length of `page.unlisted`, and `<at>` and `<chain>` of its first element |
| W4 | `warn` | L4 | `run_list met entries that are no part of the layout: <count>, the first is <path>`, with `page.foreign.count` and `page.foreign.first` |
| W5 | `info` | L4 | `run_list ended a page at its bound, at <at>`, with `<at>` of `page.answer.next`; without a `next`, the text ends after `bound` |
| W6 | `error` | S1, S3, S5 | `run_show of the run <at> failed: <what>` |
| W7 | `error` | R2, R5 | `run_log of the step <step> of the run <at> failed: <what>` |
| W8 | `warn` | R5.1 | `the log of the attempt <n> of the step <step> of the run <at> has damaged lines: <count>, the first is at the position <first>`, with `n` the `attempt` of the store's answer, `damaged.count` and `damaged.first`; without a `first`, the text ends after the count |
| W9 | `warn` | R5.2 | `run_log stopped at its bound in the log of the attempt <n> of the step <step> of the run <at>`, with `n` the `attempt` of the store's answer |

`<what>` of W6 is: the `<chain>` of the error of the store; or `the workflow copy cannot be read as a workflow: <chain>` with the error of `parse_bytes`; or `the run has a run state and no run context`. `<what>` of W7 is: the `<chain>` of the error of the store; or `a position of the answer is the largest number` (R5.3); or `the answer for the position <after> goes on at the position <next>` (R5.4); or `the log is too large to be read from its end` (R5.5).

- W10. These nine are every record of the module. A call that is answered with a success and meets none of L4, R5.1 and R5.2, and a call that is answered `bad_request`, `unauthenticated`, `forbidden`, `not_found` or `invalid`, writes no record at any level.
- W11. Within one call the records come in the order of the statements: W3, W4, W5 for a list; W8, W9 and then W7 for a log.
- W12. A record can hold a path of the data root, through the chain of an error of the store, and the address of a run. It holds no byte of a log (the errors of the store hold none: 112, D11), no search text (R8) and no value of a parameter or of a variable.

A cut page is logged at `info` because it is something that happens (021, note 151.1; 114, D7), and what caused it is in W3 of the same call. W3 and W4 come back with every list request that meets the same damage; that is the price of keeping nothing (assumption A6).

## 8. What a command costs

Nothing is kept between two requests (G2, D11): an idle daemon holds the three `Rc` of the value and nothing of any earlier request, so the budget of the idle daemon is not touched. The module adds no task, no thread, no timer and no static value.

- K1. **`run_list`.** One pass of the store over the folders of the scope on one blocking thread, which holds at most 533 addresses (114, HB4), and then at most 1 066 small documents read on the thread of the daemon (114, HB2: about 20 ms for the largest page with a warm cache, about 2 ms for the default one). The value holds one `RunPage` while it answers: at most 500 summaries, and the `unlisted` of one window. The cost of the pass grows with the number of run folders of the scope (114, A1); that is the store's and is not changed here.
- K2. **`run_show`.** In place on the thread of the daemon: the run state twice, the context, the copy, and one small file for every command of the run that has a state. The copy is parsed once per request; a copy above 262 144 bytes is refused by `parse_bytes` and is `internal`. The value holds these documents and the view while it answers.
- K3. **`run_log`.** One call of the store: under 2 MiB beside the answer, at most 1 030 file operations, one blocking thread (112, BD2, BD3, N15). The answer holds at most 1 000 entries and 1 048 576 bytes of log, or one entry alone. One more small read in the case of R3.
- K4. The blocking threads are the runtime's; an idle daemon has none, and a thread stays for the keep-alive of the runtime after its work (114, section 12). That is 300's and 301's to measure.

After a restart the daemon reads only the active run markers: nothing of this module runs at a start, and the history is read only when a request asks for it.

## 9. Secrets

A log is passed through unchanged: R5.6 sends the entries of the store as they are, and the store returns the bytes of the file (112, SR8). The value does not decode, mask, cut or escape a text. That rests on the rule that the wrapper masks secret values when it writes a log (`CLAUDE.md`, design rules; 015, F6.8; 121): what is in the file is what may be read. The value has no secret provider and cannot mask a second time; doing so would also move the positions of the entries.

A view of a run holds the values of parameters and variables and the environment that a step state records. They are passed through as well, on the rule that no state file holds a secret value.

A search text is the caller's and can be a value that must not be in a log: it goes to the store and into no record and no message (R8). The errors of the store hold no byte of a log file (112, D11).

## 10. The notes of table 12.1 of 151, and where each is carried

| Source | Carried by |
| --- | --- |
| 013, design review 2, finding 22: the message of a missing log | M7 |
| 110, section 12: the four reads of `run_show`; no run state is `not_found`; a `ReadStateError` is `internal` | S1, S2, S5 |
| 110, A10, and design review 1, finding 8: a damaged run in a list and in a view | L3, L4 (left out and logged); S1, S5 (`internal`) |
| 111, section 12: `run_list` needs 114, `run_show` needs 110 alone | L2, S6 |
| 112, N1: `validate` and the access check before the store; the request as it came | G6, R1 |
| 112, N2: the three ways of reading; the daemon never waits | R1, R5.6, G5 |
| 112, N3: the codes; the paths are for the daemon's log | R2, G7 |
| 112, N4: the damaged lines; the search text is never logged | W8, R8 |
| 112, N5 and A13, with 021, notes 151.2 and 151.3: a cut read | R5.2 to R5.6, D8 |
| 112, N6: the size of an answer | R7 |
| 112, N7: a step that reuses an earlier run | R4 |
| 112, the open question of its development 1: `not_found` before the position | R4 |
| 112, A8: a note that spoils the positions; `NoNote` | R5.3, R2 |
| 113, section 12: a run that disappears | S3, R2 with R3 |
| 114, section 12, items 1 to 5, and A10 | L1 (item 1), L4 (item 2), L3 (item 3, as 021 replaced it), K1 (item 4), S2 (item 5: `run_show` reads through 110, so a run can be shown that is not listed) |
| 021, note 151.1 | L2, L3, L4 |
| 021, notes 151.2 and 151.3 | R5 |
| 021, note 151.4 | Nothing: the person did not refuse A2 of 114 or A1 of 112, so no page is joined |
| 021, note 151.6 | L5, L6 |
| 150, section 12 and A11 | R7, G5 |

The rows of 12.1 about a start and a request are not this task's: 020, A19; 101, section 10; the second half of 110, section 12; 140, section 1; 021, note 151.7. They stay with 304 (section 13).

## 11. Tests

`test-cases.md` lists the cases. Kind A is an acceptance test, kind U a unit test in `pero-api`, kind C a point of the code review, kind I a command of the integration tester.

### 11.1 The acceptance target

A new target, `tests/acceptance/tests/daemon_run_queries/`, with `main.rs`, its modules and its own `support.rs`. It takes no file of another target: no `#[path]`, no copy held in step with another file; the helpers it needs are written anew. It changes no frozen file, and `tests/acceptance/Cargo.toml` needs no line: the crate already has `pero-api`, `pero-contracts`, `serde_json`, `tempfile` and `tokio`, and `log`, `pero-access`, `pero-state` and `pero-workflow` under `[dev-dependencies]`.

The tests call the value in process. No test starts a process, opens a socket, reads a clock or sleeps, and every file is in a `tempfile::tempdir()` of the test. No clock is needed by the value; the one place with a clock is the stub of 11.4, which gets a `ManualClock` that no case moves.

### 11.2 Two stores

- *A file store*: a `FileStore` over `data` in the temporary folder. Runs are made through `RunStore` (`create_run`, `write_run_state`, `write_step_state`), and a log is written by hand at `AttemptFiles::log_file` with the encoders of `pero_contracts::step_log`, as the targets of 112 and 114 do. Damage is made by hand with `std::fs`.
- *A scripted store*: a type of the test that implements `RunStore`, `HistoryStore` and `LogStore`, returns what the case states for each call, and records the calls with their arguments. Every method that G3 does not name fails the test. It stages what files cannot: a cut page, a cut read, a position that is the largest number, a run that is removed between two reads, and every variant of an error.

The callers are a scripted authenticator of the test (a table of user ids) with a real `AccessMap`; a few cases use a scripted authorizer that records its calls.

### 11.3 The daemon's log

The target installs one listener for the `log` facade, at the level `trace`, as the target `apply_versions` does, and a case reads the records that were written on its own thread. The value writes its records on the thread that polls it, so a case sees exactly its own.

### 11.4 The stub and the value answer alike

Cases 49 to 52 give the same runs to a `Stub` (as a `Seed`) and to a file store (through `RunStore` and log files), send the same requests to both through `Handle::handle`, and compare: two successes as JSON, whole; two errors by their code. That is how “behind the same interface the stub engine serves” is shown. The messages of the two are not compared: those of the stub are tagged *shown* in 151 and 158 and may change through their own specifications.

The comparison holds only where the model of the stub and the store agree, so the cases keep to: requests that pass `validate`; seeds without an unusable address (the stub cuts a page after 2 of them, the store after 32); a request with `after` and `search` only without `limit` and for a log of at most 200 entries (the stub cuts a forward search after a window of entries, the store after 64 MiB); logs with at most one note; and attempt numbers that occur once in a step.

### 11.5 Unit tests

Few: the two searches of the source (cases 58 and 59) and what the developer needs for private helpers. A unit test that asserts “no record” must hear every level; the helper `captured` of `crates/pero-api/src/tests.rs` hears nothing below `debug` (158, code review 1, P3-4), so such a test uses a listener of its own or is left to the acceptance cases, which hear `trace`.

## 12. Split

None. The product code is one module of about 350 lines (the prototype has 320), three commands over interfaces that exist, and no statement of one command depends on another. The acceptance target is about 2 000 lines, most of them the two stores and the values of the cases. A reviewer reads the module in one sitting. If code review does not converge, the cut is between `run_log` (R1 to R8, W7 to W9) and the rest.

## 13. Rows for the board

Texts for the design reviewer to confirm. The main session copies them from the approved review.

For the row of **304-daemon-run-changes**, to be added to its scope:

> From 303 design review 1: 303 holds the three queries in `pero_api::queries::RunQueries`, a value over `Rc` parts that implements `Handle` for its commands, calls `validate` and `pero_access::admit` itself, logs a refusal whose code is internal with its chain at the level error, and answers a failure of the store `internal` with a message that holds no path of the data root. The design of 304 says which crate holds the four changing commands and gives 300 the same shape, so that the backend of the daemon is delegation. If that crate is `pero-api`: the edge to `pero-state` exists from 303 on, the new edges to the engine and the scheduler make no cycle, and unit case 59 of 303 holds that no file of `cli`, `client`, `mcp` and `stub` names `pero_state`. Of table 12.1 of 151, 303 takes the rows about `run_list`, `run_show` and `run_log` (its section 10); the rows about a start and a request stay with 304: 020 A19, 101 section 10, the second half of 110 section 12, 140 section 1 and 021 note 151.7.

For the row of **300**, to be added to its scope:

> From 303 design review 1: the backend of the daemon serves `run_list`, `run_show` and `run_log` by delegating `Handle::handle` to one `pero_api::queries::RunQueries::new(store, authenticator, authorizer)`, built from the one `Rc<FileStore>`, the one `LocalUsers` and the one `AccessMap` of the process; it calls neither `validate` nor `admit` before the delegation and writes no record for these commands, because the value does both (303, G6, C1 to C3, section 7). The value keeps nothing between requests; every `run_list` and every `run_log` holds one blocking thread of the runtime while it runs (303, section 8; 114 section 12 and 112 N15 name the two settings of the runtime builder). The crate `pero` gets the dependencies `pero-state` and `pero-access` with this wiring, and 154 M2 stays: no file of the crate `pero` names `pero_api::stub`.

For the row of **301**, to be added to its scope:

> From 303 design review 1: no case of 303 goes through a socket or reads a log that a real wrapper wrote. Wanted once, end to end: a run of a real daemon listed, shown and its log read from the end, with a search and by following, with the answers of the binary compared with the files; and a burst of list and log requests against the budget (303, section 8, K1 to K4).

## 14. Notes for other tasks

- **304.** The row text above. The value of 303 takes no clock and writes nothing; a value for the changing commands needs both, and who is recorded as the caller is `Admitted::identity.actor()` (140, section 1).
- **300.** The row text above. `Commands::new` takes one backend for all nineteen commands, so the three delegations are three `impl Handle<…>` blocks of the backend of the daemon, or one macro. A daemon whose access map is replaced while it runs passes an authorizer of its own that implements `Authorizer`; the value needs no change for it.
- **301.** The row text above.
- **`pero-state`, for its backlog at P3.** `ReadLogError::NoLog` carries the path and not the number of the attempt, so message M7 cannot name the latest attempt by its number when the request names none. A member `attempt: u32` would let it. The two notes of 021, section 12 for `pero-state` stand as they are; R5.3 is needed until the store refuses a log whose positions saturate.
- **158, its code review 1, the P3 findings that name 303.** P3-1 is taken for the real read: case 44 has an attempt that a signal ended, without an exit code, and case 40 has a cut answer of an ended attempt. P3-3 is taken for the real read: case 45 has a step state with one attempt number twice. P3-4 is taken as a rule of this task's own tests (11.5). P3-2 is about the check of a seed of the stub and P3-5 about a sentence of 158; neither can be closed outside the stub, and both stay in the backlog that 158 left.
- **168, 169, 153 and the dashboard.** The daemon's messages for the three commands are those of section 6. A client shows them and does not match on them; only the code is the contract.

## 15. Assumptions

Recorded in `docs/open-questions.md`, section `303-daemon-run-queries`, with the same numbers. A1 and A6 are marked for the person. None blocks the task.

- A1. **For the person.** The code lives in `pero-api`, and `pero-api` depends on `pero-state` (D1).
- A2. The value calls `validate` itself before the caller is looked at (D3).
- A3. A cut read of a log from its end that is not full by the count of entries is `internal`; nothing is joined (D8).
- A4. `run_show` reads the run state a second time after its other reads: a run that is gone by then is `not_found`, and a run that is still there with a missing context, a missing copy or a document that does not read is `internal` (D7).
- A5. The messages of section 6, and the one read of the run state that tells a missing run from a step without a state (D9).
- A6. **For the person.** The records of section 7 with their levels, and one record per call and kind with nothing remembered between calls (D10).
- A7. A copy of a run that does not read as a workflow is `internal`. The name in the copy is not compared with the workflow of the address.
- A8. Beyond the checks of R5 the value trusts the answer of the store: it does not count the entries against the budget again and does not compare the runs of a page with the scope.

## 16. What was verified, and what was not

A prototype of the module was built in a scratch copy of the tree and is not part of the task: the developer does not read it. All of it ran on macOS, offline.

- The module of section 4 compiled against the seam, `pero-access` and `pero-state` as they are on main, and passed `cargo clippy -p pero-api --lib -- -D warnings` with the lints of the workspace; `Cargo.lock` changed by the one line of D1.
- A first probe gave the fifteen runs of the scene `TWIN` of `test-cases.md` to a `Stub` and to a `FileStore` and compared 29 715 requests of the three commands by five callers outside a runtime, each future polled once, and 1 122 on a local runtime: every pair of answers was equal, as JSON for a success and by the code for an error. Three logs followed to their ends gave the same answers on both sides (case 52).
- A second probe built the scripted store, the scripted authenticator, the recording authorizer and the listener of section 11, and ran the states of the cases 16 to 19, 21 to 23, 25, 26, 30, 35, 36, 38, 39, 44 to 46 and 48 over a file store, and samples of the cases 6, 10, 11, 13, 20, 37, 41 to 43 and 55 over the scripted store. Every run, position, code and message that `test-cases.md` states for those cases is a value that the probe printed.

Not verified:

- Nothing ran on Linux; `scripts/check.sh` and the acceptance crate were not run.
- The records of the prototype have an earlier wording than section 7. Their levels, their order, their count and their parts (the address, the chain, the numbers) were seen; the exact texts W1 to W9 are as designed and were not run.
- The cases 28, 29, 31, 32, 34, 40 and 53, which stage a run that disappears, a second read that fails, a cut read and three records of one read, were not run; they follow from the order of the code, which the prototype has as S1 to S5 and R5 state it.
- The time of `parse_bytes` for a large copy and of `run_show` for a run with many steps was not measured.
