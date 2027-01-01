# 154-api-stub: specification

Design iteration 1. Board line: “the stub engine of `pero-api` for the workflow and the daemon commands except `daemon_reload`: an in-memory `Backend` with a seed that a test sets, which keeps the rules B1 to B3, B21 to B37, B42 and B43 of 013 and 016 as far as a stub can; one test for every cell of the two command tables of 016”. Part: API, CLI, MCP, crate `pero-api`. Depends on 150 and 016, both merged. The design also uses 140 and 100 (decisions D2 and D3), which are merged too, so nothing waits.

The design splits the board line (section 11). This task is the frame of the stub engine and eight of its commands. The check, the apply and the delete become a task of their own, 156.

Names used below. *The stub* is the stub engine: the module `pero_api::stub`. *The seed* is the value that a test builds and gives to the stub. *The skeleton backend* is the private `Backend` of the crate `pero` (`crates/pero/src/backend.rs`), which 020 built and 300 removes; it is another thing than the stub, and this task does not touch it. “016, B33” is rule B33 of the specification of 016; “013, B2” likewise; “131, Q9” is statement Q9 of 131. A statement without a task number is one of this specification.

## 1. Scope

In scope:

- The frame: the seed with its functions, the check of a seed, the stub as a value that implements `Backend`, the way of a caller through authentication and authorization, and how a test reads back what a command changed.
- Eight commands, in every cell of the two command tables of 016, section 7: `workflow_list`, `workflow_show`, `workflow_schema`, `workflow_pause`, `workflow_resume`, `daemon_status`, `secret_names` and `space_vars`.
- The answer of the eleven commands that the stub does not serve yet.
- The rules 013, B1 to B3, B5 and B6, and 016, B21 to B23, B33, B35 to B37, B42 and B43, as far as a stub can keep them (section 7 says how far).
- Two repairs of the unit tests of `pero-api` that the code review of 150 passed on: a bound on every wait, and the test that never ends for the user id 0 (section 8).

Out of scope, each with its owner:

- `workflow_check`, `workflow_apply` and `workflow_delete` of the stub, with 016, B24 to B32: 156 (section 11).
- `daemon_reload` of the stub, with 016, B38 to B41: 155.
- The seven run commands of the stub: 151.
- The CLI, `pero mcp` and the dashboard, which are built against the stub: 152, 153, 160 and 161.
- A stub daemon as a process: nobody. The stub is a library value (150, assumption A1).
- The real backend, and removing the skeleton backend: 300.
- Groups of the system, the owner of the daemon and the user database: 140 has them, and the stub does not model them (assumption A3).

## 2. What exists and what this task does with it

- `pero_contracts::api` defines the nineteen commands, `Handle<C>`, `Backend`, the views and their constructors. The stub uses these types and adds none of its own to an answer.
- `pero_api::server` has `Commands<B: Backend>`, `Dispatch`, `answer` and `workflow_schema_response()`. The stub is a `Backend`, so `Commands::new(stub)` is a `Dispatch`, and the harness serves it with `pero_acceptance::Served`. Nothing of the server changes.
- `pero_access` has `admit`, `Authenticator`, `AccessMap`, `Identity` and the conversion of a refusal into an `ApiError`. The stub goes through them (decision D2).
- `pero_workflow::parse` reads a workflow file. The stub reads the files of a seed with it (decision D3).
- The skeleton backend answers `run_start` and `workflow_schema` inside `pero daemon`. It stays as it is.

## 3. Decisions

- **D1. The stub is a plain public module of `pero-api`, always compiled.** Not a module behind a cargo feature, and not a part of the acceptance harness. Reasons: 150 recorded it so (its assumption A1 and its note for 154 in section 12); the workspace already ships its test doubles as plain public items (`pero_contracts::ManualClock`, `pero_access::LocalUsers::with_lookup`); a unit test inside `pero-api`, which 152 and 153 will write for the client commands, cannot use code of the harness; and code of the harness is not reviewed as product code. A cargo feature would be the first of the workspace, and it would not keep the stub out of the binary that the tests build, because Cargo unifies features over one build of the workspace. What keeps the stub out of a binary is that the crate `pero` never names it: the linker then drops it. Measured with a stand-in (`notes.md`): a binary that links a library with this module and names nothing of it holds no symbol of the module, of `pero_access` or of `pero_workflow`, in a debug build and in a release build. CLAUDE.md, “Lightness budget” and “One binary”; the concept, “Build plan for the first version” (“first against a stub engine”, “replacing the stubs”). Assumption A1.
- **D2. Callers pass `pero_access::admit`.** The stub builds an `AccessMap` from the seed and is an `Authenticator` over the user ids of the seed. So 013, B1 to B3 and 016, B21 are kept by the code of the daemon, with its error kinds and its texts, and the stub writes none of the three messages a second time. Reasons: CLAUDE.md, “Identity and permission checks go through the authentication and authorization interfaces”; 140, section 8, the row for 151 and 154. Assumption A2 for the new dependency.
- **D3. A file of the seed is read with `pero_workflow::parse`.** The definition in a summary and in a detail is then what reading the text gives, as 016, B23 says, and a test cannot seed a definition that disagrees with its text. Assumption A2 for the new dependency.
- **D4. The seed is a value with private fields and one function for every kind of entry.** A test never writes a literal of it, so a task that adds a field breaks no test. The board note for 154.
- **D5. A seed is checked once, when the stub is created, and a seed that cannot be is refused with a typed error.** The functions of the seed only record and never fail, so a chain of them reads as a list. CLAUDE.md, “Errors” (no panic outside tests, typed errors). Assumption A6.
- **D6. The state is behind a lock, and a test reads it back as a seed.** `Served` runs a dispatch on a thread of its own (150, section 5.5), and the test asks on its own thread what a command changed, so the stub is `Send + Sync` although the daemon runs on one thread. `snapshot()` returns the state in the form in which it was given, so “nothing changed” is one comparison. Assumption A12.
- **D7. A command that the stub does not serve is answered `unavailable`.** The contract has no error kind for “not implemented”. `unknown_command` would be false, because the command is in the table, and a client reads it as a daemon of another build (016, the note for 152); `internal` would report a fault. The skeleton backend answers its unserved commands the same way (150, assumption A15). Assumption A4.
- **D8. Eight commands stay in this task, three go to 156.** CLAUDE.md, “A task fits one pull request that a reviewer can read in one session”. Section 11 has the numbers and the line between the parts. Assumption A5.
- **D9. Inheritance is the order of the concept, one level deep.** Variables and pools: the daemon, then the parent, then the space, the nearer one first. Secrets: the parent and the space. The time zone: the space, then the parent, then `UTC`. The default for schedules: the space alone. The concept, “Space inheritance”; 131, D12 to D14 and Q6 to Q9; 132; 016, B37, B42 and B43. Assumption A7.
- **D10. The time of a command is the time of the clock that the stub was given, and the name in a record is the name of the identity.** CLAUDE.md, “Clock”; 016, B33; 013, B1.
- **D11. The acceptance tests call the stub in the test process, through `Commands::dispatch`, and four of them go through the socket.** A level needs several callers, and over a socket every caller is the user that runs the test; the transport itself is frozen by `api_server`. `test-cases.md` has the details. Assumption A14.
- **D12. Every wait of a unit test of `pero-api` is bounded by a count of passes.** 150, code review 1, findings 4 and 5; CLAUDE.md, “Tests and time”. Section 8. Assumption A13.
- **D13. The text of `not_found` for a workflow is the one of the skeleton backend** (020, section 5, the table of messages). No contract fixes that text; one text for both keeps a client test from depending on which of the two answers. Assumption A9.

## 4. The cells of the two command tables

016, section 7 has two tables: eight workflow commands and four daemon commands, each with the cells “Effect and answer”, `not_found`, `invalid` and `conflict`. This task owns eight of the twelve rows, 32 cells. The statements of section 6 that give each cell:

| Command | Effect and answer | `not_found` | `invalid` | `conflict` |
| --- | --- | --- | --- | --- |
| `workflow_list` | W1, W2 | none: W3 | none: W10 | none: W10 |
| `workflow_show` | W4 | W5 | none: W10 | none: W10 |
| `workflow_schema` | W6 | none: W6 | none: W6 | none: W6 |
| `workflow_pause` | W7, W9 | W5 | none: W8 | none: W7, W8 |
| `workflow_resume` | W7, W9 | W5 | none: W8 | none: W7, W8 |
| `daemon_status` | Q1 to Q6 | none: Q9 | none: Q9 | none: Q9 |
| `secret_names` | Q7 | none: Q9 | none: Q9 | none: Q9 |
| `space_vars` | Q8 | none: Q9 | none: Q9 | none: Q9 |

A cell that says “none” is a statement too: the command never answers with that code, whatever the seed holds. The rows of `workflow_check`, `workflow_apply` and `workflow_delete` are owed by 156, and the row of `daemon_reload` by 155.

## 5. Interface

Everything below is in the module `pero_api::stub`. A name without a path is from `pero_contracts`, `pero_contracts::api`, `pero_contracts::state` or `pero_contracts::workflow`.

### 5.1 Constants

```rust
/// The version text of a seed that sets none: the version of this build of `pero-api`.
pub const DEFAULT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The global load of a seed that sets none.
pub const DEFAULT_STEPS: StepLoad = StepLoad { limit: 8, running: 0, waiting: 0 };

/// The time zone of a space that has none and inherits none.
pub const DEFAULT_TIMEZONE: &str = "UTC";
```

### 5.2 The seed

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seed { /* private */ }

impl Default for Seed { /* Seed::new() */ }

impl Seed {
    pub fn new() -> Seed;

    // The daemon.
    #[must_use] pub fn version(self, version: impl Into<String>) -> Seed;
    #[must_use] pub fn steps(self, load: StepLoad) -> Seed;
    #[must_use] pub fn daemon_var(self, name: VarName, value: impl Into<String>) -> Seed;
    #[must_use] pub fn daemon_pool(self, name: PoolName, load: StepLoad) -> Seed;

    // Who calls.
    #[must_use] pub fn user(self, uid: u32, name: impl Into<String>) -> Seed;
    #[must_use] pub fn administrator(self, name: impl Into<String>) -> Seed;

    // The spaces.
    #[must_use] pub fn space(self, space: &SpaceName, managed_by: ManagedBy) -> Seed;
    #[must_use] pub fn parent(self, space: &SpaceName, parent: &SpaceName) -> Seed;
    #[must_use] pub fn timezone(self, space: &SpaceName, zone: impl Into<String>) -> Seed;
    #[must_use] pub fn schedules_on(self, space: &SpaceName, on: bool) -> Seed;
    #[must_use] pub fn grant(self, space: &SpaceName, name: impl Into<String>, level: AccessLevel) -> Seed;
    #[must_use] pub fn var(self, space: &SpaceName, name: VarName, value: impl Into<String>) -> Seed;
    #[must_use] pub fn secret(self, space: &SpaceName, name: SecretName) -> Seed;
    #[must_use] pub fn pool(self, space: &SpaceName, name: PoolName, load: StepLoad) -> Seed;

    // The workflows.
    #[must_use] pub fn workflow(self, record: AcceptedWorkflow, yaml: impl Into<String>) -> Seed;
    #[must_use] pub fn paused(self, state: PausedState) -> Seed;

    // Reading a seed, which is how a test reads the state of a stub (5.4).
    pub fn accepted_workflow(&self, space: &SpaceName, workflow: &WorkflowName) -> Option<&AcceptedWorkflow>;
    pub fn workflow_yaml(&self, space: &SpaceName, workflow: &WorkflowName) -> Option<&str>;
    pub fn paused_state(&self, space: &SpaceName, workflow: &WorkflowName) -> Option<&PausedState>;
}
```

What each function sets, and its key. A later call with the same key takes the place of the earlier one (S2):

| Function | Sets | Key |
| --- | --- | --- |
| `version` | The text that `daemon_status` gives as `version` | one value |
| `steps` | The global load that `daemon_status` gives as `steps` | one value |
| `daemon_var` | A variable set for all spaces | the name |
| `daemon_pool` | A pool of the daemon, with its load: the pool of that name for every space that has no nearer one | the name |
| `user` | The name of the user with this user id | the user id |
| `administrator` | That the user of this name is an administrator | the name (a set) |
| `space` | That the space exists, and its management mode | the space |
| `parent` | The parent of the space | the space |
| `timezone` | The own time zone of the space; the text is not checked | the space |
| `schedules_on` | The default for schedules of the space; `true` when never set | the space |
| `grant` | The level of the user of this name in the space | the space and the name |
| `var` | An own variable of the space | the space and the name |
| `secret` | That the space has an own secret of this name | the space and the name (a set) |
| `pool` | An own pool of the space, with its load | the space and the name |
| `workflow` | The record of an accepted workflow and the text of its accepted copy | `record.space` and `record.workflow` |
| `paused` | The paused state of a workflow | `state.space` and `state.workflow` |

A value is given in its base type; a test that has a text turns it into the type (`SpaceName::new`, `VarName::new`, …). A record and a paused state are the state documents of 012: a test reads them from their JSON text or builds them, as it likes.

### 5.3 The check of a seed

```rust
#[derive(Debug, thiserror::Error)]
pub enum SeedError {
    #[error("the seed names the space {space} and does not define it")]
    NoSpace { space: SpaceName },

    #[error("the space {space} is seeded as its own parent")]
    OwnParent { space: SpaceName },

    #[error("the parent {parent} of the space {space} has a parent itself")]
    ParentHasParent { space: SpaceName, parent: SpaceName },

    #[error("the administrators and the grants of the seed are refused")]
    Access { #[source] source: pero_access::AccessMapError },

    #[error("the file seeded for the workflow {workflow} of the space {space} does not read")]
    Workflow { space: SpaceName, workflow: WorkflowName, #[source] source: pero_workflow::ParseError },

    #[error("the record seeded for the workflow {workflow} of the space {space} has the hash {recorded}, and its file has the hash {found}")]
    Hash { space: SpaceName, workflow: WorkflowName, recorded: ContentHash, found: ContentHash },

    #[error("the record seeded for the workflow {workflow} of the space {space} has a file that names the workflow {found}")]
    Name { space: SpaceName, workflow: WorkflowName, found: WorkflowName },
}
```

The text after `#[error]` is the exact message. A later task may add variants; a test names the variant that it expects and treats every other as a failure.

### 5.4 The stub

```rust
#[derive(Clone)]
pub struct Stub { /* private */ }

impl Stub {
    /// Checks the seed (S6) and gives a stub whose state is the seed.
    pub fn new(seed: Seed, clock: SharedClock) -> Result<Stub, SeedError>;

    /// The state now, as a seed: what was given to `new`, with what the commands
    /// have changed since.
    pub fn snapshot(&self) -> Seed;
}

impl std::fmt::Debug for Stub { /* prints the name of the type and nothing of the state */ }

impl Handle<C> for Stub { /* for each of the nineteen request types of `COMMANDS` */ }
```

`Stub` is `Clone + Send + Sync + 'static`, and through the nineteen implementations it is a `Backend`. `Seed` is `Clone + Debug + PartialEq + Eq + Default + Send + Sync + 'static`. `SeedError` is `std::error::Error + Send + Sync + 'static`.

How a test uses it:

```rust
let clock = ManualClock::new(start);
let stub = Stub::new(seed, Arc::new(clock.clone()))?;
// In the test process, with any caller:
let (status, body) = Commands::new(stub.clone()).dispatch(info, &Caller::Local { uid }, request).await;
// Or on a socket, where the caller is the user of the test:
let served = Served::start(socket, access, clock.clone(), limits, { let stub = stub.clone(); move || Commands::new(stub) });
// What a command changed:
let now = stub.snapshot();
```

### 5.5 Messages

The stub writes two messages of its own. `<…>` is the value, written with its `Display`.

| Answer | Message |
| --- | --- |
| `not_found`, a workflow | `the workflow <workflow> has no accepted version in the space <space>` |
| `unavailable`, a command that is not served | `the stub engine does not serve the command <name>` |

Every other error of the stub is `ApiError::from` of the `pero_access::AccessError` that `admit` returned. 140 fixes those texts:

| Answer | Message |
| --- | --- |
| `unauthenticated` | `no user has the user id <uid>` |
| `not_found`, a space | `no space <space> is visible to the caller` |
| `forbidden` | `<command> needs the level <needed> in the space <space>, and the caller has the level <level>` |

### 5.6 What a later task may add

A later task builds on this one without changing a frozen test of it when it keeps to these:

- It may add functions to `Seed` and private fields behind them, readers of `Seed`, variants of `SeedError` and functions of `Stub`. A seed that never calls a new function behaves as before, and `Seed::new()` stays the seed of S1.
- It replaces the answer of N1 for the commands that it serves. No acceptance test of this task fixes N1 (the cases are unit tests of the developer, kind U).
- It does not change what the eight commands of this task answer for a seed that uses only the functions of 5.2, and it keeps V3: `snapshot()` equals the seed as long as no command has changed the state.
- A check that it adds to S6 comes after the seven of this task and refuses none of the seeds that S7 names.

## 6. Behaviour

### The module

- M1. The stub is the module `pero_api::stub`, declared in `crates/pero-api/src/lib.rs` as `pub mod stub;` with no `cfg` attribute. `crates/pero-api/Cargo.toml` has no `[features]` table.
- M2. Nothing outside the module and outside test code names it: not `pero_api::server`, `pero_api::client` or `pero_api::cli`, and no file of the crate `pero`. So the binary `pero` holds no code of the stub.
- M3. The stub starts no task, no thread and no process, reads and writes no file, reads no environment variable, and takes the time only from the clock that `Stub::new` was given.

### The seed

- S1. `Seed::new()` has the version `DEFAULT_VERSION`, the global load `DEFAULT_STEPS`, and nothing else: no user, no administrator, no space, no variable, no pool, no workflow, no paused state. `Seed::default()` equals it.
- S2. A function of 5.2 returns the seed with the one value set, and a later call with the same key takes the place of the earlier one. `space` for a space that the seed already has sets its management mode and leaves its other values. `administrator` and `secret` add to a set, so a second call with the same key changes nothing.
- S3. The order of the calls does not matter: two seeds that got the same last value for every key are equal. A function may name a space before `space` defines it.
- S4. Two seeds are equal (`==`) exactly when they hold the same value for every key. A `schedules_on` that was never set is `true`, so setting it to `true` changes nothing. A time zone that was never set is no value, so `timezone(space, "UTC")` gives another seed than no call.
- S5. `accepted_workflow`, `workflow_yaml` and `paused_state` return what `workflow` and `paused` set for that space and that workflow, and `None` when nothing is set. They compare nothing else: `paused_state` also returns the state of a workflow that has no record.
- S6. `Stub::new` checks the seed in this order and returns the first failure:
  1. Every space that the seed names is defined by `space`. A seed names a space as the first argument of `parent`, `timezone`, `schedules_on`, `grant`, `var`, `secret` and `pool`, as the second argument of `parent`, as `record.space` of `workflow` and as `state.space` of `paused`. Otherwise `SeedError::NoSpace` with the least such name, in the order of `SpaceName`.
  2. No space is its own parent. Otherwise `OwnParent` with the least such space.
  3. No parent has a parent. Otherwise `ParentHasParent` with the least space whose parent has one, and that parent. Two spaces that name each other are a case of this.
  4. `pero_access::AccessMap::new` accepts the administrators, as `Subject::user` of each name, and for every space its grants, as `Subject::user` of each name with its level. Otherwise `Access` with the error of the map as its source: a grant of the level `administrator`, an administrator with an empty name, a grant to an empty name.
  5. For every workflow, in the order of its space and then its name, these three, one after the other: `pero_workflow::parse` reads the text, otherwise `Workflow` with the error of the parse as its source; `ContentHash::of` of the bytes of the text equals `record.hash`, otherwise `Hash` with the hash of the record as `recorded` and the hash of the text as `found`; and the `name` of the file equals `record.workflow`, otherwise `Name` with the name of the file as `found`.
- S7. This task checks nothing else. In particular `Stub::new` accepts a time zone that does not exist, a grant and an administrator whose name no `user` call has, several user ids with one name, a space named `system` with any setting, and a paused state for a workflow that has no record (assumption A10). A later task keeps accepting these.

### The stub as a value

- V1. `Stub`, `Seed` and `SeedError` have the bounds of 5.4.
- V2. The clones of a stub share one state: what a command changed through one clone is what `snapshot()` of every clone returns.
- V3. Right after `Stub::new(seed, clock)` has returned `Ok(stub)`, `stub.snapshot() == seed`. After that, `snapshot()` differs from the seed only by what W7 records.
- V4. `Stub::new(stub.snapshot(), clock)` is `Ok`, and the new stub answers every request as `stub` does at that moment.

### Every command

- G1. `Stub` implements `Handle<C>` for the nineteen request types of `COMMANDS`, so `Commands::new(stub)` is a `Dispatch`.
- G2. The checks of a served command come in the order of 013, B5: the caller (X1), then the space (X3), then the level (X3), then what the command itself checks. `pero_api::server::answer` reads the request before the stub is called, so a body that is not a request of the command is `bad_request` whoever calls.
- G3. A command that is answered with an error has changed nothing: `snapshot()` after it equals `snapshot()` before it (013, B6).
- G4. A command whose `READ_ONLY` is true changes nothing, also when it succeeds (016, B22).
- G5. No command of the stub waits: the future that `handle` returns is complete at its first poll.
- G6. A command reads and changes the state as one step: `snapshot()` never returns a state that only a part of a command has changed. No lock is held across an `await`.
- G7. A command that records a time records `clock.now()`, read once while the command runs.

### Callers and levels

- X1. The identity of `Caller::Local { uid }` is the user that `user(uid, name)` seeded: the name, no group, and not an owner of the daemon. A user id that the seed does not have is answered `unauthenticated`, with the message of 5.5 (013, B1). No user id is special: not 0, and not the user that runs the test.
- X2. An administrator of the seed has the level `administrator` in every space of the seed. Any other user has, in a space, the level that `grant` gave its name there, and no level without a grant. A level in a parent gives none in the child, and a level in a child none in the parent (140, assumption A10).
- X3. For a request that names a space: when the seed has no such space, or the caller has no level in it, the answer is `not_found` with the message of 5.5, the same in both cases (013, B2). When the level of the caller there is below `C::LEVEL`, the answer is `forbidden` with the message of 5.5 (013, B3).
- X4. For a request that names no space, the command is about the spaces in which the caller has at least `C::LEVEL`, and it is never answered `not_found` or `forbidden` (016, B21). All three such commands of this task need `reader`, so these are the spaces in which the caller has a level.
- X5. The stub decides none of X1 to X4 itself: it calls `pero_access::admit` with an authenticator over the users of the seed and the `AccessMap` of S6, and an error is `ApiError::from` of what `admit` returned. The source of the stub holds none of the three messages of 140.

### The workflow commands

In these statements a workflow *exists* in a space when the seed has a record for it there; *the default of the space* is its `schedules_on`; and *the summary* of a workflow is `WorkflowSummary::new(record, definition, paused, schedules_on)` with its record, what `pero_workflow::parse` reads from its text, its paused state if it has one, and the default of its space (016, B23).

- W1. `workflow_list` with a space answers `WorkflowListResponse::new` of the summaries of every workflow that exists in that space; without a space, of every workflow that exists in the spaces of X4.
- W2. So the answer is ordered by space and then by name, a workflow of the same name in two spaces is listed twice, and a caller with a level in no space gets `{"workflows":[]}`.
- W3. A space of the caller in which no workflow exists gives a success with an empty list, never `not_found`.
- W4. `workflow_show` answers `WorkflowDetail::new(record, definition, yaml, paused, schedules_on)` with the values of the summary and the seeded text, byte for byte. By S6 the properties of 016, B23 hold in every answer: `ContentHash::of(yaml.as_bytes())` equals `summary.accepted.hash`, `definition` is what `pero_workflow::parse(yaml)` gives, and `summary.workflow` is `definition.name`.
- W5. `workflow_show`, `workflow_pause` and `workflow_resume` for a workflow that does not exist in the space of the request answer `not_found` with the first message of 5.5. A workflow of that name in another space does not count, and neither does a paused state without a record.
- W6. `workflow_schema` answers `pero_api::server::workflow_schema_response()` to every caller that X1 lets in, whatever the seed holds, and with no other error.
- W7. `workflow_pause` records, for the workflow, `PausedState { format: FormatVersion::V1, space, workflow, paused: true, changed_at: clock.now(), changed_by: Actor::User { name } }` with the name of the caller, unless the workflow has a paused state whose `paused` is already `true`: then it records nothing. `workflow_resume` does the same with `false`. The answer of both is the summary after the command. So a command that asks for what the last command already set is a success that keeps the time and the name of that last command, and a workflow without a paused state gets one from either command, also when the default of the space already gives what was asked (016, B33).
- W8. Both commands work the same in a folder-managed and in an API-managed space, and for a workflow whose file has no schedule or switches it off; `schedule.active` of the answer is then `false` after either command. Neither is ever answered `invalid` or `conflict`.
- W9. A pause or a resume changes nothing but the paused state of that one workflow: the record, the text, every other workflow and every space stay as they are.
- W10. `workflow_list` and `workflow_show` are never answered `invalid` or `conflict`: they answer alike for a workflow that is paused, resumed or neither, in both management modes.

### The daemon commands

- Q1. `daemon_status` answers `DaemonStatus::new(version, steps, spaces)` with the version text and the global load of the seed. Both are the same for every caller that X1 lets in (016, B21, B36).
- Q2. `spaces` has one `SpaceStatus` for every space in which the caller has a level, with that level as `level` and the management mode of the seed as `managed_by`, and none for another space (016, B37).
- Q3. `parent` is the parent of the space when the caller has a level in the parent too, and absent otherwise.
- Q4. `timezone` is the own time zone of the space; without one, the own time zone of its parent; without that, `DEFAULT_TIMEZONE`. It does not depend on the level of the caller in the parent.
- Q5. `schedules_on` is the default of the space itself. The parent is not looked at.
- Q6. `pools` holds the pools of the daemon, then the own pools of the parent, then the own pools of the space, where a later one takes the place of an earlier one of the same name; each with the load that the seed gave that one pool. So a pool that a child takes from its parent shows the numbers of the parent’s pool, and a pool of the daemon shows the same numbers in every space that has no nearer pool of that name (131, Q9; 016, B36).
- Q7. `secret_names` answers the space and, as `secrets`, the own secrets of its parent and its own (016, B42). The level of the caller in the parent does not matter.
- Q8. `space_vars` answers the space and, as `vars`, the variables of the daemon, then the own variables of the parent, then the own variables of the space, where a later one takes the place of an earlier one of the same name (016, B43). A value is given as it was seeded, the empty text too.
- Q9. None of the three is ever answered `not_found` for anything but X3, and none is answered `invalid` or `conflict`. A space without secrets, variables or pools gives the empty set or map.
- Q10. No command of the stub changes a load, the version, a variable, a secret name, a pool or a setting of a space.

### Commands that are not served

- N1. The stub answers these eleven commands with the error `unavailable` and the second message of 5.5: the seven run commands (`run_start`, `run_rerun`, `run_resume`, `run_cancel`, `run_list`, `run_show`, `run_log`), `workflow_check`, `workflow_apply`, `workflow_delete` and `daemon_reload`.
- N2. It does so for every caller, also one that X1 would refuse, and changes nothing. By G2 a body that is not a request of the command is still `bad_request`.
- N3. 151, 155 and 156 replace N1 and N2 for their commands. No acceptance test of this task depends on them.

## 7. What the stub keeps, and what it cannot

| Rule | In the stub |
| --- | --- |
| 013, B1 | Kept through the `Authenticator` interface, over a table of the seed in place of the user database. No caller is an owner of the daemon, no identity has a group, and a lookup never fails, so the `internal` answers of 140 do not occur |
| 013, B2, B3, B5 | Kept, by `admit` and `AccessMap` (X3, G2) |
| 013, B6 | Kept (G3) |
| 013, B7 | Not kept: the stub never answers `internal` (Text of 159: from the merge of 159 the stub answers `internal` in one case, ID3 of 159: a command that creates a run finds `RUN_ID_TRIES` addresses taken.) |
| 016, B21 | Kept for `workflow_list`, `workflow_schema` and `daemon_status` (X4). For `daemon_reload` and `run_list` it is owed by 155 and 151 |
| 016, B22 | Kept (G4) |
| 016, B23 | Kept. The properties hold by construction: S6 refuses a seed in which they would not (W4) |
| 016, B33 | Kept (W7 to W9). Its sentence “a pause stops no run and refuses no `run_start`” is owed by 151 |
| 016, B34 | Not kept: there is no scheduler. `schedule.active` is what `ScheduleStatus::new` computes, as in the daemon |
| 016, B35 | `version` is the text of the seed, by default the version of the crate, which is the version of the workspace. That a client and a daemon of one build have the same text holds only for a seed that sets none. The promise about a body of zero bytes and `{}` is kept by `decode_request` |
| 016, B36 | The numbers are those of the seed and never change (Q10): no step runs. That a shared pool shows the same numbers everywhere is kept, because a pool has one load (Q6) |
| 016, B37 | Kept from the seed (Q2 to Q6). The stub does not model the configuration: it does not know the system space, does not check a time zone, and has no time zone of the main file. That `pools` is the set of names that layer 2 accepts is owed by 156, which must use the same lookup |
| 016, B42 | The names are those of the seed. There is no provider and no value |
| 016, B43 | The values are those of the seed |
| 016, B24 to B32 | Owed by 156 |
| 016, B38 to B41 | Owed by 155 |
| 013, B9 to B20 | Owed by 151 |

## 8. The unit tests of `pero-api`

The code review of 150 found two faults in the helpers of `crates/pero-api/src/tests.rs` and passed them on to the next task that adds unit tests to the crate. This task repairs them.

- T1. No helper of the unit tests of `pero-api` waits without a bound. A wait gives up with a panic when what it waits for has not happened after `MAX_PASSES` passes, where a pass is one `tokio::task::yield_now().await`. `MAX_PASSES` is one constant of `tests.rs` with the value 100 000. The message of the panic is `gave up after 100000 passes waiting for <what>`, where `<what>` is a text that names what was waited for. This holds for `until`, `send`, `rest`, `exchange` and the wait for the end of the test server, and for every helper that the task adds. No bound reads a time.
- T2. `until` takes the text as its first argument, and every call gives one that says what the test waits for at that place. A helper that waits for one thing only, such as `rest`, may give its own text.
- T3. The bound cuts no passing test short: the developer measures once the largest number of passes that a wait of a passing run of the unit tests needs and writes it to `notes.md`. `MAX_PASSES` is at least 20 times that number; if it is not, the constant is raised and `notes.md` says so.
- T4. Unit case 63 of 150 (`with_owner_a_peer_that_is_not_the_user_of_the_daemon_is_closed_unread` in `tests/server.rs`) is skipped for the user id 0, before it opens a connection, with a message on standard error that names the test and says why, as `skipped_for_root` of `tests/socket.rs` does. For the user id 0 the listener admits the peer (150, I4), and the test would wait for a close that never comes.
- T5. The unit tests of the stub wait for nothing: they call `Handle::handle` or `Commands::dispatch` and use no socket.

One way to keep T1 for a wait on a socket, which the prototype ran (`notes.md`): race the wait against a count of passes with `tokio::select!`, the wait first.

```rust
async fn bounded<T>(what: &str, wait: impl Future<Output = T>) -> T {
    let passes = async { for _ in 0..MAX_PASSES { tokio::task::yield_now().await; } };
    tokio::select! {
        biased;
        value = wait => value,
        () = passes => panic!("gave up after {MAX_PASSES} passes waiting for {what}"),
    }
}
```

## 9. Dependencies

No crate is added to the workspace, and the root `Cargo.toml` does not change.

- `pero-api` gets `pero-access = { workspace = true }` under `[dependencies]`. It is the first dependency of `pero-api` on `pero-access`. Reason: decision D2. `pero-access` itself depends on `pero-contracts`, `pero-platform`, `thiserror` and `tokio`, which `pero-api` has already.
- `pero-api` gets `pero-workflow = { workspace = true }` under `[dependencies]`. It is the first dependency of `pero-api` on `pero-workflow`. Reason: decision D3. It brings `serde-saphyr` into the build of `pero-api`; the binary depends on `pero-workflow` already.
- Neither puts anything into the binary while the crate `pero` does not name the stub (decision D1, M2).
- `Cargo.lock` changes by two lines: `"pero-access",` and `"pero-workflow",` in the list of `pero-api`.
- The acceptance crate needs no change of its manifest: it has `pero-api`, `pero-contracts`, `pero-platform`, `serde_json`, `tempfile` and `tokio` under `[dependencies]`, and `pero-access`, `pero-workflow` and `tokio` with `macros` under `[dev-dependencies]`.

## 10. Files this task may touch

The developer:

- `crates/pero-api/src/stub.rs`, or a folder `crates/pero-api/src/stub/` in its place (new).
- `crates/pero-api/src/lib.rs`: the line `pub mod stub;` and the doc comment of the crate.
- `crates/pero-api/src/tests.rs` and the files of `crates/pero-api/src/tests/`: the helpers of section 8 with their call sites, and a new file for the unit tests of the stub.
- `crates/pero-api/Cargo.toml`: the two lines of section 9.
- `Cargo.lock`: the two lines of section 9.
- `tasks/154-api-stub/notes.md`.

The acceptance test author:

- `tests/acceptance/tests/api_stub/` (new): one test target, `api_stub`, with a `main.rs` that lists its modules. Cargo finds it by its folder, so no manifest changes.
- `tasks/154-api-stub/notes.md`.

Not touched: `crates/pero-api/src/server/`, `client.rs` and `cli.rs`; every file of `crates/pero`, `crates/pero-contracts`, `crates/pero-access` and `crates/pero-workflow`; `tests/acceptance/src/` and `tests/acceptance/Cargo.toml`; the frozen tests of every other task, `tests/acceptance/tests/api_server/` among them.

## 11. Split

The board line does not fit one pull request. The estimate for all eleven commands: about 1 350 lines of product code, 500 lines of unit tests and 2 500 lines of acceptance tests, about 4 350 lines, which is more than 150 (about 3 700), the largest task so far.

The line between the parts follows what is decided. The eight commands of this task rest on merged work only: the contracts, 131 for inheritance, 140 for access. The other three model work that is not designed yet: layer 2 and the probes of 220, the search for a working directory of 134, the validation of 101, and what a delete keeps, which 111 and 221 decide and on which a question for the person is open (111, assumption A5). Freezing tests for a model of them now would freeze guesses.

This task, 154, is then about 800 lines of product code, 350 lines of unit tests with the repairs of section 8, and 1 700 lines of acceptance tests.

For the main session to put on the board:

| Id | Scope | Depends on |
| --- | --- | --- |
| 156-api-stub-apply | `workflow_check`, `workflow_apply` and `workflow_delete` of the stub engine of `pero-api`: the model of the check over the seed (016, B25 to B28), the folder-managed refusal (B24), apply with `base_version` and the three outcomes (B29 to B31), delete (B32); one test for every cell of these three rows of the workflow table of 016 | 154 |

Dependency lines that change:

- 155-api-stub-reload: 156, in place of 154. Its reload runs “the rest of layer 2” on a file (016, B39), which is the check of 156, and removes a workflow as the delete of 156 does.
- 151-api-runs: unchanged (154, 114 and 021). The run commands need the frame and the accepted workflows, not the check.
- 152-cli: unchanged (151 and 155). It reaches 156 through 155, and needs it for `pero check` and `pero apply`.
- 153-mcp, 160 and 161: unchanged.

## 12. Notes for other tasks

The main session passes these on.

- **The main session.** The split of section 11. The board line of 154 names 150 and 016 as what it depends on; it also uses 140 and 100, which are merged. The four assumptions that 150, code review 1, finding 8 asked for are recorded in `docs/open-questions.md` under `## 150-api-server`, as A18 to A21. The findings 4 and 5 of that review are closed by section 8 of this task.
- **156.** Replace N1 for the three commands. Add what the check needs to the seed through new functions: the apps roots and the folders that exist under them and under a source root, and how a probe of a given command ends; the stub starts no process, also for a probe. Layer 1 is `pero_workflow`: `parse` today and `check_bytes` once 101 is merged; compare a finding with what that crate returns for the text, not with a literal, and freeze only files that every reading accepts or that fail the parse. The pools that a step may name are those of Q6, the secrets those of Q7 and the variables those of Q8: use the same lookups, so that `daemon_status`, `secret_names` and `space_vars` say what the check accepts (016, B37). 111 says that the version count goes on after a removal (its D8) and that a delete forgets the paused state (its A5, with a question for the person): follow it, and keep the tests of both as unit tests, not frozen ones (016, design review 2, finding 7). After a delete, W5 of this task answers for the workflow.
- **155.** The frame is here: add the files of a folder-managed space to the seed through new functions. `workflow_list` and `workflow_show` of this task are how a test of yours reads the result next to `snapshot()`. The rule for a paused state that outlives its workflow is yours with 111: the seed already takes one (S7).
- **151.** Replace N1 for the seven run commands and add the runs to the seed through new functions. Keep Q10 for a seed that has no run: the frozen cases of `daemon_status` seed their loads and expect them back. `run_start` of a paused workflow is not refused (016, B33). The identity of a caller is `Admitted::identity` of `admit`, as in W7.
- **152, 153.** Serve the stub in a test with `Served::start(sb.socket(), …, move || Commands::new(stub))` and run the client against that socket. The caller is then the user that runs the test, so the seed names it: `Seed::user(pero_platform::current_uid(), name)`, with a grant or as an administrator. No user id is special for the stub (X1): a test that runs as root seeds the user id 0 like any other. For the test of a version that differs (016, the note for 152), seed `version` with another text than the client’s own; a seed that sets none has `DEFAULT_VERSION`, the version of the workspace. A command that the stub does not serve yet answers `unavailable` (N1), which a client reports as a daemon that cannot answer now.
- **160, 161.** The read-only commands of the workflow and the daemon groups are served by this task; the run commands come with 151. The stub is a value in a test process: a page that needs a daemon to talk to gets one from a test that serves the stub with `Served`, not from a `pero` process.
- **300.** Nothing of the stub is in the binary and nothing of it is removed: it stays the test double of the client tests. Keep M2: no file of the crate `pero` names `pero_api::stub`. What 300 removes is the skeleton backend.
- **The contracts owner.** The contract has no error kind for a command that a backend does not implement; the stub and the skeleton backend both use `unavailable` (decision D7). Nothing is asked for.

## 13. Assumptions

Recorded in `docs/open-questions.md`, section `154-api-stub`, with the same numbers. A1, A2, A4 and A5 are marked there for the person.

- A1. The stub is a plain public module of `pero-api`, always compiled, with no cargo feature. It stays out of the binary because the crate `pero` never names it.
- A2. `pero-api` depends on `pero-access` and on `pero-workflow`, for the stub alone.
- A3. The identity of a caller is a user of the seed: a name, no group, never an owner of the daemon. No user id is special, not 0 either.
- A4. A command that the stub does not serve is answered `unavailable`, with a message that names the command.
- A5. The task is split: `workflow_check`, `workflow_apply` and `workflow_delete` go to a new task, 156-api-stub-apply, and 155 depends on it.
- A6. A seed is checked once, when the stub is created; the seven checks of S6 and nothing else.
- A7. The stub models one level of inheritance: variables and pools from the daemon, the parent and the space; secrets from the parent and the space; the time zone from the space, then the parent, then `UTC`; the default for schedules from the space alone, on when not set. The seed has no time zone of the main file.
- A8. The loads, the version text, the secret names and the variables are what the seed says, and no command changes them.
- A9. The message of `not_found` for a workflow is `the workflow <workflow> has no accepted version in the space <space>`, the text of the skeleton backend.
- A10. A seed may hold a paused state for a workflow that has no record. No command of this task reads it.
- A11. The stub does not know the system space: a test seeds a space of that name like any other, without a grant, so that only an administrator sees it.
- A12. The state of the stub is behind a lock, the stub is `Send + Sync`, and `snapshot()` returns the state as a seed.
- A13. A wait of a unit test of `pero-api` gives up after 100 000 passes.
- A14. The acceptance tests call the stub in the test process, and four of them go through the socket.
