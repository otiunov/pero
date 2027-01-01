# 167-cli-run-changes: specification

Design iteration 1. Board line: “Proposed by the 152 design (section on the split) and ruled by its design review 1: confirmed. `run --param`, `rerun`, `resume`, `cancel`, in `pero-api`. P3-8: 167 to 171 all add neighbouring lines to `crates/pero-api/src/cli/mod.rs`; one `pero-api` task in development at a time, and the publishes are ordered. From 166 design review 1: its specification names for each command the help line, one sentence, and the full usage, which 172 wires as they stand (166, AD2), as section 5.9 of the 152 specification did for the four.” Part: API, CLI, MCP, crate `pero-api`. Depends on 152, which is merged.

“152” with a letter and a number (G1, E2, V3, RN1, D5) is a statement or a decision of `tasks/152-cli/spec.md`; “166” of `tasks/166-cli-wire/spec.md`; “159” of `tasks/159-api-stub-run-changes/spec.md`; “013” of `tasks/013-contracts-api/spec.md`. `S`, `J` and `L` are those of 152, sections 5.2 and 5.4.

## 1. Scope

In scope, all of it in the module `pero_api::cli`:

- `pero run` with parameters: the option `--param NAME=VALUE`, as a new arguments type `StartArgs` and a new function `start`, beside `RunArgs` and `run`, which stay as they are.
- Three new commands, each as an arguments type and a function: `pero rerun`, `pero resume`, `pero cancel`.
- For each of the four: the help line and the full usage that 172 wires (section 5.6), and what 172 and 300 call (section 5.7).

Out of scope:

- The crate `pero`. This task touches no file of it. The three new commands and `--param` reach the binary with 172-cli-wire-rest. Until then `pero run` of the binary is the command of 152, without `--param`.
- The daemon side of the four commands: 304-daemon-run-changes, with the engine tasks 204 and 207. The stub engine and the server are used as they are; no file of `crates/pero-api/src/stub/` or `crates/pero-api/src/server/` changes.
- `pero runs`, `pero show` (168), `pero logs` (169), the workflow commands (170), `pero check`, `pero apply`, `pero delete` (171).
- Contracts, the client (`crates/pero-api/src/client.rs`), the acceptance harness in `tests/acceptance/src/`, and every frozen acceptance target, that of 152 (`tests/acceptance/tests/cli/`) among them.
- Features of the second and third wave (`CLAUDE.md`, “Scope”): a run for a period, `run_after` with its run parameter for dependents, tokens and the runner level. The four commands have no option for any of them, and `clap` refuses such an option as unknown (ARG6).

## 2. What exists

- `pero_api::cli` (152): `OutputArgs { json }`; `RunArgs { space, workflow, output }` and `run(args, client, out)`, which sends one `run_start` without parameters; `CliError` with the variants `Client`, `Output`, `Unreadable`, `OtherVersion`, `Json` and `Rejected`; the private functions `ask`, which sends one request and checks the version of the daemon after a failure that a difference of versions explains, and `emit`, the one write of a command; and `text::json_line`, which is `J`. A module beside `daemon.rs` reaches them with `use super::{…}`, as `daemon.rs` does.
- The contract (013, 016): `RunStartRequest { space, workflow, params: BTreeMap<ParamName, ParamValue> }`, whose `params` is left out when it is empty; `RunRerunRequest { space, workflow, run_id, from_step }`, in which `from_step` is required; `RunResumeRequest` and `RunCancelRequest`, both `{ space, workflow, run_id }`. All four answer `RunResponse { run: RunSummary }` and need the level `member`. `WorkflowShowRequest { space, workflow }` answers `WorkflowDetail { summary, definition, yaml }` and needs the level `reader`; `definition.params` is a `BTreeMap<ParamName, ParamDef>`, and `ParamDef::kind` is a `ParamType`: `string`, `number`, `bool` or `choice`. A `RunSummary` holds no parameter.
- The stub engine (159) answers the four commands and `workflow_show` (154).
- Frozen, and kept by this task without a change:
  - Case 5 of 152 (`tests/acceptance/tests/cli/arguments.rs`) builds `RunArgs { space, workflow, output }` as a literal. A fourth field of `RunArgs` would stop the whole target from compiling.
  - The cases 47 to 52 of 152 run `pero run` as a process, without `--param`.
  - 166 (HP3) holds the help line of `run`: `Starts a run of a workflow and prints its run id, or with --json the answer of the daemon`. The unit tests of the crate `pero` compare `Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>`.

## 3. Decisions

- **D1. `pero run` with parameters is a second arguments type and a second function, and `RunArgs` and `run` are not changed.** `StartArgs` flattens `RunArgs` and the new `ParamArgs`; `start` does what `run` does when no parameter is given. The frozen literal of case 5 of 152 leaves no other way that changes no frozen test (152, section 5.1: “No argument type is `#[non_exhaustive]`: a test builds one as a literal”; `CLAUDE.md`, “Tests”: acceptance tests are frozen). 172 replaces the type of the variant `Run` and the function of its arm. The names follow the API command, `run_start`. Assumption A1.
- **D2. A run is named by three positional arguments, `SPACE WORKFLOW RUN_ID`, and a step by `--from STEP`.** It is the table of 152, section 4, and the address of a run in the contract (013, D11 and A6: “A run is named by its space, its workflow and its run id”, and a run id is unique only among the runs of its workflow). `SPACE` and `WORKFLOW` are the two positional arguments of `pero run`, in the same order. There is no second way: no abbreviation of a run id, no word such as `latest`, no option for the space.
- **D3. `pero rerun` needs `--from STEP`.** The concept, “Rerun from a step”: “The command reruns the chosen step and all steps after it”; the contract requires `from_step`. The CLI chooses no step itself. Assumption A6, and an entry for the person.
- **D4. `--param NAME=VALUE`, once for each parameter, split at the first `=`.** 152, section 4. The concept, “Parameters, context and variables”, names no command line. Assumption A2.
- **D5. The CLI itself refuses only what it can judge without the daemon, as a wrong usage with the exit code 2: an argument of `--param` without `=`, a name that cannot be the name of a parameter, and a name that is given twice.** The first two cannot be written into a request at all, and for the third the request, a map, has one place for two values. Everything else is judged by the daemon. `CLAUDE.md`, “Commands” (2 is a wrong usage) and “Design rules” (the CLI is a thin client). Assumptions A2 and A3.
- **D6. A parameter is sent as a typed value, and the type comes from the definitions that `workflow_show` returns.** 013, D14: a start request carries typed values, the daemon converts nothing, and “A client that has only text, such as the CLI, reads the definitions first, through the show command of the workflow group”; 152, section 4. So `pero run` with a parameter sends two requests, and without one it sends the one request of 152 (RN1, frozen).
- **D7. The conversion never refuses: a text that is no value of the declared type, and a name that the workflow does not declare, are sent as a text, and the daemon answers `invalid`.** The daemon is the one judge of a parameter (the concept: “The daemon checks types before the start”; 013, D14), so the CLI, `pero mcp` and a caller with curl get the same answer and the same message for the same fault. A second judge in the CLI could also be wrong: the accepted version can change between the two requests, and the run starts from the version that the daemon has then. Assumption A4.
- **D8. A number is written as JSON writes it, and a boolean as `true` or `false`.** The request is JSON, and `serde_json` reads the text as it reads the same text in a request body. Nothing is trimmed and no other spelling is known. Assumption A5.
- **D9. No new variant of `CliError`, and no new exit code.** 152, D6: 0, 1 and 2. A wrong usage is an error of `clap` from the arguments type, which the binary answers with 2; every failure of a request is one of the variants that exist.
- **D10. `pero run` and `pero rerun` print the run id of the new run; `pero resume` and `pero cancel` print one sentence that names the run.** 152, D5 and 5.8: the first line of `pero run` is frozen, and a rerun also creates a run, whose id a person needs next. A resume and a cancel are accepted at once and carried out later (013, section 7: “the run reaches `cancelled` later”), so the sentence says “requested” and no status. Assumption A7.
- **D11. No command of the four waits, asks or repeats.** 152, E3 and G1. `pero resume` runs a lost step again “on the caller’s responsibility” (the concept, “Needs attention”): the command is that decision, and a prompt would stop a script and an agent. Assumption A8.
- **D12. Nothing secret is taken on the command line, and the help says that a parameter is no secret.** `CLAUDE.md`, “One binary and the wrapper”: “Nothing secret is passed in arguments, because the process list shows them”; the concept, “Variables and parameters are different things” and “Run parameters stay in the run folder”. A person can take `--param token=…` for a way to hand a secret to a step; the help of `--param` is the place that says it is not (SEC3).
- **D13. The bulk is one new file, and `cli/mod.rs` gets two additions.** The board line (P3-8). Section 9.
- **D14. The acceptance cases run in the test process.** 152, section 7: a command that the binary does not have yet is called as a function. No case of this task starts a process. Section 7.
- **D15. No new crate and no new dependency.** Section 8.
- **D16. The CLI does not measure a start request.** A request of more than `MAX_REQUEST_BYTES` (one mebibyte) is answered `too_large` by the daemon, or fails while it is written (020, T4). Only parameter values of that size reach it. The check of a size before a request is sent belongs to the slice that sends files (152, section 11, for 171). Assumption A9.

## 4. The commands

| Command | Arguments | Requests | Output for a person |
| --- | --- | --- | --- |
| `pero run` | `SPACE WORKFLOW`, `--param NAME=VALUE` any number of times, `--json` | without a parameter: `run_start`. With one: `workflow_show`, then `run_start` | the run id of the new run |
| `pero rerun` | `SPACE WORKFLOW RUN_ID`, `--from STEP` (required), `--json` | `run_rerun` | the run id of the new run |
| `pero resume` | `SPACE WORKFLOW RUN_ID`, `--json` | `run_resume` | `resume requested for the run <run id>` |
| `pero cancel` | `SPACE WORKFLOW RUN_ID`, `--json` | `run_cancel` | `cancel requested for the run <run id>` |

With `--json` each writes `J` of the answer of its last request, a `RunResponse`. Each is a thin client: it reads no file and no workflow, and the definitions of the parameters come from the API.

## 5. Interface

All of it is in the crate `pero-api`, in the new file `crates/pero-api/src/cli/run_changes.rs`, and is exported from `pero_api::cli`.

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

/// The arguments of `pero run` with its parameters.
#[derive(Debug, Clone, PartialEq, Eq, clap::Args)]
pub struct StartArgs {
    #[command(flatten)]
    pub run: RunArgs,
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

pub async fn start(args: StartArgs, client: &Client, out: &mut dyn Write) -> Result<(), CliError>;
pub async fn rerun(args: RerunArgs, client: &Client, out: &mut dyn Write) -> Result<(), CliError>;
pub async fn resume(args: ResumeArgs, client: &Client, out: &mut dyn Write) -> Result<(), CliError>;
pub async fn cancel(args: CancelArgs, client: &Client, out: &mut dyn Write) -> Result<(), CliError>;
```

`Write` is `std::io::Write`, `Client` is `pero_api::client::Client`, `BTreeMap` is that of `std::collections`. `SpaceName`, `WorkflowName`, `RunId` and `StepId` are those of `pero_contracts`, and `ParamName` is `pero_contracts::workflow::ParamName`. `RunArgs`, `OutputArgs` and `CliError` are those of 152, unchanged. No type is `#[non_exhaustive]`, and every field is public: a test builds each type as a literal. No type has a short option. The doc comment of a field is its line in the help; each is one paragraph.

Nothing else of this task is public. The type of one parsed `--param`, the error of its parser and the function of the conversion (section 5.3) are private to the module, or `pub(crate)` where a unit test of the crate needs them.

### 5.2 The option `--param`

`ParamArgs` adds one option to the command it is flattened into:

- the long name `--param`, no short name and no alias;
- one value for each occurrence, with the value name `NAME=VALUE`, so that the help shows `--param <NAME=VALUE>`;
- any number of occurrences, each with its value: `--param a=1 --param b=2`. One occurrence takes one value and no value is split at a comma or at a space;
- not required;
- this line in the help: `Give a parameter of the workflow a value for this run, once for each parameter. A parameter is no secret: the process list shows the value and the run keeps it`.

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
| `--param <NAME=VALUE>` | `Give a parameter of the workflow a value for this run, once for each parameter. A parameter is no secret: the process list shows the value and the run keeps it` |
| `--json` | the line of 152 |

The doc comment of an arguments type is no help text: the line of a command is the doc comment of its variant in the binary.

### 5.7 What 172 and 300 call

The variants of `Commands` in `crates/pero/src/main.rs`, with the lines of the help. They stand in this order behind `Vars` and in front of what follows (166, AD3):

```rust
/// Starts a run of a workflow and prints its run id, or with --json the answer of the daemon.
Run(pero_api::cli::StartArgs),
/// Starts a new run from a step of an earlier run: that step and every step after it run again.
Rerun(pero_api::cli::RerunArgs),
/// Continues a run that needs attention: the lost step runs again, on your responsibility.
Resume(pero_api::cli::ResumeArgs),
/// Stops a run that is not finished.
Cancel(pero_api::cli::CancelArgs),
```

`Run` is the variant that exists: 172 changes its type from `RunArgs` to `StartArgs` and the function of its arm from `pero_api::cli::run` to `pero_api::cli::start`, and leaves its doc comment as it is. Each arm is the arm of `Run` today: the client of the one function of the binary (166, CM7), the function of section 5.1 with the locked standard output, and `?`. `reads_config` answers for the three new variants what it answers for `Run`. The exit codes are 0, 1 and 2 and nothing else (section 5.5). A wrong usage that `clap` shows without a usage gets the usage of its command from `parse` of the binary, as today: for the four these are a value that a parser refuses (a space, a workflow, a run id, a step, an argument of `--param`), an option without its value, and a parameter that is given twice (section 5.2). The functions and the client write no log record (152, G1).

## 6. Behaviour

“The daemon” is whatever answers on the socket of the client. A *request* is one call of `Client::call`. “Refused” is an error of `clap` whose `exit_code()` is 2 and whose `use_stderr()` is true. The *kind* of such an error is its `kind()`, a `clap::error::ErrorKind`.

### The arguments

- ARG1. `StartArgs` accepts what `RunArgs` accepts and gives it as its field `run`: the two positional arguments and `--json` (152, G6). It also accepts `--param` with one value, any number of times, before, between and behind the positional arguments, as `--param NAME=VALUE` and as `--param=NAME=VALUE`. Without `--param`, `params.values` is empty.
- ARG2. `RerunArgs` accepts three positional arguments in the order space, workflow, run id, the option `--from` with one value, as `--from STEP` and as `--from=STEP`, at any place, and `--json`. The value of `--from` is the field `from`.
- ARG3. `ResumeArgs` and `CancelArgs` accept three positional arguments in the order space, workflow, run id, and `--json`.
- ARG4. Each value is read by the `FromStr` of the type of its field. A text that is no `SpaceName`, no `WorkflowName`, no `RunId` or no `StepId` at its place is refused. So a run is named by its whole run id and by nothing else.
- ARG5. These are refused: a missing positional argument; a further positional argument; `pero rerun` without `--from`; `--from` twice; `--from` or `--param` without a value; `--json` twice or with a value (152, G6); an option that the type does not have, a short option among them.
- ARG6. No type of the four has an option for a feature outside the first version (152, G8). In particular these are refused as unknown: for `StartArgs`, `--from`, `--to`, `--interval`, `--run-after`, `--with-dependents` and `--token`; for `RerunArgs`, `--param`; for `ResumeArgs` and `CancelArgs`, `--from`, `--param` and `--force`.
- ARG7. `--help` of each of the four types is an error of `clap` whose `exit_code()` is 0. Its text names `--json`, holds the usage of the type as a line (section 5.6, without the name of the command when the type is parsed through a wrapper named `pero`), and for `StartArgs` holds `--param <NAME=VALUE>` (152, G7).

### The option `--param`

- PAR1. The argument of one `--param` is split at its first `=`: the text in front of it is the name, and the text behind it is the value, character for character. The value may be empty and may hold further `=`, commas and spaces; nothing is trimmed and nothing is split a second time. `label=a=b` has the name `label` and the value `a=b`.
- PAR2. An argument without `=` is refused with the kind `ValueValidation`, and the text of the error holds the reason of section 5.2 for it. The empty argument is one of them.
- PAR3. An argument whose name is no `ParamName` (the empty name of `=5`, `Limit`, `1x`, `a b`, a name of 65 characters) is refused with the kind `ValueValidation`, and the text of the error holds the `Display` text of the `ParamNameError` of that name.
- PAR4. A name that stands in more than one `--param` is refused with the kind `ArgumentConflict`, also when the values are equal, and the text of the error holds `the argument '--param <name>=<VALUE>' cannot be used multiple times` with the name in the place of `<name>`. The check comes after everything that `clap` refuses itself, and the error carries no usage (section 5.2).
- PAR5. `ParamArgs::values` has one entry for each `--param`: the name and the value of PAR1.
- PAR6. PAR2 to PAR4 are the only faults of a parameter that the CLI finds itself. They are found when the arguments are parsed, so no request is sent for them.

### The value of a parameter

- CNV1. The value that `pero run` sends for a `--param` is the value of the table in section 5.3 for its name, its text and the `definition.params` of the answer of `workflow_show`.
- CNV2. For a parameter of the type `string` or `choice`, and for a name that the answer does not define, the value is the text as a JSON string. The text is not compared with `choices`.
- CNV3. For a parameter of the type `bool` the text `true` is sent as the JSON value `true` and the text `false` as `false`. Every other text, `True`, `1` and `yes` among them, is sent as a JSON string.
- CNV4. For a parameter of the type `number` a number text is sent as the JSON number that `serde_json` reads from it, and every other text as a JSON string. A text with a white space at its start or at its end is no number text.
- CNV5. The conversion refuses nothing and returns no error. What the daemon answers to the value is the answer of the command (D7): for a value that the definition refuses and for a name that the workflow does not declare, the daemon answers `invalid`, and the command fails with its message (E2).
- CNV6. The conversion reads `definition.params` of the answer and nothing else of it.

### `pero run`

- RUN1. `start` with no `--param` does what `run` does with `args.run` (152, RN1 to RN3): one request, `run_start`, whose body has no member `params`, and the output of section 5.4.
- RUN2. `start` with at least one `--param` sends `workflow_show` for the space and the workflow of the arguments first, and then `run_start` for the same two, with `params` holding exactly one entry for each `--param`, by CNV1. A parameter that is not given is not in the request and gets its default from the daemon. When both are answered, these are the two requests of the command, in this order.
- RUN3. When `workflow_show` fails, the command fails with that failure (E1, E2, V2 to V4), `run_start` is not sent, and nothing is written.
- RUN4. The output is that of section 5.4, from the answer of `run_start`.
- RUN5. `RunArgs`, `run`, `OutputArgs` and `CliError` are unchanged: their items, their fields, their signatures and their behaviour.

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

- ALL1. G1 to G5 of 152 hold for `start`, `rerun`, `resume` and `cancel`: each works through the client it is given, writes only to `out`, at most once and with one `write_all`, after its last request was answered, and has written nothing when it returns an error; a write that fails gives `CliError::Output`.
- ALL2. E1 to E3 and V2 to V5 of 152 hold for every request of the four, `workflow_show` among them: a daemon that cannot be reached, an error of the daemon, and the check of the version after an answer that does not read and after `unknown_command` and `bad_request`. A command asks the version at most once and sends nothing after it.
- ALL3. No command waits for the run, repeats a request, asks the caller anything or reads the standard input (D11).
- ALL4. The functions return no variant of `CliError` that 152 does not have, and the crate defines no exit code (D9).

### Nothing secret

- SEC1. No option and no argument of the four types is meant for a secret, none is read from an environment variable or from a file, and no command prompts.
- SEC2. A command writes the value of a parameter into its `run_start` request and nowhere else: not to `out`, with or without `--json` (a `RunResponse` holds no parameter), and not to the log. An answer of `clap` to a wrong usage names an argument as the caller gave it (166, EL5), and a message of the daemon can name a value; both are no output of the command function.
- SEC3. The line of `--param` in the help says that a parameter is no secret (section 5.2).

### The help

- HLP1. The help lines and the usages of section 5.6 are what 172 wires. Nothing in the code of this task holds the line of a command.
- HLP2. Every doc comment of a field of the four types, and the help of `--param`, is one paragraph, so that `clap` writes one line for it, and none holds the word `wrapper` (166, HP4).

### The work

- WRK1. The diff of the developer touches the files of section 9 and no other.
- WRK2. `crates/pero-api/src/cli/mod.rs` changes by two additions and nothing else: the line `mod run_changes;` (or `pub(crate) mod run_changes;`) between `mod daemon;` and `pub(crate) mod text;`, and one `pub use run_changes::{…};` statement between the line `pub use daemon::{…};` and the line `pub use text::safe_text;`, which names `CancelArgs`, `ParamArgs`, `RerunArgs`, `ResumeArgs`, `StartArgs`, `cancel`, `rerun`, `resume` and `start`. No other line of that file changes, its module documentation included.
- WRK3. No file under `tests/acceptance/tests/cli/` changes, and that target passes as it is.

## 7. How the acceptance cases run the commands

The cases are a new target, `tests/acceptance/tests/cli_run_changes/`. Cargo finds it by its folder; `tests/acceptance/Cargo.toml` does not change, because `clap` is a development dependency of the acceptance crate since 152.

- Every case runs in the test process, as the cases 1 to 46 of 152 do: it calls a function of section 5.1 with a `Client` on the socket of a `Sandbox` and a writer of its own, inside `within` of the harness, on a test of the flavor `local`. What answers is `Served` with the stub engine or with `Canned`. No case starts a process: the binary has the three new commands and `--param` only from 172 on, and 172 has the cases that run them as processes.
- The helpers of 152 are taken in unchanged: `main.rs` of the target has `#[path = "../cli/support.rs"] #[allow(dead_code)] mod support;`. The file is not copied: the specification of 152 does not say to copy it, and the targets of the engine take a frozen `support.rs` in the same way. What the target needs beyond it (the texts, the seeds and the readers of `test-cases.md`) is in a file of its own, `kit.rs`.
- Arguments are parsed by the wrapper of `support`, `parse::<A>` and `parsed::<A>`, which is the grammar that the binary puts behind `pero <command>`.
- The names `pero_exe`, `get_program`, `get_envs` and `current_exe` stand in no file of the target (027, section 12).
- No case waits for time: no command of this task sleeps. The only waits are those of `Served`, of `http_request` and of `within`, which have the watchdog of the harness.
- What a case may not rest on is the list of F2 of design review 1 of 159 and of 152, section 11: a second resume; the status in an answer of a resume, of a cancel or of a start; that a created run stays `queued`; the parameters of a rerun; the limit on parallel runs outside the states of 159, LM2; a base of a rerun that is `queued` or needs attention; a NUL in a value, and which of two faulty parameters an answer names; the texts of 159, section 5.5; that nothing is recorded behind `internal`; the interval of a started run; and the value of `RUN_ID_TRIES`. A message of the stub is never a literal: it is `msg`, the message that the same server gives to the same request.

The files for the freeze record of the board, after step 2a: everything below `tests/acceptance/tests/cli_run_changes/`.

## 8. Dependencies

No crate is new to the workspace, and `crates/pero-api/Cargo.toml` does not change: `clap`, `serde_json`, `thiserror` and `pero-contracts` are what the new file uses, and the crate lists them. The hand-written error of section 5.2 needs the feature `error-context` of `clap`, which the workspace turns on. The lightness budget is not touched: the client commands are a few hundred lines in a binary that already holds `clap` and the client.

## 9. Files this task may touch

The task owns the crate `pero-api`, and of it the module `pero_api::cli`.

| Who | Files |
| --- | --- |
| Developer | `crates/pero-api/src/cli/run_changes.rs` (new): everything of section 5. `crates/pero-api/src/cli/mod.rs`: the two additions of WRK2. `crates/pero-api/src/tests/cli_run_changes.rs` (new): the unit tests. `crates/pero-api/src/tests.rs`: the one line `mod cli_run_changes;`, behind `mod cli_commands;`. `tasks/167-cli-run-changes/notes.md` |
| Acceptance test author | `tests/acceptance/tests/cli_run_changes/` (new), `tasks/167-cli-run-changes/notes.md` |
| Designer | `tasks/167-cli-run-changes/spec.md`, `test-cases.md`, `notes.md`, and the section `## 167-cli-run-changes` of `docs/open-questions.md` |

Not touched: every file of `crates/pero`; `crates/pero-api/src/lib.rs`, `client.rs`, `cli/daemon.rs`, `cli/text.rs`, `stub/` and `server/`; `crates/pero-api/Cargo.toml` and `Cargo.lock`; every other crate; `tests/acceptance/src/` and `tests/acceptance/Cargo.toml`; the frozen tests of every other task.

Where the five slices meet. 167 to 171 each add a `mod` line and a `pub use` statement to `cli/mod.rs`, and a `mod` line to `crates/pero-api/src/tests.rs`. The formatter keeps each of these lists in the order of the names, so the places are forced: `mod run_changes;` stands directly behind `mod daemon;`, where a module named `logs` also goes, and directly in front of a module named `runs`. Two slices that add next to the same line meet in a conflict that is resolved by keeping both lines in the order of the names. That is why one `pero-api` task is in development at a time and the publishes are ordered (the board line). This task adds nothing else to a shared file: no variant of `CliError`, no text in the module documentation of `mod.rs`, nothing in `lib.rs`.

No change is needed in another crate or in the contracts, and no task is proposed.

## 10. Size and split

The task fits one pull request that a reviewer can read in one session. The product change is one new file of about 250 lines (five types, four functions of a few statements each, the parser of one `--param`, the collection with its one error and the conversion) and two additions to `cli/mod.rs`. The unit tests are one new file. The acceptance target has 38 cases, most of them a seed or a canned answer and one comparison, with the helpers of 152 taken in. There is no split.

## 11. Notes for other tasks

Each note is written so that the main session can put it on the board as it stands.

- **168-cli-runs.** From 167 design 1: a run is named on the command line by the three positional arguments SPACE WORKFLOW RUN_ID, as fields `space`, `workflow` and `run_id` of the arguments type with the types of the contracts, and there is no shared address type, so `pero show` declares the same three fields with the same help lines (The space of the workflow, The name of the workflow, The run id of …). `pero show` is where a person sees what the commands of 167 did: the parameters of a run with the names that were overridden, the cancel and resume requests with who sent them, and for a rerun the run it is based on and its first step. Your `mod` line in `cli/mod.rs` and in `crates/pero-api/src/tests.rs` stands directly behind the one of `run_changes`; whichever of the two tasks comes second keeps both lines in the order of the names.
- **169-cli-logs.** From 167 design 1: the address of a run is the three positional arguments SPACE WORKFLOW RUN_ID of 167, section 5.1, declared again in your own arguments type, with STEP behind them. Your `mod logs;` line stands between `mod daemon;` and `mod run_changes;`, next to the line of 167; the later task keeps both.
- **170-cli-workflows.** From 167 design 1: `pero workflow SPACE WORKFLOW` is where a person looks up what `pero run --param` takes, so it shows for each parameter its name, its type as the word `string`, `number`, `bool` or `choice`, its choices, its default and its description. The help of `--param` does not list the types. A number is given to `--param` as JSON writes it and a boolean as `true` or `false`; print a default in that same form, so that a person can copy it.
- **171-cli-check-apply.** From 167 design 1: 167 adds no variant to `CliError` and does not measure a request before it is sent. If your check of a size against `MAX_REQUEST_BYTES` goes into the one function that every command sends through, `pero run --param` gets it too; if it stays with the commands that send a file, a start request with parameter values of a mebibyte is answered `too_large` by the daemon or fails while it is written, with the code 1 either way.
- **172-cli-wire-rest.** From 167 design 1, section 5.7 and 5.6 of its specification: the variant `Run` changes its type to `pero_api::cli::StartArgs` and its arm calls `pero_api::cli::start`, with its doc comment unchanged, because 166 froze the help line of `run`; `Rerun`, `Resume` and `Cancel` follow it in the order of 166, AD3, with the help lines and the full usages of section 5.6. The unit tests of the crate `pero` that read the space or the workflow of `Commands::Run` read them from the field `run` afterwards. A parameter that is given twice is a wrong usage without a usage of its own, so `parse` adds the usage of `pero run`, as for a refused value; hold that with a case. The frozen cases 47 to 52 of 152 keep running `pero run` without `--param` and need no change. For the case against a `pero daemon` process (166, AD10) the rows are a `rerun`, a `resume` and a `cancel` of a run that is not there and a `run --param` of a workflow that is not there, each answered the same twice; a `run`, a `rerun`, a `resume` or a `cancel` of something that exists is no row.
- **304-daemon-run-changes.** From 167 design 1: `pero run` with a parameter sends `workflow_show` and then `run_start`, and the accepted version can change between the two, so the daemon judges every value against the version that it starts and the CLI judges nothing. A text that is no value of the declared type, and a name that the workflow does not declare, arrive as a JSON string and must be answered `invalid`; the message is the whole of what the person sees, so it names the parameter and the value, and for a choice the choices. Numbers arrive as `serde_json` reads the text: `3` and `3.0` are two values, and `1e3` arrives as `1000.0`. The CLI prints no status for a resume or a cancel and does not wait; it treats every success of `run_cancel` alike, a second cancel too. `pero rerun` always sends `from_step` and never a parameter. Which parameter values a rerun gets is yours and 207's; the help of `pero rerun` says nothing about them.
- **300-assembly.** From 167 design 1: the three new variants and `Run` take their client from the one function of the binary and answer in `reads_config` as `Run` does; nothing of 167 reads a configuration. What only a real daemon can show for these commands, as one list: that a value of `--param` reaches a step as `PERO_PARAM_` and its name and stands in the context of the run with its name in `overridden`; that a number and a boolean reach the step in the form the engine gives them; that `pero rerun` creates a run whose earlier steps are reused; that `pero resume` runs the lost step of a run that needs attention again; that `pero cancel` stops a running step within its grace time and the run ends as cancelled; that a reader is refused each of the four with one line and the code 1; and that the second `pero cancel` of a run succeeds.

## 12. Assumptions

Each is also in `docs/open-questions.md`, section `167-cli-run-changes`, with its question.

- A1. `pero run` with parameters is the new pair `StartArgs` and `start`, beside the frozen `RunArgs` and `run`; the binary takes the new pair with 172 (D1).
- A2. A parameter is given as `--param NAME=VALUE`, once for each parameter, split at the first `=`; the value may be empty and is kept as it is given (D4, PAR1).
- A3. The CLI refuses, as a wrong usage with the code 2, an argument without `=`, a name that is no parameter name, and a name that is given twice. Two values for one name are not “the last one wins” (D5, PAR2 to PAR4).
- A4. Everything else is the daemon’s: a value of the wrong type, a text that is no choice and a name that the workflow does not declare are sent as a text and answered `invalid`, with the code 1 (D7, CNV5).
- A5. A number is written as in JSON and read by `serde_json`; a boolean is `true` or `false`; nothing is trimmed; `1e3` is sent as `1000.0`, and a whole number beyond 64 bits as a number with a fraction (D8, section 5.3).
- A6. `pero rerun` needs `--from STEP` (D3).
- A7. The texts for a person: the run id alone for `pero run` and `pero rerun`; `resume requested for the run <id>` and `cancel requested for the run <id>`; no status (D10, section 5.4).
- A8. No command of the four waits for the run, and `pero resume` and `pero cancel` ask nothing before they act (D11).
- A9. The CLI does not measure a start request against `MAX_REQUEST_BYTES` (D16).
- A10. The help lines of `rerun`, `resume` and `cancel`, and the line of `--param`, which says that a parameter is no secret (section 5.6, D12).
- A11. `pero rerun` has no `--param`: the contract carries no parameter for a rerun (013, D14), and which values a rerun gets is the daemon’s.

## 13. For the person

What a person should see, each with the default that this design takes.

1. **`pero rerun` without `--from`.** The start of this task wrote the option as optional. The default: it is required, because the API requires the step and the concept speaks of “the chosen step”. If a rerun without it should pick a step, for example the first step that failed, that is a rule of the daemon and a change of the contract first.
2. **A parameter that is given twice.** The default: a wrong usage. Other tools let the last one win; here a second value would silently replace the first in the run.
3. **A value that does not fit its type.** The default: the daemon refuses it, with the code 1 and its message, for example that the value `"abc"` does not match the parameter type number. The CLI could refuse it itself with the code 2, since it has the definitions; it does not, so that there is one judge and one message for every client.
4. **Other spellings of a boolean and of a number.** The default: only `true` and `false`, and a number as JSON writes it. `yes`, `1`, `True`, `+5`, `.5` and `1 000` are refused by the daemon as texts.
5. **A number with an exponent or beyond 64 bits.** The default: `1e3` reaches the run as `1000.0`, and a whole number that fits neither 64-bit type becomes a number with a fraction and can lose digits, as it does in any JSON request of this API. Keeping every spelling would be a change of how the whole workspace builds `serde_json`.
6. **Two types for `pero run`.** `RunArgs` and `run` stay in `pero_api::cli` beside `StartArgs` and `start` because a frozen case of 152 builds `RunArgs` as a literal. If one type is preferred, that case changes through a specification review of 152.

## 14. What was verified, and what was not

Verified by a prototype in a scratch copy of the tree under `target/`, on macOS, never committed: the product file with the five types and the four functions, the two lines of `cli/mod.rs`, and a target of the acceptance crate that takes `../cli/support.rs` in with `#[path]`.

- The arguments types parse the command lines of ARG1 to ARG3 and refuse those of ARG5, ARG6 and PAR2 to PAR4, with the kinds and the texts of section 5.2; a hand-written `clap::Args` and `clap::FromArgMatches` flatten into a derived type and work as the type of a subcommand.
- The usages and the help lines of section 5.6, in a command with the four as subcommands and through the wrapper of `support`, with the line of `--param` as section 5.2 words it; that the error of a repeated parameter has no usage and gets `Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>` when a usage is added as `parse` of the binary adds it; and that an error built with `clap::Error::raw` in an arguments type under a subcommand is shown with `Usage: pero <COMMAND>`, which is why section 5.2 does not build it that way.
- The table of section 5.3, for 42 texts and the four types, through the function of the conversion; and 38 of its rows through the command, as the `params` of the `run_start` request.
- Against the stub engine over a Unix socket: a start without a parameter, with one and with four typed parameters, whose values and `overridden` names `run_show` returns; the answers `invalid`, `not_found`, `forbidden`, `unauthenticated`, `conflict` and `internal`; a rerun with its trigger, interval and run attempt, and its errors, the limit on parallel runs among them; a resume and a cancel with their recorded requests and who sent them, a second cancel, and their errors.
- Against `Canned`: the bodies of the requests of the four; that `start` without a parameter sends what `run` sends; for each of the six places where a request of the four can fail, every error code of the contract, the check of the version after `unknown_command`, after `bad_request` and after an answer that does not read, and that no request follows a failure; a socket that nobody serves; and the four literal bodies `R`, `R_ODD`, `W` and `W_ODD` of `test-cases.md`, with the output of `--json` equal to `R` and to `R_ODD` character for character.
- With the prototype in place: the frozen target `cli` of 152 passes, all 54 tests, and `cargo clippy -p pero-api --all-targets -- -D warnings` is clean; `cargo fmt` leaves the two additions to `cli/mod.rs` where WRK2 puts them.

Not verified:

- Nothing ran on Linux.
- No case was run as the acceptance test author will write it; the prototype checked each kind of case, not each case.
- The unit cases and the seeded faults of `test-cases.md` were not run.
- Nothing ran against a `pero daemon` process or through the binary: the binary has these commands from 172 on, and a daemon that serves them from 304 and 300 on.
- `scripts/check.sh` was not run on the prototype as a whole; the three commands above ran alone.
