# 114-state-history: specification

Design pass 1, iteration 2. What was measured and what was run for this design is in `notes.md`, and so is what iteration 2 changed after design review 1: sentences of sections 2, 3, 4, 12 and 13. No statement of section 7 and no value of section 5 changed.

## 1. Scope

Board line: “State store, crate `pero-state`. Split from 111 by its design: the listing of the run history, for one workflow and for a space, in the order and with the paging that the list command of 013 asks for, without keeping the history in memory.” By content it builds on the run store of 110 and on the API contracts of 013, both merged. 112, 113 and 151 wait for it.

This task delivers, in the crate `pero-state`:

1. One more interface next to `RunStore` and `WorkflowStore`: the trait `HistoryStore` with the one method `list_runs`, which returns one page of the run list of B9 to B11 of 013.
2. Its implementation for `FileStore`, over the run folders and the active run markers that 110 writes. No file and no folder is added to the data root.
3. What a listing does with everything that is not a run where a run should be: a run that cannot be read, a folder without a run state, a link, a foreign name, an entry that goes away while the listing works. One such entry never fails a page, and the caller learns of each.
4. The one place of the crate that hands work to a blocking thread, as a private helper that 112 can use for a log.

Out of scope:

- **The command.** `run_list` of the API, its access check, the mapping of a request to a query, what is logged, and `run_show`: 151. The store checks no permission and reads no configuration.
- **112-state-logs:** reading a step log. The listing opens no log, no step state and no result.
- **113-state-prune:** removing run folders. The listing removes nothing, and it is not made for the walk that a cleanup needs (section 12, note for 113).
- **An index, a cache, a count of runs, statistics, a search by status or by date.** The list command of 013 has none of the last four, and the first two are decided against (decision D5, assumption A1).
- **A repair.** The listing reports what it cannot list and changes nothing: it removes no leftover marker (that is `take_run` of 110) and no leftover folder (113).
- **The links that the changing methods of 110 and 111 follow** (111, code review 1, finding 1). This task decides the question for the listing alone (decision D11) and passes the rest to 113.
- Any change to `pero-contracts`, `pero-platform`, `crates/pero` or the acceptance test harness. The Parquet archive, S3 and Postgres (`docs/later.md`): nothing is built for them; the interface stays usable by them (decision D4).

## 2. Decisions

Each decision names what it follows from. Where neither the concept nor `CLAUDE.md` decides, the decision is an assumption of section 13 and an entry of `docs/open-questions.md`.

| # | Decision | Why | Follows from |
| --- | --- | --- | --- |
| D1 | One new trait, `HistoryStore`, with one method, `list_runs`. `RunStore` and `WorkflowStore` are not changed | A new method in `RunStore` would change the interface that 110 froze and every code that is generic over it. A caller names the bound it needs: 151 asks for `RunStore + HistoryStore`, the engine for `RunStore` alone | `CLAUDE.md`, “Interfaces that wait”; 111, D1 (one trait per subject, next to `RunStore`) |
| D2 | The input is a value of this crate, `RunQuery`, not `RunListRequest` | A request without `space` means “every space the caller sees”, which only the access check knows; the store must be given the spaces. The other members are those of the request, in their effective form | 013, B9; `CLAUDE.md`, design rule on identity and permission |
| D3 | The output holds the answer type of 013 itself, `RunListResponse`, in the member `answer`, and beside it what the answer cannot carry: `cut`, `unlisted`, `foreign` | No parallel type for the page: when `cut` is `false`, `answer` is the answer of the command, and 151 sends it as it is. The `answer` of a cut page is not an answer that `run_list` may give while B11 of 013 reads as it does: no command sends it before B11 is reworded (section 12, “Contracts”). The three other members never reach a client; they are for the daemon | 013, section 5.8; the task message of the main session |
| D4 | The order is `RunRef::list_order`, and the cursor is an address: `after` in, `next` out | It is the order and the cursor of the contract. The address is a total order over every run of the daemon and says nothing about files, so an archive of a later wave or another backend can continue the same list | 013, V1, B9 to B11; `docs/later.md`, the Parquet archive and option B |
| D5 | A page is chosen from names alone, in one pass over the folders of the scope per call. The pass keeps only the first `window` addresses of the order; only those runs are opened. Nothing is kept between calls: no index, no cache, no count | The run id starts with the UTC start time, so names sort by time, but a folder is listed by the system in no order (measured), so every name of the scope must be seen once. A bounded selection needs memory for one page, whatever the length of a folder. An index would be a second state file with its own writer, its own damage and its own repair, and the daemon may not read the history at its start | Concept, “Run folder” (folders sort by name), “Process tracking” (after a restart only the markers); `CLAUDE.md`, lightness budget, “every state file has exactly one writer”; 013, section 11, note for 110 and 111 |
| D6 | `next` is exact: one run beyond the page is read, and `next` is present only when that run is there and can be listed | A folder name proves no run (Q4 of 110: a run exists when its `run.json` does). Without the read, the last page of a history that ends in a leftover folder would promise a run that does not follow | 013, B11; 111, section 12 (advice) |
| D7 | A call examines at most `window` = effective limit + 1 + `RUN_LIST_SLACK` (32) addresses. When more than 32 addresses in the range of one page cannot be listed, the page is *cut*: it ends where the window ends, `next` names that place and `cut` is `true` | The work of one call must be bounded, also in a data root in which nothing can be read, for example after a step back to an older Pero. A cut page is not a rare sight, and two ordinary ways lead to one. A disk that still lets a folder be made and no file be written, as a full disk often does, leaves a run folder without `run.json` for every start that fails (110, N7): 36 of them after six hours for a workflow that runs every ten minutes, and without a retention, which is the default (130, A9), they stay. And a cleanup that removes more than 32 runs of one window between the pass and the examination cuts a page in a data root with no damage at all (HC2). Reading on without a bound would answer B11 to the letter at the price of a call that may list a folder a thousand times | 013, B11; lightness budget. Assumption A2, for the person |
| D8 | With `active_only`, the candidates come from the names of the markers in `active`, not from the run folders | The number of markers is the number of runs that are not finished, so the cost does not depend on the history. The marker is written before the run and removed after the finished state (110, N5, W4), so every run that is not finished has one | 013, section 11, note for 110 and 111; 110, M1 to M6 |
| D9 | A run that cannot be listed is left out of the page and returned beside it, in `unlisted`, with its address and a typed reason. It does not count toward the limit and never fails the call | “One bad entry must not make the whole history unreadable, and the caller must be able to learn of it” (board note). An error for the whole page would hide every healthy run behind one damaged file | 110, design review 1, finding 8; 111, A12 (the audit trail does the same) |
| D10 | An entry that is not what the layout has in its place and has no address (a wrong name, a wrong kind) is *foreign*: never opened, never an error, counted in `foreign` with one path as an example | Such an entry has no place in the order, so it cannot be reported in the range of a page; a count with one path is bounded and enough to make a person look | Board note on 111, code review 1, finding 1 |
| D11 | The listing follows no link below the data root. It lists only what it has seen to be a folder and reads only what it has seen to be a regular file, with a look that follows no link | “A listing must never leave the data root” (board note). A link at a run folder or at `run.json` would make the daemon read, for a caller with the level reader, a file that the layout does not hold. `RunStore::run_state` of 110 follows such a link; this task does not change it | `CLAUDE.md`, “only the daemon knows the file layout”; 111, code review 1, finding 1. Assumption A5, for the person |
| D12 | An entry whose name starts with a dot is passed over in every folder, without a count | It is the name of a temporary file of an interrupted write (110, K4), of a file that the desktop of macOS leaves, and of a folder that a cleanup may park before it removes it (note for 113). None of them is a finding | 110, K4, Q6, section 12 (note for 120 and 121) |
| D13 | The pass over the folders runs on a blocking thread of the Tokio runtime; the documents of the page are read on the calling thread, after it | The pass has no bound that the store could give: 52 ms for 100 000 entries, measured, and linear. That is “work that blocks for long”. The documents are at most 1 066 small state files, which `CLAUDE.md` asks to read in place; their time, 20 to 27 ms for the largest page, was measured only with every file in the cache of the system (assumption A9). Reading them on the thread of the daemon has a second effect: every method of `RunStore` runs from its start to its end on that thread, so the listing never sees a run of its own daemon half created, and a folder without a run state is a real leftover and not a moment of a creation. That effect is statement HC1, and it rests on G3 of 110, that no method of `RunStore` waits: a task that makes `create_run` wait breaks HC1 (section 12) | `CLAUDE.md`, “Async runtime”; 110, G3, N5. Assumption A9, for the person |
| D14 | `pero-state` depends on Tokio, with the feature `rt` alone, for `Handle::try_current`, `Handle::spawn_blocking` and `JoinError`. Outside a runtime the whole call runs in place | D13 needs it: a `FileStore` is not `Sync`, so no caller can move the work to another thread for the store. Tokio is the runtime of the workspace and is in the lock file. Without a runtime there is no thread to block, and the tests of 110 and 111, which call the store without one, keep their form | `CLAUDE.md`, “Dependencies”, “Async runtime”. It replaces one sentence of rule L2 of 110 (section 4) |
| D15 | A refusal of the system while the folders are listed fails the call, with the path. A refusal for one run makes that run unlisted and the call goes on | A list that silently lacks a whole workflow is worse than a loud error that names the folder; one unreadable run is D9 | `CLAUDE.md`, “Errors”. Assumption A11, for the person |
| D16 | The store clamps the limit itself: 0 is taken as 1, and more than `MAX_RUN_LIST_LIMIT` as that constant of 013 | The bound of the largest page must not depend on every caller; the constant is the contract's, not a second one | 013, B11, `MAX_RUN_LIST_LIMIT` |
| D17 | Nothing of 110 and 111 changes: no signature, no variant, no behaviour, and no line of the code for workflows. The findings 2 to 4 of 111, code review 1, stay in the backlog | The listing reads `runs` and `active` only and needs nothing of the surviving count of a workflow (mutant M21, the walks of case 79). Touching that code here would mix two subjects in one pull request | Board notes for 114; `CLAUDE.md`, “a task fits one pull request” |
| D18 | The acceptance tests call the store in process, in temporary folders, mostly outside a runtime, with a few under `#[tokio::test(flavor = "local")]`. A cost is checked by counting file operations in unit tests, never by time | The crate is a library; nothing of it is reachable through the socket before 151. A count is exact and does not depend on the machine | `CLAUDE.md`, “Tests and time”; the task message of the main session |

## 3. Changes outside the crate

None in code.

- The acceptance test author adds one test target, the folder `tests/acceptance/tests/state_history/` with a `main.rs` and helpers of its own. `tests/acceptance/Cargo.toml` needs no new line: `pero-state`, `pero-contracts`, `tempfile` and `tokio` (with `macros`, `rt` and `test-util` for tests) are there, and Cargo finds the target by its folder. No file of another target changes: `state_runs` and `state_workflows` stay as they are frozen, and their helpers are not shared.
- `Cargo.lock`: the entry of `pero-state` gets the line `"tokio",`. No package is added.
- `docs/open-questions.md` gets the section `## 114-state-history`.
- One contracts task is proposed, and the main session has put it on the board as `021-contracts-run-list-next` (section 12, “Contracts”). This task does not wait for it.

## 4. The crate

The manifest `crates/pero-state/Cargo.toml` after this task; the two `tokio` lines are new:

```toml
[package]
name = "pero-state"
description = "Pero state store: the state interface and the file implementation"
version.workspace = true
edition.workspace = true
license.workspace = true
repository.workspace = true
publish.workspace = true

[dependencies]
pero-contracts = { workspace = true }
pero-platform = { workspace = true }
thiserror = { workspace = true }
tokio = { workspace = true, features = ["rt"] }

[dev-dependencies]
tempfile = { workspace = true }
tokio = { workspace = true, features = ["macros", "rt"] }

[lints]
workspace = true
```

The rules L1, L3, L4 and L5 of the 110 specification hold for the new code as they are written. L2 holds with one sentence replaced:

- **L2, as this task changes it.** The crate has no `unsafe`, no `cfg(target_os)` and no call to the operating system beyond `std::fs` and `pero_platform::write_atomic`. It uses Tokio in one private function, and in the type of one field of an error, and for nothing else: `tokio::runtime::Handle::try_current`, `Handle::spawn_blocking` and the type `tokio::task::JoinError` (statement HT1). It uses no clock, no timer, no randomness, no process and no signal function, and it starts no thread of its own. It logs nothing and prints nothing.
- **What else of the 110 specification reads differently with it.** Three places, which HX5 counts with “the one sentence of L2”: the manifest of its section 4, which gets the two `tokio` lines above; the sentence of its section 10 that the crate does not list Tokio; and its X1, which points at that manifest. No frozen test holds any of them: the four cases that name them (110: 7, 88 and 90; 111: 60) were checks by reading or by a command on the branches of those tasks (design review 1, section 2, point 4).
- **L1.** `src/lib.rs` re-exports the names of section 5 of this specification beside those of 110 and 111, and declares no public module. Its crate documentation names `HistoryStore` as the interface for the run list, and no longer says that the listing is a task of its own; it says that a listing hands the pass over its folders to a blocking thread when it is called on a Tokio runtime, and that this is the only work of the crate that leaves the calling thread.
- **L3.** The paths `<root>/runs` and `<root>/runs/<space>` and the reading of an address from a marker name are built in the layout module, like every other path.
- **L4.** The listing uses the helpers that are there for a look and a read. It needs one new helper in the same module: it hands every entry of a folder to its caller, one at a time, with the name and the kind of the entry, and keeps none of them; it tells a path at which nothing is from an empty folder; it gives a name that is not UTF-8 in a form that can be counted (HF4); and the switch counts it as one call, with the error `StorageError::ListFolder`. The helper `list` of 110, which collects the entries, stays for the code that uses it. The test build also gets a way to read the number of calls that the switch has counted since it was set.
- **The switch and the blocking thread.** The switch of L4 lives in the store value and is not `Sync`. A pass that runs on a blocking thread therefore uses a helper value of its own; in a build without `cfg(test)` such a value has no state. So the switch and its count reach the pass only when the call is made outside a runtime, and the unit tests that use them for the pass call the store that way. The documents are always read through the helper value of the store (HT2).
- **The pass and what a folder listing gives.** The pass relies on one property of a folder listing that no statement of section 7 names: one listing returns every entry that nobody touches during it exactly once, also while other entries of the same folder are created, renamed or removed. That happens in the product: the daemon creates runs and removes markers on its own thread while a pass runs on the blocking thread, and 113 will rename run folders. The statements about what a page holds take the candidates to be what the folders hold, and in a folder that changes while it is listed that is true of the entries that nobody touches only by this property: the account of a page (HO5) and the promise of a walk that every run which stays comes once (HO8, as HO9 carries it to a data root that changes) rest on it (assumption A15). Two things do not rest on it. An address that the pass meets twice is kept once: the selection takes a second offer of an address it holds as no offer, so HO1 and HU1 hold on any file system. And an entry that is gone when the helper of L4 asks for its kind, which on some file systems is a call of its own, is passed over like a folder that is gone when it is listed (HD7): it is not handed on, and it is no refusal of the listing.

The names of the private modules and files are the developer’s. A layout that keeps this task apart from the files that 112 and 113 will edit: the trait and its values in a file of their own next to `store.rs` and `workflow_store.rs`, the implementation in a file of its own below `src/file/`, with its unit tests beside it, and the helper that runs a closure on a blocking thread as a small private function that 112 can call.

## 5. Interface

Everything below is exported from the crate root. A path in an error or in a report is a `String` (L5).

### 5.1 Values

```rust
/// How many addresses beyond one page and its look-ahead one call of `list_runs` examines.
pub const RUN_LIST_SLACK: u32 = 32;

/// Whose runs a listing covers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunScope {
    /// The runs of one workflow, whether or not the workflow is still accepted.
    Workflow { space: SpaceName, workflow: WorkflowName },
    /// The runs of every workflow of these spaces. The empty set gives the empty page.
    Spaces(BTreeSet<SpaceName>),
}

/// One page of the run list is asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunQuery {
    /// Whose runs.
    pub scope: RunScope,
    /// `true`: only runs that are not finished. `false`: every run.
    pub active_only: bool,
    /// Only the runs that follow this address in the order of `RunRef::list_order`.
    /// A run with this address need not exist.
    pub after: Option<RunRef>,
    /// The most runs in the page. The store takes 0 as 1 and everything above
    /// `pero_contracts::api::MAX_RUN_LIST_LIMIT` as that number.
    pub limit: u32,
}

/// One page of the run list, and what the listing met beside it.
#[derive(Debug)]
pub struct RunPage {
    /// The runs of the page and the cursor, in the type that `run_list` answers with.
    pub answer: RunListResponse,
    /// `true` when the page ended because the store had examined as many addresses as one
    /// call may, and not because the page was full or the list was over. `answer.next` then
    /// names where the page ended, and nothing says whether a run follows it.
    pub cut: bool,
    /// The addresses in the range of this page that are no run that can be listed, each with
    /// the reason, in the order of the list.
    pub unlisted: Vec<UnlistedRun>,
    /// What the listing met in the folders it listed that is not what the layout has there.
    pub foreign: ForeignEntries,
}

/// An address that the listing found and could not list.
#[derive(Debug)]
pub struct UnlistedRun {
    /// The address: read from the name of a run folder or of a marker.
    pub run: RunRef,
    /// Why no summary of it is in the page.
    pub error: UnlistedRunError,
}

/// The entries that are not what the layout has in their place.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ForeignEntries {
    /// How many of them one call met. It stops at `u32::MAX`.
    pub count: u32,
    /// The path of one of them: the least by the order of the bytes of the path.
    /// `None` exactly when `count` is 0.
    pub first: Option<String>,
}
```

`RunRef`, `RunListResponse`, `RunSummary` and `MAX_RUN_LIST_LIMIT` are those of `pero_contracts::api`; `SpaceName`, `WorkflowName` and `RunId` those of `pero_contracts`.

### 5.2 The interface for the run list

```rust
/// The interface for the run list. A read: it needs no ownership and changes nothing.
pub trait HistoryStore {
    /// One page of the run list of the query: the runs in the order of
    /// `RunRef::list_order`, the newest first.
    ///
    /// A run that cannot be listed is not an error of the call: it is in `unlisted`.
    async fn list_runs(&self, query: &RunQuery) -> Result<RunPage, ListRunsError>;
}

impl HistoryStore for FileStore { /* section 7 */ }
```

`FileStore` gets no new public method and no new public member, and `FileStore::new` and `data_root` are unchanged.

### 5.3 Errors

```rust
/// Why an address is not a run that the list can show.
#[derive(Debug, thiserror::Error)]
pub enum UnlistedRunError {
    /// A run folder or a marker is there, and no run state: the run does not exist (110, Q4).
    #[error("the run has no run state: nothing is at {path}")]
    NoRunState { path: String },
    /// The run state is there and the run context is not.
    #[error("the run has no run context: nothing is at {path}")]
    NoRunContext { path: String },
    /// Something that is no folder is where a folder on the way to the run should be.
    #[error("the entry {path} is not a folder")]
    NotAFolder { path: String },
    /// Something that is no regular file is where a document of the run should be.
    #[error("the entry {path} is not a regular file")]
    NotAFile { path: String },
    /// The file is there and is not a document of its kind that this build reads.
    #[error("the file {path} cannot be used")]
    Document { path: String, #[source] source: pero_contracts::state::ReadError },
    /// The document is whole and names another run than its place.
    /// `kind` is `StateFile::KIND` of the document: `run state` or `run context`.
    #[error("the {kind} in the file {path} belongs to another place")]
    Misplaced { path: String, kind: &'static str },
    /// The storage refused a look or a read for this run.
    #[error(transparent)]
    Storage(#[from] StorageError),
}

/// Why a listing gave no page.
#[derive(Debug, thiserror::Error)]
pub enum ListRunsError {
    /// Something that is no folder is at `<root>/runs` or at `<root>/active`.
    #[error("the entry {path} is not a folder")]
    NotAFolder { path: String },
    /// The pass over the folders did not finish on its thread.
    #[error("the listing of the runs did not finish")]
    Worker { #[source] source: tokio::task::JoinError },
    /// The storage refused a look or a listing of a folder.
    #[error(transparent)]
    Storage(#[from] StorageError),
}
```

A variant marked `transparent` prints the message of the `StorageError` it holds and has that error’s cause as its source. `NoRunState`, `NoRunContext`, both `NotAFolder`, `NotAFile` and `Misplaced` have no source. The messages of `Document` and of `Misplaced` are those of `ReadStateError` of 110. No enum is `#[non_exhaustive]`, and `StorageError` keeps its six variants.

## 6. Layout

This task adds nothing to the data root. What a listing looks at, lists and reads, with `<root>` and the three name texts as in section 6 of 110:

| Path | What the listing does with it | Mode |
| --- | --- | --- |
| `<root>/runs` | A look | Both |
| `<root>/runs/<space>` | A look; listed in the history mode when the scope is a set of spaces | Both |
| `<root>/runs/<space>/<workflow>` | A look when the scope is one workflow or the mode is active; listed in the history mode | Both |
| `<root>/runs/<space>/<workflow>/<run id>` | Known from the listing above it in the history mode; a look in the active mode, and in the history mode only when its `run.json` is missing | Both |
| `…/<run id>/run.json` | A look and a read | Both |
| `…/<run id>/context.json` | A look and a read | Both |
| `<root>/active` | A look, and listed | Active |
| `<root>/active/<space>.<workflow>.<run id>.json` | Its name is read from the listing. The file is never opened | Active |

Nothing else is touched: no `workflow.yaml`, nothing below `steps`, nothing below `<root>/workflows`, and `<root>/runs` itself is never listed. A *look* is `symlink_metadata`: it follows no link.

The *history mode* is a query with `active_only: false`, the *active mode* one with `active_only: true`.

## 7. Behaviour

“The call” is one call of `list_runs` on a `FileStore`. An error named without its enum is a variant of `ListRunsError` for the call and of `UnlistedRunError` for one run. `L` is the effective limit of HS1 and `W` the window, `L + 1 + RUN_LIST_SLACK`. “Follows” and “in order” mean the order of `RunRef::list_order`: `b` follows `a` when `a.list_order(&b)` is `Less`. `RUN(r)` and `CONTEXT(r)` are the paths of `run.json` and of `context.json` of the run `r`, and `DIR(r)` is its run folder. Where a statement says “nothing is changed”, the tree below the data root, compared with `pero_acceptance::tree`, is the same before and after the call.

### General

- HG1. Every name of section 5 can be imported from the crate root, and the crate has no public module.
- HG2. `HistoryStore` has no supertrait and no `Send` or `Sync` bound. A function `async fn f<S: HistoryStore>(store: &S)` can call `list_runs`, a function with the bound `S: RunStore + WorkflowStore + HistoryStore` can call the methods of all three, and an `Rc<FileStore>` can be moved into a task started with `tokio::task::spawn_local` on `#[tokio::test(flavor = "local")]` and used there.
- HG3. Outside every runtime the future of `list_runs` is ready at its first poll. On a runtime it waits once, for the pass of HT1.
- HG4. The call reads no clock, starts no process, sends no signal, opens no network connection, uses no randomness, logs nothing and prints nothing.
- HG5. The call creates nothing, writes nothing and removes nothing: nothing is changed, and a data root that did not exist before it does not exist after it. It removes no marker, also not one that it reports.
- HG6. The store keeps nothing of the history: no index, no cache and no count, in memory or in a file. `FileStore::new` reads nothing; every call reads what the folders and the files hold at that moment; a second `FileStore` over the same data root gives the same page as the first; and the call needs no ownership (110, Q2).
- HG7. The call touches only the paths of section 6. In the history mode it works the same whatever is at `<root>/active` and at `<root>/workflows`, also when they are plain files; in the active mode, whatever is at `<root>/workflows`.
- HG8. Of a run, the call reads `run.json` and `context.json` and nothing else. The content of a marker is never read (110, M3): a marker that is empty or names another run in its content is the marker of the run in its name. A run without `workflow.yaml` and without the folder `steps` is listed like any other.

### The query

- HS1. The effective limit `L` is `query.limit` raised to 1 when it is 0 and lowered to `MAX_RUN_LIST_LIMIT` (500) when it is above it.
- HS2. With `RunScope::Workflow { space, workflow }` the list holds runs of that workflow of that space and no other. With `RunScope::Spaces(set)` it holds the runs of every workflow of every space of the set. For the empty set the result is the empty page of HO7, and no file operation is made, whatever is at the data root.
- HS3. The store does not ask whether a workflow is accepted or a space is configured: the runs of a workflow that was removed, or that `WorkflowStore` never knew, are listed (013, B9), and a space or a workflow without a folder below `runs` has no runs and is no error.
- HS4. With `after`, the page and its reports hold only addresses that follow `after`. The address need not name a run, need not be in the scope, and is compared by `list_order` alone: an address with the run id of a run of the list and another space or workflow name falls before or after that run as V1 of 013 says.

### The folders of the history

These statements hold in the history mode.

- HD1. `<root>/runs` is looked at first. When nothing is there, the result is the empty page of HO7. When something is there that is not a folder, a link to a folder included, the call ends with `NotAFolder { path }`.
- HD2. For every space of the scope, `<root>/runs/<space>` is looked at, and for the scope of one workflow `<root>/runs/<space>/<workflow>` after it. Where nothing is, there are no runs. Where something is that is not a folder, there are no runs either, and the entry is foreign (HF1) with that path.
- HD3. In the scope of a set of spaces, the workflows of a space are the entries of `<root>/runs/<space>` that are folders and whose name `WorkflowName` accepts. Every other entry is foreign, unless HD5 passes it over.
- HD4. In the folder of a workflow, the *candidates* are the entries that are folders and whose name `RunId` accepts, each with the address that its space, its workflow and its name give. Every other entry is foreign, unless HD5 passes it over: a file, a link, also when its name is a run id, and a folder whose name is no run id, such as `2026-13-40T25-61-61Z_k7f2`.
- HD5. An entry whose name starts with a dot is passed over in every folder that the call lists, `active` included: it is no candidate, it is not foreign, and it is never opened.
- HD6. The order of the looks is from the data root down: `runs`, then the space, then the workflow, and a folder is listed after the look that found it. In which order the spaces of a set and the workflow folders of a space are visited is not defined.
- HD7. A folder that is gone when it is listed, after the look found it, gives no entries and is no error.

### The markers

These statements hold in the active mode.

- HA1. `<root>/active` is looked at first. When nothing is there, the result is the empty page of HO7. When something is there that is not a folder, the call ends with `NotAFolder { path }`.
- HA2. The candidates are the entries of `active` that are regular files, whose name is `<space>.<workflow>.<run id>.json` with texts that `SpaceName`, `WorkflowName` and `RunId` accept (110, M2), and whose address is in the scope. A marker of a run outside the scope is no candidate and is not foreign. Every other entry is foreign, unless HD5 passes it over: a folder or a link with a marker name, and any other name.
- HA3. Nothing below `<root>/runs` is listed in the active mode.

### The order and the page

- HO1. `answer.runs` is in order, and no address is in it twice.
- HO2. `answer.runs` holds at most `L` runs.
- HO3. Let `C` be the candidates of the call that follow `after`, in order, and `E` the first `W` of them, or all of them when they are fewer. The call examines the members of `E` in order, as HE1 to HE7 say. Examining a candidate has one of three outcomes: it is *listed*, with a summary; it is *unlisted*, with a reason; or it is *passed over*, with neither. The call stops examining when it has found `L + 1` listed runs.
- HO4. The page ends in one of three ways:
  1. *Full.* The call stopped at the listed run number `L + 1`. `answer.runs` holds the first `L` listed runs, `answer.next` is the address of the last of them, and `cut` is `false`.
  2. *End.* The call examined every member of `E` without stopping, and `C` has no member beyond `E`. `answer.runs` holds every listed run found, `answer.next` is `None`, and `cut` is `false`.
  3. *Cut.* The call examined every member of `E` without stopping, and `C` has more members than `W`. `answer.runs` holds every listed run found, which can be `L` runs, fewer or none; `answer.next` is the address of the last member of `E`, whatever its outcome was; and `cut` is `true`.
- HO5. The *range* of a page is every candidate that follows `after` and does not follow `answer.next`; without `next`, every candidate that follows `after`. A page is the exact account of its range: `answer.runs` are the listed candidates of the range, and `unlisted` are the unlisted candidates of the range, both in order. So an unlisted candidate that the call examined beyond `next`, before it found the run number `L + 1`, is not reported by this page: the next page reports it.
- HO6. When `cut` is `false`, B11 of 013 holds as it is written: `next` is present exactly when at least one more run that can be listed follows the last run of the answer, and it is then the address of that last run. A page is cut only when more than `RUN_LIST_SLACK` candidates of `E` are unlisted or passed over.
- HO7. The *empty page* is `answer.runs` empty, `answer.next` `None`, `cut` `false`, `unlisted` empty and `foreign` with the count 0.
- HO8. In a data root that does not change, calls that start without `after` and continue with the `next` of the page before, with the same scope and mode and any limits, end with a page without `next` after a finite number of calls. Together their `answer.runs` hold every run of the scope and mode that can be listed, each once, in order, and their `unlisted` hold every candidate that cannot, each once, in order.
- HO9. A walk through pages is not a picture of one moment. A run that is created while a walk is under way has the latest start time, so its address is before the cursor and it is not in the later pages; a run that is removed is not in them either; and no address is ever in two pages, because every page holds only addresses that follow its `after`.

### Examining a candidate

- HE1. In the history mode the call looks at `RUN(r)`. In the active mode it first looks at the four folders on the way, in this order: `<root>/runs`, `<root>/runs/<space>`, `<root>/runs/<space>/<workflow>` and `DIR(r)`; a path that a look of this call has found to be a folder is not looked at again. Where nothing is, the candidate is unlisted with `NoRunState { path: RUN(r) }`; where something is that is no folder, with `NotAFolder { path }` and the path of that entry. Then it looks at `RUN(r)`.
- HE2. When a regular file is at `RUN(r)`, it is read with `RunState::from_json`. When something else is there, a folder or a link, the candidate is unlisted with `NotAFile { path: RUN(r) }`. When nothing is there, or the file is gone at the read: in the active mode the candidate is unlisted with `NoRunState { path: RUN(r) }`; in the history mode the call looks at `DIR(r)`, and the candidate is passed over when nothing is there and unlisted with `NoRunState { path: RUN(r) }` when anything is.
- HE3. A file at `RUN(r)` that is empty, cut short, not JSON, not a run state or holds an unknown member gives `Document { path, source }` with `ReadError::Invalid`; one with a newer format version gives `Document` with `ReadError::Unsupported`. A run state that is whole and whose space, workflow or run id differs from the address gives `Misplaced { path: RUN(r), kind: "run state" }`.
- HE4. In the active mode, a run state that is whole, names its place and has a finished status makes the candidate passed over: its context is not read. This is the marker that 110 removes after the finished state (W4), seen in between or left by a death of the daemon (K2).
- HE5. Then the call looks at `CONTEXT(r)`. A regular file is read with `RunContext::from_json`: `Document` and `Misplaced { path: CONTEXT(r), kind: "run context" }` as in HE3. Something else gives `NotAFile { path: CONTEXT(r) }`. Nothing there, or a file that is gone at the read, gives `NoRunContext { path: CONTEXT(r) }`.
- HE6. When the storage refuses a look or a read of HE1 to HE5, the candidate is unlisted with `Storage` holding `StorageError::Inspect { path }` or `StorageError::Read { path }`, and the call goes on with the next candidate.
- HE7. Otherwise the candidate is listed, with `RunSummary::new(&state, &context)`. Nothing else is compared or checked: not the status in the history mode, where each of the six is listed; not `started_at` of the two documents or the time in the run id; not the workflow copy. The first reason found is the one reported: a run whose two documents are both damaged is reported for its run state.

### What is reported beside the page

- HU1. `unlisted` is in order; no address is in it twice; and no address of `unlisted` is in `answer.runs`. It holds at most `W` entries, so at most 533.
- HU2. An unlisted candidate and a candidate that is passed over do not count toward the limit and never end the call with an error.
- HF1. An entry is *foreign* when HD2, HD3, HD4 or HA2 says so. `foreign.count` is the number of foreign entries that the looks and the listings of this call met, and `foreign.first` is the path of the one whose path is the least in the order of its bytes.
- HF2. The count covers everything that the call lists, whatever `after` and the limit are: in a data root that does not change, every page of a walk reports the same `foreign`. In the active mode only the entries of `active` can be foreign.
- HF3. A foreign entry is never opened, never followed and never changed, and it never ends the call with an error.
- HF4. An entry whose name is not UTF-8 is foreign, unless its first byte is a dot. In `first`, what is not UTF-8 in its name is written as the character U+FFFD.
- HF5. The listing follows no link below the data root (D11). It lists only a path that a look or a listing of the same call showed to be a folder, and it reads only a path that a look of the same call showed to be a regular file. The data root itself may be reached through a link (110, F2). A look and the operation after it are two steps: an entry that someone swaps between them is not noticed.

### The storage and the thread

- HR1. When the storage refuses a look of HD1, HD2 or HA1, the call ends with `Storage(StorageError::Inspect { path })`; this is what a data root that is a plain file gives, with the path `<root>/runs` or `<root>/active`. When it refuses the listing of a folder, the call ends with `Storage(StorageError::ListFolder { path })`. An `Err` carries no page.
- HT1. When the call is made on a Tokio runtime, that is, when `tokio::runtime::Handle::try_current()` succeeds, the looks and the listings of HD1 to HD7 and of HA1 to HA3 run in one task that the call starts with `spawn_blocking` on that runtime and waits for. A call starts at most one such task, and none for the empty set of HS2.
- HT2. The examination of HE1 to HE7 runs on the thread that polls the future, after the pass, from its first look to the return of the call without a point at which the future waits. So no other task of the thread runs in the middle of it, and a method of `RunStore` on the same thread is either wholly before it or wholly after it (110, G3).
- HT3. Outside a runtime the pass runs on the calling thread too (HG3).
- HT4. When the task of HT1 does not finish, because it panicked or the runtime is shutting down, the call ends with `Worker { source }`.
- HT5. A future that is dropped while its pass runs changes nothing: the pass ends on its thread and its result is dropped. A later call is not affected.
- HT6. The page of a call does not depend on whether it was made on a runtime or outside one.

### What other writers can leave

- HC1. A run of the same daemon is never seen half made (HT2): the pass may see its folder or its marker early, and the examination then finds the whole run. A run whose folder appears after its workflow folder was listed is not in the page.
- HC2. A candidate that is gone when it is examined, because a second process such as `pero prune` removed its folder in between, is passed over (HE2). The page is what a call a moment later would have given.
- HC3. A removal that is not one step can be seen in the middle: a run folder that has lost its `run.json` and is still there is reported with `NoRunState`, and one that has lost its `context.json` with `NoRunContext`. The same reports stand for what a death of the daemon inside `create_run` leaves (110, K1). The listing cannot tell the two apart; section 12 says what 113 does so that a removal is one step for every reader.
- HC4. After a crash of the whole machine (110, K5) a document can be empty or cut short: its run is unlisted with `Document`, and every other run of the page is listed.

### Bounds and cost

`n` is the number of candidates that follow `after`.

- HB1. The call lists every folder of its scope once and no folder twice: the folder of the workflow for the scope of one workflow; for a set of spaces, every space folder that is there and every workflow folder in it; and `active` alone in the active mode. It makes at most 3 looks before that in the scope of one workflow, 1 plus the number of spaces in the scope of a set, and 1 in the active mode.
- HB2. The call examines at most `min(n, W)` candidates, so at most 533. For one candidate it makes at most 2 looks and 2 reads, and in the active mode before them one look for every folder of HE1 that the call has not yet found to be a folder. So one call reads at most 1 066 documents.
- HB3. In a data root without foreign, unlisted and passed-over entries the number of file operations is exact:
  - history, one workflow whose folder is there: `4 + 4 × min(n, L + 1)`, which is 3 looks, 1 listing and for each examined run 2 looks and 2 reads. That is 208 for the limit 50 and 2 008 for the limit 500 when at least `L + 1` runs follow `after`, however many more the workflow has;
  - history, a set of spaces with `runs` there: 1, plus 1 for every space of the set, plus for every space folder that is there 1 and the number of its workflow folders, plus `4 × min(n, L + 1)`;
  - active, with `active` there: `2 + f + 5 × min(n, L + 1)`, where `f` is 1 plus the number of different spaces plus the number of different workflows among the examined candidates, a workflow being a space and a name;
  - nothing at `runs`, or at `active` in the active mode: 1.
- HB4. Beside the page that it returns, the call holds at most `W` addresses, and for the scope of a set of spaces the names of the workflow folders of one space at a time. It never holds the names of the runs of a workflow: what it needs of a workflow folder does not grow with the number of entries in it.
- HB5. The store gives no bound for the length of a folder. The time of the pass is linear in the number of entries of the folders it lists, and every page of a walk pays it again (assumption A1 and `notes.md` have the measurements).

### Workspace

- HX1. The manifest of the crate is the one of section 4, and the source follows L1 to L5 as section 4 has them.
- HX2. `scripts/check.sh` passes, and Cargo prints no warning about an unused dependency.
- HX3. Nothing in `crates/pero`, `crates/pero-contracts`, `crates/pero-platform`, `tests/acceptance/src` or `tests/acceptance/Cargo.toml` changes, no file of an acceptance target of another task changes, and the frozen acceptance tests pass unchanged.
- HX4. `Cargo.lock` gets no new package: its only change is the line `"tokio",` in the entry of `pero-state`.
- HX5. No public item of 110 and 111 changes: the signatures of `RunStore`, `WorkflowStore` and `FileStore`, their values and their error enums are as they were, and so is every statement of their specifications except the one sentence of L2. `src/file/workflows.rs` and its tests are not edited.

## 8. Examples

`team/portal-export` is the workflow of all examples, `r(n)` is its run with the id `2026-12-10T03-00-00Z_0000` plus `n` minutes, and every page is asked for with the scope of that workflow unless the example says otherwise.

**E1, a walk.** The runs `r(0)` to `r(4)` exist, all finished. The limit is 2.

| `after` | `answer.runs` | `answer.next` | Read |
| --- | --- | --- | --- |
| none | `r(4)`, `r(3)` | `r(3)` | `r(4)`, `r(3)`, and `r(2)` to know that a run follows |
| `r(3)` | `r(2)`, `r(1)` | `r(1)` | `r(2)`, `r(1)`, `r(0)` |
| `r(1)` | `r(0)` | none | `r(0)` |

Every page lists the one folder once and makes 3 looks; the first two make 12 more operations for their three runs, the last one 4.

**E2, a set of spaces.** The six addresses of section 8 of 013, V1, exist in the spaces `a`, `b` and `z`. A page for the set `{a, b, z}` with the limit 50 holds the six in the order shown there: the run id decides first, later ids first; `2026-12-10T03-00-02Z_k7f2` exists three times and comes as `a/v`, `a/w`, `b/w`. A page for `{b, nowhere}` holds the one run of `b`.

**E3, a damaged run and a leftover.** `r(0)` to `r(5)` exist; `run.json` of `r(3)` is empty; and `DIR(r(6))` is an empty folder, what a death of the daemon at the start of a creation leaves. The limit is 2.

| `after` | `answer.runs` | `answer.next` | `unlisted` |
| --- | --- | --- | --- |
| none | `r(5)`, `r(4)` | `r(4)` | `r(6)`: `NoRunState` |
| `r(4)` | `r(2)`, `r(1)` | `r(1)` | `r(3)`: `Document`, `Invalid` |
| `r(1)` | `r(0)` | none | none |

The first page examined `r(6)`, `r(5)`, `r(4)`, `r(3)` and `r(2)`: it found the third run at `r(2)` and so knows that `next` is true. It does not report `r(3)`, which lies beyond its `next`; the second page does.

**E4, a cut page.** `r(0)`, `r(1)` and `r(2)` exist, and 40 newer run folders, `r(10)` to `r(49)`, have no `run.json`. With the limit 2 the window is 35.

| `after` | `answer.runs` | `answer.next` | `cut` | `unlisted` |
| --- | --- | --- | --- | --- |
| none | none | `r(15)` | `true` | 35: `r(49)` to `r(15)` |
| `r(15)` | `r(2)`, `r(1)` | `r(1)` | `false` | 5: `r(14)` to `r(10)` |
| `r(1)` | `r(0)` | none | `false` | none |

With the limit 10 the window is 43 and holds all 43 candidates: one page with the three runs, no `next`, `cut` `false` and 40 unlisted.

**E5, runs that are not finished.** `r(0)` is finished, `r(1)` is running and `r(5)` is queued. A page with `active_only` holds `r(5)` and `r(1)`. It looked at `active` and listed it, looked at `runs`, `runs/team` and `runs/team/portal-export` once, and for each of the two runs looked at its folder and at its two documents and read them: 15 operations, whatever the history holds.

**E6, foreign entries.** In the folder of the workflow, beside three runs, are a file `notes.txt`, a folder `not-a-run-id`, a link whose name is a run id and that leads to a run folder of another workflow, and a file `.DS_Store`. A page holds the three runs, `unlisted` is empty, and `foreign` is the count 3 with the path of the link, whose name sorts first. Nothing of the other workflow is read.

## 9. How it is tested

- The acceptance tests (kind A in `test-cases.md`) are one new target, `tests/acceptance/tests/state_history/`. They call `pero-state` in process, in a `tempfile::tempdir()` whose path is resolved once with `canonicalize()`, over the folder `data` in it. They start no `pero` process and use no clock, no network and no sleep; `ManualClock` is not needed, because nothing of this task reads a time.
- A state is built through `RunStore` where the store can make it: `create_run` and `write_run_state`. What only a crash, a person or a second process can leave is built by hand with `std::fs`: a folder without a run state, a damaged document, a link, a foreign name, a marker without a run. The 520 runs of the largest page are built by hand too, two small files each.
- Most calls are made outside a runtime, through one poll that must be ready (HG3). A few are made under `#[tokio::test(flavor = "local")]`, where the pass runs on a blocking thread (HT1, HT6). No test waits for real time: a test on a runtime awaits the call, which is the wait for an event of its own process.
- The cost of a page is checked in unit tests (kind U) by counting the calls of the helpers of L4, never by time, and the bound on memory by a unit test of the selection and by reading (kind R).
- That the pass leaves the calling thread is checked by a unit test of the helper, which compares thread ids, and by reading.
- No test changes permissions, and no case freezes a behaviour that 112 or 113 is expected to change: the tests assert what a listing returns, never the list of names that the crate exports, and nothing about the methods of 110 for a link.

## 10. Dependencies

| Crate | Table | Why |
| --- | --- | --- |
| `tokio`, feature `rt` | `[dependencies]` | `Handle::try_current`, `Handle::spawn_blocking`, `JoinError` (D13, D14). It is the runtime of the workspace, in the list of the root manifest and in the lock file; no feature of it is turned on that another crate of the binary does not already use |
| `tokio`, features `macros` and `rt` | `[dev-dependencies]` | The unit test of the helper of HT1, under `#[tokio::test(flavor = "local")]` |

No crate outside `[workspace.dependencies]` is used, and the binary gets no new package. The features `full` and `rt-multi-thread` are not turned on.

## 11. Files this task may touch

Developer:

- `crates/pero-state/Cargo.toml`: the two lines of section 4.
- `crates/pero-state/src/`: new files for the trait, the implementation and its unit tests; and additions to `lib.rs` (re-exports, the crate documentation), `error.rs` (the two enums), `file.rs` (a module line, and what the new module needs of the store value), `file/io.rs` (the helper of L4 and the reading of the count) and `file/layout.rs` (the paths of L3). Not `src/file/workflows.rs` and not `src/file/workflows/tests.rs`.
- `Cargo.lock`: the one line of HX4.
- `tasks/114-state-history/notes.md`.

Acceptance test author: `tests/acceptance/tests/state_history/` (new), and the list of the tests in `tasks/114-state-history/notes.md`.

Designer: `tasks/114-state-history/spec.md`, `test-cases.md`, `notes.md`, and the section `## 114-state-history` of `docs/open-questions.md`.

## 12. Split and notes for other tasks

### Split

None. The task is one trait with one method, about 700 lines of code with their unit tests and one acceptance target; a reviewer can read it in one session.

### Contracts

One small task is proposed, and the main session has put it on the board as `021-contracts-run-list-next`: it depends on 013, and 151 depends on it. It rests on assumption A2, which stands until the person says otherwise; if the person refuses A2, there is no contracts task.

- **What.** B11 of 013 and the two comments of `RunListResponse::next` and `RunListRequest::after` say that `next` is the last run of the answer and is present exactly when a run follows. A cut page (HO4) has a `next` that is the address at which the answer stopped, may hold fewer runs than the limit, also none, and does not promise that a run follows. The task rewords the statement and the two comments: “`next` is present when the answer did not reach the end of the list, and names where it stopped; send it as `after`. An answer can hold fewer runs than the limit and still have `next`.” No type, no member and no byte of the wire format changes, and a client that follows `next` until it is absent needs no change. The two comments are also the descriptions of the two members in the published schema of `run_list` (013, K1), so that text changes with them; no frozen test holds it (design review 1, finding 8). In passing, the note of 013, section 11, “at most 1 000 files”, can become 1 002 (A12).
- **The order.** 114 first, and it does not wait: it changes no contract, and nothing of it reaches the wire. Then 021. Then the design of 151.
- **Until B11 is reworded.** No command sends a cut page. B11 is a rule for the answer of the command and has no exception, and the `answer` of a cut page breaks its letter in three ways: a `next` with no run in the answer, a `next` that is not the last run of the answer, and a `next` that promises no run. The store may return such a page, because it says `cut` beside it; `page.answer` is the answer of the command only when `cut` is `false` (D3). Until 021 is merged, and for good if the person refuses A2, 151 keeps B11 itself: while a page is cut, it calls the store again with `after` set to `answer.next` and joins the pages, up to a bound of its own, and beyond that bound it answers `internal`. The store and its frozen tests are the same with either answer of the person.
- **How often.** Not only a damaged data root shows the difference: a full disk and a cleanup beside the daemon lead to cut pages in ordinary use (D7).

### Notes for other tasks

- **112-state-logs.** The crate depends on Tokio after this task, and the private helper that runs a closure on a blocking thread, or in place outside a runtime, is there for the reading of a large log. The files of this task are its own; 112 adds to `lib.rs`, `error.rs`, `file/layout.rs` and `file/io.rs` as this task does.
- **113-state-prune.**
  1. `list_runs` is not the walk for a cleanup: it gives the newest first, and every page pays one pass over the folders, so walking 100 000 runs through it lists the folder 200 times. A cleanup needs the oldest runs and can choose them from names alone: the run id holds the start time. Give it a walk of its own behind the store interface, with the rules of this task for what is a run folder (HD4, HD5, HF5).
  2. Make a removal one step for every reader: rename the run folder, inside its workflow folder, to a name that starts with a dot, and remove what is in it afterwards. From the rename on `run_state` returns `None` (110, Q4) and the listing passes the folder over (HD5, HC2); a cleanup that dies in between leaves a dot name that the next cleanup removes. A removal file by file is seen by a listing as `NoRunState` or `NoRunContext` (HC3), which the daemon would log as damage.
  3. Never remove a run that has a marker, and decide by the run state and the marker, not by the age alone: the concept says that cleanup never touches active runs.
  4. The leftovers that only a cleanup can remove are two: a run folder without `run.json` that is old (110, K1), and a temporary file `.` + name + `.tmp` that is old (110, K4). A listing reports the first on every call until it is gone. A marker without a run is not among them. The daemon removes it, with `take_run` (110, T1), at its next start at the latest, and until then a listing with `active_only` reports it. A cleanup never writes or removes anything in `active`: it is a second process and cannot know what a daemon took, a marker without `run.json` is also what `create_run` has between its steps 4 and 8 (110, N5), and a run that is not finished and has lost its marker is not found by the daemon after a restart.
  5. Leave empty workflow and space folders below `runs` in place: removing one races with `create_run` of the daemon, and an empty folder costs a listing one operation.
  6. The question of the links that the changing methods of 110 and 111 follow (111, code review 1, finding 1) is still open for the crate. This task answers it for the listing (D11); a method that removes must not follow a link either, and the rule “seen to be a folder by a look of the same call” of HF5 fits it.
- **151-api-runs.**
  1. After `validate` and the access check: `scope` is `Workflow` when the request names `space` and `workflow`, `Spaces` of the one space when it names `space` alone, and `Spaces` of every space in which the caller has at least the level reader when it names none; `active_only` is `active_only()`, `limit` is `effective_limit()`, `after` is `after`. When `page.cut` is `false`, the answer of the command is `page.answer`, as it is. A cut page is item 3.
  2. `page.unlisted` and `page.foreign` are for the log of the daemon, not for the client. A damaged run in the newest page comes back with every call of every client, so log it in a way that does not flood: for example one line per call with the count and the first address and reason.
  3. A cut page is not sent while B11 of 013 reads as it does. “Contracts” above has the order of the tasks and what 151 does until 021 is merged, and for good if there is no 021: it joins pages of the store up to a bound of its own and answers `internal` beyond it. Design for it as for something that happens: a cut page is not rare (D7).
  4. A call starts at most one blocking task, so at most as many as the server holds requests (64 by 150, A6), and reads the documents of its page on the thread of the daemon: at most 1 066 small files, about 20 ms for the largest page on the machine of `notes.md`, about 2 ms for the default page. Both times were measured with every file in the cache of the system; nothing was measured cold, on a slow disk or on Linux, and old pages are what a cache does not hold. A client that asks for 500 runs at a time costs the daemon that much; the default limit is the cheap one.
  5. `run_show` uses the reading methods of 110. They follow a link at a document of a run; the listing does not (D11), so a run can be shown that is not listed.
- **202-engine-hooks-notify.** The run before a finished run, for the recovered notification, is a page of one workflow with `after` set to the address of the finished run and the limit 1: one pass over the folder of the workflow and 12 file operations when nothing in the way is damaged. The engine looks at `cut` and at `unlisted` before it takes `runs[0]` for the run before: the page can be cut, with no run and a `next` to go on from, and a damaged run that lies between the two is in `unlisted` and not in `runs`, so `runs[0]` can be an older run than the one before. If the page is too much per finished run of a workflow with a long history, the engine keeps the last status in memory; the store keeps nothing (HG6).
- **300-assembly, 301-failure-and-budget-tests.** `spawn_blocking` works on the `LocalRuntime` of the binary (measured, `notes.md`). The blocking threads of Tokio stay for 10 seconds after their work by default, each with a stack that is mostly not resident; an idle daemon has none. If the budget tests show them, the builder of the runtime can lower `thread_keep_alive` and `max_blocking_threads`. The documents of a page are read in one stretch on the thread of the daemon (D13, A9), and that stretch was measured only with a warm cache. If the budget tests or use show it, design review 1 (finding 3) names the way out: the reads can go to the blocking thread with the pass, and only a candidate that comes back without a run state is looked at again in place: that is the only thing a creation in progress can look like, because `run.json` is written last (110, N5). That is a change of this specification, not a choice of the developer.
- **Any task that makes a method of `RunStore` wait.** HC1 rests on G3 of 110: `create_run` runs from its first step to its last without a point at which its future waits, and so does the examination of a page (HT2). When either waits, a listing of the daemon can see a run of its own between the marker and `run.json` and report it as a leftover. A task that changes G3, or gives the interface a backend whose methods wait, says what becomes of HC1.
- **A later wave.** An archive of old runs can continue the list behind the folders: the cursor is an address, the order is total, and a `RunSummary` needs nothing that a row of the archive would not hold. Another backend implements `HistoryStore` with `unlisted` and `foreign` empty; the paths in them are texts for a person, as in the errors of 110.

## 13. Assumptions

Each is an entry of `docs/open-questions.md`, section `## 114-state-history`. Five are marked for the person, here and there: A1, A2, A5, A9 and A11, each with the consequence that design review 1 names for it in its section 3. A15 is new in iteration 2.

- A1. **For the person.** There is no index: one page costs one pass over the names of the folders of its scope, linear in the number of run folders (52 ms for 100 000 on the machine of `notes.md`), and every page of a walk pays it again. The retention of `pero prune` is what bounds it. The alternatives, an index file or run folders grouped by month, change the layout of 110 or add a second state to keep true, and can be decided later without changing this interface (D5). **Consequence:** the cost of a page has no bound but the retention, and there is no retention by default (130, A9), so a workflow that runs every minute has 525 000 run folders after a year and every page of its history then costs about a quarter of a second of one thread; the default request of an administrator, no space and no workflow, passes over every run folder name of the data root for each page, and a dashboard that shows the latest runs sends it often; and grouping the run folders by month changes the layout, which is cheap only before real data exists, so it should be decided before 300.
- A2. **For the person.** A page can be cut (D7): when more than 32 addresses within the window of one page cannot be listed or are gone, the store returns fewer runs than the limit, also none, and a `next` that promises no run, and says so in `cut`. The `answer` of such a page departs from the letter of B11 of 013, so no command sends it before the contracts task 021 of section 12 has made the contract say it; until then, and for good if the person refuses this assumption, 151 keeps B11 itself by joining pages. **Consequence:** the cut page will be seen in ordinary use, after a full disk or beside a cleanup (D7), so the answer to this assumption decides what the run list shows a client then: a short page with a `next` to follow, or the joined pages and, beyond the bound of 151, the error `internal`.
- A3. `RUN_LIST_SLACK` is 32: small beside the largest page, and enough for the few leftovers that single deaths of the daemon leave. It is no bound on what a data root holds within one window: more than 32 is an ordinary sight after a full disk (D7), and the page is then cut.
- A4. What cannot be listed is returned beside the page (D9), with seven reasons; a run folder without `run.json` is among them, though by Q4 of 110 it is no run, because the caller must learn of leftovers.
- A5. **For the person.** The listing follows no link below the data root (D11). A run folder that someone moved to another disk and linked back is not listed, and is counted as foreign; `run_show` would still show it, because the reading methods of 110 follow the link. If linked run folders should be supported, that is a decision for the whole crate, with 113. **Consequence:** a link at `runs` itself, for example to a larger disk, gives a daemon that starts and shows runs and fails every listing of the history (HD1), so one decision for the whole crate is needed, with 113.
- A6. Foreign entries are reported as a count and one path (D10), on every page.
- A7. A name that starts with a dot is passed over without a report (D12).
- A8. A candidate that is gone when it is examined is passed over without a report (HC2), and a marker whose run is finished too (HE4). A candidate that is passed over is in neither list of a page (HO3): where HO8 says that the `unlisted` of a walk hold “every candidate that cannot” be listed, it means the unlisted candidates, as HO5 has them.
- A9. **For the person.** The pass runs on a blocking thread and the documents are read in place (D13), and `pero-state` depends on Tokio for it (D14). **Consequence:** the largest page reads 1 002 files, 1 066 in a damaged root, in one stretch in which the daemon does nothing else: 20 to 27 ms as measured, on a fast disk with every file in the cache, while old pages are what a cache does not hold, the data root may be on a slow disk, nothing was measured cold or on Linux, and a reader may ask for 500 runs again and again. The other choice, the reads on the blocking thread, is in the note for 301 (section 12).
- A10. The scope of a listing without a space is a set of spaces that the caller passes (D2).
- A11. **For the person.** A refusal of the system for a folder of the scope fails the call (D15): one workflow folder that cannot be listed makes the listing of its space fail, loudly, until it is repaired. **Consequence:** it is the one place where a single entry below `runs/<space>` fails a call, and it fails the listing of its space and the default request of everyone who sees that space; the other choice is a third report beside the page, for the folders that could not be listed, with a page that lacks their runs.
- A12. The largest page reads 1 002 documents in a healthy root, two more than the note of 013 for 110 and 111 says, for the look-ahead of D6.
- A13. The store clamps the limit (D16).
- A14. The listing compares a document with its place and nothing else (HE7).
- A15. One listing of a folder returns every entry that nobody touches during it exactly once, also while other entries of the folder are created, renamed or removed (section 4, “The pass and what a folder listing gives”). The account of a page (HO5) and the promise of a walk (HO8, HO9) rest on it whenever a folder changes while it is listed. Design review 1 tested it on APFS, in 306 passes beside a second process that renamed, moved and created entries: no untouched entry was missed and none came twice. Nothing was tested on Linux. A page never holds an address twice all the same, and an entry that is gone when its kind is asked is passed over.
