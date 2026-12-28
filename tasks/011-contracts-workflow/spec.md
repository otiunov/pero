# 011-contracts-workflow: specification

Design pass 1, iteration 1.

## 1. Scope

Board line: “Workflow YAML types for every first-version field, with unknown and later-wave fields rejected; the workflow schema.”

This task delivers four things, all in `crates/pero-contracts/src/workflow/`.

1. The workflow file format of the first version, fixed field by field: section 3. The concept gives a draft with working names; this is the exact format.
2. The types that a workflow file is read into, `pero_contracts::workflow::Workflow` and its parts, with the name types and the parameter value that other contracts reuse.
3. The table of later-wave fields, so that the parser can tell a user which feature a rejected field belongs to.
4. The workflow schema, generated from the types.

Out of scope:

- Reading a file: the parser options, the error type with line and column, the wording of the error for a later-wave field, several documents in one file, the size budget, whether the file name must match the workflow name. Task 100.
- The checks that look at more than one value: unique step ids, dependencies and cycles, the required timeout, parameter defaults against their types, the content hash. Task 101. The cron expression and the time zone: task 102.
- Layers 2 and 3 of the preflight check (220), the state file types (012), the API types (013), the environment of a step (200).
- How the schema reaches a user or an agent: a command, an MCP resource or a file. The concept names none; assumption A3.
- Any code outside `crates/pero-contracts/src/workflow/`, apart from the one manifest line of section 7.

## 2. Decisions

Every expected value in this file and in `test-cases.md` was checked against a throwaway implementation of the interface, outside the repository, with the pinned toolchain 1.101.0 and the versions of `Cargo.lock`: `serde-saphyr` 3.2.0, `serde_json` 1.0.157, `schemars` 1.2.3, `jsonschema` 0.67.0.

| # | Decision | Choice | Reason | Follows from |
| --- | --- | --- | --- | --- |
| D1 | Who validates a file | The types do, when the file is read into them. The schema describes the same format and is published; Pero does not validate a workflow with it | One implementation of the rules. Checking YAML against a JSON Schema needs a JSON copy of the document and `jsonschema` on the reload path, and it loses line and column. Tests keep the schema in agreement with the types (S11, S12). | Concept “Workflow definition” (an agent can validate such a file), “Build plan” (contracts hold schemas); `CLAUDE.md` “JSON Schema”. Assumption A2 |
| D2 | Later-wave fields | They are not fields of the types. `deny_unknown_fields` rejects them like a typo, and the table `LATER_FIELDS` names them with their feature | The concept wants them rejected, not ignored; an unknown field already is. A field that exists only to fail would put ten dead fields into the types, the JSON form and the schema. The table is the one list that the parser (100) and the tests share. | Concept “Workflow definition” (the first version rejects second-wave fields); `CLAUDE.md` “Scope” (validation rejects the YAML fields of these features). Assumption A19 |
| D3 | How the types read | Derived readers on structs with named fields. No `#[serde(flatten)]`, no untagged or internally tagged enum, nothing that buffers a value | serde buffers such values, and a buffered YAML scalar has already become a number or a boolean: `id: 123` then fails inside the buffer and reads outside it. Without buffering every field sees the scalar as written, and an error keeps its line and column. | 010 `code-review-1.md`, finding 6; `CLAUDE.md` “Serialization” |
| D4 | Format version | `format` is required and this version reads only `1`. The type itself rejects any other number | A file “carries” its version: without the line it could not be told from a later format. A check inside the type cannot be forgotten by a caller, and the schema says the same. | Concept “Workflow definition”; `CLAUDE.md` “Design rules” and “Contracts”; 010 assumption A12, which leaves the question to this task. Assumption A1 |
| D5 | Field names | The names of the concept’s draft, wherever it gives one. Two settings that the concept describes without a name get one: `grace` and `notify.mode` | The draft is what people have read. | Concept “Example workflow”, “Reliability” (stopping), “Notifications” (extend or replace). Assumptions A13, A18 |
| D6 | Absent values | An optional scalar or block is an `Option`. A list or a map is a `Vec` or a `BTreeMap`, empty when absent and left out of JSON when empty. Reading fills in no default: the types hold what was written | `Option<Vec<_>>` gives two ways to say “none”. Holding what was written lets `pero check` and the dashboard show the file as it is, and the defaults then live in one place, the functions of “Effective settings”. | `CLAUDE.md` “Contracts” (left out when empty, maps are `BTreeMap`). Assumption A20 |
| D7 | Null | For an optional scalar or block, null means absent. For a list or a map, and for a required field, null is an error | It is what serde does for `Option`, the same in YAML and in JSON, and the schema says the same. A line `vars:` with nothing after it is more likely a mistake than a choice. | Assumption A8 |
| D8 | Names in a workflow | Four name types next to the base ones: `PoolName` (the base name rule), `ParamName` (lower case, digits, `_`), `VarName` and `SecretName` (upper case, digits, `_`) | A pool is named in the space settings and in a step, so it follows the rule of the other names. A parameter reaches a step as `PERO_PARAM_` plus its name: with this rule the upper-case form of every name is a valid environment variable name and no two parameters share one. A variable reaches a step as `PERO_VAR_` plus its key and a secret as an environment variable, so both are upper-case names, as the concept writes them. A strict rule can be widened later without breaking a file. | Concept “Parameters, context and variables”, “Secrets”, “Resources and concurrency”. Assumptions A4, A5 |
| D9 | Parameters | A map from name to definition: `type`, `choices`, `default`, `description`. Types `string`, `number`, `bool`, `choice`. A value is a JSON scalar, `ParamValue`. `default` is required | The concept’s own block. A typed value is what the API receives for an override, what the context file holds and what a form is built from. With a required default every run has a value for every parameter. | Concept “Parameters, context and variables”. Assumptions A6, A7 |
| D10 | Where a value is checked against its type | `ParamDef::check_value`, in contracts | Three places need the same rule: layer 1 for the default (101), the API for an override at start (151) and clients that show why a value is refused. | Concept “Parameters, context and variables” (the daemon checks types before the start), “Preflight check”, layer 1 |
| D11 | Where the defaults are applied | Pure functions in contracts: `Workflow::step_settings`, `hook_timeout`, `max_runs`, `on_overlap`, `notify_mode`, `Schedule::is_enabled` | What an absent field means is part of the format. Otherwise 101, the engine, the scheduler, the preflight check and the API would each rebuild it. | Concept example (“for all steps, a step can override”). Assumptions A9 to A14 |
| D12 | Which checks belong here | The types check what one value looks like: its kind, its name rule, its duration form, its range. Everything that compares values or looks outside the file belongs to 101, 102 and 220; R14 lists it | It is the line between what the schema can say and what it cannot, and the board gives 101 and 102 the rest. | Board lines of 100, 101 and 102; concept “Preflight check” |
| D13 | Schema | `workflow_schema()` returns what `schemars` generates for `Workflow`, unchanged. Documentation comments become descriptions; the bounds that the derive does not know come from `schemars` attributes on the fields | Never written by hand. An agent that writes a workflow reads the descriptions. | `CLAUDE.md` “JSON Schema”. Assumption A21 |
| D14 | `serde_json` outside tests | `ParamValue::Number` holds a `serde_json::Number` | It keeps a number exactly as written (`3` and `3.0` stay apart), is `Eq`, and is what state files and API bodies hold anyway. It adds no crate: `schemars` already depends on `serde_json`. The feature `arbitrary_precision` stays off. | 010 rule K3, which foresees this edit |
| D15 | Checking the schema in tests | The acceptance tests validate documents against the schema with `jsonschema` | Only a validator shows that the schema accepts and rejects what the types do. The crate is part of the decided set and has no other user yet. | `CLAUDE.md` “JSON Schema”, “Dependencies” |
| D16 | Module layout | Private submodules, everything re-exported from `workflow` | One public path for every type, as K1 asks, and files small enough to review. | 010 rule K1 |

## 3. The workflow file, format 1

A workflow is one YAML document whose root is a mapping. The tables give every field of the first version. “Text” is any YAML scalar except null (Y1). A duration is the text form of `pero_contracts::Duration`: a whole number and one unit, `30s`, `10m`, `3h`, `1d`. “When absent” is what the functions of “Effective settings” return; the types keep the field as absent (D6).

### 3.1 Fields

Top level:

| Field | Value | Required | Meaning | When absent | Source |
| --- | --- | --- | --- | --- | --- |
| `format` | whole number | yes | The version of the file format. Must be `1`. | Error | Concept “Workflow definition”; A1 |
| `name` | workflow name | yes | The name of the workflow, unique within its space. | Error | Concept example |
| `description` | text | no | What the workflow does, for people and agents. | No description | Concept example |
| `vars` | list of variable names | no | The space variables that the workflow needs. Layer 2 of the preflight check verifies that each exists. | It needs none | Concept example, “Preflight check” |
| `params` | map from parameter name to a parameter | no | The parameters of the workflow. | No parameters | Concept “Parameters, context and variables” |
| `schedule` | block | no | When the workflow runs by itself. | It runs only when it is started | Concept example |
| `concurrency` | block | no | Parallel runs of this workflow. | One run at a time; an extra run is skipped | Concept “Resources and concurrency” |
| `defaults` | block | no | Settings for all steps. | The built-in defaults | Concept example |
| `steps` | list of steps | yes | The steps. | Error | Concept example |
| `on_success` | list of commands | no | Run after a run that succeeded. | None | Concept “Workflow hooks” |
| `on_failure` | list of commands | no | Run after a run that failed. | None | Concept “Workflow hooks” |
| `always` | list of commands | no | Run after every run. | None | Concept “Workflow hooks” |
| `notify` | block | no | Notifications, sent on a change of state. | The default notifications of the space | Concept “Notifications” |

`schedule`:

| Field | Value | Required | Meaning | When absent | Source |
| --- | --- | --- | --- | --- | --- |
| `cron` | text | yes | A cron expression. Task 102 fixes the dialect and checks it. | Error | Concept example |
| `timezone` | text | no | The time zone in which the expression is read. | The zone of the space, or UTC | Concept “Time zones” |
| `enabled` | boolean | no | Whether the schedule is on. It is not the pause, which is kept outside the file. | `true` | Concept “Pausing a workflow”; A9 |

`concurrency`:

| Field | Value | Required | Meaning | When absent | Source |
| --- | --- | --- | --- | --- | --- |
| `max_runs` | whole number from 1 | no | How many runs of the workflow may be in progress at once. | `1` | Concept “Resources and concurrency” |
| `on_overlap` | `skip` or `queue` | no | What happens to a run that is due while `max_runs` runs are in progress: it is skipped, or it waits in a queue of one. | `skip` | Concept “Resources and concurrency”; A10 |

`defaults`:

| Field | Value | Required | Meaning | When absent | Source |
| --- | --- | --- | --- | --- | --- |
| `timeout` | duration | no | The timeout of every step, hook command and notification command that sets none. | Each sets its own; task 101 rejects one that has none | Concept example, “Reliability”; A11 |
| `retries` | block | no | The retry settings of every step that does not set them. | The built-in defaults | Concept example; A11 |

`retries`, in `defaults` and in a step:

| Field | Value | Required | Meaning | When absent | Source |
| --- | --- | --- | --- | --- | --- |
| `attempts` | whole number from 1 | no | How many times the command may run in all, the first run included. `1` means no retry. | `1` | Concept “Reliability”; A12 |
| `delay` | duration | no | The wait before the second attempt. | `0s` | Concept “Reliability”; A12 |
| `backoff` | whole number from 1 | no | The multiplier that grows the delay from one retry to the next. | `1` | Concept “Reliability”; A12 |

A step, an item of `steps`:

| Field | Value | Required | Meaning | When absent | Source |
| --- | --- | --- | --- | --- | --- |
| `id` | step id | yes | The id of the step, unique in the workflow. | Error | Concept example |
| `needs` | list of step ids | no | The steps that must succeed before this one starts. | It depends on no step | Concept example |
| `workdir` | text | no | The working directory: relative to the apps root, or to the workflow’s own source when it starts with `./`. | The apps root itself | Concept “Environments”; A15 |
| `run` | text | yes | The command, run through `sh`. | Error | Concept “Steps”, “Environments” |
| `timeout` | duration | no | After this time the step is stopped and counts as failed. | `defaults.timeout` | Concept “Reliability” |
| `retries` | block | no | The retry settings of this step. Each field that is set here wins over `defaults.retries`. | `defaults.retries`, field by field | Concept example; A11 |
| `grace` | duration | no | How long the step has to finish after the termination signal, before its process group is killed. | `60s` | Concept “Reliability” (stopping); A13 |
| `secrets` | list of secret names | no | The secrets that the step receives. | It receives none | Concept “Secrets” |
| `pool` | pool name | no | The pool of the step. The pool and its limit are defined in the space settings. | No pool; only the global limit applies | Concept “Resources and concurrency” |
| `probe` | text | no | A command that only `pero check` runs, to test what the step needs. | No probe | Concept “Preflight check”, layer 3 |
| `check` | block | no | The result check. | No check | Concept “Reliability” |
| `safe_to_restart` | boolean | no | Whether the daemon may run the step again by itself when the step was lost. | `false` | Concept “Process tracking”; A14 |

`check`:

| Field | Value | Required | Meaning | When absent | Source |
| --- | --- | --- | --- | --- | --- |
| `file` | text | yes | The file that the step must have written, relative to its output folder. | Error | Concept “Reliability”; A16 |
| `schema` | text | yes | The JSON Schema that the file must match, relative to the working directory of the step. | Error | Concept “Reliability”; A16 |

A command, an item of `on_success`, `on_failure`, `always`, `notify.failed` and `notify.recovered`:

| Field | Value | Required | Meaning | When absent | Source |
| --- | --- | --- | --- | --- | --- |
| `workdir` | text | no | The working directory, as for a step. | The apps root itself | Concept “Workflow hooks” (shared hooks); A15, A17 |
| `run` | text | yes | The command, run through `sh`. | Error | Concept example |
| `timeout` | duration | no | After this time the command is stopped. | `defaults.timeout` | Concept “Workflow hooks” (a command and a timeout); A11 |
| `secrets` | list of secret names | no | The secrets that the command receives. | It receives none | A17 |

`notify`:

| Field | Value | Required | Meaning | When absent | Source |
| --- | --- | --- | --- | --- | --- |
| `mode` | `extend` or `replace` | no | Whether the commands below are added to the default notifications of the space or take their place. | `extend` | Concept “Notifications”; A18 |
| `failed` | list of commands | no | Run on the first failure, not on the failures that follow it. | None of its own | Concept “Notifications” |
| `recovered` | list of commands | no | Run once, when the workflow succeeds again after a failure. | None of its own | Concept “Notifications” |

A parameter, a value of `params`:

| Field | Value | Required | Meaning | When absent | Source |
| --- | --- | --- | --- | --- | --- |
| `type` | `string`, `number`, `bool` or `choice` | yes | The type of the parameter. | Error | Concept “Parameters, context and variables”; A6 |
| `choices` | list of text | no | The values that a `choice` parameter may take. | Empty | Concept “Parameters, context and variables” |
| `default` | a string, a number or a boolean | yes | The value that a run gets when nobody overrides it. | Error | Concept “Parameters, context and variables”; A7 |
| `description` | text | no | What the parameter is for. | No description | Concept “Parameters, context and variables” |

### 3.2 Example

The first-version form of the concept’s example. The test cases call this text `EXAMPLE`; it ends with one line feed.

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

schedule:
  cron: "0 3 * * *"
  timezone: Europe/Warsaw
  enabled: true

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

### 3.3 What changed from the concept’s draft

- `format: 1` is new and required (D4).
- The later-wave fields are gone and are rejected:

| Place | Field | Feature, as `LATER_FIELDS` names it | Source |
| --- | --- | --- | --- |
| Top level | `run_after` | running after another workflow | `docs/later.md`, “Running after another workflow” |
| `schedule` | `catchup` | catch-up | Concept example, “Intervals and memory between runs” |
| `schedule` | `max_catchup` | catch-up | Concept example |
| Step | `when` | branching | Concept example; `docs/later.md`, “Branching” |
| Step | `trigger` | branching | Concept example; `docs/later.md`, “Branching” |
| Step | `start` | start and poll steps | Concept example; `docs/later.md`, “Start and poll steps” |
| Step | `poll` | start and poll steps | Concept example; `docs/later.md`, “Start and poll steps” |
| Step | `image` | containers | `docs/later.md`, “Containers” |
| Step | `compose` | containers | `docs/later.md`, “Containers”, for later |
| `notify` | `stalled` | the stalled notification | Concept example, “Notifications” |

  `docs/later.md` also mentions memory and CPU limits of a step and a Kubernetes step type without naming a field. Whatever they will be called, they are unknown fields today and are rejected as such.
- New names for two settings that the concept describes in words: `grace` on a step and `mode` in `notify` (D5).
- A hook or notification command may set `workdir`, `timeout` and `secrets` next to `run`; the draft shows only `run` (A17).
- The example has no `transform` step, which exists only to show `start` and `poll`, and `publish` shows a working directory in the workflow’s own source and a parameter.

Everything else keeps the name and the place of the draft.

## 4. The crate: files and ownership

This task owns `crates/pero-contracts/src/workflow/**` (010, rule K1). Suggested files; the developer may split further, as long as the submodules stay private:

| File | Holds |
| --- | --- |
| `mod.rs` | The module documentation, the private submodules, and a `pub use` of every item of section 5 |
| `names.rs` | `PoolName`, `ParamName`, `VarName`, `SecretName`, `ParamNameError`, `EnvNameError` |
| `params.rs` | `ParamType`, `ParamValue`, `ParamValueError`, `ParamDef` |
| `definition.rs` | `Workflow` and its blocks, `StepSettings`, `WORKFLOW_FORMAT`, `DEFAULT_GRACE` |
| `later.rs` | `LaterPlace`, `LaterField`, `LATER_FIELDS`, `later_field` |
| `schema.rs` | `workflow_schema` |

Rules:

- Every item of section 5 has exactly one public path, `pero_contracts::workflow::<Name>`. `src/lib.rs` is not edited and re-exports nothing from this module (K1).
- The base files are not edited (K2). The helpers `crate::time::deserialize_text` and `crate::time::string_schema` are `pub(crate)` and may be used as they are.
- No `#[serde(flatten)]`, no `#[serde(untagged)]` and no `#[serde(tag = …)]` anywhere in the module (D3).
- Every public item has a documentation comment. On the ten file types of section 5.3, their fields, the enums and the enum values, the comment becomes the `description` in the schema (S6): it is written for the author of a workflow file and says what the field means and what happens when it is absent, from the tables of section 3.
- Unit tests live next to the code.

## 5. Interface

Everything below is public and is listed in full: the types have no other public items and no other fields, so a struct literal that names every field compiles. Every type is `Send + Sync`. Imports used in the listings: `std::collections::BTreeMap`, `std::num::NonZeroU32`, and `Duration`, `FormatVersion`, `NameError`, `StepId`, `WorkflowName` from the crate root.

### 5.1 Names

```rust
/// The name of a pool, as a step names it and as the space settings define it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PoolName(/* private */);

impl PoolName {
    pub fn new(value: impl Into<String>) -> Result<PoolName, NameError>;
    pub fn as_str(&self) -> &str;
    pub fn into_string(self) -> String;
}

impl std::str::FromStr for PoolName { type Err = NameError; }
impl std::fmt::Display for PoolName;
impl AsRef<str> for PoolName;
impl std::borrow::Borrow<str> for PoolName;
impl serde::Serialize for PoolName;
impl<'de> serde::Deserialize<'de> for PoolName;
impl schemars::JsonSchema for PoolName;
```

`ParamName`, `VarName` and `SecretName` have exactly the same derives, methods and trait implementations, with their own name in every signature. The error type of `ParamName` is `ParamNameError`; the error type of `VarName` and of `SecretName` is `EnvNameError`.

```rust
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ParamNameError {
    #[error("the parameter name is empty")]
    Empty,
    #[error("the parameter name {value:?} is longer than 64 characters")]
    TooLong { value: String },
    #[error("the parameter name {value:?} has the character {character:?} at position {position}: a parameter name is made of a to z, 0 to 9 and '_', and starts with a letter")]
    InvalidCharacter { value: String, character: char, position: usize },
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EnvNameError {
    #[error("the {what} is empty")]
    Empty { what: &'static str },
    #[error("the {what} {value:?} is longer than 64 characters")]
    TooLong { what: &'static str, value: String },
    #[error("the {what} {value:?} has the character {character:?} at position {position}: such a name is made of A to Z, 0 to 9 and '_', and starts with a letter")]
    InvalidCharacter { what: &'static str, value: String, character: char, position: usize },
}
```

### 5.2 Parameters

```rust
/// The type of a workflow parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ParamType {
    String,
    Number,
    Bool,
    Choice,
}

impl std::fmt::Display for ParamType;

/// The value of a workflow parameter: a JSON scalar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParamValue {
    String(String),
    Number(serde_json::Number),
    Bool(bool),
}

impl serde::Serialize for ParamValue;
impl<'de> serde::Deserialize<'de> for ParamValue;
impl schemars::JsonSchema for ParamValue;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ParamValueError {
    /// Message: `the value <value as JSON> does not match the parameter type <expected>`
    WrongType { expected: ParamType, value: ParamValue },
    /// Message: `the value <value as JSON> is not one of the choices <choices as a JSON array>`
    NotAChoice { value: String, choices: Vec<String> },
}

/// One parameter of a workflow.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ParamDef {
    #[serde(rename = "type")]
    pub kind: ParamType,
    pub choices: Vec<String>,
    pub default: ParamValue,
    pub description: Option<String>,
}

impl ParamDef {
    /// Whether `value` may be given to this parameter.
    pub fn check_value(&self, value: &ParamValue) -> Result<(), ParamValueError>;
}
```

### 5.3 The workflow

The field attributes are the same everywhere and are left out of the listing: a field of type `Option<_>` carries `#[serde(default, skip_serializing_if = "Option::is_none")]`, a `Vec<_>` field `#[serde(default, skip_serializing_if = "Vec::is_empty")]`, and `params` `#[serde(default, skip_serializing_if = "BTreeMap::is_empty")]`. The fields are declared in the order shown; the JSON form follows it (J1).

```rust
/// The format version of a workflow file that this version of Pero reads.
pub const WORKFLOW_FORMAT: FormatVersion = FormatVersion::V1;

/// How long a step has to finish after the termination signal, when it sets no `grace`.
pub const DEFAULT_GRACE: Duration = Duration::from_secs(60);

/// A workflow: what one YAML file defines.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Workflow {
    pub format: FormatVersion,
    pub name: WorkflowName,
    pub description: Option<String>,
    pub vars: Vec<VarName>,
    pub params: BTreeMap<ParamName, ParamDef>,
    pub schedule: Option<Schedule>,
    pub concurrency: Option<Concurrency>,
    pub defaults: Option<Defaults>,
    pub steps: Vec<Step>,
    pub on_success: Vec<Hook>,
    pub on_failure: Vec<Hook>,
    pub always: Vec<Hook>,
    pub notify: Option<Notify>,
}

impl Workflow {
    pub fn max_runs(&self) -> NonZeroU32;
    pub fn on_overlap(&self) -> OnOverlap;
    pub fn notify_mode(&self) -> NotifyMode;
    /// The settings of `step` with `defaults` and the built-in defaults applied.
    pub fn step_settings(&self, step: &Step) -> StepSettings;
    /// The timeout of a hook or notification command with `defaults` applied.
    pub fn hook_timeout(&self, hook: &Hook) -> Option<Duration>;
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Schedule {
    pub cron: String,
    pub timezone: Option<String>,
    pub enabled: Option<bool>,
}

impl Schedule {
    pub fn is_enabled(&self) -> bool;
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Concurrency {
    pub max_runs: Option<NonZeroU32>,
    pub on_overlap: Option<OnOverlap>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OnOverlap {
    Skip,
    Queue,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Defaults {
    pub timeout: Option<Duration>,
    pub retries: Option<Retries>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Retries {
    pub attempts: Option<NonZeroU32>,
    pub delay: Option<Duration>,
    pub backoff: Option<NonZeroU32>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub id: StepId,
    pub needs: Vec<StepId>,
    pub workdir: Option<String>,
    pub run: String,
    pub timeout: Option<Duration>,
    pub retries: Option<Retries>,
    pub grace: Option<Duration>,
    pub secrets: Vec<SecretName>,
    pub pool: Option<PoolName>,
    pub probe: Option<String>,
    pub check: Option<ResultCheck>,
    pub safe_to_restart: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ResultCheck {
    pub file: String,
    pub schema: String,
}

/// One command of a hook or of a notification event.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Hook {
    pub workdir: Option<String>,
    pub run: String,
    pub timeout: Option<Duration>,
    pub secrets: Vec<SecretName>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Notify {
    pub mode: Option<NotifyMode>,
    pub failed: Vec<Hook>,
    pub recovered: Vec<Hook>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum NotifyMode {
    Extend,
    Replace,
}

/// The settings of one step after `defaults` and the built-in defaults were applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepSettings {
    /// `None` when neither the step nor `defaults` sets a timeout.
    pub timeout: Option<Duration>,
    pub attempts: NonZeroU32,
    pub delay: Duration,
    pub backoff: NonZeroU32,
    pub grace: Duration,
    pub safe_to_restart: bool,
}
```

The ten types that a file is read into are `Workflow`, `Schedule`, `Concurrency`, `Defaults`, `Retries`, `Step`, `ResultCheck`, `Hook`, `Notify` and `ParamDef`; the statements call them the file types.

Three things are not derived and are the developer’s to write. `Workflow::format` is read through a function, named in `#[serde(deserialize_with = …)]`, that reads a `FormatVersion` and applies `check_supported(WORKFLOW_FORMAT)` (R7). The bounds of S3 and S9 come from `#[schemars(extend("maximum" = …))]` on the field, which adds the keyword next to what the derive generates; this was checked with `schemars` 1.2.3, also on a field of type `Option<NonZeroU32>`. `ParamValue` has hand-written `Serialize`, `Deserialize` and `JsonSchema` implementations (P2, P3, P8); its reader asks for any kind of value (`deserialize_any`) and handles the scalar it is given, which involves no buffering.

### 5.4 Later-wave fields

```rust
/// Where in a workflow file a later-wave field belongs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LaterPlace {
    Workflow,
    Schedule,
    Step,
    Notify,
}

/// A field of a later wave, which the first version rejects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LaterField {
    pub place: LaterPlace,
    pub name: &'static str,
    /// The feature the field belongs to, worded to fit after “belongs to”.
    pub feature: &'static str,
}

pub const LATER_FIELDS: &[LaterField];

/// The later-wave field with this name, if there is one.
pub fn later_field(name: &str) -> Option<&'static LaterField>;
```

### 5.5 Schema

```rust
/// The JSON Schema of a workflow file, format 1.
pub fn workflow_schema() -> schemars::Schema;
```

## 6. Behaviour

In this section “reads” and “fails” mean the result of `serde_saphyr::from_str::<Workflow>(text)` with the default options of `serde-saphyr` 3.2, unless a statement names another type or JSON. “Fails with X” means: the result is an error and its `Display` text contains X. Task 100 chooses the options that Pero itself reads with; an option can change how a scalar is delivered to the types, not what the types accept once it is delivered.

### General

- G1. Every item of section 5 is reached as `pero_contracts::workflow::<Name>`, and the crate root re-exports none of them.
- G2. Every type of section 5 is `Send`, `Sync`, `Clone`, `Debug`, `PartialEq` and `Eq`. `ParamType`, `OnOverlap`, `NotifyMode`, `Retries`, `StepSettings`, `LaterPlace` and `LaterField` are also `Copy`.
- G3. No public function of the module panics, for any input: not for the empty string, not for text with characters of several bytes, not for very long or deeply nested text.
- G4. Reading fills in no default. An optional field that is absent is `None`, and a list or a map that is absent is empty; the functions of “Effective settings” apply the defaults.

### Names

- N1. `PoolName` follows the base name rule (010, N1 and N2): `PoolName::new` and its `FromStr` apply `pero_contracts::check_name("pool name", value)`, and the error is a `NameError` with `what` equal to `"pool name"`.
- N2. The parameter name rule: 1 to 64 characters; every character is one of `a` to `z`, `0` to `9`, `_`; the first character is a letter. As a regular expression: `^[a-z][a-z0-9_]{0,63}$`.
- N3. `ParamName::new` and its `FromStr` check in this order and return the first failure: the empty string gives `ParamNameError::Empty`; more than 64 characters, counted as Unicode scalar values, gives `ParamNameError::TooLong { value }`; otherwise the first character that breaks the rule gives `ParamNameError::InvalidCharacter { value, character, position }`, where `position` counts characters from 0. A digit or `_` in first place is reported at position 0. `value` in an error is the whole input.
- N4. The rule for variable names and secret names: 1 to 64 characters; every character is one of `A` to `Z`, `0` to `9`, `_`; the first character is a letter. As a regular expression: `^[A-Z][A-Z0-9_]{0,63}$`. `VarName::new`, `SecretName::new` and their `FromStr` check in the order of N3 and return `EnvNameError::Empty { what }`, `EnvNameError::TooLong { what, value }` or `EnvNameError::InvalidCharacter { what, value, character, position }`, with `what` equal to `"variable name"` for `VarName` and `"secret name"` for `SecretName`.
- N5. On success a name holds exactly the input text. `as_str`, `as_ref`, `borrow`, `Display` and `into_string` give that text, and parsing the `Display` text gives back an equal value. Names order and compare as their text does.
- N6. The four name types serialize as one string, equal to their text. They deserialize only from a string, with the same checks; when a check fails, the message of the serde error contains the `Display` text of the typed error. In JSON a number, a boolean, null, a list or a map is rejected.
- N7. The four name types work as map keys: a `BTreeMap` with such keys serializes to a JSON object and reads back equal, a key that breaks the rule fails the read, and `map.get("region")` finds an entry by `&str`. The same map reads from a YAML mapping.
- N8. `schemars::schema_for!(T)` gives a schema whose root holds exactly four keywords: `$schema`, `title` equal to the type name, `"type": "string"` and `pattern`. The pattern is `^[a-z0-9][a-z0-9_-]{0,63}$` for `PoolName`, `^[a-z][a-z0-9_]{0,63}$` for `ParamName` and `^[A-Z][A-Z0-9_]{0,63}$` for `VarName` and `SecretName`. The four are inlined where another schema uses them: `inline_schema()` returns `true`.
- N9. The messages of `ParamNameError` and `EnvNameError` are the texts of section 5.1. Example: `the secret name "portal" has the character 'p' at position 0: such a name is made of A to Z, 0 to 9 and '_', and starts with a letter`.

### Parameters

- P1. `ParamType` has four values, written `string`, `number`, `bool` and `choice` in YAML, in JSON and by `Display`. Any other text is rejected, also `boolean` and `String`.
- P2. A `ParamValue` serializes as a JSON scalar: `String` as a string, `Number` as the number it holds, written as `serde_json` writes it, `Bool` as a boolean.
- P3. A `ParamValue` deserializes from whatever kind of scalar the reader delivers: a boolean gives `Bool`; a whole number from `i64::MIN` to `u64::MAX` gives a `Number` that holds that whole number; a floating-point number that is finite gives a `Number` that holds it; a string gives `String` with exactly that text. Everything else is rejected: null, a list, a map, a floating-point number that is not finite, and a whole number outside that range when the reader delivers it as a 128-bit integer. The message of every rejection contains `expected a parameter value: a string, a number or a boolean`.
- P4. Two values are equal when they are the same kind and hold equal content, and `Number` compares as `serde_json::Number` does. So the number `3` differs from the number `3.0`, the string `3` from the number `3`, and the string `true` from the boolean `true`.
- P5. From YAML: `true` and `false` read as `Bool`; `3`, `-3` and `0` as whole numbers; `0.5` and `-2.25` as numbers with a fraction; a quoted scalar always as `String`, also `"3"`, `'true'`, `""` and `"null"`; a plain scalar that YAML takes for none of a boolean, a number or null, such as `eu`, `hello world`, `2026-12-25` or `10m`, as `String`. Null, written `null`, `~` or as nothing, is rejected, and so are `18446744073709551616` and `-9223372036854775809`. Which other spellings YAML takes for a boolean or a number, such as `yes`, `no`, `0x10` or `1_000`, depends on the parser options and is not fixed here.
- P6. `ParamDef::check_value(value)` returns:

| `type` of the definition | `value` | Result |
| --- | --- | --- |
| `string` | `String` | `Ok(())` |
| `number` | `Number` | `Ok(())` |
| `bool` | `Bool` | `Ok(())` |
| `choice` | `String` that equals one of `choices`, compared exactly | `Ok(())` |
| `choice` | any other `String` | `Err(ParamValueError::NotAChoice { value, choices })`, with the text of the value and a copy of the list of the definition |
| any | a value of a kind not named above for that type | `Err(ParamValueError::WrongType { expected, value })`, with the type of the definition and a copy of the value |

  `choices` is looked at only for `choice`; `default` and `description` play no part. An empty `choices` list accepts no value.
- P7. The message of `WrongType` is `the value V does not match the parameter type T`, and of `NotAChoice` `the value V is not one of the choices C`. V is the compact JSON text of the value, a string with its quotes and escapes; T is the `Display` text of the type; C is the list as a compact JSON array. Examples: `the value "eu" does not match the parameter type number`, `the value 3 does not match the parameter type string`, `the value "asia" is not one of the choices ["eu","us"]`.
- P8. The schema of `ParamValue` has `type` equal to the three names `string`, `number` and `boolean`, in any order, and a description. It is not inlined: `inline_schema()` returns `false`, and the workflow schema holds it as `$defs/ParamValue`. `schemars::schema_for!(ParamValue)` has the `title` `ParamValue`.
- P9. A `ParamDef` reads `type` and `default` as required fields, `choices` as a list of text and `description` as optional text. Reading does not compare the default with the type and does not look at `choices`; task 101 does, with `check_value`.

### Reading a workflow

- R1. The smallest document reads: a mapping with `format: 1`, a `name` and `steps` with one step that has an `id` and a `run`. The value has every other field absent or empty.
- R2. The example of section 3.2 reads, and every field holds what the file says.
- R3. An unknown field in any of the ten file types fails with ``unknown field `NAME` ``, where NAME is the field as written.
- R4. A missing required field fails with ``missing field `NAME` ``. The required fields are: `format`, `name` and `steps` of the workflow; `id` and `run` of a step; `cron` of `schedule`; `run` of a command; `file` and `schema` of `check`; `type` and `default` of a parameter.
- R5. An optional scalar or block that is absent or null is `None`. Null is written `null`, `~` or as nothing after the colon. A block written as the empty mapping `{}` is `Some` with every field absent, which is not the same value as `None`.
- R6. A list or a map that is absent is empty, and `[]` or `{}` reads as empty too. Null in place of a list or a map fails, and so does a single scalar in place of a list: `vars: PORTAL` is not a list of one.
- R7. `format: 1` reads. A larger whole number fails with the text of `FormatVersionError::Unsupported { found, newest: 1 }`, for example `format version 2 is newer than this version of Pero reads (up to 1)`. `format: 0` fails with the text of `FormatVersionError::Zero`. Anything that is not a whole number from 0 to 4294967295 fails: `"1"` in quotes, `1.0`, `v1`, `-1`, `4294967296`, null, a list.
- R8. `max_runs`, `attempts` and `backoff` read a whole number from 1 to 4294967295. They reject `0`, a negative number, a number with a fraction, a number in quotes, other text, a larger number and a list.
- R9. `on_overlap` reads `skip` and `queue`; `mode` reads `extend` and `replace`; `type` reads the four values of P1. Any other text, also in another case, fails with ``unknown variant `TEXT` ``. A list or a map fails.
- R10. `timeout`, `grace` and `delay` read the text form of `Duration` (010, D2 to D4); `0s` reads. Other text fails with the `Display` text of the `DurationError`, for example `duration "30" is malformed`.
- R11. `name` is a `WorkflowName`; `id` and the items of `needs` are `StepId`s; `pool` is a `PoolName`; the items of `secrets` are `SecretName`s; the items of `vars` are `VarName`s; the keys of `params` are `ParamName`s. A value that breaks its rule fails with the `Display` text of the typed error.
- R12. A value of the wrong shape fails: a scalar or a list where a block is expected (`retries: 3`, `retries: [3, 30s, 2]`, `check: result.json`, `schedule: "0 3 * * *"`, `notify: [{run: x}]`); a scalar where a command is expected (`on_success: [./a.sh]`); a mapping where a list is expected (`steps` or `on_success` as a mapping); a list where a map is expected (`params: [{name: p}]`); a list or a mapping where text is expected (`run: [echo, a]`).
- R13. A document whose root is not a mapping fails: a list, a scalar, null, the empty document.
- R14. Reading does not check the following, and each of these documents reads: no steps (`steps: []`); two steps with the same id; a `needs` entry that names no step, the step itself, or the same step twice; an empty or blank `run` or `probe`; a step or a command without any timeout, or with `timeout: 0s`; any text as `workdir`, `file`, `schema`, `cron` or `timezone`; a name twice in `secrets`, `vars` or `choices`; a `default` that does not match its `type`; `choices` on a parameter that is not a `choice`, or none on one that is. Tasks 101, 102 and 220 check them.
- R15. `serde_json::from_str::<Workflow>` follows R3 to R13, with the differences of JSON: text is only a JSON string, so a number or a boolean in a text field fails; a boolean field takes only `true` and `false`; a key that appears twice fails with ``duplicate field `NAME` ``. One part of R12 does not hold in JSON: an array in place of a block is not rejected (S12, row d).

### YAML scalars

- Y1. A text field reads any scalar that is not null and holds its text exactly as written, also when YAML would take the scalar for a number or a boolean: `id: 123` is the id `123`, `run: true` the command `true`, `workdir: 1.50` the text `1.50`, `probe: no` the text `no`, `file: 0x10` the text `0x10`. The text fields are `name`, `description`, `cron`, `timezone`, `id`, `workdir`, `run`, `pool`, `probe`, `file`, `schema`, the three duration fields, a parameter’s `description`, and the items of `needs`, `secrets`, `vars` and `choices`.
- Y2. Null is not text. A required text field that is null fails, and so does a null item in `needs`, `secrets` or `vars`. In quotes, `"null"` and `"~"` are text.
- Y3. A block scalar is text with its line breaks as YAML defines them: a literal block (`|`) keeps them, a folded block (`>-`) joins the lines with a space.
- Y4. `enabled` and `safe_to_restart` read `true` and `false`. They reject a boolean in quotes, a number, other text and a list.

### Effective settings

- E1. `Workflow::max_runs()` is `concurrency.max_runs`, or 1 when the block or the field is absent.
- E2. `Workflow::on_overlap()` is `concurrency.on_overlap`, or `OnOverlap::Skip` when the block or the field is absent.
- E3. `Workflow::notify_mode()` is `notify.mode`, or `NotifyMode::Extend` when the block or the field is absent.
- E4. `Schedule::is_enabled()` is `enabled`, or `true` when the field is absent.
- E5. `Workflow::step_settings(step)` resolves every setting by itself, field by field:

| Setting | First choice | Second choice | Otherwise |
| --- | --- | --- | --- |
| `timeout` | `step.timeout` | `defaults.timeout` | `None` |
| `attempts` | `step.retries.attempts` | `defaults.retries.attempts` | 1 |
| `delay` | `step.retries.delay` | `defaults.retries.delay` | `Duration::ZERO` |
| `backoff` | `step.retries.backoff` | `defaults.retries.backoff` | 1 |
| `grace` | `step.grace` | | `DEFAULT_GRACE`, 60 seconds |
| `safe_to_restart` | `step.safe_to_restart` | | `false` |

  So a step with `retries: {attempts: 1}` under `defaults.retries: {attempts: 3, delay: 30s, backoff: 2}` has 1 attempt, a delay of 30 seconds and a multiplier of 2. A value that is set wins even when it equals the built-in default or is zero.
- E6. `step_settings` uses only its two arguments: it works for any `Step`, also one that is not in `self.steps`, and looks nothing up.
- E7. `Workflow::hook_timeout(hook)` is `hook.timeout`, or `defaults.timeout`, or `None`.
- E8. `WORKFLOW_FORMAT` is `FormatVersion::V1`, and `DEFAULT_GRACE` is 60 seconds.

### Later-wave fields

- L1. `LATER_FIELDS` holds exactly these ten entries, in this order:

| # | `place` | `name` | `feature` |
| --- | --- | --- | --- |
| 1 | `Workflow` | `run_after` | `running after another workflow` |
| 2 | `Schedule` | `catchup` | `catch-up` |
| 3 | `Schedule` | `max_catchup` | `catch-up` |
| 4 | `Step` | `when` | `branching` |
| 5 | `Step` | `trigger` | `branching` |
| 6 | `Step` | `start` | `start and poll steps` |
| 7 | `Step` | `poll` | `start and poll steps` |
| 8 | `Step` | `image` | `containers` |
| 9 | `Step` | `compose` | `containers` |
| 10 | `Notify` | `stalled` | `the stalled notification` |

- L2. `later_field(name)` returns the entry whose `name` equals the argument exactly, and `None` otherwise: the comparison respects case and trims nothing. No field of the first version is in the table.
- L3. For every entry, a document with that field at its place fails with ``unknown field `NAME` ``, and its JSON value fails the workflow schema. The place is the top level for `Workflow`, the `schedule` block for `Schedule`, a step for `Step` and the `notify` block for `Notify`.
- L4. The table is data for messages. Reading does not consult it, and a later-wave name at another place is an unknown field like any other.

### JSON form

- J1. A `Workflow` serializes to a JSON object with the fields in the order of section 5.3. A field that is `None`, an empty list and an empty map are left out. A block that is `Some` with every field absent is written `{}`.
- J2. `format` is written as the number `1`; names as strings; a duration in its canonical text, so `600s` in a file is `"10m"` in JSON; an enum value in lower case; a parameter default as a JSON scalar; `params` as an object with its keys in the order of their text.
- J3. Reading the JSON form back with `serde_json` gives an equal `Workflow`.
- J4. The smallest document of R1, with the name `w`, the step id `a` and the command `echo`, is `{"format":1,"name":"w","steps":[{"id":"a","run":"echo"}]}`.

### Schema

The JSON value of a YAML document is `serde_saphyr::from_str::<serde_json::Value>(text)`. A document passes the schema when its JSON value is valid against `workflow_schema()` under JSON Schema draft 2020-12.

- S1. `workflow_schema()` equals `schemars::schema_for!(Workflow)`, and two calls return equal values. Its `$schema` is `https://json-schema.org/draft/2020-12/schema` and its `title` is `Workflow`.
- S2. The root has `"type": "object"`, `"additionalProperties": false`, `required` with exactly `format`, `name` and `steps` in any order, and `properties` with exactly the thirteen field names of `Workflow`.
- S3. The property `format` has `"type": "integer"`, `"minimum": 1` and `"maximum": 1`.
- S4. `$defs` holds exactly thirteen entries: `Concurrency`, `Defaults`, `Hook`, `Notify`, `NotifyMode`, `OnOverlap`, `ParamDef`, `ParamType`, `ParamValue`, `ResultCheck`, `Retries`, `Schedule`, `Step`.
- S5. Every schema object that has `properties` also has `"additionalProperties": false`. There are ten such objects, one for each file type, with 48 properties in all. The property `params` has `"type": "object"`, `"additionalProperties": false` and `patternProperties` with the one key `^[a-z][a-z0-9_]{0,63}$`.
- S6. The root, every property of every file type and every entry of `$defs` has a `description` that is not empty. The wording is not fixed by this specification.
- S7. Every `$ref` starts with `#/$defs/`. The value of `$schema` is the only URL in the schema.
- S8. No property of the schema has the name of a later-wave field.
- S9. The properties `max_runs`, `attempts` and `backoff` have `"minimum": 1` and `"maximum": 4294967295`.
- S10. The schemas of `OnOverlap`, `NotifyMode` and `ParamType` accept exactly the values of R9 and reject other strings and other kinds of value.
- S11. The schema agrees with the types on the document sets of `test-cases.md`: every document of the valid set reads and passes the schema; every document of the invalid set fails to read and fails the schema; every document of the unchecked set, which shows R14, reads and passes the schema. The JSON form (J1) of every workflow read from the valid set passes the schema.
- S12. The known differences, all at the edges:

| # | Document | Types | Schema | Why |
| --- | --- | --- | --- | --- |
| a | A text field written as a plain scalar that YAML takes for a number or a boolean: `id: 123`, `run: true`, `name: 2026` | Read (Y1) | Fails | The JSON value holds a number or a boolean. Which plain scalars that concerns depends on the parser options. In JSON both reject. |
| b | A number with a zero fraction where a whole number is expected: `format: 1.0`, `max_runs: 2.0` | Fail | Passes | In JSON Schema `1.0` is an integer. |
| c | A duration of more than `u64::MAX` seconds: `timeout: 18446744073709551616s` | Fails | Passes | A pattern cannot express the range. |
| d | A JSON array in place of a block, in JSON only | Reads it by position | Fails | What a derived reader does; finding 4 of 010 `code-review-1.md`, which needs one decision for all contracts. No test fixes this behaviour. |

## 7. Dependencies

No crate that the workspace does not already list.

`crates/pero-contracts/Cargo.toml`: the line `serde_json = { workspace = true }` moves from `[dev-dependencies]` to `[dependencies]`, in alphabetical order, and nothing else changes. This is the one edit that 010 rule K3 allows; 012 may make the same edit, and the two merge without a conflict. The two sections then read:

```toml
[dependencies]
jiff = { workspace = true }
schemars = { workspace = true }
serde = { workspace = true }
serde_json = { workspace = true }
sha2 = { workspace = true }
thiserror = { workspace = true }

[dev-dependencies]
serde-saphyr = { workspace = true }
```

| Dependency | Used for | Reason |
| --- | --- | --- |
| `serde_json`, now outside tests | `ParamValue::Number`, and the JSON text of a value in the messages of `ParamValueError` | Decision D14. `cargo tree -p pero-contracts -e normal -i serde_json` shows that `schemars` already brings it, so the crate gains no new package |
| `serde`, `schemars`, `thiserror` | The derives, the schema and the error enums | Already dependencies of the crate |
| `serde-saphyr`, tests only | Unit tests that read YAML | Already a development dependency of the crate |

The acceptance test author adds one line to `tests/acceptance/Cargo.toml`, under `[dev-dependencies]` between `jiff` and `pero-contracts`: `jsonschema = { workspace = true }` (D15). It is the first use of `jsonschema` in the workspace, so `Cargo.lock` gains about 50 packages, some of them only for other platforms. `tokio` appears in the lock file among them, through a dependency for a web target that is never compiled on Linux or macOS; `cargo tree -i tokio` prints nothing for the host. The acceptance crate is not part of the binary, so the lightness budget is not touched.

`pero-contracts` still does no input or output and depends neither on Tokio nor, outside tests, on `serde-saphyr` or `jsonschema`.

## 8. Files this task may touch

- `crates/pero-contracts/src/workflow/**`
- `crates/pero-contracts/Cargo.toml`, only the move of section 7
- `Cargo.lock`
- `docs/open-questions.md`, `tasks/011-contracts-workflow/**`

The acceptance test author adds the line of section 7 to `tests/acceptance/Cargo.toml` and writes the tests in a new folder, `tests/acceptance/tests/contracts_workflow/`, with a `main.rs`. It touches no file of `tests/acceptance/tests/contracts_foundation/`.

Not touched: `crates/pero-contracts/src/lib.rs` and the other base files, `src/state/**`, `src/api/**`, the root `Cargo.toml`, `clippy.toml`, `CLAUDE.md`. Tasks 012 and 014 run at the same time; the only files this task shares with them are `crates/pero-contracts/Cargo.toml` (the same K3 line as 012), `tests/acceptance/Cargo.toml` (one added line), `Cargo.lock` and `docs/open-questions.md` (union merge).

## 9. Split

This task stays one pull request: one module of about 800 lines with its documentation comments, plus its unit tests, and no other crate changes. It creates no new task.

Types that other contract tasks may take from here, by path, without a change in this task: `ParamName` and `ParamValue` (the parameters of a run in the context file and in a start request), `PoolName`, `SecretName`, `VarName` (state files, space settings, API answers), `Hook` (the default notifications of a space), `ParamDef::check_value` and `workflow_schema()` (API).

Notes for existing tasks:

- 012, 013: the types above. A parameter override in a request is a `ParamValue` in JSON; turning the text of a command-line option into a value of the right type is the client’s business (152).
- 100: read with `serde_saphyr::from_str::<Workflow>`. For an unknown field, `error.without_snippet()` is `serde_saphyr::Error::SerdeUnknownField { field, expected, location }`; `later_field(field)` then names the feature. A file of a later format most likely fails on an unknown field before `format` is reached, depending on the order of the lines, so a first look at `format` alone gives the better message. With the default options `yes`, `no`, `on`, `off`, `y` and `n` are booleans, so `default: no` is the boolean `false` and the JSON value of `run: y` is `true`; `0x10`, `1_000` and `010` are numbers. The option `strict_booleans` and the other parser options are that task’s decision, as are duplicate keys, aliases and merge keys, the budget, and whether the file name must equal `name` (A22).
- 101: the list of R14. For the timeout, `step_settings(step).timeout` and `hook_timeout(hook)` must be `Some` and not zero for every step and every command. For a parameter, `def.check_value(&def.default)`; when a `string` or `choice` default fails because YAML read it as a number or a boolean, the message should say to put it in quotes. Also: `choices` only on `choice` and not empty there, and no name twice in a list.
- 102: `schedule.cron` and `schedule.timezone` are plain text here.
- 131: pools are keyed by `PoolName`, variables by `VarName`; a space’s default notifications can be two lists of `Hook`. 132: secrets are keyed by `SecretName`.
- 200: the environment names. A parameter is `PERO_PARAM_` plus its name in upper case, a variable `PERO_VAR_` plus its name; the name rules make both valid and free of collisions. Still to decide there: the text of a `ParamValue` in the environment, the name under which a secret is passed and what happens when it collides with `PATH` or a `PERO_` variable, and which apps root an absent `workdir` means when a space has its own.
- 201: how the delay grows from `delay` and `backoff`; where `check.file` and `check.schema` are looked up (A16).
- 202: `notify_mode()`, `hook_timeout()`; a hook or notification command has no `grace`, so `DEFAULT_GRACE` applies. 203: `step_settings(step).safe_to_restart`. 211: `max_runs()`, `on_overlap()`, `Step::pool`.
- 220: layer 2 checks `vars`, `secrets`, `pool`, `workdir`, `check.schema` and the programs of `run` and `probe`.
- Backlog, with finding 4 of 010 `code-review-1.md`: whether contract types should refuse a JSON array in place of a block (S12, row d).

## 10. Assumptions

Each is recorded in `docs/open-questions.md` under `## 011-contracts-workflow`.

- A1. `format` is required in a workflow file, and the first version reads only `1`.
- A2. Pero validates a workflow by reading it into the types. The schema is published and is not what Pero validates with.
- A3. How a user or an agent gets the schema is not decided here; this task provides the function.
- A4. A parameter name is made of lower-case letters, digits and `_`, starts with a letter and has at most 64 characters. A step sees it in upper case after `PERO_PARAM_`.
- A5. A variable name and a secret name are made of upper-case letters, digits and `_`, start with a letter and have at most 64 characters. A pool name follows the rule of workflow names.
- A6. The parameter types are written `string`, `number`, `bool` and `choice`.
- A7. A parameter value is a JSON scalar. `number` covers whole numbers and numbers with a fraction, within 64 bits. The choices of a `choice` are text. Every parameter has a default.
- A8. Null means absent for an optional scalar or block and is an error for a list, a map and a required field. A list is always written as a list. A text field takes any scalar as its text.
- A9. `schedule.enabled` is `true` when absent.
- A10. `concurrency.on_overlap` is `skip` when absent.
- A11. `defaults` holds `timeout` and `retries` only. Settings resolve field by field: the step, then `defaults`, then the built-in default. `defaults.timeout` also serves hook and notification commands.
- A12. `retries.attempts` counts every attempt, the first included, and is 1 when absent; `delay` is `0s` when absent; `backoff` is a whole number from 1, and 1 when absent.
- A13. The time a step gets to stop is the field `grace`, on a step only, 60 seconds when absent.
- A14. `safe_to_restart` is `false` when absent.
- A15. `workdir` is optional for a step and for a command; absent means the apps root itself.
- A16. A result check names both `file` and `schema`; the file is relative to the step’s output folder and the schema to its working directory.
- A17. A hook or notification command has `run`, `workdir`, `timeout` and `secrets`, and nothing else of a step.
- A18. `notify.mode` is `extend` or `replace`, one value for both events, `extend` when absent.
- A19. The later-wave fields are the ten of L1. `compose` is among them. The memory and CPU limits and the Kubernetes step type have no field name yet.
- A20. A list or a map in a contract type is a `Vec` or a `BTreeMap` that is left out when empty, not an `Option` of one.
- A21. Every field in the schema has a description, whole numbers have both bounds, and the schema differs from the types only as S12 lists.
- A22. Whether the file name of a workflow must equal its `name` is not decided here.
- A23. The types set no limit on sizes: the number of steps or parameters, the length of a command.
