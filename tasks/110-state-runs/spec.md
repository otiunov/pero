# 110-state-runs: specification

Design pass 1, iteration 1.

## 1. Scope

Board line: “State store, crate `pero-state`. The state store interface and the file implementation for runs: run folder, YAML copy, context file, run and step state with attempts, atomic writes, active run markers, ‘take the run if nobody owns it’.” It depends on 020, which is closed.

This task delivers, in the crate `pero-state`, which is empty today:

1. The interface for the state of runs, the trait `RunStore`: create a run, write its run state and its step states, read every document of a run, list the runs that are not finished, and take a run that nobody owns.
2. The file implementation, `FileStore`, over a data root.
3. The layout of two folders of the data root: `runs`, with one folder per run, and `active`, with one marker per run that is not finished.
4. The places of the files of a run that other parts write or read: the context file, the result file and the log of each attempt, and the output folder of a step. The store names them; it does not write them, except the context file.

The attempts of a step are members of its step state (012, `StepState::attempts`), so they are stored with that document. What the store adds for an attempt is the place of its result file and of its log.

Out of scope:

- **111-state-workflows:** the accepted copy of a workflow with its version and hash, the paused state, the last scheduled interval, the audit records and the listing of the run history. Section 12 says what this task leaves ready for it.
- **112-state-logs:** reading a step log. This task only names the file (section 6).
- **Removing anything of a run:** run folders, logs, outputs. `pero prune` (230) needs it, and no task on the board places it in this crate. Section 12 passes the question to the main session.
- **Replacing the stub store of the skeleton** (`crates/pero/src/store.rs` and its users). Task 300 does that. This task changes nothing in `crates/pero` (decision D18).
- **What the documents hold.** The run engine builds a `RunState`, a `RunContext` and a `StepState`; the store checks only that a document names the run it is stored for (D3).
- **Process liveness, signals, clocks.** The store uses none of them.
- **A flush to disk.** Every write goes through `pero_platform::write_atomic`, which flushes nothing (014, assumption B8, a decision the person may still overrule). What that means for runs is statement K5.
- Any change to `pero-contracts`, to `pero-platform` or to the acceptance test harness. Postgres and S3 (`docs/later.md`): nothing is built for them; D14 and D16 say how the interface stays open.

## 2. Decisions

Checked on 2026-12-28 with the pinned toolchain, in a throwaway prototype of the whole interface and of `FileStore` (about 700 lines) with 12 probe tests, on macOS on Apple silicon. Nothing ran on Linux. The crate has no code that differs between the two systems; where the two systems name the cause of a failure differently, the statements and the test cases name only the variant and the path. The probes are listed in `notes.md`.

| Measured on macOS, release build, three runs | Result |
| --- | --- |
| `create_run` of a run with 5 steps (7 folders and 9 files) | 1.8 to 2.1 ms a run |
| `write_step_state` | 0.19 to 0.20 ms a write |
| `write_run_state` with a finished status, which also removes the marker | 0.23 to 0.26 ms a run |
| `active_runs` with 100 markers | 0.11 to 0.12 ms |
| After a restart: take 100 runs of 5 steps and read all of each (run state, context, workflow copy with its hash, step states) | 19 to 22 ms for all of them |
| Crates added to the build | None |

| # | Decision | Choice | Reason | Follows from |
| --- | --- | --- | --- | --- |
| D1 | The shape of “the state store interface” | The public interface of `pero-state` is a small number of traits, one per subject, all implemented by the one value `FileStore`. This task defines `RunStore`. 111 and 112 add what they need, as traits of their own or as methods of `RunStore` | Three tasks build the interface, two of them possibly at the same time. A consumer names what it needs (`S: RunStore`), and a later backend implements the same traits. One trait that every task edits would make every task conflict with the others. | Concept “Build plan for the first version” (State store: “State interface and the file implementation”); `CLAUDE.md` “Design rules” (all state access goes through the state store interface), “Interfaces that wait”. Assumption A1 |
| D2 | How a run is addressed | `pero_contracts::api::RunRef`: space, workflow, run id | A run id is unique only among the runs of one workflow (010, A8; 013, A6). The type exists, and the API requests carry it, so the backend passes it on unchanged. | 013 specification, section 5 (`RunRef`); `CLAUDE.md` “Contracts” (a contract uses the base types) |
| D3 | What the store knows about a document | It stores and returns whole documents. It checks that a document names the run, the step and the attempt it is stored for, and, when a run is created, that its status is not finished, that no command has two states and that the workflow bytes have the hash the context names (D13). Nothing else: not the order of statuses, not the times, not the list of steps against the workflow. A write replaces the whole document | The meaning of the members belongs to the run engine (012, note for 200 to 203). A store that merged or judged documents would be a second place for that logic. | Concept “State files” (the files and their writer); 012 specification, section 10 (notes for 110: read and write only with `from_json` and `to_json`). Assumption A2 |
| D4 | Time | The store has no clock and takes no `Timestamp`: every time it stores is a member of a document that the caller built | Nothing in the store depends on the current time, so there is nothing for a test to control. | `CLAUDE.md` “Clock” (code that needs no time gets no clock) |
| D5 | Where a run lives | `runs/<space>/<workflow>/<run id>/` below the data root, with `workflow.yaml`, `context.json`, `run.json` and `steps/<step key>/state.json` | The concept asks for a folder per run, named by the run id, with a subfolder per step. The space and the workflow above it make the id unique and let the history of one workflow be listed from one folder (013, note for 110 and 111). It is the provisional layout of the skeleton, so the frozen tests of 020 already read it. | Concept “Run folder”, “State files”; 020 specification, A15; 013 specification, section 11. Assumption A3 |
| D6 | The files of an attempt | The result file and the log are one pair per attempt: `attempt-<n>.result.json` and `attempt-<n>.log` in the step folder | A result belongs to one attempt (012, note for 110): with one name per attempt a result that is there can never be the result of an earlier attempt, and “a result file exists: the step finished” stays true after a retry. A log is one file per attempt (015). | Concept “Process tracking” (a result file exists: the step finished), “Logs”; 012 and 015 specifications, notes for 110. Assumption A4 |
| D7 | The active run marker | One small file per run in the one flat folder `active`, named `<space>.<workflow>.<run id>.json`. The name is the address: listing the folder gives the runs, and no marker is opened. The content is the `ActiveRunMarker` document of 012 | “After a restart the daemon reads only these markers”: one folder listing answers it, whatever the size of the history. Names of spaces and workflows and run ids hold no dot, so the name splits in one way; it is at most 160 bytes long. A marker whose content was lost in a crash of the machine still names its run. The content is kept because 012 defines the document and the harness of 020 finds markers by content. | Concept “Process tracking” (a folder of active runs: a marker for each run still in progress); `CLAUDE.md` “Design rules” (after a restart only the markers). Assumption A5 |
| D8 | When a run exists | A run exists when its run state file exists. `create_run` takes the run id by creating the empty run folder, then writes the marker, then the files of the run, and the run state last | With that order a run that exists is complete and has its marker, whenever the daemon dies. What a death in the middle leaves is a marker without a run, which D11 clears. The other order would leave a run that is not finished and that no restart finds. | Concept “Process tracking” (a marker created at start), “State files” (a half-written file never exists, even if the daemon dies mid-write). Assumption A6 |
| D9 | When the marker goes | With the status. Writing a run state with a finished status (`success`, `failed`, `cancelled`) removes the marker, after the state is written. A run with any other status, `needs_attention` included, keeps its marker | “Removed at the end”. The store must not decide when a run ends, and the status already says it. So the marker and the status cannot disagree while the daemon runs, and the list of runs that are not finished (013, B9 to B11) is the list of markers. It follows that the finished run state is the last write of a run: what the hooks and the notification commands record is written before it. | Concept “Process tracking” (removed at the end), “State files” (run statuses), “Cleanup and retention” (cleanup never touches active runs); 013 specification, section 11. Assumption A7 |
| D10 | Who owns a run | A store value owns the runs it created and the runs it took. Only the owner writes a run. Ownership lives in the memory of the value and ends with the finished run state; nothing gives it up earlier. No file records an owner | 012 decided that no owner is stored in the first version (its A15): there is one daemon per data root, so after a restart nobody owns anything. Making the writes ask for ownership gives “take the run if nobody owns it” its meaning, keeps a finished run from changing, and is the rule a shared backend needs later, where a daemon that lost its claim must stop writing. | Concept “Build plan” (the operation “take the run if nobody owns it”); `CLAUDE.md` “Design rules” (one writer; no locks; no cluster mode); `docs/later.md`, “Option B” (claiming a run, lease), read for compatibility only. Assumption A8 |
| D11 | Taking a run | `take_run` has four answers: `Taken`, `Owned`, `NotActive`, and `Leftover` for a marker whose run does not exist, which it removes. It does not read the run state | A marker without a run is what a death inside `create_run` leaves (D8); nobody was told about that run, so the marker is cleared where it is found. Taking stays cheap and cannot fail on a damaged document: the caller reads the state next and decides. | Concept “Process tracking” (after a restart the daemon reads the markers and the folders of those runs). Assumption A9 |
| D12 | Reading | A document that is not there reads as `None`. A file that is there and cannot be used (empty, cut short, not this kind of document, of a newer format, or naming another run) is an error with the path. The store repairs nothing and keeps nothing in memory | 014 passed on: after a crash of the machine a file can be empty or cut short, and “an empty or shortened file is not a missing one”. The caller decides what a run with a damaged file becomes. | 014 specification, section 11 (“a file that cannot be read”); 012 specification, `ReadError`. Assumption A10 |
| D13 | The workflow copy | Its bytes are compared with `RunContext::workflow_hash` when the run is created and every time the copy is read | A YAML file that was cut short can still parse (014, design review 2, finding 13). The hash is recorded next to the copy, so the check costs one hash of a small file. | 014 design review 2, finding 13; concept “Run folder” (a copy of the YAML the run started with); `CLAUDE.md` “Hashing” |
| D14 | Paths in the interface | The trait gives the local places of a run: its folder, its context file, the folder of a step, the result file and the log of an attempt. They are strings | The daemon hands these paths to the wrapper, to steps (`PERO_CONTEXT_FILE`, the output folder) and to hooks (the path of the run folder), and only the store knows the layout. This does not tie the interface to the file backend: a run executes on the local disk with every backend, and logs and step files stay local files also with a database. | `CLAUDE.md` “Design rules” (only the daemon knows the file layout), “Paths”; concept “Parameters, context and variables”, “Workflow hooks”; `docs/later.md` (“A run executes on the local disk”; what stays as files), read for compatibility only. Assumption A11 |
| D15 | How the file store waits | It does not. Every method does its work in place with `std::fs`, and its future is ready at the first poll | State files are small, and the workspace decision says that reading and writing them is done in place. The trait is still `async`, for a backend that waits. | `CLAUDE.md` “Async runtime” (small state files in place), “Interfaces that wait” |
| D16 | Errors | One enum per kind of call (`CreateRunError`, `WriteStateError`, `ReadStateError`) and one for the storage below them (`StorageError`), with the path or the run in the fields and the cause as the source. A later backend adds its variants | The workspace decision. The enums are not `#[non_exhaustive]`, so a new backend breaks every `match` that must handle it. | `CLAUDE.md` “Errors” |
| D17 | How the task is tested | The acceptance tests call `pero-state` in process, in temporary folders. They start no `pero` process, use no `Sandbox`, no clock and no signal. A state that a crash would leave is built by hand in the folder, or, in unit tests, by a test-only switch that makes the file operations of the store fail from a chosen call on | The crate is a library without a command, and the stub of the skeleton stays in the binary (D18), so nothing of this task is reachable through the socket yet. | `CLAUDE.md` “Code rules” (tests work in temporary folders), “Tests and time”; 020 specification, notes for tasks that use the harness |
| D18 | The stub of the skeleton | It stays, unchanged, until 300. The layout of this task agrees with everything the frozen tests of 020 read: they find state files by content and wait for the marker of a finished run to be gone. Two things differ from the provisional layout of 020 (A15 there): the result file is `attempt-<n>.result.json` and not `result.json`, and markers exist | 020, D2 and D3: a part grows by addition, and the private stubs of `pero` are replaced in 300. No acceptance test knows the layout (020, note for 110), so neither difference is a finding against a frozen test. | 020 specification, section 10 (notes for 110 and 300) |
| D19 | One flat interface | Every public item is at the crate root; the modules are private | About fifteen names need no hierarchy, and 111 and 112 can add files without moving anything. | As 014, D15 |

Not decided here: how the engine uses the paths (200), what the inputs of a step are after a rerun (203), what a run with a damaged document becomes (212), who removes a run folder (section 12).

## 3. Changes outside the crate

- `tests/acceptance/Cargo.toml`: the acceptance test author adds one line under `[dev-dependencies]`, `pero-state = { workspace = true }`, and nothing else. The tests of this task are a new test target, the folder `tests/acceptance/tests/state_runs/` with a `main.rs` that lists its modules. No file in `tests/acceptance/src/` changes: the tests use the existing `pero_acceptance::tree` and `pero_acceptance::StateDocs` and keep their own helpers in their own folder.
- `Cargo.lock` changes in two entries, `pero-state` and `pero-acceptance`, and gets no new package (section 10).
- `docs/open-questions.md` gets the section `## 110-state-runs`.

The root `Cargo.toml` and `CLAUDE.md` do not change: `pero-state` is already a member and an entry of `[workspace.dependencies]`.

## 4. The crate

The manifest `crates/pero-state/Cargo.toml` after this task; only the two dependency tables are new:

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

[dev-dependencies]
tempfile = { workspace = true }

[lints]
workspace = true
```

Rules for the source. The developer arranges the private modules; a split that works is `lib.rs` (documentation and re-exports), `store.rs` (the trait and the values of section 5.1), `error.rs`, `file.rs` (`FileStore`), `file/layout.rs` (every path and the marker name) and `file/io.rs` (the file operations).

- L1. `src/lib.rs` declares no public module. It re-exports exactly the names of section 5, and its crate documentation says what the crate is for, that `RunStore` is the interface for runs, and that 111 and 112 add theirs.
- L2. The crate has no `unsafe`, no `cfg(target_os)` and no call to the operating system beyond `std::fs` and `pero_platform::write_atomic`. It does not depend on Tokio directly and uses no clock, no randomness, no process and no signal function. It logs nothing and prints nothing.
- L3. Every path below the data root is built in one private module, and nowhere else. 111 and 112 add their paths there.
- L4. Every file operation of the store (create a folder, write a file, remove a file, look at a path, read a file, list a folder) goes through a private helper function of one module. Under `cfg(test)`, and only there, these helpers can be told to fail: from the n-th call on, or at the n-th call alone, counted from the moment the switch is set. A failure of the switch is reported like a failure of the system, with the `StorageError` variant of the operation. The unit tests use it for the order of N5 and for what K1 to K3 say a death of the process leaves (`test-cases.md`, kind U). Nothing of the switch exists in a build without `cfg(test)`.
- L5. No public signature holds a `std::path::Path` or a `PathBuf`: a path is a `String` (`CLAUDE.md`, “Paths”).

## 5. Interface

Everything below is exported from the crate root `pero_state`. The doc comments are part of the specification.

### 5.1 Values

```rust
use pero_contracts::api::RunRef;
use pero_contracts::state::{RunContext, RunState, RunStatus, StepKey, StepResult, StepState};
use pero_contracts::{ContentHash, RunId};

/// What a run is created from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewRun {
    /// The first run state. It names the run: its space, workflow and run id are the address.
    pub state: RunState,
    /// The run context. It names the same run, and the hash of `workflow`.
    pub context: RunContext,
    /// The bytes of the workflow file the run starts with.
    pub workflow: Vec<u8>,
    /// The first state of every command that already has one, in any order; a key occurs once.
    pub steps: Vec<StepState>,
}

impl NewRun {
    /// The address of the run: the space, the workflow and the run id of `state`.
    pub fn run_ref(&self) -> RunRef;
}

/// The answer of `RunStore::take_run`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Take {
    /// Nobody owned the run. It is owned by this store from now on.
    Taken,
    /// The run already has an owner, and the call changed nothing. With the file store the
    /// owner is this store value.
    Owned,
    /// The run has no marker: it is finished, or it does not exist. Nothing was changed.
    NotActive,
    /// The run had a marker and does not exist: what an interrupted creation leaves.
    /// The marker was removed. Nobody owns the run.
    Leftover,
}

/// The local places of a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunFiles {
    /// The run folder.
    pub dir: String,
    /// The run context, as a file that a step may read.
    pub context_file: String,
    /// The folder that holds one folder per command of the run, named by its step key.
    pub steps_dir: String,
}

/// The local places of one command of a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepFiles {
    /// The step folder.
    pub dir: String,
    /// Where the command writes its output files. The store never creates it.
    pub output_dir: String,
}

/// The local places of one attempt of a command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttemptFiles {
    /// Where the wrapper writes the step result of the attempt.
    pub result_file: String,
    /// Where the wrapper writes the log of the attempt.
    pub log_file: String,
}
```

### 5.2 The interface for runs

```rust
/// The state of runs. The methods wait; the trait is used through generics and asks for no
/// `Send` (`CLAUDE.md`, "Interfaces that wait").
pub trait RunStore {
    /// Creates a run that is not finished, with its marker. The store owns it afterwards.
    async fn create_run(&self, new: &NewRun) -> Result<(), CreateRunError>;

    /// Replaces the run state of a run that this store owns. A finished status ends the run:
    /// its marker is removed and the store no longer owns it.
    async fn write_run_state(&self, state: &RunState) -> Result<(), WriteStateError>;

    /// Replaces or adds the state of one command of a run that this store owns.
    async fn write_step_state(&self, run: &RunRef, state: &StepState)
        -> Result<(), WriteStateError>;

    /// The run state, or `None` when the run does not exist.
    async fn run_state(&self, run: &RunRef) -> Result<Option<RunState>, ReadStateError>;

    /// The run context, or `None` when there is none.
    async fn run_context(&self, run: &RunRef) -> Result<Option<RunContext>, ReadStateError>;

    /// The bytes of the workflow file that the run of this context started with, checked
    /// against the hash that the context names.
    async fn workflow_copy(&self, context: &RunContext) -> Result<Vec<u8>, ReadStateError>;

    /// The state of one command of a run, or `None` when it has none.
    async fn step_state(&self, run: &RunRef, step: &StepKey)
        -> Result<Option<StepState>, ReadStateError>;

    /// The states of all commands of a run, in the order of `StepKey`.
    async fn step_states(&self, run: &RunRef) -> Result<Vec<StepState>, ReadStateError>;

    /// The result that the wrapper wrote for one attempt, or `None` when there is none yet.
    async fn step_result(&self, run: &RunRef, step: &StepKey, attempt: u32)
        -> Result<Option<StepResult>, ReadStateError>;

    /// The runs that have a marker, in the order of `RunRef::list_order`.
    async fn active_runs(&self) -> Result<Vec<RunRef>, StorageError>;

    /// Takes the run if nobody owns it.
    async fn take_run(&self, run: &RunRef) -> Result<Take, StorageError>;

    /// The local places of a run. No input or output: it does not say whether they exist.
    fn run_files(&self, run: &RunRef) -> RunFiles;

    /// The local places of one command of a run. No input or output.
    fn step_files(&self, run: &RunRef, step: &StepKey) -> StepFiles;

    /// The local places of one attempt of a command. No input or output.
    fn attempt_files(&self, run: &RunRef, step: &StepKey, attempt: u32) -> AttemptFiles;
}
```

### 5.3 The file store

```rust
/// The file implementation of the state store, over one data root.
///
/// One value is made for a data root, at the start of the daemon, and shared by reference
/// or as `Rc<FileStore>`. Which runs the value owns lives in the value.
#[derive(Debug)]
pub struct FileStore { /* private */ }

impl FileStore {
    /// A store over the data root. No input or output: the root need not exist.
    pub fn new(data_root: impl Into<String>) -> Result<FileStore, DataRootError>;

    /// The data root, without the slashes that ended it; `/` stays `/`.
    pub fn data_root(&self) -> &str;
}

impl RunStore for FileStore { /* section 7 */ }
```

### 5.4 Errors

`{run_id}`, `{workflow}` and `{space}` in a message stand for the three members of the field `run`; the developer writes them as `thiserror` allows, for example `.run.run_id`.

```rust
/// The storage refused an operation.
#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("cannot create the folder {path}")]
    CreateFolder { path: String, #[source] source: std::io::Error },
    #[error("cannot list the folder {path}")]
    ListFolder { path: String, #[source] source: std::io::Error },
    #[error("cannot look at the file {path}")]
    Inspect { path: String, #[source] source: std::io::Error },
    #[error("cannot read the file {path}")]
    Read { path: String, #[source] source: std::io::Error },
    #[error("cannot write the file {path}")]
    Write { path: String, #[source] source: pero_platform::AtomicWriteError },
    #[error("cannot remove the file {path}")]
    Remove { path: String, #[source] source: std::io::Error },
}

#[derive(Debug, thiserror::Error)]
pub enum CreateRunError {
    #[error("the run {run_id} of the workflow {workflow} in the space {space} cannot be created with the status {status}")]
    Finished { run: RunRef, status: RunStatus },
    #[error("the run context does not name the run {run_id} of the workflow {workflow} in the space {space}")]
    ContextMismatch { run: RunRef },
    #[error("the state of the step {step} names the run {found}, not the run {run_id}")]
    StepMismatch { run: RunRef, step: StepKey, found: RunId },
    #[error("the step {step} has two states in the new run {run_id}")]
    DuplicateStep { run: RunRef, step: StepKey },
    #[error("the workflow file of the run {run_id} has the hash {found}, and its run context names {expected}")]
    HashMismatch { run: RunRef, expected: ContentHash, found: ContentHash },
    #[error("a document of the run {run_id} of the workflow {workflow} in the space {space} cannot be written")]
    Encode { run: RunRef, #[source] source: pero_contracts::state::WriteError },
    #[error("the run id {run_id} is taken in the workflow {workflow} of the space {space}")]
    IdTaken { run: RunRef },
    #[error(transparent)]
    Storage(#[from] StorageError),
}

#[derive(Debug, thiserror::Error)]
pub enum WriteStateError {
    #[error("the run {run_id} of the workflow {workflow} in the space {space} is not owned by this store")]
    NotOwned { run: RunRef },
    #[error("the state of the step {step} names the run {found}, not the run {run_id}")]
    StepMismatch { run: RunRef, step: StepKey, found: RunId },
    #[error("a document of the run {run_id} of the workflow {workflow} in the space {space} cannot be written")]
    Encode { run: RunRef, #[source] source: pero_contracts::state::WriteError },
    #[error(transparent)]
    Storage(#[from] StorageError),
}

#[derive(Debug, thiserror::Error)]
pub enum ReadStateError {
    /// The file is there and is not a document of its kind that this build reads.
    #[error("the file {path} cannot be used")]
    Document { path: String, #[source] source: pero_contracts::state::ReadError },
    /// The document is whole and names another run, step or attempt than its place.
    /// `kind` is `StateFile::KIND` of the document, for example `run state`.
    #[error("the {kind} in the file {path} belongs to another place")]
    Misplaced { path: String, kind: &'static str },
    #[error("the workflow copy {path} is missing")]
    CopyMissing { path: String },
    #[error("the workflow copy {path} has the hash {found}, and the run context names {expected}")]
    CopyHash { path: String, expected: ContentHash, found: ContentHash },
    #[error(transparent)]
    Storage(#[from] StorageError),
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DataRootError {
    #[error("the data root {path:?} is not an absolute path")]
    NotAbsolute { path: String },
}
```

A variant marked `transparent` prints the message of the `StorageError` it holds and has that error’s cause as its source. `Finished`, `ContextMismatch`, `StepMismatch`, `DuplicateStep`, `HashMismatch`, `IdTaken`, `NotOwned`, `Misplaced`, `CopyMissing`, `CopyHash` and `NotAbsolute` have no source.

## 6. Layout

`<root>` is `FileStore::data_root()`. `<space>`, `<workflow>` and `<run id>` are the texts of the three members of a `RunRef`, `<step key>` is the text of a `StepKey` (`fetch`, `on_failure.0`), and `<n>` is the attempt number in decimal without leading zeros.

| Path | Holds | Created and written by | Path method |
| --- | --- | --- | --- |
| `<root>/active/` | The markers | The store, in `create_run` |  |
| `<root>/active/<space>.<workflow>.<run id>.json` | An `ActiveRunMarker` | The store: written in `create_run`, removed with the finished run state or as a leftover |  |
| `<root>/runs/<space>/<workflow>/` | The runs of one workflow | The store, in `create_run` |  |
| `<root>/runs/<space>/<workflow>/<run id>/` | One run | The store, in `create_run` | `RunFiles::dir` |
| `…/<run id>/workflow.yaml` | The bytes of the workflow file | The store, once, in `create_run` |  |
| `…/<run id>/context.json` | A `RunContext` | The store, once, in `create_run` | `RunFiles::context_file` |
| `…/<run id>/run.json` | A `RunState` | The store: `create_run`, `write_run_state` |  |
| `…/<run id>/steps/` | One folder per command | The store, in `create_run` | `RunFiles::steps_dir` |
| `…/steps/<step key>/` | One command | The store: `create_run`, `write_step_state` | `StepFiles::dir` |
| `…/steps/<step key>/state.json` | A `StepState` | The store: `create_run`, `write_step_state` |  |
| `…/steps/<step key>/attempt-<n>.result.json` | A `StepResult` | The wrapper (120). The store only reads it | `AttemptFiles::result_file` |
| `…/steps/<step key>/attempt-<n>.log` | The log of the attempt, in the format of 015 | The wrapper (121). 112 reads it; this task does not | `AttemptFiles::log_file` |
| `…/steps/<step key>/output/` | The output files of the command | Not the store. The task that gives a step its output folder (200) creates it | `StepFiles::output_dir` |

The top-level names `runs` and `active` of the data root belong to this task. 111 chooses other names for what it stores.

A marker name is at most 64 + 1 + 64 + 1 + 25 + 5 = 160 bytes, below the 250 that `write_atomic` can write. A space name, a workflow name and a run id hold no dot (010), so a marker name has exactly three dots.

## 7. Behaviour

“Owned” means owned by the `FileStore` value that the call is made on. “The marker of a run” is the path of its row in section 6. An error named without its enum is a variant of the error type of the method. Where a statement says “nothing is changed”, the tree below the data root, compared with `pero_acceptance::tree`, is the same before and after the call.

### General

- G1. Every name of section 5 can be imported from the crate root, and the crate has no public module.
- G2. `RunStore` has no supertrait and no `Send` or `Sync` bound. A function `async fn f<S: RunStore>(store: &S)` can call every method, and an `Rc<FileStore>` can be moved into a task started with `tokio::task::spawn_local` on `#[tokio::test(flavor = "local")]` and used there.
- G3. Every future that a method of `RunStore` returns for a `FileStore` is ready at its first poll, also outside every runtime.
- G4. The store reads no clock, starts no process, sends no signal, opens no network connection, uses no randomness, logs nothing and prints nothing.
- G5. The store creates and writes only what section 6 gives to the store. It never writes a step result or a log and never creates an output folder. The only thing it ever removes is a marker; it never removes a run folder or anything in one.
- G6. Every file is written with `pero_platform::write_atomic`. The bytes of a document are those of `StateFile::to_json`, and a document is read with `StateFile::from_json`. The store takes no lock and subscribes to no file system event.
- G7. `FileStore::new`, the three path methods, every reading method, `active_runs` and `take_run` create nothing: a data root that did not exist before them does not exist after them.
- G8. The store keeps no document in memory: every read returns what the file holds at that moment.

### The data root

- F1. `FileStore::new(root)` returns `DataRootError::NotAbsolute { path }`, with the text as given, when `root` does not start with `/`; the empty text is such a root. Otherwise it succeeds, whatever is at that path.
- F2. `data_root()` is `root` without the slashes at its end, and `/` for a root that holds only slashes. Nothing else is changed: `.` and `..` and repeated slashes inside the text stay, and no link is resolved.
- F3. Every path that the store uses or returns is `data_root()`, a slash, and the rest of the row of section 6; for the root `/` the path starts with one slash.
- F4. The store relies on the design rule that a state file has one writer: one `FileStore` value writes below a data root. A second value over the same root shares the files and nothing else, so it owns nothing until it takes a run (T1). Two values that both write the same run are not supported, and nothing detects them.

### Places

- P1. `run_files(run)` returns `dir` = `<root>/runs/<space>/<workflow>/<run id>`, `context_file` = `dir` + `/context.json` and `steps_dir` = `dir` + `/steps`.
- P2. `step_files(run, step)` returns `dir` = `steps_dir` + `/<step key>` and `output_dir` = `dir` + `/output`.
- P3. `attempt_files(run, step, attempt)` returns `result_file` = the step folder + `/attempt-<n>.result.json` and `log_file` = the step folder + `/attempt-<n>.log`. The number is used as given: 0 and 4294967295 are not refused.
- P4. The three methods do no input or output and return the same for a run that exists and for one that does not.

### Creating a run

- N1. The address of the new run is `new.run_ref()`: the space, the workflow and the run id of `new.state`.
- N2. The values are checked first, in this order, and the first failure is returned:
  1. `new.state.status.is_finished()`: `Finished { run, status }`.
  2. The run id, the space or the workflow of `new.context` differs from the address: `ContextMismatch { run }`.
  3. The elements of `new.steps`, in their order. An element whose `run_id` differs from the address: `StepMismatch { run, step, found }` with the key of the element and the run id it holds. An element with the key of an earlier element: `DuplicateStep { run, step }`.
  4. `ContentHash::of(&new.workflow)` differs from `new.context.workflow_hash`: `HashMismatch { run, expected, found }`, where `expected` is the hash of the context and `found` the hash of the bytes.
- N3. Then every document is turned into bytes, in the order context, step states as listed, run state. A document that `to_json` refuses gives `Encode { run, source }` with the `WriteError` of the first one refused.
- N4. After an error of N2 or N3 nothing is changed, and the run id is as free as before.
- N5. Then the store works on the storage, in this order:
  1. the folder `runs/<space>/<workflow>`, with the folders above it that are missing, the data root included;
  2. the folder `active`, when it is missing;
  3. the run folder, alone. When something of that name exists already, a folder or a file, the result is `IdTaken { run }`: what has that name and every file are as before, and all that the call can have created is the empty folder `active`;
  4. the marker;
  5. `workflow.yaml`, with exactly the bytes of `new.workflow`;
  6. `context.json`;
  7. the folder `steps`, and for every element of `new.steps`, in their order, its step folder and its `state.json`;
  8. `run.json`.
- N6. On success the tree below the run folder holds exactly `workflow.yaml`, `context.json`, `run.json`, the folder `steps` and one folder with one `state.json` for every element of `new.steps`. The folder `steps` exists also when `new.steps` is empty. The marker holds the bytes of `ActiveRunMarker { format: ActiveRunMarker::FORMAT, space, workflow, run_id }.to_json()`. The store owns the run.
- N7. A failure of a storage step gives `Storage(…)`: `CreateFolder { path }` for a folder and `Write { path }` for a file, with the path that the step was to create; for step 1 that is the path of the workflow folder, also when a folder above it is the one that fails. After a failure of a step 1 to 3 there is no run folder. After a failure of step 4 the run folder exists and is empty. After a failure of a step 5 to 8 the store removes the marker again, and a failure of that removal is not reported; the run folder stays with what was written. After every such failure the run does not exist (Q4) and the store does not own it; once the run folder was created, the id is taken.
- N8. A run id is taken only within its workflow: the same id is free in another workflow and in another space.
- N9. Nothing else is checked. The bytes of the workflow need not be YAML, the keys of `new.steps` need not be steps of that workflow, and the statuses and times of the documents are stored as given. Any status that is not finished is accepted: `queued`, `running` and `needs_attention`.

### Writing

- W1. `write_run_state(state)` addresses the run that `state` names. When the store does not own that run the result is `NotOwned { run }` and nothing is changed; that covers a run of another store value, a finished run and a run that never existed.
- W2. A state that `to_json` refuses gives `Encode { run, source }`, and nothing is changed. The ownership is checked first.
- W3. Otherwise `run.json` is replaced by the bytes of `state.to_json()`. No other file of the run changes. The store does not compare the new state with the old one: any status may follow any other while the run is owned.
- W4. When `state.status.is_finished()`, the store then removes the marker of the run, and a marker that is already gone is no failure. The store no longer owns the run: both writing methods answer `NotOwned` for it from then on, `take_run` answers `NotActive`, and `active_runs` does not list it. The folder `active` stays.
- W5. When the marker cannot be removed the result is `Storage(Remove { path })` with the path of the marker. The finished state is written, and the store still owns the run, so the same call can be made again and then completes.
- W6. A state with the status `queued`, `running` or `needs_attention` leaves the marker and the ownership as they are.
- W7. `write_step_state(run, state)` checks in this order: `state.run_id` differs from `run.run_id`, which gives `StepMismatch { run, step, found }`; the store does not own the run, which gives `NotOwned { run }`; `to_json` refuses the state, which gives `Encode { run, source }`. After each of them nothing is changed.
- W8. Otherwise the store creates the folder `steps` of the run and the step folder when they are missing, each alone and not the folders above them, and replaces `state.json` in the step folder. A key that had no state before gets its folder and its state this way. No other file of the run changes.
- W9. Neither method creates a run folder. When the run folder is gone, `write_run_state` gives `Storage(Write { path })` with the path of `run.json` and `write_step_state` gives `Storage(CreateFolder { path })` with the path of the folder `steps`, and nothing is created.
- W10. After a `Storage` error of a write the file that was to be replaced holds what it held before (014, AW9), and the store owns the run as before.

### Reading

- Q1. A reading method returns `Ok(None)` exactly when nothing exists at the path of the document, which includes a run folder, a data root or any folder above the file that does not exist. Every other outcome that is not the document is an error:
  - the file is empty, cut short, not JSON, not an object of its kind or holds an unknown member: `Document { path, source }` with `ReadError::Invalid`;
  - the file carries a newer format version: `Document { path, source }` with `ReadError::Unsupported`;
  - the file cannot be read, for example because a folder has its name or a folder above it is a file: `Storage(Read { path })`.
- Q2. Reading needs no ownership. Every store value over the root reads every run, finished or not.
- Q3. A document that is whole must name its place, or the result is `Misplaced { path, kind }` with `kind` the `KIND` of the document. `run_state` compares the space, the workflow and the run id of the document with the address (`run state`); `run_context` the same three (`run context`); `step_state` the run id and the step key (`step state`); `step_result` the run id, the step key and the attempt number (`step result`).
- Q4. A run exists exactly when `run_state` does not return `Ok(None)` for it. A run folder without `run.json` is not a run, whatever else it holds.
- Q5. `workflow_copy(context)` reads `workflow.yaml` of the run that `context` names by its space, workflow and run id. A file that is not there gives `CopyMissing { path }`. Bytes whose hash differs from `context.workflow_hash` give `CopyHash { path, expected, found }`, with `expected` the hash of the context; an empty or shortened copy ends here. Otherwise the result is the bytes of the file, unchanged. A file that cannot be read gives `Storage(Read { path })`.
- Q6. `step_states(run)` lists the folder `steps` of the run. A folder `steps` that does not exist gives an empty list, so the list of a run that does not exist is empty. An entry counts when it is a folder and its name is the text of a `StepKey`; every other entry is ignored: a file, a name that starts with a dot, a name that is no step key. For every entry that counts, in the order of `StepKey` (012, K6), the state is read as `step_state` reads it. A step folder without `state.json` is left out. The first read that fails ends the call with its error. The result is in the order of `StepKey`: every step before every hook or notification command, steps by id, and `on_failure.2` before `on_failure.10`. A folder `steps` that cannot be listed gives `Storage(ListFolder { path })`.
- Q7. `step_result(run, step, attempt)` reads the result file that `attempt_files` names. The results of two attempts are two files: the result of attempt 1 says nothing about attempt 2.

### Active runs

- M1. `active_runs()` lists the folder `active` and does nothing else: it opens no marker and looks at nothing below `runs`. A folder `active` that does not exist gives an empty list.
- M2. An entry counts when it is a regular file, not a folder and not a link, and its name is `<space>.<workflow>.<run id>.json` with a text that `SpaceName`, `WorkflowName` and `RunId` accept in the three places. Every other entry is ignored, which covers a temporary file of an interrupted write (`.` + name + `.tmp`) and anything a person put there.
- M3. The content of a marker is not read: an empty marker, and one whose content names another run, is the marker of the run in its name.
- M4. The result is in the order of `RunRef::list_order`: the later run id first, then the space, then the workflow.
- M5. A folder `active` that cannot be listed, for example because a file has its name, gives `StorageError::ListFolder { path }`.
- M6. While one store value is used as this section says and the process does not die, a run that exists and is not finished has its marker, and a run whose finished state was written by a call that returned `Ok` has none.

### Taking a run

- T1. `take_run(run)` answers, in this order:
  1. `Owned` when the store owns the run. Nothing is looked at.
  2. `NotActive` when no regular file is at the path of the marker. A folder or a link of that name is not a marker.
  3. `Leftover` when nothing exists at the path of `run.json` of the run. The marker is removed, and the store does not own the run. Nothing else is changed: what there is of the run folder stays.
  4. `Taken` otherwise. The store owns the run from now on. No file is changed.
- T2. The run state is not read. A run whose `run.json` is empty, damaged, finished or a folder is taken like any other; the caller reads the state next.
- T3. A run that the store created is owned, so `take_run` answers `Owned` for it. A new `FileStore` value owns nothing.
- T4. When the store cannot tell whether a path exists, for example because a folder above it is a file, the result is `StorageError::Inspect { path }` with that path. When the marker of a leftover cannot be removed, the result is `StorageError::Remove { path }`. In both cases the store does not own the run.

### What a crash leaves

A crash here is the death of the process at any moment, by the kill signal included. The statements say what the next `FileStore` value over the same root finds.

- K1. A death inside `create_run` leaves one of three states. Before the marker (steps 1 to 3 of N5): no marker, and at most an empty run folder, which takes the id; the run does not exist. After the marker and before `run.json` (steps 4 to 7): the marker and a run folder without `run.json`; `active_runs` lists the run, `run_state` returns `None`, and `take_run` answers `Leftover` and removes the marker. After `run.json`: the run exists with all its documents, and `take_run` answers `Taken`.
- K2. A death inside `write_run_state` with a finished status leaves the old state with the marker, or the finished state with the marker, or the finished state without it. In the second case `take_run` answers `Taken`, `run_state` returns the finished state, and `write_run_state` with that state removes the marker and ends the ownership (W4).
- K3. A death inside `write_step_state` for a new key can leave a step folder without `state.json`, which `step_states` leaves out (Q6).
- K4. A temporary file of an interrupted write, named `.` + name + `.tmp`, can stay in any folder the store writes to. It is never listed (Q6, M2), and the next write of the same file replaces it (014, AW4).
- K5. After a crash of the whole machine nothing more is promised than 014 promises (AW11): a file written shortly before can be empty, cut short or missing. For such a file Q1 holds: empty or cut short is an error, missing is `None`. A marker that is empty still counts (M3). The store repairs nothing.

### Workspace

- X1. The manifest of the crate is the one of section 4, and the source follows L1 to L5.
- X2. `scripts/check.sh` passes, and Cargo prints no warning about an unused dependency.
- X3. Nothing in `crates/pero`, `crates/pero-contracts`, `crates/pero-platform` or `tests/acceptance/src` changes, and the frozen acceptance tests of the earlier tasks pass unchanged.
- X4. `Cargo.lock` gets no new package.

## 8. Examples

`RunRef { space: team, workflow: portal-export, run_id: 2026-12-10T03-00-02Z_k7f2 }`, over the data root `/srv/pero/data`.

`run_files` gives `/srv/pero/data/runs/team/portal-export/2026-12-10T03-00-02Z_k7f2`, that path + `/context.json` and that path + `/steps`. `step_files` for `on_failure.0` gives `…/steps/on_failure.0` and `…/steps/on_failure.0/output`. `attempt_files` for `on_failure.0` and the attempt 2 gives `…/steps/on_failure.0/attempt-2.result.json` and `…/steps/on_failure.0/attempt-2.log`.

The tree after `create_run` with the steps `fetch` and `publish`, one `write_step_state` for `fetch`, and the first attempt of `fetch` ended by the wrapper:

```
/srv/pero/data/
  active/
    team.portal-export.2026-12-10T03-00-02Z_k7f2.json
  runs/
    team/
      portal-export/
        2026-12-10T03-00-02Z_k7f2/
          workflow.yaml
          context.json
          run.json
          steps/
            fetch/
              state.json
              attempt-1.result.json
              attempt-1.log
            publish/
              state.json
```

The marker:

```json
{
  "format": 1,
  "space": "team",
  "workflow": "portal-export",
  "run_id": "2026-12-10T03-00-02Z_k7f2"
}
```

`run.json`, as `create_run` wrote it:

```json
{
  "format": 1,
  "run_id": "2026-12-10T03-00-02Z_k7f2",
  "space": "team",
  "workflow": "portal-export",
  "status": "queued",
  "started_at": "2026-12-10T03:00:02.417Z",
  "requests": []
}
```

`steps/publish/state.json`:

```json
{
  "format": 1,
  "run_id": "2026-12-10T03-00-02Z_k7f2",
  "step": "publish",
  "status": "waiting",
  "attempts": []
}
```

When the run state is written with the status `success`, `run.json` holds that state and the file in `active` is gone; the empty folder `active` stays.

Messages, each with its causes as `pero` prints them:

- `the run id 2026-12-10T03-00-02Z_k7f2 is taken in the workflow portal-export of the space team`
- `the run 2026-12-10T03-00-02Z_k7f2 of the workflow portal-export in the space team is not owned by this store`
- `a document of the run 2026-12-10T03-00-02Z_k7f2 of the workflow portal-export in the space team cannot be written: the run context has format version 2, and this version of Pero writes 1`
- `the file /srv/pero/data/runs/team/portal-export/2026-12-10T03-00-02Z_k7f2/run.json cannot be used: the run state has a format that this version of Pero does not read: format version 2 is newer than this version of Pero reads (up to 1)`
- `the step result in the file /srv/pero/data/runs/team/portal-export/2026-12-10T03-00-02Z_k7f2/steps/fetch/attempt-2.result.json belongs to another place`
- `cannot create the folder /srv/pero/data/active: File exists (os error 17)`, when a file has the name `active`. The last part comes from the system and is not specified.

The life of a run, as the store sees it:

```rust
let store = FileStore::new("/srv/pero/data")?;
store.create_run(&new).await?;                 // marker, copy, context, step states, run state
let run = new.run_ref();                       // owned by `store`

state.status = RunStatus::Running;
store.write_run_state(&state).await?;
store.write_step_state(&run, &fetch_running).await?;
let files = store.attempt_files(&run, &fetch, 1);   // handed to the wrapper
// … the wrapper writes files.result_file …
let result = store.step_result(&run, &fetch, 1).await?;

state.status = RunStatus::Success;             // the last write of the run
store.write_run_state(&state).await?;          // the marker is removed, the run is no longer owned
```

After a restart:

```rust
let store = FileStore::new("/srv/pero/data")?;
for run in store.active_runs().await? {
    match store.take_run(&run).await? {
        Take::Taken => { /* read the state, the context and the step states; go on */ }
        Take::Leftover | Take::NotActive | Take::Owned => {}
    }
}
```

## 9. How it is tested

- The acceptance tests (kind A in `test-cases.md`) are one test target, `tests/acceptance/tests/state_runs/`. Each test makes a `tempfile::tempdir()`, resolves its path once with `canonicalize()`, because the temporary folder of macOS is reached through a link and messages are compared as text, and builds a `FileStore` over the folder `data` in it, which does not exist yet.
- A future is polled once, with `std::task::Waker::noop()`, and must be ready (G3). Only the cases of G2 use `#[tokio::test(flavor = "local")]`.
- A state that the store itself never produces is built by hand with `std::fs`: a removed `run.json`, a file in place of a folder, a marker with other content. A step result is written by the test at the path of `attempt_files`, with `pero_platform::write_atomic`, as the wrapper will.
- No test changes permissions, so every test behaves the same for root. A storage failure is provoked by a file where a folder must be, or a folder where a file must be. Such a test compares the variant and the path of the error, never the text or the kind of the system’s cause.
- No test starts a process, sends a signal, reads a clock or sleeps.
- The unit tests (kind U) use the switch of L4 for what cannot be provoked from outside: the order of the storage steps and what each prefix of them leaves.

## 10. Dependencies

| Dependency | Table | Reason |
| --- | --- | --- |
| `pero-contracts` | `[dependencies]` | The documents, their reading and writing, `RunRef`, `ContentHash` |
| `pero-platform` | `[dependencies]` | `write_atomic` and its error |
| `thiserror` | `[dependencies]` | The error enums (`CLAUDE.md`, “Errors”) |
| `tempfile` | `[dev-dependencies]` | The temporary folders of the unit tests |

All four are in `[workspace.dependencies]` and are used with `workspace = true`. No package is new: `Cargo.lock` changes only in the list of dependencies of the entry `pero-state`, and, with the line of section 3, of the entry `pero-acceptance`. The crate does not list Tokio, `serde` or `serde_json`: it needs no runtime, and the documents are turned into bytes by `pero-contracts`.

Task 130 runs at the same time and may add its own line to `tests/acceptance/Cargo.toml` and to the entry `pero-acceptance` of `Cargo.lock`. If the merge with main at publish time shows a conflict there, the lines of both sides are kept, and `Cargo.lock` is written again by `cargo build`.

## 11. Files this task may touch

- `crates/pero-state/**`
- `Cargo.lock`, only as section 10 says
- `docs/open-questions.md`, only the section `## 110-state-runs`
- `tasks/110-state-runs/**`

The acceptance test author touches `tests/acceptance/Cargo.toml`, only as section 3 says, and adds the folder `tests/acceptance/tests/state_runs/`.

## 12. Split and notes for other tasks

### Split

No split. The estimate: 700 to 900 lines of product code with its documentation in one new crate, about 400 lines of unit tests and about 1 400 lines of acceptance tests. The pull requests of 010 to 015 each changed 5 900 to 8 500 lines.

### A question for the main session

`pero prune` (230) removes run folders and logs by the retention rules, and “cleanup never touches active runs”. Removing is state access, so it belongs behind the interface of this crate, and neither 110, 111 nor 112 has it in its board line. A task of its own is suggested, for example `113-state-prune`: “listing the finished runs of a workflow with their age and size, removing a run folder, removing the logs of a run”, depending on 110 and 111. Two rules it inherits from this task: a run with a marker is never removed, and the folders that an interrupted creation left (a run folder without `run.json`, K1) are removed by the same rules as runs.

### Notes for other tasks

- **111-state-workflows.** `FileStore` is the value you implement your traits for; the paths go into the one layout module (L3) and the file operations through the helpers of L4. The names `runs` and `active` of the data root are taken. The run history of a workflow is the list of folder names in `runs/<space>/<workflow>/`: a name that `RunId` does not accept is ignored, and a folder without `run.json` is not a run (Q4), so a listing that pages by folder names reads the run state of each run of its page and leaves out those that return `None`. The active page is `active_runs()`, already in list order. Removing a workflow leaves `runs/<space>/<workflow>/` alone (016, note for 111).
- **112-state-logs.** The log of an attempt is `attempt_files(run, step, attempt).log_file`. Whether the file may be missing follows 013, A22. A large log is read on a blocking thread (`CLAUDE.md`, “Async runtime”), so your method takes what it needs by value; `FileStore` is not `Sync`.
- **120, 121.** The daemon gives the wrapper two paths, `AttemptFiles::result_file` and `AttemptFiles::log_file`; the wrapper knows no layout. The step folder exists before the wrapper starts (note for 200). Write the result with a temporary file and a rename; a temporary name must start with a dot, as `write_atomic` makes it, so that nothing lists it. The store reads a result strictly and compares its run id, step and attempt with the place (Q3). 121: a log that is replaced by a rename when its middle is dropped uses a temporary name that starts with a dot, in the same folder.
- **150, 151.** `run_show` is `run_state`, `run_context`, `workflow_copy` and `step_states`; `None` for the run state is `not_found`, and a `ReadStateError` is `internal`. `create_run` has returned before the start request is answered (013, B6), and an `IdTaken` is answered by a new id, not by an error to the caller (010, A8).
- **200.** Build the first `RunState`, the `RunContext` and the first `StepState` of every step and hand them to `create_run` as one `NewRun`, with the bytes of the accepted copy; the hash in the context must be the hash of those bytes. Write the step state with the new attempt before you start the wrapper: that write creates the step folder for a command that had none. `PERO_CONTEXT_FILE` is `RunFiles::context_file`, the path of the run folder for hooks is `RunFiles::dir`, and the output folder of a step is `StepFiles::output_dir`, which you create. What `PERO_INPUTS_DIR` is, is yours to decide; `RunFiles::steps_dir` holds one folder per step key.
- **201, 202.** The finished run state is the last write of a run (D9): the states of the commands of hooks and notifications are written before it, and the run keeps its marker until then, so a daemon that dies inside a hook finds the run again. After the finished state every write answers `NotOwned`.
- **203.** A rerun is a new run through `create_run`, and nothing of the old run is written (“the old run is not changed”); an old run that is finished could not be written anyway. The outputs of a reused step are in `step_files(old run, key).output_dir`.
- **210, 211.** A run that waits in the queue of its workflow is created with the status `queued` and has its marker from then on. A run id that is taken gives `IdTaken`; make a new id with a new suffix and try again.
- **212.** At start, before the first accepted connection (020, D8): `active_runs()`, then `take_run` for each. `Leftover` and `NotActive` need nothing more. For `Taken`, read the run state: a finished state means the daemon died between the state and the marker, and writing that state again removes the marker (K2). An `Err` of a read is not `None`: the file is there and damaged, and what the run becomes is your decision; `write_run_state` replaces a damaged `run.json` of an owned run. After a crash of the machine a file can be damaged (K5).
- **230.** See the question above. `pero prune` is a process of its own; if it removes files itself, it is a second process below the data root, and it must leave every run with a marker alone.
- **300.** Build one `FileStore` from the configured data root and pass it down as `Rc<FileStore>`; it replaces `crates/pero/src/store.rs`. `FileStore::new` does nothing on disk, and `create_run` makes the data root when it is missing. The frozen tests of 020 find the documents of this layout by content, and case 14 there waits until the marker of a finished run is gone. The empty folder `active` stays in the data root after the first run.
- **Tasks whose tests need a store.** Use a `FileStore` in a temporary folder. It needs no clock and no runtime, and a hand-written second implementation of `RunStore` would have to follow every statement of section 7.

### Contracts

Nothing is needed from a contracts task. Two things would read better and are not asked for: `RunRef` lives in `pero_contracts::api` although the state store uses it as the address of a run, and `RunState` and `RunContext` have no function that gives their `RunRef`.

## 13. Assumptions

Each is recorded in `docs/open-questions.md` under `## 110-state-runs`, with one note for the person about what the missing flush to disk means for runs.

- A1. “The state store interface” is the public interface of `pero-state`, made of one trait per subject; this task defines the trait for runs.
- A2. The store keeps whole documents. It checks that a document names its place, and for a new run that it is not finished, that no command has two states and that the workflow bytes have the hash of the context; it does not check the order of statuses or anything else in a document. A write replaces the document.
- A3. A run lives in `runs/<space>/<workflow>/<run id>/` below the data root, with `workflow.yaml`, `context.json`, `run.json` and `steps/<step key>/state.json`.
- A4. The result file and the log are one file per attempt, `attempt-<n>.result.json` and `attempt-<n>.log` in the step folder. The output folder of a step is `output` in the step folder, and the store does not create it.
- A5. A marker is the file `active/<space>.<workflow>.<run id>.json`; its name is the address and its content is not read.
- A6. A run exists when its run state file exists. Creating the empty run folder takes the run id; the marker is written before any file of the run folder, and the run state last.
- A7. The marker follows the status: it is removed when a finished run state is written, and a run that needs attention keeps it. So the finished run state is the last write of a run, after what its hooks and notification commands record.
- A8. A store value owns the runs it created or took, in memory only; only the owner writes; ownership ends with the finished state and is never given up otherwise. One daemon per data root is assumed, and nothing detects a second one.
- A9. A marker whose run does not exist is the rest of an interrupted creation and is removed by `take_run`. What is left of the run folder stays until cleanup.
- A10. A document that is missing reads as `None`; a file that is there and cannot be used is an error. The store repairs nothing and does not decide what a run with a damaged file becomes.
- A11. The interface gives local paths, because a run executes on the local disk with every backend.
- A12. Files and folders get the permissions that the mode mask of the daemon leaves; the store sets none.
- A13. Removing run folders and logs is not part of this task, and no task on the board places it in this crate.
