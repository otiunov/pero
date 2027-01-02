# 167-cli-run-changes: specification

Design iteration 2, after design review 1 (`design-review-1.md`): `pero run` has one arguments type and one function (its finding P1-1), and `notes.md` lists where each finding is answered. Board line: “Proposed by the 152 design (section on the split) and ruled by its design review 1: confirmed. `run --param`, `rerun`, `resume`, `cancel`, in `pero-api`. P3-8: 167 to 171 all add neighbouring lines to `crates/pero-api/src/cli/mod.rs`; one `pero-api` task in development at a time, and the publishes are ordered. From 166 design review 1: its specification names for each command the help line, one sentence, and the full usage, which 172 wires as they stand (166, AD2), as section 5.9 of the 152 specification did for the four.” Part: API, CLI, MCP, crate `pero-api`. Depends on 152, which is merged.

“152” with a letter and a number (G1, E2, V3, RN1, D5) is a statement or a decision of `tasks/152-cli/spec.md`; “166” of `tasks/166-cli-wire/spec.md`; “159” of `tasks/159-api-stub-run-changes/spec.md`; “013” of `tasks/013-contracts-api/spec.md`. `S`, `J` and `L` are those of 152, sections 5.2 and 5.4.

## 1. Scope

In scope, all of it in the module `pero_api::cli`:

- `pero run` with parameters: the option `--param NAME=VALUE`. The arguments type of the command, `RunArgs`, gains the field `params`, and its function, `run`, sends the parameters. There is no second type and no second function for the command.
- Three new commands, each as an arguments type and a function: `pero rerun`, `pero resume`, `pero cancel`.
- For each of the four: the help line and the full usage (section 5.6), and what 172 and 300 call (section 5.7).
- `pero run --param` in the binary. No file of the crate `pero` changes for it: the variant `Run` of the binary holds `pero_api::cli::RunArgs` and its arm calls `pero_api::cli::run`, so the binary has the option from the merge of this task on, and this task holds it with cases that start the binary (section 7).
- One added line in a frozen file of 152, `tests/acceptance/tests/cli/arguments.rs`, which the acceptance test author of this task writes (section 7.1), and three markers in the documents of 152 (D18).

Out of scope:

- The crate `pero`. This task touches no file of it. The three new commands reach the binary with 172-cli-wire-rest.
- The daemon side of the four commands: 304-daemon-run-changes, with the engine tasks 204 and 207. The stub engine and the server are used as they are; no file of `crates/pero-api/src/stub/` or `crates/pero-api/src/server/` changes.
- `pero runs`, `pero show` (168), `pero logs` (169), the workflow commands (170), `pero check`, `pero apply`, `pero delete` (171).
- Contracts, the client (`crates/pero-api/src/client.rs`), the acceptance harness in `tests/acceptance/src/`, and every frozen acceptance target. The one exception is the one line of section 7.1 in the target of 152.
- Features of the second and third wave (`CLAUDE.md`, “Scope”): a run for a period, `run_after` with its run parameter for dependents, tokens and the runner level. The four commands have no option for any of them, and `clap` refuses such an option as unknown (ARG6).

## 2. What exists

- `pero_api::cli` (152): `OutputArgs { json }`; `RunArgs { space, workflow, output }` and `run(args, client, out)`, which sends one `run_start` without parameters; `CliError` with the variants `Client`, `Output`, `Unreadable`, `OtherVersion`, `Json` and `Rejected`; the private functions `ask`, which sends one request and checks the version of the daemon after a failure that a difference of versions explains, and `emit`, the one write of a command; and `text::json_line`, which is `J`. A module beside `daemon.rs` reaches them with `use super::{…}`, as `daemon.rs` does.
- The contract (013, 016): `RunStartRequest { space, workflow, params: BTreeMap<ParamName, ParamValue> }`, whose `params` is left out when it is empty; `RunRerunRequest { space, workflow, run_id, from_step }`, in which `from_step` is required; `RunResumeRequest` and `RunCancelRequest`, both `{ space, workflow, run_id }`. All four answer `RunResponse { run: RunSummary }` and need the level `member`. `WorkflowShowRequest { space, workflow }` answers `WorkflowDetail { summary, definition, yaml }` and needs the level `reader`; `definition.params` is a `BTreeMap<ParamName, ParamDef>`, and `ParamDef::kind` is a `ParamType`: `string`, `number`, `bool` or `choice`. A `RunSummary` holds no parameter.
- The stub engine (159) answers the four commands and `workflow_show` (154).
- The binary (166): `Commands::Run(pero_api::cli::RunArgs)`, whose arm calls `pero_api::cli::run` with the client of the binary and the locked standard output. No code of the crate `pero` builds a `RunArgs` as a literal; its unit tests read the fields `space` and `workflow` of a parsed one. `parse` of the binary adds the usage of the command to a wrong usage that `clap` shows without one (166, WU3).
- `RunArgs` is built as a literal in three places of the tree, and a fourth field stops each from compiling until the literal has its fourth line:
  - case 5 of 152, in the frozen file `tests/acceptance/tests/cli/arguments.rs` (section 7.1);
  - the unit test `run_prints_the_run_id_alone_and_does_not_hide_a_failure` in `crates/pero-api/src/tests.rs`;
  - the function that runs every command once, in `crates/pero-api/src/tests/cli_commands.rs` (section 9 for both).
- Frozen, and kept by this task without a change:
  - The cases 47 to 52 of 152 run `pero run` as a process, without `--param`.
  - 166 (HP3) holds the help line of `run`: `Starts a run of a workflow and prints its run id, or with --json the answer of the daemon`. The unit tests of the crate `pero` compare `Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>`, which `--param` does not change.

## 3. Decisions

- **D1. `pero run` has one arguments type and one function: `RunArgs` gains the field `params`, and `run` sends the parameters.** 152, D3: “One argument type and one function for each command”, and its section 4, whose table gives `--param` to the command `pero run` that exists; `CLAUDE.md`, “Commands”: a crate “exposes the `clap` arguments type of that command and an async function that runs it”. 152 itself extended the `RunArgs` of 020 by the field `output` and added no type. Design iteration 1 had a second pair, `StartArgs` and `start`, so that no frozen line changed; design review 1 ruled against it (P1-1): after 172 the first pair would have had no caller but tests, and step 2a would have frozen the second pair for good. The field is declared behind `output`, so that the help keeps `--json` in front of `--param`. The one frozen literal of `RunArgs` gets its fourth line through that review (D17). Assumption A1.
- **D2. A run is named by three positional arguments, `SPACE WORKFLOW RUN_ID`, and a step by `--from STEP`.** It is the table of 152, section 4, and the address of a run in the contract (013, D11 and A6: “A run is named by its space, its workflow and its run id”, and a run id is unique only among the runs of its workflow). `SPACE` and `WORKFLOW` are the two positional arguments of `pero run`, in the same order. There is no second way: no abbreviation of a run id, no word such as `latest`, no option for the space.
- **D3. `pero rerun` needs `--from STEP`.** The concept, “Rerun from a step”: “The command reruns the chosen step and all steps after it”; the contract requires `from_step`; 152, section 4, writes `--from STEP`. The CLI chooses no step itself, and it could not: a workflow can have more than one step without a dependency, so “the first step” is no step that the CLI can name. Choosing one would be a rule of the daemon and a change of the contract first. Assumption A6, confirmed by design review 1 (ruling 3), and an entry for the person.
- **D4. `--param NAME=VALUE`, once for each parameter, split at the first `=`.** 152, section 4. The concept, “Parameters, context and variables”, names no command line. Assumption A2.
- **D5. The CLI itself refuses only what it can judge without the daemon, as a wrong usage with the exit code 2: an argument of `--param` without `=`, a name that cannot be the name of a parameter, and a name that is given twice.** The first two cannot be written into a request at all, and for the third the request, a map, has one place for two values. Everything else is judged by the daemon. `CLAUDE.md`, “Commands” (2 is a wrong usage) and “Design rules” (the CLI is a thin client). Assumptions A2 and A3.
- **D6. A parameter is sent as a typed value, and the type comes from the definitions that `workflow_show` returns.** 013, D14: a start request carries typed values, the daemon converts nothing, and “A client that has only text, such as the CLI, reads the definitions first, through the show command of the workflow group”; 152, section 4. So `pero run` with a parameter sends two requests, and without one it sends the one request of 152 (RN1, frozen). The levels are ordered: `workflow_show` needs `reader` and `run_start` needs `member`, so whoever may start may show. A reader passes the first request and is answered `forbidden` at the second, and a caller who does not see the space is answered `not_found` at the first. Guessing the type from the text instead would make `--param label=250` a number, which contradicts the contract; letting the daemon take texts would reopen 013, D14. Confirmed by design review 1 (ruling 1).
- **D7. The conversion never refuses: a text that is no value of the declared type, and a name that the workflow does not declare, are sent as a text, and the daemon answers `invalid`.** The daemon is the one judge of a parameter (the concept: “The daemon checks types before the start”; 013, D14), so the CLI, `pero mcp` and a caller with curl get the same answer and the same message for the same fault. A second judge in the CLI could also be wrong: the accepted version can change between the two requests. A value is then converted by the older definitions and judged by the newer ones, and the outcome is a run that the daemon accepts by its own check or an `invalid` with its message, never a run with a wrongly typed value. Assumption A4.
- **D8. A number is written as JSON writes it, and a boolean as `true` or `false`.** The request is JSON, and `serde_json` reads the text as it reads the same text in a request body. Nothing is trimmed and no other spelling is known. Assumption A5.
- **D9. No new variant of `CliError`, and no new exit code.** 152, D6: 0, 1 and 2. A wrong usage is an error of `clap` from the arguments type, which the binary answers with 2; every failure of a request is one of the variants that exist.
- **D10. `pero run` and `pero rerun` print the run id of the new run; `pero resume` and `pero cancel` print one sentence that names the run.** 152, D5 and 5.8: the first line of `pero run` is frozen, and a rerun also creates a run, whose id a person needs next. A resume and a cancel are accepted at once and carried out later (013, section 7: “the run reaches `cancelled` later”), so the sentence says “requested” and no status. Assumption A7.
- **D11. No command of the four waits, asks or repeats.** 152, E3 and G1. `pero resume` runs a lost step again “on the caller’s responsibility” (the concept, “Needs attention”): the command is that decision, and a prompt would stop a script and an agent. Assumption A8.
- **D12. Nothing secret is taken on the command line, and the help of `--param` says that the option is not for a secret.** `CLAUDE.md`, “One binary and the wrapper”: “Nothing secret is passed in arguments, because the process list shows them”; the concept, “Variables and parameters are different things” and “Run parameters stay in the run folder”. A person can take `--param token=…` for a way to hand a secret to a step; the help of `--param` is the place that says it is not (SEC3). The line is short, because the workspace builds `clap` without `wrap_help` and a line of the help is never wrapped (design review 1, P3-4): it names the process list, and that a run keeps its parameters in its run folder is left to the documentation.
- **D13. The bulk is one new file. `cli/mod.rs` gets the two additions that every sibling task has, a `mod` line and a `pub use` statement, and the change of `RunArgs` and `run`, where no sibling has a line.** The board line (P3-8). Section 9 and WRK2, which lists the five places.
- **D14. The acceptance cases call the functions in the test process, and five of them start the binary for `pero run --param`.** 152, section 7: a command that the binary does not have yet is called as a function, and that holds for `pero rerun`, `pero resume` and `pero cancel`, which 172 wires. `pero run` is in the binary, and it takes `--param` with the type (D1), so this task holds that with cases through `Sandbox::pero`, as the cases 47 to 52 of 152 do. Section 7.
- **D15. No new crate and no new dependency.** Section 8.
- **D16. The CLI does not measure a start request.** A request of more than `MAX_REQUEST_BYTES` (one mebibyte) is answered `too_large` by the daemon, or fails while it is written (020, T4). Only parameter values of that size reach it. The check of a size before a request is sent belongs to the slice that sends files (152, section 11, for 171). Assumption A9.
- **D17. One line of a frozen file of 152 is added, through the specification review of this task.** `CLAUDE.md`, “Tests”: acceptance tests “are frozen: a change goes through specification review”, and “A change that went through specification review is made by the acceptance test author”. Design review 1 of this task is that review; it gives the line, who writes it and the checks, and section 7.1 repeats them. The line agrees with the specification of 152: case 5 still parses the same three command lines and compares with the same values, and a `RunArgs` without `--param` has an empty `params`.
- **D18. The documents of 152 get three markers that begin “(Text of 167:”.** As D18 of 152 did for 159: a sentence of a merged specification that a later task changes gets a marker behind it, so that a reader of 152 is not misled. The designer places them in this iteration: in `tasks/152-cli/spec.md` behind the code of `RunArgs` in section 5.1 and at RN1, and in `tasks/152-cli/test-cases.md` at case 5. They say that `RunArgs` has a fourth field, that RN1 to RN3 hold as written without `--param`, and that the literal of case 5 has one more line.

## 4. The commands

| Command | Arguments | Requests | Output for a person |
| --- | --- | --- | --- |
| `pero run` | `SPACE WORKFLOW`, `--param NAME=VALUE` any number of times, `--json` | without a parameter: `run_start`. With one: `workflow_show`, then `run_start` | the run id of the new run |
| `pero rerun` | `SPACE WORKFLOW RUN_ID`, `--from STEP` (required), `--json` | `run_rerun` | the run id of the new run |
| `pero resume` | `SPACE WORKFLOW RUN_ID`, `--json` | `run_resume` | `resume requested for the run <run id>` |
| `pero cancel` | `SPACE WORKFLOW RUN_ID`, `--json` | `run_cancel` | `cancel requested for the run <run id>` |

With `--json` each writes `J` of the answer of its last request, a `RunResponse`. Each is a thin client: it reads no file and no workflow, and the definitions of the parameters come from the API. Each command has one arguments type and one function (152, D3).

## 5. Interface

All of it is in the crate `pero-api` and is exported from `pero_api::cli`. `RunArgs` and `run` stay where they are, in `crates/pero-api/src/cli/mod.rs`; everything that is new is in the new file `crates/pero-api/src/cli/run_changes.rs`.

### 5.1 The arguments types and the functions

```rust
/// The values of `--param`, by the name of the parameter.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParamArgs {
    /// For each `--param NAME=VALUE` the text behind its first `=`, by the name in front of it.
    pub values: BTreeMap<ParamName, String>,
}

impl clap::Args for ParamArgs { /* written by hand, section 5.2 */ }
impl clap::FromArgMatches for ParamArgs { /* written by hand, section 5.2 */ }

/// The arguments of `pero run`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
pub struct RunArgs {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
    #[command(flatten)]
    pub output: OutputArgs,
    #[command(flatten)]
    pub params: ParamArgs,
}

/// The arguments of `pero rerun`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
pub struct RerunArgs {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
    /// The run id of the earlier run.
    pub run_id: RunId,
    /// The first step that runs again. The steps before it are not run: the new run reuses their results.
    #[arg(long, value_name = "STEP")]
    pub from: StepId,
    #[command(flatten)]
    pub output: OutputArgs,
}

/// The arguments of `pero resume`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
pub struct ResumeArgs {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
    /// The run id of the run that needs attention.
    pub run_id: RunId,
    #[command(flatten)]
    pub output: OutputArgs,
}

/// The arguments of `pero cancel`.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
pub struct CancelArgs {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
    /// The run id of the run to stop.
    pub run_id: RunId,
    #[command(flatten)]
    pub output: OutputArgs,
}

pub async fn run(args: RunArgs, client: &Client, out: &mut dyn Write) -> Result<(), CliError>;
pub async fn rerun(args: RerunArgs, client: &Client, out: &mut dyn Write) -> Result<(), CliError>;
pub async fn resume(args: ResumeArgs, client: &Client, out: &mut dyn Write) -> Result<(), CliError>;
pub async fn cancel(args: CancelArgs, client: &Client, out: &mut dyn Write) -> Result<(), CliError>;
```

`Write` is `std::io::Write`, `Client` is `pero_api::client::Client`, `BTreeMap` is that of `std::collections`. `SpaceName`, `WorkflowName`, `RunId` and `StepId` are those of `pero_contracts`, and `ParamName` is `pero_contracts::workflow::ParamName`. `OutputArgs` and `CliError` are those of 152, unchanged.

`RunArgs` and `run` are those of 152 with one change each. The type has a fourth field, `params`, declared last, behind `output`: `clap` lists the options of the help in the order of the fields, so `--json` stays in front of `--param`. Its other three fields, with their types, their order and their doc comments, and its derives are as they were. The function keeps its name and its signature, and it now sends the parameters (RUN1 to RUN4). There is no `StartArgs` and no `start`.

No type is `#[non_exhaustive]`, and every field is public: a test builds each type as a literal. No type has a short option. The doc comment of a field is its line in the help; each is one paragraph.

Nothing else of this task is public. The type of one parsed `--param`, the error of its parser and the function of the conversion (section 5.3) are private to the module, or `pub(crate)` where a unit test of the crate needs them.

### 5.2 The option `--param`

`ParamArgs` adds one option to the command it is flattened into:

- the long name `--param`, no short name and no alias;
- one value for each occurrence, with the value name `NAME=VALUE`, so that the help shows `--param <NAME=VALUE>`;
- any number of occurrences, each with its value: `--param a=1 --param b=2`. One occurrence takes one value and no value is split at a comma or at a space;
- not required;
- this line in the help, of 94 characters: `Give a parameter a value, once for each parameter. Not for a secret: the process list shows it`. No other help text of the four commands is longer than the 97 characters of the line of `--from`.

The value of one occurrence is read by a parser that splits it at its first `=` (PAR1 to PAR3). When `clap` has accepted the whole command line, `ParamArgs` collects the occurrences into `values` and refuses a name that stands twice (PAR4).

The parser of one value returns a typed error whose `Display` text is the *reason* that `clap` writes behind `invalid value '<the argument>' for '--param <NAME=VALUE>': `:

| Fault | Reason |
| --- | --- |
| no `=` in the argument `<a>` | `the parameter <a as {:?} writes it> has no '=': a parameter is given as NAME=VALUE`, for example `the parameter "limit" has no '=': a parameter is given as NAME=VALUE` |
| the text in front of the first `=` is no `ParamName` | the `Display` text of the `ParamNameError` that `ParamName::new` returns for it, unchanged |

A name that stands twice is an error that `ParamArgs` builds itself: `clap::Error::new(ErrorKind::ArgumentConflict)` with the two context values `ContextKind::InvalidArg` and `ContextKind::PriorArg` both set to the text `--param <name>=<VALUE>`, where `<name>` is the name and `<VALUE>` is that word in angle brackets. `clap` writes it as `error: the argument '--param limit=<VALUE>' cannot be used multiple times`. The error is built this way, and not with `clap::Error::raw`, because `clap` gives a raw error of an arguments type the usage of the top-level command; this one has no usage of its own, so `parse` of the binary adds the usage of `pero run` to it, as it does for a value that a parser refuses (166, section 5.1 and WU3).

One way to build `ParamArgs` that the prototype of this design showed to work with `clap` 4.6 and the features of the workspace: a private struct with `#[derive(clap::Args)]` and the one field `#[arg(long = "param", value_name = "NAME=VALUE")] params: Vec<T>`, where `T` is the private type of one parsed value with a `FromStr`; `impl clap::Args for ParamArgs` hands `augment_args` and `augment_args_for_update` to that struct; `impl clap::FromArgMatches for ParamArgs` reads that struct from the matches and then collects. The two update functions of `FromArgMatches` replace the value with what the two reading functions return. The developer may build it another way; the grammar, the kinds of the errors and the texts above are the interface.

### 5.3 The value of a parameter in the request

For a `--param` with the name `n` and the text `t`, and the `definition.params` of the answer of `workflow_show`:

| The definition of `n` | The text `t` | The value in `params` of `run_start` |
| --- | --- | --- |
| none: the workflow declares no `n` | any | `ParamValue::String(t)` |
| `string` or `choice` | any | `ParamValue::String(t)` |
| `bool` | exactly `true` | `ParamValue::Bool(true)` |
| `bool` | exactly `false` | `ParamValue::Bool(false)` |
| `bool` | any other | `ParamValue::String(t)` |
| `number` | a *number text* | `ParamValue::Number(x)`, where `x` is what `serde_json::from_str::<serde_json::Number>(t)` returns |
| `number` | any other | `ParamValue::String(t)` |

A *number text* is a text that is a JSON number from its first character to its last and that `serde_json` reads: an optional `-`; then `0`, or a digit from 1 to 9 followed by any number of digits; then optionally `.` and at least one digit; then optionally `e` or `E`, an optional `+` or `-`, and at least one digit; and `serde_json::from_str::<serde_json::Number>` returns `Ok` for it. `serde_json::from_str` alone also accepts white space around a number, so the conversion also asks that the first character is `-` or an ASCII digit and the last one an ASCII digit.

What follows, as the prototype showed it with `serde_json` as the workspace builds it:

| Text | Sent as | Text | Sent as |
| --- | --- | --- | --- |
| `250` | `250` | `007` | `"007"` |
| `-3` | `-3` | `+5` | `"+5"` |
| `0` | `0` | `.5` | `".5"` |
| `0.5` | `0.5` | `5.` | `"5."` |
| `3` and `3.0` | `3` and `3.0`, two different values (011: a number is kept as it was written) | `0x10` | `"0x10"` |
| `1e3` and `1E3` | `1000.0`: the spelling with an exponent is not kept | `1_000` | `"1_000"` |
| `2.50` | `2.5` | `NaN`, `Infinity` | `"NaN"`, `"Infinity"` |
| `-0` | `-0.0` | `1e999` | `"1e999"`: `serde_json` refuses a number out of range |
| `18446744073709551615` | that whole number | a space before or behind `250` | the text with its space |
| `18446744073709551616` | a number with a fraction, about 1.8 times ten to the 19th: a whole number that fits neither `i64` nor `u64` is read as the daemon reads it from a request body | the empty text | `""` |

So on the command line a number is written as in JSON, without a `+`, without leading zeros, without a separator of thousands and without a space, and a boolean is `true` or `false` in lower case.

### 5.4 The output

| Command | Without `--json` | With `--json` |
| --- | --- | --- |
| `pero run` | the run id of the answer of `run_start`, and a line feed | `J` of that answer |
| `pero rerun` | the run id of the answer of `run_rerun`, which is the id of the new run, and a line feed | `J` of that answer |
| `pero resume` | `resume requested for the run `, the run id of the answer, and a line feed | `J` of that answer |
| `pero cancel` | `cancel requested for the run `, the run id of the answer, and a line feed | `J` of that answer |

A run id is a value of a base type and is written as it is (152, G3). The run id is the one of the answer, not the one of the arguments. No text for a person holds the status of the run, and nothing of the answer of `workflow_show` is written. The first line of `pero run` is the interface that 020 froze; the other three texts are texts for a person and no interface (152, D5), and a script reads `--json`.

### 5.5 Errors and exit codes

The functions return the `CliError` of 152 and no new variant. The binary gives the codes of `CLAUDE.md`: 0 for `Ok`; 1 for an `Err`, with the one line `pero: ` and `S(L(e))` on standard error (166, EL1 and EL2); 2 for a wrong usage, which is an answer of `clap` and no `CliError`.

What each error code of the contract means for the four commands. “The request” is any request that a command sends, `workflow_show` of `pero run` among them.

| Code | When a daemon answers it to these requests (013, section 7; 016) | The command |
| --- | --- | --- |
| `unauthenticated` | the caller is no user that the daemon knows | E2: fails with the message |
| `forbidden` | the caller is a reader of the space and the request is one of the four run commands | E2 |
| `not_found` | the space is not visible to the caller; the workflow has no accepted version (`workflow_show`, `run_start`, `run_rerun`); the run does not exist (`run_rerun`, `run_resume`, `run_cancel`) | E2 |
| `invalid` | `run_start`: a parameter that the workflow does not declare, or a value that its definition refuses. `run_rerun`: `from_step` is no step of the accepted version | E2 |
| `conflict` | `run_start`: the limit on parallel runs. `run_rerun`: the earlier run cannot be the base of a rerun in its state, or the limit. `run_resume`: the run does not need attention. `run_cancel`: the run is finished | E2 |
| `too_large` | the body of the request has more than `MAX_REQUEST_BYTES` bytes (D16) | E2 |
| `internal` | a fault of the daemon | E2 |
| `unavailable` | the daemon is stopping | E2 |
| `method_not_allowed` | never to a request of this client, which is always a `POST` | E2 |
| `unknown_command`, `bad_request` | never to a request of this client by a daemon of the same version | V2 to V4: the version of the daemon is asked once, and the failure names both versions when they differ |

E2 for every row: the command returns `CliError::Client(ClientError::Response(ResponseError::Api(error)))`, `L` of it is the message of the daemon, unchanged, nothing was written, and no further request is sent. The code is not written and chooses no exit code (152, D6 and D7).

### 5.6 The help lines and the usages

The line of each command in the help, one sentence, as `clap` writes it, without the full stop. 172 writes it as the doc comment of the variant (166, AD2).

| Command | Line |
| --- | --- |
| `run` | `Starts a run of a workflow and prints its run id, or with --json the answer of the daemon` (the line of 166, unchanged) |
| `rerun` | `Starts a new run from a step of an earlier run: that step and every step after it run again` |
| `resume` | `Continues a run that needs attention: the lost step runs again, on your responsibility` |
| `cancel` | `Stops a run that is not finished` |

The full usages, as the binary shows them:

| Command | The full usage |
| --- | --- |
| `run` | `Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>` (unchanged by `--param`) |
| `rerun` | `Usage: pero rerun [OPTIONS] --from <STEP> <SPACE> <WORKFLOW> <RUN_ID>` |
| `resume` | `Usage: pero resume [OPTIONS] <SPACE> <WORKFLOW> <RUN_ID>` |
| `cancel` | `Usage: pero cancel [OPTIONS] <SPACE> <WORKFLOW> <RUN_ID>` |

`clap` writes the full usage in the help and in most wrong usages, and a shorter one in some (166, section 5.3). An arguments type that is parsed alone, through a wrapper named `pero` as the acceptance cases do, shows the same line without the name of the command: `Usage: pero [OPTIONS] --from <STEP> <SPACE> <WORKFLOW> <RUN_ID>`.

The lines of the arguments and the options in the help are the doc comments of section 5.1 and the line of section 5.2, each without its last full stop:

| Argument | Line |
| --- | --- |
| `<SPACE>` | `The space of the workflow` |
| `<WORKFLOW>` | `The name of the workflow` |
| `<RUN_ID>` | `The run id of the earlier run` (`rerun`), `The run id of the run that needs attention` (`resume`), `The run id of the run to stop` (`cancel`) |
| `--from <STEP>` | `The first step that runs again. The steps before it are not run: the new run reuses their results` |
| `--param <NAME=VALUE>` | `Give a parameter a value, once for each parameter. Not for a secret: the process list shows it` |
| `--json` | the line of 152: `Print the answer of the daemon as one line of JSON, for a script` |

In the help of `pero run` the line of `--json` stands in front of the line of `--param` (section 5.1). The doc comment of an arguments type is no help text: the line of a command is the doc comment of its variant in the binary.

### 5.7 What 172 and 300 call

The variants of `Commands` in `crates/pero/src/main.rs`, with the lines of the help. They stand in this order behind `Vars` and in front of what follows (166, AD3):

```rust
/// Starts a run of a workflow and prints its run id, or with --json the answer of the daemon.
Run(pero_api::cli::RunArgs),
/// Starts a new run from a step of an earlier run: that step and every step after it run again.
Rerun(pero_api::cli::RerunArgs),
/// Continues a run that needs attention: the lost step runs again, on your responsibility.
Resume(pero_api::cli::ResumeArgs),
/// Stops a run that is not finished.
Cancel(pero_api::cli::CancelArgs),
```

`Run` is the variant that exists, and nothing of it changes, neither in this task nor in 172: its type is `pero_api::cli::RunArgs`, its arm calls `pero_api::cli::run`, and its doc comment is the line that 166 froze. Because the type itself takes `--param`, the binary has `pero run --param` from the merge of this task on (BIN1 to BIN5).

172 adds `Rerun`, `Resume` and `Cancel` directly behind `Run`. Each arm is the arm of `Run`: the client of the one function of the binary (166, CM7), the function of section 5.1 with the locked standard output, and `?`. `reads_config` answers for the three new variants what it answers for `Run`. The exit codes are 0, 1 and 2 and nothing else (section 5.5). A wrong usage that `clap` shows without a usage gets the usage of its command from `parse` of the binary, as today: for the four these are a value that a parser refuses (a space, a workflow, a run id, a step, an argument of `--param`), an option without its value, and a parameter that is given twice (section 5.2). The functions and the client write no log record (152, G1).

## 6. Behaviour

“The daemon” is whatever answers on the socket of the client. A *request* is one call of `Client::call`. “Refused” is an error of `clap` whose `exit_code()` is 2 and whose `use_stderr()` is true. The *kind* of such an error is its `kind()`, a `clap::error::ErrorKind`.

### The arguments

- ARG1. `RunArgs` accepts what it accepted in 152, with the same values of its three earlier fields: the two positional arguments and `--json` (152, G6). It also accepts `--param` with one value, any number of times, before, between and behind the positional arguments, as `--param NAME=VALUE` and as `--param=NAME=VALUE`. Without `--param`, `params.values` is empty, so `params` equals `ParamArgs::default()`.
- ARG2. `RerunArgs` accepts three positional arguments in the order space, workflow, run id, the option `--from` with one value, as `--from STEP` and as `--from=STEP`, at any place, and `--json`. The value of `--from` is the field `from`.
- ARG3. `ResumeArgs` and `CancelArgs` accept three positional arguments in the order space, workflow, run id, and `--json`.
- ARG4. Each value is read by the `FromStr` of the type of its field. A text that is no `SpaceName`, no `WorkflowName`, no `RunId` or no `StepId` at its place is refused. So a run is named by its whole run id and by nothing else.
- ARG5. These are refused: a missing positional argument; a further positional argument; `pero rerun` without `--from`; `--from` twice; `--from` or `--param` without a value; `--json` twice or with a value (152, G6); an option that the type does not have, a short option among them.
- ARG6. No type of the four has an option for a feature outside the first version (152, G8). In particular these are refused as unknown: for `RunArgs`, `--from`, `--to`, `--interval`, `--run-after`, `--with-dependents` and `--token`; for `RerunArgs`, `--param`; for `ResumeArgs` and `CancelArgs`, `--from`, `--param` and `--force`.
- ARG7. `--help` of each of the four types is an error of `clap` whose `exit_code()` is 0. Its text names `--json`, holds the usage of the type as a line (section 5.6, without the name of the command when the type is parsed through a wrapper named `pero`), and for `RunArgs` holds `--param <NAME=VALUE>` on a line behind the line of `--json` (152, G7).

### The option `--param`

- PAR1. The argument of one `--param` is split at its first `=`: the text in front of it is the name, and the text behind it is the value, character for character. The value may be empty and may hold further `=`, commas and spaces; nothing is trimmed, neither of the name nor of the value, and nothing is split a second time. `label=a=b` has the name `label` and the value `a=b`. A name with a space in front of it or behind it is therefore no parameter name (PAR3).
- PAR2. An argument without `=` is refused with the kind `ValueValidation`, and the text of the error holds the reason of section 5.2 for it. The empty argument is one of them.
- PAR3. An argument whose name is no `ParamName` (the empty name of `=5`, `Limit`, `1x`, `a b`, `limit` with a space in front of it or behind it, a name of 65 characters) is refused with the kind `ValueValidation`, and the text of the error holds the `Display` text of the `ParamNameError` of that name.
- PAR4. A name that stands in more than one `--param` is refused with the kind `ArgumentConflict`, also when the values are equal, and the text of the error holds `the argument '--param <name>=<VALUE>' cannot be used multiple times` with the name in the place of `<name>`. The check comes after everything that `clap` refuses itself, and the error carries no usage (section 5.2).
- PAR5. `ParamArgs::values` has one entry for each `--param`: the name and the value of PAR1.
- PAR6. PAR2 to PAR4 are the only faults of a parameter that the CLI finds itself. They are found when the arguments are parsed, so no request is sent for them.

### The value of a parameter

- CNV1. The value that `pero run` sends for a `--param` is the value of the table in section 5.3 for its name, its text and the `definition.params` of the answer of `workflow_show`.
- CNV2. For a parameter of the type `string` or `choice`, and for a name that the answer does not define, the value is the text as a JSON string, character for character, with a space at its start or at its end kept. The text is not compared with `choices`.
- CNV3. For a parameter of the type `bool` the text `true` is sent as the JSON value `true` and the text `false` as `false`. Every other text, `True`, `1`, `yes` and `true` with a space in front of it or behind it among them, is sent as a JSON string.
- CNV4. For a parameter of the type `number` a number text is sent as the JSON number that `serde_json` reads from it, and every other text as a JSON string. A text with a white space at its start or at its end is no number text.
- CNV5. The conversion refuses nothing and returns no error. What the daemon answers to the value is the answer of the command (D7): for a value that the definition refuses and for a name that the workflow does not declare, the daemon answers `invalid`, and the command fails with its message (E2).
- CNV6. The conversion reads `definition.params` of the answer and nothing else of it.

### `pero run`

- RUN1. `run` with an empty `params` does what it did in 152 (RN1 to RN3): one request, `run_start`, whose body has no member `params`, and the output of section 5.4. It does not ask `workflow_show`.
- RUN2. `run` with at least one `--param` sends `workflow_show` for the space and the workflow of the arguments first, and then `run_start` for the same two, with `params` holding exactly one entry for each `--param`, by CNV1. A parameter that is not given is not in the request and gets its default from the daemon. When both are answered, these are the two requests of the command, in this order.
- RUN3. When `workflow_show` fails, the command fails with that failure (E1, E2, V2 to V4), `run_start` is not sent, and nothing is written.
- RUN4. The output is that of section 5.4, from the answer of `run_start`.
- RUN5. What stays of 152: `OutputArgs` and `CliError`, with their fields and their variants; the name and the signature of `run`; and the three fields `space`, `workflow` and `output` of `RunArgs`, with their types, their order and their doc comments, and the derives of the type. `RunArgs` gains the one field `params`, declared last (section 5.1), and nothing else.

### `pero rerun`

- RER1. It sends one request, `run_rerun`, with the space, the workflow and the run id of the arguments and with `from_step` equal to `from`.
- RER2. Without `--json` it writes the run id of the answer and a line feed; with it, `J` of the answer.

### `pero resume`

- RES1. It sends one request, `run_resume`, with the space, the workflow and the run id of the arguments.
- RES2. Without `--json` it writes `resume requested for the run `, the run id of the answer and a line feed; with it, `J` of the answer.

### `pero cancel`

- CAN1. It sends one request, `run_cancel`, with the space, the workflow and the run id of the arguments.
- CAN2. Without `--json` it writes `cancel requested for the run `, the run id of the answer and a line feed; with it, `J` of the answer.
- CAN3. A cancel that the daemon answers with a success is a success of the command, also for a run that already has a cancel request (013, A21): the command compares nothing with an earlier state.

### Every command of the four

- ALL1. G1 to G5 of 152 hold for `run`, `rerun`, `resume` and `cancel`: each works through the client it is given, writes only to `out`, at most once and with one `write_all`, after its last request was answered, and has written nothing when it returns an error; a write that fails gives `CliError::Output`.
- ALL2. E1 to E3 and V2 to V5 of 152 hold for every request of the four, `workflow_show` among them: a daemon that cannot be reached, an error of the daemon, and the check of the version after an answer that does not read and after `unknown_command` and `bad_request`. A command asks the version at most once and sends nothing after it.
- ALL3. No command waits for the run, repeats a request, asks the caller anything or reads the standard input (D11).
- ALL4. The functions return no variant of `CliError` that 152 does not have, and the crate defines no exit code (D9).

### Nothing secret

- SEC1. No option and no argument of the four types is meant for a secret, none is read from an environment variable or from a file, and no command prompts.
- SEC2. A command writes the value of a parameter into its `run_start` request and nowhere else: not to `out`, with or without `--json` (a `RunResponse` holds no parameter), and not to the log. An answer of `clap` to a wrong usage names an argument as the caller gave it (166, EL5), and a message of the daemon can name a value; both are no output of the command function.
- SEC3. The line of `--param` in the help says that the option is not for a secret, and why: the process list shows the value (section 5.2).

### The help

- HLP1. The help lines and the usages of section 5.6 are what 172 wires. Nothing in the code of this task holds the line of a command.
- HLP2. Every doc comment of a field of the four types, and the help of `--param`, is one paragraph, so that `clap` writes one line for it, and none holds the word `wrapper` (166, HP4).

### `pero run --param` in the binary

The crate `pero` is not changed (section 5.7). “The binary” is the `pero` process that `Sandbox::pero` of the acceptance harness starts, with the socket of the sandbox.

- BIN1. `pero run SPACE WORKFLOW` with one or more `--param NAME=VALUE`, against a daemon that accepts the run: the exit code is 0, the standard output is the run id of the new run and a line feed, the standard error is empty, and the run has the values (RUN2).
- BIN2. With a parameter that is given twice: the exit code is 2, the standard output is empty, and no request is sent. The standard error has the line `error: the argument '--param <name>=<VALUE>' cannot be used multiple times`, with the name in the place of `<name>`, and the line `Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>`, which `parse` of the binary adds (166, WU3). It holds no value of the parameter.
- BIN3. With an argument of `--param` that its parser refuses (PAR2, PAR3): the exit code is 2, the standard output is empty, and no request is sent. The standard error has the line `error: invalid value '<the argument>' for '--param <NAME=VALUE>': ` followed by the reason of section 5.2, and the line `Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>`.
- BIN4. With a request that fails, a value that the daemon refuses among them: the exit code is 1, the standard output is empty, and the standard error is the one line `pero: ` and `S(L(e))` (166, EL1 and EL2), which for an error of the daemon is `pero: ` and its message.
- BIN5. `pero run --help` asks no daemon: the exit code is 0 and the standard error is empty. The first line of the standard output is the help line of `run` (section 5.6; 166, HP3), one line is `Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>`, one line holds `--json` and ends with its line of section 5.6, and a later line holds `--param <NAME=VALUE>` and ends with its line of section 5.6.

### The work

- WRK1. The diff of the developer touches the files of section 9 and no other.
- WRK2. `crates/pero-api/src/cli/mod.rs` changes in these five places and in no other:
  1. one added line, `mod run_changes;` (or `pub(crate) mod run_changes;`), between `mod daemon;` and `pub(crate) mod text;`;
  2. one added statement, `pub use run_changes::{CancelArgs, ParamArgs, RerunArgs, ResumeArgs, cancel, rerun, resume};`, between the line `pub use daemon::{…};` and the line `pub use text::safe_text;`. It names these seven and nothing else, and the formatter leaves it on one line;
  3. in `RunArgs`, two added lines behind the field `output`: `#[command(flatten)]` and `pub params: ParamArgs,`;
  4. the function `run`: its doc comment, which now says what the command does with `--param`, and its body. Its signature line stays;
  5. the `use` lines at the top, as far as the new body of `run` asks: a name that the file no longer uses falls away, and `std::collections::BTreeMap` is one when the map of the request is built in `run_changes.rs`.

  The module documentation, `VERSION`, `OutputArgs`, `CliError`, `ask`, `explain` and `emit` do not change. The parser of `--param`, the conversion and the request `workflow_show` are in `run_changes.rs`; `run` reaches them through a function that is not public outside the module `cli`. In the prototype of this design the diff of the file was 10 added and 5 removed lines.
- WRK3. Of the files under `tests/acceptance/tests/cli/` only `arguments.rs` changes, by the one added line of section 7.1. With it the target `cli` passes its 54 tests; the targets `cli_wire` and `skeleton` pass their 27 and 42 tests unchanged; and the unit tests of the crate `pero` pass without a change of that crate.
- WRK4. The two `RunArgs` literals of the unit tests of `pero-api` get the one line `params: crate::cli::ParamArgs::default(),` behind their field `output`: the one in `crates/pero-api/src/tests.rs` and the one in `crates/pero-api/src/tests/cli_commands.rs`. Besides it, `tests.rs` gets the one line `mod cli_run_changes;`, and no other line of the two files changes.

## 7. How the acceptance cases run the commands

The cases are a new target, `tests/acceptance/tests/cli_run_changes/`. Cargo finds it by its folder; `tests/acceptance/Cargo.toml` does not change, because `clap` is a development dependency of the acceptance crate since 152.

- All cases but five run in the test process, as the cases 1 to 46 of 152 do: a case calls a function of section 5.1 with a `Client` on the socket of a `Sandbox` and a writer of its own, inside `within` of the harness, on a test of the flavor `local`. What answers is `Served` with the stub engine or with `Canned`. `pero rerun`, `pero resume` and `pero cancel` are only called this way: the binary has them from 172 on, and 172 has the cases that run them as processes.
- Five cases start the binary, for `pero run --param` (BIN1 to BIN5), as the cases 47 to 52 of 152 do: a test that is not async serves the stub on the socket of a sandbox with `stub(seed)` of `support` and calls `on.sb.pero(&["run", …])`, or `Sandbox::new().pero(&["run", "--help"])` for the help, and reads `code`, `stdout` and `stderr` of the result. `Sandbox::pero` gives the process the socket and the clock file of the sandbox. No `pero daemon` process is started, and the binary is started in no other way.
- The helpers of 152 are taken in unchanged: `main.rs` of the target has `#[path = "../cli/support.rs"] #[allow(dead_code)] mod support;`. The file is not copied: the specification of 152 does not say to copy it, and the targets of the engine take a frozen `support.rs` in the same way. What the target needs beyond it (the texts, the seeds and the readers of `test-cases.md`) is in a file of its own, `kit.rs`.
- Arguments are parsed by the wrapper of `support`, `parse::<A>` and `parsed::<A>`, which is the grammar that the binary puts behind `pero <command>`.
- The names `pero_exe`, `get_program`, `get_envs` and `current_exe` stand in no file of the target (027, section 12).
- No case waits for time: no command of this task sleeps. The only waits are those of `Served`, of `http_request`, of `within` and of `Sandbox::run`, which have the watchdog of the harness.
- What a case may not rest on is the list of F2 of design review 1 of 159 and of 152, section 11: a second resume; the status in an answer of a resume, of a cancel or of a start; that a created run stays `queued`; the parameters of a rerun; the limit on parallel runs outside the states of 159, LM2; a base of a rerun that is `queued` or needs attention; a NUL in a value, and which of two faulty parameters an answer names; the texts of 159, section 5.5; that nothing is recorded behind `internal`; the interval of a started run; and the value of `RUN_ID_TRIES`. A message of the stub is never a literal: it is `msg`, the message that the same server gives to the same request.

### 7.1 The change of the frozen file of 152

Ruled by design review 1 of this task, which is the specification review that `CLAUDE.md`, “Tests”, asks for (D17).

The file is `tests/acceptance/tests/cli/arguments.rs`, and the change is one added line in its case 5 and nothing else:

```rust
    let run = |on: bool| RunArgs {
        space: space("demo"),
        workflow: workflow("hello"),
        output: json(on),
        params: pero_api::cli::ParamArgs::default(),
    };
```

The path of `ParamArgs` is written in full on purpose: with `ParamArgs` added to the `use` line of the file, the formatter breaks that line into three, and the change is no longer one line.

It agrees with the specification of 152: case 5 still parses the same three command lines and compares with the same values, and a `RunArgs` without `--param` has an empty `params` (ARG1), so G6, section 5.1 and RN1 of 152 hold as written.

Who and when: the acceptance test author, in step 2a of this task, together with the new target. Neither the new target nor the target `cli` compiles between step 2a and the development of this task, because `ParamArgs` and the field do not exist yet; that is the state of every target whose product code is still to come. The developer does not touch the file.

The checks, which the cases 51 and 52 of `test-cases.md` hold:

- `git diff --numstat main -- tests/acceptance/tests/cli/arguments.rs` prints one line, with 1 added and 0 removed lines, and no other file below `tests/acceptance/tests/cli/` differs from main.
- `cargo fmt --all --check` is clean.
- With the product code in place, the target `cli` passes its 54 tests, `cli_wire` its 27 and `skeleton` its 42, and the unit tests of the crate `pero` pass without a change of that crate.

The files for the freeze record of the board, after step 2a: everything below `tests/acceptance/tests/cli_run_changes/`, and beside it `tests/acceptance/tests/cli/arguments.rs`.

## 8. Dependencies

No crate is new to the workspace, and `crates/pero-api/Cargo.toml` does not change: `clap`, `serde_json`, `thiserror` and `pero-contracts` are what the new file uses, and the crate lists them. The hand-written error of section 5.2 needs the feature `error-context` of `clap`, which the workspace turns on. The lightness budget is not touched: the client commands are a few hundred lines in a binary that already holds `clap` and the client.

## 9. Files this task may touch

The task owns the crate `pero-api`, and of it the module `pero_api::cli`.

| Who | Files |
| --- | --- |
| Developer | `crates/pero-api/src/cli/run_changes.rs` (new): everything of section 5 but `RunArgs` and `run`. `crates/pero-api/src/cli/mod.rs`: the five places of WRK2. `crates/pero-api/src/tests/cli_run_changes.rs` (new): the unit tests. `crates/pero-api/src/tests.rs`: the one line `mod cli_run_changes;`, behind `mod cli_commands;`, and the one line `params: crate::cli::ParamArgs::default(),` in the `RunArgs` literal of the test `run_prints_the_run_id_alone_and_does_not_hide_a_failure`. `crates/pero-api/src/tests/cli_commands.rs`: the same one line in its one `RunArgs` literal (WRK4). `tasks/167-cli-run-changes/notes.md` |
| Acceptance test author | `tests/acceptance/tests/cli_run_changes/` (new). `tests/acceptance/tests/cli/arguments.rs`: the one added line of section 7.1. `tasks/167-cli-run-changes/notes.md` |
| Designer | `tasks/167-cli-run-changes/spec.md`, `test-cases.md`, `notes.md`, and the section `## 167-cli-run-changes` of `docs/open-questions.md`. The three markers of D18, which begin “(Text of 167:”: in `tasks/152-cli/spec.md` behind the code of section 5.1 and at RN1, and in `tasks/152-cli/test-cases.md` at case 5; they are placed with design iteration 2 |

Not touched: every file of `crates/pero`; `crates/pero-api/src/lib.rs`, `client.rs`, `cli/daemon.rs`, `cli/text.rs`, `stub/` and `server/`; `crates/pero-api/Cargo.toml` and `Cargo.lock`; every other crate; `tests/acceptance/src/` and `tests/acceptance/Cargo.toml`; every file below `tests/acceptance/tests/cli/` but `arguments.rs`; the frozen tests of every other task.

Where the five slices meet. 167 to 171 each add a `mod` line and a `pub use` statement to `cli/mod.rs`, and a `mod` line to `crates/pero-api/src/tests.rs`. The formatter keeps each of these lists in the order of the names, so the places are forced: `mod run_changes;` stands directly behind `mod daemon;`, where a module named `logs` also goes, and directly in front of a module named `runs`. Two slices that add next to the same line meet in a conflict that is resolved by keeping both lines in the order of the names. That is why one `pero-api` task is in development at a time and the publishes are ordered (the board line). The other changes of this task in `cli/mod.rs` are inside `RunArgs` and `run` and in the `use` lines that `run` needs, where no sibling has a line. This task adds nothing else to a shared file: no variant of `CliError`, no text in the module documentation of `mod.rs`, nothing in `lib.rs`.

No change is needed in another crate or in the contracts, and no task is proposed.

## 10. Size and split

The task fits one pull request that a reviewer can read in one session. The product change is one new file of about 250 lines (four types, three functions of a few statements each, the parser of one `--param`, the collection with its one error, the conversion and the request for the definitions) and about fifteen changed lines in `cli/mod.rs`. The unit tests are one new file, and two literals get a line. The acceptance target has 43 cases, 38 in the test process and 5 that start the binary, most of them a seed or a canned answer and one comparison, with the helpers of 152 taken in; one line is added to a frozen file of 152. There is no split.

## 11. Notes for other tasks

The paragraphs are the final ones of design review 1 of this task (its section “Rows for the board”), copied as they stand, so that the main session can put each on the board as it is. They replace the notes of design iteration 1: the one for 172 is new, because the variant Run of the binary is not rewired, the one for 170 gained a sentence, and the others were confirmed. The row of 167 holds once the design is approved. No paragraph has a vertical bar or a straight quotation mark.

- **167-cli-run-changes.** “From 167 design review 1: one arguments type for pero run. RunArgs gains the field params and run handles the parameters; there is no StartArgs and no start. The frozen file tests/acceptance/tests/cli/arguments.rs of 152 changes by one added line in its case 5, which the acceptance test author of 167 writes in step 2a and which went through this specification review. The freeze record of 167 names that file beside everything below tests/acceptance/tests/cli_run_changes/, and before the merge git diff --numstat main of that file prints 1 0. The crate pero is not touched: pero run --param is in the binary from the merge of 167 on, and 167 holds process cases for it.”
- **168-cli-runs.** “From 167 design review 1, which confirms the note of 167 design 1: a run is named on the command line by the three positional arguments SPACE WORKFLOW RUN_ID, as the fields space, workflow and run_id of the arguments type with the types of the contracts. There is no shared address type, so pero show declares the same three fields with the same help lines: The space of the workflow, The name of the workflow, and a line that starts with The run id of. pero show is where a person sees what the commands of 167 did: the parameters of a run with the names that were overridden, the cancel and resume requests with who sent them, and for a rerun the run it is based on and its first step. A module named runs has its mod line in cli/mod.rs and in crates/pero-api/src/tests.rs directly behind the one of run_changes; whichever of the two tasks comes second keeps both lines in the order of the names.”
- **169-cli-logs.** “From 167 design review 1, which confirms the note of 167 design 1: the address of a run is the three positional arguments SPACE WORKFLOW RUN_ID of 167, section 5.1, declared again in the arguments type of pero logs, with STEP behind them. A module named logs has its mod line between the lines of daemon and run_changes, next to the line of 167; the later task keeps both.”
- **170-cli-workflows.** “From 167 design review 1, which confirms the note of 167 design 1 with one addition: pero workflow SPACE WORKFLOW is where a person looks up what pero run --param takes, so it shows for each parameter its name, its type as the word string, number, bool or choice, its choices, its default and its description. The help of --param lists no type. A number is given to --param as JSON writes it and a boolean as true or false; print a default in that same form, and a text default as the text itself without the quotes of JSON, so that a person can copy it behind NAME=.”
- **171-cli-check-apply.** “From 167 design review 1, which confirms the note of 167 design 1: 167 adds no variant to CliError and does not measure a request before it is sent. If the check of a size against MAX_REQUEST_BYTES goes into the one function that every command sends through, pero run --param gets it too. If it stays with the commands that send a file, a start request with parameter values of a mebibyte is answered too_large by the daemon or fails while it is written, with the code 1 either way.”
- **172-cli-wire-rest.** “From 167 design review 1, which replaces the note of 167 design 1: the review ruled one arguments type for pero run, so RunArgs itself takes --param, the variant Run of the binary stays as 166 left it with its arm and its doc comment, and pero run --param is in the binary from the merge of 167 on with its process cases in the target of 167. 172 adds the variants Rerun, Resume and Cancel directly behind Run, in the order of 166, AD3, with the help lines and the full usages of section 5.6 of the 167 specification. Each arm is the arm of Run with its own function, and reads_config answers for the three what it answers for Run. Hold with process cases for the three: the help line and the full usage of each; rerun without --from as a wrong usage with the code 2; a run id or a step that its parser refuses and --from without its value, each with the usage of its command that parse of the binary adds; and against the served stub one success as text and with --json and one failure with the code 1 and its one line. For the case against a pero daemon process (166, AD10) the rows are a rerun, a resume and a cancel of a run that is not there and a run --param of a workflow that is not there, each answered the same twice and compared with what that daemon answers and with no text; the skeleton answers the three and workflow_show with unavailable today. A run, a rerun, a resume or a cancel of something that exists is no row.”
- **304-daemon-run-changes.** “From 167 design review 1, which confirms the note of 167 design 1: pero run with a parameter sends workflow_show and then run_start, and the accepted version can change between the two, so the daemon judges every value against the version that it starts and the CLI judges nothing. A text that is no value of the declared type, and a name that the workflow does not declare, arrive as a JSON string and must be answered invalid; the message is the whole of what the person sees, so it names the parameter and the value, and for a choice the choices. Numbers arrive as serde_json reads the text: 3 and 3.0 are two values, and 1e3 arrives as 1000.0. The CLI prints no status for a resume or a cancel and does not wait; it treats every success of run_cancel alike, a second cancel too. pero rerun always sends from_step and never a parameter. Which parameter values a rerun gets is a matter of 304 and 207; the help of pero rerun says nothing about them.”
- **300-assembly.** “From 167 design review 1, which confirms the note of 167 design 1: Run and the three variants that 172 adds take their client from the one function of the binary and answer in reads_config as Run does; nothing of 167 reads a configuration. What only a real daemon can show for these commands, as one list: that a value of --param reaches a step as its environment variable, PERO_PARAM_REGION for the parameter region, and stands in the context of the run with its name among the overridden ones; that a number and a boolean reach the step in the form the engine gives them; that pero rerun creates a run whose earlier steps are reused; that pero resume runs the lost step of a run that needs attention again; that pero cancel stops a running step within its grace time and the run ends as cancelled; that a reader is refused each of the four with one line and the code 1; and that the second pero cancel of a run succeeds.”

## 12. Assumptions

Each is also in `docs/open-questions.md`, section `167-cli-run-changes`, with its question.

- A1. `pero run` has one arguments type and one function: `RunArgs` gains the field `params`, `run` sends the parameters, and the one frozen literal of `RunArgs`, in case 5 of 152, gets one added line. Ruled by design review 1 of this task (P1-1), which replaced the second pair of design iteration 1; the binary has `--param` from the merge of this task on (D1, D17).
- A2. A parameter is given as `--param NAME=VALUE`, once for each parameter, split at the first `=`; the value may be empty and is kept as it is given (D4, PAR1).
- A3. The CLI refuses, as a wrong usage with the code 2, an argument without `=`, a name that is no parameter name, and a name that is given twice. Two values for one name are not “the last one wins” (D5, PAR2 to PAR4).
- A4. Everything else is the daemon’s: a value of the wrong type, a text that is no choice and a name that the workflow does not declare are sent as a text and answered `invalid`, with the code 1 (D7, CNV5).
- A5. The CLI asks `workflow_show` first and takes the types from its answer (D6). A number is written as in JSON and read by `serde_json`; a boolean is `true` or `false`; nothing is trimmed; `1e3` is sent as `1000.0`, and a whole number beyond 64 bits as a number with a fraction (D8, section 5.3). Confirmed by design review 1: the contract forces the two requests (its ruling 1), and the numbers are read as `serde_json` reads every request of this API.
- A6. `pero rerun` needs `--from STEP` (D3). Confirmed by design review 1: a workflow can have more than one step without a dependency, so there is no first step that the CLI could name.
- A7. The texts for a person: the run id alone for `pero run` and `pero rerun`; `resume requested for the run <id>` and `cancel requested for the run <id>`; no status (D10, section 5.4).
- A8. No command of the four waits for the run, and `pero resume` and `pero cancel` ask nothing before they act (D11).
- A9. The CLI does not measure a start request against `MAX_REQUEST_BYTES` (D16).
- A10. The help lines of `rerun`, `resume` and `cancel`, and the line of `--param`, `Give a parameter a value, once for each parameter. Not for a secret: the process list shows it`, which says that the option is no place for a secret (section 5.6, D12).
- A11. `pero rerun` has no `--param`: the contract carries no parameter for a rerun (013, D14), and which values a rerun gets is the daemon’s.

## 13. For the person

What a person should see, each with the default that this design takes. Design review 1 went through the six: none has to wait for the person and none blocks the task. It confirmed the defaults of 1 to 5 and ruled on 6.

1. **`pero rerun` without `--from`.** The start of this task wrote the option as optional. The default: it is required, because the API requires the step and the concept speaks of “the chosen step”. If a rerun without it should pick a step, for example the first step that failed, that is a rule of the daemon and a change of the contract first.
2. **A parameter that is given twice.** The default: a wrong usage. Other tools let the last one win; here a second value would silently replace the first in the run.
3. **A value that does not fit its type.** The default: the daemon refuses it, with the code 1 and its message, for example that the value `"abc"` does not match the parameter type number. The CLI could refuse it itself with the code 2, since it has the definitions; it does not, so that there is one judge and one message for every client.
4. **Other spellings of a boolean and of a number.** The default: only `true` and `false`, and a number as JSON writes it. `yes`, `1`, `True`, `+5`, `.5` and `1 000` are refused by the daemon as texts.
5. **A number with an exponent or beyond 64 bits.** The default: `1e3` reaches the run as `1000.0`, and a whole number that fits neither 64-bit type becomes a number with a fraction and can lose digits, as it does in any JSON request of this API. Keeping every spelling would be a change of how the whole workspace builds `serde_json`.
6. **One type for `pero run`.** Design iteration 1 kept `RunArgs` and `run` as they were and added a second pair for `--param`, because a frozen case of 152 builds `RunArgs` as a literal. Design review 1 ruled the other way (P1-1), and this iteration follows it: `pero run` has one type, `RunArgs` with the new field `params`, and that frozen case gets one added line through the review. The person can overrule the ruling. The cost of this way is one changed line in a frozen file; the cost of the other is a second public pair for the same command, which step 2a would freeze and which could not be taken out later without a larger change of frozen tests.

## 14. What was verified, and what was not

Verified by a prototype of the one-type form of this iteration, in a scratch copy of the tree under `target/`, on macOS, never committed. The copy is the task branch with main merged in. The prototype is the product file, the five places of `cli/mod.rs`, the one line in each of the three `RunArgs` literals, and a target of the acceptance crate that takes `../cli/support.rs` in with `#[path]`.

- `RunArgs` with its fourth field compiles with the hand-written `ParamArgs` flattened into it, and the crate `pero` compiles and passes its 40 unit tests without a change. The frozen targets pass: `cli` with the one added line of section 7.1, 54 tests; `cli_wire`, 27; `skeleton`, 42. The unit tests of `pero-api` pass with the two literals extended, 136 tests. `cargo fmt --check` of `pero-api` and of `pero` is clean, and so is `rustfmt --check` of `arguments.rs` with its added line; `cargo clippy -p pero-api -p pero --all-targets -- -D warnings` is clean. The diff of `cli/mod.rs` is 10 added and 5 removed lines, and that of `arguments.rs` is 1 added line.
- The arguments types parse the command lines of ARG1 to ARG3 and refuse those of ARG5, ARG6 and PAR2 to PAR4, with the kinds and the texts of section 5.2, the two names with a space among them.
- The usages and the help lines of section 5.6, in a command with the four as subcommands and through the wrapper of `support`, with the line of `--param` as section 5.2 words it and behind the line of `--json`; and that an error built with `clap::Error::raw` in an arguments type under a subcommand is shown with `Usage: pero <COMMAND>`, which is why section 5.2 does not build it that way.
- 41 rows of the table of section 5.3 through the command, as the `params` of the `run_start` request, the three rows with a space in a boolean or a choice among them. The table for 42 texts and the four types through the function of the conversion ran in design iteration 1; the function did not change.
- Against the stub engine over a Unix socket: a start without a parameter, with one and with four typed parameters, whose values and `overridden` names `run_show` returns; the answers `invalid`, `not_found`, `forbidden`, `unauthenticated`, `conflict` and `internal`; a rerun with its trigger, interval and run attempt, and its errors, the limit on parallel runs among them; a resume and a cancel with their recorded requests and who sent them, a second cancel, and their errors.
- Against `Canned`: the bodies of the requests of the four; that `run` with an empty `params` sends one `run_start` without a member `params`; that a cancel whose answer has `cancel_requested` true is one request; for each of the six places where a request of the four can fail, every error code of the contract, the check of the version after `unknown_command`, after `bad_request` and after an answer that does not read, and that no request follows a failure; a socket that nobody serves; and the literal bodies `R`, `R_ODD`, `R_ASKED`, `W` and `W_ODD` of `test-cases.md`, with the output of `--json` equal to the body character for character.
- Through the binary, started with `Sandbox::pero` against the served stub: BIN1 to BIN5, with the texts of the cases 61 to 65 of `test-cases.md`.
- Six seeded faults, one run each: the name of a parameter trimmed, the text of a boolean trimmed, the text of a choice trimmed and a second `run_cancel` are each caught by the rows and the part that this iteration added and by nothing that design iteration 1 had; the two fields of `RunArgs` in the other order fail the cases 10 and 65; and a `run` that always asks `workflow_show` fails the cases 28, 33, 34 and 37, and case 51 of 152.

Not verified:

- Nothing ran on Linux in the designer’s sessions. Design review 1 reports that it ran the one-type form there: its own target, and the frozen targets `cli` and `cli_wire`.
- No case was run as the acceptance test author will write it; the prototype checked each kind of case, not each case.
- The unit cases 39 to 43 and the seeded faults 54 to 59 were not run in this iteration; design review 1 reports its runs of 54 to 60 against the form of iteration 1.
- `pero rerun`, `pero resume` and `pero cancel` through the binary: 172 wires them. Nothing ran against a `pero daemon` process or against a daemon that serves the four commands (304, 300).
- `scripts/check.sh` was not run on the prototype as a whole; the commands above ran alone.
