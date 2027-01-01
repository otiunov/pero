# 231-ops-system-space: the built-in system space with the embedded prune workflow

Design iteration 1. Crate: `pero-ops` (part “Operations” of the build plan).

The row of the board: “The built-in system space with the embedded prune workflow, created at first start and never overwritten.” It depends on 230 (`pero prune`, merged), 131 (spaces, merged) and 027 (a guard of the acceptance harness, in design; it binds only step 2a of this task).

## 1. Scope

In scope, all of it in `pero-ops`:

- The definition of the built-in cleanup workflow as bytes, embedded in the binary (section 4).
- `system_vars`: the variables that the daemon gives the system space, so that the step of that workflow finds the binary, the data root and the retention rules (section 5.2).
- `ensure_built_in`: the one call with which the daemon makes the definition the accepted version of `system/prune` when that workflow is missing, and never otherwise (section 5.3).
- What the system space is in terms of the merged parts, as decisions (section 3) and as requirements on the two tasks that finish it: a small task of `pero-config` (section 8) and the assembly, 300 (section 7).

Out of scope:

- `pero install` (232).
- The `Space` value of the system space. `pero_config::Spaces` never holds the name `system` today and a `Space` cannot be built outside `pero-config` (131, D11). That is a task of `pero-config`, proposed in section 13. This task does not wait for it.
- The calls at the start of the daemon, its log lines, the access map and the run of the workflow by the real scheduler and the real engine under a daemon: 300 and the engine and scheduler tasks. Section 7 says exactly what 300 does.
- Any change of `pero prune` (230, 233, 235), of the state store, of the contracts and of the acceptance harness. No harness file changes: there is no `frozen-change.diff`.
- Everything of the second and third waves. The Parquet archive before deletion, which the concept places in the second wave, is not prepared.

## 2. What is merged and what this design rests on

- `pero prune --step` (230, 233) reads the data root and the rules from the variables `PERO_VAR_PRUNE_DATA_ROOT`, `PERO_VAR_PRUNE_KEEP_LOGS`, `PERO_VAR_PRUNE_KEEP_RUNS` and `PERO_VAR_PRUNE_MAX_SIZE_MB`, strictly: a missing data root, an empty value and any other name that begins with `PERO_VAR_PRUNE_` fail the cleanup before anything is touched. It loads no configuration and must not carry `--config`. `pero_ops::step_vars(&Config)` gives the pairs.
- The engine (200) gives a step every variable of its space as `PERO_VAR_<KEY>`, a `PATH` that is the setting `path`, and nothing of the environment of the daemon. It looks the space up in `pero_config::Spaces`. A step without `workdir` runs in the first apps root of its space that exists (134, `resolve_workdir`).
- The state store (111) keeps an accepted workflow as `workflows/<space>/<workflow>/accepted.json` and `v<n>.yaml` in the data root, writes through a temporary file and a rename, and counts versions across a removal. `AcceptedThrough::BuiltIn` and `Actor::Daemon` exist for this task (016).
- The access map (140, 133) treats a space without grants as a space of the administrators and of the owners of the daemon.
- The preflight check (220) does not look up the program of a command whose first word is `exec` followed by a quoted variable.

## 3. Decisions

| # | Decision | Follows from |
| --- | --- | --- |
| D1 | **The system space is an ordinary API-managed space named `system`**, and no part treats it specially. It is one more `Space` of `Spaces`, with `managed_by` = `api`, built by `pero-config` from the values of the daemon (section 8). Its workflow files are the accepted copies of the state store, below the data root, and nowhere else. The scheduler finds `system/prune` through `WorkflowStore::workflow_names`, as it finds every workflow of an API-managed space. Assumption A1. | Concept, “Cleanup and retention” (“A built-in, API-managed space named system”); `CLAUDE.md`, design rules (“such a space keeps its workflow files in the data root”, “The daemon writes only into the data root”); 016, note for 231; 131, D11 |
| D2 | **A user cannot take the name.** Nothing to build: 131 refuses a space file `system.toml`, ignores a folder `system` of the spaces root and refuses `system` as a parent. | 131, D11, S4 |
| D3 | **Who sees and changes it: the administrators and the owners of the daemon, with every command; nobody else, who is answered `not_found`.** The space enters the access map with no grants (300). It shows in `daemon_status` and in the dashboard for exactly these callers. An administrator may start, pause, resume, apply, delete and rerun there as in any API-managed space. | Concept, “Cleanup and retention” (“Only an administrator can see and change the system space. It appears in the dashboard like any other space”); 140, D17; 133, D9; 016, B37 |
| D4 | **“Created at first start” is one rule for every start: the definition is written when the workflow is missing.** Missing means that the store answers `None` for `system/prune`: on a new data root, and after an administrator deleted the workflow. There is no “first start” flag. | Concept (“The daemon writes its embedded definition only when the workflow is missing”); 221, note for 231 |
| D5 | **“Never overwritten”: when the store holds an accepted version of `system/prune`, whatever its text, the call writes nothing**: not a byte below the data root. That holds for a version that an administrator applied, and also for a built-in definition of an earlier binary that nobody changed: an upgrade of the binary does not replace it. The call tells the daemon which of the three it found, and the daemon logs it. Assumption A4, for the person. | Concept (“only when the workflow is missing and never overwrites a changed one”) |
| D6 | **What cannot be read is not replaced.** A damaged record, a record of a newer format, a copy that is missing or does not fit its record: the call writes nothing and returns an error that the daemon logs. The way back is an administrator’s: delete the workflow and restart the daemon, or apply a version. A version that can be read is kept whatever its text is: the call does not read it as a workflow, and a text that this binary no longer takes as a workflow is the scheduler’s and the engine’s to report, as for every accepted workflow. Assumption A5, for the person. | Concept (“never overwrites a changed one”: a file that cannot be read is not known to be unchanged); 111, DM6; 221, D13 |
| D7 | **The definition is accepted with one store call**, with `Actor::Daemon`, `AcceptedThrough::BuiltIn`, no source root and no source file. Its version is the one the store gives: 1 on a new data root, and the next number after a removal. The store writes through a temporary file and a rename. | 221, note for 231; 016, example `AS`; 111, AC6, RM6; `CLAUDE.md` (“Writes go through a temporary file and a rename”) |
| D8 | **No check at the write.** The definition is constant bytes, and the tests of every build prove that it passes layer 1 and, in the environment that the daemon gives the system space, layer 2 (W2, W3). The write does not run the preflight check again. What layer 2 would find on one installation, an apps root that does not exist, shows at the run, as for any workflow whose environment changed after it was accepted. Assumption A9, for the person. | `CLAUDE.md`, design rules (“A workflow version that fails the preflight check is never accepted”); concept, build plan (Operations depends on config and the state store, not on preflight) |
| D9 | **The schedule: every day at 02:30 in the time zone of the system space**, which is the time zone of the daemon, UTC by default. One run at a time, and a run that is due while one works is skipped. | Concept (“Once a day”); 016, example summary (`30 2 * * *`); 230, A10 (“which 231 must keep”). Assumption A7 |
| D10 | **The step: one command, `exec "$PERO_VAR_PERO_EXE" prune --step`**, with a timeout of 3 hours, one attempt, and `safe_to_restart: true`. No working directory, no secret, no pool, no hook, no `notify` block. | Concept (“runs the pero prune command from the same binary”); 230, notes for 231; 233 (no `--config`). Assumption A7 |
| D11 | **The step finds the binary through a variable of the system space, `PERO_EXE`**, whose value is the path of the executable of the daemon, read once at start. The path is not written into the YAML, so a binary installed at another path is found after the next start. The `PATH` of steps is not used. The value is no secret: it shows in the run context and in the variables of the space, to administrators. | `CLAUDE.md` (“One binary and the wrapper”, “Values reach a step as environment variables with the `PERO_` prefix”, “No templates, expressions or functions in YAML”); 230, note (“the `PATH` of steps need not hold `pero`”). Assumption A11 |
| D12 | **The data root and the rules reach the step as the variables of 230**, `PRUNE_DATA_ROOT` and the three rules, as `step_vars` gives them. `system_vars` puts `PERO_EXE` in front of them, and the daemon gives the system space exactly these pairs as its variables: the `[vars]` of the main file do not reach the system space. | 130, design review 1, point 6; 230, D5, D6 and note for 231. Assumption A3 |
| D13 | **The working directory is the apps root.** The step names none, so it runs in the first apps root of the system space that exists, which is the main apps root. The daemon does not create it (it writes only into the data root); `pero install` does (232). Without an apps root the run fails before the command starts, and the failure is loud (D14). Assumption A8, for the person. | `CLAUDE.md` (“in a working directory relative to the apps root”); 134, design review 1, finding 6 (“give the step a working directory that exists, or rely on 232”) |
| D14 | **A refused cleanup fails the run.** `pero prune --step` ends with the code 1 for every refusal and every failure (230, D16): the attempt fails, there is no second attempt, the run ends `failed`, and the notification of the space fires on the change of state. The next night tries again. That covers `PruneError::NotOwner` (113, design review 2). | 230, D16, A4; concept, “Notifications” |
| D15 | **Nothing of the system space refuses the start of the daemon.** Both functions return typed errors; the daemon logs them at the level error and goes on. A daemon that cannot clean must still run the workflows. Assumption A10. | Concept, “Reliability”; the simplest rule |
| D16 | **The daemon passes the names.** `ensure_built_in` takes the space, the workflow and the text, and so has no failure that cannot happen: a name is built from text with a fallible function, and the code rules allow no `expect`. The same signature lets a test run the function in any space. | `CLAUDE.md`, code rules |
| D17 | **The crate still logs nothing and reads no clock.** The functions return what they found; the daemon logs. The time is an argument. | 230, L4; `CLAUDE.md` (“A function that only needs the current time takes a `Timestamp` argument”) |

## 4. The definition

The bytes are those of `tasks/231-ops-system-space/prune.yaml`: 566 bytes, 19 lines, ASCII, line feeds only, one line feed at the end. The developer copies that file to `crates/pero-ops/src/system/prune.yaml`. `ContentHash::of` of the bytes is

```
sha256:94ef84fee4e500fc4b5f48bb0680f1e412b347f9fea5a63dc0615f2a24015b27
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
  cron: "30 2 * * *"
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

- `vars`: the two variables without which the command cannot work. Layer 2 then refuses the definition in a space that lacks one (W4), which is what an administrator sees who applies a changed version somewhere else. The three rules are not listed: a rule that is not set has no variable.
- `schedule`: no `timezone`, so the zone of the space counts; no `enabled`, so the default of the space counts (section 8, R6).
- `concurrency`: the two values are the defaults of the contract. They are written out because 230 relies on them (A10 there) and an administrator who edits the file should see them.
- `exec`: the shell is replaced by the command, so the wrapper stops the cleanup itself and no shell stands between them. The quotes take the path as it is, with a space or a `$` in it.
- `timeout: 3h`: the concept requires a timeout. The slowest cleanup that 230 measured or derived is the first one after a rule was set on a long history: about 1.5 ms for a run folder, so about 13 minutes for 500 000 runs, and about 4 minutes of listing for 525 000 kept runs (230, section 10 and A13). Three hours is that with a factor of ten for a slow disk. A cleanup that is stopped is harmless: it leaves at most one renamed folder, which the next cleanup sweeps (230, D25).
- No `retries`: the causes of a failed cleanup do not pass in a minute (a wrong owner, a size rule that cannot be met, a refused variable), and the next night is the retry.
- `safe_to_restart: true`: a cleanup that is started twice removes nothing that one alone would keep (230, A10). Without it a cleanup that was lost with a restart would leave its run at “needs attention”, and with one run at a time every later night would be skipped until a person came.
- No `notify`: the default of the space applies, which is the notification of the daemon (section 8, R7), so a failed cleanup tells a person once and a recovered one once.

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
/// The variables that the daemon gives the system space: the key of each, without
/// `PERO_VAR_`, and its value. First `PERO_EXE_VAR` with `executable`, then the pairs of
/// `step_vars(config)` in their order.
pub fn system_vars(
    config: &pero_config::Config,
    executable: &str,
) -> Result<Vec<(&'static str, String)>, SystemVarsError>;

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

### 5.3 The built-in definition in the store

```rust
/// Makes `yaml` the accepted version of the workflow when the workflow is missing, and
/// writes nothing when a version is there. For the daemon alone, before it serves.
pub async fn ensure_built_in<S: pero_state::WorkflowStore>(
    store: &S,
    space: &pero_contracts::SpaceName,
    workflow: &pero_contracts::WorkflowName,
    yaml: &str,
    now: pero_contracts::Timestamp,
) -> Result<Ensured, EnsureError>;

/// What `ensure_built_in` did or found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ensured {
    /// The workflow was missing, and the text is now its accepted version.
    Created {
        /// The record that the store wrote.
        accepted: pero_contracts::state::AcceptedWorkflow,
        /// `Acceptance::damaged` of the store: the path of a damaged tombstone that the
        /// version count was taken around, and `None` otherwise.
        damaged: Option<String>,
    },
    /// A version is there. Nothing was written.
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
    /// What is there cannot be read. Nothing was written.
    #[error(
        "the workflow {workflow} of the space {space} cannot be read, and the built-in definition was not written over it"
    )]
    Unreadable {
        space: pero_contracts::SpaceName,
        workflow: pero_contracts::WorkflowName,
        #[source]
        source: pero_state::ReadWorkflowError,
    },
    /// The workflow was missing and the store did not accept the text.
    #[error("the built-in definition of the workflow {workflow} of the space {space} was not accepted")]
    NotAccepted {
        space: pero_contracts::SpaceName,
        workflow: pero_contracts::WorkflowName,
        #[source]
        source: pero_state::ChangeWorkflowError,
    },
}
```

No exit code, no command and no file format of its own: the files are those of the state store.

## 6. Behaviour

### 6.1 The definition

- W1. `PRUNE_WORKFLOW_YAML` is byte for byte the text of section 4: 566 bytes, ASCII, no carriage return, exactly one line feed at its end, and `ContentHash::of(PRUNE_WORKFLOW_YAML.as_bytes())` is the hash of section 4. `PRUNE_WORKFLOW_NAME` is `prune` and is a `WorkflowName`.
- W2. Layer 1. `pero_workflow::check_bytes(PRUNE_WORKFLOW_YAML.as_bytes())` has `result` equal to `Ok` and `hash` equal to the hash of section 4. The workflow has: `format` 1; `name` `prune`; `description` `Deletes old runs and logs`; `vars` `PERO_EXE` and `PRUNE_DATA_ROOT`, in this order; no parameter; a schedule with `cron` `30 2 * * *`, no `timezone` and no `enabled`; `concurrency` with `max_runs` 1 and `on_overlap` `skip`; no `defaults`; no hook; no `notify`; and exactly one step, with `id` `prune`, `run` equal to `exec "$PERO_VAR_PERO_EXE" prune --step`, `timeout` 3 hours, `safe_to_restart` `true`, and no `needs`, `workdir`, `retries`, `grace`, `secrets`, `pool`, `probe` or `check`.
- W3. Layer 2, in its space. `pero_preflight::check_file(PRUNE_WORKFLOW_YAML.as_bytes(), &environment)` has no finding, the layers `file` and `environment`, and one command, the step `prune`, whose working directory is the apps root, when the environment has: the variables `PERO_EXE` and `PRUNE_DATA_ROOT`, with or without others; one apps root that is an existing folder; no pool, no secret, no default notification and no source root. That holds for every `path`, also one that names no folder and no program: the command names no program that is looked up.
- W4. Layer 2, a missing variable. In the environment of W3 without `PERO_EXE` the report has exactly one finding, of the layer `environment`, for no step, whose message names `PERO_EXE`. The same for `PRUNE_DATA_ROOT`. Without both it has two.
- W5. Layer 2, no apps root. In the environment of W3 with an apps root at which nothing is, the report has exactly one finding, of the layer `environment`, for the step `prune`.
- W6. The command. Run by the engine through a real wrapper in a space that has the variable `PERO_EXE`, the step starts the program whose path is the value of that variable, taken as it is written, also with a space and a `$` in it, with exactly the two arguments `prune` and `--step`. The name that the command reads is `STEP_VAR_PREFIX` followed by `PERO_EXE_VAR`.
- W7. What the step is given. In that run the program finds in its environment `PERO_VAR_` followed by the key of every variable of the space, with its value; no name that begins with `PERO_VAR_PRUNE_` other than the four of 230; and no `HOME`, no `PERO_CONFIG`, no `PERO_TEST_CLOCK` and no name that begins with `PERO_DAEMON_`. Its working directory is the apps root.
- W8. The end. When the program ends with the code 0, the run ends `success`. When it ends with the code 1, the step has had one attempt, with the exit code 1, and the run ends `failed`. In a space that has no variable `PERO_EXE`, the step has one attempt that ends with a code that is not 0, and the run ends `failed`: the engine starts a run whatever the `vars` of its workflow name (200), and the shell finds no program.
- W9. The limit. While the program works, the run is among the runs of the store that have a marker. When the program has not ended 3 hours after its start, the step is stopped and the run ends `failed`; afterwards the run has no marker.

W6 to W9 are statements about the definition: the engine and the wrapper do the work (200 and the tasks of the wrapper), and the cases run the text of section 4 through them with a program of the test in the place of the binary (T4).

### 6.2 The variables

- V1. `PERO_EXE_VAR` is `PERO_EXE`. It is a `VarName`, and it does not begin with `PRUNE_`.
- V2. `system_vars(config, executable)` returns, when it does not refuse: first the pair `(PERO_EXE_VAR, executable)`, the text unchanged, then the pairs of `step_vars(config)` in their order. Every key comes once.
- V3. It refuses `executable`, in this order: the empty text (`Empty`); a text in which `char::is_control` is true for a character (`ControlCharacter`, with the text); a text that does not start with `/` (`NotAbsolute`, with the text). Nothing else is looked at: the function asks nothing of the file system, and a `..` part, a space, a `$`, a quote and a `*` are taken as they are written.
- V4. Every key of the answer is a `VarName`, and no value holds a control character: the pairs are variables that a space may have (131, K4).
- V5. The step reads them. With every key of the answer prefixed by `STEP_VAR_PREFIX`, `PruneSettings::from_step` returns `Ok` of the value that `PruneSettings::from_config(config)` returns: the pair of the executable does not disturb the strict reading of 230.
- V6. The command reads them. `pero prune --step`, started with exactly these prefixed pairs as its variables and no `HOME`, ends with the code 0, and the first two lines of its report name the data root and the three rules of the configuration (230, the head of a report): `cleanup of <data root> at <time>` and `rules: keep_logs=<…> keep_runs=<…> max_size_bytes=<…>`, where a rule that is not set reads `none`.

### 6.3 The built-in definition in the store

`DIR` is `workflows/<space>/<workflow>` below the data root.

- E1. `ensure_built_in` calls `store.accepted_workflow(space, workflow)` once, first.
- E2. Missing. When the answer is `Ok(None)`, it calls `store.accept_workflow` once, without a base version, with a `NewVersion` that has: `space` and `workflow` as given; `yaml` equal to the text; `accepted_at` equal to `now`; `accepted_by` equal to `Actor::Daemon`; `through` equal to `AcceptedThrough::BuiltIn`; no `source_root` and no `source_file`. When the store accepts, the answer is `Ok(Ensured::Created { accepted, damaged })` with the two members of the `Acceptance` of the store.
- E3. On a data root that never held the workflow, the record has the version 1 and the hash of the text, and `DIR/accepted.json` is a document with exactly the members `format`, `space`, `workflow`, `version`, `hash`, `accepted_at`, `accepted_by` (`{"kind": "daemon"}`) and `through` (`built_in`), as the example `AS` of 016. Afterwards `accepted_workflow` returns the text byte for byte, and the audit trail of the workflow has one record: at `now`, by the daemon, `workflow_accepted` with the version 1, the hash and `built_in`. Every file that the call created lies below `DIR`.
- E4. There. When the answer of E1 is `Ok(Some(copy))`, the function calls nothing else of the store and returns `Ok(Ensured::Kept { accepted, what })` with `accepted` equal to `copy.record`. `what` is `Current` when `copy.record.hash` equals `ContentHash::of(yaml.as_bytes())`; otherwise `EarlierBuiltIn` when `copy.record.through` is `BuiltIn`; otherwise `Changed`. Everything below the data root is as before the call: every name, every kind, every byte.
- E5. Unreadable. When the answer of E1 is an error, the function calls nothing else of the store and returns `EnsureError::Unreadable` with the two names and that error as its source. Everything below the data root is as before the call. With `FileStore` that is: a record that is empty, cut short or no JSON (`Document`); a record of a newer format (`Document`); a record that names another space or workflow (`Misplaced`); a copy that is missing (`CopyMissing`); a copy with other bytes, UTF-8 or not (`CopyHash`: the store compares the hash first); and a read that the system refuses, as with a plain file at the place of the folder `workflows` (`Storage`).
- E6. Not accepted. When the call of E2 fails, the function returns `EnsureError::NotAccepted` with the two names and that error as its source, and calls nothing else. With `FileStore` that is: a workflow that was removed and whose tombstone `DIR/removed.json` is of a newer format (`Document`; 111, DM6); and a plain file at the place of the folder `DIR/audit` (`Storage`). In both, everything below the data root is as before the call. What a store leaves behind when a later storage step fails is the store’s (111, AC8).
- E7. After a removal. When the workflow was removed at the version `n`, the answer is `Created` and the record has the version `n + 1`, also when the text is the one that was removed (111, RM6); `damaged` is `None`. When the tombstone of the removed workflow is damaged (its file is no JSON), the answer is still `Created`, with the version that the store counts (111, DM4), and `damaged` is `Some` of the path of `DIR/removed.json`.
- E8. Nothing else is touched. The paused state and the last interval of the workflow, and every file of every other workflow and space, are as before the call, in every case (111, AC11).
- E9. The function does not read the text as a workflow, reads no clock, logs nothing and calls no method of the store but the two.
- E10. The caller is the one writer, and no other call of the store for this workflow runs between the read and the write: the daemon calls the function before it accepts a connection (section 7). The function does not guard against a second writer; the store has no “create only if absent” (111, AC2).

### 6.4 The crate

- C1. Every name of section 5 is exported from the crate root. The crate has no public module (230, L1).
- C2. The module `system` names `std::fs` nowhere, starts no process and uses no `cfg(target_os)`, no `unsafe`, no clock, no randomness and no `log` record, and prints nothing (230, L3 and L4 go on holding for the whole crate).
- C3. The manifest of the crate is unchanged: no new dependency and no new dev-dependency (section 9).
- C4. The crate documentation gains a section “The system space”: what the built-in workflow is, that the definition is written only when the workflow is missing, which variables the step needs and who sets them, and that the daemon calls the two functions at its start. The sentence “It removes nothing itself, renames nothing and creates nothing” stays true and gains the words that the built-in definition, too, is written by the store.

## 7. What the daemon does (300)

This section is a requirement on 300, not on this task. No case of this task holds it.

At its start, after `Config::load` and before it accepts a connection (020, note on the start order):

1. The path of its executable, read once with `std::env::current_exe()` as for the wrapper, as UTF-8 text, made absolute when it is relative. A path that is not UTF-8 is an error that is logged; step 2 is then skipped.
2. `pero_ops::system_vars(&config, &executable)`. On an error: a log line at the level error with the error, and the system space gets no variables. The cleanup then fails at its first run, loudly (D14).
3. The spaces: `Spaces::load(&config)`, with the system space added and given these pairs as its variables (section 8).
4. The data root and the store, as 300 does for every part (113, design review 2: the daemon makes its data root or checks that it owns it, with a mode mask that leaves its folders writable by the owner alone; the marker of 118).
5. `pero_ops::ensure_built_in(&store, system, prune, pero_ops::PRUNE_WORKFLOW_YAML, clock.now())`, where `system` is the name of the system space and `prune` is `PRUNE_WORKFLOW_NAME` as a `WorkflowName`. Then one log line:
   - `Created`: level info, with the version. When `damaged` is `Some`: one more line at the level warn, with the path.
   - `Kept` with `Current` or `Changed`: level debug.
   - `Kept` with `EarlierBuiltIn`: level info, saying that `system/prune` is the built-in definition of another version of Pero and is kept, and that deleting the workflow and restarting the daemon takes the definition of this binary.
   - An error: level error, with the chain of sources, saying that no cleanup runs until an administrator deletes the workflow and restarts the daemon, or applies a version.
6. The access map with the system space and no grant for it (133, note for 300).

None of this refuses the start (D15). The start then goes on as for every space: the scheduler reads the workflows of the system space from the store.

What an administrator does afterwards needs nothing from this task: `pero apply` to the space `system` goes through `TargetSpace::of(&config, space)` like any other (the note of 221, “build the `TargetSpace` by hand”, is no longer needed once section 8 is built); a delete removes the workflow with its paused state, and the next start writes the definition again, not paused (A6).

Cases that only a daemon can hold, owed by 300, each under a daemon of a `pero_acceptance::Sandbox` (233: a step of a test runs `pero prune` only there):

- After the first start, `system/prune` exists with the version 1 and `through` = `built_in`; after a second start nothing below `workflows/system` has changed.
- A caller that is no administrator and no owner does not see the space; an administrator does.
- A run of `system/prune` that an administrator starts ends `success`, its step log is the report of the cleanup for the data root of the sandbox, and the run itself is still there afterwards: a cleanup does not remove its own run, which has a marker while its step works (230, test cases, the row of ON1 to ON8, hands that to 231; W9 holds the marker with a program of the test, and this case holds it with the real cleanup).
- A daemon whose data root belongs to another user cannot be staged without a second user; the refusal itself is held by 113 and 230.

A step never gets `PERO_TEST_CLOCK`, so the cleanup of such a case runs at the real time: the case chooses rules and run ids that do not depend on it, for example a size rule.

## 8. The system space as a `Space` (a task of `pero-config`)

This section is a requirement on the task proposed in section 13. Its designer chooses the signature; these are the values.

- R1. The daemon can add the system space to a loaded `Spaces`, with variables that it passes as pairs of a key and a value. `Spaces::load` stays as it is, so the frozen tests of 131 hold. A key that is no `VarName` and a value with a control character are refused with a typed error (V4 says that the pairs of `system_vars` pass).
- R2. Afterwards `get` returns it for the name `pero_config::SYSTEM_SPACE`, and `all` holds it in the order of the names.
- R3. `managed_by()` is `Api`. `file()`, `folder()`, `parent()` and `secrets_file()` are `None`. `access()` is empty. The space never gets a space file (131, S4; 133, S11).
- R4. `vars()` holds exactly the pairs that the daemon passed. The `[vars]` of the main file are not in it (D12): a key of the main file that begins with `PRUNE_` would otherwise fail every cleanup (230, A2).
- R5. `apps_roots()` holds `Config::apps_root()` alone. `timezone()` is the value of the daemon. `pools()` holds the pools of the daemon.
- R6. `schedules_on()` is `true`, whatever the setting `schedules_on` of the daemon is. Assumption A2, for the person.
- R7. `notify_failed()` and `notify_recovered()` are those of the daemon.
- R8. The secret provider knows no secret of the system space: the space has none in the first version (132, note for 231). Assumption A3.

With R1 to R8 the engine, the scheduler, the API, the preflight check and the access map need no change and no special case.

## 9. Files and dependencies

The task owns `pero-ops` and may touch:

- `crates/pero-ops/src/lib.rs`: the module, the exports and the crate documentation.
- `crates/pero-ops/src/system.rs` and files below `crates/pero-ops/src/system/`: the code, its unit tests, and `prune.yaml`.
- `tasks/231-ops-system-space/`.

The acceptance test author adds one target, `tests/acceptance/tests/ops_system_space/`, and changes no existing file below `tests/acceptance/`.

No new dependency. `pero-ops` already depends on `pero-config`, `pero-contracts`, `pero-state` and `thiserror`, and has `tempfile` and `tokio` for its tests. `pero-workflow` and `pero-preflight` are not added, not even for tests: the two layers are proven in the acceptance target, which has both (W2 to W5). `Cargo.toml` of the crate does not change (C3).

## 10. Lightness

- At every start: one `accepted_workflow`, which is two reads of small files (the record, and the copy of 566 bytes) and two SHA-256 over a text of that size. Nothing is kept in memory afterwards.
- At the first start, and after a delete: one `accept_workflow`, which creates three folders and three small files.
- `system_vars` copies at most five short texts.
- The binary grows by the 566 bytes of the text.
- In the prototype the six calls of the test of E, with three more store calls and the reads that compare the whole tree, took less than 10 ms together in an unoptimized build.

## 11. Test rules

- T1. Every file of a test lies in a temporary folder that the test made. No test names a real data root, a home folder or a path of the repository.
- T2. A test starts a process in two ways only. The cases of W6 to W9 start `pero wrapper` through `pero_acceptance::launcher` of a `Sandbox`, as the target `engine_core_real` does. The cases of V6 start `pero prune` through `pero_acceptance::PruneSandbox`, with `--step` behind, and look at the result with `unchanged()`. No test builds a `Command`.
- T3. No file of the target holds the texts `pero_exe`, `get_program`, `get_envs` or `current_exe` (the search of 027 for the freeze check). The parameter of `system_vars` is named `executable` for that reason.
- T4. The program of W6 to W9 is a shell script that the test writes below the temporary folder of its sandbox and makes executable. It is never the `pero` binary, and no case of this task runs the real cleanup as a step: that is allowed only under a daemon of a `Sandbox` (233) and is owed by 300 (section 7).
- T5. The cases of W6 to W9 run the text `PRUNE_WORKFLOW_YAML` itself, accepted with `ensure_built_in` in a space of the test that has a space file with the pairs of `system_vars` as its `[vars]`. The space is not named `system`: `Spaces::load` holds no such space until section 8 is built.
- T6. No test waits for real time: the engine has a `ManualClock`, the wrapper reads the clock file of the sandbox, and the case of W9 moves both by 3 hours.
- T7. Nobody runs `rm`. Before the first whole check on a tree, `cargo test -p pero-acceptance --test ops_wire_prune case_67` runs alone. Nobody starts a `pero` binary by hand with the word `prune`.

## 12. Notes for other tasks

- **300 (assembly).** Section 7, whole. One more dependency: the task of section 13. The frozen tests of 020 compare the tree of the data root before and after an action, so the files below `workflows/system` that a start now creates do not disturb them; 020 also asks that a daemon without a run writes nothing by itself while the test clock stands still, and this design writes only during the start. Consider a warning at the start when the apps root does not exist (D13).
- **The task of section 13 (`pero-config`).** Section 8, whole.
- **210 to 212 (scheduler).** `system/prune` is a workflow like any other of an API-managed space: its zone is `Space::timezone()` of the system space, its schedule default is `schedules_on()` (R6), and the first time it is due after its acceptance is the rule of the scheduler for every new workflow (221, note for 210). Nothing special.
- **The engine tasks (201 and later).** Nothing to do: the variables of a space already reach a step, and the run context records them.
- **232 (`pero install`).** Create the apps root (134, design review 1; D13 rests on it). The service must start the daemon through a path that stays valid for steps: the value of `PERO_EXE` is what `current_exe()` gives at the start. Nothing else is new: the notes of 230 and 113 for 232 stand (the owner and the modes of the data root, no data root that is the home folder of the daemon’s user).
- **027 (the guard of the harness).** This task needs no method of `Sandbox` and no path of the binary in a test: the step of a test gets its program as a variable of a space, and under a daemon the daemon itself sets it. `Sandbox::command_with_pero_on_path` is not needed by 231.
- **235 (`pero prune` and the marker of the data root).** The two cases of V6 use a data root that the test made as an empty folder. When the cleanup begins to ask for the marker, they need it as the cases of 233 do; that change goes through specification review with the others.
- **A later version of Pero.** From this task on, the names `PERO_EXE`, `PRUNE_DATA_ROOT` and the three rules, and the words `prune --step`, are read by definitions that older binaries wrote and that D5 keeps. A binary that changes them breaks the cleanup of every installation that keeps an older definition, so it keeps them or replaces the definition knowingly.

## 13. For the board

No split of this task: about 150 lines of product code, one YAML file, unit tests, and one acceptance target with 31 cases.

One new task, in another crate:

| Id (a suggestion; 130 to 139 are taken) | Part | Crate | Scope | Depends on |
| --- | --- | --- | --- | --- |
| `141-config-system-space` | Config and spaces | `pero-config` | The built-in system space as a `Space` of `Spaces`: a way for the daemon to add it after `Spaces::load`, with the variables that the daemon passes, and the values R1 to R8 of `tasks/231-ops-system-space/spec.md`, section 8 | 131, 133 (merged). It does not wait for 231 |

And one change of a row: 300 also depends on that task. 232, 210 and the engine tasks keep their rows.

## 14. Assumptions

The same list is in `docs/open-questions.md` under `## 231-ops-system-space`, with the choices. A1 to A9 are for the person.

- A1. The system space is an ordinary API-managed `Space` of `Spaces` with the values of the daemon; no part has a special case for it.
- A2. Schedules are on in the system space, whatever `schedules_on` of the daemon says.
- A3. The variables of the system space are exactly the pairs of `system_vars`. The `[vars]` of the main file do not reach it, it has no secrets, and it never has a space file.
- A4. A version that is there is kept whatever it is, so an upgrade of the binary never replaces the definition, also one that nobody changed.
- A5. A version that cannot be read is not replaced; the daemon logs an error, and no cleanup runs until an administrator acts.
- A6. A deleted `system/prune` comes back at the next start, not paused. The lasting way to turn the cleanup off is to pause it, or to set no rule.
- A7. Every day at 02:30 in the time zone of the daemon; a timeout of 3 hours; no retry; `safe_to_restart: true`; one run at a time; no notification of its own.
- A8. The step runs in the apps root, which has to exist and which the daemon does not create.
- A9. The write of the definition runs no preflight check; tests prove the definition.
- A10. Nothing of the system space refuses the start of the daemon.
- A11. The step finds the binary through the variable `PERO_EXE` of the system space, which holds what `current_exe()` gave at the start of the daemon.
- A12. `ensure_built_in` takes the names and the text from its caller.
- A13. What was run and what was not: section 15.

## 15. What was run

A prototype in a scratch copy of the worktree, with its own build folder, on macOS: the text of section 4, `system_vars` and `ensure_built_in` as section 5 gives them, and one test file. It showed: W1 (566 bytes and the hash, also with `shasum`), W2, W3 with a `path` that names nothing, W4 for `PERO_EXE` (the message is `the space system has no variable PERO_EXE`), W5, V2 to V5, and E2 to E8 against `FileStore`, with the record of E3 as printed, every error of E5 and E6 as listed there, the damaged tombstone of E7, a paused state that a removal and a new write left as it was (E8), and the tree compared before and after every call that must write nothing. Two sentences of an earlier draft were wrong and the prototype corrected them: a copy that is not UTF-8 is reported as `CopyHash`, and a plain file at the place of `workflows` fails the read, not the write.

Not run: W6 to W9 and V6, which need the binary. They rest on reading: the environment of a step in `pero-engine`, the cases of `engine_core_real` and of `ops_wire_prune`, and the rules of `sh` for `exec` and for a quoted variable. Nothing ran on Linux. No daemon was started, and no `pero` binary was built or started.
