# 111-state-workflows: specification

Design pass 1, iteration 1.

## 1. Scope

Board line: “State store, crate `pero-state`. Accepted workflow copy with version and hash, paused state, last scheduled interval, audit records, run history listing.” It depends on 110 and 016, which are closed.

The board line has five subjects. Four of them are about one thing, what the daemon keeps for a workflow, and they share one folder and one order of writes. The fifth, the listing of the run history, reads other folders, has other users and is as large as the four together are small. **This task keeps the four and splits the listing off** (section 12, “Split”).

This task delivers, in the crate `pero-state`:

1. The interface for what the daemon keeps per workflow, the trait `WorkflowStore`: accept a workflow file as the next version, let the record of an accepted file follow its source, remove a workflow, read the record and the accepted copy, list the workflows of a space, read and write the paused state and the last scheduled interval, and read the audit trail.
2. Its implementation for `FileStore`, the value of 110.
3. The layout of one more folder of the data root, `workflows`, with one folder per workflow.
4. The audit trail of a workflow, which the store writes itself when it accepts and when it removes.
5. The order of the writes of every operation that writes more than one file, and what a death of the daemon leaves at each point of it.

Out of scope:

- **The listing of the run history.** Split off: section 12.
- **112-state-logs:** reading a step log. Nothing of this task touches a run folder.
- **113-state-prune:** removing run folders and logs. This task removes nothing of a run and gives no retention to anything below `workflows` (section 12, note for 113).
- **Deciding whether a file is accepted.** The preflight check, the gate on reload, `pero apply`, the reload command and the periodic check (220, 221, 222) decide; they call the store when they have decided. The store never reads the YAML text (decision D18).
- **The rules of the commands.** Whether a pause records anything when the workflow is already paused (016, B33), which workflows a reload removes (B39), what the API answers. The store gives the operations these rules are written against.
- **A command that shows the audit trail.** 013 (its A13) has none in the first version. The store can read the trail; nothing of the API asks for it yet.
- **What is left of a space** that leaves the configuration, and any list of spaces: the daemon knows its spaces from the configuration.
- **A flush to disk.** Every write goes through `pero_platform::write_atomic`, which flushes nothing (014, assumption B8, a decision the person may still overrule). What that means here is statement CR8.
- Any change to `pero-contracts`, `pero-platform`, `crates/pero` or the acceptance test harness. Postgres and S3 (`docs/later.md`): nothing is built for them; the trait hands out no path, so a later backend can implement it.

## 2. Decisions

Nothing was built or measured for this design: no prototype, no check run. The storage facts it relies on are those that the frozen acceptance tests of 110 already fix (a file where a folder must be, a folder where a file must be, a path below a plain file), and the costs are counted in file operations, with the figures of 014 (0.2 to 0.3 ms for an atomic write) and of 110 (a read of a small document takes less).

| Operation | File operations of the file store |
| --- | --- |
| `accepted_record`, `paused_state`, `last_interval` | 1 read |
| `accepted_workflow` | 2 reads and one hash of the workflow text |
| `workflow_names` of a space with n workflow folders | 1 listing and n looks at a path |
| What `workflow_list` needs for a space with 100 workflows (016, B23) | 1 listing, 100 looks, 300 reads; no run folder |
| `accept_workflow`, a new version | 1 or 2 reads, 2 folder creations, 2 listings, 3 writes, and one removal per older copy |
| `accept_workflow`, the same file from the same source | 2 reads and two hashes; nothing is written |
| `remove_workflow` | 1 read, 1 folder creation, 2 listings, 2 writes, 2 removals |
| `write_paused_state`, `write_last_interval` | 1 look and 1 write |

| # | Decision | Choice | Reason | Follows from |
| --- | --- | --- | --- | --- |
| D1 | The shape of the interface | One trait, `WorkflowStore`, implemented by `FileStore`, next to `RunStore`. It has the accepted version, the paused state, the last interval and the audit trail of a workflow | The four are kept per workflow, live in one folder, and two of the operations (accept, remove) write several of them in one order. One trait per subject is the rule of 110 (its D1), and the subject here is the workflow. | 110 specification, D1 and D19; `CLAUDE.md` “Design rules” (all state access goes through the state store interface) |
| D2 | How a workflow is addressed | By its space and its name: a `SpaceName` and a `WorkflowName`, as two arguments or as the two members of the document that is written | Workflow names are unique within a space. The contracts have no type for the pair, and none is needed for two values. | Concept “Spaces and sources”; `CLAUDE.md` “Contracts” (a contract uses the base types) |
| D3 | Where a workflow lives | `workflows/<space>/<workflow>/` below the data root, with the record `accepted.json`, the accepted copy `v<version>.yaml`, `paused.json`, `last-interval.json`, the folder `audit` and, after a removal, `removed.json` | One folder per workflow holds all that the daemon keeps for it, so listing one folder gives the workflows of a space, and nothing of it is found by reading a run folder (016, B23 and its note for 111). The names `runs` and `active` are taken by 110. | Concept “Layout on disk and configuration” (the data root holds the last scheduled interval files, the paused states and the accepted copy of every workflow with its version and hash); 110 specification, section 12. Assumption A1 |
| D4 | When a workflow exists | Exactly when its record file `accepted.json` exists | One file decides, so there is one moment at which a version becomes the accepted one and one at which a workflow is gone, whatever else of the folder is there. | Concept “Workflow version” (the accepted copy stays until a valid file arrives). Assumption A2 |
| D5 | The name of the accepted copy | The copy of version n is the file `v<n>.yaml`. The record names the version, and so the copy | A new version needs two files, the copy and the record, and no two files change in one moment. With a fixed name for the copy, a death between the two writes leaves a record and a copy that do not belong together. With the version in the name, the new copy is written beside the old one, and replacing the record, one rename, makes it the accepted one: a reader finds the old pair or the new pair and never a mixed one. | `CLAUDE.md` “Design rules” (writes go through a temporary file and a rename; no locks); concept “Workflow version” (“the number in the daemon never differs from what actually runs”). Assumption A2 |
| D6 | Who gives the version number | The store. `accept_workflow` takes the text and what the record holds besides the version, compares the hash with the accepted one, and assigns the number. It also compares the base version of the caller, when there is one, inside the same call | The number depends on what is stored, and “the comparison and the change are one step” (016, B30) is then a property of the store and not of the care of every caller. | Concept “Workflow version” (the daemon assigns it; it goes up by one for a new hash), “Agents working at the same time”; 016, B30 and B31 |
| D7 | The same file again | When the text has the accepted hash, there is no new version. The record takes the `source_root` of the call, and its `source_file` when the call has one; the version, the hash, `accepted_at`, `accepted_by` and `through` stay. When nothing differs, nothing is written | Case 2 of B31 and step 3 (b) of B39 of 016, word for word: an apply changes the source root and leaves the file of the record alone, a reload gives both. | 016, B31, B39 and the note for 111. Assumption A3 |
| D8 | The version after a removal | The count goes on: a workflow that returns under a name gets one more than the last version that name had. The removal keeps the last record, as the file `removed.json`, and the next accept reads the number from it | The run history of a removed workflow stays, and every run names its workflow version. If the count started again, two different files of one workflow name would both be “version 1” in the history of one space. | Concept “Workflow version” (the version and the hash are stored in every run), “Investigation commands” (deleting a workflow: the run history stays); 016, design review 2, finding 7. Assumption A4 |
| D9 | What a removal keeps | A removal removes the record and the accepted copy, and nothing else. The paused state, the last scheduled interval, the audit trail and the version count stay, and hold again when a workflow of that name is accepted. It is one rule, for the delete command and for a removal by the reload | A file can be gone for one check, during a sync, and the reload then removes its workflow (016, B39, step 4). If the paused state went with it, a workflow that an operator paused would run on its schedule as soon as the file is back. A paused workflow that nobody expects is visible in every list; a run that nobody expects is not undone. | Concept “Pausing a workflow” (the paused state is stored in the data root, not in the YAML); 016, B32 and the note for 111 with the advice of its design review 1. Assumption A5 |
| D10 | Earlier versions | Only the latest accepted copy is kept. After a new version is accepted, the store removes every older copy | The concept says so; a run holds the copy it started from (110). | Concept “Workflow version” (“The daemon keeps only the latest accepted copy. Older versions are found in the run folders”) |
| D11 | Reading the accepted copy | The bytes are compared with the hash of the record at every read. A copy that is missing, has another hash or is not text is an error that names the file. A record that is there and cannot be used is an error too, never “no workflow”. The store repairs nothing when it reads; accepting the same text again writes a missing or damaged copy anew | As D12 and D13 of 110: a file that was cut short by a crash of the machine can still parse, and an empty or shortened file is not a missing one. A run must never start from bytes that are not the accepted version. | 014 design review 2, finding 13, and 014 specification, section 11 (“a file that cannot be read”); 110 specification, D12 and D13. Assumption A6 |
| D12 | The copy is text | The interface takes and returns the accepted copy as a `String`, and stores its bytes unchanged | 016 defines the accepted copy as UTF-8 text (its A49, B23), `WorkflowDetail::new` takes text, and a `String` cannot hold anything else. The engine turns it into the bytes of a new run with `into_bytes`. | 016, B23 and the note for 111; `CLAUDE.md` “Serialization” (Pero copies workflow files byte for byte) |
| D13 | Where an audit record is written | One file per record, `audit/<number>.json` in the folder of the workflow. The number counts the records of that workflow from 1 and is written with ten digits; the next number is one more than the greatest in the folder | 012 defines the audit record as a state file document written “once per event”. One file per record is written like every other state file, through a temporary file and a rename, with one writer and no lock; a line appended to a shared file is neither. The number gives the order of the writes, which a time cannot: two records can have one time, and a clock can be set back. | 012 specification, section 5.6 and its table of state files; `CLAUDE.md` “Design rules” (one writer, a temporary file and a rename). Assumption A7 |
| D14 | Which events get an audit record, and who writes it | The store writes the record itself, inside `accept_workflow` and `remove_workflow`: one for every write of the record of a workflow and one for every removal. So a new version gets one, a record that takes another source gets one, with the caller and the time of that call, and a call that changes nothing gets none. A started run gets none: its run context names who started it and how | The record and the change are written in one order, which only the store can keep. “Who changed a workflow” is every change of what the daemon runs: another source root changes which copy of an application the steps run, and the record itself keeps the earlier caller (016, note for 221). “Who started” is already in every run (`started_by`, `trigger`); a second file per run would double the writes of a start and grow without end. | Concept “Access” (“History records who started or changed a workflow”); 012, note for 111; 016, notes for 221 and 222. Assumptions A8 and A9 |
| D15 | When the audit record is written | Before the change it describes. If the change then fails, the store removes the record again | A change that the daemon made then always has its record, also when the daemon dies between the two writes. The other order would lose the record of a change in that case. It is the order of the marker of 110 (its D8): what is written first is the thing that may be left over. | 110 specification, D8. Assumption A8 |
| D16 | The audit trail of a removed workflow | It stays, and it goes on when the name returns. Nothing shortens it in the first version | It is the only place that says who removed a workflow. | Concept “Access”. Assumption A10; a note for the person |
| D17 | The paused state and the last interval | Whole documents, each in a file of its own, written by the caller and replaced as a whole. A write for a workflow that does not exist is refused | The store keeps whole documents and judges none (110, D3). Without the refusal a wrong call would create the folder of a workflow that never was. | Concept “Pausing a workflow”, “Intervals and memory between runs” (“a small file per workflow with the last scheduled interval”); 012 specification, section 5.6. Assumption A11 |
| D18 | What the store knows about a workflow | Where its documents belong, and the hash of its text. It does not read the YAML, does not check a path, and takes the caller, the time and `through` as given | A file is accepted by the task that ran the preflight check. A store that looked into the text would be a second place for that decision. | Concept “Preflight check”; `CLAUDE.md` “Design rules” (a version that fails the preflight check is never accepted) |
| D19 | Memory | Nothing of this interface is kept in memory, and nothing is read when a store is made. Every call reads the few small files it needs | The lightness budget: 100 workflows cost the idle daemon nothing here. What the scheduler keeps in memory is its own decision. | `CLAUDE.md` “Design rules” (lightness budget) |
| D20 | Who writes | The daemon is the one writer of everything below `workflows`. `pero apply` and the reload command are requests to the daemon. A second process, such as `pero prune`, may call the reading methods and nothing else | The design rule; and prune has nothing to remove here. | `CLAUDE.md` “Design rules” (every state file has exactly one writer; only the daemon knows the file layout) |
| D21 | Errors | Three new enums: `ReadWorkflowError`, `ChangeWorkflowError`, `WriteWorkflowError`. `StorageError` gets no new variant, and no variant of an enum of 110 changes | A frozen test helper of 110 matches `StorageError` without a wildcard, and frozen cases build the variants of the other enums by their fields. By the sizes of their fields the new enums are no larger than `WriteStateError`, which the linter accepts as the error of a plain function. | `CLAUDE.md` “Errors”; 110 code review 1, finding 2 |
| D22 | How the task is tested | As 110: the acceptance tests call `pero-state` in process, in temporary folders, with no `Sandbox`, no daemon, no clock and no signal. Every time is a `Timestamp` that the test passes | The crate is a library, and nothing of this task is reachable through the socket yet. | 110 specification, D17; `CLAUDE.md` “Tests and time” |

Not decided here: how the run history is listed (section 12, “Split”), what the reload and the apply do with a workflow whose record cannot be read (221, 222), what the scheduler does with the last interval of a workflow that returns (210), and whether the audit trail ever gets a retention (the person).

## 3. Changes outside the crate

None in code.

- The acceptance test author adds one test target, the folder `tests/acceptance/tests/state_workflows/` with a `main.rs`. `tests/acceptance/Cargo.toml` needs no new line: `pero-state`, `pero-contracts`, `tempfile` and `tokio` are there.
- `docs/open-questions.md` gets the section `## 111-state-workflows`.

## 4. The crate

`crates/pero-state/Cargo.toml` does not change. The rules L1 to L5 of the 110 specification hold for the new code too:

- The crate root stays flat (L1): `src/lib.rs` re-exports the names of section 5 of 110 and of section 5 of this specification, and declares no public module. Its crate documentation names `WorkflowStore` next to `RunStore`, and says that 112 adds the reading of a step log and that the listing of the run history and the removal of runs are tasks of their own.
- Every path below `workflows` is built in the one layout module (L3), and every file operation goes through the helpers of L4. This task needs no new helper: it creates folders, writes, removes a file, looks at a path, reads and lists.
- The switch of L4 is used by the unit tests of this task as it is: per store value.

The names of the private modules and files are the developer’s. A layout that keeps this task apart from the files that 112 and the split task will edit: the trait and its values in a file of their own next to `store.rs`, and the implementation in a file of its own below `src/file/`.

## 5. Interface

Everything below is exported from the crate root. A path in an error is a `String` (L5).

### 5.1 Values

```rust
use pero_contracts::state::{AcceptedThrough, AcceptedWorkflow, Actor, AuditRecord};
use pero_contracts::{SpaceName, Timestamp, WorkflowName};

/// A workflow file that the caller has decided to accept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewVersion {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The workflow. The store does not look for the name in `yaml`.
    pub workflow: WorkflowName,
    /// The text of the workflow file. Its bytes become the accepted copy, unchanged.
    pub yaml: String,
    /// The time of the command.
    pub accepted_at: Timestamp,
    /// Who asked for it.
    pub accepted_by: Actor,
    /// Through what the file comes.
    pub through: AcceptedThrough,
    /// The root of the source of the file, if it has one.
    pub source_root: Option<String>,
    /// The file it was read from, for a file of a folder-managed space.
    pub source_file: Option<String>,
}

/// The answer of `WorkflowStore::accept_workflow`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Acceptance {
    /// The record before the call; `None` when the workflow did not exist.
    pub previous: Option<AcceptedWorkflow>,
    /// The record after the call.
    pub accepted: AcceptedWorkflow,
}

/// An accepted workflow: its record and the text of its accepted copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcceptedCopy {
    /// The record.
    pub record: AcceptedWorkflow,
    /// The text of the accepted copy. Its hash is `record.hash`.
    pub yaml: String,
}

/// The audit trail of one workflow.
#[derive(Debug)]
pub struct AuditTrail {
    /// The records that could be read, the oldest first.
    pub records: Vec<AuditRecord>,
    /// One error for every record file that could not be used, in the order of the files.
    pub damaged: Vec<ReadWorkflowError>,
}
```

`Acceptance` is what `pero_contracts::api::WorkflowApplyResponse::new` is built from: `previous` and `accepted`, each through `AcceptedVersion::new`.

### 5.2 The interface for workflows

```rust
use pero_contracts::state::{AcceptedWorkflow, Actor, LastInterval, PausedState};
use pero_contracts::{SpaceName, Timestamp, WorkflowName};

/// What the daemon keeps per workflow. The methods wait; the trait is used through generics
/// and asks for no `Send` (`CLAUDE.md`, "Interfaces that wait").
///
/// The four methods that write (`accept_workflow`, `remove_workflow`, `write_paused_state`,
/// `write_last_interval`) are for the daemon alone: it is the one writer.
pub trait WorkflowStore {
    /// Makes the file the accepted version of its workflow, or, when its text is the
    /// accepted one, lets the record take the source of this call. With a base version
    /// the call is refused unless that is the accepted version.
    async fn accept_workflow(
        &self,
        new: &NewVersion,
        base_version: Option<u32>,
    ) -> Result<Acceptance, ChangeWorkflowError>;

    /// Removes a workflow: its record and its accepted copy. Returns the record that was
    /// removed, or `None` when the workflow does not exist.
    async fn remove_workflow(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
        at: Timestamp,
        by: &Actor,
    ) -> Result<Option<AcceptedWorkflow>, ChangeWorkflowError>;

    /// The record of a workflow, or `None` when the workflow does not exist.
    async fn accepted_record(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<AcceptedWorkflow>, ReadWorkflowError>;

    /// The record of a workflow with the text of its accepted copy, checked against the
    /// hash of the record; `None` when the workflow does not exist.
    async fn accepted_workflow(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<AcceptedCopy>, ReadWorkflowError>;

    /// The workflows that exist in a space, in ascending order.
    async fn workflow_names(&self, space: &SpaceName) -> Result<Vec<WorkflowName>, StorageError>;

    /// The paused state of a workflow, or `None` when it has none.
    async fn paused_state(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<PausedState>, ReadWorkflowError>;

    /// Replaces the paused state of the workflow that the document names.
    async fn write_paused_state(&self, state: &PausedState) -> Result<(), WriteWorkflowError>;

    /// The last scheduled interval of a workflow, or `None` when it has none.
    async fn last_interval(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<Option<LastInterval>, ReadWorkflowError>;

    /// Replaces the last scheduled interval of the workflow that the document names.
    async fn write_last_interval(&self, last: &LastInterval) -> Result<(), WriteWorkflowError>;

    /// The audit trail of a workflow, the oldest record first.
    async fn audit_trail(
        &self,
        space: &SpaceName,
        workflow: &WorkflowName,
    ) -> Result<AuditTrail, StorageError>;
}

impl WorkflowStore for FileStore { /* section 7 */ }
```

`FileStore` itself gets no new public method: `FileStore::new` and `data_root` are those of 110.

### 5.3 Errors

All three derive `Debug` and `thiserror::Error`, and none is `#[non_exhaustive]`. `StorageError` is the enum of 110, unchanged. The message of a variant is given after it; `{…}` stands for the `Display` text of the field.

```rust
use pero_contracts::state::{ReadError, WriteError};
use pero_contracts::{ContentHash, SpaceName, WorkflowName};

/// Why something of a workflow was not read.
pub enum ReadWorkflowError {
    /// The file is there and is not a document of its kind that this build reads.
    /// "the file {path} cannot be used"
    Document { path: String, #[source] source: ReadError },
    /// The document is whole and names another space or workflow than its place.
    /// `kind` is `StateFile::KIND` of the document, for example `accepted workflow`.
    /// "the {kind} in the file {path} belongs to another place"
    Misplaced { path: String, kind: &'static str },
    /// The record is there and the accepted copy that it names is not.
    /// "the accepted copy {path} is missing"
    CopyMissing { path: String },
    /// The accepted copy does not have the hash that its record names.
    /// "the accepted copy {path} has the hash {found}, and its record names {expected}"
    CopyHash { path: String, expected: ContentHash, found: ContentHash },
    /// The accepted copy has the hash of its record and is not UTF-8 text.
    /// "the accepted copy {path} is not UTF-8 text"
    CopyNotText { path: String },
    /// The storage refused an operation. Transparent: the message and the source are those
    /// of the `StorageError`.
    Storage(#[from] StorageError),
}

/// Why a workflow was not accepted or not removed.
pub enum ChangeWorkflowError {
    /// The base version of the caller is not the accepted version. `found` is the accepted
    /// version, or `None` when the workflow does not exist.
    /// With `found: Some(3)`:
    /// "the workflow {workflow} of the space {space} is not at the version {base}: its accepted version is 3"
    /// With `found: None`:
    /// "the workflow {workflow} of the space {space} is not at the version {base}: it does not exist"
    Conflict { space: SpaceName, workflow: WorkflowName, base: u32, found: Option<u32> },
    /// The last version of the workflow is the greatest number there is.
    /// "the workflow {workflow} of the space {space} has the version 4294967295, and there is no next one"
    VersionOverflow { space: SpaceName, workflow: WorkflowName },
    /// The audit trail of the workflow holds the greatest number there is.
    /// "the audit trail of the workflow {workflow} of the space {space} has the number 4294967295, and there is no next one"
    AuditFull { space: SpaceName, workflow: WorkflowName },
    /// A document could not be turned into the bytes of its file.
    /// "a document of the workflow {workflow} of the space {space} cannot be written"
    Encode { space: SpaceName, workflow: WorkflowName, #[source] source: WriteError },
    /// A file that the change must read is there and is not a document of its kind.
    /// "the file {path} cannot be used"
    Document { path: String, #[source] source: ReadError },
    /// A document that the change must read names another space or workflow than its place.
    /// "the {kind} in the file {path} belongs to another place"
    Misplaced { path: String, kind: &'static str },
    /// The storage refused an operation. Transparent.
    Storage(#[from] StorageError),
}

/// Why a paused state or a last interval was not written.
pub enum WriteWorkflowError {
    /// The workflow that the document names does not exist.
    /// "the workflow {workflow} does not exist in the space {space}"
    NotFound { space: SpaceName, workflow: WorkflowName },
    /// The document could not be turned into the bytes of its file.
    /// "a document of the workflow {workflow} of the space {space} cannot be written"
    Encode { space: SpaceName, workflow: WorkflowName, #[source] source: WriteError },
    /// The storage refused an operation. Transparent.
    Storage(#[from] StorageError),
}
```

- `Conflict`, `VersionOverflow`, `AuditFull`, `NotFound`, `Misplaced`, `CopyMissing`, `CopyHash` and `CopyNotText` have no source.
- `ChangeWorkflowError::Encode` cannot occur with the documents of format 1: the store builds them with the format that it writes. The variant exists because the encoder returns a `Result` and the store never panics.
- No function of this task holds a `CreateRunError`, and none gets a lint attribute for the size of its error (D21).

## 6. Layout

Everything of this task is below the folder `workflows` of the data root. `DIR` stands for `workflows/<space>/<workflow>`, where `<space>` and `<workflow>` are the texts of the names; they hold no dot and no slash (010, the name rule).

| Path below the data root | What | Created or written | Removed |
| --- | --- | --- | --- |
| `workflows/`, `workflows/<space>/`, `DIR/` | Folders | By the first accept of a workflow (AC7, step 1) | Never |
| `DIR/accepted.json` | The record: an `AcceptedWorkflow` document. The workflow exists exactly when something is at this path | `accept_workflow` | `remove_workflow` |
| `DIR/v<version>.yaml` | The accepted copy of the version `<version>`: the bytes of the workflow text | `accept_workflow` | The cleanup after a newer version is accepted and after a removal |
| `DIR/removed.json` | The tombstone: the last record of the workflow before its last removal, an `AcceptedWorkflow` document. It carries the version count | `remove_workflow` | Never; the next removal replaces it |
| `DIR/paused.json` | A `PausedState` document | `write_paused_state` | Never |
| `DIR/last-interval.json` | A `LastInterval` document | `write_last_interval` | Never |
| `DIR/audit/` | Folder | By the first accept | Never |
| `DIR/audit/<number>.json` | One `AuditRecord` document | `accept_workflow`, `remove_workflow` | Only by the call that wrote it, when its change failed (AC8, RM3) |

- LY1. Every path that the store uses or puts into an error is `data_root()`, a slash, and the path of the row; for the root `/` it starts with one slash (110, F3).
- LY2. The name of an accepted copy is `v`, the version in decimal digits without a sign and without a leading zero, and `.yaml`: `v1.yaml`, `v12.yaml`, `v4294967295.yaml`. A name of this form with a number from 1 to 4294967295 is *a copy name*; `v0.yaml`, `v01.yaml`, `v4294967296.yaml`, `V1.yaml` and `v1.yml` are not.
- LY3. The name of an audit record is its number in exactly ten decimal digits, with zeros in front, and `.json`: `0000000001.json`, `4294967295.json`. A name of this form with a number from 1 to 4294967295 is *a record name*; `0000000000.json`, `1.json`, `00000000001.json`, `4294967296.json`, `9999999999.json` and `0000000001.json.bak` are not.
- LY4. Below `workflows/<space>` the store looks only at folders whose name is a `WorkflowName`. In `DIR` it reads only the names of the table, and in `DIR/audit` only record names. Everything else is left alone and ignored: a temporary file of an interrupted write (its name starts with a dot), a file of another name, a link.
- LY5. In an API-managed space the accepted copy is the workflow file itself (concept “Workflow version”): there is no other file of the workflow. The store keeps the workflows of both kinds of space in the same way.

## 7. Behaviour

“The workflow” of a call is the one that its arguments or its document name. An error named without its enum is a variant of the error type of the method. Where a statement says “nothing is changed”, the tree below the data root, compared with `pero_acceptance::tree`, is the same before and after the call. `current` is the record of the workflow as RD1 reads it at the start of a call.

### General

- GN1. Every name of section 5 can be imported from the crate root, and the crate has no public module.
- GN2. `WorkflowStore` has no supertrait and no `Send` or `Sync` bound. A function `async fn f<S: WorkflowStore>(store: &S)` can call every method, a function with the bound `S: RunStore + WorkflowStore` can call the methods of both, and an `Rc<FileStore>` can be moved into a task started with `tokio::task::spawn_local` on `#[tokio::test(flavor = "local")]` and used there.
- GN3. Every future that a method of `WorkflowStore` returns for a `FileStore` is ready at its first poll, also outside every runtime. So a call runs from its start to its end before any other code of the thread runs, and no other call takes effect in the middle of it.
- GN4. The store reads no clock, starts no process, sends no signal, opens no network connection, uses no randomness, logs nothing and prints nothing. Every time in a document is one that the caller passed.
- GN5. A workflow *exists* exactly when something is at its `accepted.json`, whatever it is.
- GN6. The store keeps nothing of this interface in memory. Making a `FileStore` reads nothing; every call reads what the files hold at that moment; and a second `FileStore` over the same data root gives the same answers as the first.
- GN7. Every file is written with `pero_platform::write_atomic`. The bytes of a document are those of `StateFile::to_json`, a document is read with `StateFile::from_json`, and the bytes of an accepted copy are the bytes of the text. The store takes no lock and subscribes to no file system event.
- GN8. The six reading methods (`accepted_record`, `accepted_workflow`, `workflow_names`, `paused_state`, `last_interval`, `audit_trail`) create nothing, write nothing and remove nothing: a data root that did not exist before them does not exist after them.
- GN9. No method of `WorkflowStore` reads, lists, looks at, creates or changes anything outside the folder `workflows` of the data root. It works the same whatever is at `runs` and at `active`, also when they are plain files.
- GN10. What this interface removes: `accepted.json` in a removal (RM2); accepted copies in a cleanup (AC7, RM2); and an audit record that the same call wrote, when the change that it describes failed (AC8, RM3). It removes nothing else: no paused state, no last interval, no tombstone, no other audit record and no folder. G5 of 110, by which the store removes nothing but a marker, speaks of `RunStore`; this statement is the one for `WorkflowStore`.
- GN11. The store checks where a document belongs, and the hash of a workflow text, and nothing else (D18). It does not read the YAML, so the empty text and a text that is not YAML are stored like any other; it does not look for the name of the workflow in the text; it does not compare times; it does not check `source_root` or `source_file`; and it takes `accepted_by`, `through`, `at` and `by` as given.
- GN12. The store relies on the design rule that a state file has one writer: the daemon. The four writing methods are called by one process, and nothing detects a second one. A second process may call the reading methods at any time; CR7 says what it can find.

### Accepting

- AC1. `accept_workflow` reads `current`. An error of that read is returned in the variant of the same name (`Document`, `Misplaced`, `Storage`), and nothing is changed.
- AC2. The base version. When `base_version` is `Some(n)` and `current` is not a record with the version `n`, the call returns `Conflict { space, workflow, base: n, found }`, where `found` is the version of `current`, or `None` when the workflow does not exist; nothing is changed. So every `n` conflicts for a workflow that does not exist, also one that was removed at the version `n`, and 0 always conflicts. This check comes before anything else is read, created or written. With `None` nothing is compared.
- AC3. `hash` is `ContentHash::of(new.yaml.as_bytes())`. The call is *the same file* when the workflow exists and `current.hash` equals `hash`, and *a new version* otherwise: when the workflow does not exist, or its accepted hash is another one. Only the accepted hash counts, not the hashes of earlier versions: after the texts `Y1`, `Y2` and `Y1` again, the workflow has the version 3.
- AC4. The same file, the copy. The store reads the file `v<current.version>.yaml`. When nothing is at that path, or its bytes do not have the hash `hash`, the store writes the file with the bytes of `new.yaml`; otherwise it does not touch it. A failure of the read or of the write is `Storage`, and nothing else is changed.
- AC5. The same file, the record. `next` is `current` with two members replaced: `source_root` becomes `new.source_root`, also when that is `None`; and `source_file` becomes `new.source_file` when that is `Some`, and stays otherwise. The version, the hash, `accepted_at`, `accepted_by` and `through` are those of `current`, whatever `new` holds. When `next` equals `current`, the call is done: it writes no record and no audit record. Otherwise the store makes the bytes of `next` and of its audit record (AU5), then does the steps 2, 4 and 5 of AC7 with `next` as the record; AC8 holds for them.
- AC6. A new version, the number and the record. The base of the number is `current.version` when the workflow exists. When it does not, the store reads the tombstone `removed.json` as it reads a record (RD1): its version is the base, and the base is 0 when there is no tombstone. An error of that read is returned in the variant of the same name, and nothing is changed. A tombstone is never read while the workflow exists. When the base is 4294967295, the call returns `VersionOverflow` and nothing is changed. Otherwise the version is the base plus 1, and the record is

  ```rust
  AcceptedWorkflow {
      format: AcceptedWorkflow::FORMAT,
      space: new.space, workflow: new.workflow,
      version, hash,
      accepted_at: new.accepted_at, accepted_by: new.accepted_by, through: new.through,
      source_root: new.source_root, source_file: new.source_file,
  }
  ```

  The store makes the bytes of the record and of its audit record (AU5) before step 1 of AC7; a failure is `Encode`, and nothing is changed.
- AC7. A new version, the storage steps, in this order:
  1. The folder `DIR` is created, with every folder above it that is missing.
  2. The folder `DIR/audit` is created, alone, when nothing has its name; the names in it are listed, and the number of the audit record is found (AU2). When there is no next number, the call returns `AuditFull`.
  3. The copy `DIR/v<version>.yaml` is written with the bytes of `new.yaml`.
  4. The audit record `DIR/audit/<number>.json` is written.
  5. The record `DIR/accepted.json` is written. From the moment this write is done, the version is the accepted one.
  6. The cleanup: the names in `DIR` are listed, and every regular file with a copy name (LY2) other than `v<version>.yaml` is removed.
- AC8. Failures of the storage steps.
  - A failure of one of the steps 1 to 4 is returned as `Storage` (or as `AuditFull`). The workflow is as it was: `accepted_record` and `accepted_workflow` return what they returned before the call. What the steps before the failed one made stays: the folders, and from step 3 on the file `v<version>.yaml`, which nothing reads.
  - When step 5 fails, the store removes the audit record of step 4 and returns the failure of step 5 as `Storage`. A failure of that removal is not reported. The workflow is as it was.
  - A failure in step 6 is not reported: the call returns `Ok`, and the next cleanup removes what this one left.
- AC9. The answer is `Acceptance { previous, accepted }`. `previous` is `current`: `None` when the workflow did not exist, also when a tombstone is there. `accepted` is the record after the call: the new record of AC6, `next` of AC5, or `current` when nothing differed, and then `previous` is `Some` of the same value.
- AC10. After a successful `accept_workflow`, `accepted_workflow` returns `Some(AcceptedCopy { record, yaml })` with `record` equal to `accepted` of the answer and `yaml` equal to `new.yaml`, byte for byte.
- AC11. An accept touches nothing but `accepted.json`, copies and the audit trail of its workflow: the paused state, the last interval and the tombstone of the workflow stay as they are, and so does every file of every other workflow.

### Removing

- RM1. `remove_workflow` reads `current`. An error of that read is returned in the variant of the same name, and nothing is changed. When the workflow does not exist, the call returns `Ok(None)`, and nothing is changed or created, also when a tombstone is there.
- RM2. Otherwise the store makes the bytes of the tombstone, which are `current.to_json()`, and of the audit record (AU5); a failure is `Encode`, and nothing is changed. Then, in this order:
  1. The folder `DIR/audit` is created, alone, when nothing has its name; the names in it are listed, and the number of the audit record is found (AU2). When there is no next number, the call returns `AuditFull`.
  2. The tombstone `DIR/removed.json` is written.
  3. The audit record `DIR/audit/<number>.json` is written.
  4. The record `DIR/accepted.json` is removed. From the moment this is done, the workflow does not exist.
  5. The cleanup: the names in `DIR` are listed, and every regular file with a copy name is removed.
- RM3. A failure of one of the steps 1 to 3 is returned as `Storage` (or as `AuditFull`), and the workflow is as it was; a tombstone that step 2 wrote stays, and nothing reads it while the workflow exists (AC6). When step 4 fails, the store removes the audit record of step 3, without reporting a failure of that removal, and returns the failure of step 4 as `Storage`; the workflow is as it was. A failure in step 5 is not reported.
- RM4. The answer is `Ok(Some(current))`. Afterwards `accepted_record` and `accepted_workflow` return `None`, and `workflow_names` does not hold the workflow.
- RM5. A removal touches nothing but `accepted.json`, the copies, `removed.json` and the audit trail of its workflow. The paused state and the last interval stay and are still read (SD5). Nothing below `runs` or `active` is looked at: the runs of the workflow stay in the history, and a run of it that is not finished goes on.
- RM6. The version count goes on. After a removal at the version `n`, the next successful `accept_workflow` for the same space and name gives the version `n + 1`, whatever its text is, also the text that was removed; its `previous` is `None`. The tombstone stays where it is; it is replaced by the next removal.

### Reading

- RD1. `accepted_record` reads `DIR/accepted.json`. When nothing is at the path, also because a folder above it is missing, it returns `Ok(None)`. When the bytes are not an `AcceptedWorkflow` document that this build reads (the file is empty, cut short, of another kind, or of a newer format), it returns `Document { path, source }`. When the document names another space or another workflow than its place, it returns `Misplaced { path, kind: "accepted workflow" }`. When the system refuses the read, as for a folder at the path or for a plain file above it, it returns `Storage(StorageError::Read { path, .. })`. It reads nothing else: not the copy and not the tombstone.
- RD2. `accepted_workflow` reads the record as RD1 does, with the same answers, and returns `Ok(None)` when the workflow does not exist. Then it reads `DIR/v<record.version>.yaml`. It returns `CopyMissing { path }` when nothing is at the path, and `Storage(StorageError::Read { path, .. })` when the system refuses the read. With the bytes of the file it checks two things, in this order: `CopyHash { path, expected: record.hash, found }` when the bytes have another hash, `found` being the hash of the bytes; then `CopyNotText { path }` when the bytes are not UTF-8. Otherwise it returns the record with the bytes as `yaml`, so `ContentHash::of(yaml.as_bytes())` equals `record.hash`.
- RD3. `workflow_names` lists the folder `workflows/<space>`. It returns the names of the entries that are folders, whose name is a `WorkflowName` and in which something is at `accepted.json` (GN5), in ascending order of `WorkflowName`. It opens no file. When nothing is at `workflows/<space>`, the list is empty. A failure of the listing is `StorageError::ListFolder` with the path of the folder, and a failure of a look is `StorageError::Inspect` with the path of the `accepted.json`.
- RD4. A workflow that cannot be read harms no other: the reads of one workflow open no file of another, and `workflow_names` lists a workflow whose record is damaged like every other one that exists. So a caller that reads the workflows of a space one by one gets an error for the damaged one alone.
- RD5. A reading method never looks at whether the copy, the paused state or the last interval “should” be there: each returns what its own files hold.

### The paused state and the last interval

`write_paused_state` and `write_last_interval`, and `paused_state` and `last_interval`, follow the same statements; the file is `paused.json` for a `PausedState` and `last-interval.json` for a `LastInterval`.

- SD1. A write does three things in this order. It makes the bytes of the document with `to_json`; a failure is `Encode { space, workflow, source }` with the names of the document. It looks whether the workflow that the document names exists (GN5); when it does not, it returns `NotFound { space, workflow }`. It writes the file. Before the write nothing is created or changed, so `Encode` and `NotFound` change nothing, and no folder is ever created by these two methods.
- SD2. The write replaces the whole document: after it the file holds `to_json()` of the document, and the read returns it. The store does not compare the document with the one that was there; whether a pause of a paused workflow records anything is the caller’s rule (016, B33).
- SD3. A failure of the look is `Storage(StorageError::Inspect { path, .. })` with the path of the `accepted.json`, and a failure of the write is `Storage(StorageError::Write { path, .. })` with the path of the file; the file is as it was.
- SD4. A read returns `Ok(None)` when nothing is at the path of the file; `Document { path, source }` when the bytes are not a document of the kind; `Misplaced { path, kind }` with the kind `paused state` or `last interval` when the document names another space or workflow than its place; `Storage(StorageError::Read { path, .. })` when the system refuses the read.
- SD5. The two documents belong to the name of the workflow in its space, not to a version of it. No accept and no removal touches them, and the reads do not look at whether the workflow exists: after a removal they return what was written before it, and when a workflow of that name is accepted again, they still do. Only the writes are refused while the workflow does not exist.

### The audit trail

- AU1. The audit trail of a workflow is the set of files with a record name (LY3) in `DIR/audit`, in the order of their numbers.
- AU2. The number of a new record is one more than the greatest number among the names of the folder that are record names, whatever kind of entry has the name, and 1 when there is none. A gap below the greatest number is not filled.
- AU3. When the greatest number is 4294967295, there is no next one: the call returns `AuditFull` before it writes a file. The folders of the steps before may have been created.
- AU4. An audit record is written by `accept_workflow` and `remove_workflow` alone, exactly one for each write of `accepted.json` (AC5, AC7) and one for each removal of it (RM2). A call that returns an error from before its audit step, a `Conflict`, an accept in which nothing differs, a write of a paused state or of a last interval, and anything about a run: none of these writes an audit record.
- AU5. The record is `AuditRecord { format: AuditRecord::FORMAT, at, by, space, workflow, event }` with the space and the workflow of the call, and:
  - for a new version (AC6): `at` is `new.accepted_at`, `by` is `new.accepted_by`, and the event is `WorkflowAccepted { version, hash, through: new.through }` with the new version;
  - for a record that takes another source (AC5): `at` is `new.accepted_at`, `by` is `new.accepted_by`, and the event is `WorkflowAccepted { version: current.version, hash, through: new.through }`. The time, the caller and `through` are those of this call, also where the record keeps the earlier ones;
  - for a removal: `at` and `by` are the arguments, and the event is `WorkflowDeleted { version: current.version }`.
- AU6. The audit record is written before the change that it describes, and removed again by the same call when that change fails (AC8, RM3). The trail of a workflow stays when the workflow is removed and goes on, with the next number, when the name is accepted again.
- AU7. `audit_trail` lists `DIR/audit`. When nothing is at that path, it returns an empty trail: no records and nothing damaged. For every record name, in the order of the numbers, it reads the file. A document that names the space and the workflow of the call goes to `records`. A file that cannot be used goes to `damaged` instead, as the error that SD4 would give for it: `Document`, `Misplaced` with the kind `audit record`, or `Storage(StorageError::Read { .. })`, each with the path of the file. A file that is gone when it is read is left out. So `records` and `damaged` are each in the order of the numbers, and one damaged record hides no other.
- AU8. The only error of `audit_trail` itself is a failure of the listing: `StorageError::ListFolder` with the path of the folder `audit`. An audit record with the event `run_started`, which the store never writes, is read and returned like any other.

### What a crash leaves

The first seven statements are about the death of the daemon process at any moment of a call. `write_atomic` promises for it that a file is as it was or holds the whole new content (014, AW11).

- CR1. A new version (AC7). Before step 3: at most empty folders. After step 3: a copy `v<version>.yaml` that no record names. After step 4: also an audit record of a version that was not accepted. After step 5: the new version is accepted, and copies of older versions may still be there. At every point `accepted_workflow` returns a whole pair: the earlier record with the earlier text, or `None` for a first version, until step 5 is done, and the new record with the new text from then on. No point leaves a record whose copy is missing or has another hash.
- CR2. The same call again, after a death before step 5, takes the same version number: the copy is written over, and a second audit record with the next number is written. After a death after step 5 it is the same file (AC3) and writes nothing.
- CR3. A record that takes another source (AC5): the death leaves the earlier record, with or without the audit record of the change, or the new record with its audit record.
- CR4. A removal (RM2). After step 2: the workflow exists, with a tombstone that equals its record and that nothing reads. After step 3: also an audit record of a removal that did not happen. After step 4: the workflow does not exist, the tombstone carries its count, and its copy may still be there until the cleanup of the next accept or the next removal of that name.
- CR5. A folder `DIR` without `accepted.json` is what a removal leaves, and what a death inside the first accept of a name leaves. It is not a workflow (GN5): `workflow_names` leaves it out and `accepted_record` returns `None`.
- CR6. So for the death of the process: every write and every removal of `accepted.json` has its audit record, written before it. An audit record whose change did not happen exists only after a death between the audit step and the step after it, or when that step and the removal of the record both failed.
- CR7. A temporary file of an interrupted write, named `.` + name + `.tmp`, can stay in `DIR` and in `DIR/audit`. It is never read, never listed by `workflow_names`, never counted by AU2 and never removed by a cleanup (LY4), and the next write of the same file replaces it (014, AW4). A second process that reads while the daemon writes finds every single file whole; between the steps of a call it can find what CR1 to CR4 describe, and it can read a record and then find that the cleanup of a newer version has already removed its copy, which it reports as `CopyMissing`. No process other than the daemon reads accepted workflows in the first version.
- CR8. After a crash of the whole machine nothing more is promised than 014 promises (AW11): a file written shortly before can be empty, cut short or missing, whatever the order of the steps was. Then: a record that is empty or cut short is `Document`, never “no workflow” (RD1), until a person replaces or removes the file; a copy that is missing or cut short is `CopyMissing` or `CopyHash` (RD2), and the next accept of the same text writes it anew (AC4); a tombstone that is damaged makes the next accept of that name fail with `Document` (AC6), and one that is missing lets the count start again at 1; a damaged audit record is listed as damaged (AU7); a damaged paused state or last interval is `Document` (SD4). The store repairs nothing when it reads.

### Workspace

- CT1. `crates/pero-state/Cargo.toml` is unchanged, and `Cargo.lock` is unchanged: no package and no dependency line is new.
- CT2. `StorageError` has the six variants of 110 and no other; no variant and no message of `CreateRunError`, `WriteStateError`, `ReadStateError` or `DataRootError` changes; the signatures of `RunStore` and of `FileStore::new` and `FileStore::data_root` are those of 110.
- CT3. The rules L1 to L5 of 110 hold for the whole crate: no public module, no code that differs between Linux and macOS, every path built in the layout module, every file operation through the helpers of L4, no `Path` in a public signature. The source of the crate still holds neither of the two texts that case 81 of 010 forbids, in comments too.
- CT4. No function of the crate gets a lint attribute (`allow` or `expect`) that 110 does not have.
- CT5. `scripts/check.sh` passes, the frozen acceptance tests of the earlier tasks pass unchanged, and nothing in `crates/pero`, `crates/pero-contracts`, `crates/pero-platform` or `tests/acceptance/src` changes.

## 8. Examples

The data root is `/srv/pero/data`, the space `team`, the workflow `portal-export`, so `DIR` is `/srv/pero/data/workflows/team/portal-export`. `Y1` and `Y2` are two workflow texts of 84 bytes each:

```text
Y1 = "format: 1\nname: portal-export\nsteps:\n  - id: fetch\n    run: echo hi\n    timeout: 1m\n"
Y2 = the same with "timeout: 2m"
H1 = sha256:da90fcaaed29471dfd5d5bbe564e2d483e7026077977e04ed52b5e37d36d692a
H2 = sha256:1935bcb032ea21e9261e7ecb33d0f63041279a58b09f1db49971f264b5454d39
```

**E1. The first version.** Alice applies `Y1` from her clone at 14:00 on the 8th: `accept_workflow(&NewVersion { yaml: Y1, accepted_at: 2026-12-08T14:00:00.000Z, accepted_by: User alice, through: Apply, source_root: Some("/home/alice/portal"), source_file: None, .. }, None)`. The answer has no `previous`, and `accepted` is the record below. The tree below the data root is then exactly:

```text
workflows/
workflows/team/
workflows/team/portal-export/
workflows/team/portal-export/accepted.json
workflows/team/portal-export/audit/
workflows/team/portal-export/audit/0000000001.json
workflows/team/portal-export/v1.yaml            the 84 bytes of Y1
```

`accepted.json`:

```json
{
  "format": 1,
  "space": "team",
  "workflow": "portal-export",
  "version": 1,
  "hash": "sha256:da90fcaaed29471dfd5d5bbe564e2d483e7026077977e04ed52b5e37d36d692a",
  "accepted_at": "2026-12-08T14:00:00.000Z",
  "accepted_by": {
    "kind": "user",
    "name": "alice"
  },
  "through": "apply",
  "source_root": "/home/alice/portal"
}
```

`audit/0000000001.json`:

```json
{
  "format": 1,
  "at": "2026-12-08T14:00:00.000Z",
  "by": {
    "kind": "user",
    "name": "alice"
  },
  "space": "team",
  "workflow": "portal-export",
  "event": {
    "kind": "workflow_accepted",
    "version": 1,
    "hash": "sha256:da90fcaaed29471dfd5d5bbe564e2d483e7026077977e04ed52b5e37d36d692a",
    "through": "apply"
  }
}
```

**E2. A second version, with a base version.** Bob applies `Y2` at 10:15 on the 9th, from `/home/bob/portal`, with the base version 1. The answer has the record of E1 as `previous` and a record with the version 2, the hash `H2`, Bob and his time and root as `accepted`. `DIR` then holds `accepted.json` (version 2), `v2.yaml`, and the audit records 1 and 2; `v1.yaml` is gone. With the base version 1 once more, the same call returns `Conflict { base: 1, found: Some(2) }`, with the message `the workflow portal-export of the space team is not at the version 1: its accepted version is 2`, and changes nothing.

**E3. The same file from another clone.** Alice applies `Y2`, unchanged, from `/home/alice/portal` at 11:00 on the 9th. It is the same file: `accepted` is the record of E2 with `source_root` `/home/alice/portal`, and still the version 2, Bob and 10:15. `v2.yaml` is not touched. The audit record 3 says who did it:

```json
{
  "format": 1,
  "at": "2026-12-09T11:00:00.000Z",
  "by": {
    "kind": "user",
    "name": "alice"
  },
  "space": "team",
  "workflow": "portal-export",
  "event": {
    "kind": "workflow_accepted",
    "version": 2,
    "hash": "sha256:1935bcb032ea21e9261e7ecb33d0f63041279a58b09f1db49971f264b5454d39",
    "through": "apply"
  }
}
```

The same call again returns the same `accepted`, equal to its `previous`, and writes nothing: there is no audit record 4.

**E4. A pause and a schedule.** Alice pauses the workflow at 09:30 on the 10th, and the scheduler records an interval: `write_paused_state` and `write_last_interval` add `paused.json` and `last-interval.json` to `DIR`. `paused.json`:

```json
{
  "format": 1,
  "space": "team",
  "workflow": "portal-export",
  "paused": true,
  "changed_at": "2026-12-10T09:30:00.000Z",
  "changed_by": {
    "kind": "user",
    "name": "alice"
  }
}
```

**E5. A removal.** Bob deletes the workflow at 08:00 on the 11th: `remove_workflow(team, portal-export, 2026-12-11T08:00:00.000Z, User bob)` returns the record of E3. `DIR` then holds:

```text
audit/0000000001.json … audit/0000000004.json   the fourth: workflow_deleted, version 2, by bob
last-interval.json
paused.json
removed.json                                    the bytes that accepted.json had
```

`accepted_record` returns `None`, `workflow_names(team)` is empty, `paused_state` still returns the pause of Alice, and `write_paused_state` returns `NotFound` with the message `the workflow portal-export does not exist in the space team`. A second `remove_workflow` returns `None` and writes nothing.

**E6. The name returns.** Alice applies `Y1` again at 08:00 on the 12th. The answer has no `previous`, and `accepted` has the version 3 and the hash `H1`. `DIR` holds `accepted.json` (version 3), `v3.yaml`, `removed.json` (still the record of version 2), `paused.json`, `last-interval.json` and five audit records. The workflow is still paused.

**E7. Files that cannot be used.** With the tree of E2:

- `v2.yaml` is cut to its first 40 bytes. `accepted_record` returns the record. `accepted_workflow` returns `CopyHash`, with the message `the accepted copy /srv/pero/data/workflows/team/portal-export/v2.yaml has the hash sha256:…, and its record names sha256:1935bcb032ea21e9261e7ecb33d0f63041279a58b09f1db49971f264b5454d39`. `accept_workflow` with `Y2` and the source of E2 writes `v2.yaml` anew and nothing else, and `accepted_workflow` returns the pair again.
- `accepted.json` is emptied. `accepted_record`, `accepted_workflow`, `accept_workflow` and `remove_workflow` return `Document`, with the message `the file /srv/pero/data/workflows/team/portal-export/accepted.json cannot be used` and the source `the accepted workflow is not valid`. `workflow_names(team)` still holds `portal-export`.

## 9. How it is tested

- The acceptance tests (kind A in `test-cases.md`) are one test target, `tests/acceptance/tests/state_workflows/`. Each test makes a `tempfile::tempdir()`, resolves its path once with `canonicalize()`, and builds a `FileStore` over the folder `data` in it, which does not exist yet. They call `pero-state` in process and compare the tree below the data root with `pero_acceptance::tree`. The helpers of the target `state_runs` are frozen with it and are not shared: this target has its own.
- A future is polled once, with `std::task::Waker::noop()`, and must be ready (GN3). Only the case of GN2 uses `#[tokio::test(flavor = "local")]`.
- A state that the store itself never produces is built by hand with `std::fs`: a record of a version that no test could count up to, a file that is cut short, a file in place of a folder. A document that a test writes by hand is written with `to_json`.
- No test changes permissions, so every test behaves the same for root. A storage failure is provoked by a file where a folder must be, or a folder where a file must be. Such a test compares the variant and the path of the error, never the text or the kind of the system’s cause.
- No test starts a process, uses a `Sandbox`, sends a signal, reads a clock or sleeps. Every time is a `Timestamp` that the test wrote down.
- The unit tests (kind U) use the switch of L4 of 110 for what cannot be provoked from outside: a failure of the write or of the removal of `accepted.json` alone, and what each prefix of the storage steps leaves.

## 10. Dependencies

None is new. The crate keeps the four of 110: `pero-contracts` (the documents, their reading and writing, the names, `ContentHash`), `pero-platform` (`write_atomic` and its error), `thiserror` (the error enums), and `tempfile` for the unit tests. The check that a copy is text is `String::from_utf8` of the standard library. `Cargo.lock` does not change (CT1), so this task cannot conflict there with the tasks that run beside it (100, 120, 130).

## 11. Files this task may touch

- `crates/pero-state/src/**`
- `docs/open-questions.md`, only the section `## 111-state-workflows`
- `tasks/111-state-workflows/**`

The acceptance test author adds the folder `tests/acceptance/tests/state_workflows/` and touches nothing else under `tests/acceptance/`.

## 12. Split and notes for other tasks

### Split

| Id suggestion | Scope | Depends on |
| --- | --- | --- |
| `114-state-history` | The listing of the run history in `pero-state`: one operation that returns a page of the runs of one workflow, of one space or of several spaces, in the order of `RunRef::list_order`, with the `after` and the limit of 013 (B9 to B11), for all runs and for the runs that are not finished; what a damaged run and a run folder that `pero prune` removes do to a page | 110 and 013. Nothing of 111 |

Why it is split: with the listing, this task would have five subjects, two folders of the data root and two groups of users in one pull request larger than that of 110. The listing reads `runs` and `active` only, so it needs nothing of this task. It adds to the same files of the crate (`lib.rs`, `error.rs`, the layout module), so it is simplest to start it when 111 is merged; it can run beside 111 if a small merge in those files is accepted.

Which later task depends on which part. The table goes by what each task builds, as the specifications of 013 and 016 and the launch of this task name it; the board has the last word:

| Task | Needs 111 (this task) | Needs the split task |
| --- | --- | --- |
| 112-state-logs | No | No |
| 113-state-prune | No; the note below | Only if its design finds the runs to remove through the listing; it decides |
| 150 | Yes, for the workflow commands: list, show, pause, resume | No |
| 151 | No | Yes, for `run_list`; `run_show` needs 110 alone |
| 210 | Yes: the paused state and the last interval | No |
| 221, 222 | Yes: accept and remove | No |
| 230 | No | Through 113 |

The question of the run history listing was passed to this task. It goes on to the split task with what this design would have decided, as advice:

- The page is chosen from names alone: the names of the run folders in `runs/<space>/<workflow>/`, and for the runs that are not finished the names of the markers (`active_runs`). The workflows of a space, for the history, are the folders of `runs/<space>/`, not `workflow_names`: the runs of a removed workflow stay in the list (016, B32).
- Only the runs of the page are read, two documents each. A folder without a run state is not a run (110, Q4) and is passed over, so an exact `next` (013, B11) needs one more run read ahead.
- 013 does not ask that a damaged run fails the list. Advice: the page leaves a damaged run out and returns it beside the page, with its address and the error, so that the caller can log it, and one damaged document never hides the history of a workflow.
- `pero prune` is a second process and removes run folders while the daemon lists. A folder that is gone between the listing and the read reads as “no run” and is passed over; a page is not a picture of one moment.
- Nothing is kept in memory, and no index is written.

### Notes for other tasks

- **112:** nothing of this task concerns the logs. `WorkflowStore` hands out no path.
- **113:** there is nothing to prune below `workflows` in the first version. Old copies are removed by the store itself. What stays for ever is small: per workflow name that was ever accepted, one folder with a tombstone, the audit records, and perhaps a paused state and a last interval. Removing the folder of a name would start its version count again and drop a pause (D8, D9), so 113 leaves `workflows` alone unless the person gives the audit trail a retention (the note in `docs/open-questions.md`).
- **150:** `workflow_list` of a space is `workflow_names`, and then `accepted_workflow` and `paused_state` for each name; no run folder is read. `workflow_show` is `accepted_workflow`: its `yaml` is the text of B23, and its hash is the hash of the record. A workflow whose files cannot be read gives an error for itself alone (RD4); advice: the list leaves it out and the daemon logs the error, and `workflow_show` of it answers `internal`. Pause and resume read `paused_state`, apply the rule of B33, and call `write_paused_state`; `NotFound` is the `not_found` of B33.
- **200:** a run starts from `accepted_workflow`: `yaml.into_bytes()` is `NewRun::workflow`, and `record.version` and `record.hash` go into the run context. `CopyMissing`, `CopyHash` and `Document` mean that the run is not started.
- **210:** the last interval and the paused state are read per workflow, when the scheduler needs them; the store keeps none in memory. A workflow that returns after a removal still has its paused state and its last interval (SD5). What the scheduler does with an old last interval then, fire the most recent missed run or start afresh, is 210’s decision; to start afresh it writes a new last interval after the accept.
- **221:** apply is `accept_workflow(new, base_version)` and nothing before it that B30 needs: the comparison is inside. `Conflict` carries what the message of B30 names. `Acceptance` gives `WorkflowApplyResponse::new` its two records. Delete is `remove_workflow`; `None` is `not_found`. Three questions that 016 passed to 221 are answered here: the version count goes on after a delete (D8); the audit record of a delete is `workflow_deleted` with the last version, the caller and the time; and an apply with the outcome `unchanged` writes an audit record exactly when it changes the record, that is the source root (D14).
- **222:** the reload reads `accepted_record` for the comparison of B39 and calls the store only for a file that is new, changed or moved: `accept_workflow` for the steps 3 (b) and 3 (c), with the file as `source_file` and its root as `source_root`, and `remove_workflow` for step 4. The periodic check passes `Actor::Daemon`. A record that follows its file gets an audit record (D14), and a removal by the reload keeps the paused state and the version count (D9): the two questions that 016 passed to 222. To write a damaged copy anew, the reload calls `accept_workflow` with the text of the file also when the record has not changed; it writes nothing when the copy is whole (AC4, AC5).
- **221 and 222:** a workflow whose record cannot be read (`Document`) can be neither accepted nor removed through the store. What the daemon does then, besides reporting it, is theirs to decide; the store offers no repair, and the file is in the message.
- **300:** the stub store of the skeleton has no accepted workflows; 300 replaces it with `FileStore`, which now implements both traits.

### Contracts

Nothing is needed from a contracts task. Two remarks, for a contracts task that passes by:

- The contracts have no type for the address of a workflow (a space and a name), as `RunRef` is for a run. This interface takes the two as arguments.
- `AuditEvent::RunStarted` is written by nobody in the first version (D14). It is read like the other events.

## 13. Assumptions

Each is also in `docs/open-questions.md`, section `## 111-state-workflows`.

- A1. Everything the daemon keeps per workflow is in `workflows/<space>/<workflow>/` below the data root (D3).
- A2. A workflow exists exactly when its record file `accepted.json` exists. The accepted copy of version n is `v<n>.yaml`, so that replacing the record is the one moment at which a version becomes the accepted one (D4, D5).
- A3. When the same text is accepted again, the record takes the `source_root` of the call, also none, and the `source_file` of the call when it has one; everything else of the record stays (D7).
- A4. The version count of a workflow name goes on after a removal. The last record is kept as `removed.json` (D8).
- A5. A removal removes the record and the accepted copy and keeps the paused state, the last scheduled interval and the audit trail, for the delete command and for the reload alike (D9).
- A6. A record or a copy that is there and cannot be used is an error that names the file. Nothing is repaired on a read; accepting the same text again writes the copy anew. A record that cannot be read blocks its workflow until a person replaces or removes the file (D11).
- A7. An audit record is one file, `audit/<number>.json`, numbered per workflow from 1 (D13).
- A8. The store writes the audit record itself, before the change, and removes it when the change fails. One record for every write of the record of a workflow and for every removal; none for a call that changes nothing (D14, D15).
- A9. A started run gets no audit record: the run context is the record of who started it (D14).
- A10. The audit trail of a removed workflow stays, and nothing shortens a trail in the first version (D16).
- A11. A paused state or a last interval is not written for a workflow that does not exist (D17).
- A12. The audit trail is read as a whole, without paging, and a damaged record is returned beside the others and does not fail the read (AU7).
