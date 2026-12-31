# 032-contracts-run-source-root: specification

Design pass 1, iteration 1. Every number, text and list below that is called measured was measured on a prototype of the change, built on main 40cd2fb; `notes.md` has the commands.

## 1. Scope

The line of the board: “the source root that a run started with is written into a document of the run, so that a resume in the same daemon and an adoption after a restart find it (016 design review 2, finding 4: a run under way must not lose or change its source root when the workflow record changes or is removed). Whether the member lies in the run context (written once; the file a step reads, so a step would see it) or in the run state is for its design. The 200 specification, iteration 2, states what the engine needs of it.”

**The background in three sentences.** A working directory that starts with `./` is relative to the source root of the workflow, which the accepted workflow record holds (`AcceptedWorkflow::source_root`). The record changes with every accepted version and can be removed, while a run goes on, is resumed by a person or is adopted by a restarted daemon. A run has no place for the root it started with, so the engine could keep it only in memory, and a run without a run task has lost it (200, design review 1, finding 2).

**What this task builds.**

- One optional member of `pero_contracts::state::RunContext`: `source_root: Option<String>`, declared last. The store of `pero-state` carries it as it carries every member: no line of its product code changes (decision D8).
- The one line `source_root: None,` in every complete literal of `RunContext` in the workspace: nine in four crates and ten in frozen acceptance files, and one line of an expected value in case 44 of 012 (sections 9 and 11).
- Five places of the specification of 012 (section 8).
- The answer to section 11.2 of the specification of 200, row by row (section 13).

**Out of scope.**

- **Engine code.** 200 writes the member and reads it (its R5, R11 and W2). The stub backend of `crates/pero/src/backend.rs` gets the line that the compiler asks for and nothing else (decision D9).
- **Every other type of the contracts.** `RunState`, `AcceptedWorkflow`, `RunSummary`, `RunDetail` and every request and answer of the API stay as they are. No answer carries the member (decision D10).
- **`pero-state`.** No type, no method and no file of the layout changes.
- **A setter of the stub of `pero-api`,** an environment variable for the member, and a check of the text (decisions D9, D11, D4).
- **A new format version.** The run context stays at version 1 (decision D5, section 7).
- **Which root a rerun gets.** A rerun is a new run with a context of its own; 203 decides.
- **The notes of 221, section 12** for a contracts task that passes by (016, B31, B32 and Q13). They stay with 022 or 025, as 024 and 030 left them; this task is on the path that the engine waits for.

## 2. Decisions

| # | Topic | Choice | Follows from |
| --- | --- | --- | --- |
| D1 | Which document | The run context, `RunContext`. The run state stays as it is | Concept “Parameters, context and variables” (what the context file is); 012, S15 and the comment of the type (“What a run was started with. Written once”); 110 (the store writes a context once); 200, section 11.2 and its design review 2, section 4. Reasons below. Assumption A1 |
| D2 | Name, type and form | `source_root: Option<String>`: the name and the type of the member of the record. It is left out when it is `None`, and `null` reads as absent. No base type | `CLAUDE.md`, “Contracts” (a field that may be absent is an `Option` that is left out when empty; `null` reads as absent) and “Paths” (a path in a contract type is a `String`); 012, S22. One word in the record and in the run |
| D3 | Place in the type | Declared last, after `vars`, so it is written as the last member of the document | 012, F3 (members in the order of declaration): a context without the member gives the bytes it gave before, and no member moves. As 019 and 024 placed theirs |
| D4 | What the type checks | Nothing. Every text is read and written as it is: also the empty text, a text that is no absolute path, and control and format characters | 012, S6 (plain data; the tasks that write the files keep the rules) and V7 (a text kept as it is); 200, section 11.2 (“the engine copies and does not judge”). The record is as plain; what an apply may send is 016’s rule. Assumption A5 |
| D5 | Format version | The run context stays at version 1 | 012, S2 as 019 reworded it: this task is merged before 300-assembly, the member is optional, and every context written before it reads as the same value. Section 7. Assumption A2 |
| D6 | Builds that do not know the member | A build from before this task answers `ReadError::Invalid` for a context that holds the member. No rule is added | `CLAUDE.md`, “Serialization” (unknown fields are rejected); 012, S3 with the parenthesis of 019. Section 7. Assumption A3 |
| D7 | Who sets the member, and what it means | The daemon, once, when it creates the run: the text of `AcceptedWorkflow::source_root` of the record that the run is created from. It never changes. Absent means that the record had none. 200 builds it | `CLAUDE.md`, “Design rules” (the working directory and the source root; steps survive a restart; after a restart the daemon reads only the active run markers); 016 design review 2, finding 4; 200, R5, R11, W2. Statements M1 to M6. Assumption A4 |
| D8 | Nothing outside the contracts crate but the lines the compiler asks for | No change of `pero-state`, of `NewRun` or of a store method. One line per complete literal of `RunContext`, by the developer in `crates/` and by the acceptance test author in frozen files, and one line of an expected value of case 44 of 012 | 110, D3 (the store stores and returns whole documents); 012, S6 (public fields and no constructors); 024, D9. Measured; sections 9 and 11. Assumption A9 |
| D9 | The two stubs | The stub backend of `crates/pero` and `RunSeed::new` of the stub of `pero-api` write `None`. No function is added to the stub | The smaller change; the frozen texts of 151 hold no member; 024 design review 1, section 4 (a change in another crate that the compiler does not force is a task of that crate). Reasons below. Assumption A6 |
| D10 | Who shows it | No answer of the API. `RunSummary` and `RunDetail` do not change | 013, V2 and V4 (the views take named members of the context); concept “Spaces and sources” (“the run view show[s] the full path each step resolved to”), which `StepView::invocation` already does. Assumption A7 |
| D11 | No environment variable | This task defines none; a step that wants the root reads the context file | Concept “Parameters, context and variables” (“The most used values are also passed as separate environment variables”): the source root is not one of them. 200, V5. Assumption A8 |
| D12 | The texts of 012 | 012 holds the member in place, with a pointer paragraph and a mark at each of four more places. No other specification is edited | As 019 and 024 did it for 012. Section 8. Assumption A10 |

**Why the run context and not the run state (D1).**

1. **It is the document of the start.** 012 defines the context as “what a run was started with”, and its members `workflow_version`, `workflow_hash` and `vars` (“the variables of the space as the run started”) are facts of the same kind: what was true of the workflow and of the space when the run was created, kept for the whole run. The source root that the run started with is one more.
2. **Written once, by construction.** `RunStore::create_run` writes the context, and the store interface has no method that writes a context a second time (110). “Never changes” then needs no discipline of any writer. In the run state every writer would have to carry the member unchanged: the three state writes of 200, the cancel request of 204, the resume of 203 and the stub engine of `crates/pero` until 300. One writer that builds the state anew drops it, and the loss shows only when a later step with a `./` working directory starts.
3. **Every reader already holds it.** The engine holds the context of a run for the environment of every step (200, V4). A daemon that adopts a run must read the context anyway: `RunStore::workflow_copy` takes the context, because the hash of the copy is there.
4. **The cost is no higher.** For the context the compiler names two sites of product code outside the contracts crate; for the run state the design review 2 of 200 found three, one of them in the stub engine. The frozen files are of the same kind either way.

**The context against the concept.**

- **What the concept lists.** “At start the daemon puts a context file into the run folder: id, workflow version, scheduled time, actual start time, interval, attempt number, who started it and how, and parameters with overrides.” The source root is not in the list. 012 already added the hash and the space variables (S15). This member is one more addition, and it is an assumption (A1).
- **A step can read it.** “A step gets its path in PERO_CONTEXT_FILE.” The value is no secret, and a step learns nothing that it could not read before: the concept states as a known limitation that “every step runs as the daemon’s operating system user, so a step can read files on disk”. The accepted workflow record in the data root holds the same text, the step state holds the resolved working directory, and a step whose working directory starts with `./` runs inside the root.
- **“Secret values never appear in … state files.”** A secret value is a value of the secret provider. The path of a clone is none.
- **A reader of the run folder.** “Reading run folders directly is fine.” A person or an agent who reads the folder sees which root the run uses, beside the resolved path of each started step. It serves what the concept wants of the run view: “it is always clear which copy of an application ran”.
- **The source root of an applied workflow** is a path of the developer’s clone, and the concept says of it: “This works while the developer is on the same machine”. The member makes that path visible in one more file of the same machine and adds no new limit.

**The context against the later waves** (`docs/later.md`, read for compatibility only).

- **The archive** reads “state and context files” and lists what it keeps: for each step the working directory, and no source root. The member adds nothing to the archive; a later wave that wants it finds it in a file the archive already reads.
- **The backup** copies the state files of finished runs. The context is one of them, and the member is a path, not a secret.
- **“Take over run”** passes the state of a run to another machine. A context that travels then names a path of the first machine, as `Invocation::workdir` of every started step already does. The second wave has to give the source root of an applied workflow “another solution” for the network port anyway; an optional text does not stand in its way.
- **A rerun, a run for a period and `run_after`** create runs, each with a context of its own.
- **Another state store** keeps the documents whole (110, D3), so the member travels with the context.

**Why the stubs write `None`, and why the stub of `pero-api` gets no setter (D9).**

1. **The stub backend has no record.** `crates/pero/src/backend.rs` reads the workflow file from the folder of the space and runs “one step with id, run and timeout, and nothing else”. It knows no accepted workflow record, and no step that it runs has a working directory. `None` is the only value it can give.
2. **The frozen tests of 151 fix `None` for a seed.** They compare the context of a `RunSeed` with JSON texts that hold no such member, and `RunSeed::new` takes no record. With `None` those texts and every answer of the stub keep their bytes (measured: `api_stub_runs` and `api_stub_log` pass unchanged).
3. **No test of a client could use a setter.** No answer of the API carries the member (D10), so a seed with it and a seed without it give the same answers. 151, D2 says that the builders have “one function for every member”; for this member it is read as it already reads for the hash and the version, which only `RunSeed::new` sets.
4. **The ruling on 024.** Its design review 1 admitted the setter of `AttemptSeed` because 151 asked 024 for it, and added: “Not a precedent. A contracts task that wants a change in another crate that the compiler does not force, without such a note in the approved specification of that crate, records a task.” No specification of `pero-api` asks for this one, and no task is recorded, because nobody needs it. 151, section 5.7 lets a later task add the function.

## 3. Who writes the member, who reads it

| Step | Who | What | Task |
| --- | --- | --- | --- |
| 1 | The daemon | Accepts a workflow and records its source root in the accepted workflow record | 111, 221, 222 (unchanged) |
| 2 | The engine | Creates the run: reads the record once and copies its `source_root` into `RunContext::source_root` of the context that it hands to `RunStore::create_run` | 032 (the place), 200 (the copy: R5) |
| 3 | The store | Writes `context.json` with `to_json` of the context it is given, once | 110 (unchanged) |
| 4 | The engine | At every start of an attempt, resolves the working directory with the member of the context that it holds for the run | 200 (W1, W2), 137 |
| 5 | The engine and the recovery | For a run that is resumed or adopted, in the same daemon or a later one: `RunStore::run_context(run)` gives the context with the member | 203, 212 |
| 6 | A step, a person, an agent | May read the member in the context file | None |

**What exists after which merge.**

- Today: the record has the source root, and a run has it nowhere.
- After this task: the context has a place for it. No build of `pero` fills it, because the binary has the stub backend (D9, M6).
- After 200: the engine of `pero-engine` writes and reads it. The binary still has the stub backend.
- After 300: the binary has the engine of 200. From then on a context without the member is the context of a run whose record had no source root.

## 4. Interface

### 4.1 `pero_contracts::state::RunContext`

The type after this task, in `crates/pero-contracts/src/state/run.rs`. Only the last member, its comment and its attribute are new; the comment of the type, the derives, `deny_unknown_fields`, the fourteen other members, their comments and their order stay.

```rust
/// What a run was started with. Written once; a step gets its path in `PERO_CONTEXT_FILE`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunContext {
    /// The format version of the file.
    pub format: FormatVersion,
    /// The run.
    pub run_id: RunId,
    /// The space of the workflow.
    pub space: SpaceName,
    /// The workflow.
    pub workflow: WorkflowName,
    /// The version of the accepted workflow the run started from. The first version is 1.
    pub workflow_version: u32,
    /// The hash of that workflow file.
    pub workflow_hash: ContentHash,
    /// How the run was started, with the scheduled time of a scheduled run.
    pub trigger: Trigger,
    /// Who started it: the daemon for a scheduled run, the caller otherwise.
    pub started_by: Actor,
    /// The actual start time: when the daemon created the run.
    pub started_at: Timestamp,
    /// The interval the run covers. A rerun has the interval of the run it is based on.
    pub interval: Interval,
    /// 1 for a run that is not a rerun; for a rerun, the number of the run it is based on plus 1.
    pub run_attempt: u32,
    /// The value of every parameter of the workflow, by parameter name: the default, or the
    /// value the caller gave. Values are plain JSON.
    pub params: BTreeMap<String, serde_json::Value>,
    /// The names of the parameters whose value the caller gave.
    pub overridden: BTreeSet<String>,
    /// The variables of the space as the run started, by key, without the `PERO_VAR_` prefix:
    /// those of the daemon, of the parent space and of the space itself. Never a secret.
    pub vars: BTreeMap<String, String>,
    /// The source root the run started with, as an absolute path: `source_root` of the
    /// accepted workflow record that the run was created from, with its text unchanged. A
    /// working directory that starts with `./` is relative to it, for every step of the run,
    /// whatever becomes of the record afterwards. Absent when that record had none: the run
    /// then has no source root, and the record of a later moment is never read in its place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_root: Option<String>,
}
```

No other item of `pero-contracts` changes: no type, no function, no constant, no export. `src/state/mod.rs`, `src/lib.rs` and `src/api/` change in no line.

### 4.2 The JSON of a run context

Without the member, as before this task (C3 of 012):

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","workflow_version":7,"workflow_hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"alice"},"started_at":"2026-12-10T03:00:02.417Z","interval":{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"},"run_attempt":1,"params":{},"overridden":[],"vars":{}}
```

With the member (X2):

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","workflow_version":7,"workflow_hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"alice"},"started_at":"2026-12-10T03:00:02.417Z","interval":{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"},"run_attempt":1,"params":{},"overridden":[],"vars":{},"source_root":"/home/alice/src/portal"}
```

### 4.3 What the engine hands to the store, unchanged

`pero_state::NewRun { state: RunState, context: RunContext, workflow: Vec<u8>, steps: Vec<StepState> }`, `RunStore::create_run(&self, new: &NewRun)` and `RunStore::run_context(&self, run: &RunRef) -> Result<Option<RunContext>, ReadStateError>` are those of 110, unchanged. The engine sets `new.context.source_root` and calls `create_run`; a reader calls `run_context` and reads `source_root` of the value. Statements P1 to P3 say what the file store does with it today, and the test cases run them against the real store.

### 4.4 Errors and exit codes

No error type and no exit code is added or changed. A context that does not read gives the `ReadError` of 012.

## 5. Behaviour

Each statement is checked by the cases of `test-cases.md` that name it. E1, C1, C3, X1, X2, X3, T3 and D are the values and texts of section 6.

### Interface

- I1. `RunContext` has the public member `source_root` of the type `Option<String>`. A struct literal of `RunContext` names fifteen members, and `source_root` is the last one declared.

### Writing

- W1. A context whose `source_root` is `None` is written with the bytes it had before this task: the member is left out, and it is never written as `null`. `to_json` of E1 gives the text of E1 in 012, 753 bytes, and `serde_json::to_string` of C3 the line of C3 in 012, 449 bytes. No example of 012 changes.
- W2. A context whose `source_root` is `Some(text)` is written with the member `source_root` as the last member of the document, after `vars`. `to_json` of X1 gives exactly the 802 bytes of section 6, and `serde_json::to_string` of X2 the 488 bytes of section 4.2, which are the line of C3 with `,"source_root":"/home/alice/src/portal"` before the closing brace.
- W3. The text is written as JSON writes any string, and nothing of it is changed: the quotation mark and the backslash get a backslash, a control character below U+0020 is written as its escape (`\t`, `\n`, `\u001b`, `\u0000`), and every other character is written as it is, in UTF-8, letters outside ASCII and format characters such as U+202E included. `serde_json::to_string` of X3 gives exactly the 514 bytes of section 6.
- W4. `to_json` of a context whose `format` is not 1 answers `WriteError::WrongFormat { kind: "run context", found, expected: 1 }`, as before, also when the context holds the member.

### Reading

- R1. A context without the member reads with `source_root` `None`. So every run context that was written before this task reads as the value it read as before: `from_json` of the text of E1 gives E1, and of the line of C3 gives C3.
- R2. `"source_root": null` reads as `None`.
- R3. `source_root` with a JSON string reads as `Some` of that text, wherever the member stands among the members of the document, also before `format`; in a text with line feeds or with carriage returns and line feeds; and with or without the line feed at the end.
- R4. Every text is taken as it is. No pattern, no length and no form of a path is checked, nothing is trimmed and nothing is normalised (decision D4). The ten texts of the test cases are: the empty text; one space; `portal`; `./portal`; `/`; `/srv/pero/spaces/team/portal/`, with a slash at the end; ` /srv `, with a space at each end; the one character U+0000; the four letters `null`; and a text of 100 001 characters, a slash and 100 000 times `a`. Each reads as `Some` of exactly that text, and so does T3.
- R5. A value of the member that is neither a string nor `null` is an error: `RunContext::from_json` answers `ReadError::Invalid { kind: "run context", .. }` with a source, and reading the document with `serde_json::from_value` fails. The nine values of the test cases are `5`, `0`, `1.5`, `true`, `false`, `["/srv/pero/spaces/team/portal"]`, `[]`, `{}` and `{"path":"/srv/pero/spaces/team/portal"}`. A text has no second form that the reader accepts, so nothing is left open here as F15 of 012 leaves it open for an enum.
- R6. A string that is no text is an error too, with `ReadError::Invalid`: the escape of a lone surrogate, `"\ud800"`, and a byte that is not UTF-8 inside the string.
- R7. The member twice in one document is `ReadError::Invalid`, also when the first of the two is `null`.
- R8. A member that the type does not have stays an error, also one with a name near the new one: `sourceRoot`, `source`, `source_roots`, `root`, `source_file`, `workdir`. And the member has one place: `source_root` in a run state is unknown there, `ReadError::Invalid { kind: "run state", .. }`, and so is `source_root` inside `trigger` of a context.
- R9. The format is read first, as before (012, S3): a context with `"format": 2` answers `ReadError::Unsupported { kind: "run context", source: FormatVersionError::Unsupported { found: 2, newest: 1 } }`, whatever the member holds, and one with `"format": 0` answers `ReadError::Invalid`.
- R10. Reading hostile bytes returns an error and does not panic: each of the 801 prefixes of the text of X1 that are shorter than the text without its final line feed, and the text of X1 with the value of the member replaced by 100 000 opening and 100 000 closing brackets.
- R11. Round trips, both ways. For E1, X1, C3, X2 and X3, `from_json` of what `to_json` gives is the value. For the texts of E1 and of X1, `to_json` of what `from_json` gives is the text. For the lines of C3 and of X2, the same with `serde_json::from_str` and `serde_json::to_string`.

### Schemas

- S1. `schemars::schema_for!(RunContext)` gives a root with `"type": "object"` and `"additionalProperties": false`, a `required` list that holds exactly the fourteen members `format`, `run_id`, `space`, `workflow`, `workflow_version`, `workflow_hash`, `trigger`, `started_by`, `started_at`, `interval`, `run_attempt`, `params`, `overridden` and `vars`, and `properties` whose names are exactly those fourteen and `source_root`.
- S2. What the schema admits for the member is what the reader admits. A validator built from the schema accepts E1, C3, X1, X2 and X3, X1 with `null` for the member and X1 with the empty text for it; it refuses X1 with each of the nine values of R5, X1 with each of the six names of R8 added, and X1 without `vars`.
- S3. No other schema gains the name. The schemas of `RunState` and of `RunDetail` do not hold `source_root`, and neither the request schema nor the answer schema of any of the seven run commands (`run_list`, `run_show`, `run_log`, `run_start`, `run_rerun`, `run_resume`, `run_cancel`) names it.

Measured, and no statement: of the nineteen commands of `pero_contracts::api::COMMANDS`, the schemas that name `source_root` are the same eight on main and on the prototype, where it is the source root of a workflow record or of an apply: the answer schemas of `workflow_list`, `workflow_show`, `workflow_apply`, `workflow_delete`, `workflow_pause` and `workflow_resume`, and the request schemas of `workflow_check` and `workflow_apply`. No case fixes that list, because a task about another command may change it.

The shape of `properties.source_root` (section 10) and every `description` are not contract (012, statement S5 of its schemas).

### Meaning

These bind whoever writes or reads a run context. The types do not check them (012, S6), and 200 owns their tests (section 13).

- M1. The member is the source root that the run started with. The engine sets it when it creates the run, to `AcceptedWorkflow::source_root` of the accepted workflow record that the run is created from: `Some(text)` with the text unchanged, `None` for a record without a source root.
- M2. Absent means that this record had no source root. The run then has none, and a working directory that starts with `./` is refused (`pero_config::WorkdirError::NoSourceRoot`). Absent never means “read the current record”.
- M3. It is written once, with the run, in the context that `RunStore::create_run` gets, and it never changes: not when the record changes, gets a new version or is removed, not at a resume and not at an adoption after a restart.
- M4. Whoever resolves a working directory of the run takes the source root from this member and from nowhere else: the engine at every start of an attempt, and 203 and 212 for a run that is resumed or adopted, through `RunStore::run_context`.
- M5. The value is no secret, and a step may read it in the context file. No environment variable carries it (D11).
- M6. Until 300-assembly is merged, no build of `pero` sets the member: the binary has the stub backend, which reads no accepted workflow record (K2). In a context that such a build wrote, absence says nothing about a source root. From the merge of 300 on, M2 holds for every context that the daemon writes.

### Format

- F1. `RunContext::FORMAT` is `FormatVersion::V1` and `RunContext::KIND` is `"run context"`, as before. No constant of the eight other documents changes.
- F2. This task uses what S2 of 012 lets a contracts task do before 300-assembly is merged: it adds an optional member to version 1 of the run context, and every context written before the addition still reads, as the same value (R1). Main does not hold `tasks/300-assembly/spec.md` (checked at 40cd2fb; case 42 repeats the check).
- F3. A build from before this task reads every context that has no member, because its bytes are those that the older build writes (W1). For one that has the member, also as `null`, its `RunContext::from_json` answers `ReadError::Invalid`, the answer for an unknown field (012, S3, the parenthesis of 019). Measured with the types of main; section 7.

### The answers of the API

- V1. No answer of the API carries the member. `RunSummary::new` and `RunDetail::new` take from the context the members that V2 and V4 of 013 name, and `source_root` is not among them: for two contexts that differ only in the member each gives equal values, and `encode_response::<RunShowRequest>` gives the same bytes, the text D of section 6, which holds neither `source_root` nor the path.
- V2. No line of `crates/pero-contracts/src/api/` changes.

### The stub of `pero-api`

- B1. `pero_api::stub::RunSeed::new(run, version, yaml, status, interval)` holds a context whose `source_root` is `None`: the context of 151, RS1, with the fifteenth member absent. The functions of the builder leave it `None`, and no function is added to the stub.

### Through the store

No line of product code of `pero-state` changes (K4). These say what the file store of main does with a context that has the member.

- P1. `create_run` of a `NewRun` whose context has the member writes `context.json` with exactly the bytes of `to_json` of that context, so the member is the last line before the closing brace. `run_context` of that store returns the context, equal in every member.
- P2. Another store value over the same data root, which stands for the daemon after a restart, finds the run among `active_runs()` and reads the same context with `run_context`, without owning the run (110, Q2). `write_run_state` changes no byte of `context.json`.
- P3. For a context without the member, `context.json` holds no `source_root`: it has the bytes that main writes.

### The texts of 012

- Q1. `tasks/012-contracts-state/spec.md` holds the five texts T1 to T5 of section 8. Nothing else of the file changes, and no other specification is edited.

### Workspace

- K1. Outside `crates/pero-contracts/src/state/run.rs`, the product code and the unit tests of the workspace change by the lines of section 11 and by nothing else: one line `source_root: None,` per complete literal of `RunContext`, directly after the line of its `vars` member, with its indentation.
- K2. `crates/pero/src/backend.rs` sets the member of the context that it builds to `None`. The crate `pero` reads `source_root` of no record and of no context.
- K3. No `Cargo.toml` and no `Cargo.lock` changes. No dependency is added, removed or changed.
- K4. In `crates/pero-state` only four unit test files change, by one line each (section 11).
- K5. `scripts/check.sh` passes.

## 6. Examples

**E1** is example E1 of 012, a scheduled run of the workflow `portal-export` in the space `team`, with three parameters and two variables. Its `to_json` is the 753 bytes that 012 gives. **C3** is example C3 of 012, a manual run by `alice` with no parameters and no variables; its line is in section 4.2. **C1** is example C1 of 012, the run state of that run, queued:

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","status":"queued","started_at":"2026-12-10T03:00:02.417Z","requests":[]}
```

**X1** is E1 with `source_root: Some("/srv/pero/spaces/team/portal")`, the source of a folder-managed space. `to_json` gives these 802 bytes, the text below and one line feed. It is the text of E1 with one comma after the closing brace of `vars` and one more line:

```json
{
  "format": 1,
  "run_id": "2026-12-10T03-00-02Z_k7f2",
  "space": "team",
  "workflow": "portal-export",
  "workflow_version": 7,
  "workflow_hash": "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
  "trigger": {
    "kind": "schedule",
    "scheduled_for": "2026-12-10T03:00:00.000Z"
  },
  "started_by": {
    "kind": "daemon"
  },
  "started_at": "2026-12-10T03:00:02.417Z",
  "interval": {
    "start": "2026-12-09T03:00:00.000Z",
    "end": "2026-12-10T03:00:00.000Z"
  },
  "run_attempt": 1,
  "params": {
    "full_refresh": false,
    "limit": 250,
    "region": "eu"
  },
  "overridden": [
    "limit",
    "region"
  ],
  "vars": {
    "BUCKET": "exports",
    "PORTAL_API_URL": "https://portal.example/api"
  },
  "source_root": "/srv/pero/spaces/team/portal"
}
```

`serde_json::to_string` of X1 gives this line of 652 bytes:

```json
{"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","workflow_version":7,"workflow_hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","trigger":{"kind":"schedule","scheduled_for":"2026-12-10T03:00:00.000Z"},"started_by":{"kind":"daemon"},"started_at":"2026-12-10T03:00:02.417Z","interval":{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"},"run_attempt":1,"params":{"full_refresh":false,"limit":250,"region":"eu"},"overridden":["limit","region"],"vars":{"BUCKET":"exports","PORTAL_API_URL":"https://portal.example/api"},"source_root":"/srv/pero/spaces/team/portal"}
```

**X2** is C3 with `source_root: Some("/home/alice/src/portal")`, the clone path that an apply sent. Its line of 488 bytes is in section 4.2. `to_json` gives these 589 bytes, the text below and one line feed:

```json
{
  "format": 1,
  "run_id": "2026-12-10T03-00-02Z_k7f2",
  "space": "team",
  "workflow": "portal-export",
  "workflow_version": 7,
  "workflow_hash": "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
  "trigger": {
    "kind": "manual"
  },
  "started_by": {
    "kind": "user",
    "name": "alice"
  },
  "started_at": "2026-12-10T03:00:02.417Z",
  "interval": {
    "start": "2026-12-09T03:00:00.000Z",
    "end": "2026-12-10T03:00:00.000Z"
  },
  "run_attempt": 1,
  "params": {},
  "overridden": [],
  "vars": {},
  "source_root": "/home/alice/src/portal"
}
```

**T3** is a text of 30 characters and 39 bytes that holds two control characters, an escape character, a format character, letters outside ASCII, a quotation mark and a backslash. As a Rust literal, with every character outside printable ASCII as an escape:

```rust
"/home/zo\u{eb}/\u{30c7}\u{30fc}\u{30bf}/a\tb\nc\u{1b}[31m\u{202e}d\"e\\f"
```

**X3** is C3 with `source_root: Some(T3)`. `serde_json::to_string` gives 514 bytes: the line of C3 without its closing brace, a comma, the member below and a closing brace. The member as written has 64 bytes; as a Rust literal:

```rust
"\"source_root\":\"/home/zo\u{eb}/\u{30c7}\u{30fc}\u{30bf}/a\\tb\\nc\\u001b[31m\u{202e}d\\\"e\\\\f\""
```

So the tab, the line feed, the escape character, the quotation mark and the backslash are written as the escapes `\t`, `\n`, `\u001b`, `\"` and `\\`, and the five characters outside ASCII, U+202E among them, are written as they are. `to_json` of X3 gives 615 bytes. This document does not show the raw line, because U+202E turns the text around on a screen. **X3A** is the same value in ASCII only, which a reader takes as X3. It has 530 bytes: the line of C3 without its closing brace, a comma, this member of 80 bytes and a closing brace:

```json
"source_root":"/home/zo\u00eb/\u30c7\u30fc\u30bf/a\tb\nc\u001b[31m\u202ed\"e\\f"
```

**D,** the answer of `run_show` for the run of C3, running. The state is C1 with the status `running`. The workflow is `pero_workflow::parse` of this text, with a line feed after each of its seven lines:

```yaml
format: 1
name: portal-export
steps:
  - id: fetch
    workdir: ./loader
    run: echo hi
    timeout: 1m
```

`encode_response::<RunShowRequest>(&Ok(RunDetail::new(&state, &context, &workflow, Vec::new())))` gives the status 200 and these 575 bytes, for `context` equal to X2 and for `context` equal to C3 alike:

```json
{"run":{"space":"team","workflow":"portal-export","run_id":"2026-12-10T03-00-02Z_k7f2","status":"running","started_at":"2026-12-10T03:00:02.417Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"alice"},"interval":{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"},"workflow_version":7},"workflow_hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","run_attempt":1,"params":{},"overridden":[],"vars":{},"requests":[],"steps":[{"step":"fetch","needs":[],"status":"waiting","attempts":[]}]}
```

## 7. The format version, and builds that meet

**The run context stays at version 1.** S2 of 012, as 019 reworded it: “A contracts task that is merged before 300-assembly may add an optional member, a variant or an enum text to version 1 of any of the nine kinds of document, when every document written before the addition still reads, as the same value; it says so in its specification”. This specification says so:

- the task is merged before 300-assembly, which depends on it through 200 to 203, and main holds no `tasks/300-assembly/spec.md` (F2);
- the member is optional;
- every context written before the task reads as the same value (R1), and a value without the member is written with the bytes of before (W1).

The reasons for version 1 are those of 019, section 7 and of 024, section 7. It is the third use of the sentence.

**Where this case differs from 024: a step reads this file.** The step state is read by Pero alone. The context file is also read by the programs of a user, which the concept invites (“A step gets its path in PERO_CONTEXT_FILE”). Three things hold for them:

1. **No user has such a file yet.** Until 300-assembly the binary has the stub backend, which runs one plain step for the tests of the loop. The first context that a step of a user ever reads is written by a build that has this member. The rule of S2 protects files that exist, and none of a user exists.
2. **The addition is the mildest one.** A context without a source root has the bytes of before. One with a source root has one more member, at the end. A program that takes members by their names reads what it read before. Pero publishes no schema of the context (`CLAUDE.md`, “JSON Schema”: the workflow format and the inputs of commands), so no published text promised a closed list of members.
3. **From the merge of 300 on, an addition raises `format`,** as S2 says, and `format` is the first member of the file that a step reads.

What a step may rely on within one format version, for example whether it must pass over a member that it does not know, is not decided by the concept and not by this task. It is part of assumption A2, for the person.

**What meets what.** Measured with the types of main 40cd2fb on the texts that the prototype wrote (`notes.md`):

| The reader | The document | The result |
| --- | --- | --- |
| A build with this task, `RunContext::from_json` | Any run context written before the task | The value, with `source_root` `None` (R1) |
| A build from before this task, `RunContext::from_json` | A context without the member | The value: the bytes are those that the older build writes (W1) |
| A build from before this task, `RunContext::from_json` | A context with the member, also as `null` | `ReadError::Invalid`: “the run context is not valid: unknown field `source_root`, expected one of `format`, `run_id`, `space`, `workflow`, `workflow_version`, `workflow_hash`, `trigger`, `started_by`, `started_at`, `interval`, `run_attempt`, `params`, `overridden`, `vars`” |
| A client of the API, of any build | Any answer of a daemon of any build | As before: no answer carries the member (V1) |

**How the losing row comes about, and why it gets no rule.**

- **Nothing writes the member before 300-assembly.** Only the daemon writes a context, and the daemon of every build before 300 has the stub backend, which writes `None` (K2, M6). So a context with the member comes from a build with 300 or later, or from a test.
- **The row needs a rollback across the assembly:** a data root that a build with 300 wrote, and a daemon from before this task that reads it. Such a daemon is a development build that runs no step for a user. It cannot read the context of a run whose workflow had a source root: it does not list the run (013, B11), cannot show it and cannot adopt it.
- **A rule cannot help.** A rule of the contracts does not reach a build that is already built, and the one rule that would, passing over unknown members, is what `CLAUDE.md` forbids. 019, section 13 already asks 300, 301 and 232 that the instructions for an upgrade and a rollback say what to do; nothing is added to that note.

**If the person refuses version 1** (assumption A2 of 019, which covers this task): a contracts task raises `RunContext::FORMAT` to version 2 with the changes that 019, section 7 lists for the step result. The member, its name, its place and its meaning stay as they are here, and so does everything that 200 reads of it; a test of 200 takes the number from the constant of the type.

## 8. The changed texts of 012

Five places. The developer makes these edits after the design is approved. Line numbers are those of main 40cd2fb. Every old text below, and every line after which or before which something is added, occurs exactly once in the file (counted). The new text holds from the merge of 032.

**T1. The pointer.** A new paragraph directly under the paragraph of line 7 (“Task 024-contracts-attempt-log-stop added to this specification, …”), with an empty line before and after it:

```text
Task 032-contracts-run-source-root added to this specification, without a change of an existing member, of an example or of a format version: the member `source_root` of `RunContext` (S15, the code block of section 5.4 and the line under it, and D1). It is an addition that S2 lets a contracts task make to version 1 of the run context before task 300-assembly is merged. The old and the new text of each stand in section 8 of `tasks/032-contracts-run-source-root/spec.md`. This file holds the new text, and it holds from the merge of 032.
```

**T2. Decision S15** (line 59). Old:

```text
| S15 | Run context | The members the concept lists, and the space variables | Concept “Parameters, context and variables” |
```

New:

```text
| S15 | Run context | The members the concept lists, the space variables, and the source root that the run started with (text of 032: this last clause) | Concept “Parameters, context and variables”. For the source root assumption A1 of 032 |
```

**T3. The code block of section 5.4.** Directly after line 308, `    pub vars: std::collections::BTreeMap<String, String>,`, and before the closing brace of `RunContext`, six lines:

```text
    /// The source root the run started with, as an absolute path: `source_root` of the
    /// accepted workflow record that the run was created from, with its text unchanged. A
    /// working directory that starts with `./` is relative to it, for every step of the run,
    /// whatever becomes of the record afterwards. Absent when that record had none: the run
    /// then has no source root, and the record of a later moment is never read in its place.
    pub source_root: Option<String>,
```

**T4. A line under that code block.** A new paragraph between the closing fence of the code block of section 5.4 (line 318) and the heading `### 5.5 Step` (line 320), with an empty line before and after it:

```text
The member `source_root` of `RunContext` is of 032.
```

**T5. Statement D1, the row of `RunContext`** (line 693). Old:

```text
| `RunContext` | `format`, `run_id`, `space`, `workflow`, `workflow_version`, `workflow_hash`, `trigger`, `started_by`, `started_at`, `interval`, `run_attempt`, `params`, `overridden`, `vars` | none |
```

New:

```text
| `RunContext` | `format`, `run_id`, `space`, `workflow`, `workflow_version`, `workflow_hash`, `trigger`, `started_by`, `started_at`, `interval`, `run_attempt`, `params`, `overridden`, `vars` | `source_root` (of 032) |
```

S2 of the schemas of 012 (“`properties` whose names are exactly the required and the optional members of D1”) needs no edit: with T5 it says what S1 of this specification says. The examples E1, C2 and C3 of 012 stay as they are (W1).

**Texts that stay true and are not edited.**

- 013, V2 and V4 name the members that `RunSummary::new` and `RunDetail::new` take from the context. The new member is not among them, so both statements hold as they stand, and 013 gets no pointer.
- 110, D3, N3 and Q3: the store turns the context into bytes with `to_json`, compares the three names of the run, and returns the document whole.
- 151, RS1 lists the members of the context of a `RunSeed`. It is read with the fifteenth member absent (B1), as 151 and 158 were read after 024.
- 200 is not edited by this task. Section 13 is the answer to its section 11.2.

## 9. The frozen acceptance tests

### 9.1 What changes

Eleven lines in nine frozen files of nine closed tasks. The acceptance test author of this task makes them, with the new target, as changes that this specification review approves. Line numbers are those of main 40cd2fb.

| # | File under `tests/acceptance/tests/` | Task | Where | Old | New |
| --- | --- | --- | --- | --- | --- |
| 1 | `contracts_state/examples.rs` | 012 | In `document!(RunContext, …)`, line 73, the list of the optional members | `    []` | `    ["source_root"]` |
| 2 | The same | 012 | In `e1_filled()`, the literal that begins at line 319, after line 335, `        vars,` | Nothing | `        source_root: None,` |
| 3 | The same | 012 | In `bare_context()`, the literal that begins at line 508, after line 522, `        vars: BTreeMap::new(),` | Nothing | `        source_root: None,` |
| 4 | `skeleton/harness.rs` | 020 | In case 38, the literal that begins at line 214, after line 230, `        vars: BTreeMap::new(),` | Nothing | `        source_root: None,` |
| 5 | `state_runs/support.rs` | 110 | In `context()`, the literal that begins at line 213, after line 229, `        vars: BTreeMap::new(),` | Nothing | `        source_root: None,` |
| 6 | `state_logs/support.rs` | 112 | In `context()`, the literal that begins at line 282, after line 298, the same `vars` line | Nothing | `        source_root: None,` |
| 7 | `state_prune/support.rs` | 113 | In `context()`, the literal that begins at line 799, after line 815, the same `vars` line | Nothing | `        source_root: None,` |
| 8 | `state_history/support.rs` | 114 | In `context()`, the literal that begins at line 323, after line 339, the same `vars` line | Nothing | `        source_root: None,` |
| 9 | `state_commands/support.rs` | 117 | In `context()`, the literal that begins at line 987, after line 1003, the same `vars` line | Nothing | `        source_root: None,` |
| 10 | `ops_prune/support.rs` | 230 | In `context()`, the literal that begins at line 1589, after line 1605, the same `vars` line | Nothing | `        source_root: None,` |
| 11 | `ops_wire_prune/support.rs` | 233 | In `context()`, the literal that begins at line 251, after line 267, the same `vars` line | Nothing | `        source_root: None,` |

Line 1 replaces one line and keeps its four spaces. Each of the ten added lines has the indentation of the `vars` line above it, eight spaces. `cargo fmt --check` accepts the eleven lines as they stand here (measured).

**One expected value of a frozen case changes, with line 1.** Case 44 of 012 (“the schema of a document is a closed object with the members of D1”) compares the names in `properties` of the schema of each document, as a set, with the required and the optional members that `examples.rs` lists for it. With line 1 it expects the property `source_root` for the run context. The change is right: case 44 tests D1 and S2 of 012, and T5 amends D1. After the line, the entry reads:

```rust
document!(
    RunContext,
    texts::E1,
    e1,
    [
        "format",
        "run_id",
        "space",
        "workflow",
        "workflow_version",
        "workflow_hash",
        "trigger",
        "started_by",
        "started_at",
        "interval",
        "run_attempt",
        "params",
        "overridden",
        "vars"
    ],
    ["source_root"]
);
```

Lines 2 to 11 change no expected value: they build the values that the cases built before, and those values are written with the bytes of before (W1).

### 9.2 Why none can be avoided

- Lines 2 to 11. Rust refuses a struct literal that does not name every field, and 012 gives the documents no constructor and no default (decision S6). These ten are all the complete literals of `RunContext` under `tests/acceptance/`. Any member of `RunContext`, whatever its name and type, breaks them.
- Line 1. Case 44 compares the names in `properties` of the generated schema with its lists. A member that is in the type is in the schema.

A design that changes no frozen line puts the root outside the two documents that `create_run` writes: a document of its own in the run folder. That is a tenth kind of state file, a method of the store and a file of the layout, for one text. The run state is no way out either: complete literals of `RunState` stand in frozen files of the same targets (200, design review 2, finding 2; the same search for `RunState` has 47 hits in 22 files at 40cd2fb).

### 9.3 What does not change, and how it was measured

The prototype was built on main 40cd2fb: the member, and `source_root: None,` at every site that the compiler named. `cargo test --workspace --locked --no-fail-fast` then ran 3 929 tests: 3 928 passed and one failed, case 44 of 012. With line 1 the target `contracts_state` passes with its 50 tests, and the whole workspace passes: 3 929 tests and no failure, the scratch probe of the design not counted. So:

1. **The compiler names nineteen sites,** and no other: the nine of section 11 in `crates/` and the ten of lines 2 to 11.
2. **One frozen test fails,** and line 1 is its whole change.
3. **Every other frozen target passes unchanged,** among them those that hold a context or an answer built from one: `skeleton` (43 tests), `state_runs` (76), `state_logs` (67), `state_prune` (73), `state_history` (62), `state_commands` (66), `ops_prune` (93), `ops_wire_prune` (47), `contracts_api` (85), `api_stub_runs` (40), `api_stub_log` (42) and `contracts_attempt_log_stop` (39). The texts of 012 (E1, C2, C3) and the answers that 013, 151 and 158 compare hold no member, and a value without it is written as before (W1).
4. **No frozen test stores a schema** or compares a description; case 44 is the only one that lists the properties of `RunContext`.
5. **The unit tests** of `pero-contracts` (164), `pero-api` (105), `pero-state` (151) and `pero` (33) pass with the lines of section 11.

### 9.4 A site that appears later

The lists of 9.1 and of section 11 are those of main 40cd2fb. The search is `grep -rnE '(^|[^A-Za-z])RunContext \{' crates tests --include='*.rs'`. At 40cd2fb it has 41 hits in 21 files: the nineteen complete literals; two literals with `..`, in `tests/acceptance/tests/state_runs/creating.rs` (line 123) and `tests/acceptance/tests/contracts_state/strictness.rs` (line 351), which a new field does not break; the declaration of the type; and nineteen function signatures. The harness under `tests/acceptance/src/` has no hit. The design review 2 of 200 counted a literal of `RunContext` in eleven files of nine frozen targets: they are the nine files of 9.1 and the two with `..`.

The branches in flight were searched, each against 40cd2fb. `task/200-engine-core` (e8d493b) changes only its task folder and `docs/open-questions.md`. `task/030-contracts-reload-open-points` (04d56f5) holds its design and its acceptance tests: a new target and lines in `api_stub_reload` and `contracts_api_workflows_daemon`; no line that it adds names `RunContext`, the search has the same 41 hits there, and it touches none of the nine files of 9.1. `task/028-platform-link-walk` has no commit of its own. So none adds a site.

This specification approves the same change for every complete literal of `pero_contracts::state::RunContext`, wherever it appears before the merge: one added line `source_root: None,` directly after the line of the `vars` member, with its indentation. The acceptance test author repeats the search at the freeze, and whoever updates the task branch with main repeats it. A new site in `crates/` gets the line from the developer (K1). A new site in a frozen file gets it from the acceptance test author, and the main session records the new commit; it is no new finding against this design. Nothing else is covered: a second expected value, or a frozen test other than case 44 that fails, comes back to specification review. The compiler is the last word: a literal that the search misses fails with a missing field.

### 9.5 For the freeze check of the main session

The files under `tests/acceptance/` that this task adds or changes are: every file of the new folder `tests/acceptance/tests/contracts_run_source_root/`, and the nine files of 9.1. `tests/acceptance/Cargo.toml` and `Cargo.lock` do not change: Cargo finds the new target by its folder, and the crate already lists `pero-contracts`, `pero-api`, `pero-state`, `pero-workflow`, `serde`, `serde_json`, `schemars`, `jsonschema` and `tempfile` (the prototype of the target built without a change of the manifest).

Between the acceptance step and the development the whole acceptance crate does not compile on this branch, because the ten literals name a field that does not exist yet. That is the usual state of a contracts task before its code (019, section 9.5; 024, section 9.5).

## 10. The published schemas

**What changes.** The schema that `schemars` generates for `RunContext` gains the property `source_root`; measured, it is:

```json
{"description":"The source root the run started with, as an absolute path: `source_root` of the\naccepted workflow record that the run was created from, with its text unchanged. A\nworking directory that starts with `./` is relative to it, for every step of the run,\nwhatever becomes of the record afterwards. Absent when that record had none: the run\nthen has no source root, and the record of a later moment is never read in its place.","type":["string","null"]}
```

Its `type` is that of `properties.source_root` in the schema of `AcceptedWorkflow`. The list `required` does not gain the name, and `additionalProperties` stays `false`. With the property set aside, the schema generated from the new type equals, as a JSON value, the schema that main generates (measured against the schema of main 40cd2fb). The shape is shown for the reviewer; S1 to S3 say what is contract.

**What Pero publishes.** `CLAUDE.md`, “JSON Schema”, names it: the workflow format and the inputs of API and MCP commands. `RunContext` is in neither, and no schema of a command gains the name (S3). No schema is stored in the repository, and none is written by hand.

## 11. Ownership, files and dependencies

The task owns the run context contract, in the crate `pero-contracts`. It may touch these files and no other. Line numbers are those of main 40cd2fb.

| File | Who | What |
| --- | --- | --- |
| `crates/pero-contracts/src/state/run.rs` | Developer | The member with its comment and its attribute, after line 141; in the unit tests of the file, `source_root: None,` in the literal of `context()` that begins at line 169, after line 187; the cases of kind U |
| `crates/pero-api/src/stub/runs.rs` | Developer | The line, in the literal of `RunSeed::new` that begins at line 311, after line 327. Product code |
| `crates/pero-api/src/tests.rs` | Developer | The line, in the literal that begins at line 533, after line 549 |
| `crates/pero-state/src/file/tests.rs` | Developer | The line, in the literal that begins at line 124, after line 140 |
| `crates/pero-state/src/file/history/tests.rs` | Developer | The line, in the literal that begins at line 215, after line 235 |
| `crates/pero-state/src/file/logs/tests.rs` | Developer | The line, in the literal that begins at line 77, after line 93 |
| `crates/pero-state/src/file/prune/tests.rs` | Developer | The line, in the literal that begins at line 350, after line 370 |
| `crates/pero/src/backend.rs` | Developer | The line, in the literal of the stub backend that begins at line 245, after line 259. Product code |
| `crates/pero/src/tests.rs` | Developer | The line, in the literal that begins at line 202, after line 216 |
| `tasks/012-contracts-state/spec.md` | Developer | T1 to T5 of section 8 |
| `tests/acceptance/tests/contracts_run_source_root/**` | Acceptance test author | The new target |
| The nine files of section 9.1 | Acceptance test author | The eleven lines |
| `tasks/032-contracts-run-source-root/**`, and the section `## 032-contracts-run-source-root` of `docs/open-questions.md` | Every role, its own files | |

Each of the nine lines in `crates/` stands directly after the line `vars: BTreeMap::new(),` of its literal, with its indentation: twelve spaces in `run.rs` and in `backend.rs`, sixteen in `stub/runs.rs`, eight in the six others.

**What must be in this pull request for the workspace to build, and what needs nothing.**

| Crate | Changes | Why |
| --- | --- | --- |
| `pero-contracts` | The member, and one line in its unit tests | The task |
| `pero-api` | Two lines: one of product code in the stub, one in a unit test | The compiler |
| `pero-state` | Four lines, all in unit tests. No product code | The compiler. The store builds no `RunContext`: it writes the one it is given and returns the one it reads (P1 to P3) |
| `pero` | Two lines: one of product code in the stub backend, one in a unit test | The compiler. The crate `pero` is otherwise untouched, and case 67 of 233, which reads its source, passes with the two lines (measured) |
| `pero-acceptance` | The eleven frozen lines and the new target | The compiler and case 44; this task’s tests |
| `pero-wrapper`, `pero-workflow`, `pero-config`, `pero-access`, `pero-platform`, `pero-ops`, `pero-preflight`, `pero-engine`, `pero-scheduler`, `pero-dashboard` | Nothing | None builds a `RunContext` (the search of section 9.4) |
| `crates/pero-dashboard/ui/` | Nothing | It holds no type of a run |

The lines outside `crates/pero-contracts/` are in crates that this task does not own. They are allowed because the workspace does not build without them, and they are held to K1: one line per literal and nothing else. This task has no exception to that.

Not touched: every `Cargo.toml`, `Cargo.lock`, `CLAUDE.md`, `src/lib.rs`, `src/state/mod.rs` and `src/api/` of the contracts crate, every file of product code of `pero-state`, `crates/pero/src/engine.rs`, the specifications of 013, 016, 019, 024, 110, 151, 158 and 200, and the test cases of 012.

**Dependencies.** None is added, removed or changed. No technical decision of `CLAUDE.md` is touched.

**The size.** Small: seven lines of product code in the contracts crate, two single lines of product code in two stubs, seven single lines in unit tests of four crates, unit tests in one file, five places of one specification, one new acceptance target and eleven frozen lines. One pull request.

**The order of the work.** The acceptance test author writes the new target and makes the eleven lines. The developer adds the member, the lines of K1 and the unit tests, makes the edits of section 8, runs `scripts/check.sh` and writes in `notes.md` what was done. The comment lines of the member stay as 4.1 gives them; the longest has 93 columns, and `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` accept the prototype (measured).

## 12. Split, and what is left to other tasks

**No split.** The task is one short pull request.

**No new task is proposed.** What follows is already on the board: 200 writes and reads the member (section 13), and 203 and 212 read it for a run that is resumed or adopted (section 14).

## 13. Section 11.2 of 200, row by row

The specification of 200, iteration 2, is approved against the member of this task (its design review 2, finding 7), and its section 11.2 is a requirement for this design. It is met as written; nothing of R5, R11, W2 or of the cases of 200 has to follow this design.

| Row of 11.2 | What 200 needs | Here |
| --- | --- | --- |
| The member | `source_root`, an `Option<String>` that is left out when absent; no base type | D2, section 4.1, W1 |
| The value | `AcceptedWorkflow::source_root` of the record that the run was created from, text unchanged; every text that the record accepts, control and format characters included | D4, M1, R4, W3; X3 shows one such text through the type and through the file store |
| Absent | The record had no source root; never “look at the current record” | M2, and the comment of the member |
| Written | Once, by the engine, as a part of what it hands to `RunStore::create_run` | The place is the run context, `NewRun::context` (D1, section 4.3, P1) |
| Never changes | Not when the record changes or is removed, not at resume or adoption | M3. The store has no method that writes a context again |
| Read by | The engine at every start of an attempt; 203 and 212 through the store | M4. `RunStore::run_context`, also from a later store value over the same data root (P2) |
| May a step see it | Yes; 200 needs neither | It is in the file a step reads (M5). No environment variable (D11), as V5 of 200 has it |
| Not needed | A change of `format`, of `NewRun`, of a store method; a member in `RunSummary` or in an API answer | None of them is made (D5, D8, D10) |

**The place.** The run context, which 200 prefers and its design review 2 agrees with. In the words of R5 of 200, “the document that 032 gives it to” is the run context, and what case 96 of 200 says for the run state does not arise.

**Two remarks on the last paragraph of 11.2,** which is a pointer and no statement of 200 (its design review 2, finding 2). It names `engine.rs` of `crates/pero` among the files with a literal: for the run context that file has none, and the list of section 11 is the compiler’s. And the frozen acceptance files are those of section 9.1.

**What a test of 200 writes.** A literal of `RunContext` names fifteen members. The context of a workflow without a source root has `source_root: None` and the JSON of before; one with a source root has the member as its last, as X1 and X2 show.

## 14. Notes for other tasks

### 200-engine-core

- Section 13. Nothing of the approved design changes.
- The member takes every text (D4). What the engine does with a root that does not exist or is no folder is the lookup of 137 and 200’s own statements, not this contract.

### 203-engine-rerun-attention and 212-scheduler-recovery

- A run that is resumed or adopted has its source root in `RunStore::run_context(run)`: `source_root` of that value, `None` for no root. Do not read the workflow record for a run that exists (M2, M4): the record may have changed or be gone.
- The context is read without owning the run and by any store value over the data root (P2), so a restarted daemon reads it after the active run markers and before it takes the run.
- A rerun is a new run, and `create_run` writes its context once. Whether its `source_root` is that of the run it is based on or that of the record at that moment is 203’s decision; this contract allows both.
- A context that a build from before 300-assembly wrote never has the member (M6). Such a run is one of a development build.

### 201, 202, 204, 210, 211

Nothing changes. A command of a hook or of a notification has a working directory too; whoever resolves it for a run takes the root from the same member of the same context (M4).

### 300-assembly, 303 and 304

- 300 replaces the stub backend with the engine of 200; the line of K2 goes with the stub. From the merge of 300 on, the binary sets the member (M6), and an addition to a state document raises its format version (012, S2).
- 303 answers `run_list` and `run_show` with `RunSummary::new` and `RunDetail::new`, which do not take the member (V1). 304 starts a run through the engine, which copies the root (200, R5).
- Nothing beyond the note of 019, section 13 for the instructions on an upgrade and a rollback.

### 151, 158, 159 and the stub of `pero-api`

- Nothing changes for 151 and 158: the context of a seed has no member (B1), and every answer keeps its bytes.
- 159: a run that a command of the stub creates is a `RunSeed`, so its context has `source_root` `None` unless 159 decides otherwise. No answer shows the member, so no client can tell. If a test of the stub ever needs a seed with the member, 151, section 5.7 lets the task add a function to the builder; this task adds none (D9).

### 152-cli, 153-mcp, 161-dashboard-pages

Nothing to show: no answer carries the member. The resolved working directory of a started step is `StepView::invocation`, as before.

### `pero-state` (110, 112, 113, 114, 117) and `pero-ops`

Nothing changes. The store writes and returns a context whole, and no product code of the cleanup names the context.

### 111, 221, 222 and 016

The accepted workflow record is unchanged. If 016, Q13 ever gives the source root of an apply a rule, the rule binds what the record holds; the run copies the text of the record as it is.

### The acceptance test author

- The eleven lines are exactly those of section 9.1. Record line 1 in `notes.md` as what it is: the expected set of optional members of case 44 of 012 for the run context.
- Repeat the search of section 9.4 at the freeze. The compiler is the last word.
- The crate does not compile until development (section 9.5). The scratch probe of the design, with every expected value of `test-cases.md` as an assertion that passed on the prototype, is in `target/design1-032/ws/tests/acceptance/tests/probe_032/main.rs`, as long as the scratch folder is there. It is scratch and not a test to copy file by file: write the target from the test cases.
- Copy the texts from sections 4.2 and 6. The text of X1 has 802 bytes with its line feed, so case 22 has 801 prefixes.
- Write T3 and the member of X3 with the escapes of section 6, so that no source file holds the raw character U+202E.
- Keep to one complete literal of `RunContext` in one helper, and build the values of the cases from it with `..`.
- Cases 30 to 33 need one temporary folder each and nothing else on the disk: `tempfile::tempdir()`, with its path resolved once. No case moves a clock or starts a process. Write the helper that polls a future once in the new target; do not use the support file of another target.

### The main session

- The freeze of this task covers every file of `tests/acceptance/tests/contracts_run_source_root/` and nine files of closed tasks (section 9.5): `contracts_state/examples.rs` (012; three lines, among them the expected value of case 44), `skeleton/harness.rs` (020), `state_runs/support.rs` (110), `state_logs/support.rs` (112), `state_prune/support.rs` (113), `state_history/support.rs` (114), `state_commands/support.rs` (117), `ops_prune/support.rs` (230) and `ops_wire_prune/support.rs` (233), one line each. The nine files reach main with 032. So for these files the new freeze commit is the commit of the acceptance step of 032, in the row of each task that names one of them: the nine tasks above, and 019 and 024, whose rows name some of the same files.
- A session in flight that writes a new complete `RunContext` literal before 032 is merged will need the line of 9.4 when it meets 032. Today no branch has one. 200 writes its tests after the merge, and 030 is about the reload answer.
- 200 may go to step 2a when 032 is merged; sections 4 and 13 are all it reads of this task.
- `docs/open-questions.md`: the section of this task stands directly after the section of 024, which it continues in the use of S2, and not at the end of the file, so that it merges with the sections that 200 and 030 add at the end.
- For the person: A1 and A2.

## 15. Assumptions

Each is recorded in `docs/open-questions.md` under `## 032-contracts-run-source-root`. A1 and A2 are for the person.

- A1. **For the person.** The source root that a run started with is a member of the run context, `source_root`, which the concept’s list of the context file does not name. A step, and anybody who reads the run folder, can read it. It is no secret, and a step can already read every file of the daemon’s user. The other choice is the run state: the file a step is pointed at would not hold the path, and every writer of the run state would have to carry the member (decision D1).
- A2. **For the person, with A2 of 019 and of 024.** The run context stays at format version 1, by the sentence that 019 put into S2 of 012 and that the person has still to confirm. This is its third use, and the first for a file that steps read. If the person refuses it, the run context becomes version 2 (section 7). What a step may rely on within one format version is not decided.
- A3. A build from before this task does not read a context that holds the member, and no rule is added for that. Before 300-assembly no build writes the member, so the pair needs an assembled Pero on the writing side and a development build on the reading side (decision D6, section 7).
- A4. The daemon sets the member once, when it creates the run, to the text of the record’s source root; it never changes; absent means that the record had none, and never “read the current record” (decision D7, M1 to M4). 200 builds and tests it.
- A5. The type checks nothing of the text: not that it is an absolute path, not that it is not empty, not its characters (decision D4). The record is as plain, and the rule for what an apply may send is 016’s.
- A6. The stub backend of the binary and the stub of `pero-api` write `None`, and the stub gets no setter. Until 300-assembly no build of `pero` sets the member, and absence says nothing (decision D9, M6).
- A7. No answer of the API carries the member. The run view shows the resolved working directory of each started step, which is what the concept asks of it; the root itself is in the run folder (decision D10).
- A8. No environment variable carries the member (decision D11).
- A9. The lines `source_root: None,` outside the contracts crate and in frozen files of 012, 020, 110, 112, 113, 114, 117, 230 and 233 are part of this task, and so is one line of an expected value: the set of optional members that case 44 of 012 expects for the run context (decision D8, section 9).
- A10. 012 gets five marked places; no other specification is edited (decision D12, section 8).

**Not verified.**

- `scripts/check.sh` was not run on the prototype: its parts were, apart from the build of the dashboard (`cargo check --workspace --all-targets`, `cargo test --workspace`, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`), on macOS only. No Linux run.
- The acceptance cases are written as assertions of a scratch probe that passed on the prototype, not as the target. The unit cases were not written.
- The edits of section 8 were not applied to a copy. Each old text and each line that an edit names was counted to occur once.
- No engine exists that writes the member. M1 to M6 are the meaning that 200 builds; here they are tested only as far as the type and the store carry a value (P1 to P3).
- What an older build answers was measured with the types of main in a scratch program, not with a built `pero` binary. No `pero` binary was started by hand.
