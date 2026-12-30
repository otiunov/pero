# 156-api-stub-apply: specification

Design iteration 2; `notes.md`, “Design 2”, lists what changed after design review 1. Board line: “the stub engine serves `workflow_check`, `workflow_apply` and `workflow_delete`. Its design freezes only what 016 fixes (B24, B29 to B32), because its check uses `check_bytes` of 101 and it models 134, 220 and 221, which are not all built”. Part: API, CLI, MCP, crate `pero-api`. Split from 154 by its design. Depends on 154 and 101, both merged; the design also reads 102, 111, 134 and 140, which are merged too, so nothing waits.

Names used below. *The stub* is the stub engine of 154: the module `pero_api::stub`. *The seed* is the value that a test builds and gives to the stub. “016, B29” is rule B29 of the specification of 016; “154, S6” is statement S6 of 154; “111, D8” is decision D8 of 111; “134, L5” is statement L5 of 134. A statement without a task number is one of this specification. *Frozen* means: held by an acceptance test of this task. *Shown* means: what the stub does without a frozen test, because a part that is not built yet decides it. *Default* means: a choice of the stub that no contract fixes and that 5.6 keeps for a seed of today’s functions (section 6, F1 to F4).

## 1. Scope

In scope:

- `workflow_check`, `workflow_apply` and `workflow_delete` of the stub, in the twelve cells of their three rows of the workflow table of 016, section 7.
- The rules 016, B24 to B32, as far as a stub can keep them (section 7 says how far), and with them the sentences of B37, B42 and B43 that 154 passed on: the names that layer 2 accepts are the names that `daemon_status`, `secret_names` and `space_vars` show.
- Two functions of the seed that the three commands need: how a probe ends, and the last version of a workflow that was removed.
- The three repairs of the unit tests of `pero-api` that code review 1 of 154 passed on (section 8).

Out of scope, each with its owner:

- `daemon_reload` of the stub, with 016, B38 to B41 and what 023 adds to them: 155. Nothing of this task implements or freezes one of these rules (decision D15).
- The seven run commands of the stub, and with them what a delete and an apply mean for a run (016, B31, the last sentence, and B32): 151.
- The preflight check of the daemon, with its messages, the folders, the programs, the schema files and the real probes: 220. Apply and delete of the daemon, with the audit record: 221.
- A change of the seed check of 154 (S6): none is made (decision D3).
- The limit on how many connections one user holds: 157.
- The CLI, `pero mcp` and the dashboard: 152, 153, 160 and 161.

## 2. What exists and what this task does with it

- `crates/pero-api/src/stub.rs` (154) holds the seed, the check of a seed, the stub with its state behind a lock, and eight commands. The other eleven commands are answered `unavailable` through one macro call that lists their request types. This task takes three types out of that list and serves them.
- The state of the stub is the seed and, beside it, the definition that `pero_workflow::parse` gave for every seeded file. No command of 154 adds or removes a workflow; apply and delete are the first that do (decision D11).
- `pero_workflow::check_bytes` (101, with the cron and time zone faults of 102) is the whole of layer 1: it returns the hash and either the workflow or the faults, and `FileCheck::findings()` gives them as findings of the layer `file`. For a text whose `schedule.timezone` is written and is not `UTC` it reads the time zone database of the system (102, G2 and X2); for every other text it reads nothing but its argument. GE6 says what follows for the stub.
- `pero_contracts::api` has the request and answer types of the three commands, `CheckReport::refusal()`, `WorkflowApplyResponse::new` and `AcceptedVersion::new`. The stub adds no type of its own to an answer.
- `pero_config::resolve_workdir` (134) finds the folder of a working directory by asking the file system. The stub does not call it and `pero-api` does not depend on `pero-config`: a working directory and a source root are texts for the stub, and its own code asks no file system for anything (GE6). It follows the text rules of that function (decision D5).
- The acceptance target `tests/acceptance/tests/api_stub/` is frozen, and its `main.rs` lists its modules. This task adds a target of its own (decision D12).

## 3. Decisions

- **D1. Layer 1 is the code of the daemon; layers 2 and 3 are a model over the seed.** Layer 1 is `pero_workflow::check_bytes` and nothing else, so its faults and their order are 101’s and 102’s. Layer 2 judges the three kinds of names that the contract ties to a command of the stub (variables, secrets, pools: 016, B37, B42, B43) and the working directory as a text. It does not judge whether a folder, a program or a schema file exists: for the stub every folder exists, and programs and schema files are not looked at. Layer 3 starts no process: a probe ends as the seed says. This departs from one point of 154, section 12, the note for 156, which asks for “the apps roots and the folders that exist under them and under a source root” as values of the seed. A seeded folder would need no file system, so 154, M3 is not the reason. The reason is that 220 is not designed: which apps root is searched first, what counts as a folder, and what a finding about one says are its decisions, and a seed format for folders written now would be a guess that client tests then build on. Nothing a client must be able to meet is lost: a report with a finding with and without `step`, and an entry without `workdir`, are reachable through names and through `./` without a source root. 5.6 lets a later task add folders to the seed, with “every folder exists” as the default that stays. One consequence of taking layer 1 from the daemon: `check_bytes` reads the time zone database of the system for a text that names a zone (GE6). Assumptions A1 and A3.
- **D2. Only what a contract fixes is frozen; the model is shown.** Every statement of section 6 is tagged *frozen*, with the rule that fixes it, *shown*, or *default* for a choice of the stub that 5.6 promises to keep. An acceptance case checks frozen statements only, compares no text that the model wrote with a literal, and compares two answers of the model with each other only where a rule says that they are equal (F2); unit cases hold the model. So the task that builds 220 or 221, or a change of 111, corrects the stub and its unit tests without a review of frozen tests. The board line; 154, section 11 (“tests frozen now would freeze guesses”); 016, design review 2, finding 7.
- **D3. The seed check of 154 stays as it is: a seeded file is read with `pero_workflow::parse` alone.** `check_bytes` now knows two faults that `parse` does not (a schedule that never fires, a zone that the system does not have), and 102, integration 1, item 5 asks what the seed does about them. Nothing, for two reasons. (1) 154, S7 and A6: a seed is a state that the test states, and an accepted file that layer 1 refuses today is a state a daemon can be in without accepting anything: the zone left the database, or a build before a new rule accepted the file, as before 102 for a schedule that never fires (102, A11). A client has to show such a workflow, and the seed is the only way to state it. (2) The rule “a version that fails the check is never accepted” (CLAUDE.md, design rules) is about accepting, and the stub keeps it where it accepts (AP2). A remark, which is no reason: with `check_bytes` in `Stub::new` every frozen seed of 154, each of which names `Europe/Warsaw`, would be judged against the database of the machine; that adds no condition to `scripts/check.sh`, because the tests of `pero-workflow` need the database since 102. The choice stays open at no cost: 154, 5.6 allows a check after the seven, the sentence of SE4 about it is *shown*, and no seed of an acceptance case of this task holds a file that layer 1 refuses for another reason than the zone database of the machine (`YML` of 154 names `Europe/Warsaw`), so a later seed check that leaves the zones out changes unit case 48 and nothing frozen here. What such a workflow shows in a list, and what an unknown zone of a space means, stay with 210 and 131. Assumption A7.
- **D4. Two functions are added to the seed, and no check.** `probe_exit` says how the probe of one step ends; it is public, because tests outside the crate need it. `removed` holds the last version of a workflow that was removed, so that a snapshot still gives a stub that answers alike (154, V4); it is visible inside the crate only, because it is *shown* and only unit tests may build on it, and the snapshot needs the value, not the function. For the same reason the constant `APPS_ROOT` is visible inside the crate only. `Stub::new` checks neither value: one for a space, a workflow or a step that does not exist is read by no command. 154, 5.6 and A6. Assumption A15.
- **D5. A working directory is resolved as a text, under one apps root.** The stub has one apps root, the constant `APPS_ROOT`, and no own apps root of a space. The folder of a command is what 134, L1 to L5 give for the text when every folder exists; a text that L1 refuses, and a directory relative to the source in a request without `source_root` (016, B27), has no folder and one finding. With `APPS_ROOT` equal to `/srv/pero/apps` the stub gives the paths of 016, `Ex19`. Assumption A2.
- **D6. The messages of the model are borrowed, not invented.** The findings of layer 2 and layer 3 use the wording of 016, `Ex19`, and for a working directory the texts of `pero_config::WorkdirError` (134, 5.3). The two refusals of an apply use the example of 016, B24 and the texts of `pero_state::ChangeWorkflowError` (111, 5.4), and a delete of a workflow that does not exist uses the one message that 154, 5.5 gives the stub for it. They are copies in the source of the stub, held by unit tests only, and 220 and 221 decide the real ones. Assumption A4.
- **D7. Apply follows 016, B24 and B29 to B31 in their order, in memory.** The refusal of a folder-managed space first; then layers 1 and 2 of the same check that `workflow_check` runs, without probes; then the base version; then the effect, with the time of the clock and the name of the caller. Nothing is written to a disk: the stub of 154 writes none, and this task adds none (GE6). The stub keeps no audit trail: no command of the first version reads one (016, A44), and who made the previous change is in `previous` of the answer. Assumption A8.
- **D8. The version of a name that returns after a delete goes on, and no frozen test says so.** 111, D8 and RM6: the next version is one more than the last that the name had, and `previous` is absent. The stub keeps that number as `removed` of the seed. 016, design review 2, finding 7: the tests of it are unit tests. Assumption A5.
- **D9. A delete forgets the paused state; an apply touches none; and a delete that answers `not_found` changes nothing.** The first is 111, A5, which is a question for the person there; the stub follows the assumption, in a unit test only. The second is 111, AC11; it has a half that the concept fixes (a workflow that is replaced while paused stays paused) and a half that nothing fixes: a paused state that is left for a name without a record is taken over by the workflow that an apply creates under that name (AP8, *shown*). 111, design review 2, finding 11 names the other choice, that such an apply clears what is left. The third is 013, B6, with the same finding: a paused state without a record (154, A10) is still there after a delete of that name was answered `not_found`. Assumptions A6 and A16, both for the person.
- **D10. A version number that has no successor is a `conflict`.** A record at 4 294 967 295 cannot be replaced by a new version. The stub answers `conflict` with the text of 111 for it and changes nothing; it never answers `internal` (154, section 7). Which code the daemon gives is 221’s. Assumption A9.
- **D11. The record, the text and the definition of a workflow change together.** One function adds or replaces the three and one removes them, and a command prepares its answer and every value before it changes the state. 154, code review 1, finding 4; 154, A18 (a holder of the lock that fails leaves nothing half changed).
- **D12. The acceptance tests are a new target, `api_stub_apply`.** `tests/acceptance/tests/api_stub/main.rs` is frozen and lists its modules, so a file added there would change it. The new folder has its own `main.rs`, helpers and values and includes no file of another target; Cargo finds it by its folder. As in 154, most cases call the stub in the test process and two serve it on a socket. 016, D49; 154, D11. Assumption A11.
- **D13. The three P3 findings that code review 1 of 154 left for the unit tests of `pero-api` are closed here.** This is the next task that adds unit tests to the crate, as 154 was for 150. Section 8. Assumption A12.
- **D14. One pull request, and no new dependency.** About 450 lines of product code, 450 lines of unit tests and 1 500 lines of acceptance tests, less than 154 (about 2 850). CLAUDE.md, “A task fits one pull request”. Assumption A13.
- **D15. Nothing of the reload.** The stub of this task reads no workflow file of a folder, makes no check across files (016, A46: `workflow_check` and `workflow_apply` are given one text), and no statement below restates B38 to B41. 155 reuses three private pieces (section 12). So 023 may come before or after this task.

## 4. The cells of the three rows

016, section 7 gives every command the cells “Effect and answer”, `not_found`, `invalid` and `conflict`. The statements of section 6 that give each of the twelve cells of this task:

| Command | Effect and answer | `not_found` | `invalid` | `conflict` |
| --- | --- | --- | --- | --- |
| `workflow_check` | CK1 to CK9 | none: CK10 | none: CK10 | none: CK10 |
| `workflow_apply` | AP3, AP5 to AP9 | none: AP10 | AP2 | AP1, AP4 |
| `workflow_delete` | DL3 to DL7 | DL2 | none: DL8 | DL1 |

A cell that says “none” is a statement too. The four cells of `daemon_reload` are owed by 155.

## 5. Interface

Everything below is in the module `pero_api::stub`, added to what 154, section 5 defines. A name without a path is from `pero_contracts`, `pero_contracts::api`, `pero_contracts::state` or `pero_contracts::workflow`.

The public interface grows by one function, `Seed::probe_exit`. The constant of 5.1 and `Seed::removed` are `pub(crate)`: the unit tests of the crate use them, and no test outside the crate can (decision D4).

### 5.1 The constant

```rust
/// The apps root of the stub: the folder under which a working directory is looked for
/// that is not relative to the source of its workflow.
pub(crate) const APPS_ROOT: &str = "/srv/pero/apps";
```

### 5.2 The seed

```rust
impl Seed {
    /// How the probe of one step ends when `workflow_check` runs layer 3.
    #[must_use]
    pub fn probe_exit(self, space: &SpaceName, workflow: &WorkflowName, step: &StepId, code: i32) -> Seed;

    /// The last version that a workflow had when it was removed.
    #[must_use]
    pub(crate) fn removed(self, space: &SpaceName, workflow: &WorkflowName, version: u32) -> Seed;
}
```

When no code of the crate outside its unit tests calls `removed`, it is compiled for tests only (`#[cfg(test)]`), so that the lint for unused code stays quiet. The value that it sets is part of every `Seed` in every build: `snapshot()` returns it and `Stub::new` takes it back (GE5).

| Function | Sets | Key |
| --- | --- | --- |
| `probe_exit` | The exit code with which the probe of the step ends, for a file that is checked against the space and names the workflow | the space, the workflow and the step |
| `removed` | The last version of a workflow of the space that was removed | the space and the workflow |

Everything else of 154, 5.2 stays: the sixteen functions, the three readers, and the bounds of `Seed`. No reader is added: a test outside the crate cannot read a code or a removed version from a seed, only compare two seeds.

### 5.3 The check of a seed, and the stub

`SeedError` keeps its seven variants, and `Stub::new` its seven checks (SE4). `Stub` keeps its two functions, `new` and `snapshot`, and its bounds. It still implements `Handle<C>` for the nineteen request types; for `WorkflowCheckRequest`, `WorkflowApplyRequest` and `WorkflowDeleteRequest` the answer is now the one of section 6.

How a test uses the three commands, in the words of 154, 5.4:

```rust
let seed = Seed::new()
    .user(1002, "bob")
    .space(&sandbox, ManagedBy::Api)
    .grant(&sandbox, "bob", AccessLevel::Member)
    .secret(&sandbox, SecretName::new("REPORT_KEY")?)
    .probe_exit(&sandbox, &WorkflowName::new("nightly-load")?, &StepId::new("load")?, 3);
let stub = Stub::new(seed, Arc::new(clock.clone()))?;
let (status, body) = Commands::new(stub.clone())
    .dispatch(route("POST", &command_path("workflow_apply"))?, &Caller::Local { uid: 1002 }, request)
    .await;
let record = stub.snapshot().accepted_workflow(&sandbox, &name).cloned();
```

### 5.4 Messages

`<…>` is the value, written with its `Display`; `{workdir:?}` is the text as `Debug` of `str` writes it, in quotes and with its control characters escaped. Every text of this table is *shown* (F2): unit cases hold it, and no acceptance case compares it.

| Where | Message |
| --- | --- |
| `conflict`, apply or delete in a folder-managed space | `the space <space> is managed through its folder: its workflows are changed there` |
| `conflict`, `base_version`, the workflow exists | `the workflow <workflow> of the space <space> is not at the version <n>: its accepted version is <version>` |
| `conflict`, `base_version`, the workflow does not exist | `the workflow <workflow> of the space <space> is not at the version <n>: it does not exist` |
| `conflict`, no next version (AP5) | `the workflow <workflow> of the space <space> has the version 4294967295, and there is no next one` |
| `not_found`, a delete of a workflow that does not exist (DL2) | The first message of 154, 5.5: `the workflow <workflow> has no accepted version in the space <space>` |
| Finding, a variable | `the space <space> has no variable <name>` |
| Finding, a secret | `the secret <name> is not defined in the space <space>` |
| Finding, a pool | `the pool <name> is not defined in the space <space>` |
| Finding, the working directory is the empty text | `the working directory is empty: leave it out to run in the apps root itself` |
| Finding, the working directory holds a control character | `the working directory {workdir:?} holds a control character` |
| Finding, the working directory starts with `/` | `the working directory {workdir:?} is an absolute path: a working directory is relative to the apps root, or to the source of the workflow when it starts with ./` |
| Finding, the working directory has a part `..` | `the working directory {workdir:?} holds the path component ".."` |
| Finding, relative to the source and no `source_root` | `the working directory {workdir:?} is relative to the source of the workflow, and the workflow has no source root` |
| Finding, a probe | `the probe ended with the exit code <code>` |

The fifth row is the one message that 154, 5.5 gives the stub for a workflow that does not exist. 154, W5 freezes it for `workflow_show`, `workflow_pause` and `workflow_resume`, and the cases of 154 hold it there. For the delete 016 fixes the code alone and 221 words the message of the daemon, so the text is *shown* here like the others of the table.

Three kinds of text are not in the table because other code writes them, and the stub passes them on. The error of an apply that fails the check is `CheckReport::refusal()` of the contract: the contract words its frame, and the finding inside it is the first of the report. The three refusals of a caller are those of 140, through `pero_access::admit` (154, 5.5 and X5). A finding of layer 1 is what `pero_workflow` wrote.

### 5.5 The errors of each command

Every error that one of the three commands can answer, in the order in which the conditions are looked at. A command answers with the first that holds.

| Code | Status | Commands | Condition | Statement |
| --- | --- | --- | --- | --- |
| `too_large` | 413 | all three | The body has more than `MAX_REQUEST_BYTES` bytes. The server answers before the stub is asked (013, 5.4) | GE2 |
| `bad_request` | 400 | all three | The body is not a request of the command: no JSON object, a member that is missing, unknown or of another type, a name that is no name; and for check and apply a `source_root` that does not start with `/`. The server answers before the stub is asked (013, 5.4) | GE2 |
| `unauthenticated` | 401 | all three | The seed has no user with the user id of the caller | GE2 |
| `not_found` | 404 | all three | The seed has no space of the request, or the caller has no level in it; the same message for both | GE2 |
| `forbidden` | 403 | all three | The caller has the level `reader` in the space | GE2 |
| `conflict` | 409 | apply, delete | The space is folder-managed | AP1, DL1 |
| `invalid` | 422 | apply | Layer 1 or layer 2 has a finding | AP2 |
| `conflict` | 409 | apply | `base_version` is given and is not the accepted version | AP4 |
| `conflict` | 409 | apply | A new version would be needed and the number has no successor (*shown*) | AP5 |
| `not_found` | 404 | delete | The workflow does not exist in the space | DL2 |

`workflow_check` has no error of its own: after the first five rows it answers 200. The first two rows are the server’s, for every command and every backend; the stub itself answers the three commands with the codes of the other rows and no other, and never with `internal` or `unavailable`.

### 5.6 What a later task may change, and what it keeps

- It may change every statement tagged *shown* and its unit cases through its own specification: the texts of 5.4, the model of layer 2 (folders, programs, schema files, a second apps root, default notifications of a space), how a probe is scripted beyond an exit code, what a delete keeps, the number after a removal, `removed` itself and `APPS_ROOT`.
- It keeps every statement tagged *frozen*, and with it the signature of `probe_exit`.
- For a seed that calls only the functions of 154, 5.2 and `probe_exit`, it keeps what the frozen cases rest on, in six points. Where a point is a choice of the stub’s own that no rule of a contract and no part of the interface fixes (1, 3 and 4), its statement is tagged *default*, which points here; the statements of the other three are tagged *frozen*:
  1. a command that names no working directory, one whose working directory is plain, and one whose working directory is plain under the source in a request with a `source_root`, has a folder (CK3, 1);
  2. the names that layer 2 accepts are those of 154, Q6 to Q8;
  3. a program, a schema file of a result check and the time zone of the space are never a finding (CK5);
  4. a space has no default notifications, so the notification commands of a report are those of the file (CK2);
  5. a probe passes unless the seed says otherwise, no probe is started, and a `workflow_check` is complete at its first poll (CK7, GE4);
  6. `Stub::new` accepts a code of `probe_exit` for a workflow that has no record and for a step that no seeded file has (SE4).

  A later task that models one of these adds a function to the seed, and a seed that does not call it behaves as today.
- 154, 5.6 holds as it stands for everything of 154.

## 6. Behaviour

### Frozen and shown

- F1. Every sentence of a statement of this section stands under the tag that follows it. `[frozen: R]` restates the rule `R` of a contract or of 154, or is the interface of this task; an acceptance case checks it. `[shown]` is the stub’s own model of something that 220, 221, 134 or 111 decides; only unit cases check it. `[default: 5.6]` is a choice of the stub that no contract fixes and that 5.6 promises to keep for a seed of today’s functions; acceptance cases rest on it and assert nothing about it that a later model would change for such a seed.
- F2. No acceptance case depends on a *shown* statement. In particular none compares with a literal, or with a value that only the model gives: a message of a finding of the layers `environment` and `probe`; a message of a `conflict`; the message of a delete that is answered `not_found`; the path of a `workdir` beyond what CK3 says; how many findings of layer 2 there are for one name or for one command of the workflow, and the order of the findings of one such command (CK4, 3); the version of a workflow that returns after a delete; whether a paused state is there after a delete; the whole snapshot after an apply or a delete that changed the state. And none compares two answers of the stub with each other, as bytes or as values, except where a rule says that they are equal: two reports of the same text against the same state of the space (016, B26); the error of an apply and `refusal()` of the report that `workflow_check` gives for the same space, text and source root (016, B29); the answers of a stub and of the stub made from its snapshot (154, V4); and the answer of one of the eight commands of 154 before and after a command of this task that changes nothing it reads (CK9, AP8, DL7). An answer that a contract fixes whole is compared with the value that the contract gives, each time. `APPS_ROOT` and `Seed::removed` cannot be named outside the crate (5.1, 5.2).
- F3. Where an acceptance case meets a message of the model, it checks the form and nothing else: the message is not empty, does not start with an upper-case letter, does not end with a full stop, holds no line break, and holds the value that the case names: the name that the space does not have, the text of the working directory, the space, the workflow or a version. The form is the one of 016, B28 for a finding, and the one of the member `message` of `ApiError` for an error (013, 5.3). For a finding of the layer `probe` a case names no value: what such a message says beyond its step is 220’s. A finding of layer 1 is compared with what `pero_workflow::check_bytes` returns for the same bytes in the test, never with a literal (101, section 13; 154, the note for 156).
- F4. An acceptance case reads the state after a command that changed it through the readers of 154 (`accepted_workflow`, `workflow_yaml`, `paused_state`) and through the commands of 154. After an error, after a `workflow_check` and after an apply that changed nothing, it compares the whole snapshot with the snapshot before (GE3, CK9, AP6).

### The seed

- SE1. `probe_exit(space, workflow, step, code)` returns the seed with the code set for that space, workflow and step; a later call with the same three takes the place of the earlier one. The code is kept as given: a code 0 is a value, and a seed with it differs from a seed without the call. `[frozen: the interface of this task]`
- SE2. `removed(space, workflow, version)`, which only code of the crate can call, returns the seed with that version set for that space and workflow; a later call with the same two takes the place of the earlier one. `[shown]`
- SE3. `Seed::new()` has no code and no removed version. The order of the calls does not matter, as in 154, S3. Two seeds are equal exactly when they are equal by 154, S4 and hold the same codes and the same removed versions for the same keys. Neither function makes its space a part of the seed in the sense of 154, A15: a space that only they name is not named for 154, S6, step 1. `[shown]`
- SE4. `Stub::new` makes the seven checks of 154, S6 and accepts what 154, S7 names. `[frozen: 154, S6 and S7, by the cases of 154]` It accepts a code of `probe_exit` for a workflow that has no record in a space that the seed defines, and for a step that no seeded file has: that is how a test scripts the probe of a file that it is about to check. `[frozen: the interface of this task]` It makes no other check: a code for a space that the seed does not define and a removed version of any number are accepted too, and the files of a seed are read with `pero_workflow::parse` alone, so a seeded file that `check_bytes` refuses is accepted, and the eight commands of 154 answer for it as before. `[shown]`

### Every command of this task

- GE1. The stub serves eleven commands: the eight of 154 and `workflow_check`, `workflow_apply` and `workflow_delete`. `[frozen: 016, section 7, the three rows]` 154, N1 and N2 hold for the other eight, the seven run commands and `daemon_reload`. `[shown, as in 154]`
- GE2. For the three commands the checks come in the order of 013, B5 and 154, G2. `pero_api::server::answer` reads the request before the stub is asked, so a body that is not a request of the command, and a `source_root` that does not start with `/` (016, Q13), is `bad_request` whoever calls. Then the caller (154, X1), then the space and then the level (154, X3), where the level of all three is `member`; then what the command itself checks, in the order of its statements below. The stub relies on `validate` (013, B8) and decides none of the three refusals of a caller itself (154, X5): their codes and their texts are those of `pero_access::admit`, the code of the daemon, which the cases of 140 and of 154 hold whole; so a case of this task compares such an answer whole too. `[frozen: 013, B1 to B5 and B8; 016, 5.1; 154, G2 and X1 to X5]`
- GE3. A command that is answered with an error has changed nothing: `snapshot()` after it equals `snapshot()` before it. `[frozen: 013, B6]`
- GE4. None of the three waits: the future that `handle` returns is complete at its first poll, also for a `workflow_check` whose file has probes. Each reads and changes the state as one step, and no lock is held across an `await`. The time that an apply records is `clock.now()`, read once while the command runs. `[frozen: 154, G5 to G7]` Only an apply that records a new version (AP5) reads the clock; `workflow_check`, `workflow_delete` and an apply of AP6 never read it. `[shown]`
- GE5. `snapshot()` differs from the seed only by what 154, W7 and AP5, AP6, DL3, DL5 and DL6 of this task record. After any sequence of commands, `Stub::new(stub.snapshot(), clock)` is `Ok`, and the new stub answers every request as `stub` does at that moment. `[frozen: 154, V3 and V4]`
- GE6. 154, M1 and M2 hold as they stand, and M3 holds with one exception. The code of the stub starts no task, no thread and no process, also not for a probe; reads and writes no file, also not for a working directory or a source root; reads no environment variable; opens no connection; and takes the time only from its clock. The exception is the one call that layer 1 is, `pero_workflow::check_bytes` (CK1): for a text whose `schedule.timezone` is written and is not `UTC`, that function reads the time zone database of the system, which its library finds through the variable `TZDIR` or in the standard folders and looks at again by a timer of its own (102, G2, X2 and Z6). So a `workflow_check` or a `workflow_apply` of such a text reads files outside every folder of a test, and its layer 1 is judged by the machine: a zone passes where the machine has it. For every other text, a missing `timezone` and `UTC` included, layer 1 reads nothing but the text. Nothing else of the stub reads the database: `Stub::new` reads a seeded file with `parse` (SE4), and the eight commands of 154 and `workflow_delete` look no zone up. `[frozen: 154, M1 to M3, where M3 is read with the note of 154 for 156 and with 102, X2 (section 10); by the checks C and R of the test cases]`
- GE7. The record, the text and the definition of a workflow are added, replaced and removed together, and a command builds its answer and every value that it records before it changes the state; the changes themselves cannot fail. So no command of the stub meets a workflow that has one of the three without the others. `[shown]`

### `workflow_check`

In these statements *the variables of the space* are the names of 154, Q8, *its secrets* those of 154, Q7 and *its pools* those of 154, Q6: what `space_vars`, `secret_names` and `daemon_status` answer for the space. *The commands* of a workflow are its steps in the order of the file, then the entries of `on_success`, of `on_failure`, of `always`, of `notify.failed` and of `notify.recovered`, in this order and each list by position; the key of a step is `StepKey::Step(id)`, and the key of an entry is `StepKey::Entry { list, index }` with the position counted from 0.

*The report* of a text, a space, an optional source root and the word “with probes” or “without probes” is the `CheckReport` that CK1 to CK8 give.

- CK1. Layer 1 is `pero_workflow::check_bytes(yaml.as_bytes())`. When its result is an error, the report has `layers` equal to `["file"]`, `findings` equal to `findings()` of that value, unchanged and in its order, and no command. Nothing else of the request is looked at. This call is the one place where the stub reads beyond its state (GE6). `[frozen: 016, B25 and B27; 101, section 5]`
- CK2. Otherwise layer 2 is run, and `commands` has one entry for every command of the workflow, in the order above. `[frozen: 016, B27; 012, K6]` The spaces of the stub have no default notifications, so the two notification lists are those of the file. `[default: 5.6]`
- CK3. The `workdir` of an entry is the folder of its command, and absent when the command has none.
  1. Call a working directory *plain* when it is one or more names joined by single `/` characters, each name made of ASCII letters, digits, `-` and `_`, such as `tasks/portal`; and *plain under the source* when it is `./` followed by a plain one, such as `./loader`. A command that names no working directory, one whose working directory is plain, and one whose working directory is plain under the source in a request with a `source_root`, has a folder. `[default: 5.6]` The path of a folder starts with `/`; for a working directory that is plain under the source it starts with the source root, without the `/` characters at its end, followed by `/`. A working directory that starts with `./`, in a request without `source_root`, has no folder, and the report has a finding of the layer `environment` with the key of that command as `step`. `[frozen: 016, B27]`
  2. The text of a working directory is refused, and the command has no folder, when the first of these holds: it is the empty text; it holds a control character (`char::is_control`); it starts with `/`; one of its parts between the `/` characters is `..`. Otherwise it is relative to the source when it is `.` or starts with `./`, and relative to the apps root in every other case, also when it is absent. Relative to the source without a `source_root`, it has no folder. In every other case the root is the `source_root` or `APPS_ROOT`; the rest is the parts of the text between the `/` characters without the empty parts and without the parts that are `.`, joined by `/`; and the folder is the root without the `/` characters at its end, then, when the rest is not empty, a `/` and the rest. For a root that is nothing but `/` characters the folder is `/` and the rest. No folder is looked for: for the stub every folder exists. The finding of a command without a folder has the message of 5.4 for the rule that applied. `[shown: 134, L1 to L5]`
- CK4. Layer 2 gives these findings, all of the layer `environment`.
  1. For a name of `vars` of the workflow that is not a variable of the space: a finding without `step`. For a name of `secrets` of a command that is not a secret of the space, for the `pool` of a step that is not a pool of the space, and for a command without a folder (CK3): a finding with the key of that command as `step`. A file all of whose names the space has, and all of whose commands have a folder, has no finding of this layer. `[frozen: 016, B26, B27, B37, B42 and B43; the concept, “Preflight check”, layer 2]`
  2. The findings without `step` come first, and then those of the commands in the order of `commands`. `[frozen: 016, B26]`
  3. There is one finding for every such name and one for a command without a folder, with the messages of 5.4. The findings without `step` are in the order of `vars`; those of one command are in the order: the working directory, the secrets in the order of the file, the pool. `[shown]`
- CK5. Layer 2 looks at nothing else. A program that is not installed, a schema file of a result check that does not exist and the time zone of the space for a schedule that names none give no finding. `[default: 5.6]` Neither do the limits of a pool; and no other workflow of the space is looked at, so a name that another file has is no finding (016, A46). `[shown]`
- CK6. When layer 2 has a finding, `layers` is `["file","environment"]`, every finding has the layer `environment`, and no probe is looked at. `[frozen: 016, B25]`
- CK7. When layer 2 has no finding and the report is made without probes, `layers` is `["file","environment"]` and `findings` is empty. With probes, `layers` is `["file","environment","probe"]`, also for a workflow without a probe, and layer 3 gives one finding of the layer `probe`, with the step as `step`, for every step that has a `probe` and for which the seed holds a code other than 0 under the space of the request, the `name` of the file and the id of the step; in the order of the steps. A step whose seed holds no code, or the code 0, passes. So every probe is looked at, also the probe of a step that needs a step whose probe failed, and each that fails gives exactly one finding. `[frozen: 016, B25, B26 and B28, and section 7, the row of the command (“with its probes, and answers when they have ended”); the interface of this task]` That last sentence is a reading of 016, which does not say in so many words that a failed probe does not stop the others; section 12 names it for 220. The message is the one of 5.4. A code for a step without a `probe`, and a code under another space or another workflow name, is not read; hooks and notifications have no probe. `[shown]`
- CK8. The report depends on the text, the space, the source root, the word about probes and the seed, and on nothing else but the time zone database of the machine for a text that names a zone (GE6); not on the caller. The same request against the same state gives the same bytes. `[frozen: 016, B26]`
- CK9. `workflow_check` answers 200 with the report of its `yaml`, its space and its `source_root`, with probes. It changes nothing: `snapshot()` after it equals `snapshot()` before it, whatever the report says. `[frozen: 016, section 7, the row of the command]`
- CK10. So after GE2 the command has no error. It is never answered `not_found` for a workflow, whether or not the space has one of the `name` of the file; never `invalid`, also for a text that is no workflow at all; and never `conflict`: it works alike in a folder-managed and in an API-managed space. `[frozen: 016, section 7, the row of the command; B24, the last sentence]`

### `workflow_apply`

In these statements a workflow *exists* in a space when the state has a record for it there (154, “The workflow commands”); *the name* is the `name` of the file that CK1 read; and `hash` is `ContentHash::of(yaml.as_bytes())`.

- AP1. In a folder-managed space the answer is `conflict`. The text of the request is not read and no workflow is looked for: the answer is `conflict` also for a text with faults, for a workflow that does not exist, and with any `base_version`. The message names the space. `[frozen: 016, B24]` It is the first text of 5.4, whatever the request holds besides its space. `[shown]`
- AP2. Otherwise the report of the `yaml`, the space and the `source_root` of the request is made, without probes. When it has a finding, the answer is the error `report.refusal()`, whatever `base_version` is and whatever is accepted, also when the text is byte for byte the accepted one. So `workflow_check` with the same three members gives every finding of it, and a probe never refuses an apply. `[frozen: 016, B25, B29 and B30, the last sentence]`
- AP3. The workflow of the command is the one of the request’s space with the name of the file. The request names no workflow. `[frozen: 016, B29 and Q15]`
- AP4. With `base_version` equal to `Some(n)`, the answer is `conflict` unless the workflow exists and its accepted version is `n`. So it is `conflict` for every `n` when the workflow does not exist, also right after a delete, and for 0. The message names the workflow and `n`, and the accepted version when there is one. Without `base_version` nothing is compared. `[frozen: 016, B30]` The message is the second or the third text of 5.4. `[shown]`
- AP5. A new version: the workflow does not exist, or its accepted hash is not `hash`. The state gets the text, byte for byte, and this record for the workflow, in the place of what it had:

  ```rust
  AcceptedWorkflow {
      format: FormatVersion::V1,
      space, workflow: name,
      version,
      hash,
      accepted_at: clock.now(),
      accepted_by: Actor::User { name: /* the name of the caller */ },
      through: AcceptedThrough::Apply,
      source_root: /* the source_root of the request, None when it has none */,
      source_file: None,
  }
  ```

  `version` is one more than the accepted version when the workflow exists, and 1 for a workflow that never existed in the space. Only the accepted hash counts: a text that was accepted two versions ago is a new version again. `[frozen: 016, B31, case 1]` For a workflow that does not exist and for which the state holds a removed version, `version` is one more than that number (111, D8 and RM6); the removed version itself stays as it is. When the number that would be counted on from is 4 294 967 295, the answer is `conflict` with the fourth text of 5.4, and nothing is changed. `[shown]`
- AP6. The same file: the workflow exists and its accepted hash is `hash`. The record keeps its version, its hash, `accepted_at`, `accepted_by` and `through`, and its `source_root` becomes that of the request, also when the request has none. The text stays. When the request has the source root of the record, nothing changes. `[frozen: 016, B31, case 2]` A `source_file` of the record stays as it is (111, AC5). `[shown]`
- AP7. The answer is `WorkflowApplyResponse::new(space, name, previous, accepted)`, where `previous` is `AcceptedVersion::new` of the record before the command, or `None` when the workflow did not exist, and `accepted` the same of the record after it. So the outcome is `created` for AP5 when the workflow did not exist, also when it existed once and was deleted; `replaced` for AP5 otherwise; and `unchanged` for AP6. `[frozen: 016, B31]`
- AP8. An apply changes nothing but the record and the text of its one workflow. The paused state of that workflow stays as it is, so a workflow that is replaced while it is paused is still paused; every other workflow, a workflow of the same name in another space, and every value of a space stay. `[frozen: 016, B31; the concept, “the paused state is stored in the data root, not in the YAML”]` A paused state that the state holds for a name without a record (154, A10) becomes the paused state of the workflow that an apply creates under that name. `[shown: 111, AC11]`
- AP9. From the answer on, the eight commands of 154 answer for the workflow as for a seeded one with that record and that text: `workflow_list` holds it, `workflow_show` gives the text byte for byte with the definition that `pero_workflow::parse` reads from it, and `workflow_pause` and `workflow_resume` find it. `[frozen: 016, B23 and B31]`
- AP10. The command is never answered `not_found` for a workflow: a name that the space does not have is created. `[frozen: 016, section 7, the row of the command]` It keeps no audit trail and nothing outside the state of the stub. `[shown: D7, A8]`

### `workflow_delete`

- DL1. In a folder-managed space the answer is `conflict`, whether or not the workflow exists: no workflow is looked for. The message names the space. `[frozen: 016, B24]` It is the first text of 5.4, the same as for an apply and whatever workflow the request names. `[shown]`
- DL2. Otherwise, when the workflow does not exist in the space of the request, the answer is `not_found`, with a message that names the workflow. A workflow of that name in another space does not count, and neither does a paused state without a record: it is still there afterwards, as GE3 says. `[frozen: 016, section 7, the row of the command; 013, B6 and 5.3]` The message is the fifth text of 5.4, which names the space too: the one that `workflow_show` gives for the same workflow (154, W5). `[shown]`
- DL3. Otherwise the record, the text and the definition of the workflow are removed, and the answer is `WorkflowDeleteResponse { space, workflow, deleted }` with `deleted` equal to `AcceptedVersion::new` of the record that was removed. `[frozen: 016, B32]`
- DL4. From the answer on the workflow does not exist: `workflow_list` does not hold it; `workflow_show`, `workflow_pause`, `workflow_resume` and a second `workflow_delete` answer `not_found` as 154, W5 and DL2 say; and an apply of that name has the outcome `created`, with no `previous`. `[frozen: 016, B31 and B32]`
- DL5. The state then holds the version of the removed record as the removed version of the workflow, in the place of an earlier one. `[shown: 111, D8]`
- DL6. The paused state of the workflow is removed with it. `[shown: 111, A5]`
- DL7. A delete changes nothing else: every other workflow with its paused state, a workflow of the same name in another space and every value of a space stay. `[frozen: 016, B32]` So do the codes of `probe_exit`, those of the deleted workflow included. `[frozen: the interface of this task]`
- DL8. The command is never answered `invalid`: the accepted file is not checked, so a workflow whose file the space would refuse today is deleted like any other. It is answered `conflict` only by DL1. `[frozen: 016, section 7, the row of the command]`

## 7. What the stub keeps of each rule, and what it cannot

| Rule | In the stub |
| --- | --- |
| 013, B5 and B6 | Kept (GE2, GE3) |
| 016, B24 | Kept (AP1, DL1). The wording of the message is the example of the rule |
| 016, B25 | Kept (CK1, CK6, CK7, AP2) |
| 016, B26 | Kept between the commands (CK4). Within layer 1 the order is 101’s, by its own code. Within one command of layer 2 the order is 220’s; the stub has one of its own (*shown*) |
| 016, B27 | `commands`, its order and the rule for `./` without a source root are kept. A path is a text: the stub knows one apps root and no folder, so a working directory that does not exist, is a file or cannot be entered is never a finding |
| 016, B28 | The form is kept. The stub holds no value of a secret. A probe finding names the step and an exit code; a real probe can also end by a signal or a timeout, which the stub does not model |
| 016, B29 | Kept (AP2, AP3) |
| 016, B30 | Kept (AP4). “One step” holds because a command runs under one lock (GE4) |
| 016, B31 | Kept (AP5 to AP7). “Runs that were started before the command keep the copy they started from” is owed by 151: this stub has no run |
| 016, B32 | Kept for the eight commands of 154 and for apply (DL3, DL4). `run_start` after a delete, the schedule, the runs under way and the history are owed by 151 |
| 016, B37, B42, B43, the names of layer 2 | Kept: the check uses the lookups of 154, Q6 to Q8 (CK4) |
| The concept, layer 2: folders, programs in `PATH`, schema files | Not kept: never a finding (CK5). 220 |
| The concept, layer 3: the step’s environment, its secrets, a short timeout | Not kept: no process (CK7). 220 |
| 111, D8, A5 and AC11 | Followed, *shown* (AP5, AP8, DL5, DL6) |
| 111, the audit trail (D14, RM2) | Not kept: the stub has none (D7) |
| 154, M3 | Kept by the code of the stub. Layer 1, which is `check_bytes` by 154’s own note for 156, reads the time zone database of the system for a text that names a zone other than `UTC` (GE6; 102, X2) |
| 016, B38 to B41 | Owed by 155 (D15) |

## 8. The unit tests of `pero-api`: what code review 1 of 154 left

Three P3 findings of that review are about test code of this crate that 154 did not have to change. This task closes them.

- UT1. No unit test of `pero-api` awaits `Client::post`, `Client::call` or `pero_api::cli::run` outside the helper `bounded` of `crates/pero-api/src/tests.rs` (154, T1; its code review 1, finding 1; 154, A16). A wait of a test on `connect`, `accept` or `readable` of a socket that the test itself made, and on `Listener::bind`, stays as it is: the review found that none of them can stand still. No bound reads a time, and `MAX_PASSES` keeps its value unless the measurement of 154, T3, made again, asks for more.
- UT2. A unit test of `pero-api` that cannot run as the user id 0 reports the skip through one helper of `crates/pero-api/src/tests.rs`, `skipped_for_root(test: &str, why: &str) -> bool`, which the three tests of `tests/socket.rs` and the one of `tests/server.rs` call before they prepare anything. For the user id 0 it writes the line `<test>: skipped for the user id 0, <why>` directly to `std::io::stderr()`, which the test harness does not capture, and returns `true`; a write that fails is a panic. For every other user id it writes nothing and returns `false`. The skip is taken for the user id 0 and for nothing else: for every other user the test runs, and a preparation that fails is a failure of the test and never a skip (154, code review 1, finding 2; 134, code review 1, finding 6). The two reasons are the ones the tests give today: `which no mode keeps out` and `which a listener admits whatever user id it holds`.
- UT3. No unit test of `pero-api` calls `eprintln!`, `println!` or `dbg!`, and no comment says that one place alone prints (154, code review 1, finding 3).
- UT4. The unit tests of this task wait for nothing: they call `Handle::handle` or `Commands::dispatch` and use no socket (154, T5).

## 9. Dependencies

None is added. `pero-api` has `pero-access`, `pero-contracts`, `pero-platform` and `pero-workflow` already (154, section 9), and the three commands need nothing else: `check_bytes`, `FileCheck` and `parse` are in `pero-workflow`. `crates/pero-api/Cargo.toml`, the root `Cargo.toml` and `Cargo.lock` do not change. `pero-config` is not added: `resolve_workdir` asks the file system (D5). The acceptance crate needs no change of its manifest: it has `pero-api`, `pero-contracts`, `pero-platform`, `serde_json`, `tempfile` and `tokio`, and `pero-workflow` under `[dev-dependencies]`.

Nothing of this reaches the binary: no file of the crate `pero` names the stub (154, M2).

## 10. Files this task may touch

The developer:

- `crates/pero-api/src/stub.rs`, or a folder `crates/pero-api/src/stub/` in its place, with the doc comment of the module, which lists the commands that are served.
- `crates/pero-api/src/lib.rs`: the doc comment of the crate only, where it speaks of the stub.
- `crates/pero-api/src/tests/stub.rs`: the unit cases of this task, and the unit cases 60 to 62 of 154 rewritten for eight commands that are not served and eleven that are.
- `crates/pero-api/src/tests.rs`, `crates/pero-api/src/tests/server.rs` and `crates/pero-api/src/tests/socket.rs`: section 8 and nothing else.
- `tasks/156-api-stub-apply/notes.md`.

The acceptance test author:

- `tests/acceptance/tests/api_stub_apply/` (new): one test target, `api_stub_apply`, with a `main.rs` that lists its modules and with helpers and values of its own. No file of it is taken from another target by a `#[path]`.
- `tasks/156-api-stub-apply/notes.md`.

Not touched: `crates/pero-api/Cargo.toml`, `crates/pero-api/src/server/`, `client.rs` and `cli.rs`; every file of every other crate; `Cargo.toml` and `Cargo.lock`; `tests/acceptance/src/` and `tests/acceptance/Cargo.toml`; and the frozen tests of every other task, `tests/acceptance/tests/api_stub/` and `tests/acceptance/tests/api_server/` among them.

What changes in merged specifications and frozen tests: no text of either. Three statements of 154 are read with this task from its merge on:

1. N1 and N2 no longer hold for the three commands, as 154, N3 and 5.6 arrange.
2. The second sentence of V3 (“differs from the seed only by what W7 records”) is read with GE5, as 154, 5.6 arranges (“keeps V3: `snapshot()` equals the seed as long as no command has changed the state”).
3. M3 (“reads and writes no file, reads no environment variable, and takes the time only from the clock”) is read with GE6: it holds for the code of the stub, and not for the lookup of a zone inside `check_bytes`. No sentence of 154 arranges this one in so many words. It follows from two merged texts together: 154, section 12, the note for 156, which makes layer 1 `check_bytes`, and 102, X2, which says what `check_bytes` reads since 102. The main session may want a line for it in the backlog of 154; no frozen case of 154 depends on it, because no command of 154 calls `check_bytes`.

The unit cases 60 to 62 of 154 name eleven commands and are rewritten; they are of kind U and were written to be changed (154, `test-cases.md`, the last section).

## 11. Split

None (D14). The task stays one pull request, and the board needs no new line. Section 12 has one suggestion for later, which is no task yet.

## 12. Notes for other tasks

The main session passes these on.

- **The main session.** No split and no new task. 155 depends on this task as the board has it. 023 touches nothing here (D15). 157 and this task change the same three test files of `pero-api` (the note for 157 below): whichever of the two is merged second updates its branch first. M3 of 154 is read with GE6 from the merge of this task on (section 10). One suggestion: when 220 and 221 are designed, each names the texts and the order that the stub shows differently (5.4, CK3, CK4, AP5, DL5, DL6), and one small task of `pero-api` then brings the stub into line. It changes unit tests only.
- **155.** Three private pieces of this task are yours to reuse. (1) The report without probes is “the rest of layer 2” of 016, B39, with the root of the file as the source root. (2) The removal of a workflow is DL3 and DL5 without DL6: a removal by the reload keeps the paused state (111, A5), so keep the forgetting of the paused state out of the function that both use. (3) A record that follows its file (016, B39, step 3 (b)) is AP6 with a `source_file`. The check across files that name one workflow is yours alone (016, A46). A version after a removal by the reload counts on from the removed version like one after a delete. Layer 1 of a reload reads the time zone database of the machine for a file that names a zone, as here (GE6): a file that a case of yours means to pass names no zone or `UTC`. Your part of unit case 50 is the row of `daemon_reload`. Nothing of 016, B38 to B41 is frozen by this task.
- **151.** An apply and a delete of this task touch no run. When the seed has runs: a delete leaves them and their history (016, B32), a run that was started before an apply keeps its copy (016, B31), and `run_start` of a deleted workflow is `not_found`. These tests are yours.
- **152, 153.** How to reach each answer:
  - Seed an API-managed space with `Seed::space(space, ManagedBy::Api)` and the caller as a member of it.
  - A report with a finding of each kind: a text that is no workflow for layer 1; a `vars` entry, a secret or a pool that the seed does not give the space, or a working directory that starts with `./` in a request without `source_root`, for layer 2; `Seed::probe_exit` with a code other than 0 for layer 3.
  - The two conflicts of an apply: a space seeded with `ManagedBy::Folder`, and a `base_version` that is not the accepted one.

  What your acceptance cases may not rest on is F2 of this specification, whole, because every item of it is the stub’s model and not the daemon’s answer. The design reviewers of 152 and 153 check the kind A cases against this list:
  - no literal message of 5.4: a finding of the layers `environment` and `probe`, a `conflict`, and the `not_found` of a delete. Take the message from the answer of the stub;
  - on `invalid`, compute `refusal()` from the report that the stub answered for the same request. The contract words the frame of that message; the finding inside it is the model’s for layer 2;
  - no whole `workdir`: only that it is there or not, and how it starts;
  - no count of the findings of layer 2 for one name or one command, and no order of the findings of one command;
  - no version and no paused state of a workflow after a delete, and no answer for a version without a successor;
  - no comparison of two answers of the stub with each other, except where F2 names a rule;
  - a report of the stub never lists a notification command of a space default (A14), and never has a finding about a folder, a program or a schema file.

  And one caveat about the machine: `workflow_check` and `workflow_apply` judge a text that names a zone other than `UTC` against the time zone database of the machine that runs the test (GE6; 102, A9 and A11). The example file of 016, `YML` of the stub tests, names `Europe/Warsaw`: it passes layer 1 only where the machine has the database, and it fails layer 2 in a space without its names. A text that a test means to pass names no zone or `UTC`, unless the test is meant to depend on the database; `NIGHTLY` of `test-cases.md` has the steps of that file and no schedule, and it gives the first report of 016, `Ex19`.
- **157.** Section 8 of this task changes `crates/pero-api/src/tests.rs`, `crates/pero-api/src/tests/server.rs` and `crates/pero-api/src/tests/socket.rs`: the waits of UT1, and the helper `skipped_for_root`, which moves to `tests.rs` and gets a second argument (UT2). You are a server task of the same crate and likely to change the same files. Whichever of the two tasks is merged second updates its branch and resolves the three files; a new test of yours that cannot run as the user id 0 uses the helper of UT2, and a new wait on a call of the product is bounded as UT1 says.
- **160, 161.** Nothing new: the three commands are not read-only, and `pero ui` does not forward them. `Seed::removed` and `APPS_ROOT` are not visible from your crate.
- **220.** The stub shows a layer 2 that knows names and texts only (CK3 to CK5) and a layer 3 that is an exit code (CK7).
  - Frozen here, by 016: the layers and their order (B25); a finding of a variable has no `step`, and one of a secret, a pool or a working directory has the key of its command (B26, B27); a message holds the offending name or text (B28); a working directory that starts with `./` in a request without a source root is a finding of its command (B27).
  - Frozen here as a reading of 016 (CK7; cases 13 and 14): every probe is run, also the probe of a step that needs a step whose probe failed, and each that fails gives exactly one finding, in the order of the steps. 016 says “with its probes, and answers when they have ended” and does not say in so many words that a failed probe does not stop the others. If you decide otherwise, raise it with the contracts owner first: cases 13 and 14 then change through a specification review of this task.
  - Shown only: the wording, the order of the findings of one command, whole paths, and that folders, programs and schema files are never a finding. When you fix them, say so in your notes for the stub (the suggestion above).
- **221.** The stub models your two commands in memory.
  - Frozen here, by 016: the order B24, B29, B30, B31; an apply of the accepted bytes that fails the check is `invalid` (AP2: B29 is unconditional, and B31 opens with “an apply that B24, B29 and B30 let through”); the message of a `conflict` names the space, or the workflow, `n` and the accepted version; a built-in workflow is replaced and deleted like any other. And by 013, 5.3: the message of the `not_found` of a delete names the workflow (DL2).
  - Shown only: the number after a removal and the paused state after a delete, where the stub follows 111; the code for a version without a successor, `conflict` (D10); the wording of the conflicts and of the `not_found` of a delete.
- **210, 131.** The seed of the stub still accepts a file whose schedule never fires or names an unknown zone, and a space with an unknown zone; the lists then show what `ScheduleStatus::new` computes (016, B34), which can be `active` for a schedule that cannot run (102, integration 1, item 5; 102, A11). What a daemon shows for such a workflow is yours with the contracts.
- **300.** Nothing new. Keep 154, M2: no file of the crate `pero` names `pero_api::stub`.
- **The contracts owner.** Nothing is asked. 016 leaves open what a delete does with the paused state and the last interval; 111, A5 has the question for the person, and A6 and A16 below repeat it with its other half. If 220 reads the probes otherwise than CK7 (the note for 220), the question comes to you.

## 13. Assumptions

Recorded in `docs/open-questions.md`, section `156-api-stub-apply`, with the same numbers. A6 and A16 are marked there for the person: they are the two halves of one question. The entries for the person at the end of that section name what needs no decision.

- A1. Layer 1 of the stub is `pero_workflow::check_bytes`, which reads the time zone database of the machine for a text that names a zone. Layer 2 is a model: the variables, the secrets and the pools of the seed, and the working directory as a text. Folders, programs and schema files are not judged, and the seed has no folders, against the note of 154 for this task, because 220 is not designed.
- A2. The stub has one apps root, the constant `/srv/pero/apps`, and every folder exists for it. A later task may add folders to the seed; a seed without them keeps this default.
- A3. A probe is an exit code of the seed, by space, workflow and step; without one it passes. The stub starts no process and answers a check at once.
- A4. The texts of the findings of layers 2 and 3, of the conflicts and of the `not_found` of a delete are copies of the wording of 016, 134, 111 and 154, held by unit tests only.
- A5. The version of a name that returns after a delete counts on (111, D8). The seed holds the number, and only code of the crate can set it (`removed`). No frozen test fixes it.
- A6. A delete forgets the paused state of its workflow (111, A5). A delete that is answered `not_found` leaves a paused state without a record where it is.
- A7. `Stub::new` still reads a seeded file with `parse` alone: a seed may hold an accepted file that layer 1 refuses today.
- A8. The stub keeps no audit trail.
- A9. A new version after 4 294 967 295 is answered `conflict`.
- A10. The stub does not judge the time zone of a space, also not for a workflow that names none.
- A11. The acceptance tests are a new target, `api_stub_apply`, with helpers and values of its own.
- A12. The three P3 findings of code review 1 of 154 about the unit tests of `pero-api` are closed in this task.
- A13. The task is one pull request, with no split and no new dependency.
- A14. A space of the stub has no default notifications, so the notification commands of a report are those of the file.
- A15. The two new functions of the seed are checked by nothing: `Stub::new` keeps its seven checks, and `SeedError` its seven variants.
- A16. An apply touches no paused state (111, AC11). So a workflow that is replaced while it is paused stays paused, which the concept fixes; and a paused state that is left for a name without a record becomes the paused state of the workflow that an apply creates under that name (AP8), which nothing fixes.
