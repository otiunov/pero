# 231-ops-system-space: the built-in system space with the embedded prune workflow

Design iteration 3. Crate: `pero-ops` (part “Operations” of the build plan).

The row of the board: “The built-in system space with the embedded prune workflow, created at first start and never overwritten.” It depends on 230 (`pero prune`, merged), 131 (spaces, merged) and 027 (a guard of the acceptance harness, in design; it binds only step 2a of this task).

Iteration 2 answers design review 1; `notes.md`, section “Design, iteration 2”, says for each finding what changed and where. Changed in their meaning: D8 (the write is behind the check), D9 (04:30), D12 and R4 (the variables of the main file), D13, D14, R1, R7, T6, the return type of `system_vars`, the signature of `ensure_built_in`, the two error sources, which are boxed, E2, E9, E10, section 7, and the bytes and the hash of section 4. New: D18, D19, `SystemVars`, `SystemNotify`, `system_notify`, `EnsureError::Refused`, W10, W11, V7, N1, N2 and E11 to E13. No other number changed its meaning, and none was removed.

Iteration 3 answers design review 2; `notes.md`, section “Design, iteration 3”, says it finding by finding. No decision, no statement and no interface changed, and section 8 is as design review 2 confirmed it. The blocking finding of that review is a value of a test case and changes `test-cases.md` alone. Here, section 7 gains two notes for 300 (the findings N2 and N3 of the review: the case that holds the wiring of the gate, and a notification for a refused definition), A3 in section 14 names one more configuration for the person (the finding N4), and section 15 says what ran in iteration 3.

## 1. Scope

In scope, all of it in `pero-ops`:

- The definition of the built-in cleanup workflow as bytes, embedded in the binary (section 4).
- `system_vars` and `system_notify`: what the daemon gives the system space, its variables and its default notification commands, so that the step of that workflow finds the binary, the data root and the retention rules, and so that a failed cleanup is reported (sections 5.2 and 5.3).
- `ensure_built_in`: the one call with which the daemon makes the definition the accepted version of `system/prune` when that workflow is missing and the preflight check passes, and never otherwise (section 5.4).
- What the system space is in terms of the merged parts, as decisions (section 3) and as requirements on the two tasks that finish it: a small task of `pero-config`, `142-config-system-space` (section 8), and the assembly, 300 (section 7).

Out of scope:

- `pero install` (232).
- The `Space` value of the system space. `pero_config::Spaces` never holds the name `system` today and a `Space` cannot be built outside `pero-config` (131, D11). That is the task `142-config-system-space` (section 13). This task does not wait for it.
- The calls at the start of the daemon, its log lines, the access map, the environment that the check of the definition runs against, and the run of the workflow by the real scheduler and the real engine under a daemon: 300 and the engine and scheduler tasks. Section 7 says exactly what 300 does.
- Running a notification command: the engine has no notifications yet. This task decides which commands the system space has; the engine task that runs notifications and 300 hold that they fire.
- Any change of `pero prune` (230, 233, 235), of the state store, of the contracts, of the preflight part and of the acceptance harness. No harness file changes: there is no `frozen-change.diff`.
- Everything of the second and third waves. The Parquet archive before deletion, which the concept places in the second wave, is not prepared.

## 2. What is merged and what this design rests on

- `pero prune --step` (230, 233) reads the data root and the rules from the variables `PERO_VAR_PRUNE_DATA_ROOT`, `PERO_VAR_PRUNE_KEEP_LOGS`, `PERO_VAR_PRUNE_KEEP_RUNS` and `PERO_VAR_PRUNE_MAX_SIZE_MB`, strictly: a missing data root, an empty value and any other name that begins with `PERO_VAR_PRUNE_` fail the cleanup before anything is touched. It loads no configuration and must not carry `--config`. `pero_ops::step_vars(&Config)` gives the pairs.
- The engine (200) gives a step every variable of its space as `PERO_VAR_<KEY>`, a `PATH` that is the setting `path`, and nothing of the environment of the daemon. It looks the space up in `pero_config::Spaces`. A step without `workdir` runs in the first apps root of its space that exists (134, `resolve_workdir`).
- The state store (111) keeps an accepted workflow as `workflows/<space>/<workflow>/accepted.json` and `v<n>.yaml` in the data root, writes through a temporary file and a rename, and counts versions across a removal. `AcceptedThrough::BuiltIn` and `Actor::Daemon` exist for this task (016).
- The access map (140, 133) treats a space without grants as a space of the administrators and of the owners of the daemon.
- The preflight check (220, 221): `pero_preflight::check_file(bytes, &CheckEnvironment)` runs layer 1 and, when that found nothing, layer 2, and returns a `pero_contracts::api::CheckReport` with the layers that ran. Layer 2 does not look up the program of a command whose first word is `exec` followed by a quoted variable. It takes the default notification commands of the space as commands of every workflow whose `notify` mode is `extend`, which is the default, and reports a secret that a command names and the space does not define.
- Secrets (132): `secrets_file` is a key of a space file and of nothing else (D1 there), so the main file names no secrets file, and a default notification of the main file needs its secrets in every space in which it runs (D22 there). A space without a space file has no secrets.
- The `[vars]` of the main file are the variables of every space whose own file does not override them (131). They are set in the file only; no variable of the environment of the daemon sets them.

## 3. Decisions

| # | Decision | Follows from |
| --- | --- | --- |
| D1 | **The system space is an ordinary API-managed space named `system`**, and no part treats it specially. It is one more `Space` of `Spaces`, with `managed_by` = `api`, built by `pero-config` from the values of the daemon and from what this crate computes (section 8). Its workflow files are the accepted copies of the state store, below the data root, and nowhere else. The scheduler finds `system/prune` through `WorkflowStore::workflow_names`, as it finds every workflow of an API-managed space. Assumption A1. | Concept, “Cleanup and retention” (“A built-in, API-managed space named system”); `CLAUDE.md`, design rules (“such a space keeps its workflow files in the data root”, “The daemon writes only into the data root”); 016, note for 231; 131, D11 |
| D2 | **A user cannot take the name, and the space has no file of its own.** Nothing to build: 131 refuses a space file `system.toml`, ignores a folder `system` of the spaces root and refuses `system` as a parent. | 131, D11, S4 |
| D3 | **Who sees and changes it: the administrators and the owners of the daemon, with every command; nobody else, who is answered `not_found`.** The space enters the access map with no grants (300). It shows in `daemon_status` and in the dashboard for exactly these callers. An administrator may start, pause, resume, apply, delete and rerun there as in any API-managed space. | Concept, “Cleanup and retention” (“Only an administrator can see and change the system space. It appears in the dashboard like any other space”); 140, D17; 133, D9; 016, B37 |
| D4 | **“Created at first start” is one rule for every start: the definition is written when the workflow is missing.** Missing means that the store answers `None` for `system/prune`: on a new data root, after an administrator deleted the workflow, and after a start at which the check refused the definition (D8). There is no “first start” flag. | Concept (“The daemon writes its embedded definition only when the workflow is missing”); 221, note for 231 |
| D5 | **“Never overwritten”: when the store holds an accepted version of `system/prune`, whatever its text, the call writes nothing**: not a byte below the data root. That holds for a version that an administrator applied, and also for a built-in definition of an earlier binary that nobody changed: an upgrade of the binary does not replace it. The call tells the daemon which of the three it found, and the daemon logs it. Assumption A4, for the person. | Concept (“only when the workflow is missing and never overwrites a changed one”) |
| D6 | **What cannot be read is not replaced.** A damaged record, a record of a newer format, a copy that is missing or does not fit its record: the call writes nothing and returns an error that the daemon logs. The way back is an administrator’s: delete the workflow and restart the daemon, or apply a version. A version that can be read is kept whatever its text is: the call does not read it as a workflow, and a text that this binary no longer takes as a workflow is the scheduler’s and the engine’s to report, as for every accepted workflow. Assumption A5. | Concept (“never overwrites a changed one”: a file that cannot be read is not known to be unchanged); 111, DM6; 221, D13 |
| D7 | **The definition is accepted with one store call**, with `Actor::Daemon`, `AcceptedThrough::BuiltIn`, no source root and no source file. Its version is the one the store gives: 1 on a new data root, and the next number after a removal. The store writes through a temporary file and a rename. | 221, note for 231; 016, example `AS`; 111, AC6, RM6; `CLAUDE.md` (“Writes go through a temporary file and a rename”) |
| D8 | **The write is behind the check.** The definition is written only when layers 1 and 2 of the preflight check have passed for its bytes, in the environment of the space, at that start. With a finding nothing is written, not a byte: the call returns the report, the daemon logs the findings, and the next start tries again (D4). So the store never holds a built-in version that `pero check` refuses at the moment of its write, on any installation, and the rule of `CLAUDE.md` needs no exception. A version that is there is not checked again: it was accepted once, and what changes in its environment afterwards shows at the run, as for every accepted workflow. The reasons for the gate stand below this table. | `CLAUDE.md`, design rules (“A workflow version that fails the preflight check is never accepted”); concept, “Preflight check” (“pero apply runs the same layers 1 and 2 before it writes”); design review 1, F1 |
| D9 | **The schedule: every day at 04:30 in the time zone of the system space**, which is the time zone of the daemon, UTC by default. One run at a time, and a run that is due while one works is skipped. The hour lies outside 01:00 to 04:00, the local hours that a change of the clocks skips or repeats in Europe and in North America. The definition names no zone and the system space has none of its own (R5), so the question exists only on a daemon whose setting `timezone` names a zone with summer time; with the default, UTC, every hour is the same. The rules of the scheduler cover a time that is skipped or repeated, so 02:30 would be no fault; 04:30 keeps the one workflow that every installation has away from them. The hour costs nothing to choose before the first release and cannot be changed for an installation afterwards (D5). | Concept (“Once a day”; “Time zones”); design review 1, F5. Assumption A7 |
| D10 | **The step: one command, `exec "$PERO_VAR_PERO_EXE" prune --step`**, with a timeout of 3 hours, one attempt, and `safe_to_restart: true`. No working directory, no secret, no pool, no hook, no `notify` block. | Concept (“runs the pero prune command from the same binary”); 230, notes for 231; 233 (no `--config`). Assumption A7 |
| D11 | **The step finds the binary through a variable of the system space, `PERO_EXE`**, whose value is the path of the executable of the daemon, read once at start. The path is not written into the YAML, so a binary installed at another path is found after the next start. The `PATH` of steps is not used. The value is no secret: it shows in the run context and in the variables of the space, to administrators. | `CLAUDE.md` (“One binary and the wrapper”, “Values reach a step as environment variables with the `PERO_` prefix”, “No templates, expressions or functions in YAML”); 230, note (“the `PATH` of steps need not hold `pero`”). Assumption A11 |
| D12 | **The variables of the system space are computed here: the pairs of the daemon, and after them the `[vars]` of the main file without the names that belong to the daemon there.** The pairs of the daemon are `PERO_EXE` and the pairs of `step_vars`: the data root and the rules that are set. The `[vars]` of the main file reach the system space as they reach every space, so that a default notification command and a workflow that an administrator applies there read them. Two kinds of keys of the main file do not: `PERO_EXE`, and every key that begins with `PRUNE_`. The cleanup reads every variable with that prefix: an unknown one fails every cleanup (230, A2), and `PRUNE_KEEP_RUNS` of the main file, on a daemon that sets no such rule, would become a rule and delete runs. The keys that are left out are returned, and the daemon logs them. | 130, design review 1, point 6; 230, D5, D6 and note for 231; concept, “Layout on disk and configuration” (“The main file gives defaults for all spaces”); design review 1, F2. Assumption A3 |
| D13 | **The working directory is the apps root.** The step names none, so it runs in the first apps root of the system space that exists, which is the main apps root. The daemon does not create it (it writes only into the data root); `pero install` does (232). Where nothing is at the apps root, the check of D8 finds it (W5) and the definition is not written. Where the folder goes away after the definition was written, the run fails before the command starts (D14). Assumption A8, for the person. | `CLAUDE.md` (“in a working directory relative to the apps root”); 134, design review 1, finding 6 (“give the step a working directory that exists, or rely on 232”) |
| D14 | **A refused cleanup fails the run.** `pero prune --step` ends with the code 1 for every refusal and every failure (230, D16): the attempt fails, there is no second attempt, and the run ends `failed`. The default notifications of the system space fire on the change of state: the commands of D18. On a daemon that has no such command a failed cleanup shows as a failed run in the history of the system space and nowhere else. The next night tries again. That covers `PruneError::NotOwner` (113, design review 2). | 230, D16, A4; concept, “Notifications” |
| D15 | **Nothing of the system space refuses the start of the daemon.** The functions return typed errors, a refused check among them; the daemon logs them at the level error and goes on. A daemon that cannot clean must still run the workflows. Assumption A10. | Concept, “Reliability”; the simplest rule |
| D16 | **The daemon passes the names.** `ensure_built_in` takes the space, the workflow and the text, and so has no failure that cannot happen: a name is built from text with a fallible function, and the code rules allow no `expect`. The same signature lets a test run the function in any space. | `CLAUDE.md`, code rules |
| D17 | **The crate still logs nothing and reads no clock.** The functions return what they found; the daemon logs. The time is an argument. | 230, L4; `CLAUDE.md` (“A function that only needs the current time takes a `Timestamp` argument”) |
| D18 | **What a default notification of the daemon gets in the system space: the variables of D12, no secret, and so only the commands that name no secret are taken there.** The system space has no secrets: the main file names no secrets file (132, D1), and the system space has no space file (D2). A default command of the main file that names a secret could never be started there, and layer 2 would refuse every workflow of the space for it, the built-in one first (W11). So the system space takes the default commands of the main file that name no secret, in their order, and leaves the others out; the places of those are returned, and the daemon logs them at every start. A command that is taken runs as in every space that has no file of its own: with the `[vars]` of the main file, in the main apps root or in the working directory that it names below it, with the `PATH` of the setting `path`. The built-in definition has no `notify` block and so extends this list (W10). The built-in default of the daemon is no notification at all. Assumption A3, for the person. | Concept, “Notifications” (“Default notifications are set at the space level”); 132, D1, D20, D22; 220 (layer 2 and the default commands); design review 1, F2 |
| D19 | **The check is the caller’s, passed in as a function.** `ensure_built_in` takes a function from the bytes to a `CheckReport` and calls it only when the workflow is missing, between its read and its write. The daemon passes `pero_preflight::check_file` with the environment of the system space (section 7). `pero-ops` gets no dependency on the preflight part: the report is a contract type. The function takes a report as passed only when it has no finding and names both layers, so a caller cannot hand in a check of layer 1 alone by mistake. | Concept, build plan (Operations depends on config and the state store); design review 1, F1 and ruling 3 |

**Why the gate, and not a proof that the definition passes everywhere.** Design review 1 offered both.

1. The gate holds the rule mechanically: whatever layer 2 checks, today or after a later task, a built-in version that fails it is not written. A proof is a list of conditions of layer 2 that somebody has to go through again whenever layer 2, the configuration or section 8 changes.
2. A proof needs a working directory that exists on every daemon. The only folder that the daemon can promise is its data root, so the step would have to run there, as the source root of the workflow or as a second apps root of the space. That stretches the rule “a working directory relative to the apps root, or to the workflow’s own source”, and puts a path of the data root into a record or among the apps roots of a space.
3. A proof also needs “no write when the variables were refused”, which is a gate for one condition.
4. The cost of the gate is small and is named: on an installation where the check finds something (the list is below), there is no cleanup workflow until the cause is removed and the daemon is started again, and the daemon says so in its log at every start. With no retention rule, which is the default, a cleanup removes no run in any case.
5. A start at which the workflow is there pays nothing: the check is not called.

**What layer 2 can find for the built-in definition on an installation.** These are the configurations on which the definition is not written:

- Nothing is at the apps root (D13, A8): a daemon that was started by hand without that folder.
- The system space has no variables, because `system_vars` refused the path of the executable (section 7).
- A default notification command that the system space takes (D18) does not pass there: its program is not found in the `PATH` of steps, or its working directory is not a folder below the main apps root. A working directory that starts with `./` is of this kind: it is relative to the source of a workflow, and the built-in workflow has none.

A default notification that names a secret is not in this list: the system space does not take it (D18).

## 4. The definition

The bytes are those of `tasks/231-ops-system-space/prune.yaml`: 566 bytes, 19 lines, ASCII, line feeds only, one line feed at the end. The developer copies that file to `crates/pero-ops/src/system/prune.yaml`. `ContentHash::of` of the bytes is

```
sha256:70e25fee272aee32f2864ebc97d36d94af0360d4a2f32479bbc5f30e68ebc6ba
```

The text, for reading:

```yaml
# The built-in cleanup workflow of Pero.
#
# The daemon writes this definition when the system space has no workflow named
# prune, and never replaces a version that is there. To change the schedule,
# apply your own version with pero apply. The two variables are set by the daemon.
format: 1
name: prune
description: Deletes old runs and logs
vars: [PERO_EXE, PRUNE_DATA_ROOT]
schedule:
  cron: "30 4 * * *"
concurrency:
  max_runs: 1
  on_overlap: skip
steps:
  - id: prune
    run: exec "$PERO_VAR_PERO_EXE" prune --step
    timeout: 3h
    safe_to_restart: true
```

Why each line is as it is:

- `vars`: the two variables without which the command cannot work. Layer 2 then refuses the definition in a space that lacks one (W4): that is what an administrator sees who applies a changed version somewhere else, and what keeps the daemon from writing the definition when it could not compute the variables (D8). The three rules are not listed: a rule that is not set has no variable.
- `schedule`: 04:30 (D9). No `timezone`, so the zone of the space counts; no `enabled`, so the default of the space counts (section 8, R6).
- `concurrency`: the two values are the defaults of the contract. They are written out because 230 relies on them (A10 there) and an administrator who edits the file should see them.
- `exec`: the shell is replaced by the command, so the wrapper stops the cleanup itself and no shell stands between them. The quotes take the path as it is, with a space or a `$` in it.
- `timeout: 3h`: the concept requires a timeout. The slowest cleanup that 230 measured or derived is the first one after a rule was set on a long history: about 1.5 ms for a run folder, so about 13 minutes for 500 000 runs, and about 4 minutes of listing for 525 000 kept runs (230, section 10 and A13). Three hours is that with a factor of ten for a slow disk. A cleanup that is stopped is harmless: it leaves at most one renamed folder, which the next cleanup sweeps (230, D25).
- No `retries`: the causes of a failed cleanup do not pass in a minute (a wrong owner, a size rule that cannot be met, a refused variable), and the next night is the retry.
- `safe_to_restart: true`: a cleanup that is started twice removes nothing that one alone would keep (230, A10). Without it a cleanup that was lost with a restart would leave its run at “needs attention”, and with one run at a time every later night would be skipped until a person came.
- No `notify`: the definition extends the default list of its space. In the system space that list holds the default commands of the daemon that name no secret (D18), so on a daemon that has such a command a failed cleanup tells a person once and a recovered one once. On a daemon that configures no notification, which is the built-in default, and on one whose commands all name a secret, a failed cleanup shows as a failed run in the history of the system space and nowhere else.

## 5. Interface

Everything below is exported from the root of `pero-ops` (230, L1). The new code is one private module, `system`.

### 5.1 Constants

```rust
/// The text of the built-in cleanup workflow: the bytes of section 4.
pub const PRUNE_WORKFLOW_YAML: &str = include_str!("system/prune.yaml");

/// The name of the built-in cleanup workflow in the system space.
pub const PRUNE_WORKFLOW_NAME: &str = "prune";

/// The key of the variable of the system space that holds the path of the executable of
/// the daemon. A step sees it as `PERO_VAR_PERO_EXE`.
pub const PERO_EXE_VAR: &str = "PERO_EXE";
```

The name of the system space is `pero_config::SYSTEM_SPACE`; this crate does not repeat it.

### 5.2 The variables of the system space

```rust
/// The variables that the daemon gives the system space.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemVars {
    /// The key of each variable, without `PERO_VAR_`, and its value: first `PERO_EXE_VAR`
    /// with the path of the executable, then the pairs of `step_vars(config)` in their
    /// order, then the `[vars]` of the main file that the system space takes, in the
    /// order of their keys. Every key comes once.
    pub pairs: Vec<(String, String)>,
    /// The keys of the `[vars]` of the main file that the system space does not take, in
    /// their order: `PERO_EXE_VAR`, and every key that begins with `PRUNE_`.
    pub reserved: Vec<pero_contracts::workflow::VarName>,
}

/// The variables of the system space for this configuration and this path of the
/// executable of the daemon.
pub fn system_vars(
    config: &pero_config::Config,
    executable: &str,
) -> Result<SystemVars, SystemVarsError>;

/// Why a text is not taken as the path of the executable of the daemon.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SystemVarsError {
    /// The text is empty.
    #[error("the path of the executable is empty")]
    Empty,
    /// The text holds a control character.
    #[error("the path of the executable {value:?} holds a control character")]
    ControlCharacter { value: String },
    /// The text does not start with `/`.
    #[error("the path of the executable {value:?} is not absolute")]
    NotAbsolute { value: String },
}
```

### 5.3 The default notifications of the system space

```rust
/// The default notification commands that the daemon gives the system space for one
/// event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemNotify {
    /// The commands that the system space takes: those that name no secret, in their
    /// order.
    pub commands: Vec<pero_contracts::workflow::Hook>,
    /// The places, counted from 0, of the commands that it does not take: each names a
    /// secret.
    pub with_secrets: Vec<usize>,
}

/// Which commands of one default notification list of the daemon the system space takes.
pub fn system_notify(commands: &[pero_contracts::workflow::Hook]) -> SystemNotify;
```

The daemon calls it once with `Config::notify_failed()` and once with `Config::notify_recovered()`.

### 5.4 The built-in definition in the store

```rust
/// Makes `yaml` the accepted version of the workflow when the workflow is missing and
/// `check` passes for its bytes, and writes nothing otherwise. `check` is called only
/// when the workflow is missing. For the daemon alone, before it serves.
pub async fn ensure_built_in<S, C>(
    store: &S,
    space: &pero_contracts::SpaceName,
    workflow: &pero_contracts::WorkflowName,
    yaml: &str,
    now: pero_contracts::Timestamp,
    check: C,
) -> Result<Ensured, EnsureError>
where
    S: pero_state::WorkflowStore,
    C: FnOnce(&[u8]) -> pero_contracts::api::CheckReport;

/// What `ensure_built_in` did or found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ensured {
    /// The workflow was missing, the check passed, and the text is now its accepted
    /// version.
    Created {
        /// The record that the store wrote.
        accepted: pero_contracts::state::AcceptedWorkflow,
        /// `Acceptance::damaged` of the store: the path of a damaged tombstone that the
        /// version count was taken around, and `None` otherwise.
        damaged: Option<String>,
    },
    /// A version is there. Nothing was written, and the check was not called.
    Kept {
        /// The record that is there.
        accepted: pero_contracts::state::AcceptedWorkflow,
        /// What that version is.
        what: Kept,
    },
}

/// What the version that was kept is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kept {
    /// Its text is `yaml`: the hashes are equal.
    Current,
    /// Another text, accepted through `built_in`: the definition of another binary.
    EarlierBuiltIn,
    /// Another text, accepted any other way: somebody changed the workflow.
    Changed,
}

/// Why the text is not the accepted version and no usable version was found.
#[derive(Debug, thiserror::Error)]
pub enum EnsureError {
    /// What is there cannot be read. Nothing was written, and the check was not called.
    #[error(
        "the workflow {workflow} of the space {space} cannot be read, and the built-in definition was not written over it"
    )]
    Unreadable {
        space: pero_contracts::SpaceName,
        workflow: pero_contracts::WorkflowName,
        #[source]
        source: Box<pero_state::ReadWorkflowError>,
    },
    /// The workflow was missing and the check did not pass. Nothing was written.
    #[error(
        "the built-in definition of the workflow {workflow} of the space {space} did not pass the preflight check and was not written"
    )]
    Refused {
        space: pero_contracts::SpaceName,
        workflow: pero_contracts::WorkflowName,
        /// The report as `check` returned it: with its findings, or without a finding
        /// and without one of the layers `file` and `environment`.
        report: pero_contracts::api::CheckReport,
    },
    /// The workflow was missing, the check passed, and the store did not accept the text.
    #[error("the built-in definition of the workflow {workflow} of the space {space} was not accepted")]
    NotAccepted {
        space: pero_contracts::SpaceName,
        workflow: pero_contracts::WorkflowName,
        #[source]
        source: Box<pero_state::ChangeWorkflowError>,
    },
}
```

The two sources are boxed because the linter refuses a function whose error is 128 bytes or larger (`clippy::result_large_err`), and each of the two store errors with the two names is 136; `pero-engine` boxes `ReadWorkflowError` for the same reason. `Refused` holds its report unboxed: the type stays below the bound, as the prototype showed with the linter of the workspace.

No exit code, no command and no file format of its own: the files are those of the state store.

## 6. Behaviour

### 6.1 The definition

- W1. `PRUNE_WORKFLOW_YAML` is byte for byte the text of section 4: 566 bytes, ASCII, no carriage return, exactly one line feed at its end, and `ContentHash::of(PRUNE_WORKFLOW_YAML.as_bytes())` is the hash of section 4. `PRUNE_WORKFLOW_NAME` is `prune` and is a `WorkflowName`.
- W2. Layer 1. `pero_workflow::check_bytes(PRUNE_WORKFLOW_YAML.as_bytes())` has `result` equal to `Ok` and `hash` equal to the hash of section 4. The workflow has: `format` 1; `name` `prune`; `description` `Deletes old runs and logs`; `vars` `PERO_EXE` and `PRUNE_DATA_ROOT`, in this order; no parameter; a schedule with `cron` `30 4 * * *`, no `timezone` and no `enabled`; `concurrency` with `max_runs` 1 and `on_overlap` `skip`; no `defaults`; no hook; no `notify`; and exactly one step, with `id` `prune`, `run` equal to `exec "$PERO_VAR_PERO_EXE" prune --step`, `timeout` 3 hours, `safe_to_restart` `true`, and no `needs`, `workdir`, `retries`, `grace`, `secrets`, `pool`, `probe` or `check`.
- W3. Layer 2, in its space. `pero_preflight::check_file(PRUNE_WORKFLOW_YAML.as_bytes(), &environment)` has no finding, the layers `file` and `environment`, and one command, the step `prune`, whose working directory is the apps root, when the environment has: the variables `PERO_EXE` and `PRUNE_DATA_ROOT`, with or without others; one apps root that is an existing folder; no pool, no secret, no default notification and no source root. That holds for every `path`, also one that names no folder and no program: the command names no program that is looked up.
- W4. Layer 2, a missing variable. In the environment of W3 without `PERO_EXE` the report has exactly one finding, of the layer `environment`, for no step, whose message names `PERO_EXE`. The same for `PRUNE_DATA_ROOT`. Without both it has two.
- W5. Layer 2, no apps root. In the environment of W3 with an apps root at which nothing is, the report has exactly one finding, of the layer `environment`, for the step `prune`.
- W6. The command. Run by the engine through a real wrapper in a space that has the variable `PERO_EXE`, the step starts the program whose path is the value of that variable, taken as it is written, also with a space and a `$` in it, with exactly the two arguments `prune` and `--step`. The name that the command reads is `STEP_VAR_PREFIX` followed by `PERO_EXE_VAR`.
- W7. What the step is given. In that run the program finds in its environment `PERO_VAR_` followed by the key of every variable of the space, with its value; no name that begins with `PERO_VAR_PRUNE_` other than the four of 230; and no `HOME`, no `PERO_CONFIG`, no `PERO_TEST_CLOCK` and no name that begins with `PERO_DAEMON_`. Its working directory is the apps root.
- W8. The end. When the program ends with the code 0, the run ends `success`. When it ends with the code 1, the step has had one attempt, with the exit code 1, and the run ends `failed`. In a space that has no variable `PERO_EXE`, the step has one attempt that ends with a code that is not 0, and the run ends `failed`: the engine starts a run whatever the `vars` of its workflow name (200), and the shell finds no program.
- W9. The limit. While the program works, the run is among the runs of the store that have a marker. When the program has not ended 3 hours after its start, the step is stopped and the run ends `failed`; afterwards the run has no marker.
- W10. Layer 2, with default notifications that the system space takes. In the environment of W3 whose `path` names a folder that holds an executable file `tell`, and whose `notify_failed` and `notify_recovered` each hold one command that names no secret and whose `run` starts with the word `tell`, the report has no finding and exactly three commands, in this order: the step `prune`, the entry 0 of the list `notify_failed` and the entry 0 of the list `notify_recovered`, each with the apps root as its working directory. So the definition extends the default lists of its space: what the space has as its default, a failed and a recovered cleanup run.
- W11. Layer 2, with a default notification that the system space does not take or cannot run. (a) In the environment of W3 whose `path` names the folder of W10, whose `notify_failed` holds the command of W10 and, after it, a command that names the secret `CHAT_TOKEN`, and whose `notify_recovered` is empty, the report has exactly one finding: of the layer `environment`, for the entry 1 of the list `notify_failed`, with the message `the secret CHAT_TOKEN is not defined in the space system`. (b) In the environment of W3 whose `notify_failed` holds the command of W10 alone and whose `path` names a place at which nothing is, the report has exactly one finding: of the layer `environment`, for the entry 0 of the list `notify_failed`.

W6 to W9 are statements about the definition: the engine and the wrapper do the work (200 and the tasks of the wrapper), and the cases run the text of section 4 through them with a program of the test in the place of the binary (T4). W10 and W11 say what layer 2 makes of the default commands; that a notification is started when a run fails is the engine’s (section 12).

### 6.2 What the daemon gives the system space

- V1. `PERO_EXE_VAR` is `PERO_EXE`. It is a `VarName`, and it does not begin with `PRUNE_`.
- V2. `system_vars(config, executable)` returns, when it does not refuse, a value whose `pairs` are: first the pair `(PERO_EXE_VAR, executable)`, the text unchanged; then the pairs of `step_vars(config)` in their order; then, for every entry of `config.vars()` that is taken (V7), its key and its value, unchanged, in the order of the keys. Every key comes once.
- V3. It refuses `executable`, in this order: the empty text (`Empty`); a text in which `char::is_control` is true for a character (`ControlCharacter`, with the text); a text that does not start with `/` (`NotAbsolute`, with the text). Nothing else is looked at: the function asks nothing of the file system, and a `..` part, a space, a `$`, a quote and a `*` are taken as they are written.
- V4. Every key of `pairs` is a `VarName`, and no value holds a control character: the pairs are variables that a space may have (131, K4).
- V5. The step reads them. With every key of `pairs` prefixed by `STEP_VAR_PREFIX`, `PruneSettings::from_step` returns `Ok` of the value that `PruneSettings::from_config(config)` returns, whatever the `[vars]` of the main file hold: neither the pair of the executable nor a key of the main file disturbs the strict reading of 230, and no key of the main file becomes a rule.
- V6. The command reads them. `pero prune --step`, started with exactly these prefixed pairs as its variables and no `HOME`, ends with the code 0, and the first two lines of its report name the data root and the three rules of the configuration (230, the head of a report): `cleanup of <data root> at <time>` and `rules: keep_logs=<…> keep_runs=<…> max_size_bytes=<…>`, where a rule that is not set reads `none`.
- V7. Which entries of the main file are taken. An entry of `config.vars()` is left out when its key is `PERO_EXE_VAR` or begins with the six characters `PRUNE_`, and `reserved` holds exactly the keys that are left out, in the order of the keys. Every other entry is taken: `PRUNES` and `MY_PRUNE_X` are. With no entry in `config.vars()`, `pairs` are those of the daemon alone and `reserved` is empty.
- N1. `system_notify(commands)` returns a value whose `commands` are the entries whose `secrets` are empty, each equal to the entry, in their order, and whose `with_secrets` are the places of all other entries, counted from 0, in rising order. Nothing else of an entry is looked at: not its `run`, its `workdir` or its `timeout`.
- N2. For an empty list both members are empty. For every list the two members together account for every entry once.

### 6.3 The built-in definition in the store

`DIR` is `workflows/<space>/<workflow>` below the data root.

- E1. `ensure_built_in` calls `store.accepted_workflow(space, workflow)` once, first.
- E11. The check. When the answer of E1 is `Ok(None)`, the function calls `check` exactly once, with `yaml.as_bytes()`, before it calls anything that writes. A report passes when its `findings` are empty and its `layers` hold both `CheckLayer::File` and `CheckLayer::Environment`; a further layer does not matter.
- E12. Refused. When the report does not pass, the function calls nothing more of the store and returns `EnsureError::Refused` with the two names and the report as `check` returned it. Everything below the data root is as before the call; on a data root that holds nothing, nothing is below it afterwards, not even a folder. The message is `the built-in definition of the workflow <workflow> of the space <space> did not pass the preflight check and was not written`.
- E13. The check is not called when the answer of E1 is `Ok(Some(..))` or an error.
- E2. Missing and passed. When the answer of E1 is `Ok(None)` and the report passes, the function calls `store.accept_workflow` once, without a base version, with a `NewVersion` that has: `space` and `workflow` as given; `yaml` equal to the text; `accepted_at` equal to `now`; `accepted_by` equal to `Actor::Daemon`; `through` equal to `AcceptedThrough::BuiltIn`; no `source_root` and no `source_file`. When the store accepts, the answer is `Ok(Ensured::Created { accepted, damaged })` with the two members of the `Acceptance` of the store.
- E3. On a data root that never held the workflow, the record has the version 1 and the hash of the text, and `DIR/accepted.json` is a document with exactly the members `format`, `space`, `workflow`, `version`, `hash`, `accepted_at`, `accepted_by` (`{"kind": "daemon"}`) and `through` (`built_in`), as the example `AS` of 016. Afterwards `accepted_workflow` returns the text byte for byte, and the audit trail of the workflow has one record: at `now`, by the daemon, `workflow_accepted` with the version 1, the hash and `built_in`. Every file that the call created lies below `DIR`.
- E4. There. When the answer of E1 is `Ok(Some(copy))`, the function calls nothing else of the store and returns `Ok(Ensured::Kept { accepted, what })` with `accepted` equal to `copy.record`. `what` is `Current` when `copy.record.hash` equals `ContentHash::of(yaml.as_bytes())`; otherwise `EarlierBuiltIn` when `copy.record.through` is `BuiltIn`; otherwise `Changed`. Everything below the data root is as before the call: every name, every kind, every byte.
- E5. Unreadable. When the answer of E1 is an error, the function calls nothing else of the store and returns `EnsureError::Unreadable` with the two names and that error, in a box, as its source. Everything below the data root is as before the call. With `FileStore` that is: a record that is empty, cut short or no JSON (`Document`); a record of a newer format (`Document`); a record that names another space or workflow (`Misplaced`); a copy that is missing (`CopyMissing`); a copy with other bytes, UTF-8 or not (`CopyHash`: the store compares the hash first); and a read that the system refuses, as with a plain file at the place of the folder `workflows` (`Storage`).
- E6. Not accepted. When the call of E2 fails, the function returns `EnsureError::NotAccepted` with the two names and that error, in a box, as its source, and calls nothing else. With `FileStore` that is: a workflow that was removed and whose tombstone `DIR/removed.json` is of a newer format (`Document`; 111, DM6); and a plain file at the place of the folder `DIR/audit` (`Storage`). In both, everything below the data root is as before the call. What a store leaves behind when a later storage step fails is the store’s (111, AC8).
- E7. After a removal. When the workflow was removed at the version `n`, the check is called again, and when it passes the answer is `Created` and the record has the version `n + 1`, also when the text is the one that was removed (111, RM6); `damaged` is `None`. When the tombstone of the removed workflow is damaged (its file is no JSON), the answer is still `Created`, with the version that the store counts (111, DM4), and `damaged` is `Some` of the path of `DIR/removed.json`.
- E8. Nothing else is touched. The paused state and the last interval of the workflow, and every file of every other workflow and space, are as before the call, in every case (111, AC11).
- E9. The function does not read the text as a workflow: whether the text is one, and whether it fits the space, is the answer of `check`. With a check that passes, a text that is no workflow is written as it is. The function reads no clock, logs nothing and calls no method of the store but the two.
- E10. The caller is the one writer, and no other call of the store for this workflow runs between the read and the write: the daemon calls the function after it has bound its socket and before it accepts its first connection (section 7; 020, D14). A daemon that is started a second time by mistake fails at the bind and does not reach the call. The function does not guard against a second writer; the store has no “create only if absent” (111, AC2).

### 6.4 The crate

- C1. Every name of section 5 is exported from the crate root. The crate has no public module (230, L1).
- C2. The module `system` names `std::fs` nowhere, starts no process and uses no `cfg(target_os)`, no `unsafe`, no clock, no randomness and no `log` record, and prints nothing (230, L3 and L4 go on holding for the whole crate). It names nothing of `pero_preflight` and nothing of `pero_workflow`: the check is the function that it is given.
- C3. The manifest of the crate is unchanged: no new dependency and no new dev-dependency (section 9).
- C4. The crate documentation gains a section “The system space”: what the built-in workflow is; that the definition is written only when the workflow is missing and the check of the caller passes; which variables the step needs and who sets them; which variables of the main file and which default notifications the system space takes; and that the daemon calls the three functions at its start. The sentence “It removes nothing itself, renames nothing and creates nothing” stays true and gains the words that the built-in definition, too, is written by the store.

## 7. What the daemon does (300)

This section is a requirement on 300, not on this task. No case of this task holds it.

The order is that of 020, D14: the daemon binds its socket before it writes anything into the data root, and accepts its first connection only when its start is done.

Before the bind, reading only:

1. The path of its executable, read once with `std::env::current_exe()` as for the wrapper, as UTF-8 text, made absolute when it is relative. A path that is not UTF-8 is an error that is logged; step 2 is then skipped, and the system space gets no variables.
2. `pero_ops::system_vars(&config, &executable)`. For every key of `reserved`: one log line at the level warn, which says that this variable of the main file is not given to the system space, where the name belongs to the daemon. On an error: one line at the level error with the error, and the system space gets no variables, not those of the main file either.
3. `pero_ops::system_notify(config.notify_failed())` and `pero_ops::system_notify(config.notify_recovered())`. For every place of `with_secrets`: one log line at the level warn, with the list, the place and the names of the secrets, which says that the command is not used in the system space, which has no secrets, so that a failed run of a system workflow is not reported by it.
4. The spaces: `Spaces::load(&config)`, with the system space added: the `pairs` of step 2 as its variables and the `commands` of step 3 as its two lists (section 8). The secret provider and the access map are built from these spaces, so both know the system space: the provider with no secret of it (R8), the access map with no grant for it (133, note for 300).

After the bind, and before the first connection is accepted:

5. The data root and the store, as 300 does for every part (113, design review 2: the daemon makes its data root or checks that it owns it, with a mode mask that leaves its folders writable by the owner alone; the marker of 118).
6. The names of the secrets of the system space, `names`, with `SecretProvider::names`. Then the call, where `system` is the name of the system space, `prune` is `PRUNE_WORKFLOW_NAME` as a `WorkflowName`, and `space` is the system space of step 4:

   ```rust
   let check = |bytes: &[u8]| {
       let environment =
           pero_preflight::CheckEnvironment::of(&config, space, names.as_ref(), None);
       pero_preflight::check_file(bytes, &environment).report
   };
   pero_ops::ensure_built_in(
       &store, &system, &prune, pero_ops::PRUNE_WORKFLOW_YAML, clock.now(), check,
   )
   .await
   ```

   The check runs in place. It is called only when the workflow is missing, at a moment at which the daemon serves nobody, and it asks the file system about the apps root and about the working directory and the program of each default command: it is of the size of the reads of the configuration that the start makes in place before it. The sentence of `pero-preflight` that a caller on the runtime puts a check on a blocking thread is written for the daemon that serves.
7. One log line for the answer:
   - `Created`: level info, with the version. When `damaged` is `Some`: one more line at the level warn, with the path.
   - `Kept` with `Current` or `Changed`: level debug.
   - `Kept` with `EarlierBuiltIn`: level info, saying that `system/prune` is the built-in definition of another version of Pero and is kept, and that deleting the workflow and restarting the daemon takes the definition of this binary.
   - `Refused`: level error, with every finding of the report, or with the layers of the report when it has no finding, saying that the cleanup workflow was not written and that no cleanup runs until the cause is removed and the daemon is started again.
   - `Unreadable` and `NotAccepted`: level error, with the chain of sources, saying that no cleanup runs until an administrator deletes the workflow and restarts the daemon, or applies a version.

None of this refuses the start (D15). The start then goes on as for every space: the scheduler reads the workflows of the system space from the store.

A note for 300, and no statement of this task: a refused definition shows in two places only, the log line of step 7 at every start and the system space without a workflow. The refusal at the start is the same gate as the one on reload, for which the concept says that the daemon sends the default failed notification of the space (“Preflight check”; “Notifications”). Once the engine offers a notification without a run (202, which 222 needs for the same purpose), 300 could send the default failed notification of the system space, the `commands` of step 3 for `failed`, when the answer is `Refused`. It helps only where a command without a secret is configured, and it is no use where that command is itself the finding. Nothing of this task depends on it.

`ensure_built_in` runs at the start only, not at a reload. If the daemon ever builds its `Spaces` again after the start, which no task does today, it adds the system space again in the same way: with `system_vars` for the configuration that it builds from and the path of the executable that it read at its start, and with `system_notify` of the two lists of that configuration.

What an administrator does afterwards needs nothing from this task: `pero apply` to the space `system` goes through `TargetSpace::of(&config, space)` like any other (the note of 221, “build the `TargetSpace` by hand”, is no longer needed once section 8 is built); a delete removes the workflow with its paused state, and the next start writes the definition again, not paused (A6).

Cases that only a daemon can hold, owed by 300, each under a daemon of a `pero_acceptance::Sandbox` (233: a step of a test runs `pero prune` only there):

- After the first start, `system/prune` exists with the version 1 and `through` = `built_in`; after a second start nothing below `workflows/system` has changed.
- A daemon whose apps root does not exist has no `system/prune` after its start, and nothing is below `workflows/system`; when the folder is made and the daemon is started again, the workflow is there with the version 1. This is the case that holds the wiring of the gate, and 300 does not drop it as one example among others: `ensure_built_in` takes any function as its check (D19), and the cases of this task pass checks of their own, so only a case under a daemon shows that the daemon passes the real check of step 6. A second case of the same form, with a default command without a secret whose program is not found and no `system/prune` after the start, would hold the third configuration of section 3; whether 300 adds it is left to its design.
- A daemon whose main file has a default notification that names a secret and one that names none, and `[vars]` with a key that begins with `PRUNE_`: `system/prune` is written; the variables of the system space hold the other keys of the main file and not that one; `workflow_check` of the text of section 4 against the space `system` has no finding and lists the command without a secret and not the other.
- A caller that is no administrator and no owner does not see the space; an administrator does.
- A run of `system/prune` that an administrator starts ends `success`, its step log is the report of the cleanup for the data root of the sandbox, and the run itself is still there afterwards: a cleanup does not remove its own run, which has a marker while its step works (230, test cases, the row of ON1 to ON8, hands that to 231; W9 holds the marker with a program of the test, and this case holds it with the real cleanup).
- Once the engine runs notifications: a run of `system/prune` that fails starts the default command that names no secret, once.
- A daemon whose data root belongs to another user cannot be staged without a second user; the refusal itself is held by 113 and 230.

A step never gets `PERO_TEST_CLOCK`, so the cleanup of such a case runs at the real time: the case chooses rules and run ids that do not depend on it, for example a size rule.

## 8. The system space as a `Space` (the task `142-config-system-space`)

This section is the input of the task `142-config-system-space` (section 13). Its designer chooses the signature; these are the values. The task holds no rule of its own about what the system space is given: which variables and which notification commands, is decided and tested here (sections 5.2 and 5.3), and the daemon passes the results on.

- R1. The daemon can add the system space to a loaded `Spaces`, with three values that it passes: its variables, as pairs of a key and a value, and its two lists of default notification commands, for `failed` and for `recovered`. `Spaces::load` stays as it is, so the frozen tests of 131 hold. A key that is no `VarName`, a key that comes twice and a value with a control character are refused with a typed error (V2 and V4 say that the pairs of `system_vars` pass).
- R2. Afterwards `get` returns it for the name `pero_config::SYSTEM_SPACE`, and `all` holds it in the order of the names.
- R3. `managed_by()` is `Api`. `file()`, `folder()`, `parent()` and `secrets_file()` are `None`. `access()` is empty. The space never gets a space file (131, S4; 133, S11).
- R4. `vars()` holds exactly the pairs that the daemon passed, and nothing of the configuration besides: the `[vars]` of the main file are already among the pairs, without the names that belong to the daemon (D12, V7).
- R5. `apps_roots()` holds `Config::apps_root()` alone. `timezone()` is the value of the daemon. `pools()` holds the pools of the daemon.
- R6. `schedules_on()` is `true`, whatever the setting `schedules_on` of the daemon is. Assumption A2, for the person.
- R7. `notify_failed()` and `notify_recovered()` are exactly the two lists that the daemon passed, and nothing of the configuration besides (D18, N1).
- R8. The system space has no secrets. An `EnvFileSecrets` built from these `Spaces` knows the space: `names` answers with an empty set, and `fetch` with a name answers `NotDefined`. Assumption A3.

With R1 to R8 the engine, the scheduler, the API, the preflight check and the access map need no change and no special case.

## 9. Files and dependencies

The task owns `pero-ops` and may touch:

- `crates/pero-ops/src/lib.rs`: the module, the exports and the crate documentation.
- `crates/pero-ops/src/system.rs` and files below `crates/pero-ops/src/system/`: the code, its unit tests, and `prune.yaml`.
- `tasks/231-ops-system-space/`.

The acceptance test author adds one target, `tests/acceptance/tests/ops_system_space/`, and changes no existing file below `tests/acceptance/`.

No new dependency. `pero-ops` already depends on `pero-config`, `pero-contracts`, `pero-state` and `thiserror`, and has `tempfile` and `tokio` for its tests. The report of the check, `CheckReport`, the command type `Hook` and `VarName` are types of `pero-contracts`. `pero-workflow` and `pero-preflight` are not added, not even for tests: the two layers are held in the acceptance target, which has both (W2 to W5, W10, W11), and the check that the daemon runs is passed in (D19). `Cargo.toml` of the crate does not change (C3).

## 10. Lightness

- At every start: `system_vars` copies the variables of the main file and at most five short texts; `system_notify` copies the default commands, twice; and one `accepted_workflow`, which is two reads of small files (the record, and the copy of 566 bytes) and two SHA-256 over a text of that size. Nothing is kept in memory afterwards. The check is not called.
- At a start at which the workflow is missing (the first one, after a delete, after a refusal): the check of the caller, which for the built-in definition is one parse of 566 bytes and a few questions to the file system, about the apps root and about each default command that is taken; and, when it passes, one `accept_workflow`, which creates three folders and three small files.
- The binary grows by the 566 bytes of the text.
- In the prototype the seven tests, with every call of section 5, the real check and the reads that compare the whole tree, took 0.02 seconds together in an unoptimized build.

## 11. Test rules

- T1. Every file of a test lies in a temporary folder that the test made. No test names a real data root, a home folder or a path of the repository.
- T2. A test starts a process in two ways only. The cases of W6 to W9 start `pero wrapper` through `pero_acceptance::launcher` of a `Sandbox`, as the target `engine_core_real` does. The cases of V6 start `pero prune` through `pero_acceptance::PruneSandbox`, with `--step` behind, and look at the result with `unchanged()`. No test builds a `Command`.
- T3. No file of the target holds the texts `pero_exe`, `get_program`, `get_envs` or `current_exe` (the search of 027 for the freeze check, which tells upper case from lower case). The parameter of `system_vars` is named `executable` for that reason.
- T4. The program of W6 to W9 is a shell script that the test writes below the temporary folder of its sandbox and makes executable. It is never the `pero` binary, and no case of this task runs the real cleanup as a step: that is allowed only under a daemon of a `Sandbox` (233) and is owed by 300 (section 7).
- T5. The cases of W6 to W9 run the text `PRUNE_WORKFLOW_YAML` itself, accepted with `ensure_built_in` in a space of the test that has a space file with the `pairs` of `system_vars` as its `[vars]`. The space is not named `system`: `Spaces::load` holds no such space until section 8 is built.
- T6. No test waits for real time: the engine has a `ManualClock`, which stands still, and the wrapper reads the clock file of the sandbox. The wrapper enforces the limit of a step, so the case of W9 moves the clock file alone: by 3 hours, and then on by `pero_wrapper::GROUP_POLL` at every poll, as case 72 of 200 does.
- T7. Nobody runs `rm`. Before the first whole check on a tree, `cargo test -p pero-acceptance --test ops_wire_prune case_67` runs alone. Nobody starts a `pero` binary by hand with the word `prune`.

## 12. Notes for other tasks

- **300 (assembly).** Section 7, whole. One more dependency: `142-config-system-space`. The frozen tests of 020 compare the tree of the data root before and after an action, so the files below `workflows/system` that a start now creates do not disturb them; 020 also asks that a daemon without a run writes nothing by itself while the test clock stands still, and this design writes only during the start. The sandbox of those tests must have its apps root, or the start logs the refusal of D8 at the level error.
- **`142-config-system-space` (`pero-config`).** Section 8, whole. Its design starts when this design is approved; it does not wait for the merge of 231, because its values are pairs and lists that a test writes by hand.
- **210 to 212 (scheduler).** `system/prune` is a workflow like any other of an API-managed space: its zone is `Space::timezone()` of the system space, its schedule default is `schedules_on()` (R6), and the first time it is due after its acceptance is the rule of the scheduler for every new workflow (221, note for 210). Nothing special.
- **The engine tasks (201 and later).** Nothing to do for the step: the variables of a space already reach it, and the run context records them. The task that runs notifications takes the default commands of the system space from `Space::notify_failed()` and `Space::notify_recovered()` as for every space; they name no secret there (R7), so their `fetch` has no name (132, D20).
- **232 (`pero install`).** Create the apps root (134, design review 1; D13): without it the cleanup workflow is not written (D8). The service must start the daemon through a path that stays valid for steps: the value of `PERO_EXE` is what `current_exe()` gives at the start. Nothing else is new: the notes of 230 and 113 for 232 stand (the owner and the modes of the data root, no data root that is the home folder of the daemon’s user).
- **027 (the guard of the harness).** This task needs no method of `Sandbox` and no path of the binary in a test: the step of a test gets its program as a variable of a space, and under a daemon the daemon itself sets it. `Sandbox::command_with_pero_on_path` is not needed by 231.
- **235 (`pero prune` and the marker of the data root).** The three cases of V6 use a data root that the test made as an empty folder. When the cleanup begins to ask for the marker, they need it as the cases of 233 do; that change goes through specification review with the others.
- **A later version of Pero.** From this task on, the names `PERO_EXE`, `PRUNE_DATA_ROOT` and the three rules, and the words `prune --step`, are read by definitions that older binaries wrote and that D5 keeps. A binary that changes them breaks the cleanup of every installation that keeps an older definition, so it keeps them or replaces the definition knowingly.

## 13. For the board

No split of this task: about 200 lines of product code, one YAML file, unit tests, and one acceptance target with 41 cases.

One new task, in another crate. The row exists on the board under this id:

| Id | Part | Crate | Scope | Depends on |
| --- | --- | --- | --- | --- |
| `142-config-system-space` | Config and spaces | `pero-config` | The built-in system space as a `Space` of `Spaces`: a way for the daemon to add it after `Spaces::load`, with the variables and the two lists of notification commands that the daemon passes, and the values R1 to R8 of `tasks/231-ops-system-space/spec.md`, section 8 | 131, 133 (merged). It waits for the approved design of 231, and not for its merge |

And one change of a row: 300 also depends on `142-config-system-space`, and gets section 7 of this specification. 232, 210 and the engine tasks keep their rows.

## 14. Assumptions

The same list is in `docs/open-questions.md` under `## 231-ops-system-space`, with the choices. For the person: A2, A3, A4, A8 and the question A9. For information: A1, A5, A6, A7.

- A1. The system space is an ordinary API-managed `Space` of `Spaces` with the values of the daemon; no part has a special case for it.
- A2. Schedules are on in the system space, whatever `schedules_on` of the daemon says.
- A3. The system space has no space file and no secrets. Its variables are the pairs of the daemon and the `[vars]` of the main file without the key `PERO_EXE` and the keys that begin with `PRUNE_`. Its default notifications are the commands of the main file that name no secret. Among them, a command whose `workdir` starts with `./` is taken and can never pass for the built-in workflow, which has no source: a daemon that configures one has no cleanup workflow until the command is changed (section 3, the third configuration).
- A4. A version that is there is kept whatever it is, so an upgrade of the binary never replaces the definition, also one that nobody changed.
- A5. A version that cannot be read is not replaced; the daemon logs an error, and no cleanup runs until an administrator acts.
- A6. A deleted `system/prune` comes back at the next start, not paused. The lasting way to turn the cleanup off is to pause it, or to set no rule.
- A7. Every day at 04:30 in the time zone of the daemon; a timeout of 3 hours; no retry; `safe_to_restart: true`; one run at a time; no notification of its own.
- A8. The step runs in the apps root, which has to exist and which the daemon does not create. Where it does not exist, the cleanup workflow is not written.
- A9. A question for the person, and no assumption of the design: whether the daemon should write the built-in definition also where the preflight check finds something. The design does not (D8), and nothing in it depends on the answer. What would change with a yes is written in `docs/open-questions.md`.
- A10. Nothing of the system space refuses the start of the daemon.
- A11. The step finds the binary through the variable `PERO_EXE` of the system space, which holds what `current_exe()` gave at the start of the daemon.
- A12. `ensure_built_in` takes the names, the text and the check from its caller.
- A13. What was run and what was not: section 15.

## 15. What was run

Three prototypes, each in a scratch copy of the worktree with its own build folder, on macOS. The second is that of iteration 2 and holds the interface of section 5 as it is written here. Its seven tests passed, and `cargo clippy -p pero-ops --lib -- -D warnings` passed on its library with the lints of the workspace. It showed:

- W1: 566 bytes and the hash of section 4, which `shasum -a 256` of `tasks/231-ops-system-space/prune.yaml` confirms. W2 with the new hour. W3 with a `path` that names nothing. W5: the finding is `the working directory of a command that names none is not found: nothing is at …`, at the step `prune`.
- W10 and W11: with a default command that names no secret and whose program is found, no finding and the three commands `prune`, `notify_failed.0` and `notify_recovered.0`, each in the apps root; with a command that names `CHAT_TOKEN`, the one finding `the secret CHAT_TOKEN is not defined in the space system`; with a program that is not found, `run starts with the program "tell", which is in no folder of the PATH that the configuration gives to steps`.
- V2 to V5 and V7, with a main file whose `[vars]` hold `REGION`, `BUCKET`, `PRUNES`, `PERO_EXE`, `PRUNE_DATA_ROOT`, `PRUNE_KEEP_RUNS` and `PRUNE_EXTRA`: the pairs and their order, the four reserved keys, and `from_step` of the prefixed pairs equal to `from_config`, with and without rules. N1 and N2, also with the lists of a loaded main file.
- E1 to E8 and E11 to E13 against `FileStore`: the check called once when the workflow is missing and not at all when a version is there or cannot be read; a refusal that leaves nothing below an empty data root; a report without a finding and without one of the two layers refused; the real check with no apps root refused, and accepted at the next call once the folder exists; the real check without the variables refused with two findings; a store that does not accept after a check that passed.
- E9: the text `not a workflow` is refused by the real check with the layer `file` alone, and written as it is with a check that passes.
- The linter refused the first form of `EnsureError`, with the two sources unboxed (136 bytes); with the boxes of section 5.4 it passes.

A third prototype, of iteration 3, in a scratch copy with the library of the second: a target `ops_system_space` with the cases 25 to 31 and 60 as `test-cases.md` writes them. The `pero` binary of the scratch copy was built for it. It was started as `pero wrapper` by the launcher of the harness, and as `pero prune --step` only through `PruneSandbox`, never by hand. Its nine tests passed on macOS. It showed:

- W6 to W8, the cases 25 to 28: the program is started with the two arguments `prune` and `--step`, also from a folder named `a b$c`. The environment of the step holds `PATH`, the six values of the run, the three variables `PERO_VAR_PERO_EXE`, `PERO_VAR_PRUNE_DATA_ROOT` and `PERO_VAR_PRUNE_KEEP_RUNS`, and what `sh` adds (`PWD`, `SHLVL`, `_`); it holds no `HOME`, no `PERO_CONFIG`, no `PERO_TEST_CLOCK` and no `PERO_DAEMON_` name. The working directory is the apps root. A program that ends with 1 gives a failed step with one attempt and the exit code 1. In a space without the variables the real check of `CheckEnvironment::of` answers with the two findings `the space ops has no variable PERO_EXE` and `the space ops has no variable PRUNE_DATA_ROOT`, and a run of the definition that was written past the check ends `failed` with the exit code 127 and the program not started.
- W9, case 29: the marker of the run is there while the program works; with the clock file at 3 hours after the start the attempt ends with the reason `timeout`, and the marker is gone.
- V6, the cases 30, 31 and 60: the exit code 0, an empty standard error, the line `cleanup of <data root> at 2027-03-20T03:00:00.000Z`, the `rules:` line of each case, nothing changed below the temporary folder of the sandbox, and one start. With the value of iteration 2 for `BUCKET`, `s3://b`, the sandbox refused the call of case 60 before any start, with `text: the value "s3://b" of the variable "PERO_VAR_BUCKET" is neither a plain word nor a path of the sandbox`, as design review 2 found by reading.

Not run: nothing ran on Linux, so the shell of the cases 25 to 29 was the `sh` of macOS alone; their statements about it are weak on purpose (an exit code that is not 0 in case 28). No daemon was started. Sections 7 and 8 are requirements on other tasks and were not prototyped: no `Space` named `system` exists yet.
