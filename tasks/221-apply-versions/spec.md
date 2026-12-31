# 221-apply-versions: specification

Design iteration 2. It answers design review 1; `notes.md`, “Answers to design review 1”, says for each finding what changed and where. The design itself is as it was. New are `DeleteError::removed` (ER7), the wording of ST4 and DL2, statement DM5, the text of `ApplyError::DamagedRecord`, decision D22 with assumption A17, one sentence in A1, and the notes that follow from them. The bound on checks in flight is no longer a proposed task (section 12).

## 1. Scope

Board line: part “Preflight and apply”, crate `pero-preflight`. “`pero apply`: layers 1 and 2, the version and hash, the accepted copy, the optional base version, the source root, the audit record, delete in an API-managed space.” It depends on 220, which is merged.

This task builds the two commands of the daemon that change the workflows of an API-managed space, as library functions of `pero-preflight`:

- **`apply_workflow`**, the daemon’s side of `workflow_apply` (016 B24, B29 to B31): the checks in front, layers 1 and 2 through `check_file` of 220 on a blocking thread, and then one sequence of calls of the state store that gives the file its version, stores the accepted copy, compares the base version, records the source root and writes the audit record.
- **`delete_workflow`**, the daemon’s side of `workflow_delete` (016 B24, B32): the checks in front and one sequence of store calls that removes the workflow and forgets its paused state and its last interval.
- **`TargetSpace`**, what the two functions need to know of one space, as owned values, so that a check can run on another thread and so that the system space, which has no `pero_config::Space`, can be served like every other.
- Two error types, each with the error kind of the API that it stands for.

Out of scope:

- The client commands `pero apply` and `pero delete`, their options and exit codes, and how the CLI finds the root of the clone: 152 (016, section 11). They are thin clients of the API and belong to `pero-api`; `CLAUDE.md`, “Commands”, gives a command to the crate that owns it, and this crate owns none. The MCP tools: 153.
- The guard, `Handle<WorkflowApplyRequest>` and `Handle<WorkflowDeleteRequest>` of the daemon, the wiring and the hand-over to the scheduler: 300 (section 13).
- The reload and the periodic check, which accept and remove in folder-managed spaces: 222. The probes and `workflow_check`: 223.
- The built-in workflow of the system space, which is accepted with `through` equal to `built_in`: 231. An administrator’s apply and delete in the system space go through this task.
- The store itself: the layout, the version number, the copy, the tombstone, the audit record. 111 built them; this task calls them and changes nothing of `pero-state`.
- The stub of 156, which models these commands for the clients: bringing it in line with this design is a task of `pero-api` (section 12).
- A bound on checks in flight and a time limit of a check (D17; section 12).

## 2. Decisions

Each decision names what it follows from. “Concept” is `docs/concept.md`; a number such as “016 B30” is a statement of the specification of that task. Decisions that the concept does not cover are assumptions (section 14).

- **D1. Two async library functions, and no command.** The functions are generic over the store (`S: WorkflowStore`) and the secret provider (`P: SecretProvider`), as `CLAUDE.md`, “Interfaces that wait”, asks, and they ask for no `Send` future. Reasons: all state access goes through the state store interface (`CLAUDE.md`, design rules); the board gives this task the crate `pero-preflight`; the client commands are 152’s.
- **D2. The functions take the `Admitted` of 140 and name the user through it alone.** `admitted.identity.actor()` is the `accepted_by` of a record and the `by` of an audit record (140, section 14: “You are called with an `Admitted`… do not build an `Actor::User` from anything else”; 013 B1). The functions do not decide who may do what. They do refuse to act outside the admission: when `admitted.scope` does not hold the space of the request with at least `Command::LEVEL` of the command, the call fails with `internal` and changes nothing (statement FR1). This is no second rule of access, since the level is the one of the contract and the scope is the answer of the guard; it keeps a fault of the wiring from writing a record in a space the caller was not admitted to (`CLAUDE.md`: “The daemon acts only within the spaces the caller has access to”). Assumption A8.
- **D3. `TargetSpace`: one space as owned values.** A check runs on a blocking thread, whose closure must own what it uses (220 T2). And the system space is a space that `pero_config::Spaces` never holds (131: the name `system` is reserved), while the concept lets an administrator apply to it (“Cleanup and retention”). So the functions do not take a `pero_config::Space`: they take a `TargetSpace`, a plain value with public members that `TargetSpace::of` builds from the configuration for an ordinary space and that 231 builds by hand for the system space. It carries the management mode for 016 B24 and what `CheckEnvironment` of 220 borrows. Assumption A13.
- **D4. The order of an apply** is the order of 013 B4 and B5 and of 016 B24, B29, B30: the checks in front (the admission, the space, the rule of the request, the management mode); then the check of the file; then the store. A folder-managed space is answered before the text is read and before anything is looked for (016 B24); a file with faults is answered with `invalid` whatever its base version is (016 B30).
- **D5. Layers 1 and 2 are one call of `check_file` on a thread of the blocking pool**, by the rule of 220, section 13, T1 to T4, which binds this task: the names of the secrets are read once before it, on the calling thread; the closure owns a clone of the `TargetSpace`, the answer of `names`, the `source_root` and the text; the function awaits the answer and holds nothing meanwhile; and nothing is written, and no store call is made, before the answer is there. The pool gives the thread its default stack, which layer 1 needs (101, design review 1, finding 11; 100, code review 1, finding 10). `apply_workflow` never calls `check_file` in place.
- **D6. The store does the version, the hash, the copy, the comparison with the base version and the audit record; this task adds no second mechanism.** `accept_workflow(&new, base_version)` of 111 is the one call that compares and writes (016 B30: “one step”), assigns the next version, keeps the count after a removal, stores the text byte for byte, lets a record take another source root when the text is the accepted one, and writes the audit record before the change. The function builds the `NewVersion` and maps the answer. In an API-managed space the accepted copy is the workflow file itself (concept, “Workflow version”; 111 LY5), so nothing else is written.
- **D7. The time of an acceptance is read when the check has returned.** `accepted_at` is `clock.now()`, read once, immediately before the store calls. So the function takes the clock and not a `Timestamp`, although `CLAUDE.md`, “Clock”, prefers a `Timestamp` for a function that only needs the current time: this function waits in the middle, for a check that can take long (220 T3), and a time taken before the wait could be older than the `accepted_at` of a version with a smaller number. `delete_workflow` does not wait and takes a `Timestamp`. Assumption A7.
- **D8. The audit record.** Three questions that 016 passed on are answered as 111 built them, and this design confirms them: an apply that records a new version writes `workflow_accepted` with the version, the hash, `through` equal to `apply`, the caller and the time; an apply with the outcome `unchanged` writes an audit record exactly when it changes the record, which is when the source root differs, with the caller and the time of this call (016, section 11, advice for 221; 111 D14, AU5); an apply that changes nothing writes none, because the audit records who changed a workflow (concept, “Access”) and a deploy that applies every file at every run would otherwise fill a trail that has no retention (111 A10); a delete writes `workflow_deleted` with the last version, the caller and the time. The version count goes on after a delete (111 D8). Assumption A6.
- **D9. `workflow_delete` forgets the paused state and the last interval; it is three store calls with nothing between them.** `remove_workflow`, then `remove_paused_state`, then `remove_last_interval` (111 A5, closed by the person on 2026-12-30 as designed). The two removals are made only after the removal of the workflow has succeeded, never before it and never for a workflow that did not exist: a delete that is answered `not_found` changes nothing (013 B6; 111, design review 2, finding 11, against the advice of the 111 note). Nothing is awaited between the three calls, so no other command of the same name can run in the middle and lose its pause.
- **D10. An apply that creates a workflow starts the name afresh.** When an apply without a base version finds no workflow of the name, it removes a paused state and a last interval that are left under the name, and then accepts. An apply that replaces a version, or that finds the accepted text, never touches the two: a workflow that is replaced while it is paused is still paused (016 B31; concept, “The paused state is stored in the data root, not in the YAML”). Reasons: D9 makes “a deleted name starts afresh” the rule of an API-managed space, and without this decision the rule holds only when the delete ran to its end. A delete in which the daemon died, or whose second or third call failed, leaves the two documents, and no command can remove them afterwards: the delete answers `not_found` and must change nothing. A new workflow of that name would then adopt them: a `paused` of `false` starts its schedule in a personal space whose schedules are off by default, and a `paused` of `true` holds it silently. The removal comes before the accept, so the death of the daemon between the two leaves a name without a workflow and without leftovers, and never a new workflow with an old pause. This is the other half of A5 of 111 that 156, design review 1, asked about; the stub models the opposite (section 9). Assumption A1, for the person.
- **D11. One step.** The store calls of one command are made one after the other, and between the first and the last the function awaits nothing else; `delete_workflow` awaits nothing but its store calls at all. With the `FileStore`, whose futures are ready at their first poll (111 GN3), the calls of a command then run from the first to the last before any other code of the one thread runs: this is the “one step” of 016 B30, extended to the removals of D9 and D10. The rule is stated so that a test can hold it without a second task and without a guess about what the system schedules when: all the store calls of a command fall into one poll of its future, and the future of a delete is complete at its first poll (ST4, DL2). Assumption A14 says what a store with futures that yield would need.
- **D12. No next version is `internal`.** `ChangeWorkflowError::VersionOverflow` and `AuditFull` are answered with the code `internal`. 016 names exactly two conflicts of an apply, the folder-managed space and the base version (section 7, the row of the command; the note for 153 tells an agent to read the workflow again and repeat after a conflict, which would never end here). And after D10 this keeps 013 B6 to the letter: every error of an apply that can follow a removal of leftovers is `internal`. The number is out of reach in practice: one apply a second for 136 years. The stub answers `conflict` (section 9). Assumption A4.
- **D13. A record that is damaged.** A machine crash can leave an `accepted.json` that is empty or cut short (111 CR8). An apply without a base version replaces it, as the store allows (111 DM3): the answer reads `created` with a version greater than 1 and without a `previous`, `Applied::damaged` names the file, and the daemon log gets one line. An apply with a base version is refused with `internal` and a message that says how to get past it. A delete removes the workflow, as the store allows (111 DM5), forgets the paused state and the last interval, and answers `internal` with a message that says that the workflow was deleted: `WorkflowDeleteResponse` needs the record that was deleted, and there is none. This departs from the advice of the 111 note, which was to read the record first and to refuse without removing. Reasons: the removal is the way back that the store was given for this case (111 CR8: “a removal removes it”); a refusal leaves the caller with one way out, to apply the workflow again, which needs its text, and for the built-in workflow of the system space nobody has the text; 013 B6 allows an effect after `internal`, and the message says exactly what the state is. Assumptions A3 (for the person) and A9.
- **D14. A record that is not damaged and cannot be used** (a newer format, a document of another place, a file that the system refuses to read) can be neither accepted over nor removed (111 DM6). The functions answer `internal` with the message of the store, which names the file, and change nothing. The daemon does nothing else about it: 300 logs the chain of an `internal` error (140, section 14), and the way out is by hand. The one case in which something is changed is a tombstone of that kind under a name without a workflow: an apply without a base version has removed the leftovers of the name before the store refuses the tombstone (D10; DM5), which 013 B6 allows for `internal`. Assumption A12.
- **D15. Typed errors with the error kind of the API.** `ApplyError` and `DeleteError`, with `code()` and a conversion to `ApiError`, as `AccessError` of 140 has them. The message of a refused file is `report.refusal()` of 016, unchanged (016 B29). The messages of the two conflicts and of `not_found` are the texts that the stub of 156 shows today, so the clients keep their wording (section 9). `CLAUDE.md`, “Errors”.
- **D16. What reaches the daemon log.** One line, at the level `warn`, when an apply got past a damaged file (D13); it holds the names of the space and of the workflow, a version and a path of the store, which hold no control character (010, `check_name`; 130 V2). The functions log nothing else and never a text of a workflow, a source root or the name of a user (101, design review 1, finding 9). An error is not logged here: its caller logs it once.
- **D17. No bound on checks in flight and no time limit of a check, in this task.** A check that asks a volume that hangs does not return (220 T3). Each such apply holds one connection of the server and one thread of the blocking pool, and at 64 the API answers nobody (220, design review 2, finding 3). This task sets no bound, for three reasons. The same kind of limit, the wait for the lookup of a user in 140, was closed by the person as designed, without a bound in the first version (A6 of 140; its proposed task 141 is not built). A bound in `apply_workflow` alone is no bound: `workflow_check` (223) starts the same calls, so the count belongs to one value that both share and that 300 owns. And a command that is refused because too many checks are in flight needs an error kind: 013 gives `unavailable` to a daemon that “is starting or stopping” (its table of the codes) and names no code for load, so the refusal is a clause of a contract, which this task cannot write. What this task guarantees instead is that a check that hangs leaves nothing half done and keeps the thread of the runtime free (D5). The bound is written up as a proposal for the person (section 12); it is no task of the board. Assumption A5, for the person.
- **D18. The functions read no file.** The text of an apply comes in the request, and its hash is the hash of exactly those bytes. Nothing below a source root or a spaces root is opened: the `source_root` of a request is recorded as it is written and is used only by the questions of layer 2 about working directories and programs (220 D3: the kind and the mode of a path, nothing opened). So this design needs no reader of a workflow file, neither the one of 136 nor a second one, and the decision of the person on replaced links (2026-12-30) asks nothing of it: a source root behind a `current` link stays a link in the record, and every run resolves it at the start of a step (134; 125 and 137 for the walk). Where an accepted copy is read later (200, 210, the workflow queries), it is read through `accepted_workflow`, which compares the copy with the hash of the record at every read (111 RD2): this is the answer to 014, design review 2, finding 13, for the files of this task.
- **D19. What a machine crash can cost, and what the design assumes.** No flush before the rename is the standing decision (014 B8, closed by the person). The store removes the earlier copy in the call that accepts the new one (111 AC7), so a crash of the machine shortly after an apply can leave an API-managed workflow without a usable copy in the data root. This design assumes that the text of such a workflow still exists where it was applied from, a clone or an agent, and that applying it again is the repair; section 7 says what each damage answers. It keeps no second copy and adds no flush. Assumption A10, for the person.
- **D20. The request is checked again.** `apply_workflow` calls `request.validate()` and answers its error unchanged. The server has done so before (013), but the members of a request are public, and a source root that is no absolute path must never reach a record (016 Q13; 134, section 10). Assumption A15.
- **D21. Not built.** A lock; a second copy of the accepted text; a cache of anything; a retry; a log line for every accepted version (the audit trail is the record); a way to give a deleted workflow its pause back.
- **D22. A source root is recorded as it is written, whatever characters it holds.** The contract checks one thing of it, that it starts with `/` (016 Q13), and this task adds no rule of its own: what a request may hold is a clause of the contract, and a function that refused more than `validate()` does would be a second rule beside it (D20). So a source root with control characters, with characters that reorder a text, or with `..` is accepted and recorded, and it comes back in `accepted.source_root` and, to the next caller of an apply, who can be another user, in `previous.source_root`. In the record file it is a JSON string, so no state file holds a raw control character. The functions never log it and put it into no message of their own (D16, ER4); what a finding of layer 2 quotes of it is cut and cleaned by 220 (its `B`: control characters and the characters that reorder a text become U+FFFD). Whether a source root should follow the rule of a configured root, which holds no control character and no `..` (130 V2), is a question for the contract (section 12) and for the person. Until it is answered a source root is data that a user chose: whoever prints it, logs it or writes it into a step state as part of a resolved path escapes it (section 13). Assumption A17, for the person.

## 3. What this task adds and what it changes

- `crates/pero-preflight`: the public items of section 5.2 with their unit tests, and the module documentation of the crate, which gets one paragraph on the two commands.
- `crates/pero-preflight/Cargo.toml`: five dependencies and one for tests (section 10).
- Nothing else. The items of 220 (`check_environment`, `check_file`, `CheckEnvironment`, `EnvironmentCheck`, `FileReport`, `MAX_FINDINGS`, `MESSAGE_CHARS`) keep their signatures and every answer, and the frozen tests of 220 pass unchanged. No contract, no other crate, no file of the binary and no frozen test changes.
- Two statements of 220 spoke of the crate as a whole, and both end with this task. X1 of 220, by which the manifest names three dependencies “and nothing else”, is replaced by WS1 and section 10. G4 of 220, “the crate writes no log and prints nothing”, holds from now on for `check_environment` and `check_file`; the crate writes the one line of LG1 and still prints nothing. G2 and G3 of 220 are statements about those two functions and keep holding for them. No frozen test holds X1 or G4 for the crate. X1 is case 105 of 220, a command that its integration tester ran, and under `tests/acceptance/` nothing reads this manifest. G4 is part of case 101 of 220, a reading case that read the whole crate for `async`, `log` and a `static`: from this task on it is read for the code that the two functions of 220 run, and the reading cases 100 and 101 of this task hold the rest of the crate.

## 4. Layout and ownership

The task owns the crate `pero-preflight`. The functions are library functions; nothing calls them from the binary before 300. The task defines no command, so it defines no exit code.

## 5. Interface

### 5.1 Words

- *The space* of a call is `request.space`. *The workflow* of a delete is `request.workflow`; the workflow of an apply is the `name` of the file (016 B29), known when the check has passed.
- A workflow *exists* when the store has a record for it, as 111 GN5 says. *The record* is its `AcceptedWorkflow`, *the copy* the text of its accepted version.
- *The leftovers* of a name are the paused state and the last interval that the store holds for it.
- *The store calls* of a command are the calls of methods of `WorkflowStore` that it makes.
- A call *changes nothing* when everything below the data root is the same after it as before it.

### 5.2 Public items

All are in the crate root, beside those of 220. The crate has no public module.

```rust
use std::collections::{BTreeMap, BTreeSet};

use pero_access::Admitted;
use pero_config::{Config, Pool, SecretProvider, SecretsError, Space};
use pero_contracts::api::{
    ApiError, CheckReport, ErrorCode, ManagedBy, WorkflowApplyRequest, WorkflowApplyResponse,
    WorkflowDeleteRequest, WorkflowDeleteResponse,
};
use pero_contracts::state::ReadError;
use pero_contracts::workflow::{Hook, PoolName, SecretName, VarName, Workflow};
use pero_contracts::{SharedClock, SpaceName, Timestamp, WorkflowName};
use pero_state::{ChangeWorkflowError, StorageError, WorkflowStore};

/// One space as the commands of this crate see it: owned values, so that a check can run
/// on another thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetSpace {
    /// The name of the space.
    pub name: SpaceName,
    /// Who owns the workflow files of the space.
    pub managed_by: ManagedBy,
    /// The variables that a step of the space receives. Only the names are used.
    pub vars: BTreeMap<VarName, String>,
    /// The pools that a step of the space may name. Only the names are used.
    pub pools: BTreeMap<PoolName, Pool>,
    /// The apps roots of the space in their search order.
    pub apps_roots: Vec<String>,
    /// The `PATH` that a step gets: the setting `path`.
    pub path: String,
    /// The default commands of the space for the notification that a workflow failed.
    pub notify_failed: Vec<Hook>,
    /// The default commands of the space for the notification that a workflow recovered.
    pub notify_recovered: Vec<Hook>,
}

impl TargetSpace {
    /// The space as the configuration gives it. It reads nothing but the two values.
    pub fn of(config: &Config, space: &Space) -> TargetSpace;

    /// The environment of a check against this space.
    pub fn environment<'a>(
        &'a self,
        secrets: Result<&'a BTreeSet<SecretName>, &'a SecretsError>,
        source_root: Option<&'a str>,
    ) -> CheckEnvironment<'a>;
}

/// What an apply did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Applied {
    /// The answer of `workflow_apply`.
    pub response: WorkflowApplyResponse,
    /// The workflow that the text of the request holds: what is accepted after the call.
    pub definition: Workflow,
    /// The path of a record or of a tombstone that was damaged and that the apply got
    /// past. `None` in every other call.
    pub damaged: Option<String>,
}

/// Why an apply was refused or failed.
#[derive(Debug, thiserror::Error)]
pub enum ApplyError {
    /// The admission of the caller does not cover the request.
    #[error("{command} was called for the space {space} without an admission of the caller to it")]
    NotAdmitted { command: &'static str, space: SpaceName },

    /// The values of another space were given for the request.
    #[error("{command} was called for the space {space} with the values of the space {given}")]
    OtherSpace { command: &'static str, space: SpaceName, given: SpaceName },

    /// The request breaks a rule of its command. The text and the kind are those of the
    /// inner error.
    #[error(transparent)]
    Request(ApiError),

    /// 016 B24.
    #[error("the space {space} is managed through its folder: its workflows are changed there")]
    FolderManaged { space: SpaceName },

    /// The check did not finish on its thread.
    #[error("the check of the workflow file did not finish")]
    Worker {
        #[source]
        source: tokio::task::JoinError,
    },

    /// 016 B29: layer 1 or layer 2 found a fault. The text is the message of
    /// `report.refusal()`.
    #[error("{}", /* the message of report.refusal() */)]
    Refused { report: CheckReport },

    /// A paused state or a last interval that an earlier workflow of the name left could
    /// not be removed.
    #[error(
        "the workflow {workflow} of the space {space} was not created: the paused state or the last interval that an earlier workflow of that name left could not be removed"
    )]
    Leftover {
        space: SpaceName,
        workflow: WorkflowName,
        #[source]
        source: Box<StorageError>,
    },

    /// The record of the workflow is damaged, and the request has a base version. The way
    /// out stands before the path, so that a cut of the message removes the path first.
    #[error(
        "the record of the workflow {workflow} is damaged, and a base version cannot be compared with it: an apply without a base version replaces the file {path}"
    )]
    DamagedRecord {
        workflow: WorkflowName,
        path: String,
        #[source]
        source: ReadError,
    },

    /// The store refused the change. The text and the source are those of the inner error.
    #[error(transparent)]
    Store(ChangeWorkflowError),
}

impl ApplyError {
    /// The error kind of the API for this failure.
    pub fn code(&self) -> ErrorCode;
}

/// `ApiError::new(error.code(), error.to_string())`.
impl From<ApplyError> for ApiError;

/// Why a delete was refused or failed.
#[derive(Debug, thiserror::Error)]
pub enum DeleteError {
    /// The admission of the caller does not cover the request.
    #[error("{command} was called for the space {space} without an admission of the caller to it")]
    NotAdmitted { command: &'static str, space: SpaceName },

    /// The values of another space were given for the request.
    #[error("{command} was called for the space {space} with the values of the space {given}")]
    OtherSpace { command: &'static str, space: SpaceName, given: SpaceName },

    /// 016 B24.
    #[error("the space {space} is managed through its folder: its workflows are changed there")]
    FolderManaged { space: SpaceName },

    /// The workflow does not exist.
    #[error("the workflow {workflow} has no accepted version in the space {space}")]
    NotFound { space: SpaceName, workflow: WorkflowName },

    /// The workflow was removed, and its record was damaged: no answer can be built.
    /// `version` is the last version that the surviving files of the workflow name, or 0.
    #[error(
        "the workflow {workflow} of the space {space} was deleted, and its record {path} was damaged: the version that was deleted cannot be shown"
    )]
    Damaged { space: SpaceName, workflow: WorkflowName, path: String, version: u32 },

    /// The workflow was removed, and its paused state or its last interval was not.
    #[error(
        "the workflow {workflow} of the space {space} was deleted, and its paused state or its last interval could not be removed"
    )]
    Leftover {
        space: SpaceName,
        workflow: WorkflowName,
        #[source]
        source: Box<StorageError>,
    },

    /// The store refused the removal. The text and the source are those of the inner error.
    #[error(transparent)]
    Store(ChangeWorkflowError),
}

impl DeleteError {
    /// The error kind of the API for this failure.
    pub fn code(&self) -> ErrorCode;

    /// Whether the call removed the workflow although it failed.
    pub fn removed(&self) -> bool;
}

/// `ApiError::new(error.code(), error.to_string())`.
impl From<DeleteError> for ApiError;

/// `workflow_apply` of the daemon: checks the file and makes it the accepted version of
/// the workflow that it names.
pub async fn apply_workflow<S, P>(
    store: &S,
    secrets: &P,
    clock: &SharedClock,
    admitted: &Admitted,
    space: &TargetSpace,
    request: WorkflowApplyRequest,
) -> Result<Applied, ApplyError>
where
    S: WorkflowStore,
    P: SecretProvider;

/// `workflow_delete` of the daemon: removes the workflow and forgets its paused state and
/// its last interval. `at` is the time of the command.
pub async fn delete_workflow<S>(
    store: &S,
    admitted: &Admitted,
    space: &TargetSpace,
    request: WorkflowDeleteRequest,
    at: Timestamp,
) -> Result<WorkflowDeleteResponse, DeleteError>
where
    S: WorkflowStore;
```

Every member of a variant is public, as the members of an enum variant are; the doc comments of the members are left out above. `Refused` writes the message of `report.refusal()`; for a report without findings, which the function never puts into this variant, the text is `the workflow file fails the preflight check`.

### 5.3 Errors: the kind and the message

`<space>`, `<workflow>`, `<given>` and `<command>` are the `Display` texts of the members; `<path>` is written as it is.

| Variant | Of | `code()` | Message |
| --- | --- | --- | --- |
| `NotAdmitted` | both | `internal` | `<command> was called for the space <space> without an admission of the caller to it` |
| `OtherSpace` | both | `internal` | `<command> was called for the space <space> with the values of the space <given>` |
| `Request(e)` | apply | `e.code` | `e.message` |
| `FolderManaged` | both | `conflict` | `the space <space> is managed through its folder: its workflows are changed there` |
| `Worker` | apply | `internal` | `the check of the workflow file did not finish` |
| `Refused` | apply | `invalid` | the message of `report.refusal()`: `the workflow file fails the preflight check, finding 1 of <n>: <the first finding>` |
| `Leftover` | apply | `internal` | `the workflow <workflow> of the space <space> was not created: the paused state or the last interval that an earlier workflow of that name left could not be removed` |
| `DamagedRecord` | apply | `internal` | `the record of the workflow <workflow> is damaged, and a base version cannot be compared with it: an apply without a base version replaces the file <path>` |
| `Store(ChangeWorkflowError::Conflict { .. })` | apply | `conflict` | the message of 111: `the workflow <workflow> of the space <space> is not at the version <n>: its accepted version is <version>`, or `…: it does not exist` |
| `Store(e)`, every other `e` | apply | `internal` | the message of `e` (111, section 5.3) |
| `NotFound` | delete | `not_found` | `the workflow <workflow> has no accepted version in the space <space>` |
| `Damaged` | delete | `internal` | `the workflow <workflow> of the space <space> was deleted, and its record <path> was damaged: the version that was deleted cannot be shown` |
| `Leftover` | delete | `internal` | `the workflow <workflow> of the space <space> was deleted, and its paused state or its last interval could not be removed` |
| `Store(e)`, every `e` | delete | `internal` | the message of `e` |

`<command>` is `Command::NAME` of the request: `workflow_apply` or `workflow_delete`.

In the two messages of this task that hold a `<path>`, `DamagedRecord` and `Damaged`, what the caller has to know stands before it: how to get past the damage, and that the workflow was deleted. A data root can be long, and `ApiError::new` cuts a message at `MAX_MESSAGE_CHARS` characters (ER2), so the cut removes the end of the path first.

## 6. Behaviour

An error named without its enum is a variant of the error type of the function. “111 AC7” and the like are statements of the specification of 111, which say what a store call does; they are restated here only as far as a test of this task checks them.

### General

- GN1. Every name of section 5.2 can be imported from the crate root, and the crate has no public module. The items of 220 are unchanged.
- GN2. The two functions ask of `S` and `P` nothing but the two traits: no `Send`, `Sync`, `Clone` or `'static`. Their futures need not be `Send`: a call with an `Rc<FileStore>` can be made in a task started with `tokio::task::spawn_local` on a runtime of `#[tokio::test(flavor = "local")]`.
- GN3. The functions read no time but that of GN4, start no process, open no network connection, use no randomness, keep nothing after a call and have no `static` state. They read and write no file themselves: everything below the data root goes through the store calls, and the file system is asked nothing else but by the one call of `check_file`.
- GN4. The time. `apply_workflow` calls `clock.now()` exactly once in a call that reaches its store calls, after the check has returned (ST1), and never in a call that ends before them; it never sleeps. `delete_workflow` uses no time but `at`.
- GN5. No argument makes a call panic.
- GN6. Several calls may be in flight at once, for one workflow too: the functions hold nothing across an `await` that another call needs, and they take no lock.

### The space of a command

- TS1. `TargetSpace::of(config, space)` returns the value whose `name` is `space.name()`, `managed_by` is `space.managed_by()`, `vars` is `space.vars()`, `pools` is `space.pools()`, `apps_roots` is `space.apps_roots()`, `path` is `config.path()`, `notify_failed` is `space.notify_failed()` and `notify_recovered` is `space.notify_recovered()`. It reads nothing else and asks nothing of the file system.
- TS2. `target.environment(secrets, source_root)` returns the `CheckEnvironment` whose `space` is `&target.name`, whose `vars`, `pools`, `apps_roots`, `path`, `notify_failed` and `notify_recovered` borrow the members of the same names, and whose `secrets` and `source_root` are the two arguments. So for every `config` and `space`, `TargetSpace::of(config, space).environment(s, r)` and `CheckEnvironment::of(config, space, s, r)` are equal member by member.
- TS3. The two functions use a `TargetSpace` as it is given, whoever built it. Of its own they check `name` (FR2) and `managed_by` (FR4) and nothing else.

### The checks in front

Both functions make these checks first, in this order, and the first that fails gives the answer. `C` is the type of the request. Until all have passed, no method of `secrets` and of `store` is called, the clock is not read, and nothing is changed.

- FR1. The admission. `admitted.scope.level(&request.space)` is `Some(level)` with `level >= C::LEVEL`; otherwise `NotAdmitted { command: C::NAME, space: request.space }`. `C::LEVEL` is `member` for both commands.
- FR2. The space. `space.name` equals `request.space`; otherwise `OtherSpace { command: C::NAME, space: request.space, given: space.name }`.
- FR3. The rule of the request, for an apply only. `request.validate()` is `Ok`; otherwise `Request(e)` with its error `e`, unchanged. So a `source_root` that does not start with `/` is answered with the code `bad_request` and the message `the request of workflow_apply is not valid: the member source_root is not an absolute path`.
- FR4. The management mode (016 B24). `space.managed_by` is `ManagedBy::Api`; otherwise `FolderManaged { space: request.space }`. So in a folder-managed space the answer is the same for a text with faults, for every base version and for a workflow that exists or does not.
- FR5. Of `admitted`, nothing else is used but `identity.actor()`, which is the `accepted_by` of ST2 and the `by` of DL2.

### Apply: the check

- CK1. `secrets.names(&request.space)` is awaited exactly once, on the calling thread. Its answer, `Ok` or `Err`, goes into the check by value. `fetch` is never called.
- CK2. The check is `check_file(request.yaml.as_bytes(), &space.environment(names.as_ref(), request.source_root.as_deref()))`, called exactly once, inside a closure that is given to `tokio::task::spawn_blocking`, and never on the calling thread. The closure owns its values: a clone of `space`, the answer of CK1, the source root and the text.
- CK3. The function awaits the answer of the closure. Until it is there, no store call is made, the clock is not read and nothing is changed. It sets no time limit and does not answer in the place of a check that has not returned. A call that is dropped while it waits has changed nothing, and nothing is changed later on its behalf.
- CK4. When the task of the closure does not return its answer, the call fails with `Worker { source }`, where `source` is the `JoinError`; nothing is changed.
- CK5. When the report of the answer has a finding, the call fails with `Refused { report }`, with the report as `check_file` returned it; no store call is made and nothing is changed (016 B29). So the answer of the API is `report.refusal()` (ER2), for a fault of layer 1 and of layer 2 alike, whatever `base_version` is and whether or not the workflow exists.
- CK6. Otherwise `definition` is the workflow of the answer, and the workflow of the call is `definition.name`.

### Apply: the store

- ST1. `now` is `clock.now()`, read once, after the check has returned and before the first store call.
- ST2. `new` is

  ```rust
  NewVersion {
      space: request.space, workflow: definition.name.clone(),
      yaml: request.yaml,                      // the text of the request, byte for byte
      accepted_at: now, accepted_by: admitted.identity.actor(),
      through: AcceptedThrough::Apply,
      source_root: request.source_root,        // as it is written, also `None`
      source_file: None,
  }
  ```
- ST3. The store calls of an apply are these, in this order, and no others:
  1. when `request.base_version` is `None`: `accepted_record(&new.space, &new.workflow)`;
  2. when call 1 was made and answered `Ok(None)`: `remove_paused_state(&new.space, &new.workflow)`, and when that answered `Ok`, `remove_last_interval(&new.space, &new.workflow)`;
  3. unless a call of 2 answered `Err`: `accept_workflow(&new, request.base_version)`.

  An answer of call 1 other than `Ok(None)`, an error included, has one effect: the calls of 2 are not made. The error itself is not returned; call 3 reads the record again and gives the answer.
- ST4. One step. Between the start of the first store call and the answer of the last, the function awaits nothing but these calls. So with a store whose calls are complete at their first poll, as those of the `FileStore` are (111 GN3), all the store calls of one apply are made during one and the same poll of its future. No other code of the thread runs between them: another task sees the state before the first call or after the last and nothing in between.
- ST5. When a call of ST3, 2 answers `Err(e)`, the call fails with `Leftover { space, workflow, source: Box::new(e) }`. The workflow was not created. When it was `remove_last_interval` that failed, the paused state is gone.
- ST6. The answer of `accept_workflow`:

  | Answer | Result |
  | --- | --- |
  | `Ok(acceptance)` | `Ok(Applied { .. })` of AN1 |
  | `Err(ChangeWorkflowError::Document { path, source })` where `source` is a `ReadError::Invalid` | `Err(DamagedRecord { workflow, path, source })` |
  | every other `Err(e)` | `Err(Store(e))` |

  By 111 AC2 the second row is the answer of the store for a record that is damaged and a call with a base version, and for nothing else.
- ST7. So, by 111 and through `ContentHash::of` of the bytes of `request.yaml` as `hash`:
  1. *A workflow that does not exist.* The copy holds the text, byte for byte; the record has the version 1, or one more than the last version of the name when a workflow of the name was removed before (111 RM6), `hash`, `now`, the caller, `through` equal to `apply`, the source root of the request and no `source_file`; one audit record `workflow_accepted` with that version, `hash`, `apply`, `now` and the caller is written.
  2. *Another accepted hash.* The same with the next version; the earlier copy is removed; `source_file` of the new record is absent whatever the earlier record held.
  3. *The accepted hash.* The version, the hash, `accepted_at`, `accepted_by`, `through` and `source_file` of the record stay. When the source root of the request, also none, differs from that of the record, the record takes it, and one audit record `workflow_accepted` with the version and the hash of the record, `apply`, `now` and the caller is written. When it does not differ, no record and no audit record is written. In both, a copy that is missing or does not have the hash of the record is written anew (111 AC4).
  4. *A base version.* With `Some(n)`, a workflow that does not exist and a workflow whose accepted version is not `n` give `Store(Conflict { space, workflow, base: n, found })`, and nothing is changed; so every `n` conflicts for a workflow that does not exist, also the version at which it was deleted, and 0 always conflicts (016 B30).
  5. *A record of another origin.* A record that the reload wrote, in a space that was folder-managed before a restart of the daemon (131, section 10: nothing is converted when the mode changes), and the built-in record of the system space (016, section 11) are records like every other: 2 to 4 hold for them, and `previous` of the answer shows their `through`, their `accepted_by` and their `source_file`.

### Apply: the answer

- AN1. `Applied { response, definition, damaged }`, where `response` is `WorkflowApplyResponse::new(new.space, new.workflow, previous, accepted)` with `previous` equal to `acceptance.previous.as_ref().map(AcceptedVersion::new)` and `accepted` equal to `AcceptedVersion::new(&acceptance.accepted)`; `definition` is that of CK6; and `damaged` is `acceptance.damaged`.
- AN2. So `response.outcome` is `created` for ST7, 1, `replaced` for ST7, 2 and `unchanged` for ST7, 3, where `accepted` differs from `previous` in `source_root` at most (016 B31). `definition` is the workflow that `pero_workflow::check_bytes` gives for the text, and `response.workflow` is its `name`.
- AN3. When the call returns `Ok`, the store holds the effect: `accepted_workflow` of the space and the workflow returns the record of `response.accepted` with the text of the request (111 AC10; 013 B6).

### The paused state and the last interval

- PS1. An apply that creates a workflow forgets the leftovers of its name: when the request has no base version and no workflow of the name exists, the paused state and the last interval of the name are removed before the workflow is accepted (ST3). Afterwards `paused_state` and `last_interval` of the workflow return `None`: it follows the default of its space, and its schedule starts afresh.
- PS2. Every other apply leaves both as they are: one that replaces a version, one that finds the accepted text, one that replaces a damaged record (DM1), and every apply with a base version. A workflow that is replaced while it is paused is still paused.
- PS3. An apply that is refused or that conflicts changes nothing, the leftovers of a name without a workflow included (ER3).
- PS4. A delete forgets both (DL2).

### Delete

- DL1. The checks FR1, FR2 and FR4, in this order.
- DL2. The store calls of a delete are these, in this order, and no others:
  1. `remove_workflow(&request.space, &request.workflow, at, &admitted.identity.actor())`;
  2. when call 1 answered `Ok(Removal::Removed(_))` or `Ok(Removal::RemovedDamaged { .. })`: `remove_paused_state(&request.space, &request.workflow)` and then `remove_last_interval(&request.space, &request.workflow)`, both, also when the first of them fails.

  The function awaits nothing but these calls: not between them (ST4), not before the first and not after the last. So with a store whose calls are complete at their first poll, as those of the `FileStore` are, the future of a delete is complete at its first poll, whatever it answers, and its store calls are made during that poll.
- DL3. When call 1 answers `Err(e)`, the call fails with `Store(e)`; the workflow is as it was (111 RM3), and the leftovers are not touched. When it answers `Ok(Removal::Absent)`, the call fails with `NotFound { space, workflow }`, and nothing is changed: a paused state and a last interval that are left under the name stay (013 B6).
- DL4. When a call of DL2, 2 answers `Err`, the call fails with `Leftover { space, workflow, source }`, where `source` is the error of the first of the two that failed. The workflow is removed.
- DL5. Otherwise: for `Removal::Removed(record)` the answer is `Ok(WorkflowDeleteResponse { space, workflow, deleted: AcceptedVersion::new(&record) })` (016 B32); for `Removal::RemovedDamaged { path, version }` the call fails with `Damaged { space, workflow, path, version }` (DM3).
- DL6. So, by 111, after a delete that answered `Ok`: the workflow does not exist; its copy is gone; one audit record `workflow_deleted` with the deleted version, `at` and the caller was written; its paused state and its last interval are gone; the next apply of the name gets one more than the deleted version (111 RM6) and the outcome `created`. Nothing below `runs` or `active` is looked at: the runs of the workflow stay, and a run of it that is not finished goes on (016 B32).

### A record that is damaged or cannot be used

- DM1. An apply without a base version, for a workflow whose record is damaged (111 DM1): the store replaces the record (111 DM3). The answer is `Ok`, its outcome is `created`, its version is one more than the surviving count of 111 DM2, `previous` is absent, and `damaged` is the path of the record. The leftovers are not removed (ST3: the answer of call 1 is an error). The same holds for a workflow that does not exist and whose tombstone is damaged (111 DM4), with the path of the tombstone, and there the leftovers are removed, because no workflow exists.
- DM2. An apply with a base version, for a workflow whose record is damaged, fails with `DamagedRecord` (ST6), and nothing is changed.
- DM3. A delete of a workflow whose record is damaged removes it (111 DM5), forgets its paused state and its last interval, and fails with `Damaged { path, version }`, where `path` is the path of the record and `version` the surviving count. Afterwards the workflow does not exist.
- DM4. A record of a newer format, a record of another place and a record that the system refuses to read: an apply, with and without a base version, and a delete fail with `Store(e)`, where `e` is the error of the store (111 DM6), and nothing is changed.
- DM5. A tombstone that cannot be used in one of the ways of DM4, under a name without a workflow. An apply with a base version answers the conflict of ST7 (4), and a delete answers `NotFound`; neither changes anything. An apply without a base version fails with `Store(e)`, where `e` is the error of the store for the tombstone; no workflow is created, and the leftovers of the name are gone, because call 1 of ST3 answered `Ok(None)` and the calls of 2 were made before the store read the tombstone (ER3). The tombstone is as it was.

### Errors

- ER1. `code()` of every variant is that of the table of 5.3.
- ER2. `ApiError::from(error)` equals `ApiError::new(error.code(), error.to_string())`, so its message has at most `MAX_MESSAGE_CHARS` characters. For `Refused { report }` it equals `report.refusal()`, and for `Request(e)` it equals `e`.
- ER3. A call that fails with an error whose `code()` is not `internal` has changed nothing (013 B6): `Request`, `FolderManaged`, `Refused`, `Store(Conflict)` and `NotFound`. Of the errors with the code `internal`, `NotAdmitted`, `OtherSpace`, `Worker` and `DamagedRecord` have changed nothing either. `Leftover` of an apply has removed at most the paused state of a name without a workflow. `Store(e)` of an apply with another `e` than `Conflict` has changed what 111 AC8 says for `e`, and in a call without a base version for a workflow that did not exist the leftovers of the name are gone. `Store(e)` of a delete has left the workflow and its leftovers as they were (DL3). `Damaged` and `Leftover` of a delete have removed the workflow (ER7).
- ER4. Every message starts in lower case and has no full stop at its end. No message holds the value of a secret or the name of a user, and none holds the text of the request as a whole. What a message holds of the request: the names of the space and of the workflow; and in `Refused`, what the first finding quotes of the text and of the source root, which 101 and 220 bound and clean (220 F4, R5).
- ER5. The sources. `Worker`, `Leftover` and `DamagedRecord` have the source that their member holds; `Store(e)` and `Request(e)` have the source of `e`; every other variant has none. No message repeats the text of its source.
- ER6. `ApplyError` and `DeleteError` are smaller than 128 bytes, so no function that returns them needs an `allow` of the lint `clippy::result_large_err`.
- ER7. `DeleteError::removed()` is `true` for `Damaged` and for `Leftover` and `false` for every other variant. It is `true` exactly for a call that removed the workflow although it failed: after such a call the workflow does not exist, and after a failed call for which it is `false` the workflow is as it was before the call. A caller that has to act on a removal asks this method and names no variant.

### The log

- LG1. When `apply_workflow` returns `Ok` with `damaged` equal to `Some(path)`, it writes one record through the `log` facade before it returns, at the level `Warn`, with the text `the workflow <workflow> of the space <space> was accepted as the version <version> over a damaged file: <path>`, where `<version>` is `response.accepted.version`.
- LG2. The two functions write no other record, at any level.

### Workspace

- WS1. `crates/pero-preflight/Cargo.toml` gets exactly the dependencies of section 10. `Cargo.lock` gets the edges of `pero-preflight` and no new package. This statement takes the place of X1 of 220 (section 3).
- WS2. No function of the crate gets a lint attribute (`allow` or `expect`).
- WS3. `scripts/check.sh` passes, the frozen acceptance tests of the earlier tasks pass unchanged, and nothing outside the files of section 11 changes.

## 7. What a machine crash leaves, and what an apply does about it

The death of the daemon process inside a call leaves what 111 CR1 to CR4 describe: the earlier version or the new one, never half of one. For a delete it can also leave the leftovers of D10: the workflow removed, its paused state or its last interval still there; the next apply that creates the name removes them (PS1).

A crash of the whole machine can damage what was written shortly before it (014 B8: no flush before the rename). For the files of this task:

| What is found afterwards | What the commands answer | The way back |
| --- | --- | --- |
| The record whole, the copy missing or cut short. A copy that is cut short can still be a valid workflow (014, design review 2, finding 13) | Every read of the copy through `accepted_workflow` fails with `CopyMissing` or `CopyHash` (111 RD2), so no run starts from it. An apply of the accepted text answers `unchanged` and writes the copy anew (ST7, 3) | `pero apply` of the same file |
| The record damaged | An apply without a base version replaces it (DM1). An apply with one is refused and says so (DM2). A delete removes the workflow and says so (DM3) | `pero apply` without a base version, or `pero delete` |
| The record and the copy of the new version lost, and the earlier copy already removed | The workflow does not exist, or its record is damaged, and the data root holds no text of it | `pero apply` from where the text came from: the clone or the agent. The count can give a number a second time (111 DM7, CR8) |
| The tombstone damaged, after a delete | The next apply of the name counts on from what survives (DM1) | None needed |

The design assumes the third row (D19): in an API-managed space the data root holds the only copy that the daemon has, and no flush protects it.

## 8. Examples

The space `dev` is API-managed. `Y1` is the text `format: 1\nname: export\nsteps:\n  - id: a\n    timeout: 1m\n    run: echo one\n`, and `Y2` the same with `echo two`. Their hashes are `sha256:405b014931fd50b5f1995584cdaddf33f9b396838e5818685b0ac7abe93b7504` and `sha256:41eb5788205a6c36861142d2010b5d115abf641cdb794d0402160d79715997d8`. The values are those of the prototype of the design (`notes.md`).

**E1. A first apply.** Alice applies `Y1` with the source root `/home/alice/portal` at 03:00. `response` as JSON:

```json
{
  "space": "dev",
  "workflow": "export",
  "outcome": "created",
  "accepted": {
    "version": 1,
    "hash": "sha256:405b014931fd50b5f1995584cdaddf33f9b396838e5818685b0ac7abe93b7504",
    "accepted_at": "2026-12-25T03:00:00.000Z",
    "accepted_by": { "kind": "user", "name": "alice" },
    "through": "apply",
    "source_root": "/home/alice/portal"
  }
}
```

Below `workflows/dev/export` of the data root there are `accepted.json`, `v1.yaml` with the bytes of `Y1`, and `audit/0000000001.json` with the event `workflow_accepted`, the version 1, the hash, `apply`, the time and `alice`. The store calls were `accepted_record`, `remove_paused_state`, `remove_last_interval`, `accept_workflow`.

**E2. The same text from another clone.** Bob applies `Y1` with the source root `/home/bob/portal` at 03:02. The outcome is `unchanged`; `accepted` and `previous` both have the version 1, the time 03:00 and `alice`; `accepted.source_root` is `/home/bob/portal` and `previous.source_root` is `/home/alice/portal`. `audit/0000000002.json` holds `workflow_accepted` with the version 1, the time 03:02 and `bob`. The steps of the workflow that start with `./` now run in Bob’s clone. The same call again writes nothing.

**E3. A change with a base version.** Bob applies `Y2` with `base_version` 1 and no source root at 03:03. The outcome is `replaced`; `accepted` has the version 2, the time 03:03, `bob` and no `source_root`; `previous` is the record of E2. `v2.yaml` holds `Y2`, `v1.yaml` is gone, and there are three audit records. The store call was `accept_workflow` alone.

**E4. A stale base version.** Alice applies `Y1` with `base_version` 1. The answer is the error

```json
{ "code": "conflict", "message": "the workflow export of the space dev is not at the version 1: its accepted version is 2" }
```

and nothing is changed.

**E5. A delete, and the name again.** Bob has paused the workflow. Alice deletes it at 03:04. The answer names the version 2 as `deleted`, with the time 03:03 and `bob`. `accepted.json`, `v2.yaml` and `paused.json` are gone; `removed.json` holds the record of the version 2, and `audit/0000000004.json` holds `workflow_deleted` with the version 2, the time 03:04 and `alice`. A second delete answers `not_found` with `the workflow export has no accepted version in the space dev`. An apply with `base_version` 2 answers `conflict` with `the workflow export of the space dev is not at the version 2: it does not exist`. Alice applies `Y2` at 03:06 without a base version: the outcome is `created`, the version is 3, there is no `previous`, and the workflow is not paused.

**E6. A file with a fault.** `Y1` with the line `vars: [MISSING]` after its second line, in a space without that variable. The answer is `invalid` with `the workflow file fails the preflight check, finding 1 of 1: the space dev has no variable MISSING`, with and without a base version, and nothing is changed.

## 9. Where this design differs from the stub of 156

The stub models what this task decides in its statements tagged `[shown]`. The clients are built against it, so a later task of `pero-api` brings it in line (section 12). Nothing that 156 tags `[frozen]` is contradicted.

| Statement of 156 | The stub | This design |
| --- | --- | --- |
| AP8, second sentence | A paused state that is left for a name without a record becomes the paused state of the workflow that an apply creates | An apply without a base version that creates a workflow forgets it, and the last interval with it (D10, PS1) |
| AP5, last sentence; the fourth text of 5.4 | No next version is `conflict` | The same text with the code `internal` (D12) |
| GE4, last sentence | Only an apply that records a new version reads the clock | Every apply that reaches its store calls reads it once (GN4); no answer shows the difference |
| AP10, last sentence | No audit trail | The audit records of D8; no command shows them in the first version |
| DL6 | A delete removes the paused state | The same, and the last interval, which the stub does not have |
| (none) | A record is never damaged | DM1 to DM5: one more `internal` of an apply and two of a delete |

The same in both, so no client text changes: the five messages of 5.4 of 156 for the folder-managed space, the two conflicts of a base version, the missing next version and the delete of a workflow that does not exist; the version after a delete (AP5, DL5); `source_file` on an unchanged apply (AP6).

## 10. Dependencies

All are in `[workspace.dependencies]` and already part of the binary; none is new to it. They come on top of the three that X1 of 220 named, and that statement ends here (section 3).

| Dependency | Why |
| --- | --- |
| `pero-state` | `WorkflowStore` and the values and errors of its calls: `NewVersion`, `Acceptance`, `Removal`, `ChangeWorkflowError`, `StorageError`. The build plan lists the state store for this part (concept, the table of the build plan) |
| `pero-access` | `Admitted` (140, section 14) |
| `thiserror` | The two error enums (`CLAUDE.md`, “Errors”). 220 had no error type |
| `tokio`, with the feature `rt` | `tokio::task::spawn_blocking` and `JoinError` (220 T1; `CLAUDE.md`, “Async runtime”) |
| `log` | The one line of LG1 (`CLAUDE.md`, “Output and log”) |
| `tokio`, for tests only, with `macros` and `rt` | Unit tests on `#[tokio::test(flavor = "local")]` |

`pero-config`, `pero-contracts`, `pero-workflow` and, for tests, `tempfile` are there since 220. The lightness budget: the functions keep nothing between calls; a call holds a clone of one `TargetSpace` and the text of the request while it runs.

## 11. Files this task may touch

- `crates/pero-preflight/Cargo.toml` and `crates/pero-preflight/src/**`
- `Cargo.lock`: the edges of `pero-preflight`
- `tasks/221-apply-versions/**`
- `docs/open-questions.md`, the section `## 221-apply-versions` only
- By the acceptance test author: `tests/acceptance/tests/apply_versions/**`, all new, one test target with a `main.rs` that lists its modules. `tests/acceptance/Cargo.toml` needs no line: `pero-preflight`, `pero-state`, `pero-access`, `pero-config`, `pero-workflow`, `log`, `tempfile` and `tokio` with `macros` and `rt` are there.

Nothing else: no contract, no other crate, no file of `crates/pero`, no frozen test.

## 12. Split and what is needed elsewhere

### Split

This task is one pull request: about 350 lines of product code in one crate (the prototype of the design has 430 lines with its comments), its unit tests, and one acceptance target of function calls on temporary folders. It is not split.

One task follows from it. It does not block this task, and design review 1 gave it to the board.

| Id | Scope | Depends on |
| --- | --- | --- |
| `163-api-stub-apply-align` | `pero-api`: bring the stub of 156 in line with section 9: an apply without a base version that creates a workflow forgets a paused state left under the name (AP8, second sentence); no next version is `internal` (AP5, last sentence, with the fourth text of 5.4). Unit cases of the stub and its `[shown]` statements only; no acceptance case of 156 changes, because none rests on a `[shown]` statement (156 F2) | 221, merged. 152 and 153 do not wait for it: 156 F2 already forbids their acceptance cases to rest on a shown statement. If it is free before the design of 152 starts, it runs first; otherwise the designers of 152 and 153 read section 13 of this specification |

### A proposal for the person, not a task

A bound on checks in flight (D17, A5) is not on the board and is not built unless the person asks for it, as with the proposed task 141 of 140. If the person does: the id suggestion is `224-preflight-check-bound`, in `pero-preflight`, after 221 and 223. Its scope would be one value that counts the calls of `check_file` in flight for `workflow_apply` and `workflow_check` together, which 300 creates once; beyond a fixed number a command is answered at once with an error instead of taking a connection and a thread; and, with it, whether a check gets a time limit. It needs a clause of a contract first: 013 has `unavailable` for “starting or stopping” only, and no error kind for load. A test can hold checks in flight as the cases 43 to 45 of this task hold one, with a blocking pool of one thread.

### Needed in a contract

Nothing blocks this task, and it changes no contract. Two wordings and one question for a contracts task that passes by, 025 or the next:

- 016 B31 says that `previous` is absent “when the workflow did not exist”. It is also absent when the record of the workflow was damaged and the apply replaced it (DM1); the outcome then reads `created` with a version greater than 1. 111, section 12, “Contracts”, has the same remark for the doc comments of `AcceptedWorkflow::version` and `ApplyOutcome::Created`.
- 016, section 7, the row of `workflow_delete`: a delete of a workflow whose record is damaged is answered with `internal` although the workflow is removed (DM3). 013 B6 covers it; one sentence in B32 would say it where a client looks.
- The question, for 016 Q13: should `source_root` of `WorkflowApplyRequest` follow the rule of a configured root (130 V2: no control character and no `..`), and should it refuse the characters that reorder a text? Today `validate()` checks that it starts with `/` and nothing else, so a member can put such a text into a record, and through `accepted.source_root` and `previous.source_root` into what other callers are shown (D22, A17). If the contract gets the rule, `apply_workflow` follows it without a change: FR3 answers what `validate()` answers.

## 13. Notes for other tasks

What 221 hands over is two functions, one value type and two error types. The rules of this section are part of the design: a caller that departs from one says why in its own specification.

### The caller of the two functions: 300

1. **The space.** Build one `TargetSpace` for every space at the start, `TargetSpace::of(&config, space)` for each of `Spaces::all()`, and keep them for the life of the process: the configuration is read once, and the management mode of a space changes only with a restart (131 D21, D22). The one of the system space comes from 231. A request whose space has no `TargetSpace` although the guard admitted the caller is a fault of the assembly: answer `internal`.
2. **The handler of `workflow_apply`.** `admit` of 140 first; then `apply_workflow(&store, &secrets, &clock, &admitted, target, request).await`. On `Ok(applied)`: hand `applied` to the scheduler (the note for 210) before anything else is awaited, then answer `applied.response`. On `Err(error)`: when `error.code()` is `ErrorCode::Internal`, log the error with its chain of sources, as for an `AccessError` (140, section 14); then answer `ApiError::from(error)`. A refusal of another kind is an everyday answer and no log line.
3. **The handler of `workflow_delete`.** The same with `delete_workflow(&store, &admitted, target, request, clock.now()).await`; on `Ok`, tell the scheduler that the workflow is gone. A delete can fail and still have removed the workflow: on `Err(error)`, tell the scheduler as well when `error.removed()` is `true` (ER7), before anything else is awaited, and then answer the error. Ask the method and do not match the variants, so that a variant that is added later cannot be forgotten here. With the `FileStore` the call is complete at its first poll (DL2), so the delete and the word to the scheduler are one step of the thread.
4. **The thread.** Call both on the thread of the runtime, in the task of the command. `apply_workflow` puts its check on the blocking pool itself: do not wrap the call in `spawn_blocking`, do not lower the stack of the pool (220 T1), and end the runtime with `shutdown_background()` (220 T3; 140, section 14). `secrets.names` is awaited on the thread of the runtime, as 132 built it.
5. **The store.** Pass the one `FileStore` of the daemon, as it is. “One step” (ST4, DL2) rests on its futures being ready at their first poll (111 GN3): do not put a store in between that yields. No lock is needed around a call, and several may be in flight (GN6).
6. **A command that is dropped** at the stop of the server (150 Z4) is safe at every point: before the check has returned nothing is written, and after it nothing is awaited that can be interrupted (CK3, ST4). A check that hangs on a volume holds its thread; nothing of it has to finish.
7. **The log.** The functions write one line themselves (LG1), which holds no text that a caller chose but the names of a space and of a workflow. An error chain that you log can end with a text of the system or of a JSON reader, and the message of `Refused`, which you do not log, quotes the file; what the logger of the binary does with a control character in a line is yours to decide (101, design review 1, finding 9). Log nothing of a request, and in particular no source root: it is a text that a user chose, and it can hold a line break followed by what looks like a line of the log (D22).
8. **Not bounded:** how many checks are in flight (D17). Unless the person asks for the bound of section 12, a volume that hangs can take the 64 connections; 157 limits what one user can take.

### 210 (the scheduler)

- An apply with the outcome `created` or `replaced` gives a workflow with the definition `applied.definition`; take what the schedule needs from it, its `schedule` and its name, and drop the rest: 100 workflows kept whole can cost more than the budget (101, design review 1, finding 4). With `unchanged` the definition is the accepted one: nothing of the schedule changed, and at most the source root did.
- A workflow that an apply created has no paused state and no last interval (PS1): it follows the default of its space, and its schedule starts afresh at the moment of the acceptance. So the question of 111, section 12, what a kept last interval does when a name returns, does not arise after a delete; it stays for a workflow that the reload brings back (222).
- After a delete the workflow does not exist: forget it.
- The pause and the resume command check that the workflow exists and write in one store call (111 SD1), so they cannot write for a name in the middle of a delete.

### 222 (the reload and the periodic check), in this crate

- A removal by the reload is `remove_workflow` alone: it keeps the paused state and the last interval (111 A5). An accept by the reload never removes leftovers: a file that returns gets its pause back (016, section 11, advice of design review 1). D10 is a rule of the apply command only.
- Log `damaged` of an acceptance with the line of LG1; a private function of the crate can serve both.
- The store calls of one file are one step, as ST4 says.

### 223 (the probes)

- `TargetSpace::environment` gives the environment of a check for a space that has no `pero_config::Space`. The first two layers of `workflow_check` are the call of CK2.
- A bound on checks in flight, if the person asks for one, is one value for both commands (section 12, the proposal).

### 231 (the system space)

- Build the `TargetSpace` of the system space by hand, with `managed_by` equal to `ManagedBy::Api`; its other members are yours to decide. An administrator’s apply and delete then work as in every API-managed space, and `previous.through` of the first apply is `built_in`.
- `apply_workflow` asks the secret provider for the names of the space of the request (CK1). The provider of 132 answers `UnknownSpace` for `system`, which is a finding only for a file that names a secret (220): a workflow of the system space that names none passes. Whether the system space has secrets is yours to decide.
- The built-in definition is accepted with a store call of your own, with `Actor::Daemon` and `AcceptedThrough::BuiltIn`; make your store calls one step too. After a delete the workflow is missing, also after a delete that failed with an error whose `removed()` is `true` (ER7), and when you write the definition again is yours to decide. No paused state is left then (DL2).

### 152 and 153 (the CLI and MCP)

- The commands `pero apply` and `pero delete` are yours. The messages of the daemon for the two conflicts and for `not_found` are those of the stub (section 9).
- Show what the concept asks for (“Agents working at the same time”): the outcome, which version replaced which, and `previous.accepted_by` and `previous.accepted_at`. For `unchanged`, compare `previous.source_root` with `accepted.source_root` and say when the source root changed: the answer keeps the earlier caller and time (016 B31), so this is the only place where the caller sees it.
- An apply creates a workflow under the `name` of the file. A file whose name was changed creates a second workflow, and the first stays until it is deleted.
- A delete forgets the pause: say so in the help of `pero delete`. A workflow that is deleted and applied again follows the default of its space.
- `internal` after a delete can mean that the workflow is gone (DM3): print the message, which says so.
- An agent that gets `conflict` with a base version reads the workflow again and repeats (016, section 11). No other error of an apply goes away by repeating.
- A source root in an answer, `accepted.source_root` and `previous.source_root`, is a text that a user chose, possibly another user than the caller, and the contract checks only its first character (D22). It can hold control characters, an escape sequence of a terminal and characters that reorder a text. 152: make them visible before you print the value to a terminal, as 220 does in its findings (its `B`), and never print it raw. 153: give it to the agent as a JSON string in the structured answer, and do not put it into a sentence of your own.

### 161 (the pages of the dashboard)

- A source root that a page shows is data of a user (D22): render it as text, never as markup, and make control characters and the characters that reorder a text visible.

### 200 (the run engine)

- For a step whose working directory starts with `./`, the resolved path is built from `record.source_root`, which is recorded as it was sent: it can hold `..`, a link, control characters and a trailing `/` (D22; case 42). Nothing in 221 normalises it, and how it is resolved is the rule of 134. Write the resolved path into the step state as a JSON string, as it is, and into a log line only escaped.

### The run commands (303, 304) and whoever builds the workflow queries

- They do not call the two functions. After an apply has answered, `accepted_workflow` gives the record and the text (AN3), and a run that starts afterwards starts from the new copy (016 B31): read the copy through `accepted_workflow` at every start, which compares it with the hash of the record (D18), and take `record.source_root` from the same read.
- After a delete, `accepted_record` returns `None`: `run_start`, `workflow_show`, `workflow_pause` and `workflow_resume` answer `not_found` (016 B32).
- A record that is damaged is an error of that workflow alone (111 RD4). The way out for a person is in section 7.

### 302 and 232 (the README and installation)

- `pero delete` forgets the pause and starts the schedule of the name afresh; the run history and the version count stay.
- One pause is forgotten without a delete (A1): a space that is changed from `folder` to `api` while the file of a paused workflow is missing from its folder. The reload had removed that workflow and kept its pause, and the first `pero apply` of the name creates it without the pause. Say it where the README describes the change of the mode: change the mode while the workflow is still accepted, so that the first apply replaces it and keeps the pause, or pause it again after the first apply.
- After a crash of the machine: section 7, in the words of a user.
- A record of a newer format means that a newer Pero wrote it; an older binary answers `internal` for that workflow and changes nothing.

### The main session

- Section 12 holds one task, 163, which design review 1 gave to the board, and one proposal for the person, the bound on checks in flight, which is no task.
- For the person: A1, A3, A5, A10 and A17 of section 14.
- For the contracts task that passes by: the two wordings and the question of section 12.
- The acceptance test author adds no manifest line (section 11).

## 14. Assumptions

Each is recorded in `docs/open-questions.md` under `## 221-apply-versions`. Those marked “for the person” change what a user sees.

- A1, for the person. An apply without a base version that creates a workflow removes a paused state and a last interval that are left under the name (D10). The stub models the opposite. In one place this forgets a pause that no delete touched. In a folder-managed space the reload removes a workflow whose file is gone and keeps its paused state on purpose (111 D9). When such a space is changed to `api`, which takes a restart (131 D22) and converts nothing (131, section 10), while the file is still missing, the first apply of the name finds no workflow and forgets that pause: the workflow then follows the default of its space, and where schedules are on it runs on its schedule although an operator had paused it. It is rare, it follows from the rule, and the README says it (the note for 302); it is for the person to decide with the rule.
- A2. An apply that replaces a version or finds the accepted text keeps the paused state and the last interval (PS2).
- A3, for the person. A delete of a workflow whose record is damaged removes it and answers `internal` with a message that says so; it does not refuse (D13). This departs from the advice of 111.
- A4. A version or an audit number without a next one is `internal`, not `conflict` (D12).
- A5, for the person. No bound on checks in flight and no time limit of a check in this task; section 12 holds the proposal, which is no task (D17).
- A6. An apply with the outcome `unchanged` writes an audit record exactly when the source root changes; an apply that changes nothing writes none (D8).
- A7. `accepted_at` is the time at which the check has returned, not the time at which the request arrived (D7).
- A8. The functions refuse a call whose admission does not hold the space of the request at the level of the command, and a call with the values of another space, with `internal` (D2, FR1, FR2).
- A9. An apply that replaces a damaged record answers `created` without a `previous`; the answer of the API says nothing more, and `Applied::damaged` and the log do (D13).
- A10, for the person. A crash of the machine shortly after an apply can leave an API-managed workflow without a usable copy in the data root; the repair is to apply it again from where it came from (D19).
- A11. The crate writes one log line, at `warn`, and logs no error itself (D16).
- A12. A record of a newer format, of another place or that cannot be read is reported with `internal` and repaired by hand (D14).
- A13. The system space is served through a `TargetSpace` that 231 builds by hand (D3).
- A14. “One step” needs a store whose calls complete without yielding, as the `FileStore` does. A store whose calls wait, such as one over a database in a later wave, needs one method that removes leftovers and accepts, and one that removes a workflow with them, so that the step is the store’s (D11).
- A15. `apply_workflow` checks the rule of the request again (D20).
- A16. The client commands `pero apply` and `pero delete` belong to 152 (section 1).
- A17, for the person. A source root is recorded as it is written: this task refuses none that `validate()` of the contract accepts, also not one with control characters, with characters that reorder a text or with `..` (D22). So a member can put such a text into what other callers of the space are shown. Whether the contract should refuse it, as the configuration refuses such a root (130 V2), is the question of section 12; until then the clients, the dashboard and the run engine treat a source root as data (section 13).

## 15. Cost

Not measured beyond the prototype’s runs; the parts were measured by their tasks.

- **An apply.** One read of the names of the secrets (132); one check on a blocking thread (220, section 15: about 80 microseconds for a file of five steps, and up to 90 milliseconds for 1,000 steps against a `PATH` of 30 folders); and at most four store calls: a read of the record, two removals that find nothing, and the accept of 111, which writes the copy, the audit record and the record.
- **A delete.** Three store calls: the removal of 111, which writes two small files and removes two, and two removals.
- **Memory.** While a call runs: a clone of one `TargetSpace`; the text of the request, which the server limits with its request to 1 MiB (016 Q16) and of which layer 1 accepts 262 144 bytes; and the parsed workflow. Afterwards nothing: no cache, no `static`, no thread of its own.
