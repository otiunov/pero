# 016-contracts-api-workflows-daemon: specification

Design pass 1, iteration 2. It resolves `design-review-1.md`; `notes.md`, “Design, iteration 2”, says what was done for each finding. No decision, statement, rule, assumption, example or test case has a new number. New are the assumptions A46 to A49, the example `Ex27` and the test cases 170 to 204; rules B38 to B41, the rules of the reload, are written out again.

Task 023-contracts-reload-faults added three things to the rules of the reload, without a change of a type or of the wire format: a workflow whose file lies below a path that the reload rejected is not removed; a path that the reload cannot read is a rejected path with an entry of its own; and a space that the reload cannot read is left as it is and has one `rejected` entry, in an answer that is a success. Changed for it: six comments in the code block of section 5.6; and in section 7 the first paragraph, the row of `daemon_reload` in the table of the daemon commands, and B38 to B41. The old and the new text of each stand in sections 4 and 5 of `tasks/023-contracts-reload-faults/spec.md`, and the cases 205 to 221 of kind B in its `test-cases.md`. This file holds the new text, and it holds from the merge of 023. Decision D43 and the assumptions A41 and A48 say the rules in short, as 016 took them; where they say less than B38 to B41, the rules hold.

Task 030-contracts-reload-open-points closed five open points of the reload. One type changed: `file` of a `ReloadedFile` is an `Option<String>`, absent in the `removed` entry of a workflow whose record names no file and present in every other entry. The rules now cover a record without a `source_file`, say how the text of an unreadable path is written and what lies below the folder `/`, and reject a file for whose workflow there is no next version number. Changed for it: in the code block of section 5.6 the comments of `ReloadedFile`, of its members `space`, `file` and `workflow`, and of `files`, and the type of `file`; the paragraph after that block; M4; the row of `ReloadedFile` in the table of J1; and in section 7 the first paragraph, B38, B39 and B40. The old and the new text of each stand in section 7 of `tasks/030-contracts-reload-open-points/spec.md`, and the cases 222 to 241 of kind B in its `test-cases.md`. This file holds the new text, and it holds from the merge of 030. `Ex23` and `Ex27` are unchanged: an entry with a file is written as before.

This task continues `tasks/013-contracts-api/spec.md`, called “013” below, and keeps its numbering: decisions go on from D25, assumptions from A23, rules of section 7 from B21, examples from `Ex13`, and the statements of a letter that 013 already has go on from its last number (G4, C8, H4, Q10, K7, X7). “B2” or “statement R5” without another task named is a rule or a statement of 013 when its number is below these, and one of this specification otherwise.

## 1. Scope

Board line: “Split from 013 by its design (approved in design review 2). On the frame of 013: requests and answers of the workflow group (list, show, workflow schema, check, apply, delete, pause and resume of the schedule) and of the daemon group (load and pools, reload, secret names, space variables); their commands in `COMMANDS`; the backend traits; the rules for what these commands do.”

The task is not split (decision D25). It adds to `pero-contracts`, in the folder `src/api/`, on the frame that 013 built:

- the workflow command group, eight commands: list, show, the workflow schema, preflight check, apply, delete, pause and resume of the schedule;
- the daemon command group, four commands: the status of the daemon with its load, its pools and the spaces of the caller; reload; secret names; space variables;
- the twelve commands appended to `COMMANDS`, and the names `WorkflowBackend`, `DaemonBackend` and `Backend` for what a backend handles;
- the rules for what these commands do, in section 7, in the form of section 7 of 013.

The list was checked against the command table of the concept (“API and MCP”): its workflow row is “list; show; preflight check; apply, change or delete (API-managed spaces); approve or reject a draft (second wave); pause and resume the schedule”, and its daemon row is “load and pools; reload files; advise limits (second wave); secret names; space variables”. Apply and change are one command (D38). The workflow schema command is the one that 013 decided (its D22). The two second-wave entries have no command.

Who uses it:

| Task | Uses |
| --- | --- |
| 150 | The twelve commands and `Backend` for its stub engine; the rules of section 7, which its stub keeps and its tests cover |
| 152, 153 | The request and answer types; the twelve entries of `COMMANDS` with their schemas, for the MCP tools; `daemon_version` |
| 161 | `WorkflowSummary`, `WorkflowDetail`, `DaemonStatus` as JSON, for the pages of workflows and spaces |
| 210, 211 | `ScheduleStatus::new` as the one decision whether a workflow runs on its schedule; the rules for pause and resume; `StepLoad` |
| 220, 221, 222 | `CheckReport` and its parts; the rules for check, apply, delete and reload |
| 111, 131, 132 | The rules of section 7 for what the list, the show command, the space variables and the secret names answer |
| 300 | `Backend`; the rule for a command without a space (B21) |

Answers to the notes that were passed to this task:

| Note | Answer |
| --- | --- |
| From 011, design review 1: the workflow schema must be served to users | `workflow_schema`, a read-only command of the workflow group with no inputs; its answer is `WorkflowSchemaResponse`, which holds `pero_contracts::workflow::workflow_schema()` (D36, statement O5, `Ex25`). 150 serves it, 152 prints it, 153 offers it to agents (section 11) |
| From the 013 design: how does a client learn which spaces exist | `daemon_status` answers with the spaces in which the caller has a level, and for each the level, the management mode, the parent, the time zone, the schedule default and the pools (D30, B37, `Ex22`) |
| 013, design review 1, finding 4: no general rule for a command whose `space()` is `None` | Rule B21: such a command is about every space in which the caller has at least `C::LEVEL`, and about no other. B9 of 013 is this rule for `run_list` (D29) |
| 013, design review 1, finding 12: a client and a daemon of different builds fail without saying why | `DaemonStatus::version`, which B35 keeps a string member in every build, and `daemon_version`, which reads it from a body that the client cannot read strictly (D31, statement M3, the note for 152) |
| 013, design review 1, finding 16: must 111, 131 and 132 depend on 016 | 111 and 131 get 016 in “Depends on”; 132 reaches it through 131. The “Board” paragraph of section 11 gives the rule and applies it to every task that keeps a rule of section 7 |
| 013, code review 1, finding 1: the unit test that compares the whole of `COMMANDS` with the seven run commands | This task changes that test to compare the first seven entries (section 4, statement X10, case 162). No frozen acceptance test of 013 fixes the number or the list of commands (section 4), so none has to change |
| 013, code review 1, finding 4: the comment of `COMMANDS` points to a table its reader does not have | The comment is reworded and the module documentation gets the table of the nineteen commands (section 4, statement X11). The comment of `ErrorCode` is not touched by this task |
| The backlog table of design review 2 of 013 | Findings 4, 12 and 16 are answered above. Finding 13 (the names `Command` and `Handle`): kept. Finding 20 (four wordings of the “Contracts” passage): this task does not change `CLAUDE.md`, so it stays in the backlog |
| Secret values never appear in an API answer | `secret_names` answers with names only (B42); a finding and an error message never hold a secret value (B28) |
| Nothing from the second and third waves | No command for drafts, for advice, for statistics or for comparing runs; no token and no level beyond the three; the members of later features are rejected (statement Q15) |

Out of scope:

- The HTTP server, the stub engine, the CLI, the MCP bridge and the dashboard: 150 to 153, 160 and 161.
- What a command does inside the daemon: the state store (111), the configuration (131, 132), the access check (140), the scheduler (210, 211), the preflight check, apply and reload (220 to 222), the assembly (300). Section 7 fixes what a client can rely on.
- A command for `pero prune` and one for `pero install`: the command table of the concept has none. `pero prune` is a command of the same binary that a step of the system workflow runs, and `pero install` sets up the service; neither is a client of the API (assumption A44).
- A command that reads or changes the settings of the daemon or of a space, and a command that reads the audit trail (A13 of 013, A44).
- Everything of the later waves: drafts with approval, `advise`, duration statistics, comparing two runs, tokens, the runner and the draft level, the network port, the workflow editor.

## 2. Decisions

A decision that the concept does not cover is an assumption: it has a number from section 12 and an entry in `docs/open-questions.md`. Every value that this specification states was checked against a throwaway implementation of the whole interface, on the pinned toolchain (see `notes.md`).

| # | Decision | Choice and reason | Follows from |
| --- | --- | --- | --- |
| D25 | No split | Twelve commands of plain data types, nine small functions that build or order an answer, and no new protocol function. The prototype adds about 1000 lines to the module, comments included; 013 merged about 1700 in one pull request | `CLAUDE.md` “Main session and the board” (a task fits one pull request) |
| D26 | The commands | `workflow_list`, `workflow_show`, `workflow_schema`, `workflow_check`, `workflow_apply`, `workflow_delete`, `workflow_pause`, `workflow_resume`, `daemon_status`, `daemon_reload`, `secret_names`, `space_vars`. A name is the last part of the path and the name of the MCP tool, so it says what the command is about: the two commands about a space are not named after the daemon | Concept “API and MCP” (the command table). Assumption A23 |
| D27 | Levels | Every read-only command needs `reader`, and every other command `member`. The concept names apply, check and pause for a member; delete, resume and reload are changes of the same kind. No command needs `administrator` as its level: an administrator is who has a level in every space, the system space included, and the settings of the daemon have no command | Concept “Access to spaces” (“Reader: sees the space, its history and logs. Member: everything inside the space, that is, run, apply, check, pause, cancel. Administrator: all spaces and the daemon settings”). Assumption A24 |
| D28 | `workflow_check` is not read-only | The command accepts nothing and records nothing, but it starts the probe commands of the file it is given: commands that the caller wrote, run as the operating system user of the daemon with the secrets of the space. `READ_ONLY` is what `pero ui` forwards and what an MCP client may call without asking, so it is `false`, and the comment of `READ_ONLY` now says “and starts no process” (section 4) | Concept “Preflight check” (layer 3), “UI” (the dashboard is read-only); 013, decision D4. Assumption A25 |
| D29 | A command without a space | One rule, B21: when `space()` is `None`, the command is about every space in which the caller has at least `C::LEVEL`, and about no other. It never answers `not_found` or `forbidden` for want of a space: a caller with that level nowhere gets the answer that a daemon without spaces would give. What belongs to no space, such as the workflow schema, is the same for every caller. The access check of 140 then has one more case and no command has a rule of its own | `CLAUDE.md` “Design rules” (“The daemon acts only within the spaces the caller has access to”); 013, decision D6 and rule B9. Assumption A26 |
| D30 | How a client learns the spaces | From `daemon_status`: one entry for every space in which the caller has a level, with the level. The entry also holds what a client needs before it calls another command: who owns the workflow files (apply and delete need `api`), the parent, the time zone of a schedule that names none, whether schedules are on by default, and the pools. The parent is named only when the caller has a level in it too | Concept “Spaces and sources”, “Space inheritance”, “Pausing a workflow” (space default), “Time zones”; 013, decision D6. Assumption A27 |
| D31 | The version of the daemon | `DaemonStatus::version`, a text. Rule B35 promises that every build that serves `/v1/` reads a request of `daemon_status` that has no body and answers it with an object that has this member as a string, and `daemon_version` reads it from the body without the rest. So a client whose strict read fails can ask a daemon of any build for its version and say that the two differ. Which text the version is, is decided where the binary is built (300) | 013, assumption A16 and the note for 152. Assumption A28 |
| D32 | What a workflow looks like in an answer | Views, as in 013 (its D12): `WorkflowSummary` for a list and `WorkflowDetail` for one workflow, built by functions of this module from the documents the daemon keeps (`state::AcceptedWorkflow`, `state::PausedState`) and the workflow file as it was read (`workflow::Workflow`). The accepted version with who accepted it, when and through what is `AcceptedVersion`; it is part of every summary, and the answers of apply and delete hold it too. This is how the audit record of who changed a workflow is read in the first version | Concept “API and MCP” (only the daemon knows the file layout), “Workflow version”, “Access” (“History records who started or changed a workflow”); 013, assumption A13 |
| D33 | Whether a workflow runs on its schedule | One function, `ScheduleStatus::new`, takes the schedule of the file, the paused state and the default of the space and gives `paused` and `active`. The scheduler (210) and the answers use the same function, so they cannot disagree. `paused` is what holds now, also when no command was given and the default of the space decides; `changed` says who gave the last command and when, and is absent in that case | Concept “Pausing a workflow” (“A workflow runs on schedule only if the YAML field enabled is true and the workflow is not paused”; the space default). Assumption A31 |
| D34 | The show command | `summary`, the `definition` as the daemon read it, and `yaml`, the text of the accepted copy. A client needs the definition without a YAML reader of its own: the CLI turns the text of an option into a parameter value from the parameter definitions (013, D14), and the dashboard draws the steps. An agent needs the text, because it changes the file and sends it back with the version it read | Concept “Workflow parameters” (“an agent sees them through MCP”), “Agents working at the same time” (“An agent working through MCP reads the workflow first and sends it”). Assumption A30 |
| D35 | The workflow list | Not paged, with one filter, the space, in the order of the spaces and then of the names. The concept expects about a hundred workflows on a machine, and a summary is a few hundred bytes. The list says nothing about runs: the last runs of a workflow come from `run_list`, and the list does not say when a workflow runs next | Concept “Resources and concurrency” (“about a hundred workflows on a machine”). Assumption A29 |
| D36 | The workflow schema | `workflow_schema`, read-only, no inputs, the same answer for every caller: `WorkflowSchemaResponse` with the schema of `workflow::workflow_schema()` | 013, decision D22 and assumption A17 |
| D37 | The check | The request carries the text of the file, because the check “tests a workflow before it is deployed”, and optionally the root of the clone it belongs to. The answer is a `CheckReport`: the layers that were run, the findings, and every command with the working directory it resolved to. A layer is run only when the layers before it found nothing, and the probes are always part of the command. A file with faults is a success of the command: the faults are its answer. The command works in both management modes | Concept “Preflight check” (the three layers; “Probes run only when pero check is called”), “Spaces and sources” (“pero check and the run view show the full path each step resolved to”). Assumptions A32, A33 |
| D38 | Apply | One command creates and changes. The name of the workflow is the one the file gives. `source_root` is the path of the clone that `pero apply` sends; `base_version` is the version the change is based on, and optional. The answer says what happened: the outcome, the accepted version after the command and the one before it, with who made the previous change and when. A file that fails layers 1 or 2 is refused with the code `invalid`; the error names the first finding and how many there are, because the error format of 013 has a code and a message only, and `workflow_check` with the same members gives the whole list | Concept “Agents working at the same time” (the base version; “the answer to every apply says what happened: which version was replaced by which, and who made the previous change and when”), “Spaces and sources” (source root), “Preflight check” (“pero apply runs the same layers 1 and 2 before it writes”). Assumptions A34, A36, A37 |
| D39 | Apply and delete in a folder-managed space | `conflict`, checked right after the access check and before anything else: the answer does not depend on the file or on whether the workflow exists. A client sees the mode in `daemon_status` | `CLAUDE.md` “Design rules” (“In a folder-managed space the API does not change workflow files”). Assumption A35 |
| D40 | Delete | Names the workflow and carries no base version. The accepted copy goes; runs that are under way finish, and the history stays. The answer names the version that was deleted | Concept “API and MCP” (the command table). Assumption A38 |
| D41 | Pause and resume | Two commands on one workflow, allowed in both management modes and for a workflow without a schedule. A pause of a workflow whose last command was a pause succeeds and records nothing, and the same for resume, as `run_cancel` does in 013. The answer is the summary of the workflow after the command | Concept “Pausing a workflow”; 013, assumption A21. Assumption A39 |
| D42 | Load and pools | `StepLoad` holds a limit, the steps that run and the steps that wait. `DaemonStatus::steps` is the global limit, counted over all spaces, and every space of the caller lists the pools that its steps may name, each with the load of the whole pool, since a pool is shared with the parent. The numbers show no name of another space. Whether a pool that the main configuration file gives to all spaces is one pool or one for each space is not decided here (B36) | Concept “Resources and concurrency” (global limit, pools), “Space inheritance” (“Pools are shared, not copied”), “Layout on disk and configuration” (the main file gives defaults for all spaces). Assumption A40 |
| D43 | Reload | Reads the workflow files of folder-managed spaces now: of one space, or of every space in which the caller is at least a member (B21). The answer lists every file that is not accepted as it is, with what the reload did: `accepted`, `rejected` with the findings, or `removed`. A rejected file is part of a successful answer, and it is listed by every reload until it is fixed, so an answer without a rejected file means that the folders and the accepted versions agree. The command does not reload the configuration. The rules are exact also when files and workflow names are not one to one (B39): several files of a space that name one workflow are all rejected, because the concept makes two workflows with one name a validation error; a file that was renamed or moved with its bytes unchanged keeps its version, and the record follows it; a rejected file changes nothing and removes nothing; and what the reload does never depends on the order in which it reads the files | Concept “How the daemon learns about changes”, “Preflight check” (gate on reload), “Workflow version” (a file that fails changes nothing), “Spaces and sources” (“Workflow names are unique within a space. Two workflows with the same name are a validation error”). Assumptions A41, A46, A47, A48 |
| D44 | Secret names and space variables | Two read-only commands on one space. `secret_names` gives the names a step of the space may name, those inherited from the parent included, and never a value. `space_vars` gives the variables with the values that a step of the space receives. Both need `reader`: a reader already sees the variables in the context of every run | Concept “Secrets” (“Through MCP an agent sees only the list of secret names”), “Parameters, context and variables” (space variables “are visible in the UI, through MCP and in the run context”), “Space inheritance”. Assumption A42 |
| D45 | JSON forms | As in 013 (its D18): every type rejects unknown members; a member that may be absent is an `Option`; every list, set and map of this task has the required form of “Contracts” in `CLAUDE.md`, because every one of them is in an answer, which only the daemon writes. No request of this task has a list, a set or a map. `WorkflowDetail::definition` is `workflow::Workflow`, which keeps its own forms inside the answer | `CLAUDE.md` “Technical decisions”, “Serialization”, “Contracts” |
| D46 | Schemas | Generated, as in 013 (its D19). Two keywords are added by hand: `pattern` for `source_root`, which must start with `/`, and `maximum` for `base_version` | `CLAUDE.md` “Technical decisions”, “JSON Schema” |
| D47 | The interface to the engine side | Nothing new in kind: `Handle<C>` once per command. `WorkflowBackend` and `DaemonBackend` name the two groups, and `Backend` names “handles every command of `COMMANDS`”, which is what the server of 150 and the assembly of 300 ask of an engine | 013, decision D9 |
| D48 | Changes outside the folder | None: no edit of `CLAUDE.md`, no manifest, no dependency (sections 3 and 9) | `CLAUDE.md` “Technical decisions”, “Dependencies” |
| D49 | The acceptance tests | In a folder of their own, `tests/acceptance/tests/contracts_api_workflows_daemon/`. The folder of 013 is frozen, and a test target is a folder with a `main.rs` that lists its modules, so a new file there would change a frozen file | `CLAUDE.md` “Tests” (the freeze). Assumption A45 |

## 3. Changes outside the folder

None. This task changes no workspace technical decision: `CLAUDE.md`, the root `Cargo.toml`, `Cargo.lock`, the manifests of the crates and `crates/pero-contracts/src/lib.rs` stay as on main. `tests/acceptance/Cargo.toml` already lists everything the acceptance tests use (section 9).

The passage on lists, sets and maps that 013 added to “Contracts” in `CLAUDE.md` holds for every type of this task as it stands (D45, statement J2); the table of section 3 of 013 grows by these members, all in the required form: `workflows`, `layers`, `findings` of `CheckReport` and of `ReloadedFile`, `commands`, `spaces`, `pools`, `files`, `secrets` and `vars`.

## 4. Layout and ownership

Task 016 owns `crates/pero-contracts/src/api/**` after 013, under rules K1 to K3 of the 010 specification.

- Every public name of section 5 is reached as `pero_contracts::api::<Name>`, for example `pero_contracts::api::WorkflowApplyRequest`. Nothing is re-exported from the crate root. How the code is split into files is the developer’s choice; submodules stay private.
- The module uses `state::AcceptedWorkflow`, `state::AcceptedThrough`, `state::PausedState`, `state::Actor` and `state::StepKey`; `workflow::Workflow`, `workflow::Schedule`, `workflow::PoolName`, `workflow::SecretName` and `workflow::VarName`; and the base types of the crate root.

Four things that 013 wrote are changed, and nothing else of its code is:

1. **`COMMANDS`** gets twelve more entries, after the seven it has (section 5.1).
2. **Three documentation comments in the code of `Command` and `COMMANDS`** are reworded, word for word as here. The comment of `READ_ONLY` becomes “True when the command changes nothing in the daemon and starts no process.” The comment of `LEVEL` becomes “The least level the caller needs in the space of the request. A request that is about no single space is about every space in which the caller has at least this level.” The comment of `COMMANDS` becomes “Every command of the API, group by group: the seven run commands, the eight workflow commands and the four daemon commands, in the order of the table of the module documentation.” The values of the seven run commands do not change: none of them starts a process, and B9 of 013 already is the rule that the new comment of `LEVEL` states.
3. **The module documentation** in `src/api/mod.rs` names both tasks as owners and gets: a table of the nineteen commands with the name, the request type, whether the command is read-only and the level, in the order of `COMMANDS`; rule B21 in the part on the order of the checks; and one part for the workflow commands and one for the daemon commands, each in the manner of the part “The run commands” (statement X11).
4. **One unit test** in `crates/pero-contracts/src/api/tests.rs`, `the_table_holds_the_seven_run_commands_in_order`. It builds `names` from the whole of `COMMANDS` and compares it with the seven run names, so it fails with the first appended command. The developer changes the line that builds `names` so that it takes the first seven entries, `COMMANDS.iter().take(7).map(|info| info.name).collect()`, and changes nothing else in that test: the comparison with the seven names and the checks of `CommandInfo::of::<RunShowRequest>()` stay (statement X10, case 162). No other unit test of the crate depends on the length of the table: in the prototype, with nineteen commands, this was the only one of the unit tests of `api` that failed.

The frozen acceptance tests of 013, the sixteen files in `tests/acceptance/tests/contracts_api/`, are not changed, and none needs a change. Three of them look at `COMMANDS`: case 11 takes the first seven entries and asks for “at least seven”; case 12 walks every entry and checks the form of the name, that no name occurs twice, and that `command` and `route` find it; case 13 needs `command` to be `None` for the texts `""`, `run`, `RUN_START`, `run_start ` with a space behind or before it, `/v1/run_start` and `probe`. The twelve names of this task keep all three, and no command is named `probe`, `plain`, `nope` or `run`. Compiled against the prototype with nineteen commands, 83 of the 85 frozen tests pass; the other two, cases 90 and 91, read `Cargo.toml` and `CLAUDE.md` by a path that the scratch copy does not have, and this task changes neither file (statement X9, case 164).

## 5. Interface

Everything below is public and lives in `pero_contracts::api`. The comments in the code blocks are the meaning of the items; the developer keeps them as documentation comments. For a request type and its members they are also the `description` of the published schema, so their wording is part of what an agent reads.

Derives:

- `CheckLayer`: `Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema`.
- `ApplyOutcome`, `ManagedBy`, `ReloadOutcome` and `StepLoad`: `Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema`.
- `WorkflowSchemaResponse`: `Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema`. It has no `Eq`, because `schemars::Schema` has none.
- Every other struct of this section: `Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema`. `WorkflowListRequest`, `WorkflowSchemaRequest`, `DaemonStatusRequest` and `DaemonReloadRequest` also derive `Default`.
- Every struct has `#[serde(deny_unknown_fields)]`. The four enums have `#[serde(rename_all = "snake_case")]`.
- `WorkflowSchemaRequest` and `DaemonStatusRequest` have no members and are declared with braces, `pub struct WorkflowSchemaRequest {}`: a struct declared without them would be written as `null` and not as `{}`.
- Members that may be absent, by the two rules of “Contracts” in `CLAUDE.md`: a member whose type is an `Option` is left out when it is `None`; every list, set and map of this section has the required form. No other member has a `serde` default. Statements J1 to J5 and Q10 to Q12 give the behaviour.
- No type is `#[non_exhaustive]`.

### 5.1 The commands

`COMMANDS` holds nineteen entries: the seven of 013, then these twelve in this order. The last column says what `Command::space` returns.

| `NAME` | Request type | `Response` | `READ_ONLY` | `LEVEL` | `space()` |
| --- | --- | --- | --- | --- | --- |
| `workflow_list` | `WorkflowListRequest` | `WorkflowListResponse` | `true` | `Reader` | `self.space.as_ref()` |
| `workflow_show` | `WorkflowShowRequest` | `WorkflowDetail` | `true` | `Reader` | `Some(&self.space)` |
| `workflow_schema` | `WorkflowSchemaRequest` | `WorkflowSchemaResponse` | `true` | `Reader` | `None` |
| `workflow_check` | `WorkflowCheckRequest` | `CheckReport` | `false` | `Member` | `Some(&self.space)` |
| `workflow_apply` | `WorkflowApplyRequest` | `WorkflowApplyResponse` | `false` | `Member` | `Some(&self.space)` |
| `workflow_delete` | `WorkflowDeleteRequest` | `WorkflowDeleteResponse` | `false` | `Member` | `Some(&self.space)` |
| `workflow_pause` | `WorkflowPauseRequest` | `WorkflowSummary` | `false` | `Member` | `Some(&self.space)` |
| `workflow_resume` | `WorkflowResumeRequest` | `WorkflowSummary` | `false` | `Member` | `Some(&self.space)` |
| `daemon_status` | `DaemonStatusRequest` | `DaemonStatus` | `true` | `Reader` | `None` |
| `daemon_reload` | `DaemonReloadRequest` | `DaemonReloadResponse` | `false` | `Member` | `self.space.as_ref()` |
| `secret_names` | `SecretNamesRequest` | `SecretNamesResponse` | `true` | `Reader` | `Some(&self.space)` |
| `space_vars` | `SpaceVarsRequest` | `SpaceVarsResponse` | `true` | `Reader` | `Some(&self.space)` |

`validate` is overridden by `WorkflowCheckRequest` and `WorkflowApplyRequest` only (statement Q13).

```rust
/// Carries out the eight workflow commands.
pub trait WorkflowBackend:
    Handle<WorkflowListRequest>
    + Handle<WorkflowShowRequest>
    + Handle<WorkflowSchemaRequest>
    + Handle<WorkflowCheckRequest>
    + Handle<WorkflowApplyRequest>
    + Handle<WorkflowDeleteRequest>
    + Handle<WorkflowPauseRequest>
    + Handle<WorkflowResumeRequest>
{
}

/// Carries out the four daemon commands.
pub trait DaemonBackend:
    Handle<DaemonStatusRequest>
    + Handle<DaemonReloadRequest>
    + Handle<SecretNamesRequest>
    + Handle<SpaceVarsRequest>
{
}

/// Carries out every command of `COMMANDS`.
pub trait Backend: RunBackend + WorkflowBackend + DaemonBackend {}
```

Each of the three traits has a blanket implementation, as `RunBackend` has in 013: `WorkflowBackend` for every type that implements `Handle<C>` for the eight workflow requests, `DaemonBackend` for every type that implements it for the four daemon requests, and `Backend` for every type that is a `RunBackend`, a `WorkflowBackend` and a `DaemonBackend`.

### 5.2 The workflow views

```rust
/// One accepted version of a workflow: what the daemon recorded when it accepted the file.
pub struct AcceptedVersion {
    /// The workflow version: 1 for the first accepted file, one more for every accepted file
    /// with a new hash.
    pub version: u32,
    /// The hash of the accepted file.
    pub hash: ContentHash,
    /// When the daemon accepted the file.
    pub accepted_at: Timestamp,
    /// Who made the change: the caller of the apply or of the reload command; the daemon for
    /// the periodic check of the folders and for a definition built into the binary.
    pub accepted_by: Actor,
    /// Through what the file was accepted.
    pub through: AcceptedThrough,
    /// The root of the source the workflow came from, as an absolute path. A working
    /// directory that starts with `./` is relative to it. Absent when there is none.
    pub source_root: Option<String>,
    /// The file that the workflow was read from, as an absolute path. Present only for a
    /// workflow of a folder-managed space.
    pub source_file: Option<String>,
}

impl AcceptedVersion {
    /// The view of the record that the daemon keeps next to the accepted copy.
    pub fn new(record: &AcceptedWorkflow) -> AcceptedVersion;
}

/// A pause or a resume command that the daemon accepted for a workflow.
pub struct PauseChange {
    /// When the daemon accepted the command.
    pub at: Timestamp,
    /// Who gave it.
    pub by: Actor,
}

/// Whether a workflow runs on its schedule, and what decides it.
pub struct ScheduleStatus {
    /// The schedule of the workflow file, as the file has it. Absent when the file has none.
    pub definition: Option<Schedule>,
    /// True when the workflow is paused: by the last pause or resume command for it or,
    /// when there was none, by the default of the space.
    pub paused: bool,
    /// The last pause or resume command for the workflow. Absent when there was none: the
    /// default of the space then decides `paused`.
    pub changed: Option<PauseChange>,
    /// True when the daemon starts runs of the workflow on its schedule: the file has a
    /// schedule, the file does not switch it off, and the workflow is not paused.
    pub active: bool,
}

impl ScheduleStatus {
    /// The status of a workflow. `schedule` is the schedule of its accepted file, `paused`
    /// the paused state that the daemon keeps for it, and `schedules_on` the setting of the
    /// space that says whether schedules are on by default.
    pub fn new(
        schedule: Option<&Schedule>,
        paused: Option<&PausedState>,
        schedules_on: bool,
    ) -> ScheduleStatus;
}

/// One workflow, as a list shows it.
pub struct WorkflowSummary {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
    /// The description that the workflow file gives. Absent when the file gives none.
    pub description: Option<String>,
    /// The accepted version: the one that runs start from.
    pub accepted: AcceptedVersion,
    /// Whether the workflow runs on its schedule.
    pub schedule: ScheduleStatus,
}

impl WorkflowSummary {
    /// The summary of an accepted workflow. `record` is what the daemon keeps next to the
    /// accepted copy, `definition` the accepted file as it was read, `paused` the paused state
    /// of the workflow, and `schedules_on` the setting of the space.
    pub fn new(
        record: &AcceptedWorkflow,
        definition: &Workflow,
        paused: Option<&PausedState>,
        schedules_on: bool,
    ) -> WorkflowSummary;
}

/// One workflow with its definition.
pub struct WorkflowDetail {
    /// The workflow, as a list shows it.
    pub summary: WorkflowSummary,
    /// The accepted file as the daemon read it: the steps, the parameters with their
    /// definitions, the schedule, the hooks and the notifications.
    pub definition: Workflow,
    /// The text of the accepted file, byte for byte.
    pub yaml: String,
}

impl WorkflowDetail {
    /// The view of an accepted workflow. `yaml` is the text of the accepted copy; the other
    /// arguments are those of `WorkflowSummary::new`.
    pub fn new(
        record: &AcceptedWorkflow,
        definition: &Workflow,
        yaml: impl Into<String>,
        paused: Option<&PausedState>,
        schedules_on: bool,
    ) -> WorkflowDetail;
}
```

`AcceptedWorkflow`, `AcceptedThrough`, `PausedState` and `Actor` are those of `pero_contracts::state`; `Workflow` and `Schedule` are those of `pero_contracts::workflow`.

### 5.3 List, show and the workflow schema

```rust
/// Lists the workflows of a space, or of every space the caller sees: for each its accepted
/// version, who accepted it and when, and whether it runs on its schedule.
pub struct WorkflowListRequest {
    /// Only workflows of this space. Without it: the workflows of every space the caller sees.
    pub space: Option<SpaceName>,
}

/// The answer of `workflow_list`.
pub struct WorkflowListResponse {
    /// The workflows, in the order of their spaces and, within a space, of their names.
    pub workflows: Vec<WorkflowSummary>,
}

impl WorkflowListResponse {
    /// The answer that holds these workflows, in the order of their spaces and names.
    pub fn new(workflows: Vec<WorkflowSummary>) -> WorkflowListResponse;
}

/// Shows one workflow: its accepted version, who accepted it and when, its schedule, its
/// definition with the parameters, and the text of its file.
pub struct WorkflowShowRequest {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
}

/// Returns the JSON Schema of a workflow file, as this daemon reads it.
pub struct WorkflowSchemaRequest {}

/// The answer of `workflow_schema`.
pub struct WorkflowSchemaResponse {
    /// The JSON Schema of a workflow file.
    pub schema: schemars::Schema,
}
```

### 5.4 The check

```rust
/// A layer of the preflight check. The order is the order in which the layers are run.
pub enum CheckLayer {
    /// Layer 1, the file: the syntax, unknown fields, the dependencies between the steps, the
    /// schedule and the parameters.
    File,
    /// Layer 2, the environment: secrets, space variables, pools, working directories,
    /// programs and schema files.
    Environment,
    /// Layer 3, the application: the probe commands of the steps.
    Probe,
}

impl CheckLayer {
    /// The text of the layer, as JSON writes it.
    pub const fn as_str(self) -> &'static str;
}

impl std::fmt::Display for CheckLayer { /* writes `as_str()` */ }

/// One thing that the preflight check found wrong with a workflow file.
pub struct CheckFinding {
    /// The layer that found it.
    pub layer: CheckLayer,
    /// The command that the finding is about: a step id, or the key of a command of a hook or
    /// of a notification, such as `on_failure.0`. Absent when it is about no single command.
    pub step: Option<StepKey>,
    /// One sentence for a person or an agent. It starts in lower case, has no full stop at
    /// the end, names the offending value and never holds a secret value. For a fault of the
    /// syntax it names the line and the column.
    pub message: String,
}

impl std::fmt::Display for CheckFinding { /* statement T2 */ }

/// One command of a checked workflow and the working directory it would run in.
pub struct CheckedCommand {
    /// Which command: a step id, or the key of a command of a hook or of a notification.
    pub step: StepKey,
    /// The working directory that the command resolved to, as an absolute path. Absent when
    /// the daemon found none; a finding then says so.
    pub workdir: Option<String>,
}

/// What the preflight check found for one workflow file.
pub struct CheckReport {
    /// The layers that were run, in their order.
    pub layers: Vec<CheckLayer>,
    /// What is wrong with the file. Empty when the file passed.
    pub findings: Vec<CheckFinding>,
    /// Every command of the workflow with the working directory it resolved to: the steps in
    /// the order of the file, then the commands of hooks and notifications. Empty when the
    /// environment layer was not run.
    pub commands: Vec<CheckedCommand>,
}

impl CheckReport {
    /// True when the check found nothing wrong: `findings` is empty.
    pub fn passed(&self) -> bool;

    /// The error that refuses the file: `None` when the check passed, and otherwise an error
    /// with the code `invalid` that names the first finding and says how many there are.
    pub fn refusal(&self) -> Option<ApiError>;
}

/// Checks a workflow file against a space without accepting it: the file, the environment
/// of the space, and the probe commands of the steps, which the daemon runs. The answer
/// lists what is wrong and the working directory of every command.
pub struct WorkflowCheckRequest {
    /// The space to check the file against.
    pub space: SpaceName,
    /// The text of the workflow file.
    pub yaml: String,
    /// The root of the clone that the file belongs to, as an absolute path on the machine of
    /// the daemon. A working directory that starts with `./` is looked for under it.
    pub source_root: Option<String>,
}
```

`StepKey` is `pero_contracts::state::StepKey`: its text is a step id, or the list, a dot and the position, such as `on_failure.0` (012, statements K1 to K7).

### 5.5 Apply, delete, pause and resume

```rust
/// Creates or changes a workflow of an API-managed space: the daemon checks the file,
/// stores it and gives it the next version. The answer says which version replaced which.
pub struct WorkflowApplyRequest {
    /// The space of the workflow. The name of the workflow is the one the file gives.
    pub space: SpaceName,
    /// The text of the workflow file.
    pub yaml: String,
    /// The root of the clone that the file was applied from, as an absolute path on the
    /// machine of the daemon. A working directory that starts with `./` is relative to it.
    pub source_root: Option<String>,
    /// The version that the change is based on. With it, the daemon refuses the file when
    /// the accepted version of the workflow is another one. Without it, the file replaces
    /// whatever is accepted.
    pub base_version: Option<u32>,
}

/// What an apply command did with the version of a workflow.
pub enum ApplyOutcome {
    /// The workflow had no accepted version: the file is its first one.
    Created,
    /// The file replaced the accepted version and got the next version.
    Replaced,
    /// The file is the accepted one, byte for byte: the version stays.
    Unchanged,
}

impl ApplyOutcome {
    /// The text of the outcome, as JSON writes it.
    pub const fn as_str(self) -> &'static str;
}

impl std::fmt::Display for ApplyOutcome { /* writes `as_str()` */ }

/// The answer of `workflow_apply`: what happened.
pub struct WorkflowApplyResponse {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow, as the file gives it.
    pub workflow: WorkflowName,
    /// What the command did with the version.
    pub outcome: ApplyOutcome,
    /// The accepted version after the command.
    pub accepted: AcceptedVersion,
    /// The accepted version before the command: which version was replaced, and who made
    /// the previous change and when. Absent with the outcome `created`.
    pub previous: Option<AcceptedVersion>,
}

impl WorkflowApplyResponse {
    /// The answer for a workflow whose accepted version was `previous` before the command
    /// and is `accepted` after it. The outcome follows from the two.
    pub fn new(
        space: SpaceName,
        workflow: WorkflowName,
        previous: Option<AcceptedVersion>,
        accepted: AcceptedVersion,
    ) -> WorkflowApplyResponse;
}

/// Deletes a workflow of an API-managed space. Its runs stay in the history.
pub struct WorkflowDeleteRequest {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
}

/// The answer of `workflow_delete`.
pub struct WorkflowDeleteResponse {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
    /// The accepted version that was deleted.
    pub deleted: AcceptedVersion,
}

/// Pauses the schedule of a workflow. A paused workflow can still be started by hand.
pub struct WorkflowPauseRequest {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
}

/// Resumes the schedule of a workflow.
pub struct WorkflowResumeRequest {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
}
```

### 5.6 The daemon commands

```rust
/// Who owns the workflow files of a space.
pub enum ManagedBy {
    /// The folder of the space is the source of truth, and it is kept from outside. Through
    /// the API its workflows are read, checked and run, and not changed.
    Folder,
    /// The daemon owns the files: workflows are created, changed and deleted through the API.
    Api,
}

impl ManagedBy {
    /// The text of the mode, as JSON writes it.
    pub const fn as_str(self) -> &'static str;
}

impl std::fmt::Display for ManagedBy { /* writes `as_str()` */ }

/// How many steps run and wait under one limit: the global limit of the daemon, or a pool.
pub struct StepLoad {
    /// The most steps that run at the same time.
    pub limit: u32,
    /// The steps that are running now.
    pub running: u32,
    /// The steps that are ready to run and wait for a place.
    pub waiting: u32,
}

/// One space that the caller sees.
pub struct SpaceStatus {
    /// The name of the space.
    pub space: SpaceName,
    /// The level of the caller in the space.
    pub level: AccessLevel,
    /// Who owns the workflow files of the space.
    pub managed_by: ManagedBy,
    /// The parent space, from which the space inherits variables, secrets, pools and the time
    /// zone. Absent when the space has none, and when the caller has no level in the parent.
    pub parent: Option<SpaceName>,
    /// The time zone of a schedule that names none: the zone that the settings give the
    /// space, its own or an inherited one, and `UTC` when none is set.
    pub timezone: String,
    /// True when schedules are on by default in the space: a workflow that nobody paused or
    /// resumed runs on its schedule. False when such a workflow is paused.
    pub schedules_on: bool,
    /// The pools that a step of the space may name, by name, each with its load: its own
    /// pools and those that it inherits.
    pub pools: std::collections::BTreeMap<PoolName, StepLoad>,
}

/// Shows the daemon: its version, its load, and the spaces that the caller sees, with the
/// level of the caller and the pools of each.
pub struct DaemonStatusRequest {}

/// The answer of `daemon_status`.
pub struct DaemonStatus {
    /// The version of the binary of the daemon.
    pub version: String,
    /// The global limit on steps and its use, counted over all spaces.
    pub steps: StepLoad,
    /// The spaces that the caller sees, in the order of their names.
    pub spaces: Vec<SpaceStatus>,
}

impl DaemonStatus {
    /// The answer with these spaces, in the order of their names.
    pub fn new(version: impl Into<String>, steps: StepLoad, spaces: Vec<SpaceStatus>) -> DaemonStatus;
}

/// The version that the body of a successful answer of `daemon_status` names, read without
/// the rest of the answer. `None` when the body is not a JSON object with a member `version`
/// that is a string.
pub fn daemon_version(body: &[u8]) -> Option<String>;

/// Makes the daemon read the workflow files of folder-managed spaces now, without waiting
/// for its periodic check. The answer lists the files it accepted, rejected or found gone,
/// and every file and folder that it could not read: such a path is listed as rejected, and
/// no workflow that was read from it or from a file below it is removed.
pub struct DaemonReloadRequest {
    /// Only this space. Without it: every space in which the caller has at least the level
    /// `member`.
    pub space: Option<SpaceName>,
}

/// What a reload did with one workflow file, or with one path that it could not read.
pub enum ReloadOutcome {
    /// The file is new or changed and passed the check: it is the accepted version now.
    Accepted,
    /// The file failed the check, or another file of the space names the same workflow, or
    /// the daemon could not read what is at the path, which can be a folder. The daemon keeps
    /// the version it had accepted before, if the workflow has one, and removes no workflow
    /// that was read from this path or from a file below it.
    Rejected,
    /// No workflow file of the space names an accepted workflow any more: the workflow was
    /// removed from the space.
    Removed,
}

impl ReloadOutcome {
    /// The text of the outcome, as JSON writes it.
    pub const fn as_str(self) -> &'static str;
}

impl std::fmt::Display for ReloadOutcome { /* writes `as_str()` */ }

/// One workflow file that a reload found changed, new, broken or gone, or found to name a
/// workflow that another file of the space names too, or one path that the reload could not
/// read, or one workflow that the reload removed and whose record names no file; and what
/// the reload did.
pub struct ReloadedFile {
    /// The space of the file, or of the workflow when the entry has no file.
    pub space: SpaceName,
    /// The file, as an absolute path. With the outcome `removed`: the file that the workflow
    /// was read from. It is absent when the record of that workflow names no file, as the
    /// record of a workflow that was applied through the API does, and present in every
    /// other entry. With `rejected` it can also be a path that the daemon could not read:
    /// a file, a folder below the folder of the space, or the folder of the space itself
    /// when the daemon could read nothing of the space.
    pub file: Option<String>,
    /// The workflow that the entry is about: the one that the file names or, when the file
    /// cannot be read that far, the accepted workflow that was read from this file. Absent
    /// when there is neither, and when more than one accepted workflow was read from it.
    /// With `removed` it is the workflow that was removed, also when the entry has no file.
    pub workflow: Option<WorkflowName>,
    /// What the reload did.
    pub outcome: ReloadOutcome,
    /// The version of that workflow: with `accepted` the version that the file got, with
    /// `rejected` the accepted version, which stays, and with `removed` the last accepted
    /// version. Absent when a rejected file is about no accepted workflow.
    pub version: Option<u32>,
    /// Why the file was rejected. Empty with the other outcomes.
    pub findings: Vec<CheckFinding>,
}

/// The answer of `daemon_reload`.
pub struct DaemonReloadResponse {
    /// The files that the reload accepted, rejected or found gone, and the paths that it
    /// could not read, in the order of their spaces and, within a space, of their paths. A
    /// file that is accepted as it is has no entry. A workflow that was removed and whose
    /// record names no file has an entry without a file, before the other entries of its
    /// space.
    pub files: Vec<ReloadedFile>,
}

impl DaemonReloadResponse {
    /// The answer that holds these files, in the order of their spaces and paths.
    pub fn new(files: Vec<ReloadedFile>) -> DaemonReloadResponse;
}

/// Lists the names of the secrets that a step of a space may name. The values are never
/// returned.
pub struct SecretNamesRequest {
    /// The space.
    pub space: SpaceName,
}

/// The answer of `secret_names`.
pub struct SecretNamesResponse {
    /// The space.
    pub space: SpaceName,
    /// The names of the secrets of the space and of those it inherits from its parent.
    pub secrets: std::collections::BTreeSet<SecretName>,
}

/// Lists the variables of a space: the values that every step of the space receives.
pub struct SpaceVarsRequest {
    /// The space.
    pub space: SpaceName,
}

/// The answer of `space_vars`.
pub struct SpaceVarsResponse {
    /// The space.
    pub space: SpaceName,
    /// The value of every variable of the space, by name: its own variables, those of its
    /// parent and those set for all spaces, where the nearer one wins.
    pub vars: std::collections::BTreeMap<VarName, String>,
}
```

`AccessLevel` is that of 013; `PoolName`, `SecretName` and `VarName` are those of `pero_contracts::workflow`.

The comments of `DaemonReloadRequest`, of `ReloadOutcome` and of its value `Rejected`, of `ReloadedFile` and of its member `file`, and of `files` of `DaemonReloadResponse` are as 023 reworded them. The type of `file`, and the comments of `ReloadedFile`, of its members `space`, `file` and `workflow`, and of `files`, are as 030 has them. (The last sentence is of 030.)

## 6. Behaviour

“Reading” a type means `serde_json::from_str` for that type, and “writing” it means `serde_json::to_string`. `Ex13` to `Ex27`, and the inputs `YML`, `YM2`, `YM3`, `WF`, `WF2`, `WF3`, `AW`, `AA`, `AS`, `PP`, `PR`, `V1`, `V2` and `V3`, are those of section 8. “The request prefix of a command” is, as in 013, the text `the request of `, the name of the command and ` is not valid: `.

The letters of the statements: G general, C commands, H the backend, Q the requests, K schemas and X workspace go on from 013; F the workflow views, T the check report, O the answers of the workflow commands, M the daemon answers and J the JSON forms are new. Section 7 has the letter B.

### General

- G4. No public function that this task adds panics, whatever it is given: `AcceptedVersion::new`, `ScheduleStatus::new`, `WorkflowSummary::new` and `WorkflowDetail::new` for any documents and any text; `WorkflowListResponse::new`, `DaemonStatus::new` and `DaemonReloadResponse::new` for any list, also an empty one and one with equal keys; `WorkflowApplyResponse::new` for any two versions; `passed` and `refusal` for any report, also one with a message of any length; `daemon_version` for any bytes; `validate` of the twelve requests for any value; `as_str` and `Display` of the four enums and `Display` of a `CheckFinding`.
- G5. Every type of section 5 has the traits of the “Derives” list and is `Send + Sync + 'static`.
- G6. G3 of 013 holds for the whole module after this task: it does no input or output, reads no clock and no environment variable, and does not use Tokio. Every time in an answer comes from a document or a value that the function was given.

### Commands

- C8. Each of the twelve request types implements `Command` with the `NAME`, the `Response`, `READ_ONLY` and `LEVEL` of the table of section 5.1.
- C9. `space()` returns `Some(&self.space)` for the eight requests whose `space` is required; `self.space.as_ref()` for `WorkflowListRequest` and `DaemonReloadRequest`, which is `None` for their default values; and `None` for `WorkflowSchemaRequest` and `DaemonStatusRequest`.
- C10. The entries of `COMMANDS` at the indexes 7 to 18 are the twelve commands of the table of section 5.1, in its order. Each equals `CommandInfo::of` of its request type in `name`, `read_only`, `level` and in what the two schema functions return, compared as JSON values. C4 and C5 of 013 hold for the table as it is now. No statement says whether `COMMANDS` has more than nineteen entries: a later contracts task may append.
- C11. Among the first nineteen entries, the read-only ones are exactly `run_list`, `run_show`, `run_log`, `workflow_list`, `workflow_show`, `workflow_schema`, `daemon_status`, `secret_names` and `space_vars`, in this order. Every one of them has the level `Reader`, and each of the other ten has the level `Member`.
- C12. For each of the twelve names, `command(name)` and `route("POST", &command_path(name))` return the entry of that name. `command` is `None` for `workflow`, `daemon`, `secret`, `space`, `WORKFLOW_LIST`, `workflow_list` followed by a space, and `/v1/workflow_list`. `route("GET", "/v1/daemon_status")` fails with the code `method_not_allowed`.
- C13. `validate` returns `Ok(())` for every value of the ten request types other than `WorkflowCheckRequest` and `WorkflowApplyRequest`. Q13 gives the rule of those two.

### The backend

- H4. A type that implements `Handle<C>` for each of the eight workflow requests is a `WorkflowBackend` without a further `impl`, and one that implements it for each of the four daemon requests is a `DaemonBackend`. A type that implements it for all nineteen requests is a `Backend`. A function with the bound `B: Backend` can call `handle` with each of the nineteen request types, and the type of the request selects the implementation: `backend.handle(&caller, DaemonStatusRequest {})` needs no type annotation.
- H5. H2 of 013 holds for the three traits: the backend need not be `Send` or `Sync`, and an implementation that keeps its state in an `Rc<RefCell<…>>` compiles and works.
- H6. With such a backend, the function `serve` of section 5.6 of 013 gives for each of the twelve commands the status and the body of N2 of 013. In particular: an empty body is a request of `workflow_schema`, and the answer reads back with `decode_response` as the schema; the body `{}` for `daemon_status`, answered with the second value of `Ex22`, gives the status 200 and exactly its text; an apply whose backend returns `report.refusal()` of the third report of `Ex19` gives the status 422 and exactly the text of `Ex26`; an apply request with the `source_root` `rel` gives the status 400 and does not call the backend; and the body of a successful `workflow_list` answer does not read as the answer of `daemon_reload`: `decode_response::<DaemonReloadRequest>` returns `ResponseError::Malformed` with the command `daemon_reload` and the status 200.

### The workflow views

- F1. `AcceptedVersion::new(record)` takes `version`, `hash`, `accepted_at`, `accepted_by`, `through`, `source_root` and `source_file` from the record, each as it is. The `format`, the `space` and the `workflow` of the record are not looked at. The three values of `Ex13` are `AcceptedVersion::new` of `AW`, `AA` and `AS`. Each of the two paths is taken on its own: `AA` has a root and no file, and `AW` with its `source_root` removed gives the fourth text of `Ex13`, with a file and no root.
- F2. `ScheduleStatus::new(schedule, paused, schedules_on)`:
  1. `definition` is a copy of `schedule`, and `None` when `schedule` is `None`. Nothing in it is changed: an `enabled` that is `Some(true)` is still written.
  2. `paused` is `state.paused` when `paused` is `Some(state)`, and the opposite of `schedules_on` when it is `None`. With a state, `schedules_on` is not looked at.
  3. `changed` is `Some` exactly when `paused` is `Some(state)`; its `at` is `state.changed_at` and its `by` is `state.changed_by`. The `format`, the `space` and the `workflow` of the state are not looked at.
  4. `active` is true exactly when `schedule` is `Some`, `schedule.is_enabled()` is true and the `paused` of item 2 is false.

  All 24 combinations, as `paused` / `active`; six of them are active:

  | `schedule` | `paused` argument | `schedules_on` true | `schedules_on` false |
  | --- | --- | --- | --- |
  | `None` | `None` | false / false | true / false |
  | `None` | a state with `paused` true | true / false | true / false |
  | `None` | a state with `paused` false | false / false | false / false |
  | `enabled` absent, or `Some(true)` | `None` | false / **true** | true / false |
  | `enabled` absent, or `Some(true)` | a state with `paused` true | true / false | true / false |
  | `enabled` absent, or `Some(true)` | a state with `paused` false | false / **true** | false / **true** |
  | `enabled` `Some(false)` | `None` | false / false | true / false |
  | `enabled` `Some(false)` | a state with `paused` true | true / false | true / false |
  | `enabled` `Some(false)` | a state with `paused` false | false / false | false / false |

  The eight values of `Ex14` are written exactly as shown there.
- F3. `WorkflowSummary::new(record, definition, paused, schedules_on)` has `space` and `workflow` from the record, `description` from the definition, `accepted` equal to `AcceptedVersion::new(record)`, and `schedule` equal to `ScheduleStatus::new(definition.schedule.as_ref(), paused, schedules_on)`. Nothing of the arguments is compared: the `name` of the definition is not looked at, and neither are the space and the workflow of the paused state. So `WorkflowSummary::new(&AW, &WF2, Some(&PR), true)` is the summary of `portal-export` in `team`, without a description and without a schedule definition, not paused, with `changed` of `PR`, and not active.
- F4. `WorkflowDetail::new(record, definition, yaml, paused, schedules_on)` has `summary` equal to `WorkflowSummary::new(record, definition, paused, schedules_on)`, `definition` equal to the given definition, and `yaml` equal to the given text. The text is not read and not compared with the definition or with the hash: `not yaml: [` is kept as it is.
- F5. `serde_json::to_string_pretty` of the first value of `Ex15` and of the first value of `Ex16` gives exactly the text of the example, and writing the other values of `Ex15` and `Ex16` gives exactly their texts. Reading each text gives an equal value. The inputs of section 8 agree with each other, as B23 asks of a real answer: `ContentHash::of` of the bytes of `YML`, `YM2` and `YM3` is the `hash` of `AW`, `AA` and `AS`, and `serde_saphyr::from_str::<Workflow>` of the three texts gives `WF`, `WF2` and `WF3`.

### The check report

- T1. The three layers have the texts `file`, `environment` and `probe`: `as_str`, `Display` and the JSON string give them, and reading accepts exactly these strings; it rejects `File`, `layer1`, the empty string, the number 1 and `null`. They order `File < Environment < Probe`.
- T2. `Display` of a `CheckFinding` writes the message alone when `step` is `None`, and otherwise the text of the step key, a colon, one space and the message: `fetch: the secret PORTAL_TOKEN is not defined in the space archive`, and `on_failure.0: m` for the step key `on_failure.0` and the message `m`. The layer is not written.
- T3. `passed()` is true exactly when `findings` is empty. `layers` and `commands` are not looked at: a report with no layer and no finding has passed, and a report with the three layers and one finding has not.
- T4. `refusal()` is `None` exactly when `passed()` is true. Otherwise it is `Some(error)`, where the error has the code `invalid`, so the status 422, and the message that `ApiError::new` makes of this text: `the workflow file fails the preflight check, finding 1 of `, the number of findings in decimal, `: `, and the `Display` text of the first finding. Only the first finding and the number enter the message. For the second, the third and the fourth report of `Ex19` the messages are the three of `Ex19`. For a report with one finding the text before the finding has 61 characters, so with a message of 600 characters `é` and no step the error message is those 61 characters followed by 451 times `é`: 512 characters.

### The answers of the workflow commands

- O1. `WorkflowListResponse::new(workflows)` holds every summary of the list as it was given, none added, dropped or merged, in the order of their `space` and, for equal spaces, of their `workflow`. Both are compared as `SpaceName` and `WorkflowName` order, which is the byte order of their texts: `10` is before `9`, and `a-b` before `a0` before `a_b`. Nothing else is compared, and summaries with the same space and the same workflow keep the order they were given in, in a list of any length: the function sorts with a stable sort, and no other member breaks a tie. The answer of an empty list is the first text of `Ex18`.
- O2. The three outcomes of an apply have the texts `created`, `replaced` and `unchanged`: `as_str`, `Display` and the JSON string give them, and reading accepts exactly these strings.
- O3. `WorkflowApplyResponse::new(space, workflow, previous, accepted)` has the four values as they were given. Its `outcome` is `Created` when `previous` is `None`; `Unchanged` when `previous` is `Some` and its `version` equals `accepted.version`; and `Replaced` otherwise. Only the two version numbers are compared: two versions with the same number and different hashes or roots give `Unchanged`, and a version number that goes down gives `Replaced`.
- O4. `serde_json::to_string_pretty` of the first value of `Ex20` gives exactly its text; writing the other two values of `Ex20` and the value of `Ex21` gives exactly their texts; reading each text gives an equal value.
- O5. A `WorkflowSchemaResponse` is written as an object with the one member `schema`, which holds the schema as `serde_json` writes a `schemars::Schema`. For `WorkflowSchemaResponse { schema: workflow_schema() }` the text is `{"schema":`, the text that `serde_json::to_string(&workflow_schema())` gives, and `}`; reading it gives an equal value. Reading takes an object or a boolean as the schema, so `{"schema":{}}` and `{"schema":true}` are read; it rejects a string, a list, a number and `null` as the schema, a missing `schema` and an unknown member.

### The daemon answers

- M1. `ManagedBy` has the texts `folder` and `api`, and `ReloadOutcome` the texts `accepted`, `rejected` and `removed`: `as_str`, `Display` and the JSON string give them, and reading accepts exactly these strings.
- M2. `DaemonStatus::new(version, steps, spaces)` has the version as the text that was given, also the empty text; `steps` as given; and every entry of `spaces` as given, in the order of their `space`, which is the byte order of the names. Entries with the same name keep the order they were given in, in a list of any length.
- M3. `daemon_version(body)` is `Some(text)` exactly when the body is one JSON object, with nothing but white space around it, that has the member `version` once and with a string as its value; `text` is that string. Every other member is passed over, whatever its name and its value. So for every `DaemonStatus` value, `daemon_version` of `serde_json::to_vec` of it is `Some` of its `version`; `{"version":"0.2.0","later":{"a":[1,2]},"spaces":7}` gives `0.2.0`; and `{"x":null,"version":""}` with a space before and after it gives the empty text. It is `None` for: a body of zero bytes; `{}`; `[]`; `null`; `["version","0.1.0"]`; a `version` that is a number or `null`; the member `Version`; the member `version` twice; anything but white space after the object; a text that is cut off; the body of an error, `{"error":{"code":"internal","message":"x"}}`; and bytes that are not UTF-8. A list is not an object, so `["0.1.0"]` gives `None` too: the exception that K5 of 013 names for a derived reader, which takes an object given as a list of its members, does not hold for this function, and a reader derived for a struct of one member does not keep this statement. Only a member of the object itself counts: `{"later":{"version":"9"}}` gives `None`.
- M4. `DaemonReloadResponse::new(files)` holds every entry of the list as it was given, in the order of their `space` and, for equal spaces, of their `file`. An entry without a `file` stands before every entry of its space that has one. The spaces are compared in the byte order of their names, and the files as texts, byte by byte, and not as paths: `/z/B.yaml` is before `/z/a-b.yaml`, which is before `/z/a.yaml`, which is before `/z/a/b.yaml`. A text stands before every longer text that starts with it: the space `team` before `team-eu`, and `/srv/pero/spaces/team/portal` before `/srv/pero/spaces/team/portal-eu/pero/report.yaml`, which is before `/srv/pero/spaces/team/portal/pero`. Nothing else is compared, and entries with the same space and the same file, or with the same space and no file, keep the order they were given in, in a list of any length. A reload can give two entries for one file, and several without a file, and B40 says in which order a backend gives them; the function keeps that order and does not know it: given the third and the fourth entry of `Ex27` in the other order, it holds them in the other order. (Text of 030: the second and the fourth sentence, “The spaces are compared in the byte order of their names, and”, “or with the same space and no file”, and “and several without a file”.)
- M5. `serde_json::to_string_pretty` of the first value of `Ex22`, of the first value of `Ex23` and of the value of `Ex27` gives exactly the text of the example; writing the second value of `Ex22` and of `Ex23` and the four values of `Ex24` gives exactly their texts; reading each text gives an equal value.

### The JSON forms

- J1. Members of the views and the answers. A member is required when its type is not an `Option`; it is written at its place in the declaration of section 5, an optional member only when it has a value.

  | Type | Required members, in the order written | Optional members |
  | --- | --- | --- |
  | `AcceptedVersion` | `version`, `hash`, `accepted_at`, `accepted_by`, `through` | `source_root`, `source_file` |
  | `PauseChange` | `at`, `by` | none |
  | `ScheduleStatus` | `paused`, `active` | `definition`, before `paused`; `changed`, before `active` |
  | `WorkflowSummary` | `space`, `workflow`, `accepted`, `schedule` | `description`, before `accepted` |
  | `WorkflowDetail` | `summary`, `definition`, `yaml` | none |
  | `WorkflowListResponse` | `workflows` | none |
  | `WorkflowSchemaResponse` | `schema` | none |
  | `CheckFinding` | `layer`, `message` | `step`, before `message` |
  | `CheckedCommand` | `step` | `workdir` |
  | `CheckReport` | `layers`, `findings`, `commands` | none |
  | `WorkflowApplyResponse` | `space`, `workflow`, `outcome`, `accepted` | `previous` |
  | `WorkflowDeleteResponse` | `space`, `workflow`, `deleted` | none |
  | `StepLoad` | `limit`, `running`, `waiting` | none |
  | `SpaceStatus` | `space`, `level`, `managed_by`, `timezone`, `schedules_on`, `pools` | `parent`, before `timezone` |
  | `DaemonStatus` | `version`, `steps`, `spaces` | none |
  | `ReloadedFile` | `space`, `outcome`, `findings` | `file`, after `space` (text of 030: it was required); `workflow`, before `outcome`; `version`, before `findings` |
  | `DaemonReloadResponse` | `files` | none |
  | `SecretNamesResponse` | `space`, `secrets` | none |
  | `SpaceVarsResponse` | `space`, `vars` | none |

- J2. The lists, the set and the maps of these types have the required form of “Contracts” in `CLAUDE.md`: `workflows`, `layers`, `findings` of a report and of a reloaded file, `commands`, `spaces`, `pools`, `files`, `secrets` and `vars` are always written, also when they are empty, and reading fails when one is missing or `null`. `definition` of a `WorkflowDetail` is a `workflow::Workflow` and keeps the forms of 011 inside the answer: reading fails without its `steps`; `choices` of a parameter is left out when it is empty and written when it is not, as for `full_refresh` and `region` in `Ex16`; and a member of a later wave, such as `when`, fails the read.
- J3. Reading each of these types rejects an unknown member and a missing required member, and takes `null` for an optional member as “no value”. So the two members that a state document has and its view has not, `format` and `space` in an `AcceptedVersion`, are rejected. A value that its type refuses is rejected: `through` `api`; `version` `-1` and `4294967296`; `outcome` `updated` of an apply and `unchanged` of a reloaded file; `managed_by` `git`; `level` `runner`; the layer `syntax`; the step key `fetch.0`; a pool named `Browsers`, a secret named `portal_token` and a variable named `bucket`, by the rules of 011 for these names; a variable whose value is a number or `null`; a `limit` of `-1`. The number 0 is read for every whole number of these types, as in 012 (its statement V6), and a variable may have the empty text as its value.
- J4. The types are plain data: only the functions named `new` order a list and derive a member. Reading keeps the order of a list as the text has it, so a `WorkflowListResponse` whose text names `team` before `sandbox` reads with `team` first and is written back as the same text. Reading keeps an `outcome` as it is written, also `replaced` in an answer without `previous`.
- J5. `secrets` is a set and `vars` and `pools` are maps: they are written in the order of the names, and reading takes any order and gives an equal value. A secret name that the text lists twice is read once.

### The requests

- Q10. Members of the requests, with the same meaning of the columns as in J1.

  | Type | Required members, in the order written | Optional members |
  | --- | --- | --- |
  | `WorkflowListRequest`, `DaemonReloadRequest` | none | `space` |
  | `WorkflowSchemaRequest`, `DaemonStatusRequest` | none | none |
  | `WorkflowShowRequest`, `WorkflowDeleteRequest`, `WorkflowPauseRequest`, `WorkflowResumeRequest` | `space`, `workflow` | none |
  | `WorkflowCheckRequest` | `space`, `yaml` | `source_root` |
  | `WorkflowApplyRequest` | `space`, `yaml` | `source_root`, `base_version` |
  | `SecretNamesRequest`, `SpaceVarsRequest` | `space` | none |

- Q11. Writing leaves out an `Option` that is `None`. The default values of `WorkflowListRequest` and `DaemonReloadRequest`, and the only values of `WorkflowSchemaRequest` and `DaemonStatusRequest`, are written as `{}`. The texts of `Ex17` are exactly what writing the values described there gives, and reading each text gives the value back. For these four types `decode_request` of a body of zero bytes gives the same value as `{}` (R3 of 013).
- Q12. Reading: a member whose type is an `Option` is `None` when it is missing and when it is `null`, so `{"space":null}` reads as the default `WorkflowListRequest`, and an apply request with `"source_root":null,"base_version":null` as one without them. `yaml` is a string of any content, also the empty text, kept as it is: it is not read as YAML. A `yaml` that is `null`, a list or missing is rejected. No request of this task has a list, a set or a map.
- Q13. `validate` of `WorkflowCheckRequest` and of `WorkflowApplyRequest` returns an error exactly when `source_root` is `Some` and its text does not start with the character `/`. The error has the code `bad_request` and the message `the request of workflow_check is not valid: the member source_root is not an absolute path`, or the same with `workflow_apply`. So these are refused: the empty text, `relative/path`, `./x`, `~/x`, `/x` with a space before it, and `C:\x`. These are accepted and kept as they are written, since nothing else of the path is looked at and nothing is normalized: `/`, `/home/bob/reports`, `/a/../b/`, `//x` and `/ü b`.
- Q14. `base_version` is a whole number from 0 to 4 294 967 295. Reading rejects `-1`, `4294967296`, `1.5`, `2.0`, the string `"2"` and `true`. The number 0 is read; no workflow has that version, so B30 answers it with `conflict`.
- Q15. Every request rejects a member that its table does not list, with an error of R5 of 013: the code `bad_request` and the request prefix followed by the text of the `serde_json` error, which names the member. Among the rejected members are those that a later wave or a wider command might have: `limit` in a list request; `version` in a show request; `space` in a schema request and in a status request; `workflow` in an apply, a check and a reload request; `draft` in an apply request; `probes` and `base_version` in a check request; `base_version` in a delete request; `until` in a pause request; `values` in a secret names request. Two of the messages in full: ``the request of workflow_schema is not valid: unknown field `space`, there are no fields at line 1 column 8`` for the body `{"space":"team"}`, and ``the request of workflow_pause is not valid: unknown field `until`, expected `space` or `workflow` at line 1 column 38`` for `{"space":"team","workflow":"w","until":"2026-12-25T03:00:00.000Z"}`.
- Q16. R2 of 013 limits a request with a workflow file like any other. An apply request written as `{"space":"team","yaml":"…"}` with 1 048 550 letters `x` as the file has exactly 1 048 576 bytes and is read; with 1 048 551 letters it has 1 048 577 bytes and fails with the code `too_large` and the message `the request of workflow_apply has 1048577 bytes, more than the 1048576 that a request may have`. JSON writes a line feed as two bytes: a file of 524 275 line feeds gives a body of 1 048 576 bytes, which is read, and a file of 524 276 line feeds one of 1 048 578 bytes, which is too large. So a workflow file that is checked or applied through the API is smaller than 1 048 576 bytes by at least the other members, and by more when JSON has to escape its characters.

### Schemas

- K7. `schemars::schema_for!` of each of the twelve request types gives a root with `"type": "object"`, `"additionalProperties": false` and a `description` that is not empty. Its `properties` have exactly the names of the members of the table of Q10, each with a `description` that is not empty; for the two types without members `properties` is missing or empty. The `required` list holds exactly the required members of Q10; for the four types without required members it is missing or empty.
- K8. In these schemas `source_root` of the check and of the apply request has `"pattern": "^/"`, and `base_version` has `"minimum": 0` and `"maximum": 4294967295`.
- K9. Checked with `jsonschema` against the schema of its request type, each of these is valid: every text of `Ex17`; `{"space":null}` for `WorkflowListRequest`; an apply request with `"yaml":""` and no other optional member; and an apply request with `"source_root":null,"base_version":null`. Each of these is not valid: a `space` that is `Team`; a list request with `limit`; a schema request and a status request with any member; a show request without `workflow`; a secret names request without `space`; an apply request without `yaml`, with the member `workflow`, with the member `draft`, with the `source_root` `rel`, with the empty `source_root`, and with the `base_version` `-1`, `4294967296` or `"2"`; a check request with `base_version`, and one with the `source_root` `./x`.
- K10. K5 of 013 holds for the twelve requests too. One more case in which the schema is wider than the reader, which a client must not rely on: a `base_version` written with a zero fraction, `2.0`, is valid against the schema and refused by the reader (Q14).
- K11. `schemars::schema_for!` of each of the nineteen types of the table of J1 gives a root with `"type": "object"`, `"additionalProperties": false` and a `required` list that holds exactly the required members of J1. The values of `Ex15`, `Ex16`, `Ex18` to `Ex25` and `Ex27` are valid against the schema of their type. Each of these is not valid against it: `{}` as a `WorkflowListResponse`; `{"schema":"x"}`; a report with the layer `syntax`, and one without `commands`; a status with the `managed_by` `git`, and one with a pool named `Browsers`; secret names with the name `token`; space variables with the key `bucket`. The schemas of `CheckLayer`, `ApplyOutcome`, `ManagedBy` and `ReloadOutcome` name exactly the texts of T1, O2 and M1, in one of the two shapes that statement S4 of 012 describes. One case in which a schema is narrower than the reader: the schema of `SecretNamesResponse` does not allow a name twice, and the reader reads it once (J5).

### Workspace

- X7. `scripts/check.sh` passes in the task worktree.
- X8. The branch changes, outside `tasks/016-contracts-api-workflows-daemon/` and `docs/open-questions.md`, only files under `crates/pero-contracts/src/api/` and `tests/acceptance/tests/contracts_api_workflows_daemon/`. `CLAUDE.md`, the root `Cargo.toml`, `Cargo.lock`, the manifests of the crates, `tests/acceptance/Cargo.toml`, `crates/pero-contracts/src/lib.rs` and every file under `tests/acceptance/tests/contracts_api/` are as on main.
- X9. The acceptance tests of 013 pass as they are: `cargo test -p pero-acceptance --test contracts_api` reports no failure.
- X10. In `crates/pero-contracts/src/api/tests.rs`, the unit test `the_table_holds_the_seven_run_commands_in_order` compares the names of the first seven entries of `COMMANDS` with the seven run names, in order, and is otherwise as on main. No other unit test of that file is removed, and none checks less than on main.
- X11. Every public item that this task adds has a documentation comment with the meaning that section 5 gives it; for a request type and its members the wording is that of section 5. The comments of `READ_ONLY`, `LEVEL` and `COMMANDS` are those of section 4, word for word. The module documentation names 013 and 016 as the owners of the module; holds a table of the nineteen commands with the name, the request type, whether the command is read-only and the level, in the order of `COMMANDS`; gives rule B21 where it gives the order of the checks of a backend; and has a part for the workflow commands and a part for the daemon commands that give, in short, the rules of section 7.

## 7. What the backend keeps

No function of this module can check these rules: they say what a backend does with a request. They are part of the contract, because a client relies on them. S1 to S6 and B1 to B8 of 013 hold for the twelve commands as they stand. The tasks named at each group keep the rules below and owe the tests for them; section 11 passes them on. For the rules of the reload, B38 to B41, `test-cases.md` gives the expected answer and the expected records for every combination of files and records that the rules tell apart, as the cases 174 to 204 of kind B: they are not tests of this task, and 150 and 222 write them as tests. The cases 205 to 221, for a path and for a space that the reload cannot read, are in `tasks/023-contracts-reload-faults/test-cases.md`; 155, which took the stub of the reload over from 150, and 222 write them as tests in the same way. (The last sentence is of 023.) The cases 222 to 241, for a record that names no file, for a file without a next version number and for two reloads that 023 left out, are in `tasks/030-contracts-reload-open-points/test-cases.md`; 222 writes them as tests of the daemon, and the task that brings the stub of 155 to these rules, proposed as 165, as tests of the stub. (The last sentence is of 030.)

In this section, a workflow “exists” in a space when it has an accepted version there; “the record” of a workflow is the `state::AcceptedWorkflow` that the daemon keeps next to its accepted copy; and “the default of the space” is its setting that says whether schedules are on by default.

### Every backend (the stub of 150, the assembly of 300, and 140 for B21)

- B21. When `request.space()` is `None`, the command is about every space in which the caller has at least `C::LEVEL`, and about no other space: it reads and changes nothing of another space, and its answer holds nothing of one. The backend answers such a request neither with `not_found` nor with `forbidden`. For a caller who has that level in no space, the answer is the success that a daemon without spaces gives: no workflows, no runs, no spaces, no files. What belongs to no space is the same for every caller that B1 lets in: the workflow schema, and `version` and `steps` of `daemon_status`. B1 holds as for every command. This is the rule for `workflow_schema` and `daemon_status`, for `workflow_list` and `daemon_reload` without `space`, and for `run_list` without `space`, where B9 of 013 already states it.
- B22. A command whose `READ_ONLY` is true records nothing that a later command reads, and starts no process. The nine read-only commands of C11 keep it.

### The workflow commands (the stub of 150; 111, 210, 220 and 221 for what they implement)

| Command | Effect and answer | `not_found` | `invalid` | `conflict` |
| --- | --- | --- | --- | --- |
| `workflow_list` | Read-only. `WorkflowListResponse::new` of one `WorkflowSummary::new` for every workflow that exists in the space of the request or, without one, in the spaces of B21. A space without workflows gives an empty list | none | none | none |
| `workflow_show` | Read-only. `WorkflowDetail::new` of the workflow (B23) | The workflow does not exist | none | none |
| `workflow_schema` | Read-only. `WorkflowSchemaResponse { schema: workflow_schema() }`, the same for every caller (B21) | none | none | none |
| `workflow_check` | Runs the check of B25 to B28 on the text of the request against the space, with its probes, and answers when they have ended. It accepts nothing and records nothing. A file with faults is a success: the answer is the report with its findings | none | none: a file with faults is not an error of this command | none |
| `workflow_apply` | Checks the file and makes it the accepted version of the workflow that it names (B29 to B31). The answer is `WorkflowApplyResponse::new` of the version before and the version after | none | The file fails layer 1 or layer 2: the error is `refusal()` of its report (B29) | The space is folder-managed (B24). `base_version` is given and is not the accepted version (B30) |
| `workflow_delete` | Removes the workflow from the space (B32). The answer names the version that was deleted | The workflow does not exist | none | The space is folder-managed (B24) |
| `workflow_pause` | Pauses the schedule of the workflow (B33). The answer is the summary after the command, with `schedule.paused` true | The workflow does not exist | none | none |
| `workflow_resume` | Resumes the schedule of the workflow (B33). The answer is the summary after the command, with `schedule.paused` false | The workflow does not exist | none | none |

- B23. The summary of a workflow is `WorkflowSummary::new(record, definition, paused, schedules_on)` with its record, its accepted copy as the daemon reads it, its paused state if it has one, and the default of its space. The detail is `WorkflowDetail::new` with the same and the text of the accepted copy, byte for byte. So in every answer of `workflow_show`, `ContentHash::of(yaml.as_bytes())` equals `summary.accepted.hash`, `definition` is what reading `yaml` as a workflow file gives, and `summary.workflow` is the `name` of the definition. An accepted copy is always text: a workflow file that is not UTF-8 fails layer 1 and is never accepted, although YAML itself also allows UTF-16 and UTF-32 (assumption A49).
- B24. `workflow_apply` and `workflow_delete` are answered with `conflict` when the space is folder-managed. This check comes right after B3 and before every check of B4: the file is not read and the workflow is not looked for, so the answer is `conflict` also for a file with faults and for a workflow that does not exist. The message names the space and says that its workflows are changed in its folder, for example `the space team is managed through its folder: its workflows are changed there`. Every other command works in both modes.
- B25. The check runs its layers in the order `file`, `environment`, `probe`, and a layer only when every layer before it found nothing. `workflow_check` runs up to three layers; `workflow_apply` and the reload run up to two and never start a probe. `layers` of a report lists the layers that were run. So `layers` is `["file"]`, `["file","environment"]` or all three; every finding of a report has the layer that is last in `layers`; and a report of `workflow_check` without findings has all three layers, also for a workflow without a probe.
- B26. The findings are in this order: those about no single command first, then those about commands in the order of `commands` (B27). In which order the file layer reports several faults, and the environment layer several faults of one command, is decided by 101 and 220; it is fixed, so the same file checked twice against the same state of the space gives the same report.
- B27. `commands` is empty when the environment layer was not run. Otherwise it has one entry for every command of the workflow as it would run in the space: the steps in the order of the file, then the commands of the hooks and of the notification lists that would run in the space, in the order of their keys (012, statement K6). `workdir` is the absolute path that the working directory of the command resolved to, by the rules of the concept: relative to the apps root, the one of the space first and then the main one, or under the source root when it starts with `./`. It is absent when the working directory resolved to no folder, and a finding with the same `step` then says why. For a working directory that starts with `./` the source root is the `source_root` of the request; when the request has none, the directory resolves to no folder.
- B28. A message of a finding is one sentence: it starts in lower case, has no full stop at the end and names the offending value; for a fault of the syntax it names the line and the column. No finding, no error message and no other member of an answer of these twelve commands holds the value of a secret. A finding of the probe layer names the step in `step` and says how the probe ended.
- B29. `workflow_apply` runs layers 1 and 2 of B25 on the text of the request, against the space and with the `source_root` of the request. When the report has findings, the answer is the error `report.refusal()`: the code `invalid`, with the first finding and their number in the message. Nothing was changed (B6). `workflow_check` with the same `space`, `yaml` and `source_root` gives every finding. The name of the workflow is the `name` of the file.
- B30. When `base_version` is `Some(n)`, the answer is `conflict` unless the workflow exists and its accepted version is `n`; so it is `conflict` for every `n` when the workflow does not exist, and for 0. The message names the workflow, `n` and the accepted version, if there is one. The comparison and the change of B31 are one step: no other apply and no delete of the same workflow takes effect between them. Without `base_version` nothing is compared, and the last apply wins. By the order of B4, the check of B29 comes first: a file with faults is answered with `invalid` whatever `base_version` is.
- B31. The effect of an apply that B24, B29 and B30 let through, where `hash` is `ContentHash::of` of the bytes of `yaml`:
  1. The workflow does not exist, or its accepted hash is not `hash`: the daemon stores the text, byte for byte, as the accepted copy and records a new accepted version, with the next version number (one more than the accepted one, and 1 for a workflow that never existed), `hash`, the time of the command as `accepted_at`, the caller as `accepted_by` (B1), `through` equal to `apply`, the `source_root` of the request (none when the request has none) and no `source_file`.
  2. The accepted hash is `hash`: the version number, the hash, `accepted_at`, `accepted_by` and `through` stay as they are, and the `source_root` of the record becomes that of the request, also when the request has none.

  The answer is `WorkflowApplyResponse::new(space, name, previous, accepted)`, where `previous` is `AcceptedVersion::new` of the record before the command, or `None` when the workflow did not exist, and `accepted` the same of the record after it. So the outcome is `created` in case 1 for a workflow that did not exist, `replaced` in case 1 otherwise, and `unchanged` in case 2, where `accepted` differs from `previous` in `source_root` at most. Runs that were started before the command keep the copy they started from; a run that starts after the answer starts from the new copy.
- B32. `workflow_delete` removes the accepted copy and the record of the workflow. From then on the workflow does not exist: `workflow_list` does not hold it, `workflow_show`, `workflow_pause`, `workflow_resume` and `run_start` answer `not_found`, and its schedule starts no run. Runs that were started before the command go on to their end, and its runs stay in the history and in `run_list` (B9 of 013). The answer has the space, the workflow, and `deleted` equal to `AcceptedVersion::new` of the record that was removed.
- B33. `workflow_pause` records a paused state for the workflow, with `paused` true, the time of the command and the caller (B1), unless the workflow already has a paused state whose `paused` is true: then it succeeds and records nothing. `workflow_resume` does the same with `paused` false. So a workflow that has no paused state gets one from either command, also when the default of the space already gives what the command asks for. Both commands work for a workflow without a schedule and in both management modes. A pause stops no run and refuses no `run_start`. The answer is the summary of B23 after the command: after `workflow_pause`, `schedule.paused` is true and `schedule.active` is false; after `workflow_resume`, `schedule.paused` is false, and `schedule.active` is true exactly when the file has a schedule that it does not switch off; in both, `schedule.changed` is present.
- B34. The daemon starts runs of a workflow on its schedule exactly while `ScheduleStatus::new` of its schedule, its paused state and the default of its space has `active` true. So what `workflow_list` and `workflow_show` say about a schedule is what the scheduler does.

### The daemon commands (the stub of 150; 131, 132, 211 and 222 for what they implement)

| Command | Effect and answer | `not_found` | `invalid` | `conflict` |
| --- | --- | --- | --- | --- |
| `daemon_status` | Read-only. `DaemonStatus::new` of the version of the daemon, the global load and one `SpaceStatus` for every space in which the caller has a level (B35 to B37) | none | none | none |
| `daemon_reload` | Reads the workflow files of the folder-managed spaces of the command and accepts, rejects or removes workflows (B38 to B41). The answer is `DaemonReloadResponse::new` of the entries of B40: one for every file that was accepted or rejected, one for every unreadable path, one for every workflow that was removed, and one for a space that the reload cannot read. A rejected file, an unreadable path and a space that cannot be read are part of a success (text of 023: the unreadable path and the space that cannot be read) | none | none | none |
| `secret_names` | Read-only. The space and the names of B42 | none | none | none |
| `space_vars` | Read-only. The space and the variables of B43 | none | none | none |

- B35. `version` is the version text of the binary that runs as the daemon. Every build of the daemon that serves the prefix `/v1/` answers `daemon_status`, for a caller that B1 lets in, with the status 200 and a JSON object that has the member `version` with a string as its value. So `daemon_version` reads the version of a daemon of any such build, whatever else its answer holds, and a later contracts task may add members to `DaemonStatus` and may not remove, rename or retype `version`. The request is promised in the same way, because the client of another build has to be able to ask: every such build reads a body of zero bytes, and the body `{}`, as a request of `daemon_status`, so a later contracts task may add optional members to `DaemonStatusRequest` and no required one, and may not rename the command. A client and a daemon of the same build have the same version text.
- B36. `steps` holds the global limit on concurrent steps; as `running`, the steps of all spaces that have a process now; and as `waiting`, the steps of all spaces that are ready to run and have not been started, whatever holds them back. The `StepLoad` of a pool holds the limit of the pool and the same two numbers for the steps that name that pool, in the space that defines the pool and in all spaces that inherit it. A pool can also be defined in the main configuration file, which gives defaults for all spaces: whether such a pool is one pool of the daemon, shared by every space that defines none of that name, or one pool for each of these spaces, is decided by 131 with 211 (a question passed on). The numbers follow that decision: the load of a pool always counts every step that takes or waits for a place in that one pool, in whatever space it runs, and every space that shares the pool shows the same three numbers for it. Whether a command of a hook or of a notification counts as a step here is decided with the limits, by 211, and is the same for the limit and for both numbers. The numbers are the same for every caller.
- B37. `spaces` has one entry for every space in which the caller has a level, and none for another space; `level` is that level. So the system space is listed for an administrator only. `managed_by` is the management mode. `parent` is the parent of the space when the caller has a level in the parent too, and absent otherwise. `timezone` is the time zone in which a schedule of the space is evaluated when it names none. `schedules_on` is the default of the space, the value that B23 passes to `WorkflowSummary::new`. `pools` holds every pool that a step of the space may name, each with the load of B36: its own pools, those that it inherits from its parent, and those that the main file gives to all spaces. It is the set of names that layer 2 of the check accepts as the `pool` of a step of the space.
- B38. `daemon_reload` is about the folder-managed spaces among the spaces of the command: the space of the request, after B2 and B3, or without one the spaces of B21. For an API-managed space it does nothing and lists nothing, so a request that names one is a success with no files. The command reads workflow files only: it does not read the configuration again. Each space is dealt with by itself: nothing in one space changes what the reload does in another, and B39 to B41 speak of one folder-managed space. They use these words:
  - A *workflow file* is a file that the daemon reads as a workflow in the `pero/` folder of a source of the space; which files of that folder these are is decided by 131 and 222. Its *path* is absolute, and its *root* is the root of that source.
  - A workflow file *names* a workflow when it passes layer 1 of B25; the workflow is then the `name` of the file. A file that fails layer 1 names no workflow, whatever a reader could still make out of it.
  - *The file of the record* of a workflow is the path that its record has as `source_file`. A record *has no file* when it has no `source_file`. An apply leaves such a record (B31), and a folder-managed space holds one when its management mode was changed from `api` to `folder` in the configuration, which 131 allows (its D22). Step 3 (b), step 4 and B40 say what the reload does with it. (Text of 030: everything after the first sentence. Before it the rules did not cover such a record.)
  - *The folder of the space* is the folder that holds its sources, or that is itself the one source of the space, as an absolute path without a `/` at its end, unless it is `/`. A path lies *below* another when its text starts with the text of the other followed by a `/`: the texts are compared byte by byte, as M4 compares them, and nothing is resolved. Below the folder `/` lies every other absolute path: there the text of the folder is itself the `/`. (Text of 023: this point and the two that follow. Text of 030: “or that is itself the one source of the space”, and the last sentence.)
  - An *unreadable path* is a path below the folder of the space at which the reload found something that it could not read: a file with the name of a workflow file whose bytes it could not get, a folder that it could not look into, or an entry that it could not look at or whose name it cannot use. Its text is written as the path of a workflow file is: the folder of the space, or nothing in its place when that folder is `/`, followed by one or more times a `/` and a name; so it has no `/` at its end, and nothing of it is resolved. It is no workflow file, it names no workflow and it has no root, and no workflow file and no other unreadable path lies below it: what the reload could not look into gives it no file and no path. One text is one unreadable path, whatever the reload could not read there: its one entry holds every finding (step 1 of B39). Which paths these are is decided by 134, which also decided which files are workflow files, and by 222. Whether a file that the daemon does not read to its end, such as one over the size limit, is an unreadable path or a workflow file that fails layer 1 is 222’s to decide: the rules give both the same entry, but for the number and the texts of its findings. (Text of 030: the second sentence, “and no other unreadable path”, “and no path”, and the sentence “One text is one unreadable path …”.)
  - The reload *cannot read a space* when it cannot find out which sources and which workflow files the folder of the space holds, for example because the folder does not exist, is no folder or cannot be listed. When that is so is decided by 134 and 222.
- B39. The reload reads every workflow file of the space and deals with the files in the four steps below. What it does depends on the paths and the bytes of the files, on the unreadable paths, on the records and on the environment of the space, and never on the order in which the files are read. In the steps, `hash` is `ContentHash::of` of the bytes of a file, and “the rest of layer 2” is layer 2 of B25, run with the root of the file as the source root. When the reload cannot read the space, it takes none of the steps: it reads no file, accepts nothing, changes no record and removes no workflow, whatever the records of the space name. (Text of 023: “on the unreadable paths”, and the last sentence.)
  1. **A file that fails layer 1** is rejected, with the findings of that layer. **An unreadable path** is rejected too, with findings that say why it could not be read: at least one, each with the layer `file` and no `step`. Steps 2 and 3 are about workflow files, so they see neither an unreadable path nor anything below one. (Text of 023: everything after the first sentence.)
  2. **Several files name one workflow.** When two or more workflow files of the space name the same workflow, every one of them is rejected: whether they are in one source or in several, whether their bytes differ or not, and also when one of them is the accepted copy or the file of the record. This is the first check of layer 2 in a reload, and a file that fails it gets no other. Its findings are one for every other file that names the workflow, in the order of the paths of those files as M4 compares them; each has the layer `environment`, no `step`, and a message that names the workflow and the other file, for example `the workflow nightly is also defined in /srv/pero/spaces/team/billing/pero/nightly.yaml`. A name is unique within one space only: the same name in another space, also in the parent, is another workflow. `workflow_check` and `workflow_apply` do not make this check: they are given one text, which stands for the next version of the workflow that it names.
  3. **One file names the workflow.** For a file that is the only one of the space to name its workflow:
     - (a) *Unchanged.* The workflow exists, its accepted hash is `hash`, the file of its record is the path of this file and the `source_root` of its record is the root of this file: nothing is checked and nothing changes.
     - (b) *The same bytes at another place.* The workflow exists and its accepted hash is `hash`, and the record has another `source_file` or another `source_root`, or lacks one of the two: the file was renamed or moved, or the file of the record is gone and this one holds the same bytes, or the record has no file. The daemon runs the rest of layer 2. When that finds nothing, the record follows the file: it takes the path of the file as `source_file` and its root as `source_root`, and its version number, its hash, `accepted_at`, `accepted_by` and `through` stay as they are, as in case 2 of B31; so a record that an apply left keeps `through` equal to `apply`. Otherwise the file is rejected, with the findings. (Text of 030: “or lacks one of the two”, “or the record has no file”, and the clause on `through`.)
     - (c) *New or changed.* The workflow does not exist, or its accepted hash is not `hash`. The daemon runs the rest of layer 2. When that finds nothing and there is a next version number, the file is accepted: the daemon stores its bytes as the accepted copy and records a new accepted version, with the next version number as in case 1 of B31, `hash`, the time of the command as `accepted_at`, the caller as `accepted_by` (B1), `through` equal to `reload`, the path of the file as `source_file` and its root as `source_root`. When the rest of layer 2 finds something, the file is rejected, with the findings. When it finds nothing and there is no next version number, because the number that the next one would follow is 4 294 967 295, the file is rejected with exactly one finding: its layer is `environment`, it has no `step`, and its message names the workflow, for example `the workflow nightly of the space team has the version 4294967295, and there is no next one`. That is no error of the command, and every reload lists the file again, as it lists every rejected file (B41). (Text of 030: “and there is a next version number”, and the last two sentences. The sentence before them was “Otherwise the file is rejected, with the findings.”)
  4. **Removal.** After that, a workflow that exists in the space is removed, as B32 removes one, exactly when both of these hold: no workflow file of the space names it, and the file of its record is neither a path that this reload rejected nor a path below one. For a workflow whose record has no file the second condition is another one: step 1 of this reload rejected nothing in the space, neither a file that fails layer 1 nor an unreadable path. (Text of 023: the second condition. Text of 030: the last sentence.)

  A rejected path, be it a workflow file or an unreadable path, changes nothing: no accepted copy and no record changes because of it, and step 4 removes neither the workflow that it names nor a workflow whose record has it, or a path below it, as the file of the record. It does not keep a file that names another workflow from being accepted. So:
  - a workflow whose file is gone, with no other file that names it, is removed; so is a workflow whose file passes under another name: a `name` that changes from `a` to `b` in a file that is accepted gives the workflow `b` its first version and removes `a`;
  - a file that was renamed or moved with its bytes unchanged keeps the version of its workflow, and the record follows it (step 3 (b)). A file that is gone while another file with the same name appeared is the same case when the bytes are the same, and gives the next version when they differ (step 3 (c)). In neither case is the workflow removed;
  - a workflow stays as it is, with its accepted copy and its version, while the only files that name it are rejected, and while the file it was read from fails layer 1, is an unreadable path, lies below one, or is rejected under another name;
  - a file that is moved and broken in one change is, for the reload, a new file that fails layer 1 and a file that is gone: it is rejected, and its workflow is removed.
  - A folder that the reload could not look into keeps every workflow that was read from a file below it and that no workflow file names, for as long as it cannot be read. It keeps nothing else: a workflow whose file is gone from a folder that the reload could read is removed as before. Steps 2 and 3 deal with a workflow file elsewhere that names a workflow of the unreadable folder as if the folder held no file of that name: when it is the only such file, it is accepted or the record follows it, unless the rest of layer 2 rejects it; and when the folder can be read again, a file there that names the same workflow makes both rejected (step 2). (Text of 023: “be it a workflow file or an unreadable path” and “or a path below it” in the paragraph, “is an unreadable path, lies below one” in the third point, and this point.)
  - A record that has no file belongs to a workflow that was applied through the API, in a space that is folder-managed now. A workflow file that names the workflow takes the record when it holds the accepted bytes (step 3 (b)) and gives the next version when it holds other bytes (step 3 (c)), as for every record. No path says where the file of such a workflow would be. So a path that the reload could not read as a workflow, an unreadable path or a file that fails layer 1, may be its file: while step 1 rejects a path of the space, no workflow of the space whose record has no file is removed. A file that step 2 or step 3 rejected names a workflow, so it keeps that workflow and no other: it does not keep a workflow whose record has no file and that no workflow file names. (Text of 030: this point.)
- B40. The entries of the answer. A workflow file has at most one entry of its own, with its path as `file`: a `rejected` entry when the reload rejected it, an `accepted` entry when step 3 (c) accepted it, and none when step 3 (a) or step 3 (b) left it without findings. An unreadable path has exactly one entry of its own, `rejected`, with the path as `file`. A workflow that step 4 removed has one entry, `removed`, with the file of its record as `file`, and without `file` when its record has no file. A space that the reload cannot read has exactly one entry and no other: `rejected`, with the folder of the space as `file`, without `workflow` and without `version`, and with findings that say why the space could not be read: at least one, each with the layer `file` and no `step`. (Text of 023: the sentence on an unreadable path, and the last sentence. Text of 030: “and without `file` when its record has no file”.)
  - With `accepted` and with `removed`, `workflow` and `version` are present and `findings` is empty; `version` is the new version number with `accepted`, and the last accepted one with `removed`.
  - With `rejected`, `findings` is not empty. `workflow` is the workflow that the file names. For a file that fails layer 1, and for an unreadable path, it is the workflow whose record, after the reload, has the path of the entry as the file of the record; it is absent when no record has, and when more than one has. `version` is the accepted version of that workflow after the reload, and absent when `workflow` is absent or that workflow does not exist. (Text of 023: “and for an unreadable path”, and “the path of the entry”.)
  - Entries with the same space and the same `file` are the entry of a file and the `removed` entries of the workflows that were read from its path. The backend gives them to `DaemonReloadResponse::new` in this order: the entry of the file first, then the `removed` entries in the order of their workflows; M4 keeps it. So a file whose `name` changed is listed as `accepted` and, after that, as `removed`, as in `Ex27`. Entries of one space without `file` are `removed` entries: the backend gives them in the order of their workflows, and M4 keeps that order and puts them before every entry of the space that has a `file`. (Text of 030: the last sentence.)
  - Every `file` is an absolute path. `file` is absent in the `removed` entry of a workflow whose record has no file, and in no other entry: every `accepted` and every `rejected` entry has one. (Text of 030: the second sentence.)

  Two records can have one path as the file of the record. It happens when step 4 keeps a workflow because the files that name it were rejected, while the file it was read from now names another workflow and was accepted (step 3 (c)), or was taken by the record of that workflow (step 3 (b)). The rules above hold for that state as for every other.
- B41. The command answers when every file has been dealt with, and its effect is recorded before the answer (B6). A file that was rejected before and has not changed since is rejected again, with the same entry: the answer lists every rejected file every time. So it is with an unreadable path and with a space that the reload cannot read: each is listed by every reload for as long as it lasts. Neither is an error of the command: the answer is a success, for a request that names the space and for one that names none, and in a request for several spaces every other space is reloaded as if it were alone (B38). A second reload, with no change to a file or to the environment in between and no other command that changed a record, accepts nothing, removes nothing, changes no record and answers with exactly the `rejected` entries of the first. So an answer without a `rejected` entry means that the daemon could read the folders of those spaces and that the folders and the accepted workflows of those spaces agree one to one: every workflow file is the accepted copy of the workflow that it names, the record of that workflow has the path of the file as `source_file` and its root as `source_root`, and no other workflow exists in those spaces. (Text of 023: the third and the fourth sentence, and “that the daemon could read the folders of those spaces and”.)
- B42. `secrets` holds the name of every secret that a step of the space may name: the secrets of the space and those that it inherits from its parent. It holds names only. The answer is the same whether or not a workflow uses a secret.
- B43. `vars` holds every variable that a step of the space receives, with the value it receives: the variables of the space, those of its parent and those set for all spaces, where the nearer definition wins.

## 8. Examples

Unless the text shows something else, a timestamp in an example is the `Timestamp` that its text parses to. Every text below was written by the prototype; every value is valid against the schema of its type and reads back equal.

### The inputs

Three workflow files. Every line ends with a line feed, the last one too. Each is shown as the file and as the JSON string that holds it in a request or an answer.

`YML`, 593 bytes, with the hash `sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f`:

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
defaults:
  timeout: 10m
steps:
  - id: fetch
    workdir: tasks/portal
    run: uv run fetch.py
    secrets: [PORTAL_TOKEN]
    probe: uv run fetch.py --check
  - id: load
    needs: [fetch]
    workdir: ./loader
    run: uv run load.py
on_failure:
  - run: ./quarantine_files.sh
```

```json
"format: 1\nname: portal-export\ndescription: Daily data export from the portal\nvars: [PORTAL_API_URL]\nparams:\n  full_refresh:\n    type: bool\n    default: false\n    description: Reload all data\n  region:\n    type: choice\n    choices: [eu, us]\n    default: eu\nschedule:\n  cron: \"0 3 * * *\"\n  timezone: Europe/Warsaw\ndefaults:\n  timeout: 10m\nsteps:\n  - id: fetch\n    workdir: tasks/portal\n    run: uv run fetch.py\n    secrets: [PORTAL_TOKEN]\n    probe: uv run fetch.py --check\n  - id: load\n    needs: [fetch]\n    workdir: ./loader\n    run: uv run load.py\non_failure:\n  - run: ./quarantine_files.sh\n"
```

`YM2`, 93 bytes, with the hash `sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f`:

```yaml
format: 1
name: adhoc-report
steps:
  - id: report
    run: uv run report.py
    timeout: 5m
```

```json
"format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n"
```

`YM3`, 149 bytes, with the hash `sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a`:

```yaml
format: 1
name: prune
description: Deletes old runs and logs
schedule:
  cron: "30 2 * * *"
steps:
  - id: prune
    run: pero prune
    timeout: 1h
```

```json
"format: 1\nname: prune\ndescription: Deletes old runs and logs\nschedule:\n  cron: \"30 2 * * *\"\nsteps:\n  - id: prune\n    run: pero prune\n    timeout: 1h\n"
```

`WF`, `WF2` and `WF3` are the workflows that `serde_saphyr::from_str::<Workflow>` reads from `YML`, `YM2` and `YM3`. Read with `serde_json::from_str::<Workflow>` from these texts they are the same values:

```json
{"format":1,"name":"portal-export","description":"Daily data export from the portal","vars":["PORTAL_API_URL"],"params":{"full_refresh":{"type":"bool","default":false,"description":"Reload all data"},"region":{"type":"choice","choices":["eu","us"],"default":"eu"}},"schedule":{"cron":"0 3 * * *","timezone":"Europe/Warsaw"},"defaults":{"timeout":"10m"},"steps":[{"id":"fetch","workdir":"tasks/portal","run":"uv run fetch.py","secrets":["PORTAL_TOKEN"],"probe":"uv run fetch.py --check"},{"id":"load","needs":["fetch"],"workdir":"./loader","run":"uv run load.py"}],"on_failure":[{"run":"./quarantine_files.sh"}]}
```

```json
{"format":1,"name":"adhoc-report","steps":[{"id":"report","run":"uv run report.py","timeout":"5m"}]}
```

```json
{"format":1,"name":"prune","description":"Deletes old runs and logs","schedule":{"cron":"30 2 * * *"},"steps":[{"id":"prune","run":"pero prune","timeout":"1h"}]}
```

Three records, read as `state::AcceptedWorkflow`. `AW` is a workflow of a folder-managed space that a reload accepted, `AA` one that was applied, and `AS` the built-in workflow of the system space:

```json
{"format":1,"space":"team","workflow":"portal-export","version":7,"hash":"sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"reload","source_root":"/srv/pero/spaces/team/portal","source_file":"/srv/pero/spaces/team/portal/pero/portal-export.yaml"}
```

```json
{"format":1,"space":"sandbox","workflow":"adhoc-report","version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"}
```

```json
{"format":1,"space":"system","workflow":"prune","version":1,"hash":"sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a","accepted_at":"2026-12-01T00:00:05.000Z","accepted_by":{"kind":"daemon"},"through":"built_in"}
```

Two paused states, read as `state::PausedState`. `PP` is a pause of `portal-export`, given by `carol` and not by `alice`, who accepted `AW`. `PR` is a resume of `adhoc-report`, given by `alice` and not by `bob`, who accepted `AA`:

```json
{"format":1,"space":"team","workflow":"portal-export","paused":true,"changed_at":"2026-12-10T09:30:00.000Z","changed_by":{"kind":"user","name":"carol"}}
```

```json
{"format":1,"space":"sandbox","workflow":"adhoc-report","paused":false,"changed_at":"2026-12-11T08:00:00.000Z","changed_by":{"kind":"user","name":"alice"}}
```

Three accepted versions. `V3` is `AcceptedVersion::new(&AA)`, the second text of `Ex13`. `V2` and `V1` are read as `AcceptedVersion` from these texts; neither has a source root:

```json
{"version":2,"hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","accepted_at":"2026-12-08T16:40:00.000Z","accepted_by":{"kind":"user","name":"carol"},"through":"apply"}
```

```json
{"version":1,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-07T09:00:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply"}
```

### Ex13: accepted versions

`AcceptedVersion::new(&AW)`, with a root and a file; `AcceptedVersion::new(&AA)`, with a root only; `AcceptedVersion::new(&AS)`, with neither; and `AcceptedVersion::new` of `AW` with its `source_root` set to `None`, with a file only:

```json
{"version":7,"hash":"sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"reload","source_root":"/srv/pero/spaces/team/portal","source_file":"/srv/pero/spaces/team/portal/pero/portal-export.yaml"}
```

```json
{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"}
```

```json
{"version":1,"hash":"sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a","accepted_at":"2026-12-01T00:00:05.000Z","accepted_by":{"kind":"daemon"},"through":"built_in"}
```

```json
{"version":7,"hash":"sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"reload","source_file":"/srv/pero/spaces/team/portal/pero/portal-export.yaml"}
```

### Ex14: schedule status

Eight values of `ScheduleStatus::new(schedule, paused, schedules_on)`. `S` is the schedule of `WF`; `S-on` is `Schedule { cron: "0 3 * * *", timezone: None, enabled: Some(true) }` and `S-off` the same with `Some(false)`.

| # | `schedule` | `paused` | `schedules_on` | Written |
| --- | --- | --- | --- | --- |
| 1 | `Some(S)` | `Some(PP)` | true | `{"definition":{"cron":"0 3 * * *","timezone":"Europe/Warsaw"},"paused":true,"changed":{"at":"2026-12-10T09:30:00.000Z","by":{"kind":"user","name":"carol"}},"active":false}` |
| 2 | `Some(S)` | `Some(PR)` | false | `{"definition":{"cron":"0 3 * * *","timezone":"Europe/Warsaw"},"paused":false,"changed":{"at":"2026-12-11T08:00:00.000Z","by":{"kind":"user","name":"alice"}},"active":true}` |
| 3 | `Some(S)` | `None` | true | `{"definition":{"cron":"0 3 * * *","timezone":"Europe/Warsaw"},"paused":false,"active":true}` |
| 4 | `Some(S-on)` | `Some(PP)` | false | `{"definition":{"cron":"0 3 * * *","enabled":true},"paused":true,"changed":{"at":"2026-12-10T09:30:00.000Z","by":{"kind":"user","name":"carol"}},"active":false}` |
| 5 | `Some(S-off)` | `Some(PR)` | true | `{"definition":{"cron":"0 3 * * *","enabled":false},"paused":false,"changed":{"at":"2026-12-11T08:00:00.000Z","by":{"kind":"user","name":"alice"}},"active":false}` |
| 6 | `None` | `Some(PR)` | true | `{"paused":false,"changed":{"at":"2026-12-11T08:00:00.000Z","by":{"kind":"user","name":"alice"}},"active":false}` |
| 7 | `None` | `None` | true | `{"paused":false,"active":false}` |
| 8 | `None` | `None` | false | `{"paused":true,"active":false}` |

### Ex15: workflow summaries

The first value, `WorkflowSummary::new(&AW, &WF, Some(&PP), true)`, written with `serde_json::to_string_pretty`:

```json
{
  "space": "team",
  "workflow": "portal-export",
  "description": "Daily data export from the portal",
  "accepted": {
    "version": 7,
    "hash": "sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f",
    "accepted_at": "2026-12-08T14:00:00.000Z",
    "accepted_by": {
      "kind": "user",
      "name": "alice"
    },
    "through": "reload",
    "source_root": "/srv/pero/spaces/team/portal",
    "source_file": "/srv/pero/spaces/team/portal/pero/portal-export.yaml"
  },
  "schedule": {
    "definition": {
      "cron": "0 3 * * *",
      "timezone": "Europe/Warsaw"
    },
    "paused": true,
    "changed": {
      "at": "2026-12-10T09:30:00.000Z",
      "by": {
        "kind": "user",
        "name": "carol"
      }
    },
    "active": false
  }
}
```

The second, `WorkflowSummary::new(&AA, &WF2, None, false)`: no description, no schedule, paused by the default of the space:

```json
{"space":"sandbox","workflow":"adhoc-report","accepted":{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"},"schedule":{"paused":true,"active":false}}
```

The third, `WorkflowSummary::new(&AS, &WF3, None, true)`: accepted by the daemon, and active:

```json
{"space":"system","workflow":"prune","description":"Deletes old runs and logs","accepted":{"version":1,"hash":"sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a","accepted_at":"2026-12-01T00:00:05.000Z","accepted_by":{"kind":"daemon"},"through":"built_in"},"schedule":{"definition":{"cron":"30 2 * * *"},"paused":false,"active":true}}
```

The fourth, `WorkflowSummary::new(&AA, &WF2, Some(&PR), false)`: resumed, and not active because the file has no schedule:

```json
{"space":"sandbox","workflow":"adhoc-report","accepted":{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"},"schedule":{"paused":false,"changed":{"at":"2026-12-11T08:00:00.000Z","by":{"kind":"user","name":"alice"}},"active":false}}
```

### Ex16: workflow details

The first value, `WorkflowDetail::new(&AW, &WF, YML, Some(&PP), true)`, written with `serde_json::to_string_pretty`. `full_refresh` has no `choices` and `region` has them; `load` has `needs` and `fetch` has none:

```json
{
  "summary": {
    "space": "team",
    "workflow": "portal-export",
    "description": "Daily data export from the portal",
    "accepted": {
      "version": 7,
      "hash": "sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f",
      "accepted_at": "2026-12-08T14:00:00.000Z",
      "accepted_by": {
        "kind": "user",
        "name": "alice"
      },
      "through": "reload",
      "source_root": "/srv/pero/spaces/team/portal",
      "source_file": "/srv/pero/spaces/team/portal/pero/portal-export.yaml"
    },
    "schedule": {
      "definition": {
        "cron": "0 3 * * *",
        "timezone": "Europe/Warsaw"
      },
      "paused": true,
      "changed": {
        "at": "2026-12-10T09:30:00.000Z",
        "by": {
          "kind": "user",
          "name": "carol"
        }
      },
      "active": false
    }
  },
  "definition": {
    "format": 1,
    "name": "portal-export",
    "description": "Daily data export from the portal",
    "vars": [
      "PORTAL_API_URL"
    ],
    "params": {
      "full_refresh": {
        "type": "bool",
        "default": false,
        "description": "Reload all data"
      },
      "region": {
        "type": "choice",
        "choices": [
          "eu",
          "us"
        ],
        "default": "eu"
      }
    },
    "schedule": {
      "cron": "0 3 * * *",
      "timezone": "Europe/Warsaw"
    },
    "defaults": {
      "timeout": "10m"
    },
    "steps": [
      {
        "id": "fetch",
        "workdir": "tasks/portal",
        "run": "uv run fetch.py",
        "secrets": [
          "PORTAL_TOKEN"
        ],
        "probe": "uv run fetch.py --check"
      },
      {
        "id": "load",
        "needs": [
          "fetch"
        ],
        "workdir": "./loader",
        "run": "uv run load.py"
      }
    ],
    "on_failure": [
      {
        "run": "./quarantine_files.sh"
      }
    ]
  },
  "yaml": "format: 1\nname: portal-export\ndescription: Daily data export from the portal\nvars: [PORTAL_API_URL]\nparams:\n  full_refresh:\n    type: bool\n    default: false\n    description: Reload all data\n  region:\n    type: choice\n    choices: [eu, us]\n    default: eu\nschedule:\n  cron: \"0 3 * * *\"\n  timezone: Europe/Warsaw\ndefaults:\n  timeout: 10m\nsteps:\n  - id: fetch\n    workdir: tasks/portal\n    run: uv run fetch.py\n    secrets: [PORTAL_TOKEN]\n    probe: uv run fetch.py --check\n  - id: load\n    needs: [fetch]\n    workdir: ./loader\n    run: uv run load.py\non_failure:\n  - run: ./quarantine_files.sh\n"
}
```

The second, `WorkflowDetail::new(&AA, &WF2, YM2, None, false)`:

```json
{"summary":{"space":"sandbox","workflow":"adhoc-report","accepted":{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"},"schedule":{"paused":true,"active":false}},"definition":{"format":1,"name":"adhoc-report","steps":[{"id":"report","run":"uv run report.py","timeout":"5m"}]},"yaml":"format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n"}
```

### Ex17: requests

| Type and value | Written |
| --- | --- |
| `WorkflowListRequest`, the default; `DaemonReloadRequest`, the default; `WorkflowSchemaRequest {}`; `DaemonStatusRequest {}` | `{}` |
| `WorkflowListRequest`, `DaemonReloadRequest`, `SecretNamesRequest` and `SpaceVarsRequest` with the space `team` | `{"space":"team"}` |
| `WorkflowShowRequest`, `WorkflowPauseRequest` and `WorkflowResumeRequest` with the space `team` and the workflow `portal-export` | `{"space":"team","workflow":"portal-export"}` |
| `WorkflowDeleteRequest` with the space `sandbox` and the workflow `adhoc-report` | `{"space":"sandbox","workflow":"adhoc-report"}` |

A `WorkflowCheckRequest` and a `WorkflowApplyRequest` with the space `sandbox`, `YM2` as `yaml` and no other member are both written as:

```json
{"space":"sandbox","yaml":"format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n"}
```

A `WorkflowCheckRequest` with the `source_root` `/home/bob/reports` too:

```json
{"space":"sandbox","yaml":"format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n","source_root":"/home/bob/reports"}
```

A `WorkflowApplyRequest` with that `source_root` and the `base_version` 2:

```json
{"space":"sandbox","yaml":"format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n","source_root":"/home/bob/reports","base_version":2}
```

### Ex18: workflow lists

`WorkflowListResponse::new(vec![])`:

```json
{"workflows":[]}
```

`WorkflowListResponse::new` of the first, the third and the second value of `Ex15`, in this order; the answer holds them in the order `sandbox`, `system`, `team`:

```json
{"workflows":[{"space":"sandbox","workflow":"adhoc-report","accepted":{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"},"schedule":{"paused":true,"active":false}},{"space":"system","workflow":"prune","description":"Deletes old runs and logs","accepted":{"version":1,"hash":"sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a","accepted_at":"2026-12-01T00:00:05.000Z","accepted_by":{"kind":"daemon"},"through":"built_in"},"schedule":{"definition":{"cron":"30 2 * * *"},"paused":false,"active":true}},{"space":"team","workflow":"portal-export","description":"Daily data export from the portal","accepted":{"version":7,"hash":"sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"reload","source_root":"/srv/pero/spaces/team/portal","source_file":"/srv/pero/spaces/team/portal/pero/portal-export.yaml"},"schedule":{"definition":{"cron":"0 3 * * *","timezone":"Europe/Warsaw"},"paused":true,"changed":{"at":"2026-12-10T09:30:00.000Z","by":{"kind":"user","name":"carol"}},"active":false}}]}
```

### Ex19: check reports

The values are what reading the texts as `CheckReport` gives.

The first report: every layer was run and nothing was found. Written with `serde_json::to_string_pretty`:

```json
{
  "layers": [
    "file",
    "environment",
    "probe"
  ],
  "findings": [],
  "commands": [
    {
      "step": "fetch",
      "workdir": "/srv/pero/apps/tasks/portal"
    },
    {
      "step": "load",
      "workdir": "/home/bob/portal/loader"
    },
    {
      "step": "on_failure.0",
      "workdir": "/srv/pero/apps"
    }
  ]
}
```

The second report, of `YML` checked against a space named `archive` with the source root `/home/bob/portal`: the environment layer found three faults, one about no single command and two about steps; one working directory did not resolve. Written with `serde_json::to_string_pretty`:

```json
{
  "layers": [
    "file",
    "environment"
  ],
  "findings": [
    {
      "layer": "environment",
      "message": "the space archive has no variable PORTAL_API_URL"
    },
    {
      "layer": "environment",
      "step": "fetch",
      "message": "the secret PORTAL_TOKEN is not defined in the space archive"
    },
    {
      "layer": "environment",
      "step": "load",
      "message": "the working directory ./loader does not exist under /home/bob/portal"
    }
  ],
  "commands": [
    {
      "step": "fetch",
      "workdir": "/srv/pero/apps/tasks/portal"
    },
    {
      "step": "load"
    },
    {
      "step": "on_failure.0",
      "workdir": "/srv/pero/apps"
    }
  ]
}
```

The third report: a fault of the syntax; the other layers were not run:

```json
{"layers":["file"],"findings":[{"layer":"file","message":"line 4, column 5: unknown field timout"}],"commands":[]}
```

The fourth report: a probe failed:

```json
{"layers":["file","environment","probe"],"findings":[{"layer":"probe","step":"fetch","message":"the probe ended with the exit code 3"}],"commands":[{"step":"fetch","workdir":"/srv/pero/apps/tasks/portal"},{"step":"load","workdir":"/home/bob/portal/loader"},{"step":"on_failure.0","workdir":"/srv/pero/apps"}]}
```

`refusal()` of the first report is `None`. Of the other three it is an error with the code `invalid` and these messages:

```text
the workflow file fails the preflight check, finding 1 of 3: the space archive has no variable PORTAL_API_URL
the workflow file fails the preflight check, finding 1 of 1: line 4, column 5: unknown field timout
the workflow file fails the preflight check, finding 1 of 1: fetch: the probe ended with the exit code 3
```

`Display` of the three findings of the second report:

```text
the space archive has no variable PORTAL_API_URL
fetch: the secret PORTAL_TOKEN is not defined in the space archive
load: the working directory ./loader does not exist under /home/bob/portal
```

The messages of the findings are examples of the form that B28 asks for; their wording is decided by 100, 101 and 220.

### Ex20: answers of apply

With `sandbox` as the space and `adhoc-report` as the workflow.

The first value, `WorkflowApplyResponse::new(space, workflow, Some(V2), V3)`, written with `serde_json::to_string_pretty`:

```json
{
  "space": "sandbox",
  "workflow": "adhoc-report",
  "outcome": "replaced",
  "accepted": {
    "version": 3,
    "hash": "sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f",
    "accepted_at": "2026-12-09T10:15:00.000Z",
    "accepted_by": {
      "kind": "user",
      "name": "bob"
    },
    "through": "apply",
    "source_root": "/home/bob/reports"
  },
  "previous": {
    "version": 2,
    "hash": "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
    "accepted_at": "2026-12-08T16:40:00.000Z",
    "accepted_by": {
      "kind": "user",
      "name": "carol"
    },
    "through": "apply"
  }
}
```

The second, `WorkflowApplyResponse::new(space, workflow, None, V1)`:

```json
{"space":"sandbox","workflow":"adhoc-report","outcome":"created","accepted":{"version":1,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-07T09:00:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply"}}
```

The third, `WorkflowApplyResponse::new(space, workflow, Some(V3), V3b)`, where `V3b` is `V3` with the `source_root` `/home/bob/reports-2`: the same file applied from another clone.

```json
{"space":"sandbox","workflow":"adhoc-report","outcome":"unchanged","accepted":{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports-2"},"previous":{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"}}
```

### Ex21: the answer of delete

`WorkflowDeleteResponse` with the space `sandbox`, the workflow `adhoc-report` and `V3` as `deleted`:

```json
{"space":"sandbox","workflow":"adhoc-report","deleted":{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"}}
```

### Ex22: the status of the daemon

The first value is `DaemonStatus::new("0.1.0", StepLoad { limit: 8, running: 3, waiting: 2 }, spaces)`, where `spaces` holds the three entries below in the order `team`, `sandbox`, `archive`. `sandbox` has the parent `team` and no pool of its own: it lists the two pools of `team`, each with the numbers that `team` shows, because a pool is shared and not copied (B36, B37). Written with `serde_json::to_string_pretty`:

```json
{
  "version": "0.1.0",
  "steps": {
    "limit": 8,
    "running": 3,
    "waiting": 2
  },
  "spaces": [
    {
      "space": "archive",
      "level": "member",
      "managed_by": "folder",
      "timezone": "UTC",
      "schedules_on": true,
      "pools": {}
    },
    {
      "space": "sandbox",
      "level": "member",
      "managed_by": "api",
      "parent": "team",
      "timezone": "Europe/Warsaw",
      "schedules_on": false,
      "pools": {
        "browsers": {
          "limit": 2,
          "running": 2,
          "waiting": 1
        },
        "db": {
          "limit": 4,
          "running": 0,
          "waiting": 0
        }
      }
    },
    {
      "space": "team",
      "level": "reader",
      "managed_by": "folder",
      "timezone": "Europe/Warsaw",
      "schedules_on": true,
      "pools": {
        "browsers": {
          "limit": 2,
          "running": 2,
          "waiting": 1
        },
        "db": {
          "limit": 4,
          "running": 0,
          "waiting": 0
        }
      }
    }
  ]
}
```

The second, `DaemonStatus::new("0.1.0", StepLoad { limit: 8, running: 0, waiting: 0 }, vec![])`, is the answer for a caller who has a level in no space:

```json
{"version":"0.1.0","steps":{"limit":8,"running":0,"waiting":0},"spaces":[]}
```

### Ex23: answers of reload

The first value is `DaemonReloadResponse::new(files)`, where `files` holds the four entries below in the order `portal-export.yaml`, `invoices.yaml`, `nightly.yaml`, `old-export.yaml`. Written with `serde_json::to_string_pretty`. The second entry is a file that cannot be read far enough to name a workflow; the third is a changed file of an accepted workflow, which stays at version 2:

```json
{
  "files": [
    {
      "space": "archive",
      "file": "/srv/pero/spaces/archive/pero/old-export.yaml",
      "workflow": "old-export",
      "outcome": "removed",
      "version": 4,
      "findings": []
    },
    {
      "space": "team",
      "file": "/srv/pero/spaces/team/billing/pero/invoices.yaml",
      "outcome": "rejected",
      "findings": [
        {
          "layer": "file",
          "message": "line 4, column 5: unknown field timout"
        }
      ]
    },
    {
      "space": "team",
      "file": "/srv/pero/spaces/team/portal/pero/nightly.yaml",
      "workflow": "nightly",
      "outcome": "rejected",
      "version": 2,
      "findings": [
        {
          "layer": "environment",
          "step": "scrape",
          "message": "the pool gpu is not defined in the space team"
        }
      ]
    },
    {
      "space": "team",
      "file": "/srv/pero/spaces/team/portal/pero/portal-export.yaml",
      "workflow": "portal-export",
      "outcome": "accepted",
      "version": 8,
      "findings": []
    }
  ]
}
```

The second, `DaemonReloadResponse::new(vec![])`, is the answer when every file is accepted as it is:

```json
{"files":[]}
```

### Ex24: secret names and space variables

A `SecretNamesResponse` for `team` with the names `S3_KEY` and `PORTAL_TOKEN`, and one with no name:

```json
{"space":"team","secrets":["PORTAL_TOKEN","S3_KEY"]}
```

```json
{"space":"team","secrets":[]}
```

A `SpaceVarsResponse` for `team` with the variables `PORTAL_API_URL` and `BUCKET`, and one with no variable:

```json
{"space":"team","vars":{"BUCKET":"exports","PORTAL_API_URL":"https://portal.example/api"}}
```

```json
{"space":"team","vars":{}}
```

### Ex25: the workflow schema

`WorkflowSchemaResponse { schema: workflow_schema() }` is written as `{"schema":`, the text of `serde_json::to_string(&workflow_schema())` and `}`. With the schema that main has now, the text has 10 669 bytes and starts with:

```text
{"schema":{"$schema":"https://json-schema.org/draft/2020-12/schema","title":"Workflow","description":"A workflow: what one YAML file defines.","type":"object",
```

Its length and its content follow the workflow types of 011; a test compares with what `workflow_schema()` returns and not with this text.

### Ex26: a refused apply

What `encode_response::<WorkflowApplyRequest>` returns for `Err(report.refusal())` of the third report of `Ex19`: the status 422 and this body.

```json
{"error":{"code":"invalid","message":"the workflow file fails the preflight check, finding 1 of 1: line 4, column 5: unknown field timout"}}
```

### Ex27: an answer of reload when files and names are not one to one

The value is `DaemonReloadResponse::new(files)`, where `files` holds the four entries below in the order: the `rejected` entry of `portal/pero/nightly.yaml`, the `accepted` entry, the `removed` entry, the `rejected` entry of `billing/pero/nightly.yaml`. Written with `serde_json::to_string_pretty`. Two files of the space `team`, in two sources, name the workflow `nightly`: both are rejected, each with a finding that names the other file, and the accepted version 2 stays (B39, step 2). In the file `portal-export.yaml` the `name` was changed to `portal-export-eu`: the file is accepted as the first version of that workflow, and `portal-export`, whose record is `AW`, is removed (steps 3 (c) and 4). The two entries of that file are in the order that B40 gives them.

```json
{
  "files": [
    {
      "space": "team",
      "file": "/srv/pero/spaces/team/billing/pero/nightly.yaml",
      "workflow": "nightly",
      "outcome": "rejected",
      "version": 2,
      "findings": [
        {
          "layer": "environment",
          "message": "the workflow nightly is also defined in /srv/pero/spaces/team/portal/pero/nightly.yaml"
        }
      ]
    },
    {
      "space": "team",
      "file": "/srv/pero/spaces/team/portal/pero/nightly.yaml",
      "workflow": "nightly",
      "outcome": "rejected",
      "version": 2,
      "findings": [
        {
          "layer": "environment",
          "message": "the workflow nightly is also defined in /srv/pero/spaces/team/billing/pero/nightly.yaml"
        }
      ]
    },
    {
      "space": "team",
      "file": "/srv/pero/spaces/team/portal/pero/portal-export.yaml",
      "workflow": "portal-export-eu",
      "outcome": "accepted",
      "version": 1,
      "findings": []
    },
    {
      "space": "team",
      "file": "/srv/pero/spaces/team/portal/pero/portal-export.yaml",
      "workflow": "portal-export",
      "outcome": "removed",
      "version": 7,
      "findings": []
    }
  ]
}
```

## 9. Dependencies

No new crate and no new feature. The module uses `serde`, `serde_json`, `schemars` and `thiserror`, which `pero-contracts` already lists under `[dependencies]`; its manifest is not changed.

The acceptance tests use `pero-contracts`, `serde`, `serde_json`, `schemars`, `jsonschema` and `serde-saphyr`, which `tests/acceptance/Cargo.toml` already lists. They need no async runtime: a future of a test backend is polled once with `std::task::Waker::noop()`, as in 013.

## 10. Files this task may touch

- `crates/pero-contracts/src/api/**`: the code and its unit tests, with the four changes to what 013 wrote that section 4 lists.
- `tests/acceptance/tests/contracts_api_workflows_daemon/**`: the acceptance tests, written by the acceptance test author. Cargo finds the folder as a test target by its `main.rs`; no manifest changes.
- `tasks/016-contracts-api-workflows-daemon/**` and the section `## 016-contracts-api-workflows-daemon` of `docs/open-questions.md`.

Nothing else. In particular not `CLAUDE.md`, no `Cargo.toml`, not `Cargo.lock`, and no file under `tests/acceptance/tests/contracts_api/`. A change that another crate needs is a task of its own (section 11).

## 11. Split, board and notes for other tasks

### Split

None (decision D25). The task stays one pull request.

### Board

What the main session is asked to change on the board. Several tasks keep rules of section 7 without using a type of this module, and for each of them the question is the same: can its design be made from a note, or does it need this specification on main?

- A task **gets 016 in “Depends on”** when it keeps several rules of section 7 that refer to each other and to the views and commands of this module, or when a question was passed on to it whose reasons are written here. Its designer has to read section 7, so 016 must be merged before that design starts.
- A task **only receives a note** when everything that it must keep fits a note of a few sentences that needs no type and no other rule of 016. The note is then the whole requirement, and a dependency would only make the task wait for code that it does not use. The main session records each such note on the board, under “Notes to pass to later tasks”, when this design is approved; the text is the note of that task in “Notes for existing tasks” below.

| Task | On the board | Why |
| --- | --- | --- |
| 100-workflow-parse | A note, no new dependency | It keeps three points, and the note gives each in full: a file that is not UTF-8 fails layer 1 (B23, A49); a fault of the syntax names the line and the column; a message has the form of B28. Its crate returns typed errors of its own, and 220, which depends on 016, turns them into findings. It depends on 020 only |
| 101-workflow-validate | A note, no new dependency | It keeps two points, both complete in the note: the order in which several faults are reported is fixed (B26), and a message has the form of B28. It needs no type of 016 either |
| 111-state-workflows | Gets 016 in “Depends on” (new) | It builds the operations of the store that B23, B31 to B33 and B39 are written against: the record with the accepted copy as text, the workflows of a space without reading the history, a record that takes another `source_file` and `source_root` and keeps its version, the removal, the paused state. Two questions on what a removal keeps are passed on to it, and their reasons are in this specification. Today it depends on 110 alone and reaches 016 through no task |
| 131-config-spaces | Gets 016 in “Depends on” (new) | It gives every member of a `SpaceStatus` (B37), the variables of B43, the pools with the question that B36 leaves open, and the workflow files of a space with the root of each (B38); and three questions about the configuration are passed on to it. 132 and 231 depend on 131 and reach 016 through it |
| 140-access | A note, no new dependency | It keeps one rule, B21, which the note gives in full and in the terms that 140 already has from 013 (`AccessLevel`, a space or none), and one sentence about the system space (B37). The note lists the tests that it owes. It depends on 020 and 014 |

So two rows of the board change, 111 and 131, and three notes are recorded, for 100, 101 and 140. Nothing else changes. Of the other tasks that have a note below, 150, 161, 210 and 220 already name 016; 211 reaches it through 210; 221 and 222 through 220; 152 and 153 through 151 and 150; 132 and 231 through 131; and 300 through 153, 161 and 222. 160 keeps a rule of 013 only, `read_only`, and its note says that nothing is new for it.

### How the frame takes the later waves

Nothing of this is built now. Approving and rejecting a draft, `advise`, statistics and the comparison of two runs become new commands, appended to `COMMANDS`. The draft level becomes a variant of `AccessLevel`, and a draft a new outcome of an apply. A check without probes, or a pause until a time, would be optional members of the requests; until then Q15 rejects them.

### Notes for existing tasks

The rules of section 7 are part of the contract; the notes say which task keeps and tests which rule. What is marked as advice is advice from this design. The main session passes these notes on.

- 100: a workflow file whose bytes are not UTF-8 fails layer 1 and is never accepted, also when it is YAML in UTF-16 or UTF-32, because the `yaml` of an answer and of a request is text (B23, A49). A fault of the syntax is reported with the line and the column (B28). Every message that becomes a finding is one sentence that starts in lower case, has no full stop at the end, names the offending value and holds no secret value (B28).
- 101: the order in which several faults of the file layer are reported is fixed: the same bytes give the same faults in the same order (B26). Its messages have the form of B28, as in the note for 100.
- 111: the store gives, for one workflow, the record, the accepted copy as text, byte for byte, and the paused state; and for a space, all of these for every workflow that exists, without reading a run folder (`workflow_list` reads no history). Removing a workflow (B32) removes the accepted copy and the record and leaves the run folders. The store also lets a record take another `source_file` and another `source_root` while its version, its hash and the accepted copy stay, for case 2 of B31 and for step 3 (b) of B39. What happens to the paused state, to the last scheduled interval and to the version count of a removed workflow is decided by 111 with 221 and 222; the rule a client relies on is B33 for a workflow that exists. Advice, from design review 1: a removal by the reload keeps the paused state and the version count. A file can be gone for one check only, during a sync, and step 4 of B39 then removes its workflow; if the paused state went with it, a workflow that an operator paused would run on its schedule again as soon as the file is back, in a space whose schedules are on.
- 131: gives, for every space, the management mode, the parent, the time zone that a schedule without one is evaluated in, the default for schedules, the variables with the values a step receives, and the pools a step may name with their limits (B37, B43). It gives the workflow files of a folder-managed space, each with its path and the root of its source, which are the files that B38 to B41 speak of. It decides three things that this specification leaves open: with 211, whether a pool that the main file defines is one pool of the daemon or one for each space (B36); whether a space that is added to the configuration, or a changed setting of a space, is seen without a restart, since `daemon_reload` does not read the configuration (B38); and what becomes of the accepted workflows of a space whose management mode is changed (B38).
- 132: gives the names of the secrets that a step of a space may name, the inherited ones included, without a value leaving the provider (B42).
- 140: B21 is one more case of the one check function. For a request that names no space, the function gives the spaces in which the identity has at least the level of the command; the command is then about these spaces and about no other, and it is never refused for want of a space: an identity that has the level nowhere gets no space and no error. An administrator has the level `administrator` in every space, the system space included, and nobody else has a level in the system space (B37). 140 owes the tests of the function without a space: an identity with different levels in several spaces, asked for a level that only some of them reach; an identity with a level in no space; an administrator, who gets every space and the system space; and a member of every other space, who does not get the system space.
- 150: the stub engine implements `Backend`. Its tests cover every cell of the two tables of section 7 and the rules B21 to B43, as far as a stub can keep them: these are the tests that the clients are built against. For the reload, the cases 174 to 204 of `test-cases.md` (kind B) are the tests it owes: each gives the files and the records at the start and the entries and the records at the end, so the stub holds, for a folder-managed space, files with a path, a root, their bytes and what the two layers say of them. The walk over `COMMANDS` that the note of 013 asks for now finds nineteen arms. `workflow_check` answers when its probes have ended, so the server must not give up on a command after a short time; how long a probe may run is 220’s.
- 152: the commands of the CLI over these twelve. `pero check` and `pero apply` read the file and send its text; `pero apply` sends the path of the clone as `source_root`, and `pero check` sends it too, so that both resolve `./` alike. How the CLI finds the root of the clone is 152’s to decide. On `invalid` from an apply the CLI prints the message, which names the first finding, and says that `pero check` gives all of them; it does not call `workflow_check` by itself, because that runs probes. When an answer does not read (`ResponseError::Malformed`), and when the daemon answers `unknown_command` or `bad_request` to a request that the CLI built itself, the CLI calls `daemon_status`, reads the body with `daemon_version`, and when the version is not its own says so and that the daemon has to be restarted. The text of a parameter option is turned into a value from `definition.params` of `workflow_show` (013, D14). Advice: `pero reload` ends with the exit code 1 when an entry is `rejected`, so that a deploy script notices. An answer of `daemon_reload` with no files reads as “everything is accepted”, and that is wrong when no space was reloaded: `pero reload` without a space, called by a user who is a member of no folder-managed space, is such a success (B21, B38). The CLI then says that no space was reloaded; it sees the spaces, the levels and the modes in `daemon_status`. Two entries of one file are printed in the order of the answer (B40).
- 153: twelve more tools, from the entries of `COMMANDS`. A tool is marked as read-only exactly when `read_only` is true, so `workflow_check` is not. An agent that changes a workflow calls `workflow_show`, changes `yaml`, and calls `workflow_apply` with `summary.accepted.version` as `base_version`. An apply has two conflicts. The one of B30 goes away: when the request carried a `base_version`, the agent reads the workflow again and repeats the change. The one of B24 never goes away: the space is folder-managed. So the agent reads `managed_by` of the space in `daemon_status` before it applies or deletes, and the description of the two tools says that they work in API-managed spaces only.
- 160: nothing new: `pero ui` forwards only the commands whose `read_only` is true, so the dashboard cannot check, apply, delete, pause, resume or reload.
- 161: the workflow pages read `workflow_list` and `workflow_show`, and the spaces `daemon_status`. The last runs of a workflow come from `run_list` with its space and its name. The time zone of a schedule that names none is `timezone` of its space.
- 210: the scheduler takes the decision of B34 from `ScheduleStatus::new` and not from a rule of its own. Pause and resume are B33.
- 211: the numbers of B36, whether the commands of hooks and notifications count under the limits, and, with 131, whether a pool that the main file defines is one pool of the daemon or one for each space.
- 220: the report of B25 to B28: the layers and when each runs, the order of the findings, `commands` with the resolved working directories, the messages. A working directory that starts with `./` and has no source root resolves to no folder and is a finding. No message holds a secret value; if a message quotes what a probe wrote, the text is masked as in a step log. How long a probe may run is 220’s to decide. The check that several files name one workflow (B39, step 2) is made by the reload alone and is no part of the report of `workflow_check` or `workflow_apply`. Advice: the daemon logs who ran a check with probes, because a probe is a command that the caller wrote, run as the operating system user of the daemon with the secrets of the space (the note for the person in `docs/open-questions.md`).
- 221: apply and delete, B24 and B29 to B32. The comparison with `base_version` and the write are one step (B30). 221 decides, with 012’s note, whether the version count goes on after a delete, and what the audit record of a delete holds. It also decides whether an apply with the outcome `unchanged` writes an audit record. Such an apply is not without effect: it can change the source root (B31, case 2), and with it which copy of an application the steps of the workflow run, while `accepted_by` and `accepted_at` stay those of the earlier caller, so no answer says afterwards who did it. Advice: 221 records it in the audit trail, with the caller.
- 222: the reload, B38 to B41, and the same four steps for the periodic check, which answers nobody and records `Actor::Daemon` as `accepted_by`. The cases 174 to 204 of `test-cases.md` (kind B) are the tests it owes. The command rejects a rejected file every time (B41), and it finds a file that was renamed or moved with its bytes and its date unchanged (step 3 (b) of B39), so it cannot decide by file dates alone which files to look at. 222 decides: whether the failed notification of the space is sent again for a file that was already reported, and whether several files that name one workflow give one notification or one each; whether an audit record is written when a record follows its file, which changes the source root as an unchanged apply does (the note for 221); and, with 111 and 221, what a removal by the reload keeps (the note for 111, with the advice of design review 1).
- 231: the system space is API-managed, since an administrator changes its workflow with `pero apply`, so `daemon_status` shows it with `managed_by` equal to `api`. Its workflow is accepted with `through` equal to `built_in` and `Actor::Daemon` as `accepted_by`, as `AS` in section 8; an administrator who applies a changed version gets `previous.through` equal to `built_in` in the answer. `workflow_delete` works there as in every API-managed space; when the daemon writes the built-in definition again is 231’s to decide (the concept: only when the workflow is missing).
- 300: implements `Handle<C>` for the nineteen commands through the one guard of the note of 013. For a request whose `space()` is `None` the guard keeps B21: its walk over `COMMANDS` calls each such command with a caller who has a level in no space and gets a success with nothing in it, never `not_found` or `forbidden`. 300 also decides which text the version of the binary is (B35).

## 12. Assumptions

Each is recorded in `docs/open-questions.md` under `## 016-contracts-api-workflows-daemon`.

- A23. The two groups have twelve commands with the names of D26. Apply and change are one command. The workflow schema is a command of the workflow group (013, A17).
- A24. Every read-only command needs the level `reader`, among them the text of a workflow file, the names of the secrets and the variables of a space. Every other command needs `member`, among them delete, resume and reload, which the concept does not name. No command needs `administrator` as its level.
- A25. `workflow_check` is not read-only, because it starts probes. `READ_ONLY` means: changes nothing in the daemon and starts no process.
- A26. A command whose request names no space is about every space in which the caller has at least the level of the command and about no other, and is never refused for want of a space (B21).
- A27. A client learns the spaces from `daemon_status`. A caller with a level in no space still gets the version and the global load. The parent of a space is named only to a caller who has a level in the parent.
- A28. The version of the daemon is a member of the answer of `daemon_status` that stays a string member in every build, and `daemon_version` reads it leniently. Which text it is, is decided by 300.
- A29. The workflow list is not paged, has the space as its only filter, and is ordered by space and then by name. It says nothing about the runs of a workflow and not when the workflow runs next.
- A30. `workflow_show` answers with the summary, the definition as the daemon read it, and the text of the file.
- A31. `paused` in an answer is what holds now: the last pause or resume command or, without one, the default of the space. `changed` is present only when a command was given.
- A32. `workflow_check` takes the text of a file and optionally the root of its clone, works in both management modes, runs the three layers, each only when the layers before it found nothing, and always includes the probes. A file with faults is a success of the command. A note for the person in `docs/open-questions.md` says what this lets a member of a folder-managed space do.
- A33. A check report holds the layers that were run, the findings (a layer, a step key when the finding is about one command, a message) and every command with the working directory it resolved to. It holds no program path and no output of a probe as a member of its own.
- A34. An apply of a file that fails the check is refused with the code `invalid` and a message that names the first finding and how many there are. The whole list comes from `workflow_check`.
- A35. Apply and delete in a folder-managed space are answered with `conflict`, before the file is read and before the workflow is looked for. This is a fixed place in the order of B5 of 013 for these two commands: after B3, before B4.
- A36. A `base_version` must be the accepted version. With a `base_version`, a workflow that does not exist is answered with `conflict`.
- A37. An apply of the bytes that are already accepted keeps the version and who accepted it and when, takes the source root of the request, and answers with the outcome `unchanged`.
- A38. Delete carries no base version. Runs that are under way finish, and the history stays.
- A39. A pause of a workflow whose last command was a pause succeeds and records nothing, and the same for resume. Both are allowed for a workflow without a schedule and in a folder-managed space. A workflow without a paused state gets one from either command.
- A40. The load is three numbers per limit: the limit, the steps that run and the steps that are ready and wait. The global numbers are shown to every caller, and the numbers of a pool are those of the whole pool, shared with the parent. Whether a pool that the main configuration file defines is one pool of the daemon or one for each space is passed on to 131 and 211.
- A41. `daemon_reload` reads workflow files only, needs `member`, covers one space or every space in which the caller is a member, skips API-managed spaces, and answers when it is done. It lists every file that is not accepted as it is, every time. A workflow whose file is gone is removed from the space. A46 to A48 say what the reload does when files and workflow names are not one to one.
- A42. `secret_names` includes the names inherited from the parent, and `space_vars` gives the values that a step receives; both need `reader`.
- A43. A `source_root` must start with `/`. Nothing else of the path is checked when the request is read.
- A44. `pero prune`, `pero install`, the settings of the daemon and of a space, and the audit trail have no command of the API. Of the audit record, the first version shows: who accepted the current version of a workflow, in every summary; who accepted the version before it, in the answer of an apply; and who started a run, in the run views of 013. It shows through no command what 111 writes beyond that: who deleted a workflow, and who accepted the versions before the previous one.
- A45. The acceptance tests of this task are in a folder of their own, next to the frozen folder of 013.
- A46. When several workflow files of one space name one workflow, the reload rejects every one of them, in one source or in several, whatever their bytes and whichever of them the workflow was accepted from, and the accepted version stays. The finding has the layer `environment` and names the other file. Only a file that passes layer 1 names a workflow. The reload alone makes this check, not `workflow_check` and not `workflow_apply`, and a name is unique within one space, not between a space and its parent (B39, step 2).
- A47. A workflow file whose bytes are the accepted copy of the workflow that it names, at another path or under another root than the record has, is checked against layer 2 with its own root. When it passes, the record takes the file and the root, and the version, who accepted it and when stay; the file has no entry in the answer. When it fails, it is rejected and nothing changes (B39, step 3 (b)).
- A48. The reload removes a workflow exactly when no workflow file of the space names it and the file that its record names was not rejected by this reload. So a rejected file changes nothing and removes nothing; a file whose `name` changed gives one `accepted` and one `removed` entry, in this order; and a file that is moved and broken in one change loses its workflow (B39, step 4; B40).
- A49. A workflow file that is not UTF-8 is never accepted: it fails layer 1, although YAML also allows UTF-16 and UTF-32. The text of a workflow travels as a JSON string in `workflow_show`, `workflow_check` and `workflow_apply` (B23).
