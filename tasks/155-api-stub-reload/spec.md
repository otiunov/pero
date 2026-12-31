# 155-api-stub-reload: specification

Design iteration 1. The task belongs to the crate `pero-api`.

“016” is `tasks/016-contracts-api-workflows-daemon/spec.md`, whose rules B38 to B41 are read as 023 words them; “023” is `tasks/023-contracts-reload-faults/`; “154”, “156”, “151” and “158” are the specifications of the stub tasks that are merged. “Kind B case n” is a case of the test cases of 016 (174 to 204) or of 023 (205 to 221). “M4” is the order of `DaemonReloadResponse::new` (016).

Task 030-contracts-reload-open-points is the contracts task that section 12 proposes, and it holds from the merge of 030. It decided the five points: the contract has an entry for the removal of a workflow whose record has no `source_file`, a `removed` entry without `file`, and rules for such a record (016, B38 to B40); the seed rules of SC2, checks 2, 3 and 6, are what B38 says of every reload; RL13 is step 3 (c) of B39; rows 52 and 51 with case 60 are the kind B cases 222 and 223 of 030; and the contracts crate holds the order of a text and a longer text that starts with it. The stub of this task changed in five lines, in which it writes `Some` of a path, and answers every seed as before. It still refuses a seed whose folder is stated and whose space has a record without `source_file` (SC2, check 7): the task proposed as `165-api-stub-reload-no-file` lifts that. So the two choices that the note for 222 in section 12 calls open are decided by 016, and the stub does not model the first of them yet.

## 1. Scope

The board line: “Split from 150 by its design, confirmed in design review 1: `daemon_reload` of the stub engine, the model of B38 to B41 over files that a test seeds; owes the kind B cases 174 to 204 of 016 and 205 to 221 of 023; its seed marks a path of a space as unreadable and a space as one that cannot be read, each with its findings (023, notes for 155).”

In scope:

- The folder of a space in the seed: the type `FolderSeed`, `Seed::folder`, `Seed::folder_seed` and `Stub::set_folder`, with seven checks and seven variants of `SeedError`.
- `daemon_reload` of the stub: the rules B38 to B41 over the folders that the seed states, with layer 1 of the daemon and layer 2 of 156.
- The acceptance tests of the 48 kind B cases that the task owes and of what it adds, in a new target `api_stub_reload`.
- The unit tests of `pero-api` that name the served commands and search the source of the stub, brought into line with one command more.

Out of scope:

- The reload of the daemon, its gate and the periodic check of file dates: 222, with 300. The stub has no periodic check: between two commands its folders change only when a test calls `set_folder`.
- Reading a real folder, which files of it are workflow files and which paths are unreadable: 134 and 222. The stub reads no file.
- `pero reload` (152), the MCP tool (153) and the dashboard.
- `run_start`, `run_rerun`, `run_resume` and `run_cancel` of the stub: 159. Bringing the apply and the delete of the stub into line with 221: 163.
- Any change of `pero-contracts`. Section 12 proposes one contracts task for what this design found open in 016 and 023.

## 2. What exists and what this task does with it

- `pero_api::stub` (154, 156, 151, 158): `Seed`, a builder whose functions only record; `Stub::new(seed, clock)`, which checks the seed in eight steps; `Stub::snapshot()`; `Stub::set_run`; and `Handle<C>` for the nineteen commands, of which fourteen are served. `daemon_reload` is one of the five in the list of `not_served!`: it answers `unavailable` to every caller. This task takes it out of that list and serves it.
- `State::check(space, yaml, source_root)` of `stub/check.rs` is the check of 156 without probes: layer 1 through `pero_workflow::check_bytes`, called in one place, and the model of layer 2. `State::put` adds or replaces a workflow, `State::remove` removes one and keeps its version as the removed version of the name, and leaves the paused state alone. The reload uses all three (156, section 12, the note for 155). `State::check` takes a text today; the reload has bytes. The developer may change its signature or split it, as long as `check_bytes` is still called in one place (UT2).
- The contract: `DaemonReloadRequest { space: Option<SpaceName> }` with the level `member`, `ReloadedFile`, `ReloadOutcome` and `DaemonReloadResponse::new`, which sorts by the space and then the file and keeps the given order of equal keys. Nothing of it changes in this task. (Text of 030: `file` of a `ReloadedFile` is an `Option<String>` from the merge of 030; M4 puts an entry without a file before the entries of its space that have one.)
- `pero_access::admit` gives the identity of the caller and the scope: the space of the request, or without one every space in which the caller has at least the level of the command.
- No frozen test holds the present answer of `daemon_reload` of the stub or a name that this task adds (section 10).

## 3. Decisions

- **D1. The reload is computed from what the seed states, and never scripted.** The seed states the folder of a space, as paths and bytes, and the environment of the space as before. The stub computes the rest: layer 1 of a file is `pero_workflow::check_bytes`, the code of the daemon, and “the rest of layer 2” is the check of 156. The split of 150 (its section 10) sketched a seed that also states “what the two layers say” of a file. That is not taken: a test could then state a file that `workflow_check` passes and the reload rejects, which 016, B39 excludes, because its “rest of layer 2” is layer 2 of B25; and every test of a client would have to script two layers. The note of the main session: “a model of the contract, not of an implementation: it reads only the seeded state and the clock”. 156, section 12, the note for 155, point (1).
- **D2. A folder is stated whole, and replaced whole.** `FolderSeed` is the folder of one space at one moment: every workflow file and every unreadable path. This is the setting of the kind B cases (“Files lists every workflow file of the space at the time of the command”). What people do to a folder between two reloads is a new value, put in place with `Stub::set_folder`, as `set_run` of 151 stands for what a daemon does to a run. A function of the stub and not only of the seed, because a served stub is held by the server, and a test of a client (152) has to change the folder between two commands.
- **D3. A file is its path and its bytes; its root is read from its path.** 016, B38: a workflow file lies in the `pero/` folder of a source, and its root is the root of that source. So the path is `<root>/pero/<name>`, and the stub takes the root from the text. A file is given as bytes, not as a text, because the hash is taken over bytes and a file need not be UTF-8; such a file fails layer 1. Assumption A1: a workflow file lies directly in `pero/`.
- **D4. An unreadable path and a space that cannot be read are stated with their messages, and the stub makes the findings.** The board line asks for each mark “with its findings”. A test gives the messages; the stub gives each the layer `file` and no `step`, which is what 016, B39 and B40 say of such a finding, so no seed can state a layer or a step that the contract excludes, and none can state such a path without a finding (SC2, 5). The wording of a message is the test’s: the stub does not check it against 016, B28 and does not write the path into it. “A message that holds the path” in the setting of 023 is what a case seeds.
- **D5. A seed that states what 016, B38 excludes is refused.** No workflow file lies below an unreadable path, and an unreadable path below another could not have been found. 023, section 12 leaves “refuse or pass over” to this task, and its design review 1 (P3, finding 1) names the three points that the rules leave to the reader. Refused, because a seed is checked whole (154, S6) and a file that is silently passed over would let the author of a client test believe that it was read. Assumption A3.
- **D6. The folder of a space is an absolute path of names without a `/` at its end, and never `/`.** 016, B38 allows `/`; “a path below the folder” then has no text form (023, design review 1, finding 1). The stub does not model that folder. Assumption A2.
- **D7. Only a folder-managed space has a folder in the seed.** 016, B38: for an API-managed space the reload does nothing. A folder stated for one is a mistake of the test, and it is refused.
- **D8. In a space whose folder the seed states, every record has an absolute `source_file`.** 016, B38 says that every record of a folder-managed space has one, and that the rules do not cover what becomes of a space whose management mode changed; B40 takes the `file` of a `removed` entry from the record and says that every `file` is an absolute path. A record without one has no entry that the contract allows, so the stub refuses the state instead of inventing a `file`. This is a gap of the contract: section 12, and assumption A4. (Text of 030: the gap is closed. 016, B40 has the entry, a `removed` entry without `file`, and step 4 of B39 says when such a workflow is removed. The stub still refuses the state, because it does not model that rule; `165-api-stub-reload-no-file` lifts the refusal.)
- **D9. A folder-managed space whose folder the seed does not state is a space that the reload cannot read.** The stub cannot find out what such a folder holds, which is the definition of 016, B38. The other choices are worse: an empty folder would remove every workflow of the seeds of 154, whose records have no `source_file`; passing the space over would be an answer without a `rejected` entry, which 016, B41 reads as “the folders were read and agree”; and an error contradicts B41. Assumption A5.
- **D10. Access is `admit`, as for every served command.** The level is `DaemonReloadRequest::LEVEL`, `member`; a request without a space is about the spaces in which the caller has it (016, B21). 154, X5; 140.
- **D11. One reload reads the clock once, and records the caller.** 154, G7; 016, B39, step 3 (c): “the time of the command as `accepted_at`, the caller as `accepted_by`”.
- **D12. What only the model of the stub gives is shown, not frozen.** The tagging of 156, D2. Frozen is what 016 and 013 fix and the interface of this task. Shown: the wording of the finding of step 2, the entry of a folder that is not stated beyond its form, a version without a successor, and what a removal keeps (111, D8 and D9).
- **D13. A version without a successor rejects the file.** 016, B39, step 3 (c) gives “the next version number” and says nothing of a number that has none. The stub rejects the file with one finding and changes nothing, so the command stays a success and the entry is repeated like every rejected one. Shown; assumption A6; 222 decides what the daemon does.
- **D14. A removal by the reload keeps the paused state, the runs and the count of versions.** 111, D8 and D9; 154 and 156, the notes for 155; 016, B32 through step 4 of B39 for the runs. Shown for the paused state and the count, held by unit cases.
- **D15. The acceptance tests call the stub in the test process and are driven by one table.** 150, section 11 says why the kind B cases cannot be tests over a socket. A new target, `tests/acceptance/tests/api_stub_reload/`, as 156, 151 and 158 have theirs. Assumption A7.
- **D16. No split.** Section 11.
- **D17. `SeedError` keeps its size.** Every new variant holds a `SpaceName` and at most two texts, 72 bytes of members; the type stays at 112 bytes, below the 128 of `clippy::result_large_err` (151, D19).
- **D18. No dependency is added.** Section 9.

## 4. The cells of the row

The row of `daemon_reload` in the table of the daemon commands of 016, section 7.

| Cell | Statement |
| --- | --- |
| Effect and answer | RL1 to RL14 |
| `not_found` | none of its own; RL2. The `not_found` of 013, B2 for a space that the caller does not see is RL1 |
| `invalid` | none; RL2 |
| `conflict` | none; RL2 |

## 5. Interface

All of it is in the module `pero_api::stub`.

### 5.1 The constant

```rust
/// The folder under which the stub puts the folder of a space that a seed does not state.
pub(crate) const SPACES_ROOT: &str = "/srv/pero/spaces";
```

It is visible inside the crate only, like `APPS_ROOT` of 156: what it gives is *shown* (RL4), and an acceptance test cannot name it.

### 5.2 The folder of a space

```rust
/// What the folder of one space holds at one moment, as a test states it: its workflow files
/// and the paths that a reload cannot read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderSeed { /* private */ }

impl FolderSeed {
    /// The folder at this path: one that a reload can read, with no file and no unreadable
    /// path.
    pub fn new(folder: impl Into<String>) -> FolderSeed;

    /// A workflow file at this path, with these bytes.
    #[must_use]
    pub fn file(self, path: impl Into<String>, bytes: impl Into<Vec<u8>>) -> FolderSeed;

    /// Something at this path that a reload cannot read, with the messages of its findings.
    #[must_use]
    pub fn unreadable<M: Into<String>>(
        self,
        path: impl Into<String>,
        findings: impl IntoIterator<Item = M>,
    ) -> FolderSeed;

    /// A reload cannot read the folder at all, with the messages of its findings.
    #[must_use]
    pub fn cannot_be_read<M: Into<String>>(
        self,
        findings: impl IntoIterator<Item = M>,
    ) -> FolderSeed;
}

impl Seed {
    /// The folder of a space.
    #[must_use]
    pub fn folder(self, space: &SpaceName, folder: FolderSeed) -> Seed;

    /// The folder that `folder` set for this space.
    pub fn folder_seed(&self, space: &SpaceName) -> Option<&FolderSeed>;
}

impl Stub {
    /// Puts the folder in the place of what the state holds as the folder of the space.
    pub fn set_folder(&self, space: &SpaceName, folder: FolderSeed) -> Result<(), SeedError>;
}
```

`FolderSeed` is exported as `pero_api::stub::FolderSeed`, and it is `Send + Sync + 'static`. `bytes` takes a `&str`, a `String`, a `Vec<u8>`, a `&[u8]` and an array of bytes; `findings` takes an array or a `Vec` of `&str` or of `String`.

### 5.3 The check of a seed

Seven variants are added to `SeedError`, after the ten that exist. Each names the least value that fails its check (SC2).

```rust
    /// The seed states a folder for a space that is not managed through its folder.
    #[error("the seed states a folder for the space {space}, which is not managed through its folder")]
    NotFolderManaged { space: SpaceName },

    /// The path of a folder is not an absolute path of names without a `/` at its end.
    #[error(
        "the folder {folder} seeded for the space {space} is not an absolute path of names without a / at its end"
    )]
    FolderPath { space: SpaceName, folder: String },

    /// A path of a folder is not the folder followed by names.
    #[error("the path {path} seeded in the folder of the space {space} is not that folder followed by names")]
    FolderEntry { space: SpaceName, path: String },

    /// A file of a folder does not lie in the `pero` folder of a source.
    #[error("the file {path} seeded for the space {space} is not in the pero folder of a source")]
    NoWorkflowFile { space: SpaceName, path: String },

    /// An unreadable path, or a folder that cannot be read, has no finding.
    #[error("the seed marks {path} as unreadable in the space {space} and gives no finding for it")]
    NoFinding { space: SpaceName, path: String },

    /// A path of a folder lies below a path that the folder marks as unreadable.
    #[error(
        "the path {path} seeded for the space {space} lies below {unreadable}, which the seed marks as unreadable"
    )]
    BelowUnreadable { space: SpaceName, path: String, unreadable: String },

    /// A record of a space whose folder is stated has no absolute `source_file`.
    #[error(
        "the record of the workflow {workflow} of the space {space} has no absolute source_file, and the seed states the folder of the space"
    )]
    NoSourceFile { space: SpaceName, workflow: WorkflowName },
```

None has a `#[source]`. Each member has a doc comment in the code, as the members of the other variants have.

### 5.4 Messages

`<…>` is the value, written with its `Display`. Every text of this table and every text of 5.3 is *shown* (F2): unit cases hold it, and no acceptance case compares it.

| Where | Text |
| --- | --- |
| The finding of a file of step 2, one for every other file that names the workflow (RL7) | `the workflow <workflow> is also defined in <path of the other file>` |
| The one finding of a folder that the seed does not state (RL4) | `the seed of the stub states no folder for the space <space>` |
| The one finding of a file whose workflow has no next version (RL13) | `the workflow <workflow> of the space <space> has the version 4294967295, and there is no next one` |

The first is the example of 016, B39. The third is the text that 156, 5.4 has for an apply.

### 5.5 The errors of the command

| Code | Status | When | Statement |
| --- | --- | --- | --- |
| `bad_request` | 400 | The body is not a request of the command; from the server, before the stub is called | RL1 |
| `unauthenticated` | 401 | The seed has no user with the user id of the caller | RL1 |
| `not_found` | 404 | The request names a space that the seed does not have, or one in which the caller has no level | RL1 |
| `forbidden` | 403 | The request names a space in which the caller is a reader | RL1 |

No other error: RL2.

### 5.6 What a later task may change, and what it keeps

- It may change every statement tagged *shown* and its unit cases through its own specification: the texts of 5.3 and 5.4, `SPACES_ROOT`, what a file without a next version gets, what a removal keeps, and the order of the checks of SC2 among themselves.
- It keeps every statement tagged *frozen*, and with it the signatures of 5.2 and the variants of 5.3 with their members.
- It keeps the one statement tagged *default* for a seed that calls only the functions of today: a folder-managed space whose folder is not stated is answered as a space that the reload cannot read (RL4), with one entry of that form and no change of the state. A later task that models such a folder adds a function to the seed.
- 154, 5.6, 156, 5.6, 151, 5.7 and 158, 5.8 hold as they stand.

## 6. Behaviour

### Frozen and shown

- F1. Every sentence of a statement of this section stands under the tag that follows it. `[frozen: R]` restates the rule `R` of a contract or of an earlier stub task, or is the interface of this task; an acceptance case checks it. `[shown]` is the stub’s own model of something that 222, 221, 134 or 111 decides; only unit cases check it. `[default: 5.6]` is a choice of the stub that no contract fixes and that 5.6 promises to keep; acceptance cases check its form and nothing that a later model would change.
- F2. No acceptance case depends on a *shown* statement. None compares with a literal, or with a value that only the model gives: a text of 5.3 or 5.4; a message of a finding of the layer `environment`; the path of the entry of a folder that is not stated; the answer for a version without a successor; the version of a workflow that returns after a removal; a paused state after a removal. Two answers of the stub are compared with each other only where a rule says that they are equal: the `rejected` entries of two reloads between which nothing changed (016, B41); the findings of a file that the rest of layer 2 rejects and the findings that `workflow_check` of the same stub gives for the same space, the same text and the root of the file (016, B39, B25 and B26); a stub and the stub made from its snapshot (154, V4); two requests that read as the same value; and, for a command other than the reload, a stub and the stub of the same seed with a folder (FO7). An answer that a contract fixes whole is compared with the value that the contract gives.
- F3. Where an acceptance case meets a message of the model, it checks the form and nothing else: the message is not empty, does not start with an upper-case letter, does not end with a full stop, holds no line break, and holds the values that the case names (016, B28). A finding of layer 1 is compared with what `pero_workflow::check_bytes` returns for the same bytes in the test. A finding of an unreadable path or of a space that cannot be read is the message that the case seeded, compared whole.
- F4. An acceptance case reads the state after a reload that changed it through `accepted_workflow`, `workflow_yaml`, `paused_state` and `folder_seed` of the snapshot and through the commands of 154. After a reload that changed nothing and after an error it compares the whole snapshot with the snapshot before.

### The folder of a seed

- FO1. `FolderSeed::new(folder)` states the folder at that path as one that a reload can read, with no workflow file and no unreadable path. [frozen: 5.2]
- FO2. `file(path, bytes)` states a workflow file at that path with those bytes. `unreadable(path, findings)` states that something is at that path which a reload cannot read, with these messages in this order. A path holds one thing: a later call of either function with the same path takes the place of the earlier one, whichever of the two functions it was. [frozen: 5.2; 154, S2]
- FO3. `cannot_be_read(findings)` states that a reload cannot read the folder at all, with these messages in this order; a later call takes the place of the earlier one. The files and the unreadable paths of the value stay in it. They are checked as in every folder (SC2), and a reload does not look at them (RL5). [frozen: 5.2]
- FO4. The order of the calls does not matter: two values are equal (`==`) exactly when they state the same folder, the same thing at every path, with the bytes and with the messages in their order, and the same messages for the folder as a whole or none. [frozen: 154, S3 and S4]
- FO5. `Seed::folder(space, folder)` records the folder of the space; a later call for the same space takes the place of the earlier one. It names the space as every function of 154 does whose first argument is a space: a space that only `folder` names is refused by step 1 of the check (`SeedError::NoSpace`). `Seed::folder_seed(space)` returns what `folder` set, and `None` for a space without one and for a space that the seed does not have. Two seeds are equal only when they state equal folders for the same spaces. [frozen: 5.2; 154, S2 to S5]
- FO6. A path is a text. The stub looks for no folder and no file, and reads and writes none. [frozen: 154, M-rules as 156, GE6 restates them]
- FO7. A seed that never calls `folder` is a seed of 154 to 158: the fourteen other commands answer it as before, and `Stub::new` accepts and refuses it as before. A folder changes no answer of those fourteen commands. [frozen: 154, 5.6]

### The check of a seed

- SC1. `Stub::new` makes the eight steps of 154, 151 and 158 first, in their order, and then the checks of SC2. It returns the first failure. [frozen: 154, 5.6]
- SC2. For every space for which the seed states a folder, in the order of the spaces, these checks in this order. “The paths” of a folder are the paths of its files and its unreadable paths; the least is the first in the order of the bytes. A *name* is a text that is not empty and holds no `/`.
  1. The space is managed through its folder. Otherwise `NotFolderManaged { space }`.
  2. The path of the folder is one or more times a `/` and a name. So it is absolute, has no `/` at its end and is not `/`. Otherwise `FolderPath { space, folder }`.
  3. Every path is the path of the folder followed by one or more times a `/` and a name. Otherwise `FolderEntry { space, path }`, with the least such path.
  4. Every file has two or more names after the path of the folder, and the last but one of them is `pero`: its path is the folder, or a path below it, followed by `/pero/` and a name. The names of the folder itself do not count, so in a folder `/srv/pero` the path `/srv/pero/x.yaml` is no workflow file and `/srv/pero/pero/x.yaml` is one. The *root* of the file is its path without the last two names; so it is the folder of the space or lies below it. Otherwise `NoWorkflowFile { space, path }`, with the least such path.
  5. The folder, when it is marked as one that cannot be read, has at least one message, and so has every unreadable path. Otherwise `NoFinding { space, path }`: with the path of the folder when the folder as a whole has none, and else with the least unreadable path that has none.
  6. No path lies below an unreadable path of the folder. A path lies below another when its text starts with the text of the other followed by a `/` (016, B38). Otherwise `BelowUnreadable { space, path, unreadable }`, with the least path that lies below one, and that unreadable path. The least such path lies below one only: were it below two, the longer of the two would lie below the shorter and be a lesser path that fails the check.
  7. Every record of the space has a `source_file` that starts with `/`. Otherwise `NoSourceFile { space, workflow }`, with the least such workflow.

  Each check speaks of a folder that passed the checks before it. So a path that is not the folder followed by names has the one fault of check 3, whatever its text would be to check 4, and the root of check 4 and the comparison of check 6 are about paths that check 3 let through.

  [frozen: 5.3 for the variants and their members in a seed that has one fault; shown for which fault is reported when a seed has several]
- SC3. Nothing else of a folder is checked. In particular the stub accepts: a file with any name, with any bytes, also none and also bytes that are not UTF-8; a root at any depth below the folder; an unreadable path of any form that check 3 allows, also one that is a source root or a `pero` folder; a message with any text; a record whose `source_file` lies outside the folder of its space, or does not have the form of check 4; two records with one `source_file`; a record without a `source_root`; and the folders of two spaces at one path or one below the other. A later task keeps accepting these. [frozen: the kind B cases need an unreadable source root and `pero` folder (211 to 217), a record outside the folder (218) and two records with one `source_file` (197 to 199); 5.6 for the rest]
- SC4. A space that is managed through its folder and has no folder in the seed is accepted, with any records. [frozen: 154, S7 and 5.6]

### `set_folder`

- SF1. `set_folder(space, folder)` puts the folder into the state in the place of what the state holds as the folder of the space, a folder or nothing. It is how a test does what people do to the files of a space between two commands. [frozen: 5.2]
- SF2. The call is checked first: the state has the space (`SeedError::NoSpace { space }` otherwise), and then the seven checks of SC2 for this one folder, with the records that the state holds for the space now. A refused call changes nothing. [frozen: 5.2, 5.3]
- SF3. No caller is admitted, nothing is waited for, no reload is run, and the state changes as one step. `snapshot()` follows the call, as it follows `set_run`: after `Ok`, the snapshot equals the snapshot before with `folder(space, folder)` applied. Clones of the stub see it. [frozen: 154, V2; 151, RV-rules of `set_run`]

### Every reload

- RL1. `Stub` serves `daemon_reload`: 154, N1 no longer holds for it. 154, G2 to G7 and X1 to X5 hold for it as for every served command. The caller, the space and the level are checked in this order through `pero_access::admit`, with `request.space()` and the level `member`; the answers are those of 5.5 with the texts of 140. A body that is not a request of the command is `bad_request` whoever calls. The future of `handle` is complete at its first poll, the command reads and changes the state as one step, and a command that is answered with an error has changed nothing. [frozen: 013, B1 to B6; 016, B21; 154, G2 to G7 and X1 to X5]
- RL2. The command has no error of its own: it is never answered `invalid`, `conflict`, `unavailable` or `internal`, and never `not_found` for anything but the space of RL1. A rejected file, an unreadable path and a space that cannot be read are part of a success. [frozen: 016, the row of `daemon_reload`, and B41]
- RL3. The spaces of the command are the space of the request, or without one every space in which the caller has at least the level `member`. The reload deals with those of them that are managed through their folder, each by itself: nothing in one space changes what the reload does in another. For an API-managed space it reads, changes and lists nothing. So a request that names an API-managed space, and a request without a space by a caller who is a member of no space, is answered `{"files":[]}`. [frozen: 016, B38 and B21]
- RL4. A space of RL3 whose folder the seed does not state is a space that the reload cannot read. It has exactly one entry: `rejected`, with an absolute path without a `/` at its end as `file`, without `workflow` and without `version`, and with at least one finding, each with the layer `file` and no `step`. Nothing of the space changes. [default: 5.6] The path is `SPACES_ROOT`, a `/` and the name of the space, and the entry has one finding, with the second text of 5.4. [shown]
- RL5. A space of RL3 whose folder is marked with `cannot_be_read` is a space that the reload cannot read. The reload takes none of the steps of RL6 to RL9: it looks at no file and at no unreadable path of the value, accepts nothing, changes no record and removes no workflow, whatever the records of the space name. The space has exactly one entry and no other: `ReloadedFile { space, file, workflow: None, outcome: Rejected, version: None, findings }`, where `file` is the path of the folder and `findings` has one `CheckFinding { layer: CheckLayer::File, step: None, message }` for every seeded message, in the seeded order. [frozen: 016, B39 (the head) and B40]

### The four steps

RL6 to RL9 are about one space of RL3 whose folder is stated and not marked with `cannot_be_read`. `hash` of a file is `ContentHash::of` of its bytes. A *rejected path* is the path of a file that one of the steps rejected, or an unreadable path.

- RL6. Step 1. Layer 1 of a file is `pero_workflow::check_bytes` of its bytes. A file that fails it is rejected, with exactly the findings that this function gives; it names no workflow. A file that passes *names* the workflow that is the `name` of what it reads as. Every unreadable path is rejected, with one finding for every seeded message, as RL5 builds them. Steps 2 and 3 see the files that name a workflow, and nothing else. [frozen: 016, B38 and B39, step 1]
- RL7. Step 2. When two or more files of the space name the same workflow, every one of them is rejected, whatever their bytes and their roots are, also when one of them has the accepted bytes or is the file of the record. No other check is made for such a file. Its findings are one for every other file that names the workflow, in the order of the paths of those files as M4 compares them; each has the layer `environment` and no `step`, and its message holds the name of the workflow and the path of the other file. [frozen: 016, B39, step 2] The message is the first text of 5.4. [shown]
- RL8. Step 3. For a file that is the only one of the space to name its workflow, with `root` as SC2 (4) defines it:
  - (a) The workflow exists, its accepted hash is `hash`, the `source_file` of its record is the path of the file and the `source_root` of its record is `root`: nothing is checked and nothing changes.
  - (b) The workflow exists and its accepted hash is `hash`, and the record has another `source_file` or another `source_root`, or lacks one of them: the rest of layer 2 is run (RL10). When it finds nothing, the record takes the path of the file as `source_file` and `root` as `source_root`; its version, its hash, `accepted_at`, `accepted_by` and `through`, and the accepted copy, stay as they are. Otherwise the file is rejected, with the findings.
  - (c) The workflow does not exist, or its accepted hash is not `hash`: the rest of layer 2 is run. When it finds nothing, the file is accepted: its bytes become the accepted copy, and the record of the workflow becomes `AcceptedWorkflow { format: FormatVersion::V1, space, workflow, version, hash, accepted_at, accepted_by, through: AcceptedThrough::Reload, source_root: Some(root), source_file: Some(path) }`. `version` is one more than the accepted version, and 1 for a workflow that the space never had. `accepted_at` is the time of the command and `accepted_by` the caller (RL12). Otherwise the file is rejected, with the findings.

  [frozen: 016, B39, step 3, and B31]
- RL9. Step 4. After that, a workflow that exists in the space is removed exactly when both hold: no file of the space names it, and the `source_file` of its record is neither a rejected path nor a path below one. “Below” is the comparison of texts of SC2 (6): `…/portal-eu/pero/report.yaml` is not below `…/portal`. A removed workflow has no record and no accepted copy; `workflow_list` does not hold it and `workflow_show` answers `not_found` (154, W5). [frozen: 016, B39, step 4, and B32]
- RL10. The rest of layer 2 of a file is the check of 156 without probes, for the space, the text of the file and `root` as the source root. Its findings are those that `workflow_check` of the same stub gives for that space, that text and `source_root` equal to `root`, when that report has findings of the layer `environment`, and none when it has none of that layer. So a working directory that starts with `./` is no finding in a reload. No probe is looked at and none is started: a `probe_exit` of the seed changes nothing in a reload. [frozen: 016, B39, B25 and B26] What the findings say is the model of 156. [shown: 156, CK-statements]
- RL11. A rejected path changes nothing: no accepted copy and no record changes because of it, and it does not keep a file that names another workflow from being accepted. [frozen: 016, B39, the paragraph after the steps]

### The answer

- RL12. The time of the command is one value of `clock.now()`, and it is the `accepted_at` of every version that the reload accepts, in every space of the command. The caller is `Actor::User` with the name that the seed has for the user id. [frozen: 154, G7; 013, B1] A reload that is admitted reads the clock exactly once, whatever it finds, and a call that is answered with an error does not read it. [shown]
- RL13. A file of step 3 (c) whose workflow has the version 4294967295, as its accepted version or as the last version before it was removed, is rejected with one finding, with the layer `environment`, no `step` and the third text of 5.4, and nothing changes. [shown] (Text of 030: this is 016, B39, step 3 (c) from the merge of 030: the file is rejected with exactly one finding of the layer `environment` without a `step`, after the rest of layer 2 found nothing. The wording of the message stays the stub’s, and no acceptance test of this task holds the statement.)
- RL14. The entries of one space, by 016, B40:
  - a file that step 3 (c) accepted: `accepted`, with its path, its workflow, the new version and no finding;
  - a file that step 3 (a) or step 3 (b) left without findings: no entry;
  - a file that step 2 or the rest of layer 2 rejected: `rejected`, with its path, the workflow that it names, and the findings. `version` is the accepted version of that workflow after the reload, and absent when the workflow does not exist then;
  - a file that failed layer 1, and an unreadable path: `rejected`, with its path and the findings. `workflow` is the workflow whose record, after the reload, has the path of the entry as `source_file`; it is absent when no record has, and when more than one has. `version` is the accepted version of that workflow, and absent with it;
  - a workflow that step 4 removed: `removed`, with the `source_file` of its record as `file`, its name, the version that it had and no finding.

  A file and an unreadable path have at most one entry of their own, and an unreadable path has exactly one. The answer is `DaemonReloadResponse::new` of the entries of every space of RL3, where the stub gives the entries of the files and the paths before the `removed` entries, and those in the order of their workflows. So the answer is ordered by the space and then by the text of `file`, and of entries with one space and one `file` the entry of the file stands first, then the `removed` entries in the order of their workflows. [frozen: 016, B40 and M4]
- RL15. A reload changes nothing but the records and the accepted copies of the workflows of its spaces, by RL8 and RL9. It never changes a folder, a paused state, a run, a space, or anything of a space that is not one of RL3. [frozen: 016, B38; 151, the note for 155 for the runs] A removed workflow keeps its paused state, and its last version is kept, so that the name counts on when it returns. [shown: 111, D8 and D9]
- RL16. A second reload, with no `set_folder` and no other command that changed a record in between, accepts nothing, removes nothing, changes no record, whoever calls it and at whatever time, and answers with exactly the `rejected` entries of the first: the same entries with the same members in the same order. An answer without a `rejected` entry means that the folders of its spaces were stated as readable, without an unreadable path, and that after it the folders and the workflows of those spaces agree one to one: every file is the accepted copy of the workflow that it names, the record of that workflow has the path of the file as `source_file` and its root as `source_root`, and no other workflow exists in those spaces. [frozen: 016, B41]
- RL17. The code of the reload reads nothing but the state and the clock, starts nothing, and calls `check_bytes` through the one place that calls it today. For a file that names a time zone other than `UTC`, that call reads the time zone database of the system, as 156, GE6 says for a check. [frozen: 154, M-rules; 156, GE6]

## 7. What the stub keeps of each rule, and what it cannot

| Rule | What the stub does with it |
| --- | --- |
| 016, B38: the spaces of the command, and nothing for an API-managed space | Kept (RL3) |
| B38: “which files of that folder these are is decided by 131 and 222” | Not modelled: a file is what the seed states, with any name, directly in `pero/` (A1). Which files a daemon reads is 134’s and 222’s |
| B38: a file names a workflow when it passes layer 1 | Kept, with the code of the daemon (RL6) |
| B38: an unreadable path; “cannot read a space” | Stated by the seed (D4). Which real conditions make one is 134’s and 222’s, and the stub models none: no link, no folder, no permission |
| B38: the folder of the space may be `/` | Not modelled (A2) |
| B38: “it does not read the configuration again” | Holds by construction: the spaces, the levels and the environment of a stub are fixed by its seed |
| B39, the head: “never on the order in which the files are read” | Kept as far as a seed has an order: a folder is a value without one (FO4), and the acceptance cases build it in both orders. The stub cannot show the order in which a real folder is listed: 222 |
| B39, steps 1, 2 and 4, and the paragraph after the steps | Kept (RL6, RL7, RL9, RL11) |
| B39, step 3: “the rest of layer 2 … run with the root of the file as the source root” | Kept as far as the model of 156 goes: the names of the space, and working directories as texts. A root is passed and it is the root of the file; an acceptance case sees that in a file whose working directory starts with `./` and which is accepted (it is a finding without a root). The stub has no folder that exists under one root and not under another, so no case of the stub shows that the root of the *file*, and not the root of the record, decides. “Fails layer 2 under a root” is arranged by a name that the space lacks. 222 owes that part |
| B39, step 3 (c): the next version number | Kept. A number without a successor: shown (RL13) |
| B40 | Kept (RL14) |
| B41: the effect is recorded before the answer | Kept: one step (154, G6) |
| B41: the second reload, and what an answer without `rejected` means | Kept (RL16) |
| 016, B25: a reload never starts a probe | Kept (RL10) |
| 016, B32 through step 4: the runs of a removed workflow stay | Kept: nothing ties a run to a record (151, D4). Unit case |
| 111, D8 and D9: the count goes on and the paused state stays | Followed, *shown* (RL15) |
| The concept, “How the daemon learns about changes”: the periodic check of file dates | Not modelled: the stub reloads on the command only |
| The concept, “Workflow version”: a version that fails the check is never accepted, and the daemon keeps the last valid one | Kept (RL11) |
| The concept: the audit record of who changed a workflow | Kept: `accepted_by` is the caller (RL12) |

## 8. The unit tests of `pero-api`

- UT1. The unit cases that name the served and the unserved commands (151, RU1; 158, LU1) are rewritten for one command more: the lists of `crates/pero-api/src/tests/stub.rs` lose and gain `daemon_reload`, with the body `{}`, which an administrator of the seed of those tests is answered 200 for (RL4). With 159 not merged the lists hold four and fifteen commands; the task that is merged later updates its branch first.
- UT2. The search of the source, `the_source_of_the_stub_names_nothing_that_reads_beyond_its_state_and_its_clock`, changes in two places and in no other:
  1. Its list of files gets every source file that this task adds, so that it is again every `.rs` file of `crates/pero-api/src/stub/`.
  2. The two counts of the clock, `.now()` and `clock.now()`, become 3: the pause of 154, the apply of 156 and the reload, which reads the clock in one place (RL12). The comment above them names the three.

  What must still hold without a change, and what the developer watches for: `check_bytes(` is counted once, in `check.rs`, so the reload does not call it a second time (RL17); `pero_workflow::parse(` and `parse(` stay at two, so the code of the reload calls no `parse`; the number of `.await` is not written anywhere, it follows from the list of UT1: the reload has the one `self.admit(caller, &request).await?`, written in those words, and no other `await`; and no line of code holds one of the words of the list, also not inside a longer word or in a comment at the end of the line: `spawn`, `tokio`, `File::` (so no path that starts at a type whose name ends in `File`, such as an associated function of `ReloadedFile`), `Zone`, `validate(`, `Instant`, `std::fs` and the others. A comment line of its own is not searched.
- UT3. `std::mem::size_of::<SeedError>()` stays below 128; the unit case of 151 (its case 59) holds it and is not changed. The type keeps its 112 bytes (D17).
- UT4. The unit case of the messages of `SeedError` (151, RU4) is extended by the seven variants: the text of each, as 5.3 has it, and that `source()` is absent.
- UT5. The unit tests that this task adds stand in a new file, `crates/pero-api/src/tests/stub_reload.rs`, with one `mod` line in `crates/pero-api/src/tests.rs`. They wait for nothing: they call `Handle::handle` or `Commands::dispatch`, poll the future once and use no socket (151, RU2).
- UT6. The doc comment of the module says that fifteen commands are served, names `daemon_reload` among them and the module that holds it, and says of the reload what it says of the check: which part is the code of the daemon and which is a model over the seed.

## 9. Dependencies

None is added. `pero-api` has `pero-access`, `pero-contracts`, `pero-workflow` and `thiserror` already, and the reload needs nothing else: the contract types, `admit` and `check_bytes`. `crates/pero-api/Cargo.toml`, the root `Cargo.toml` and `Cargo.lock` do not change. `pero-config` is not added: the stub reads no folder, and the fault texts of 134 are not borrowed. The acceptance crate has `pero-workflow` among its dependencies already, for `check_bytes` in a test; its manifest does not change.

Nothing of this reaches the binary: no file of the crate `pero` names the stub (154, M2).

## 10. Files this task may touch

The developer:

- `crates/pero-api/src/stub/mod.rs`: `SPACES_ROOT`, what `Seed` keeps of a folder, `Seed::folder` and `Seed::folder_seed`, the seven variants, the checks of SC2 after the eight steps, `Stub::set_folder`, the list of `not_served!`, the `mod` and `pub use` lines, and the doc comment of the module.
- `crates/pero-api/src/stub/check.rs`: only what the reload needs to run the two layers on the bytes of a file through the one call of `check_bytes`.
- `crates/pero-api/src/stub/change.rs`: only if the function that makes a record follow its file is shared with the apply.
- New files under `crates/pero-api/src/stub/`, for example `folder.rs` for `FolderSeed` and its checks and `reload.rs` for the command.
- `crates/pero-api/src/lib.rs`: the doc comment of the crate only, where it speaks of the stub.
- `crates/pero-api/src/tests/stub.rs`: UT1, UT2 and UT4, and nothing else.
- `crates/pero-api/src/tests/stub_reload.rs` (new), and its `mod` line in `crates/pero-api/src/tests.rs`.
- `tasks/155-api-stub-reload/notes.md`.

The acceptance test author:

- `tests/acceptance/tests/api_stub_reload/` (new): one test target, `api_stub_reload`, with a `main.rs` that lists its modules and with helpers and values of its own. No file of it is taken from another target by a `#[path]`. Cargo finds it by its folder, so no manifest changes.
- `tasks/155-api-stub-reload/notes.md`.

Not touched: `crates/pero-api/Cargo.toml`, `crates/pero-api/src/server/`, `client.rs` and `cli.rs`; `crates/pero-api/src/stub/list.rs`, `log.rs` and `runs.rs`; `crates/pero-api/src/tests/server.rs`, `socket.rs`, `limits.rs`, `stub_runs.rs` and `stub_log.rs`, and every helper of `tests.rs`; every file of every other crate; `Cargo.toml` and `Cargo.lock`; `tests/acceptance/src/` and `tests/acceptance/Cargo.toml`; and the frozen tests of every other task.

What changes in merged specifications and frozen tests: no text of either. Two statements are read with this task from its merge on: 154, N1 and N2 no longer hold for `daemon_reload`, as 154, N3 and 5.6 arrange; and the eight steps of the seed check are followed by the checks of SC2, as 154, 5.6 allows (“a check that it adds comes after”).

No frozen line must change. How that was checked, at main 1249a80:

- `grep -rnE "daemon_reload|DaemonReload|ReloadedFile|ReloadOutcome|FolderSeed|set_folder|folder_seed|\.folder\(|cannot_be_read|\.unreadable\(" tests/acceptance/tests/api_stub tests/acceptance/tests/api_stub_apply tests/acceptance/tests/api_stub_runs tests/acceptance/tests/api_stub_log tests/acceptance/tests/dashboard_ui tests/acceptance/src` finds one line, `dashboard_ui/forward.rs:31`: the name `daemon_reload` in the list of the commands that `pero ui` does not forward. No frozen line calls the reload of the stub, expects its `unavailable`, or has a name that this task adds.
- The files under `tests/acceptance` that name the stub are those of the four stub targets and `dashboard_ui/forward.rs`, whose case 30 serves a stub and asks for `daemon_status`, `workflow_list` and `run_list`.
- Every frozen test that expects a refused seed names its variant and has an arm for any other; `grep -rhoE "SeedError::[A-Za-z]+" tests/acceptance/tests` names the ten variants of today only. Seven more break none, as the variants of 151 and 158 broke none.
- No frozen seed calls `folder`, so its seed is checked by the eight steps alone (SC1, SC4), and the fourteen other commands answer it as before (FO7).
- The size of `SeedError` stays 112 bytes (D17), so `clippy::result_large_err` names no line of an earlier task.

## 11. Split

None. The estimate: about 500 lines of product code (the folder with its checks, and the command), 400 lines of unit tests, and 1 900 lines of acceptance tests, of which the table of the 57 reloads is about 600 and the helpers, written again as in every stub target, about 500. That is the size of 156 and below that of 151 and 158, each of which was reviewed as one pull request. The 48 owed cases are rows of one table that one runner reads, not 48 tests written by hand.

The parts do not stand alone. The line where a split could be drawn runs between the cases of 016 (readable folders) and those of 023 (the two marks). The first part would then implement step 4 of B39 without its second condition as 023 words it, and a seed without the marks, and the second part would change both: two reviews of the same hundred lines. If a reviewer still wants it, that is the line: `155` with the rows 1 to 32 and 54 to 57 of the table, and a task after it with the two marks and the rows 33 to 53.

## 12. Notes for other tasks

The main session passes these on.

- **The main session.** No split. One contracts task is proposed, below; nothing of this task waits for it. 159, 163 and this task change `stub/mod.rs` (the list of `not_served!`) and `tests/stub.rs` (the lists of UT1): whichever is merged later updates its branch first. The acceptance tests of this task cannot compile before development, because `FolderSeed` does not exist; the acceptance test author works as in 156 and 158, against a stand-in under `target/`.
- **A proposed contracts task**, with an id of the contracts range, for example `030-contracts-reload-open-points`. It changes sentences of 016, section 7 and adds kind B cases; no type changes. Depends on nothing; 222 should be designed after it. Its points:
  1. *A record without a `source_file` in a reload.* 016, B38 says that the rules do not cover a space whose management mode changed, and 131 (its note for 221 and 222) says that the first reload after a change treats such a record “as a record whose file is none of the files of this reload”, so it is removed when no file names it. `ReloadedFile::file` is required, and B40 says that the `file` of a `removed` entry is the file of the record and that every `file` is an absolute path. No entry that the contract allows exists for that removal. The stub refuses the state (D8).
  2. *The three points of 023, design review 1, finding 1 (P3)*: the text form of an unreadable path; “a path below the folder” when the folder is `/`; and that no unreadable path lies at or below another. The stub took the answers of that finding as its seed rules (SC2, 2, 3 and 6; A2, A3).
  3. *A file whose workflow has no next version number* (016, B39, step 3 (c) with B31): what the reload answers. The stub rejects the file (RL13); 163 says that the apply of 221 answers `internal`.
  4. *Two kind B cases that 023, design review 1, finding 4 found missing*: the reload after case 215 with the folder readable again, and case 221 leaves out case 220. They are rows 52 and 51 with case 60 of this task; as kind B cases 222 would owe them too.
  5. *The order of a text and a longer text that starts with it in `DaemonReloadResponse::new`* (`team` before `team-eu`; `S/portal` before `S/portal-eu/…`): no frozen test of `pero-contracts` holds it (023, the acceptance step, P3). Rows 29, 42, 51 and 53 of this task hold it through the stub; a test of the function itself belongs to the contracts crate.
- **222.** You owe the same 48 kind B cases as tests of the daemon, and four things that the stub cannot show (section 7): that the *root of the file* decides the rest of layer 2; the order in which a real folder is read; which real conditions make an unreadable path or a space that cannot be read, with messages that hold the path; and which files of a `pero/` folder are workflow files. `test-cases.md` has the owed cases as the rows 1 to 51 of one table and as its cases 58 and 59, with texts that pass and fail layer 1 today; rows 52 to 57 are cases that the kind B list does not have. Two choices of the stub are yours to confirm or change, both *shown* here: a file whose workflow has no next version is rejected (RL13), and a record without a `source_file` is a state that the stub refuses (D8).
- **152, 153, 161.** How to reach each answer of `daemon_reload` on the stub:
  - Seed a folder-managed space with the caller as a member, the records with `through` `reload`, an absolute `source_file` and its root, and `Seed::folder(space, FolderSeed::new(folder)…)`. Change the folder between two commands with `Stub::set_folder` on a clone of the served stub.
  - `accepted`: a file with new bytes, or with a new name. `removed`: leave the file of a record out. `rejected`: a text that is no workflow (layer 1); a `vars` entry, a secret or a pool that the space lacks (layer 2); two files with one `name`; `unreadable(path, [message])`; `cannot_be_read([message])`.
  - A folder-managed space without a stated folder answers one `rejected` entry for the space every time, and nothing changes; an API-managed space answers nothing.
  - A daemon can have a root that is the folder of the space or a folder directly in it (134); seed those.

  What your acceptance cases may not rest on is F2 of this specification: no literal of 5.3 or 5.4, no message of a finding of layer 2, the path and the message of the entry of a folder that is not stated, and nothing about a version without a successor or about a workflow that returns after a removal. Take a message from the answer of the stub.
- **159.** Nothing of this task implements or freezes a rule of yours. A workflow that a reload removed is `not_found` for `run_start`, like one that a delete removed.
- **163.** The reload uses `State::check`, `State::put` and `State::remove` of 156. If you change what an apply answers for a version without a successor, RL13 and its text (5.4) are the reload’s counterpart; both are *shown*.
- **134, 131.** Nothing is asked. The stub borrows no text and no layout of yours: a path of a seed is a text.
- **The contracts owner.** The proposed task above. Nothing else is asked.

## 13. Assumptions

Recorded in `docs/open-questions.md`, section `155-api-stub-reload`, with the same numbers. A4 is marked there for the person, with the proposed contracts task.

- A1. A workflow file of the stub lies directly in the `pero` folder of its source: its path is `<root>/pero/<name>`, and the root is read from the path. A root may be the folder of the space or lie at any depth below it.
- A2. The folder of a space of the stub is never `/`.
- A3. A seed has no path at or below an unreadable path: a file there, and a second unreadable path there, are refused.
- A4. A record of a space whose folder the seed states has an absolute `source_file`; a seed without one is refused, because the contract has no entry for the removal of such a workflow. (Text of 030: the contract has that entry from the merge of 030; the refusal stays until `165-api-stub-reload-no-file`.)
- A5. A folder-managed space whose folder the seed does not state is answered as a space that the reload cannot read.
- A6. A file whose workflow has no next version number is rejected, with one finding.
- A7. The acceptance tests are a new target, called in the test process; the three more actions of the kind B cases 202 and 221 are run over the rows of one table.
- A8. “The same files read in the opposite order” of the kind B cases 202 and 221 is, on the stub, the folder built by the calls of `file` and `unreadable` in the opposite order.
- A9. A removal by the reload keeps the paused state of the workflow and its last version number, and its runs.
