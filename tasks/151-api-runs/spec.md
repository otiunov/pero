# 151-api-runs: specification

Design iteration 3. Iteration 2 resolved `design-review-1.md` and was approved by design review 2; `notes.md`, section “Design 2”, has one line for each finding. Iteration 3 changes one thing, for a point that the acceptance test author found before the tests were frozen (`notes.md`, sections “Acceptance tests” and “Design 3”): the member `source` of `SeedError::RunCopy` stands behind a `Box`, so that `SeedError` keeps its 112 bytes and the linter names no function that returns it (D19, 5.4, RU5). No statement and no case has a new number: iteration 2 added statement RL10, case 58 and part 12.1 of section 12, and iteration 3 adds decision D19, statement RU5 and case 59. Board line: “Run command group: start with parameters, rerun from a step, resume, cancel, list, show a run, step logs with tail, search and following”. Part: API, CLI, MCP, crate `pero-api`. Depends on 154, 114 and 021, all merged; the design also reads 013, 016, 110, 112, 140 and 156, which are merged too, so nothing waits. By the design of 154 this task is “the seven run commands of the stub”.

The design splits the board line (section 11). This task is the runs of the seed, the way a test moves a run on, and the two commands that read runs: `run_list` and `run_show`. The step log is 158-api-stub-run-log, and the four commands that change a run are 159-api-stub-run-changes; design review 1 agreed to the split, and both are on the board.

Names used below. *The stub* is the stub engine of 154: the module `pero_api::stub`. *The seed* is the value that a test builds and gives to the stub. *An address* is a `RunRef`: a space, a workflow and a run id. *The list order* is the order of `RunRef::list_order`, and `b` *follows* `a` when `a.list_order(&b)` is `Less`. *The copy* of a run is the text of the workflow file that the run started from. “013, B11” is rule B11 of the specification of 013, in the wording that 021 gave it; “154, S6” is statement S6 of 154; “114, HO4” likewise. A statement without a task number is one of this specification. *Frozen*, *shown* and *default* are the three tags of section 6, FS1.

## 1. Scope

In scope:

- The runs of a seed: three builder types, three functions of `Seed`, and two more steps of the check of a seed.
- `Stub::set_run`, with which a test puts a run into the state of a stub that is already made. It is how a test does everything that a daemon does to a run by itself.
- `run_list` and `run_show` of the stub, in the eight cells of their two rows of the run table of 013, section 7.
- The rules 013, B1 to B6 and B8 to B11, and 016, B21 and B22, for these two commands, and what 016, B31, B32 and B33 say of a run that exists, as far as a stub can keep them (section 7 says how far).
- The cut answers of `run_list` that note 151.5 of 021 asks for: a seed leads to an answer with no run and a `next`, and to one whose `next` is not its last run.
- The unit tests of `pero-api` that name the served commands, and the search of the source that code review 2 of 156 left for the next task of the stub (section 8).

Out of scope, each with its owner:

- `run_log` of the stub, with 013, B12 to B20 and the cut forward read of note 151.5: 158 (section 11).
- `run_start`, `run_rerun`, `run_resume` and `run_cancel` of the stub, with their sixteen cells, and what 016, B32 and B33 say of `run_start`: 159 (section 11).
- `daemon_reload` of the stub: 155.
- The run commands of the daemon over the state store. Many of the notes that merged specifications address to “151” are written for a backend that calls `pero-state`: those of 021, 110, 112, 113, 114 and 150 among them. The stub reads no file (154, M3) and `pero-api` does not depend on `pero-state`, so none of them is carried out here: section 12.1 lists every such note with the task that it goes to (decision D17).
- What a run does: 200 to 203. When a run starts by itself and what the limits allow: 210 and 211.
- The CLI, `pero mcp` and the dashboard pages: 152, 153 and 161.
- The share of the connections per user: 157.
- `log_stop` of the step result (019) and its place in an API view (024): nothing here reads or builds a step result.

## 2. What exists and what this task does with it

- `crates/pero-api/src/stub/` (154, 156) holds the seed, the check of a seed, the stub with its state behind a lock, and eleven commands in `mod.rs`, `check.rs` and `change.rs`. The other eight commands are answered `unavailable` through one macro call, `not_served!`, that lists their request types. This task takes `RunListRequest` and `RunShowRequest` out of that list and serves them; six stay.
- The state of the stub is the seed and, beside it, the definition that `pero_workflow::parse` gave for every seeded file. This task adds the runs to the seed and, beside it, the definition of the copy of every run.
- `pero_contracts::api` has `RunRef` with `list_order`, `RunSummary::new(&RunState, &RunContext)`, `RunDetail::new(&RunState, &RunContext, &Workflow, Vec<StepState>)`, and the request and answer types of the two commands with `effective_limit()` and `active_only()`. The stub adds no type of its own to an answer.
- `pero_contracts::state` has the documents of a run: `RunState`, `RunContext`, `StepState` with `Attempt`, `Invocation` and `ProcessRef`. They have public members and no constructor, so a literal of one names every member, and a member that a contracts task adds breaks every literal. 019 adds one to `StepResult`, and 024 may add one to `Attempt`.
- `pero_state::HistoryStore::list_runs` (114) is the run list of the daemon: it examines a bounded window of addresses and ends a page as *full*, *end* or *cut* (114, HO3 and HO4). 013, B11 was reworded by 021 to allow what it returns. The stub repeats that page in memory (decision D7); it does not call the store.
- The acceptance targets `tests/acceptance/tests/api_stub/` and `api_stub_apply/` are frozen, and each `main.rs` lists its modules. This task adds a target of its own (decision D14). No line of either changes (section 10).

## 3. Decisions

- **D1. Runs do not execute in the stub.** A run of the stub is a set of documents that a test stated: its status, its steps, their attempts, its requests. The stub derives nothing from them: it does not compute a status from the steps, an end time from a status, or a next attempt from a retry setting, and no time that passes on the clock changes a run. Nothing changes a run but `Stub::set_run` and, from 159 on, the four commands that record what a daemon records when it accepts them. Reasons: the stub is the double for the tests of the clients (the concept, “Build plan for the first version”: the API part is built “first against a stub engine”), and a client needs to meet a run in every state, also in one that a healthy engine passes in a moment; what an engine does to a run is the design of 200 to 203 and is not written yet, and a model of it frozen now would freeze guesses (154, section 11; 156, D2).
- **D2. A run is stated through builder values, not through documents.** `RunSeed`, `StepSeed` and `AttemptSeed` have private fields and one function for every member, and a test never writes a literal of a state document. Reasons: 154, D4 (a seed is built through functions, so that a task that adds a member breaks no test), which matters more for runs because the state contract still grows (019, 024); a run built this way is consistent by construction where the store checks it (the address is in every document, the hash is the hash of the copy, the start time is in the state and in the context), so the check of a seed needs two new errors and not seven; and the builders give the documents back (`state()`, `context()`, `step_states()`), so a test of a client computes what an answer must be with the functions of the contract. The stub builds each of `RunState`, `RunContext`, `StepState`, `Attempt`, `Invocation` and `ProcessRef` in one private place, and it builds no `StepResult` at all, because no API answer carries one: 019 changes nothing here, and a member that 024 adds to `Attempt` is one line and one setter. Assumption A3.
- **D3. Who started a run and how are set together.** A run is one of three shapes, and each is one call: `RunSeed::new` gives a run that the schedule started (the trigger `schedule` with `scheduled_for` equal to the end of the interval, started by the daemon, `run_attempt` 1); `manual(by)` a run that a caller started; `rerun(by, based_on, from_step, run_attempt)` a rerun. So the audit members of a run (the concept, “Access”: the daemon records who started a run; 012, `Trigger` and `Actor`) cannot disagree with each other in a seed. The interval is an argument of `new`: `Interval::new` can fail, a builder cannot, and no default interval would be right for a test. Assumption A4.
- **D4. A run carries its own copy, and nothing ties it to the accepted workflow.** `RunSeed::new` takes the text of the workflow file that the run started from, and `run_show` reads the steps from that text. A run of a workflow that the seed has no record for is the history of a deleted workflow (013, B9; 016, B32), and a run whose version and text differ from the record is a run that started before an apply (016, B31; CLAUDE.md, “runs start from that copy, never directly from the space folder”). `workflow_apply` and `workflow_delete` of 156 touch no run, so both rules hold without code. The check of a seed compares no run with a record. Assumption A5.
- **D5. The check of a seed gets two steps, after those of 154.** The space of every run is defined, and the copy of every run reads and names the workflow of its address. Nothing else is compared: a run whose members contradict each other in a way that only an engine would notice is accepted, as 154, S7 accepts a paused state without a record. 154, 5.6 (a new check comes after the seven and refuses none of the seeds of S7) and A6. Assumption A6.
- **D6. A seed can hold an address at which no run can be used.** `Seed::unusable_run` models what 114 calls a candidate without a run state: a run folder or a marker that a failed start or a death of the daemon left (114, HE2; 110, section 12). Such an address is in no answer of `run_list` and is never an error of it (013, B11), and `run_show` answers `not_found` for it, as for an address that the seed does not have. It exists so that the stub cuts an answer for the cause that 013, B11, point 4 names, as note 151.5 of 021 suggests. Assumption A7.
- **D7. `run_list` is the page of 114 in memory, with a small slack.** The stub examines at most `effective_limit() + 1 + RUN_LIST_SLACK` addresses for one answer and ends it as 114, HO4 does. The constant is public and its value is 2, where the store has 32, so that a seed of five addresses leads to a cut answer. A test names the constant and never its value. Reasons: note 151.1 of 021 (the daemon sends one page of the store as it is), so the stub answers as the daemon will; note 151.5 (the clients are tested against cut answers); 013, B11, points 1 to 5, all of which the page of 114 keeps (021, W6 and W17). Assumption A8.
- **D8. A test moves a run with `Stub::set_run`.** The function puts one `RunSeed` in the place of what the state holds at its address. It is what stands in for the engine, the wrapper and the scheduler in a test: a run that leaves `queued`, a step that gets an attempt, a run that finishes, and from 158 on a log that grows under a client that follows it. It reads no clock, so a test drives every change itself and waits for no real time (CLAUDE.md, “Tests and time”). Assumption A2.
- **D9. Callers pass `pero_access::admit`, as in 154.** Both commands need the level `reader` (013, section 5.2), so a caller with any level in the space passes, and `forbidden` cannot occur. `run_list` without a space is about the spaces in which the caller has a level (016, B21; 013, B9). 154, D2; CLAUDE.md, “Identity and permission checks go through the authentication and authorization interfaces”.
- **D10. No code of this task reads the clock or needs a random number.** The run id of a seeded run is part of the address that the test gives, and every time of a run is a value that the test gives. `run_list`, `run_show` and `set_run` never call `now`. The clock and the entropy of a run that a command creates are 159’s, and section 12 says how they come in from the test. CLAUDE.md, “Clock” and “Randomness”.
- **D11. The stub writes one new message, and no contract fixes it.** `run_show` of an address without a run answers `not_found` with `the workflow <workflow> of the space <space> has no run <run_id>`. It follows 013, 5.3 (lower case, no full stop, the offending value) and is held by a unit test only; what the daemon says is 300’s. Assumption A9.
- **D12. Only what a contract fixes is frozen; the model is shown.** As in 156, D2: every statement of section 6 carries a tag, an acceptance case checks frozen statements only, and unit cases hold what is shown. Here little is shown, because the two commands of this task read what the test stated and the contract fixes their answers whole; most of the model comes with 159.
- **D13. The stub stays a test double.** Its cost is not on the path of the lightness budget: no file of the crate `pero` names the module (154, M2), so the binary holds none of it, and a check of the test cases looks for its symbols in the built binary. Inside a test, one call of `run_list` may look at every address of the seed; the window of D7 shapes the answer and bounds nothing. A run holds its copy and the definition read from it, a kilobyte or two for each run. 154, M1 to M3 hold for the code of this task without the exception that 156, GE6 needed: `pero_workflow::parse`, the one function of another crate that it calls beside the contracts and `admit`, reads nothing but its argument. CLAUDE.md, “Lightness budget”.
- **D14. The acceptance tests are a new target, `api_stub_runs`.** `main.rs` of the two frozen targets lists their modules, so a file added there would change a frozen line. The new folder has its own `main.rs`, helpers and values and takes no file of another target. Most cases call the stub in the test process; two serve it on a socket. 154, D11; 156, D12. Assumption A10.
- **D15. The unit tests that name the served commands are rewritten, and the search of the source is put on the footing that code review 2 of 156 asked for.** Section 8. Assumption A11.
- **D16. The board line is split into three tasks.** Section 11 has the numbers and the lines between the parts. CLAUDE.md, “A task fits one pull request that a reviewer can read in one session”. Assumption A1, for the person.
- **D17. The run commands of the daemon are not built here.** The task builds the stub: 154 says so (“the seven run commands of the stub”), and 013 heads the rules B9 to B20 with “the stub of 151”. What the notes of 021, 110, 112, 113, 114 and 150 ask of “151” is asked of the code that answers the run commands from the state store, and that code has no place in `pero-api` today: the crate does not depend on `pero-state`, and the backend of the daemon is joined in the assembly (013, section 11, the note for 300). Section 12.1 lists every note that a merged specification addresses to “151”, with the task that it goes to, so that none is lost. Assumption A12, for the person.
- **D18. No frozen line of 154 or 156 changes.** Section 10 says how that was checked.
- **D19. The cause of `SeedError::RunCopy` stands behind a `Box`, so `SeedError` keeps its size.** Design iteration 3. With a member `source: pero_workflow::ParseError`, as iteration 2 had it, the variant has 24 + 24 + 24 + 56 = 128 bytes and the type grows from 112 bytes to 128. That is the size at which the lint `clippy::result_large_err` reports every function that returns `Result<_, SeedError>`, and `scripts/check.sh` makes each report an error: `Stub::new`, the private `check` and `set_run` in this crate, and a line that 154 froze, `tests/acceptance/tests/api_stub/support.rs`, line 313 (`pub fn new_stub(seed: Seed) -> Result<Stub, SeedError>`). With `source: Box<pero_workflow::ParseError>` the variant has 80 bytes and the type keeps its 112, on macOS and on Linux, so every function that returns it today stays as clean as it is today (5.4, RU5). The cause stays under `#[source]` and stays the typed error of `pero-workflow`, and the three names stay in the fields: CLAUDE.md, “Errors”. It is the shape that code review 1 of 110 (its point 5) names for a crate that keeps a large error of another crate, `#[source] source: Box<…>`, which “keeps its own `Result` small and needs no attribute”. The change stays inside `crates/pero-api`, and no line of the acceptance tests of this task, which are written and not yet frozen, has to change for it (section 10). The three other ways out were weighed and not taken. A `large-error-threshold` in `clippy.toml`, or a lint line in the root `Cargo.toml`, is a decision of the whole workspace and so a contracts task (CLAUDE.md, “Technical decisions shared by the whole workspace are taken once”; 110, code review 1, finding 2 leaves it there); it would also move the line for every error of the daemon to make room for one variant of a test double. A lint line in `tests/acceptance/Cargo.toml` changes a file that section 10 does not give this task, takes the lint from the tests of every task, and does not reach the three functions of the stub, which would carry an attribute each. A change of the frozen line of 154 needs a specification review of 154, leaves the same three functions, and every later test helper that returns the error meets the lint again. Measured by a run, for both systems: `notes.md`, “Design 3”.

## 4. The cells of the two rows

013, section 7 gives every run command the cells “Effect and answer”, `not_found`, `invalid` and `conflict`. The statements of section 6 that give each of the eight cells of this task:

| Command | Effect and answer | `not_found` | `invalid` | `conflict` |
| --- | --- | --- | --- | --- |
| `run_list` | RL1 to RL8, RL10 | none: RL9 | none: RL9 | none: RL9 |
| `run_show` | RH1, RH2 | RH3 | none: RH4 | none: RH4 |

A cell that says “none” is a statement too. The four cells of `run_log` are owed by 158, the sixteen of the four other run commands by 159, and the four of `daemon_reload` by 155.

## 5. Interface

Everything below is in the module `pero_api::stub`, beside what 154 and 156 put there. The types named without a path are `pero_contracts::api::RunRef`; `pero_contracts::state::{RunState, RunContext, StepState, StepKey, RunStatus, StepStatus, RunRequestKind, NotRunReason, FailureReason}`; `pero_contracts::workflow::ParamValue`; and `pero_contracts::{Interval, RunId, StepId, SpaceName, Timestamp, WorkflowName}`.

### 5.1 The constant

```rust
/// How many addresses of one answer of `run_list` may give no run before the stub cuts the
/// answer: one answer examines at most `effective_limit() + 1 + RUN_LIST_SLACK` addresses.
pub const RUN_LIST_SLACK: u32 = 2;
```

A test names the constant and never the number 2 (FS2).

### 5.2 The builders

```rust
/// One attempt of a step of a seeded run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttemptSeed { /* private */ }

impl AttemptSeed {
    /// The attempt with this number that started at this moment, and nothing else.
    pub fn new(number: u32, started_at: Timestamp) -> AttemptSeed;
    #[must_use] pub fn ended_at(self, at: Timestamp) -> AttemptSeed;
    #[must_use] pub fn exit_code(self, code: i32) -> AttemptSeed;
    #[must_use] pub fn signal(self, number: i32) -> AttemptSeed;
    #[must_use] pub fn reason(self, reason: FailureReason) -> AttemptSeed;
    #[must_use] pub fn detail(self, text: impl Into<String>) -> AttemptSeed;
    #[must_use] pub fn process(self, pid: u32, start: impl Into<String>) -> AttemptSeed;
}

/// The state of one command of a seeded run: a step, or a command of a hook or of a notification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepSeed { /* private */ }

impl StepSeed {
    /// The state of this command with this status, and nothing else.
    pub fn new(step: impl Into<StepKey>, status: StepStatus) -> StepSeed;
    #[must_use] pub fn not_run(self, reason: NotRunReason) -> StepSeed;
    #[must_use] pub fn reused_from(self, run_id: &RunId) -> StepSeed;
    #[must_use] pub fn retry_at(self, at: Timestamp) -> StepSeed;
    #[must_use] pub fn invocation(
        self,
        command: impl Into<String>,
        workdir: impl Into<String>,
        machine: impl Into<String>,
        env: &[(&str, &str)],
    ) -> StepSeed;
    /// Adds an attempt after those that the step has.
    #[must_use] pub fn attempt(self, attempt: AttemptSeed) -> StepSeed;
}

/// One run of a seed: its address, its documents and its copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunSeed { /* private */ }

impl RunSeed {
    /// A run at this address that the schedule started for `interval`, from the version
    /// `version` of the workflow whose file has the text `yaml`, with this status.
    pub fn new(
        run: &RunRef,
        version: u32,
        yaml: impl Into<String>,
        status: RunStatus,
        interval: Interval,
    ) -> RunSeed;

    #[must_use] pub fn status(self, status: RunStatus) -> RunSeed;
    #[must_use] pub fn started_at(self, at: Timestamp) -> RunSeed;
    #[must_use] pub fn ended_at(self, at: Timestamp) -> RunSeed;
    /// A run that the user `by` started with the start command.
    #[must_use] pub fn manual(self, by: impl Into<String>) -> RunSeed;
    /// A rerun that the user `by` started.
    #[must_use] pub fn rerun(
        self,
        by: impl Into<String>,
        based_on: &RunId,
        from_step: &StepId,
        run_attempt: u32,
    ) -> RunSeed;
    /// A parameter that has its default value.
    #[must_use] pub fn default_param(self, name: impl Into<String>, value: ParamValue) -> RunSeed;
    /// A parameter whose value the caller gave.
    #[must_use] pub fn given_param(self, name: impl Into<String>, value: ParamValue) -> RunSeed;
    #[must_use] pub fn var(self, name: impl Into<String>, value: impl Into<String>) -> RunSeed;
    /// Adds a cancel or a resume command of the user `by` after those that the run has.
    #[must_use] pub fn request(self, kind: RunRequestKind, by: impl Into<String>, at: Timestamp) -> RunSeed;
    /// Sets the state of the command that `step` names.
    #[must_use] pub fn step(self, step: StepSeed) -> RunSeed;

    pub fn run_ref(&self) -> RunRef;
    pub fn state(&self) -> &RunState;
    pub fn context(&self) -> &RunContext;
    pub fn yaml(&self) -> &str;
    /// The step states of the run, in the order of `StepKey`.
    pub fn step_states(&self) -> Vec<StepState>;
}
```

`AttemptSeed`, `StepSeed` and `RunSeed` are each `Clone + Debug + PartialEq + Eq + Send + Sync + 'static`. None of the functions fails, and none compares what it is given with anything.

How a test uses them:

```rust
let run = RunSeed::new(&address, 7, YAML, RunStatus::Running, interval)
    .manual("alice")
    .given_param("region", ParamValue::String("us".into()))
    .step(StepSeed::new(fetch.clone(), StepStatus::Running).attempt(AttemptSeed::new(1, started)));
let stub = Stub::new(seed.run(run.clone()), clock)?;
// What `run_show` must answer for it, with the functions of the contract:
let expected = RunDetail::new(run.state(), run.context(), &pero_workflow::parse(run.yaml())?, run.step_states());
// Later the step ends and the run with it:
stub.set_run(run.status(RunStatus::Success).ended_at(ended).step(/* the step, with its ended attempt */))?;
```

### 5.3 The seed

```rust
impl Seed {
    /// A run. A later call with a run of the same address takes its place.
    #[must_use] pub fn run(self, run: RunSeed) -> Seed;
    /// An address at which no run can be used. It takes the place of a run of that address.
    #[must_use] pub fn unusable_run(self, run: &RunRef) -> Seed;
    /// The run of this address, when the seed has one that can be used.
    pub fn run_seed(&self, run: &RunRef) -> Option<&RunSeed>;
}
```

`Seed` keeps the bounds of 154, 5.4.

### 5.4 The check of a seed, and the stub

`SeedError` gets two variants; its seven others, its derives and its bounds stay, and so does its size of 112 bytes (RU5).

```rust
/// The copy of a run is no workflow file.
#[error("the copy seeded for the run {run_id} of the workflow {workflow} of the space {space} does not read")]
RunCopy {
    space: SpaceName,
    workflow: WorkflowName,
    run_id: RunId,
    /// Why the copy does not read. Behind a `Box`, so that `SeedError` keeps its size (RU5).
    #[source]
    source: Box<pero_workflow::ParseError>,
},

/// The copy of a run names another workflow than its address.
#[error("the copy seeded for the run {run_id} of the workflow {workflow} of the space {space} names the workflow {found}")]
RunName {
    space: SpaceName,
    workflow: WorkflowName,
    run_id: RunId,
    found: WorkflowName,
},
```

The member `source` of `RunCopy` is a `Box` (D19): without it the variant would bring `SeedError` to 128 bytes, the size at which the linter reports every function that returns the error (RU5). `RunCopy` has 80 bytes; `RunName` has 96 and needs no `Box`; and `Workflow` of 154, which holds the same error without a `Box` in 104 bytes, stays as 154 has it. What a reader of the error gets:

- `std::error::Error::source()` of a `RunCopy` is present, and its text is the text of the `ParseError`. `source.to_string()` of the member is the same text.
- The member gives the `ParseError` itself through a dereference: `&**source`, or `let cause: &pero_workflow::ParseError = source;` on a borrowed member.
- A downcast of what `Error::source()` returns names `Box<pero_workflow::ParseError>`, and not `pero_workflow::ParseError` as it does for `Workflow`. A caller that wants the value reads the member.
- A value of the variant is built with `Box::new` around the error of `pero_workflow::parse`. A pattern that binds the member or skips it, as the cases 9 and 13 do, is written the same with the `Box` and without it.

```rust
impl Stub {
    /// Puts the run into the state, in the place of what the state holds at its address.
    pub fn set_run(&self, run: RunSeed) -> Result<(), SeedError>;
}
```

`Stub::new`, `Stub::snapshot` and the bounds of `Stub` stay as 154, 5.4 has them. `Stub` now serves thirteen commands (RG1).

The doc comment of `Stub::snapshot` says that the snapshot follows a call of `set_run` as it follows a command. 154, 5.6 keeps of its V3 that “`snapshot()` equals the seed as long as no command has changed the state”, and `set_run` is no command: a reader of 154 meets the difference at the function, so the comment names `set_run` (RV1, RV2; section 10, point 2).

### 5.5 Messages

The stub writes one new message. `<…>` is the value, written with its `Display`.

| Answer | Message | Tag |
| --- | --- | --- |
| `not_found`, a run | `the workflow <workflow> of the space <space> has no run <run_id>` | *shown* |

Every other error of the two commands is `ApiError::from` of what `pero_access::admit` returned, with the texts of 140 that 154, 5.5 lists.

### 5.6 The errors of each command

Every error that one of the two commands can answer, in the order in which the conditions are looked at. A command answers with the first that holds.

| Code | Status | Commands | Condition | Statement |
| --- | --- | --- | --- | --- |
| `too_large` | 413 | both | The body has more than `MAX_REQUEST_BYTES` bytes. The server answers before the stub is asked (013, 5.4) | RG2 |
| `bad_request` | 400 | both | The body is not a request of the command: no JSON object, a member that is missing, unknown or of another type, a name or a run id that is none; for `run_list` also a `limit` of 0 and a `workflow` without a `space`. The server answers before the stub is asked (013, 5.4) | RG2 |
| `unauthenticated` | 401 | both | The seed has no user with the user id of the caller | RC1 |
| `not_found` | 404 | both | The request names a space, and the seed has no such space or the caller has no level in it; the same message for both | RC2 |
| `not_found` | 404 | `run_show` | The state has no run at the address of the request | RH3 |

`run_list` has no error of its own: after the first four rows it answers 200. The stub answers the two commands with the codes of the last three rows and no other: never `forbidden`, `invalid`, `conflict`, `internal` or `unavailable`.

### 5.7 What a later task may change, and what it keeps

- It may add functions to the three builders, to `Seed` and to `Stub`, with private fields behind them, and variants to `SeedError`, as long as the type stays below 128 bytes (RU5): a variant with a large member puts it behind a `Box`, as `RunCopy` does. A seed that calls none of them behaves as today, and two values that today’s functions made compare as today.
- It may change every statement tagged *shown* and its unit cases through its own specification: the message of 5.5, what an unusable address stands for, and that `Stub::new` accepts a run of the list that ends RS10.
- It keeps every statement tagged *frozen*, and with it the signatures of 5.2 to 5.4.
- For a seed that calls only the functions of 154, of 156 and of this task, it keeps the points that the frozen cases rest on and that no contract fixes. Their statements are tagged *default*:
  1. a run whose status is finished is no candidate of an answer of `run_list` with `active` true, so finished runs never bring such an answer to a cut (RL6);
  2. an unusable address is a candidate also with `active` true (RL6);
  3. `Stub::new` and `set_run` refuse no run for anything but the two steps of RS9, except a run of the list that ends RS10.

  A later task that models one of them otherwise, for example a marker that outlives its run, adds a function to the seed.
- `RUN_LIST_SLACK` stays a constant that a test can name. Its value may change, and no frozen case breaks, because the cases build their seeds from the constant.
- 154, 5.6 and 156, 5.6 hold as they stand for everything of 154 and of 156.

## 6. Behaviour

### Frozen and shown

- FS1. Every sentence of a statement of this section stands under the tag that follows it. `[frozen: R]` restates the rule `R` of a contract or of 154, or is the interface of this task; an acceptance case checks it. `[shown]` is the stub’s own model of something that another task decides; only unit cases check it. `[default: 5.7]` is a choice of the stub that no contract fixes and that 5.7 promises to keep for a seed of today’s functions; acceptance cases rest on it.
- FS2. No acceptance case depends on a *shown* statement. None compares the message of 5.5 with a literal. None writes the value of `RUN_LIST_SLACK`: a seed that is meant to lead to a cut answer, or to stay clear of one, is built from the constant. None gives a stub a run of the list that ends RS10, the one that a later task may refuse. None calls `set_run` between two answers of a walk (RL8). And none compares two answers of the stub with each other, except where a rule says that they are equal: the answers of a stub and of the stub made from its snapshot (154, V4); the answer of a read-only command before and after something that changes nothing it reads (016, B22, B31, B32 and B33; RG3, RG6); and the answer of a command of 154 or of 156 from a stub and from the stub of the same seed with runs added, which RG6 says are the same.
- FS3. Where an acceptance case meets the message of 5.5, it checks the form and nothing else: the message is not empty, does not start with an upper-case letter, does not end with a full stop, holds no line break, and holds the run id of the request (013, 5.3).
- FS4. The frozen tests of 013 do not catch every fault of the run views (013, code review 1, finding 5). So where an acceptance case of this task checks what a view holds, it compares the answer with a JSON text of `test-cases.md`, and not only with what `RunSummary::new` or `RunDetail::new` return in the test. Those texts hold a step with `reused_from` and one with `retry_at`, a context whose `run_attempt`, trigger, actor and version are not those of the examples of 013, a summary of a run that has not ended, a cancel request that a resume request follows, and four addresses with one run id that tell the two possible orders of the list apart. A case that is about which runs an answer holds, and not about their members, may compare the addresses alone.

### The runs of a seed

- RS1. `RunSeed::new(run, version, yaml, status, interval)` gives a run whose documents are, with `T` equal to `run.run_id.start()`:
  - `state()`: `RunState { format: FormatVersion::V1, run_id, space, workflow, status, started_at: T, ended_at: None, requests: [] }`, with the three names of `run`;
  - `context()`: `RunContext { format: FormatVersion::V1, run_id, space, workflow, workflow_version: version, workflow_hash: ContentHash::of(yaml.as_bytes()), trigger: Trigger::Schedule { scheduled_for: interval.end() }, started_by: Actor::Daemon, started_at: T, interval, run_attempt: 1, params: {}, overridden: {}, vars: {} }`;
  - `yaml()`: the text, byte for byte; `step_states()`: empty; `run_ref()`: equal to `run`.

  `[frozen: the interface of this task]`
- RS2. `status` sets the status of the state. `started_at` sets `started_at` of the state and of the context to the same moment and leaves the run id as it is. `ended_at` sets `ended_at` of the state. `manual(by)` sets the trigger `Trigger::Manual`, `started_by` to `Actor::User { name: by }` and `run_attempt` to 1. `rerun(by, based_on, from_step, run_attempt)` sets the trigger `Trigger::Rerun { based_on, from_step }`, `started_by` to that user and `run_attempt` to the number given. Each of the two sets all three members, so the last of several calls decides all three. No function changes the interval, the version, the text or the hash that `new` set. `[frozen: the interface of this task]`
- RS3. `default_param(name, value)` sets `params[name]` of the context to the JSON value of `value`, which is `serde_json::to_value(&value)`: a text, a number or a boolean; and it takes `name` out of `overridden`. `given_param(name, value)` sets the same value and puts `name` into `overridden`. `var(name, value)` sets `vars[name]`. For each of the three a later call with the same name takes the place of the earlier one. `[frozen: the interface of this task]`
- RS4. `request(kind, by, at)` adds `RunRequest { kind, by: Actor::User { name: by }, at }` after the requests that the state has: the requests stand in the order of the calls and are neither sorted nor joined. `step(step)` sets the state of the command that `step` names; a later call with the same `StepKey` takes the place of the earlier one, and the order of calls with different keys does not matter. `step_states()` returns one `StepState` for every key that was set, in the order of `StepKey`, each with the format `FormatVersion::V1`, the run id of the run and what its `StepSeed` holds. `[frozen: the interface of this task]`
- RS5. `StepSeed::new(step, status)` holds that key and that status, no `not_run`, no `reused_from`, no `retry_at`, no invocation and no attempt. `not_run`, `reused_from` and `retry_at` set the member of their name and leave the status as it is. `invocation(command, workdir, machine, env)` sets `Invocation { command, workdir, machine, env }` with the pairs of `env` as a map, where a later pair of the same name takes the place of an earlier one; a second call replaces the whole invocation. `attempt(attempt)` adds the attempt after those that the step has, in the order of the calls, whatever its number. `AttemptSeed::new(number, started_at)` holds `Attempt { number, started_at }` with every other member absent; `ended_at`, `exit_code`, `signal`, `reason` and `detail` set the member of their name, and `process(pid, start)` sets `ProcessRef { pid, start }`. `[frozen: the interface of this task]`
- RS6. Two values of a builder type are equal (`==`) exactly when they were given the same values: two `AttemptSeed`s, when they give the same `Attempt`; two `StepSeed`s, when they give the same `StepState` for one run; two `RunSeed`s, when `state()`, `context()`, `yaml()` and `step_states()` are equal. So a value does not remember the order of calls that set different members. The three types have the bounds of 5.2. `[frozen: the interface of this task]`
- RS7. `Seed::new()` has no run and no unusable address. `Seed::run(run)` returns the seed with the run at the address `run.run_ref()`, and `Seed::unusable_run(address)` the seed with that address marked as one at which no run can be used. An address holds a run, a mark or nothing: a later call of either function with the same address takes the place of the earlier one, whichever of the two it was. Runs at different addresses do not touch each other, also when they share a run id, a workflow name or a space; the order of the calls does not matter, as in 154, S3; and two seeds are equal exactly when they are equal by 154, S4 and by 156, SE3 and hold the same run or the same mark at every address. `run_seed(address)` returns the run of that address, and `None` for an address that holds a mark or nothing. `[frozen: the interface of this task]`
- RS8. A run and an unusable address name their space for step 6 of RS9 only, and not for step 1 of 154, S6. So a failure of one of the steps 1 to 5 is returned before the failure of a run, also before a run in a space that is not defined. `[frozen: 154, 5.6]`
- RS9. `Stub::new` makes the five steps of 154, S6 (its seven checks) and then, in this order, two more, and returns the first failure:
  6. The space of every run and of every unusable address is defined by `space`. Otherwise `SeedError::NoSpace` with the least such space, in the order of `SpaceName`.
  7. For every run, in the rising order of its space, then its workflow, then its run id, these two, one after the other: `pero_workflow::parse` reads its copy, otherwise `RunCopy` with the three names of the address and the error of the parse, in a `Box`, as its source; and the `name` of the copy equals the workflow of the address, otherwise `RunName` with the three names and the name of the copy as `found`.

  `[frozen: the interface of this task; 154, 5.6]`
- RS10. `Stub::new` makes no other check of a run: it refuses none for anything but the two steps. So it accepts, among others:
  - a run of a workflow for which the seed has no record, and a run whose version, text or hash is not that of the record of its workflow;
  - runs with one run id at different addresses, and any number of runs of one workflow in any statuses;
  - an unusable address anywhere in a space that the seed defines, also beside runs of the same workflow;
  - a run whose trigger names a run or a step that the seed does not hold, and a step that is reused from such a run;
  - any interval, any variables, any users as the ones who started a run or sent a request, and requests of both kinds in any number and order, in a run of any status.

  `[default: 5.7]` One list is the exception to that promise. It is what no daemon would write, which the stub accepts today and a later task may refuse: a finished run without `ended_at` and an unfinished run with one; a `started_at` that is not in the second of the run id; a state for a step, or for a command of a hook or of a notification, that the copy does not have; attempts whose numbers repeat or do not rise from 1; a `not_run`, a `reused_from` or a `retry_at` beside a status that does not go with it; a parameter that the copy does not declare. `[shown]` A test of a client seeds runs as a daemon would write them, and section 12 says so.

### The stub as a value

- RV1. Right after `Stub::new(seed, clock)` has returned `Ok(stub)`, `stub.snapshot() == seed`, also for a seed with runs and unusable addresses. After any sequence of commands and of calls of `set_run`, `Stub::new(stub.snapshot(), clock)` is `Ok`, and the new stub answers every request as `stub` does at that moment. `[frozen: 154, V3 and V4]`
- RV2. `set_run(run)` makes the checks of RS9, steps 6 and 7, for that one run. When they pass, the state holds the run at the address `run.run_ref()`, in the place of a run or of a mark that was there, and nothing else of the state changes: afterwards `snapshot()` equals the snapshot before the call with `.run(run)` applied to it, and `run_list` and `run_show` answer from the new run. The call returns `Ok(())`. `[frozen: the interface of this task]`
- RV3. When a check of `set_run` fails, the call returns the error (`NoSpace` with the space of the run, `RunCopy` or `RunName`) and has changed nothing. `[frozen: the interface of this task]`
- RV4. `set_run` compares the run with nothing that the state holds: a run may be replaced by one with an earlier status, another copy or fewer steps. It admits no caller, waits for nothing and returns when the state is changed. Like a command, it changes the state as one step: `snapshot()` and a command see the run as it was before the call or as it is after it (154, G6). The clones of a stub share the state (154, V2), so a test calls it on its own thread while a server thread answers from another clone. `[frozen: the interface of this task; 154, V2 and G6]`
- RV5. `set_run` never reads the clock. `[shown]`

### Every command

- RG1. The stub serves thirteen commands: the eleven of 154 and 156, and `run_list` and `run_show`. `[frozen: 013, section 7, the two rows]` 154, N1 and N2 hold for the other six: `run_start`, `run_rerun`, `run_resume`, `run_cancel`, `run_log` and `daemon_reload`. `[shown, as in 154]`
- RG2. For the two commands the checks come in the order of 013, B5 and 154, G2. `pero_api::server::answer` reads the request before the stub is asked, so a body that is not a request of the command is `bad_request` whoever calls: for `run_list` also a `limit` of 0, which is no value of the member, and a `workflow` without a `space`, which `validate` refuses. Then the caller (RC1), then the space (RC2), then what the command itself checks. The stub relies on `validate` (013, B8) and calls it nowhere. `[frozen: 013, B1 to B5 and B8; 154, G2]`
- RG3. Both commands are read-only: `snapshot()` after a call equals `snapshot()` before it, whether the answer is a success or an error. `[frozen: 013, B6; 016, B22]`
- RG4. Neither waits: the future that `handle` returns is complete at its first poll. Each reads the state as one step, and no lock is held across an `await`. `[frozen: 154, G5 and G6]`
- RG5. Neither reads the clock. `[shown]`
- RG6. The runs of a seed change nothing that the eleven commands of 154 and of 156 answer: the loads of `daemon_status` are those of the seed whatever runs it holds (154, Q1 and Q10), a workflow is listed, shown, paused, applied and deleted as without them, and a `workflow_apply` and a `workflow_delete` change no run. `[frozen: 154, Q1 and Q10; 016, B31 and B32]`
- RG7. 154, M1 to M3 hold for the code of this task as they stand: it starts no task, no thread and no process, reads and writes no file, reads no environment variable and opens no connection. The one function that it calls outside the contracts and `pero_access::admit` is `pero_workflow::parse`, on the copy of a run, in `Stub::new` and in `set_run`; it reads nothing but its argument. Nothing outside the module and outside test code names the module, so the binary holds none of it. `[frozen: 154, M1 to M3; by the checks C and R of the test cases]`

### Callers

- RC1. The identity of a caller is the user that the seed has for its user id (154, X1); a user id that the seed does not have is answered `unauthenticated` with the message of 140. `[frozen: 013, B1; 154, X1]`
- RC2. For a request that names a space (`run_show` always, `run_list` with `space`): when the seed has no such space, or the caller has no level in it, the answer is `not_found` with the message of 140, the same in both cases, whatever the rest of the request names. A caller with any level in the space passes, because both commands need `reader`: no caller is answered `forbidden`. `[frozen: 013, B2, B3 and B5; 154, X3]`
- RC3. `run_list` without `space` is about the spaces in which the caller has a level and about no other: it holds no run of another space, no `next` of it names an address of another space (RL10), and it is never answered `not_found` or `forbidden`. A caller with a level in no space gets `{"runs":[]}`. `[frozen: 016, B21; 013, B9]`
- RC4. The stub decides none of RC1 to RC3 itself: it calls `pero_access::admit` (154, X5). `[frozen: 154, X5]`
- RC5. `started_by` and the trigger of a summary, and `by` of every request of a detail, are what the seed states for the run. Neither command records the caller anywhere. `[frozen: 013, section 7, the two rows; 016, B22]`

### `run_list`

In these statements the *addresses* of the state are the addresses of its runs and its unusable addresses, and `L` is `effective_limit()` of the request: its `limit`, 50 without one, and never more than 500.

- RL1. The answer is `RunListResponse { runs, next }`. Every member of `runs` is `RunSummary::new(state, context)` of a run of the state, with the two documents that the seed states for it; `runs` is in the list order, and no address is in it twice. `[frozen: 013, B9 and section 7]`
- RL2. The *scope* of a request is the addresses whose space is the `space` of the request and, when it names a `workflow`, whose workflow is that one; without `space`, the addresses whose space is one in which the caller has a level. Whether the seed has a record for a workflow plays no part: the runs of a workflow without a record are listed, with and without `workflow` in the request. `[frozen: 013, B9; 016, B21 and B32]`
- RL3. With `active` true the answer holds only runs whose status is not finished (`RunStatus::is_finished`): `queued`, `running` and `needs_attention`. `active` false filters nothing, like no `active`. `[frozen: 013, B9]`
- RL4. With `after`, the answer holds only runs that follow `after`, and `next`, when present, follows `after` too. `after` is compared by the list order alone: no run need have that address, and it need not be in the scope or in a space that the caller sees. It is never the cause of an error. `[frozen: 013, B10 and B11, point 2]`
- RL5. The answer holds at most `L` runs. `[frozen: 013, B11]`
- RL6. How an answer ends. When `active_only()` is false, the *candidates* are every address of the scope, the unusable ones among them. `[frozen: the interface of this task]` When it is true, they are the unusable addresses of the scope and the runs of the scope whose status is not finished. `[default: 5.7]` Let `C` be the candidates that follow `after`, or all of them without `after`, in the list order, and `W` the window, `L + 1 + RUN_LIST_SLACK`. The stub examines the first `W` members of `C` in order, or all of them when they are fewer: a run is *found*, and an unusable address gives nothing. It stops when it has found the run number `L + 1`. Then:
  1. *Full.* It stopped. `runs` is the first `L` runs found, and `next` is the address of the last of them.
  2. *End.* It examined every member without stopping, and `C` has at most `W` members. `runs` is every run found, and `next` is absent.
  3. *Cut.* It examined `W` members without stopping, and `C` has more than `W` members. `runs` is every run found, which can be `L` runs, fewer or none, and `next` is the address of the member number `W` of `C`, whether a run is there or not.

  `[frozen: the interface of this task; 013, B11, points 1 to 4; 114, HO3 and HO4]`
- RL7. So an unusable address is in no answer and is never an error of the command, `[frozen: 013, B11]` and an answer is cut only when more than `RUN_LIST_SLACK` of the addresses examined for it are unusable: a seed without an unusable address leads to no cut answer, with or without `active`. `[frozen: 013, B11, point 4]`
- RL8. A client that sends the request again with `after` set to the `next` of the answer before, until an answer has no `next`, has received every run of the request once, in the list order, as long as nothing changed the state in between; and the walk ends after at most one answer more than the scope has addresses. `[frozen: 013, B11, point 5]` What a walk holds of a run that `set_run` put in place between two answers follows from RL4 and RL6 alone. No acceptance case of this task calls `set_run` between two answers of a walk, and no case of a client expects such a run to be absent from the later answers or present in them (021, note 151.7).
- RL9. `run_list` is never answered `not_found` for anything but RC2, and never `invalid` or `conflict`: a workflow that has no run, a workflow that the seed does not know, an `after` that names nothing and a scope in which every address is unusable give a success, with an empty list where nothing matches. It answers alike for a workflow that is paused or not, in both management modes. `[frozen: 013, section 7, the row of `run_list`; 016, B33]`
- RL10. Nothing outside the scope of a request has a part in its answer. An address outside the scope, a run or an unusable address, is no candidate: it is not examined, it does not count toward the window `W`, and it is never the `next` of an answer. So every `next` is an address of the scope; and unusable addresses of a space in which the caller has no level, or of another workflow than the one that the request names, bring no answer to a cut and change no `next`, however many they are: the answers are those of a seed without them. `[frozen: 016, B21; 013, B5 and B9; the interface of this task, by RL2 and RL6]`

### `run_show`

- RH1. For an address at which the state has a run, the answer is `RunDetail::new(state, context, &definition, step_states)` with the two documents of the run, the definition that `pero_workflow::parse` gives for the copy of the run, and its step states. So the steps of the answer are those of the copy of the run, in the order of that text, each with its state when the run has one and as `waiting` otherwise, and after them the commands of hooks and notifications that have a state. `[frozen: 013, section 7, the row of `run_show`]`
- RH2. The answer does not depend on the accepted workflow. It is the same before and after a `workflow_apply` that records a new version of the workflow of the run, before and after a `workflow_delete` of that workflow, and before and after a pause or a resume of it; and a run of a workflow that the seed has no record for is shown like any other. `[frozen: 016, B31, B32 and B33]`
- RH3. For an address at which the state has no run, the answer is `not_found`: an address that the seed does not have, among them the run id of a run of another workflow or of another space; and an unusable address. `[frozen: 013, section 7, the row of `run_show`, and B4]` The message is the one of 5.5. `[shown]` That an unusable address stands for a run without a run state, which the store reports as a run that does not exist (110, section 12), and not for a damaged document, for which a daemon may answer `internal`, is a choice of the stub. `[shown]`
- RH4. `run_show` is never answered `invalid` or `conflict`: it answers for a run in each of the six statuses, with and without requests, for a workflow that is paused, and in both management modes. `[frozen: 013, section 7, the row of `run_show`]`

## 7. What the stub keeps of each rule, and what it cannot

| Rule | In the stub |
| --- | --- |
| 013, B1 to B3 and B5 | Kept, by `admit` (RC1 to RC4, RG2). `forbidden` cannot occur: both commands need `reader`. For `run_list`, “a caller who may not see a space learns nothing about what it holds” also means that no answer is cut by an address of such a space and that no `next` names one (RL10) |
| 013, B4 | Kept for `run_show` (RH3). `run_list` has none of the three codes (RL9) |
| 013, B6 | Kept (RG3) |
| 013, B7 | Not kept: the stub never answers `internal`. A document that cannot be read, a folder that cannot be listed and a storage that fails do not exist in memory (Text of 159: from the merge of 159 the stub answers `internal` in one case, ID3 of 159: a command that creates a run finds `RUN_ID_TRIES` addresses taken.) |
| 013, B8 | Relied on (RG2) |
| 013, B9 | Kept (RL1 to RL3, RL10) |
| 013, B10 | Kept (RL4) |
| 013, B11, the head and points 1 to 4 | Kept (RL5 to RL7). “A run whose run state or run context the backend cannot use” is an unusable address of the seed. Of the three causes of a cut that point 4 names the stub has one: an address that cannot be used. A run is never gone when the stub comes to it, because an answer is one step under the lock, and a finished run is no candidate with `active` true, so it never counts toward a cut. The bound is the stub’s own, as the rule allows (“114 sets it” speaks of the store) |
| 013, B11, point 5 | Kept (RL8). The stub keeps nothing between two requests, like the daemon |
| 013, section 7, the row of `run_show` | Kept (RH1 to RH4), from documents that the test states. That the hash of the context is the hash of the copy holds by construction (RS1); nothing else of a run is checked (RS10) |
| 016, B21 | Kept for `run_list` without `space` (RC3, RL10) |
| 016, B22 | Kept (RG3) |
| 016, B31, the last sentence | The first half is kept: a run keeps the copy it was seeded with (RH2). “A run that starts after the answer starts from the new copy” is owed by 159 |
| 016, B32 | Kept for the runs that exist: they stay in `run_list` and in `run_show` (RL2, RH2). `run_start` of a deleted workflow is owed by 159. “Runs that were started before the command go on to their end” is not modelled: no run goes anywhere (D1) |
| 016, B33, “a pause stops no run and refuses no `run_start`” | The first half holds because nothing stops a run. The second is owed by 159 |
| The concept, “Investigation commands”, show a run | Kept as far as 013 carries it: the context with parameters, who started the run, the version and the interval; for each step its attempts, and the command, the working directory, the machine and the variables of its invocation. All of it is what the test stated |
| 021, notes 151.1 to 151.4 and 151.6 | Not carried out: they are about a backend over the state store (D17). The stub answers as a daemon that follows 151.1 would |
| 021, note 151.5 | Kept for `run_list` (RL6, D6, D7). The cut forward read of `run_log` is owed by 158 |
| 021, note 151.7 | Kept: no statement and no case expects a run that appears between two answers of a walk to be absent from the later answers or present in them (RL8) |
| 013, B12 to B20 | Owed by 158 |
| 013, section 7, the rows of `run_start`, `run_rerun`, `run_resume` and `run_cancel` | Owed by 159 |

## 8. The unit tests of `pero-api`

- RU1. The unit cases 60 to 62 of 154, which 156 rewrote for eight commands that are not served and eleven that are, are rewritten for six and thirteen: the two lists of `crates/pero-api/src/tests/stub.rs` lose and gain `run_list` and `run_show`, each with a request that reads and that an administrator of the seed of those tests is answered 200 for. They are of kind U and were written to be changed (154, `test-cases.md`, the last section).
- RU2. The unit tests that this task adds stand in a new file, `crates/pero-api/src/tests/stub_runs.rs`, with one `mod` line in `crates/pero-api/src/tests.rs`. They wait for nothing: they call `Handle::handle` or `Commands::dispatch`, poll the future once and use no socket (154, T5; 156, UT4). So none of them has a wait that would need the bound of 154, T1, and none calls `until`, `rest` or `exchange`. A helper of `tests.rs` that waits is not touched.
- RU3. The search of the source, `the_source_of_the_stub_names_nothing_that_reads_beyond_its_state_and_its_clock`, is changed as code review 2 of 156, finding 13 proposes, because this task changes both of its counts and adds a source file:
  1. It searches the code without its comment lines: a line whose first characters after its indentation are `//` is left out. A comment that says what the stub does not do no longer fails it.
  2. Its list of files holds every `.rs` file of `crates/pero-api/src/stub/`, the files of this task included.
  3. The two fixed numbers of `.await` (12 and 11) are replaced by two comparisons: the number of `self.admit(caller, &request).await?` equals the number of served commands, taken from the list of RU1 and not written as a number; and the number of `.await` is that number plus 1, the one inside `admit`. So every `await` of the module is still the one on `admit`, before the state is taken, and two tasks that serve a command at the same time merge without a wrong number.
  4. `.now()` and `clock.now()` still stand in two places each, the pause of 154 and the apply of 156: this task adds no read of the clock (RG5, RV5). `check_bytes(` still stands in one place, in `check.rs`.
  5. `pero_workflow::parse(` stands in the places that read a text of the seed or of an argument of `set_run`, and the test says how many they are and names each in a comment; with one shared function for the copy of a run they are two.
  6. The list of words that the code does not name stays as it is, `validate(` included.

  The test still holds what the module names, not what it calls; the reading of the reviewer stays the check of RG7.
- RU4. The messages of the nine variants of `SeedError` are held by the unit case of 154 (its case 63), extended by the two of 5.4: `source()` is present for `RunCopy` and absent for `RunName`.
- RU5. `std::mem::size_of::<SeedError>()` is less than 128, on macOS and on Linux. 128 bytes is where the lint `clippy::result_large_err` begins to report, and the workspace sets no other line: `clippy.toml` has no `large-error-threshold`. The lint has two measures, and the bound covers both: in the crate that defines the enum it measures the largest variant, and in every other crate, the acceptance tests among them, the size of the type. An enum of 128 bytes whose largest variant has 120 bytes of members is clean in its own crate and reported in another, so the size of the type is what the test holds. The type has 112 bytes on both systems, with the two variants of 5.4 as without them: its largest variant is `Hash` of 154, two names of 24 bytes and two hashes of 32, while `RunCopy` has 80 and `RunName` 96. So 16 bytes are left: at 120 bytes nothing is reported, and at 128 every function that returns `Result<_, SeedError>` is, in this crate and in every other crate that the check lints, a frozen line of 154 among them (D19). A unit test in `crates/pero-api/src/tests/stub.rs` holds the bound (case 59), with a message that says what to do, so a later variant that passes the bound fails a test of this crate and does not first show as a report of the linter at a line that its task may not touch. The test compares with 128 and not with 112: a variant may use the room that is left. In the code the number 128 stands in that test alone; a contracts task that sets another line for the workspace changes the test and this statement.

## 9. Dependencies

None is added. `pero-api` has `pero-access`, `pero-contracts`, `pero-platform`, `pero-workflow` and `serde_json` already, and this task needs nothing else: `serde_json::to_value` for the value of a parameter (RS3), `pero_workflow::parse` for a copy (RS9). `crates/pero-api/Cargo.toml`, the root `Cargo.toml` and `Cargo.lock` do not change. `pero-state` is not added: the stub repeats one page rule of it in some twenty lines and reads no file (D7, D17). The acceptance crate needs no change of its manifest: it has `pero-api`, `pero-contracts`, `pero-platform`, `serde_json`, `tempfile` and `tokio`, and `pero-workflow` under `[dev-dependencies]`.

Nothing of this reaches the binary: no file of the crate `pero` names the stub (154, M2; RG7).

## 10. Files this task may touch

The developer:

- `crates/pero-api/src/stub/mod.rs`: the fields of the seed, its three functions, the two steps of the check, the two variants of `SeedError`, the state, `set_run`, the list of `not_served!`, the doc comment of the module, which lists the commands that are served, and the doc comment of `Stub::snapshot` (5.4).
- New files under `crates/pero-api/src/stub/`, for example `runs.rs` for the builders and `list.rs` for the two commands.
- `crates/pero-api/src/lib.rs`: the doc comment of the crate only, where it speaks of the stub.
- `crates/pero-api/src/tests/stub.rs`: RU1, RU3, RU4 and RU5, and nothing else.
- `crates/pero-api/src/tests/stub_runs.rs` (new), and its `mod` line in `crates/pero-api/src/tests.rs`.
- `tasks/151-api-runs/notes.md`.

The acceptance test author:

- `tests/acceptance/tests/api_stub_runs/` (new): one test target, `api_stub_runs`, with a `main.rs` that lists its modules and with helpers and values of its own. No file of it is taken from another target by a `#[path]`. Cargo finds it by its folder, so no manifest changes.
- `tasks/151-api-runs/notes.md`.

Not touched: `crates/pero-api/Cargo.toml`, `crates/pero-api/src/server/`, `client.rs` and `cli.rs`; `crates/pero-api/src/stub/check.rs` and `change.rs`; `crates/pero-api/src/tests/server.rs`, `socket.rs` and `limits.rs`, and every helper of `tests.rs`; every file of every other crate; `Cargo.toml` and `Cargo.lock`; `tests/acceptance/src/` and `tests/acceptance/Cargo.toml`; and the frozen tests of every other task.

What changes in merged specifications and frozen tests: no text of either. Three statements of 154 and 156 are read with this task from its merge on:

1. 154, N1 and N2 no longer hold for `run_list` and `run_show`, as 154, N3 and 5.6 arrange.
2. The second sentence of 154, V3 and the first of 156, GE5 (“`snapshot()` differs from the seed only by what … record”) are read with RV2: a call of `set_run` changes the snapshot too. 154, 5.6 keeps of V3 that `snapshot()` equals the seed “as long as no command has changed the state”, and `set_run` is no command; from this task on that sentence reads “as long as no command and no call of `set_run` has changed the state”. No frozen test of 154 or of 156 calls `set_run`, so none sees the difference, and the doc comment of `Stub::snapshot` says it where a reader of 154 meets it (5.4).
3. 154, S6 and 156, SE4 (“makes the seven checks”) are read with RS9: two steps follow them, as 154, 5.6 allows.

No frozen line of 154 or 156 must change. How that was checked, at main e03e266:

- `grep -rnE "run_start|run_rerun|run_resume|run_cancel|run_list|run_show|run_log|does not serve|[Uu]navailable|503|RunStart|RunList|RunShow|RunLog|RunRerun|RunResume|RunCancel|RunSeed|run_seed|unusable" tests/acceptance/tests/api_stub tests/acceptance/tests/api_stub_apply` finds nothing: no frozen line names a run command, the answer of 154, N1, or a name that this task adds.
- Only `api_stub/value.rs` uses `COMMANDS`, to find the places of its own list of the eight commands of 154; the comment at the head of `api_stub/main.rs` says that no test walks the table or calls a command that 154 leaves unserved.
- A frozen test that expects a refused seed names the variant that it expects, so two more variants of `SeedError` break none; and the bounds of `Seed` that `api_stub/value.rs` asserts are kept (5.3).
- The size of `SeedError`, which the linter measures at every function that returns the error, stays 112 bytes with the two variants of 5.4 (D19, RU5), so `clippy::result_large_err` names no line of 154 or of 156. This is a point that iteration 2 missed: with its shape of `RunCopy` the type had 128 bytes, and the linter named `tests/acceptance/tests/api_stub/support.rs`, line 313, which the acceptance test author found. Iteration 3 checked the new shape by a run, at 17479f8, for macOS and for Linux: that line, byte for byte, in a crate of its own against the enum with the two variants, is clean under `cargo clippy -- -D warnings` with the `clippy.toml` of the worktree, and it is reported with the shape of iteration 2 (`notes.md`, “Design 3”).
- No frozen seed calls a function of this task, so 154, 5.6 and 156, 5.6 promise its answers.

The task branch was made from main e03e266. Before this design was committed main had one commit more, 18f3b9d, which is 019. `git diff --name-only e03e266 main` names 26 files, and none of them is under `crates/pero-api/`, `crates/pero-contracts/src/api/`, `crates/pero-workflow/`, `crates/pero-access/`, `tests/acceptance/tests/api_stub/`, `tests/acceptance/tests/api_stub_apply/` or `tests/acceptance/tests/api_server/`. In the state contract it changes `StepResult` and adds `LogStopCause`; `RunState`, `RunContext`, `StepState`, `Attempt`, `Invocation` and `ProcessRef` are as they were. So the check holds at 18f3b9d as well, and the design needs nothing of 019.

## 11. Split

The board line does not fit one pull request. Measured on what is merged: 154 and 156 together are 1 354 lines of the stub, 1 687 lines of unit tests and 5 519 lines of acceptance tests, for eleven commands of which three have a model. The seven run commands with the runs of the seed are estimated at 1 650 lines of product code, 1 100 of unit tests and 6 000 of acceptance tests, about 8 750 lines: more than 154 and 156 together.

The lines between the parts follow what a part rests on:

- The runs of the seed and the two commands that read them rest on merged contracts alone: 013 fixes both answers whole, and 021 the pages. Almost nothing of them is a model.
- The step log has a contract of its own (015, and 013, B12 to B20 as 021 reworded them) with positions, budgets and a cut read, and it is the largest single command of the API. It needs the runs of the seed and nothing of the four changing commands.
- The four changing commands are where the stub models work that is not designed: which limit refuses a run (211), which interval a manual run covers (210), which runs can be the base of a rerun (201), what a resume and a cancel do next (202). They need the runs of the seed and nothing of the log.

This task, 151, is then about 650 lines of product code, 400 of unit tests and 2 400 of acceptance tests, a little less than each of 154 and 156.

Design review 1 agreed to the split, and the main session has put it on the board: the scope of 151 below, the two new lines, and 152 depending on `158, 159, 155`. The lines are in the form of the board (`Id`, `Part (crate)`, `Scope`, `Depends on`). The notes that the two new lines carry with them are in section 12.1, in a form to copy.

The line of this task, with its scope as the design leaves it:

| Id | Part (crate) | Scope | Depends on |
| --- | --- | --- | --- |
| 151-api-runs | API, CLI, MCP | The run command group of the stub engine of `pero-api`, first part, split by its design into 151, 158 and 159: the runs of the seed, stated through builders; `Stub::set_run`, with which a test moves a run on; `run_list` with the cursor and the cut answers of 021, and `run_show`; one test for every cell of the two rows | 154, 114, 021 |

The two new lines:

| Id | Part (crate) | Scope | Depends on |
| --- | --- | --- | --- |
| 158-api-stub-run-log | API, CLI, MCP | Split from 151 by its design: `run_log` of the stub engine of `pero-api`: the log of a seeded attempt, stated through new functions of `AttemptSeed`; the tail, the search and the read from a position on, with 013, B12 to B20; the cut forward read of note 151.5 of 021; following a log that a test lets grow with `Stub::set_run`; one test for every cell of the row of `run_log` | 151 |
| 159-api-stub-run-changes | API, CLI, MCP | Split from 151 by its design: `run_start`, `run_rerun`, `run_resume` and `run_cancel` of the stub engine of `pero-api`: what the daemon records when it accepts each command and nothing after it; parameters, the copy and the variables of a new run; the run id from the clock and from an entropy of the seed; 016, B31 to B33 for a new run; one test for every cell of the four rows. Its design freezes only what 013 fixes, because it models 201, 202, 210 and 211, which are not built | 151 |

158 and 159 do not depend on each other. Both change `crates/pero-api/src/stub/mod.rs` (the list of `not_served!`) and `crates/pero-api/src/tests/stub.rs` (the two lists of RU1), so whichever is merged second updates its branch first; with RU3 the counts of the search no longer collide.

The later tasks that would depend on the two, and the dependency lines that change:

- 152-cli: `158, 159, 155`, in the place of `151, 155`. `pero run`, `pero rerun`, `pero resume` and `pero cancel` need 159, and `pero logs` needs 158; both hold 151.
- 153-mcp: unchanged (`152`), so it comes after both through 152.
- 161-dashboard-pages: unchanged (`160, 016`) as far as this design can say. If its pages are tested against the stub engine of `pero-api`, its run pages need 151 and its log view needs 158; its own design says whether they are, and names the dependency then.
- 155-api-stub-reload: unchanged (`156, 023`). It touches the same two files as 158 and 159, and the same sentence about the second to merge holds.
- 300, the assembly, replaces the stub and depends on none of the three.

## 12. Notes for other tasks

The main session passes these on. Part 12.1 lists every note that a merged specification addresses to “151” and says which task it goes to; the notes below hold what each task gets.

- **The main session.**
  - The split of section 11 is on the board. The end of 12.1 has, for the lines of 158 and of 159, the notes that each carries, as one clause to copy.
  - No frozen line of 154 or 156 changes (section 10). The acceptance tests are a new target, `tests/acceptance/tests/api_stub_runs/`.
  - RU5, for the tasks that come after this one in the crate (155, 158, 159): a variant that one of them adds to `SeedError` keeps the type below 128 bytes, with a `Box` around a large member as in `RunCopy` (D19); unit case 59 fails otherwise. A test helper of 152, 153 or 161 that returns `Result<_, SeedError>` is then clean under the linter without an attribute.
  - The files of section 10. Beside this task, 157 can run at any time: this task touches no file of `crates/pero-api/src/server/` and none of the test files `server.rs`, `socket.rs` and `limits.rs`, and of `tests.rs` only one `mod` line. 155 touches `stub/mod.rs` and `tests/stub.rs` like this task, in other places but for the list of `not_served!` and the two lists of RU1.
  - **The run commands of the daemon have no task.** Much of what merged specifications address to “151” is about the code that answers `run_list`, `run_show` and `run_log` from the state store: 021 (section 12, notes 151.1 to 151.4 and 151.6), 110 (section 12, A10, and design review 1, finding 8), 111 (section 12), 112 (N1 to N7, A8 and A13, and two entries of its open questions), 113 (section 12), 114 (section 12 and A10) and 150 (section 12 and A11). They say what one page of `list_runs` becomes, the checks on a forward read, what to do with a cut tail, what an address without a run and a run that disappears mean, which errors of the store are `not_found` and which `internal`, what is logged, and that one damaged document must not fail a list. By the design of 154 this task is the stub, and the stub reads no file. Until the board says otherwise these notes are 300’s (assumption A12): either 300 carries them out, or a task of their own is put before it, for example “the read commands of the run group over the state store”, which needs 110, 112, 114 and 140 and nothing of the engine. The rows of 12.1 that name 300 are the list to give that task.
  - The stub’s run list depends on assumption A2 of 114 (a page may be cut), which is still a question for the person. If the answer is no, 021, section 3.4 takes the cut page out of 013, and one small task of `pero-api` takes it out of the stub: point 3 of RL6 goes, `RUN_LIST_SLACK` goes, and the frozen cases that expect a cut answer (24 to 28, and parts of 23, 29 and 58) change through a specification review. Until then the clients are built against cut answers, as note 151.5 asks.
- **158.** The frame is here. What the design of this task would pass on, for your designer to decide:
  - The log of an attempt is stated through new functions of `AttemptSeed`, entry by entry: a line with its time, its stream and its text, a line that continues the one before, and the note of a gap. An attempt that calls none has a log with no entry; one more function says that the log was removed (013, B13). 5.7 lets you add them, and RS6 then compares the log too.
  - Positions are those that 015 gives the file that holds those entries, so a test of a client computes them with the functions of the contract. Refuse in the check of a seed what `LogEntry::encode` refuses, a second note, and a log whose end does not fit below the largest position: then the two checks of note 151.2 of 021 are not needed, and the stub never answers `internal`.
  - The choice of the attempt, `ended` and the two `not_found` of an attempt follow 112, AT2 and AT3; borrow the texts of `pero_state::ReadLogError`.
  - For the cut read of note 151.5, give the stub a small bound of its own on the entries that a read with `after` examines, as a public constant, as `RUN_LIST_SLACK` is here. A read without `after` is never cut in the stub.
  - Following: a test calls `set_run` with the same run whose attempt has a longer log, and at the end with an attempt that has ended. The stub does not compare the new log with the old one (RV4); that a log only grows is a rule that the test keeps. Nothing waits for real time.
  - The remaining gaps of 013, code review 1, finding 5 that are yours: a log request with the search `" "`.
  - From the notes that merged specifications address to “151” (12.1), yours for the stub:
    - *An answer is bounded, and nothing waits* (150, section 12 and A11; 112, N2 and N6). The server limits no answer, so the command keeps an answer of `run_log` within its `LogBudget`, in bytes, and with it within the bound of 013, L7 for the JSON. No command waits for an event: following is a new request with `after` (013, D15 and B20), so `run_log` of the stub is complete at its first poll, as the two commands of this task are (RG4).
    - *A step that reuses an earlier run* (112, N7). A step with the status `reused` has no attempt in this run, so its log is `not_found`; the stub does not follow `reused_from`. The step `fetch` of the run `XR` of `test-cases.md` is such a step. 161 stays named for what a page shows there.
    - *A missing log of an attempt that has ended* is `not_found` before the position is looked at, so also with an `after` that is not 0: `not_found` and not `invalid` (112, FI3 before FI4, and the entry of its open questions that ends “For 151 the call is then `not_found` and not `invalid`”). The message of that `not_found` is true of a log that was removed and of one that never was written (013, design review 2, finding 22).
    - *The codes* (112, N3): no step state, no such attempt and no log are `not_found`; an `after` that is no position of the log is `invalid`. A stub has no other error of a log: what is `internal` for the store is refused by the check of the seed, among it a note whose length brings the positions after it to the largest number (112, A8 and code review 1), so that no seed gives a client a `next` that never rises.
    - *The search text is never logged* and stands in no message (112, N4 and “Passed on to 151”). A stub logs nothing; say so, so that the daemon’s side is not read from it.
    - *For your fixtures* (013, section 11, “151 to 153”; 015, section 10, “151 to 153 and 161”). The tests of 152, 153 and 161 need, from a seed: an entry whose text holds a terminal escape sequence and a control character; a note, which comes with a position below the one that the client sent, more than once, so that the position alone is no key of an entry; a long line in entries that continue each other, which joined give the line back; and a log that is followed while its last line is cut short, because the mask holds back bytes that may begin a secret value until the stream goes on (015, F6.8), and that a later `set_run` completes.
    - The request has passed `validate` before the stub is asked (RG2; 112, D14), and your unit tests wait as RU2 says and write no number into the search of the source (RU3).
- **159.** The frame is here. What the design of this task would pass on:
  - A command changes only what the daemon records when it accepts the command: a new run with its two documents and no step state, or one request added to a run. Nothing happens afterwards; a test moves the run on with `set_run` (D1, D8).
  - The run id of a new run is `RunId::new(clock.now(), entropy)`, with the clock of the stub read once and an entropy that the seed gives through a new function, counted up for every run that a command creates and past an address that is taken. `started_by` is `Admitted::identity.actor()`, as in 154, W7. The new run is a `RunSeed` in the snapshot.
  - The copy of a new run is the accepted text of the workflow and its version that of the record (016, B31); its variables are those of 154, Q8 at that moment; a parameter that the request names is checked with `ParamDef::check_value`.
  - The concept gives a manual run “the last completed interval” (“Intervals and memory between runs”); what that is for a workflow with a schedule in a stub without a scheduler is open, and for a workflow without a schedule 020, A9 assumes the empty interval at the moment the run is created, with 210 as the owner of the answer. This task creates no run, so it passes the question on in `docs/open-questions.md` and decides nothing; its fixtures state such runs with the empty interval of 020, A9.
  - Everything about the limit on parallel runs, the base of a rerun and what follows a resume or a cancel is *shown*.
  - Yours with 016: `run_start` of a paused workflow starts (B33), of a deleted one is `not_found` (B32), and after an apply it starts from the new copy (B31).
  - 154, Q10 stays: no command changes a load of `daemon_status`, also when it creates a run. The frozen cases of 154 seed their loads and expect them back.
  - Note 151.7 of 021 is about your runs: under a `ManualClock` that a test does not move, every run that a command creates starts in one second, and whether it follows a cursor depends on its suffix. No case of yours or of a client expects such a run to be absent from the later answers of a walk or present in them.
  - From the notes that merged specifications address to “151” (12.1), yours for the stub:
    - *A NUL in a parameter value* (101, section 10, and the entry “Passed on to 151 and 200” of its open questions). A value given at the start of a run can hold a NUL, and `ParamDef::check_value` (011, D10) does not refuse it; it must be refused before the environment of a step is built, as 101, P4 refuses it in a default. Decide what `run_start` and `run_rerun` of the stub answer for such a value, and tag it *shown* unless a contract fixes it by then. 200 stays named for the engine.
    - *The run exists before the answer, and a taken id is no error* (110, section 12, “150, 151”; 013, B6; 010, A8). The new run is in the state when the command answers, and an id that is taken gives a new id and never an error to the caller: the note above on the entropy is the stub’s form of it.
    - *The resume and the cancel of a run that needs attention* (020, A19: “203 owns lost steps and the resume, 151 the commands”). The two commands are yours for the stub; the run `E3` of `test-cases.md` is a run that needs attention with a lost step.
    - *Who is recorded* (140, section 1: the tasks that write state write the audit record). What the stub records of a caller is `started_by` of a new run and `by` of a request, each `Admitted::identity.actor()`; 140 fixes the text of the name. The concept’s audit of who started a run is shown by `run_show` and `run_list` (RC5).
    - *A deleted workflow* (156, section 12, “151”). That a delete leaves the runs and that a run keeps its copy after an apply are cases 33 and 34 of this task, with a workflow that has an active run among them; `run_start` of a deleted workflow is yours.
    - Your unit tests wait as RU2 says and write no number into the search of the source (RU3); count on twice the test code that an estimate gives (156, code review 1).
- **152, 153.** How to reach each answer of the two commands:
  - Build runs with the builders of 5.2 and compute what an answer must hold with `RunSummary::new` and `RunDetail::new` from `state()`, `context()`, `yaml()` and `step_states()`; never write a literal of a state document.
  - Seed runs as a daemon would write them. The stub checks almost nothing of a run (RS10), so a run that contradicts itself is shown as it stands and proves nothing about your client.
  - A cut page: put more than `RUN_LIST_SLACK` unusable addresses between runs with `Seed::unusable_run`; `test-cases.md` has the seeds by formula. Three answers are worth a test each: one with no run and a `next`, one with runs and a `next` that is not its last run, and an answer without `next` that holds no run at the end of a walk. Name the constant, never its value.
  - A run of a deleted workflow: seed a run and no record for its workflow.
  - A run that changes under the client: `Stub::set_run` between two requests, on the thread of the test.
  - A run that was listed can be `not_found` a moment later, because a cleanup removed it in between; that is no fault of the daemon (113, section 12, “151, 212 and the dashboard”). The stub removes no run: reach the answer with an address that the seed does not have.

  What your acceptance cases may not rest on is FS2 of this specification: no literal of the message of 5.5, no value of `RUN_LIST_SLACK`, no run of the list that ends RS10, and nothing about a run that appears between two answers of a walk (note 151.7 of 021). The stub never answers `internal`; a daemon can, for a document that it cannot read. (Text of 159: from the merge of 159 the stub answers `internal` in one case, ID3 of 159: a command that creates a run finds `RUN_ID_TRIES` addresses taken. A test of a client names the constant and not its value.) The stub answers `run_show` of an unusable address with `not_found`; a daemon may answer `internal` for a run whose documents are damaged.
- **161.** The run pages read `run_list` and `run_show`, which this task serves. A view that wants the newest runs asks again without `after` (021, the note for the clients); a page of the list can come without a run and with a `next`, and the view then reads on. A run that was listed can be `not_found` when it is opened (113, section 12). The log view needs 158; the notes of 015, section 10 and of 112, N7 that name you are passed to 158 for the fixtures and stay yours for what a page shows.
- **155.** Nothing of this task implements or freezes a rule of the reload. A workflow that a reload removes keeps its runs, like one that a delete removes (RG6): nothing ties a run to a record (D4). Your part of the unit cases of RU1 is the row of `daemon_reload`, and RU3 means that you write no number of `await` into the search of the source.
- **157.** You are planned beside this task without a shared file: see the note for the main session.
- **200 to 203.** The stub states runs and runs nothing. Two things of yours show through it. The shapes that the builders give (D3): a scheduled run has `scheduled_for` equal to the end of its interval and is started by the daemon; a manual run and a rerun are started by a user. And `test-cases.md` has nine runs that are written to look like yours, with guesses where you have not decided: a step that waits for a retry inside a run that is `running`, a lost step inside a run that needs attention, the `detail` of a timeout, and the empty interval of a manual run of a workflow without a schedule. One of the nine, the run of `nightly-sync`, is not written to look like yours: it holds every member of the two views at once, among them a resume request after a cancel request in a run that is `running` (FS4). If you decide otherwise, the fixtures of the clients follow; no frozen case of this task depends on such a guess, because the stub compares none of it.
- **210, 211.** Nothing in this task. 159 models the limit on parallel runs and needs your decisions on the interval of a manual run.
- **024.** If you add a member to `Attempt`, the stub builds an `Attempt` in one place: add the member there and a setter to `AttemptSeed`. No test of this task writes a Rust literal of an `Attempt`; the JSON texts of `test-cases.md` hold the members of today, and a member that is left out when it is absent changes none of them.
- **300.** Every row of 12.1 that names you, unless a task takes them before you (the note for the main session). Two of them read together: 110, section 12 says that a `ReadStateError` of `run_show` is `internal`, and 113, section 12 says that a run can be removed between two reads of one request, so `workflow_copy` can answer `CopyMissing` after `run_state` gave the state; that case is `not_found` and no fault. Keep 154, M2: no file of the crate `pero` names `pero_api::stub`.
- **The contracts owner.** Nothing is asked. The cases of this task hold, through the stub, six of the nine places that 013, code review 1, finding 5 found unguarded: `reused_from` and `retry_at` of a step view, the members that a detail takes from the context, the summary of a run that has not ended, the cancel request that another request follows, and the order of addresses with one run id (FS4). A fault in one of them now fails a frozen test of this task, though not one of 013. Of the other three, the search `" "` of a log request is passed to 158, and `command_path(" x ")` and the message of an empty body are about no run command and stay in the backlog of 013.

### 12.1 Every note that a merged specification addresses to “151”, and where it goes

Found by a search of every file under `tasks/` and of `docs/open-questions.md` for “151” (`notes.md`, “Design 2”). “300” stands for the code that answers the run commands of the daemon from the state store: 300, or a task of its own before it if the person decides so (A12). A task named after “stays named” was named beside 151 by the note itself.

| Source | The note, in short | Goes to |
| --- | --- | --- |
| 013, section 11, “151”, and the coverage table of its `test-cases.md` | The stub keeps B4 to B20 and the table of the run commands, with a test for every cell | 151: B4 to B6 and B8 to B11, the rows of `run_list` and `run_show` (sections 4 and 7). 158: B12 to B20 and the row of `run_log`. 159: the four other rows. B7 is kept by no stub (section 7) |
| 013, section 11, “151 to 153” | Bytes that the mask of the wrapper holds back are not in the log until the stream goes on (015, F6.8): a prompt stays cut short for a follower | 158, for a fixture; 152 and 153 stay named |
| 013, design review 2, finding 22 | The message of the `not_found` of B13 is true of a log that was removed and of one that never was | 158 for the stub; 300 |
| 013, code review 1, finding 5 | Nine places of the run views and requests that its frozen tests do not guard | 151: six (FS4). 158: the search `" "`. The backlog of 013: two |
| 015, section 10, “151 to 153 and 161” | The text of an entry may hold escape sequences and control characters; a note comes with a position below the one that was sent, and the position alone is no key; joined entries give the line back | 158, for its fixtures; 152, 153 and 161 stay named |
| 016, B21, B31 to B33 and section 11 | `run_list` without a space; a run keeps its copy after an apply; a delete leaves the runs; a pause stops no run and refuses no `run_start` | 151: RC3, RH2, RL9, cases 33 to 35. 159: everything about `run_start` |
| 020, A19 | “203 owns lost steps and the resume, 151 the commands, 212 the recovery” | 159: `run_resume` and `run_cancel` of the stub. 300, with 203 |
| 020, section 4 | The backend of the skeleton stands in for the run commands, which 151 builds “against a stub engine, inside `pero-api`”, and 300 removes it | Nothing to carry: this task and its two parts are in `pero-api`, and the backend of the skeleton is 300’s |
| 101, section 10, and its open question, “151 and 200” | A parameter value given at the start can hold a NUL; `check_value` does not refuse it; refuse it before the environment is built | 159: `run_start` and `run_rerun` of the stub. 200 stays named. 300 |
| 011, D10 | The API checks an override at the start with `ParamDef::check_value` | 159 |
| 110, section 12, “150, 151” | `run_show` is `run_state`, `run_context`, `workflow_copy` and `step_states`; no run state is `not_found`, a `ReadStateError` is `internal`; `create_run` has returned before the start is answered; a taken id gives a new id | 300. 159: the run exists before the answer, and the entropy counts past a taken address |
| 110, A10 | A state file that cannot be used is an error that names the file; what such a run becomes is for the task that reads it (212, 151) | 300 |
| 110, design review 1, finding 8, passed on by 150, section 12 | An address from `active_runs()` can have no run, and one damaged document fails a whole list. Recommended: a list leaves such an entry out and the backend logs it; `run_show` of a damaged run is `internal` | 300. The stub shows the first half as an unusable address (D6, RL7) and answers `run_show` of it with `not_found`, tagged *shown* (RH3) |
| 111, section 12 | `run_list` needs 114; `run_show` needs 110 alone | 300 |
| 112, N1 to N6, and D14 with A2 | The command calls `validate` and the access check before the store; the three ways of reading; the codes; the daemon’s log; a cut read; the size of an answer | 300. 158 keeps for the stub what does not need a file: N2, N3 and N6 |
| 112, N7, “151 and 161” | A step that reuses an earlier run has no attempt, and its log is `not_found`; the store does not follow `reused_from` | 158 for the stub; 300; 161 stays named |
| 112, the open question of its development 1 | A missing log of an ended attempt is `not_found` before the position is looked at: “For 151 the call is then `not_found` and not `invalid`” | 158 for the stub; 300 |
| 112, N4 and “Passed on to 151” | The search text may be a value that must not be logged | 300. 158 says that a stub logs nothing |
| 112, A8, and code review 1 | A note whose `bytes` is near the largest number spoils the positions: a follower can be given the same entries without end; `NoNote` is `internal` | 158: the check of a seed refuses such a log. 300 |
| 112, A13 | A tail that is full by the count of entries is still flagged as cut, which costs the command its other way of reading | 300 |
| 113, section 12, “151, 212 and the dashboard” | A run can disappear between a page of the list and the request for it, and between two files of one request (`CopyMissing`; `NoRunContext` in `unlisted`): all of it is “not found” and no fault | 300, for `run_show` and `run_log`. Nothing for a stub: it removes no run, and an answer is one step. 152, 153 and 161: a listed run can be `not_found` |
| 114, section 12, “151-api-runs”, items 1 to 5, and A10 | A request becomes a query; `unlisted` and `foreign` are logged without a flood; a cut page; the cost of a page; a run can be shown that is not listed | 300. The stub forms the scope as item 1 says (RL2, RC3, RL10) |
| 021, section 12, notes 151.1 to 151.4 and 151.6, and A4 | One page of the store is sent as it is; the checks on a forward read; a cut tail; what is logged of a run that cannot be used | 300. The stub answers as a daemon that follows 151.1 would (D7) |
| 021, note 151.5 | A stub seed that produces cut answers | 151 for `run_list` (RL6; cases 23 to 29 and 58). 158 for the forward read of a log |
| 021, note 151.7 | No test and no seed expects a run that starts between two answers of a walk to be absent or present | 151 (RL8, FS2). 159, whose commands create such runs. 152 and 153 |
| 140, section 1 | Writing an audit record is for the tasks that write state (151, 221, 222) | 159: `started_by` and `by`, from `Admitted::identity`. 300 for the daemon |
| 140, sections 8 and 14, “151, 154” | `admit` with `AccessMap` over the seed | Done by 154 (its D2) and kept here (RC4) |
| 150, section 12, “151”, and A11 | The server limits no answer: an answer of `run_log` stays within its `LogBudget`; no command waits for an event; following is a new request with `after` | 158 for the stub; 300. Here: RG4 for the two commands |
| 150, section 12 and code review 1 | The helpers `until`, `rest` and `exchange` wait without a bound; new unit tests bound their waits | 151: RU2. 158, 159 and 155 likewise |
| 154, section 12, “151”, with N1 to N3, Q10 and A8 | Replace N1 for the run commands; add the runs through new functions; a seed without runs behaves as before; “151 may let a run change a load” | 151: RG1 and RG6; no run changes a load. 158 and 159 for their commands; 159 keeps Q10 |
| 156, section 12, “151”, and its table of rules | An apply and a delete touch no run; the tests of 016, B31 and B32 with runs “are yours” | 151: cases 33 and 34. 159: `run_start` of a deleted workflow |
| 156, code review 1 | The estimates of the next stub tasks should count on the double for tests | 151 (section 11); 158, 159 and 155 |
| 156, code review 2, finding 13 | The search of the source pins two numbers and trips over comments | 151: RU3. 158, 159 and 155 then write no number |

For the board, one clause for each of the two new lines, to be put after its scope:

- **158-api-stub-run-log:** carries the notes for “151” about the log (`tasks/151-api-runs/spec.md`, section 12, the note for 158, and 12.1): 013, section 11 and 015, section 10 (bytes that the mask holds back, escape sequences, a note below the position that was sent); 013, design review 2, finding 22 (the message of the `not_found` of B13); 112, N2, N3, N6 and N7, its open question on a missing log (`not_found` before the position) and A8; 150, section 12 with A11 (an answer within its `LogBudget`, and no command waits).
- **159-api-stub-run-changes:** carries the notes for “151” about a start and a request (`tasks/151-api-runs/spec.md`, section 12, the note for 159, and 12.1): 101, section 10 (a NUL in a parameter value, with 200); 011, D10 (`ParamDef::check_value`); 110, section 12 (the run exists before the answer, and a taken id gives a new id); 020, A19 (the resume and the cancel of a run that needs attention); 140, section 1 (who is recorded as the one who started a run); 156, section 12 (`run_start` of a deleted workflow); 154, Q10; 021, note 151.7.

## 13. Assumptions

Recorded in `docs/open-questions.md`, section `151-api-runs`, with the same numbers. A1 and A12 are marked there for the person, and A8 names the question of 114 that it depends on.

- A1. The task is split: `run_log` goes to 158-api-stub-run-log and the four changing commands go to 159-api-stub-run-changes; 152 depends on both.
- A2. Runs do not execute in the stub. A run is what the test stated, and only `Stub::set_run`, and from 159 on the four changing commands, change one.
- A3. A run is built through `RunSeed`, `StepSeed` and `AttemptSeed`; a test writes no literal of a state document, and the stub builds no step result.
- A4. `RunSeed::new` gives a run that the schedule started for the interval it is given; `manual` and `rerun` give the two other shapes.
- A5. A run carries its own copy and is tied to no accepted workflow.
- A6. The check of a seed gets two steps for runs and no more; a run that contradicts itself is accepted.
- A7. A seed can hold an unusable address: in no answer of `run_list`, `not_found` for `run_show`, a candidate of the list with and without `active`.
- A8. `run_list` of the stub is the page of 114 in memory with the slack 2, and a finished run is no candidate with `active` true. It rests on assumption A2 of 114.
- A9. The message of `not_found` for a run is the stub’s own.
- A10. The acceptance tests are a new target, `api_stub_runs`.
- A11. The unit tests that name the served commands are rewritten, and the search of the source compares its two counts with each other and skips comment lines.
- A12. The run commands of the daemon over the state store are not this task; their notes go to 300 until the board gives them a task. Section 12.1 lists them.
- A13. `Stub::set_run` compares the new run with nothing and can replace an unusable address.
