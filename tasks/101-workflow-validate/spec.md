# 101-workflow-validate: layer 1 validation of a workflow that was read

Design pass 1, iteration 1.

Task 102-workflow-cron changes statements of this specification (G1, D18, G5, O1, M1, M3, M4, section 5.11, X3 and the last bullet of section 7). They are listed in section 5.10 of `tasks/102-workflow-cron/spec.md` and hold from the approval of that specification. In this file only the number in M4 was corrected, from 346 to 349.

## 1. Scope

The board line: crate `pero-workflow`; layer 1 validation: step ids, dependencies and cycles, the required timeout, parameter defaults against their types, the content hash. It depends on 100-workflow-parse, which is merged.

100 answers one question, “is this text a `Workflow` value?”, with one fault. This task answers the next one, “can this `Workflow` run?”, with every fault it finds, in a fixed order. It adds to the crate:

- `validate`, which takes a `Workflow` value and returns its faults as typed errors;
- `check_bytes`, which reads the bytes of a file, validates what was read and returns the content hash with the result: the whole of layer 1 in one call;
- the conversion of a fault of reading and of a fault of validation into the finding of the API, `pero_contracts::api::CheckFinding`.

Out of scope:

- The cron expression and the time zone of `schedule`: task 102. Section 5.12 says where its faults go.
- Everything that needs a space: secrets, variables, pools, working directories, programs, schema files (layer 2) and probes (layer 3): task 220.
- The order in which steps run: task 200. Section 5.11 says what it may rely on.
- The workflow version, the accepted copy and the audit record: the state store of 111 and tasks 221 and 222. The version is not a YAML field and no function of this crate knows it.
- Wiring into the daemon. `crates/pero` keeps calling `pero_workflow::parse`; the tasks that build the real backend (220, 221, 222, 300) switch to `check_bytes`.
- The fields of the second and third waves: the reader of 100 already refuses them (100, K2), so no such field reaches a `Workflow` value.

### 1.1 Who judges what

The upper rows are what 100, section 1.1, handed to this task, with the limits and the NUL character that the board added; nothing of it is left open. The lower rows are what this task hands on.

| Subject | Judged here | Left to |
| --- | --- | --- |
| No step at all; more steps than the limit | S1, S2 | |
| Two steps with one id | S3 | |
| A `needs` entry that names no step, the step itself, or one step twice | N2 to N4 | |
| A cycle | Y1 to Y4 | |
| An empty or blank `run` or `probe` | C1, C2 | |
| A command without a timeout, or with `0s` | T1 to T3, Z1 | |
| A `default` that does not match `type`; `choices` on another type than `choice`, or none on a `choice` | P1 to P6 | |
| A name twice in `vars`, `secrets` or `choices` | V1, C5, P3 | |
| A NUL character in a text that is handed to the operating system | C3, P3, P4 | |
| The content hash | F1 | |
| `schedule.cron`, `schedule.timezone` | | 102 |
| The shape of a path in `workdir`, `check.file`, `check.schema`: empty, absolute, with `..` | | 200 resolves, 220 reports |
| Whether a secret, a variable, a pool, a folder, a program or a schema file exists | | 220 |
| A name that stands in `vars` and in the `secrets` of a command; a name such as `PATH` or one that starts with `PERO_` | | 200, which builds the environment |
| A parameter value given at the start of a run | | 151 and 200, with `ParamDef::check_value` |
| The size of a value and of the whole environment | | 200 |

## 2. Decisions

- D1. Validation takes the `Workflow` value and never the text (100, section 1.1). A fault therefore names a step, a parameter or a field, and no line.
- D2. Validation reports every fault, not the first, in a fixed order, so that the same bytes give the same faults in the same order (016, B26 and its note for 101). A person who runs `pero check` and an agent through MCP fix a file in one round. Assumption A1.
- D3. The order follows 016, B26: faults about no single command first, then the faults of the commands in the order of `commands` of B27. Inside both groups the order is the order of the fields of the contract types, which is also the order of the format draft of the concept.
- D4. A fault is a typed error, `ValidationError` (`CLAUDE.md`, “Errors”). The finding of the API is the contract type `CheckFinding` of 016; this crate converts into it and defines no finding type of its own. 016’s table says that 101 needs no type of 016; using `CheckFinding` and `StepKey` here keeps the decision “which key has a fault” in one place, and 220 does not have to derive it again.
- D5. The `Display` text of a fault about a command starts with the key of the command, as the `Display` of a `CheckFinding` does, because an error names the offending value (`CLAUDE.md`, “Errors”). `message()` is the text without the key, which is the `message` of the finding (016, B28: the command is in `step`).
- D6. A message is one sentence, starts in lower case, has no full stop at the end, names the offending value and holds no secret value (016, B28; `CLAUDE.md`, “Errors”). It has at most 400 characters, as a message of 100 (100, M4), which is under `MAX_MESSAGE_CHARS` of the API.
- D7. What a message repeats of the file is bounded: names in full, which their types bound at 64 characters, and at most 64 characters of a `default` or of a choice, through Q of 100, M3. A message never repeats `run`, `probe`, `workdir`, `check.file`, `check.schema` or a `description`. A workflow file holds no secret value by the design rule, so what is repeated is not secret; the bound keeps a finding short. Assumption A7.
- D8. Every command needs a timeout: a step (concept, “Steps”, “Reliability”: “Timeout for every step, required”), a hook command (concept, “Workflow hooks”: “ordinary steps with a command and a timeout”) and a notification command, which 011 gives the same type and the same `Workflow::hook_timeout`. A command has one when it sets `timeout` or the workflow sets `defaults.timeout`.
- D9. A timeout of `0s` is refused (100, section 1.1): it would end a command the moment it starts. A zero `defaults.timeout` is a fault of its own, once, also when no command uses it. Assumption A5.
- D10. A NUL character is refused wherever the text is handed to the operating system: `run` and `probe` become an argument of `sh`, `workdir`, `check.file` and `check.schema` become paths, and a `default` and a choice become the value of an environment variable. None of the three can hold a NUL, so such a workflow could not start its step; layer 1 says so before a run does (board note from 100, design review 1, finding 5). Assumption A4.
- D11. Every other control character may stand in these texts. A command is a script: line breaks and tabs are ordinary, an escape character is legitimate in a `printf`, and the operating system takes all of them in an argument, a path and a variable. A `description` may hold anything: it is shown, never run. Whoever prints such a text must escape it (section 10).
- D12. A workflow has at most 1,000 steps, and each of the five lists of hook and notification commands at most 100 commands. The contracts set no limit, and a file at the limit of the reader holds over 11,000 steps. Every step of a run is a folder, state files and a process, every step is an entry of `run_show` and a node of the dashboard, and the daemon keeps what it needs of a workflow in memory under the lightness budget. Validation itself needs no limit: it does not recurse (D13). Assumption A2.
- D13. No function of validation calls itself. The cycle search releases the steps whose needs are met and follows one need at a time through a loop, so the depth of the dependency graph costs no stack (board note from 100, code review 1, finding 10).
- D14. The list of faults is cut at 100, with one more entry that says so. Without the cut a file at the limit of the reader could give tens of thousands of faults and an answer of megabytes. Assumptions A1 and A3.
- D15. The content hash is `ContentHash::of` over exactly the bytes that were checked (`CLAUDE.md`, “Hashing”). `check_bytes` returns it with the result, so no caller can hash other bytes than the ones it checked. It is there for a file that fails too, because the reload names a rejected file by its hash (016, B39).
- D16. Layer 1 is one answer: a file that does not read has exactly one finding, the fault of reading, and is not validated (100, O4 and section 11); a file that reads has the findings of validation (016, B25).
- D17. The crate exposes no order of the steps and no type that proves a workflow valid. 200 computes the order it needs; section 5.11 lists what a workflow without faults guarantees. A proof type would wrap a contract type that every other crate already passes around.
- D18. `validate` and `check_bytes` read no file, no clock and no environment, and they print and log nothing (`CLAUDE.md`, “Output and log”).

## 3. The crate: files and ownership

The task owns `crates/pero-workflow`. It adds modules beside `read.rs` and `error.rs`, for example `validate.rs` for the rules and `check.rs` for the file check; the split into files is the developer’s. `lib.rs` gets the exports of section 4 and a crate text that describes validation. `quoted` of `error.rs`, which is Q of 100, is reused and not copied. `crates/pero-workflow/Cargo.toml` does not change.

## 4. Interface

The crate exports these names at its root, beside those of 100 (`parse`, `parse_bytes`, `ParseError`, `Place`, `MAX_WORKFLOW_BYTES`), which do not change.

```rust
use pero_contracts::api::CheckFinding;
use pero_contracts::state::{CommandList, StepKey};
use pero_contracts::workflow::{ParamName, ParamType, ParamValue, SecretName, VarName, Workflow};
use pero_contracts::{ContentHash, StepId};

/// The most steps a workflow may have.
pub const MAX_STEPS: usize = 1_000;
/// The most commands that each of `on_success`, `on_failure`, `always`, `notify.failed` and
/// `notify.recovered` may have.
pub const MAX_LIST_COMMANDS: usize = 100;
/// The most faults that `validate` lists before it cuts the list.
pub const MAX_FAULTS: usize = 100;

/// The faults of a workflow, in the order of section 5.7. Empty when it has none.
pub fn validate(workflow: &Workflow) -> Vec<ValidationError>;

/// A text of a command that is handed to the operating system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextField {
    Workdir,
    Run,
    Probe,
    CheckFile,
    CheckSchema,
}

impl TextField {
    /// `workdir`, `run`, `probe`, `check.file` or `check.schema`.
    pub const fn as_str(self) -> &'static str;
}

impl std::fmt::Display for TextField; // writes `as_str()`

/// One fault of a workflow.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
    DuplicateVar { name: VarName },
    ChoicesNotAllowed { param: ParamName, kind: ParamType },
    NoChoices { param: ParamName },
    NulInChoice { param: ParamName, choice: String },
    DuplicateChoice { param: ParamName, choice: String },
    NulInDefault { param: ParamName, default: String },
    DefaultWrongType { param: ParamName, expected: ParamType, default: ParamValue },
    DefaultNotAChoice { param: ParamName, default: String },
    ZeroDefaultTimeout,
    NoSteps,
    TooManySteps { count: usize },
    DuplicateStepId { id: StepId, count: usize },
    Cycle { steps: Vec<StepId> },
    TooManyCommands { list: CommandList, count: usize },
    TooManyFaults,
    SelfNeed { step: StepId },
    UnknownNeed { step: StepId, need: StepId },
    DuplicateNeed { step: StepId, need: StepId },
    NulCharacter { step: StepKey, field: TextField },
    BlankRun { step: StepKey },
    MissingTimeout { step: StepKey },
    ZeroTimeout { step: StepKey },
    DuplicateSecret { step: StepKey, name: SecretName },
    BlankProbe { step: StepId },
}

impl ValidationError {
    /// The command that the fault is about: `StepKey::Step` of the field `step` for
    /// `SelfNeed`, `UnknownNeed`, `DuplicateNeed` and `BlankProbe`, the field `step` for
    /// `NulCharacter`, `BlankRun`, `MissingTimeout`, `ZeroTimeout` and `DuplicateSecret`,
    /// and `None` for every other variant.
    pub fn step(&self) -> Option<StepKey>;

    /// The message of M1, without the key of the command.
    pub fn message(&self) -> String;

    /// `CheckFinding { layer: CheckLayer::File, step: self.step(), message: self.message() }`.
    pub fn finding(&self) -> CheckFinding;
}

/// Layer 1 for the bytes of one workflow file: reads them, validates what was read and
/// returns the content hash with the result.
pub fn check_bytes(bytes: &[u8]) -> FileCheck;

/// What layer 1 says about the bytes of one workflow file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileCheck {
    /// `ContentHash::of` of the bytes that were checked.
    pub hash: ContentHash,
    /// The workflow, when the bytes read and the workflow has no fault.
    pub result: Result<Workflow, FileError>,
}

impl FileCheck {
    /// The findings of layer 1: none for `Ok`, and `FileError::findings` otherwise.
    pub fn findings(&self) -> Vec<CheckFinding>;
}

/// Why the bytes of a file are not a workflow that can run.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FileError {
    /// The bytes do not read as a workflow: the one fault of 100.
    Read(ParseError),
    /// The workflow that was read has faults: the list of `validate`, never empty.
    Invalid(Vec<ValidationError>),
}

impl From<ParseError> for FileError; // gives `FileError::Read`

impl FileError {
    /// One finding for `Read`, and one for every fault of `Invalid`, in their order.
    pub fn findings(&self) -> Vec<CheckFinding>;
}
```

The `Display` texts are those of M1, M2 and F4. The types are not `#[non_exhaustive]`. The field of a fault holds the offending value in full; only the `Display` text is bounded (M4).

## 5. Behaviour

Terms. A *command* is a step, or an entry of one of the five lists: `on_success`, `on_failure`, `always`, `notify.failed` and `notify.recovered`. The lists of an absent `notify` block are empty. The *key* of a step is `StepKey::Step(id)`; the key of the entry at position i, counted from 0, of a list is `StepKey::Entry { list, index: i }` with `CommandList::OnSuccess`, `OnFailure`, `Always`, `NotifyFailed` or `NotifyRecovered`. *Blank* is a text whose every character is white space by `char::is_whitespace`; the empty text is blank. NUL is the character U+0000.

In a list of names or texts, an entry is a *first entry* when no entry before it in the same list is equal to it, and a *second entry* when exactly one is. Texts are equal when they are the same characters: `a` and `A` differ.

### 5.1 General

- G1. `validate` and `check_bytes` are functions of their argument alone. The same argument gives an equal result every time.
- G2. Neither panics, whatever the `Workflow` value and whatever the bytes. This holds also for a value that no file can hold, for example one with a million steps that a test built by hand.
- G3. No function of the validation calls itself, directly or through another.
- G4. `ValidationError` and `FileError` implement `std::error::Error`, `Debug`, `Clone`, `PartialEq`, `Eq`, `Send` and `Sync` and are `'static`. `std::error::Error::source` is `None` for every `ValidationError` and for every `FileError`. `TextField` implements `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `std::hash::Hash` and `Display`. `FileCheck` implements `Debug`, `Clone`, `PartialEq` and `Eq`.
- G5. `validate` returns the faults that the rules of sections 5.2 to 5.6 name, in the order and with the cut of section 5.7, and nothing else. It looks at no other field: `format`, `name`, `description`, `concurrency`, `retries`, `grace`, `pool`, `safe_to_restart`, `notify.mode` and the `description` of a parameter play no part, and neither does `schedule` until 102 (section 5.12).

### 5.2 Variables and parameters

- V1. For every second entry of `vars`, in the order of these entries: `DuplicateVar { name }`. A name that stands three times is reported once.

The parameters are judged in the order of their names, which is the order of the map `params`. For one parameter with the name `param` and the definition `def`, the faults are, in this order:

- P1. `def.kind` is not `choice` and `def.choices` is not empty: `ChoicesNotAllowed { param, kind: def.kind }`. The choices of such a parameter are not looked at further.
- P2. `def.kind` is `choice` and `def.choices` is empty: `NoChoices { param }`.
- P3. `def.kind` is `choice`: for every entry of `def.choices`, in the order written: a first entry that holds a NUL gives `NulInChoice { param, choice }`; a second entry gives `DuplicateChoice { param, choice }`; a later entry gives nothing.
- P4. `def.default` is a text that holds a NUL: `NulInDefault { param, default }`, whatever the type.
- P5. `def.check_value(&def.default)` is `ParamValueError::WrongType`: `DefaultWrongType { param, expected: def.kind, default: def.default.clone() }`.
- P6. `def.check_value(&def.default)` is `ParamValueError::NotAChoice` and `def.choices` is not empty: `DefaultNotAChoice { param, default }`. With empty choices P2 has said it.

The reader decides what kind a `default` has (100, V8): `default: yes` and `default: 010` arrive as text, `default: 0x1F` as the number 31, `default: TRUE` as a boolean.

### 5.3 The steps and their needs

- Z1. `defaults.timeout` is `0s`: `ZeroDefaultTimeout`.
- S1. `steps` is empty: `NoSteps`.
- S2. `steps` has more than `MAX_STEPS` entries: `TooManySteps { count }`, where `count` is their number. Then no rule looks at the steps one by one: there is no `DuplicateStepId`, no `Cycle` and no fault with the key of a step. The five lists are judged as always.
- S3. For every id that more than one step has, in the order of the first step with that id: `DuplicateStepId { id, count }`, where `count` is the number of steps with the id.
- S4. An id *names* the first step, in the order of the file, that has it. The steps that share an id are still judged one by one, and their faults carry the same key.

For one step, the entries of `needs` are judged in the order written:

- N1. An entry that is neither a first nor a second entry gives nothing.
- N2. A first entry that is equal to the id of the step itself: `SelfNeed { step }`.
- N3. A first entry that is not the id of the step itself and that names no step: `UnknownNeed { step, need }`.
- N4. A second entry: `DuplicateNeed { step, need }`, whatever it names.

Here `step` is the id of the step that has the list, and `need` is the entry.

### 5.4 Cycles

- Y1. The graph. Step A has an *edge* to step B when `needs` of A holds, as a first entry, an id that is not the id of A itself and that names B (S4). The edges of a step are in the order of these entries. An entry of N2, N3 or N4 gives no edge.
- Y2. The search. Steps are *free* or not; at the start none is.
  1. Release: as long as there is a step that is not free and whose every edge leads to a free step, it becomes free. A step without edges is such a step.
  2. If every step is free, the search ends.
  3. Take the first step, in the order of the file, that is not free. Walk from it: from the current step go along its first edge, in the order of its edges, that leads to a step that is not free. After the release there always is one. Stop when the walk reaches a step for the second time.
  4. The steps of the walk from the first visit of that step up to the step before the second visit are a cycle. It gives `Cycle { steps }`: the ids of its steps, each needing the next and the last needing the first, starting with the step of the cycle that stands first in the file.
  5. The steps of the cycle become free. Continue with 1.
- Y3. The `Cycle` faults are in the order in which the search finds them. A `Cycle` has at least two steps and no step twice, and no step is in two of them.
- Y4. A workflow whose graph has a cycle gets at least one `Cycle`. The search does not list every cycle: steps that need each other in several ways give one `Cycle` for each loop that is still closed after the loops before it were set free. When a person removes the reported cycles, the next check reports what remains.

### 5.5 Commands

For a step, `own` is `step.timeout`; for an entry of a list it is the `timeout` of the entry. `shared` is `defaults.timeout`.

- C1. `run` of a command is blank: `BlankRun { step }` with the key of the command. A `run` that is only a shell comment is not blank.
- C2. `probe` of a step is present and blank: `BlankProbe { step }` with the id of the step.
- C3. A text of a command holds a NUL: `NulCharacter { step, field }` with the key of the command, once for each such text. The texts are `workdir`, `run`, `probe`, `check.file` and `check.schema` of a step, with `TextField::Workdir`, `Run`, `Probe`, `CheckFile` and `CheckSchema`, and `workdir` and `run` of an entry of a list. A text with a NUL is not blank.
- C4. No other character is a fault in these texts: a tab, a line break, an escape character and U+007F may stand in all of them. Nothing is a fault in a `description`.
- C5. For every second entry of `secrets` of a command, in the order of these entries: `DuplicateSecret { step, name }` with the key of the command. The same name in the `secrets` of two commands is no fault.
- T1. `own` is absent and `shared` is absent: `MissingTimeout { step }` with the key of the command.
- T2. `own` is `0s`: `ZeroTimeout { step }` with the key of the command, whatever `shared` is.
- T3. In every other case the timeout gives no fault of the command. When `own` is absent and `shared` is `0s`, the one `ZeroDefaultTimeout` of Z1 says what is wrong.
- H1. Each of the five lists with more than `MAX_LIST_COMMANDS` entries gives `TooManyCommands { list, count }`, where `count` is the number of its entries, and the entries of that list are not judged. The entries of every other list are judged by C1, C3, C5 and T1 to T3.

Nothing else is judged: `grace: 0s`, `retries.delay: 0s`, a timeout of many days, an empty or absolute `workdir`, and an empty `check.file` or `check.schema` are not faults of layer 1 (section 1.1).

### 5.6 The faults of one command

- K1. The faults of one step are in the order of the fields of a step: those of `needs` (N2 to N4, in the order of the entries), `workdir` (C3), `run` (C1, C3), the timeout (T1, T2), `secrets` (C5), `probe` (C2, C3), `check.file` (C3), `check.schema` (C3).
- K2. The faults of one entry of a list are in the order `workdir` (C3), `run` (C1, C3), the timeout (T1, T2), `secrets` (C5).

### 5.7 Order and the cut

- O1. The faults about no single command come first, in this order: V1; the faults of the parameters, parameter by parameter in the order of their names, each in the order P1 to P6; the place of 102 (section 5.12); Z1; S1 or S2; S3; the `Cycle` faults (Y3); the `TooManyCommands` faults in the order `on_success`, `on_failure`, `always`, `notify.failed`, `notify.recovered`.
- O2. The faults of the commands follow, command by command: the steps in the order of the file, then the entries of `on_success`, `on_failure`, `always`, `notify.failed` and `notify.recovered`, each list by position. The faults of one command are in the order of K1 and K2. This is the order of `commands` of 016, B27.
- O3. Let F1 be the list of O1 and F2 the list of O2. When they hold at most `MAX_FAULTS` faults together, `validate` returns F1 followed by F2.
- O4. Otherwise let k be the smaller of `MAX_FAULTS` and the length of F1. `validate` returns the first k faults of F1, then `TooManyFaults`, then the first `MAX_FAULTS` − k faults of F2: 101 entries. So `TooManyFaults` is the last of the faults about no single command, as 016, B26 orders them, and it stands first when F1 is empty.
- O5. An implementation may stop looking once the result is decided, but the result is the one of O3 and O4.

### 5.8 Messages

- M1. The message of a fault, and its key:

  | Variant | Key | Message |
  | --- | --- | --- |
  | `DuplicateVar` | none | `vars names the variable {name} more than once` |
  | `ChoicesNotAllowed` | none | `the parameter {param} has choices, and its type is {kind}: only a parameter of the type choice has choices` |
  | `NoChoices` | none | `the parameter {param} has the type choice and no choices` |
  | `NulInChoice` | none | `the parameter {param} lists the choice ` + Q(`choice`) + `, which holds a NUL character (U+0000) and cannot be passed to a step` |
  | `DuplicateChoice` | none | `the parameter {param} lists the choice ` + Q(`choice`) + ` more than once` |
  | `NulInDefault` | none | `the default of the parameter {param} is the text ` + Q(`default`) + `, which holds a NUL character (U+0000) and cannot be passed to a step` |
  | `DefaultWrongType` | none | `the default of the parameter {param} is ` + V(`default`) + `, and its type is {expected}` + H(`expected`) |
  | `DefaultNotAChoice` | none | `the default of the parameter {param} is the text ` + Q(`default`) + `, which is not one of its choices` |
  | `ZeroDefaultTimeout` | none | `defaults.timeout is 0s, and a timeout is at least 1s` |
  | `NoSteps` | none | `the workflow has no steps` |
  | `TooManySteps` | none | `the workflow has {count} steps, and a workflow has at most 1000` |
  | `DuplicateStepId` | none | `the step id {id} is used by {count} steps, and a step id is unique in a workflow` |
  | `Cycle` | none | `the steps need each other in a cycle of {n} steps: ` + C(`steps`) + ` (each needs the next)`, where n is the number of `steps` |
  | `TooManyCommands` | none | L(`list`) + ` has {count} commands, and a list of commands has at most 100` |
  | `TooManyFaults` | none | `more than 100 faults were found, and only the first 100 are listed` |
  | `SelfNeed` | `step` | `needs names the step itself` |
  | `UnknownNeed` | `step` | `needs names {need}, and the workflow has no step with that id` |
  | `DuplicateNeed` | `step` | `needs names the step {need} more than once` |
  | `NulCharacter` | `step` | `{field} holds a NUL character (U+0000), which cannot be passed to the operating system` |
  | `BlankRun` | `step` | `run has no command: it is empty or holds only white space` |
  | `MissingTimeout` | `step` | `no timeout is set: set timeout here, or defaults.timeout for the whole workflow` |
  | `ZeroTimeout` | `step` | `timeout is 0s, and a timeout is at least 1s` |
  | `DuplicateSecret` | `step` | `secrets names the secret {name} more than once` |
  | `BlankProbe` | `step` | `probe has no command: it is empty or holds only white space` |

  A name, a type and a field in braces is its `Display` text: a name as written, a type as `string`, `number`, `bool` or `choice`, a field as `TextField::as_str`. The numbers 1000 and 100 are `MAX_STEPS`, `MAX_LIST_COMMANDS` and `MAX_FAULTS`.

  - Q(v) is the function of 100, M3: the text in double quotes in the debug form of Rust, cut to at most 64 characters between the quotes, with `...` after the closing quote when it was cut. So a NUL is written `\0`, a line break `\n` and U+2028 `\u{2028}`.
  - V(default) is `the text ` + Q(text) for a text, `the number ` + the `Display` text of the `serde_json::Number` for a number, and `the boolean true` or `the boolean false`. So `default: 1.50` gives `the number 1.5` and `default: 0x1F` gives `the number 31`.
  - H(expected) is `: put the value in quotes to make it a text` for `string` and `choice`, `: a boolean is written true or false, without quotes` for `bool`, and nothing for `number`.
  - C(steps) is the ids joined with ` -> `: all of them when there are at most three, and the first three followed by `...` when there are more; then ` -> ` and the first id again. For three steps `a -> c -> b -> a`, for five `a -> b -> c -> ... -> a`. For an empty list, which `validate` never makes, C is the empty text.
  - L(list) is the path of the list in the file: `on_success`, `on_failure`, `always`, `notify.failed` or `notify.recovered`.
- M2. The `Display` text of a `ValidationError` is its message when it has no key, and otherwise the `Display` text of the key, a colon, one blank and the message: `fetch: run has no command: it is empty or holds only white space`, `on_failure.0: timeout is 0s, and a timeout is at least 1s`. So for every fault `fault.to_string()` is equal to `fault.finding().to_string()`.
- M3. A message repeats of the workflow only names, numbers and, through Q, at most 64 characters of a `default` or of a choice. It never repeats `run`, `probe`, `workdir`, `check.file`, `check.schema` or a `description`.
- M4. No `Display` text of a `ValidationError` has more than 400 characters, for every value of the type, also one built by hand. The longest that `validate` makes is a `Cycle` of more than three steps with ids of 64 characters: 349 characters.
- M5. No `Display` text holds a line break, another control character, U+2028 or U+2029.
- M6. Every `Display` text starts with a lower-case letter or a digit and does not end with a full stop.

### 5.9 The file check

- F1. `check_bytes(bytes).hash` is `ContentHash::of(bytes)`, for every byte string: one that reads, one that does not and the empty one. Nothing is normalised: a byte order mark or another line ending gives another hash.
- F2. `check_bytes(bytes).result` is `Err(FileError::Read(e))` when `parse_bytes(bytes)` is `Err(e)`; nothing is validated then. When `parse_bytes(bytes)` is `Ok(w)`, it is `Ok(w)` if `validate(&w)` is empty and `Err(FileError::Invalid(validate(&w)))` otherwise.
- F3. `FileError::findings`: for `Read(e)` one finding, `CheckFinding { layer: CheckLayer::File, step: None, message: e.to_string() }`; for `Invalid(faults)` the `finding()` of every fault, in their order. `FileCheck::findings` is empty for `Ok` and the findings of the error otherwise. So every finding of layer 1 has the layer `file`, a file that does not read has exactly one, and a file that reads has at most 101.
- F4. The `Display` text of `FileError::Read(e)` is the text of `e`, unchanged. The text of `FileError::Invalid(faults)` is `fault 1 of {n}: ` and the `Display` text of the first fault, where n is the number of faults; for an empty list, which `check_bytes` never makes, it is `an empty list of faults`.
- F5. As JSON a finding of validation has the members of 016: `{"layer":"file","step":"a","message":"needs names b, and the workflow has no step with that id"}`, and no `step` when the fault has no key.

### 5.10 Bounds

- L1. `validate` returns at most `MAX_FAULTS` + 1 faults, so layer 1 gives at most 101 findings of at most 400 characters.
- L2. The work of `validate` is bounded by the size of the value: every text is looked at a bounded number of times, and the search of Y2 makes at most `MAX_STEPS` walks of at most `MAX_STEPS` steps. Every file of at most `MAX_WORKFLOW_BYTES` bytes gives a result; the files of section 6.3 give the results named there.

### 5.11 What a workflow without faults guarantees

When `validate(&workflow)` is empty:

- W1. It has from 1 to `MAX_STEPS` steps, and each of the five lists has at most `MAX_LIST_COMMANDS` entries.
- W2. No two steps have the same id.
- W3. Every entry of every `needs` is the id of another step of the workflow, and no entry stands twice in its list.
- W4. The graph has no cycle: the steps can be put in an order in which every step stands after the steps it needs.
- W5. `workflow.step_settings(step).timeout` of every step and `workflow.hook_timeout(hook)` of every entry of the five lists is present and at least `1s`.
- W6. `run` of every command and every `probe` holds a character that is not white space. No `run`, `probe`, `workdir`, `check.file` or `check.schema` holds a NUL.
- W7. `vars` and every `secrets` hold no name twice. A parameter of the type `choice` has at least one choice, no choice twice and no NUL in a choice; every other parameter has no choices. For every parameter `def.check_value(&def.default)` is `Ok`, and a `default` that is a text holds no NUL.

### 5.12 The place of 102

- X1. 102 adds its faults of `schedule.cron` and `schedule.timezone` as new variants of `ValidationError` without a key. In the order of O1 they stand after the last fault of the parameters and before `ZeroDefaultTimeout`. They count toward the cut of O3 and O4 like every other fault.
- X2. 102 changes no variant, no message, no key and no order of this task, and it keeps the signatures of `validate` and `check_bytes`. Its messages follow M2 to M6.
- X3. Until 102 is merged, `validate` gives no fault for any `schedule`. No acceptance test of this task that compares a list of faults holds a `schedule` block (section 7), so 102 changes no frozen file of this task.

## 6. Examples

### 6.1 Documents

Files are Rust string literals.

- `HELLO` is the file of the skeleton: `"format: 1\nname: hello\nsteps:\n  - id: hello\n    run: echo hello > hello.txt\n    timeout: 1m\n"`. Its hash is `sha256:302c93dac5d8c33a7541589b049765967c7cf9e512d03856478ee77fcd144322`.
- `F(top, extra)` is `"format: 1\nname: w\n"` + `top` + `"steps:\n  - id: a\n    run: echo\n    timeout: 1m\n"` + `extra`. `top` holds whole lines of the workflow; `extra` holds whole lines of the step `a`, with four blanks, and after them whole lines of the workflow.
- `S(step)` is `"format: 1\nname: w\nsteps:\n  - "` + `step` + `"\n"`: one step, written as a flow mapping.
- `G(items)` is `"format: 1\nname: w\ndefaults: {timeout: 1m}\nsteps:\n"` and one line for every item. The item `id` gives `"  - {id: ID, run: echo}\n"`, and the item `id: n1 n2` gives `"  - {id: ID, run: echo, needs: [n1, n2]}\n"`, with the needs joined by a comma and a blank.
- `P(def)` is `F("params:\n  p: " + def + "\n", "")`: one parameter `p`.
- `MANY(n)` is `"format: 1\nname: w\ndefaults: {timeout: 1m}\nsteps:\n"` and the n lines `"  - {id: s{i}, run: echo}\n"` for i from 0 to n − 1.
- `LIST(list, n)` is `F("", "")` followed by `list + ":\n"` and n lines `"  - {run: x}\n"` for the three hooks, and by `"notify:\n  failed:\n"` or `"notify:\n  recovered:\n"` and n lines `"    - {run: x}\n"` for the two notification lists.
- `FULL` is the example of the concept without its `schedule` block:

```yaml
format: 1
name: portal-export
description: Daily data export from the portal
vars: [PORTAL_API_URL]

params:
  full_refresh:
    type: bool
    default: false
    description: Reload all data
  region:
    type: choice
    choices: [eu, us]
    default: eu

concurrency:
  max_runs: 1
  on_overlap: skip

defaults:
  timeout: 10m
  retries:
    attempts: 3
    delay: 30s
    backoff: 2

steps:
  - id: fetch
    workdir: tasks/portal
    run: uv run fetch.py
    secrets: [PORTAL_TOKEN]
    probe: uv run fetch.py --check
    check:
      file: result.json
      schema: schemas/fetch.schema.json

  - id: decide
    needs: [fetch]
    workdir: tasks/portal
    run: uv run decide.py
    timeout: 1m

  - id: scrape
    needs: [decide]
    workdir: tasks/agent
    run: npx scrape-agent
    timeout: 30m
    retries:
      attempts: 1
    grace: 2m
    pool: browsers
    safe_to_restart: false

  - id: publish
    needs: [scrape]
    workdir: ./publish
    run: uv run publish.py --region $PERO_PARAM_REGION

on_success:
  - run: ./archive_files.sh
on_failure:
  - run: ./quarantine_files.sh
always:
  - run: ./cleanup.sh
    timeout: 5m

notify:
  mode: extend
  failed:
    - workdir: hooks
      run: ./notify_slack.sh
      secrets: [SLACK_WEBHOOK]
    - run: ./start_investigation_agent.sh
  recovered:
    - workdir: hooks
      run: ./notify_slack.sh
      secrets: [SLACK_WEBHOOK]
```

  The text ends with one line break after the last line. `validate` finds no fault in it.

- `ORDER` holds a fault of almost every kind. The escapes `\0` are written as in the file, inside double quotes of YAML:

```yaml
format: 1
name: w
vars: [B, A, B, A]
params:
  zone:
    type: choice
    choices: [eu, eu]
    default: us
  count:
    type: number
    default: many
    choices: [1]
defaults:
  timeout: 0s
steps:
  - id: b
    needs: [a, nope, b, a]
    workdir: "w\0"
    run: " "
    timeout: 0s
    secrets: [S, T, S]
    probe: ""
    check:
      file: "f\0"
      schema: "\0"
  - id: a
    needs: [b]
    run: echo
  - id: a
    run: "\0"
    timeout: 0s
on_success:
  - run: ""
    workdir: "\0"
    secrets: [K, K]
on_failure:
  - run: x
    timeout: 0s
always:
  - run: "\0"
notify:
  failed:
    - run: " "
  recovered:
    - run: x
      secrets: [R, R]
```

### 6.2 The faults of `ORDER`

`validate` of `ORDER` gives these 28 faults, by their `Display` texts, in this order:

1. `vars names the variable B more than once`
2. `vars names the variable A more than once`
3. `the parameter count has choices, and its type is number: only a parameter of the type choice has choices`
4. `the default of the parameter count is the text "many", and its type is number`
5. `the parameter zone lists the choice "eu" more than once`
6. `the default of the parameter zone is the text "us", which is not one of its choices`
7. `defaults.timeout is 0s, and a timeout is at least 1s`
8. `the step id a is used by 2 steps, and a step id is unique in a workflow`
9. `the steps need each other in a cycle of 2 steps: b -> a -> b (each needs the next)`
10. `b: needs names nope, and the workflow has no step with that id`
11. `b: needs names the step itself`
12. `b: needs names the step a more than once`
13. `b: workdir holds a NUL character (U+0000), which cannot be passed to the operating system`
14. `b: run has no command: it is empty or holds only white space`
15. `b: timeout is 0s, and a timeout is at least 1s`
16. `b: secrets names the secret S more than once`
17. `b: probe has no command: it is empty or holds only white space`
18. `b: check.file holds a NUL character (U+0000), which cannot be passed to the operating system`
19. `b: check.schema holds a NUL character (U+0000), which cannot be passed to the operating system`
20. `a: run holds a NUL character (U+0000), which cannot be passed to the operating system`
21. `a: timeout is 0s, and a timeout is at least 1s`
22. `on_success.0: workdir holds a NUL character (U+0000), which cannot be passed to the operating system`
23. `on_success.0: run has no command: it is empty or holds only white space`
24. `on_success.0: secrets names the secret K more than once`
25. `on_failure.0: timeout is 0s, and a timeout is at least 1s`
26. `always.0: run holds a NUL character (U+0000), which cannot be passed to the operating system`
27. `notify_failed.0: run has no command: it is empty or holds only white space`
28. `notify_recovered.0: secrets names the secret R more than once`

The second step, the first with the id `a`, has no fault of its own: its timeout is the zero default of fault 7 (T3). Faults 20 and 21 are those of the third step, which shares the id. The commands of the lists that set no timeout give none either, for the same reason.

### 6.3 Large files

- `MANY(1000)` has no fault; `MANY(1001)` has one, `the workflow has 1001 steps, and a workflow has at most 1000`. `MANY(9000)`, 241,939 bytes, has one: `the workflow has 9000 steps, and a workflow has at most 1000`.
- A ring of 1,000 steps, `G` of the items `s{i}: s{(i + 1) mod 1000}` for i from 0 to 999, has one fault: `the steps need each other in a cycle of 1000 steps: s0 -> s1 -> s2 -> ... -> s0 (each needs the next)`, with the ids `s0` to `s999` in `steps`.
- A chain of 1,000 steps written backwards, `G` of the items `s{i}: s{i − 1}` for i from 999 down to 1 and then `s0`, has no fault.
- The file `F("", "    needs: [b" + ", b" × 87354 + "]\n")`, 262,142 bytes with 87,355 entries, has two faults: `a: needs names b, and the workflow has no step with that id` and `a: needs names the step b more than once`.
- `MANY(1000)` followed by the five lists with 100 commands `{run: x}` each has no fault.

### 6.4 The file check

- `check_bytes(HELLO)` has the hash of section 6.1, `result` is `Ok` of the workflow that `parse(HELLO)` gives, and `findings()` is empty.
- `check_bytes` of `F("color: blue\n", "")` has the hash `sha256:88a8cddb65110aa95157e2bdfce47250048acc4b1e67056abdc75c8c14e347f9` and `Err(FileError::Read(e))` with the `ParseError::UnknownField` of 100. `findings()` is one finding without a step whose message is the text of `e`, which starts `line 3, column 1: unknown field "color"`.
- `check_bytes` of `"format: 1\nname: w\nsteps:\n  - id: a\n    run: echo\n    needs: [b]\n"` has the hash `sha256:1c9e44017301c5bef8b5bca074825eb0db598117ff8214114fe4056f4ec66a6a` and `Err(FileError::Invalid(faults))` with `UnknownNeed { step: a, need: b }` and `MissingTimeout { step: StepKey::Step(a) }`. The text of the error is `fault 1 of 2: a: needs names b, and the workflow has no step with that id`. `findings()` is, as JSON, `{"layer":"file","step":"a","message":"needs names b, and the workflow has no step with that id"}` and `{"layer":"file","step":"a","message":"no timeout is set: set timeout here, or defaults.timeout for the whole workflow"}`.
- `check_bytes` of the empty byte string has the hash `sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` and `Err(FileError::Read(ParseError::Empty))`.
- `check_bytes` of `HELLO` after a byte order mark (`EF BB BF`) reads as `HELLO` does and has another hash, `sha256:d6a4ac7d275ee390fd0545e24f408cbf10a89a1bc21e8255b3c80e13237c7ee9`.

## 7. Tests

- The acceptance tests are one new test binary, `tests/acceptance/tests/workflow_validate/`, with a `main.rs` as the other folders have. They call `pero_workflow::validate`, `pero_workflow::check_bytes` and the methods of section 4 in process, on texts that the test source holds. They start no `pero` process and use no clock, no temporary folder, no network and no harness of 020.
- The manifest needs no line: `tests/acceptance/Cargo.toml` already lists `pero-workflow`, `pero-contracts` and `serde_json`, and Cargo finds the new folder by itself. `Cargo.lock` does not change. No frozen file of another task changes.
- A test gets its `Workflow` values from `pero_workflow::parse` on a text and never from a struct literal, so a new field of a contract type breaks no frozen test. What only a hand-built value can show (G2 for a value that no file holds) is a unit test of the crate.
- A test compares a list of faults in full: the `Display` texts in order and, where the case gives them, the values with `assert_eq!`. It never matches on `ValidationError` without a `_` arm and never counts the variants, so a variant that 102 adds breaks nothing.
- No test with a list of faults holds a `schedule` block (X3).
- No test measures time. The large files of section 6.3 are checked and their result compared; that they end at all is the test.
- The unit tests of the crate cover what cannot be reached from outside: a value that no file holds, the `Display` text of an empty `Invalid`, and that `schedule` gives no fault yet.

## 8. Dependencies

No new dependency and no change of `crates/pero-workflow/Cargo.toml`: the crate keeps `pero-contracts`, `serde-saphyr` and `thiserror`. `CheckFinding`, `CheckLayer`, `StepKey` and `CommandList` come from `pero-contracts`, which the crate already depends on. A number of a `default` is written through the `Display` of its own type, so `serde_json` is not named. `Cargo.lock` does not change.

## 9. Implementation notes

These are advice; the statements of section 5 decide.

- Finding duplicates and resolving `needs` with a hash map from the id to the position of the first step keeps the work linear. A comparison of every pair is quadratic: 87,355 entries in one `needs` (section 6.3) must not take a billion comparisons.
- The release of Y2 is Kahn’s algorithm: count for every step the edges that lead to steps that are not free, keep the list of steps that need a step, and a queue of steps whose count reached zero. Setting the steps of a cycle free lowers the counts in the same way.
- The prototype of the design measured, in a release build on the design machine: a chain of 1,000 steps 0.5 ms; 1,000 steps that each need all steps before them (499,500 entries) 22 ms; a ring of 1,000 steps 0.3 ms; 500 cycles of two with long walks 4 ms; 130,000 `needs` entries of one step 9 ms; a file of 262,138 bytes with 131,030 `needs` entries 50 ms, of which most is reading. These are not limits of a test.
- `size_of::<Step>()` is 280 bytes on the toolchain of the workspace, so the steps of a workflow at the limit take about 0.3 MB before their texts, and those of a file with 11,878 steps, which the reader accepts, 3.3 MB.
- `thiserror` can write the key into the text of a keyed variant (`#[error("{step}: run has no command: …")]`), and `message()` can take the text without that start. The key and the message must not be built in two places that can drift apart.
- With `Result<Workflow, FileError>` the lint on large error types looks at `FileError`; it stays small as long as the variants hold a `ParseError` and a `Vec`.

## 10. Notes for other tasks

- 102: section 5.12. Add the variants, their rules at the place of X1 and their rows in M1; keep M2 to M6. The unit test that `schedule` gives no fault changes with it; no acceptance test of 101 does. If a rule of 102 needs more than the `Workflow` value, for example a moment in time, that is a change of this specification and goes through review.
- 200: rely on W1 to W7 for a workflow that the daemon accepted. The crate gives no order of the steps: compute it from `needs` with W2 to W4, without recursion. Layer 1 does not judge the shape of a path, a name that stands in `vars` and in `secrets` of one command, a name such as `PATH` or one with the prefix `PERO_`, or the size of the environment (section 1.1). `MIN` of 011 and `W("", "")` of 100 have no timeout and fail validation; a test of 200 that needs a small valid workflow uses `HELLO` or `F("", "")`.
- 151 and 200: a parameter value given at the start of a run can hold a NUL, and `ParamDef::check_value` does not refuse it. Refuse it before the environment is built, as P4 refuses it in a default.
- 220: call `check_bytes` for layer 1 and take `findings()`; run layer 2 only when `result` is `Ok`. Advice: refuse an empty `check.file` in layer 2, because no later check sees it before the run does. Layer 2 has no bound on the number of names in `vars` and `secrets` except the size of the file, so it needs a cut of its own for its findings. Compare the length of a file with `MAX_WORKFLOW_BYTES` before reading it into memory (100, section 11).
- 221 and 222: `FileCheck::hash` is the `hash` of 016, B31 and B39, also for a file that fails. A file names a workflow (016, B38) exactly when `result` is `Ok`, and the name is `workflow.name`.
- 202 and 220: in a finding of layer 1 the key of a notification command is its position in the list of the file (assumption A6), while 012 defines the key of a run as the position in the list that ran, the default of the space extended or replaced. The two agree in the mode `replace` and whenever the space has no default; in the mode `extend` they agree if the commands of the workflow come before those of the space. 202 decides the order of the extended list; this is the reason to put the commands of the workflow first.
- 152, 153 and 161: `run`, `probe`, `workdir`, the check paths, a `default`, a choice and a `description` can hold control characters, an escape character among them (C4). A client that prints such a text on a terminal or a page escapes it. The messages of findings hold none (M5).
- 300 and the skeleton: `crates/pero` keeps calling `parse` and is not changed by this task. Its five files have a timeout and pass validation.
- Proposed task, level P3, not a part of this one: the reader of 100 repeats a name that breaks its rule in the message up to about 290 characters, because the text of the contract error holds the whole value and C of 100 cuts at 300 (100, code review 1, finding 5). The bound of this task for a repeated value is 64 characters (D7). To bring the reader under it, the `Display` texts of the name errors of `pero-contracts` would cut the value, which is a contracts task, or the reader would write its own text, which changes messages that the frozen tests of 100 hold. Neither is needed for 101.

## 11. Files this task may touch

- `crates/pero-workflow/src/**`
- `tasks/101-workflow-validate/**`
- `docs/open-questions.md`, the section `## 101-workflow-validate` only
- By the acceptance test author: `tests/acceptance/tests/workflow_validate/**`, all new

Nothing else is needed: no manifest, no lock file, no other crate and no frozen test.

## 12. Split

None. The task is two functions of a library with one error type and their tests, about as large as 100, and fits one pull request.

## 13. Assumptions

Each is also in `docs/open-questions.md`, under `## 101-workflow-validate`. Those marked “for the person” change what a user sees and are cheap to change before the acceptance tests are frozen.

- A1. Validation reports every fault, in a fixed order, and cuts the list at 100 faults with one more entry that says so. The concept says only that layer 1 finds these faults.
- A2, for the person. A workflow has at most 1,000 steps, and each hook and notification list at most 100 commands. The concept names no limit.
- A3, for the person. The entry that reports the cut stands after the last fault about no single command, so that the order of 016, B26 holds literally. It is therefore the first entry when every fault is about a command, and `refusal()` of 016 then quotes it and not a fault. The alternative is to put it last, which needs a sentence in B26.
- A4, for the person. A NUL is refused in `run`, `probe`, `workdir`, `check.file`, `check.schema`, a text `default` and a choice. Every other control character may stand there, and anything may stand in a `description`.
- A5. A `defaults.timeout` of `0s` is a fault also when every command sets its own timeout, and it is reported once and not for every command that would use it.
- A6, for the person. In a finding of layer 1 the key of a notification command is its position in the list of the file, because layer 1 knows no space.
- A7. A message repeats at most 64 characters of a `default` or a choice and nothing of a command, a path or a description.
- A8. When several steps share an id, the id names the first of them for `needs` and for the cycle search, the id is reported once with the number of steps, and the steps are still judged one by one under the same key.
- A9. The cycle search reports loops that share no step, at least one when there is a cycle, and not every cycle of the graph.
- A10. A name that stands several times in `vars`, `secrets`, `needs` or `choices` is reported once, at its second entry.
- A11. Blank means only white space by Unicode, the no-break space included. A `run` that is only a comment is not blank.
- A12. A `ValidationError` has no source: its fields hold what the contract error held, and its text is the whole finding, as for a `ParseError` (100, A6).
- A13. When there are more steps than the limit, the steps are not judged one by one; when a list has more commands than the limit, its commands are not judged.
- A14. Layer 1 does not judge the shape of a path, a collision of names in the environment or the size of a value (section 1.1).
