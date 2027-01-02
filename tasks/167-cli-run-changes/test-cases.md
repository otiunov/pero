# 167-cli-run-changes: test cases

Design iteration 2, after design review 1. `pero run` has one arguments type and one function, so every case that named `StartArgs` and `start` in iteration 1 names `RunArgs` and `run`. No case was renumbered: the cases 1 to 60 keep their numbers, and what this iteration adds has the numbers 61 to 70.

The statement numbers refer to `spec.md`: ARG1 to ARG7, PAR1 to PAR6, CNV1 to CNV6, RUN1 to RUN5, RER1 and RER2, RES1 and RES2, CAN1 to CAN3, ALL1 to ALL4, SEC1 to SEC3, HLP1 and HLP2, BIN1 to BIN5 and WRK1 to WRK4 to its section 6, and “5.1” to “5.7” and “7.1” to its sections. “152” with a letter and a number (G2, E1, V3) is a statement of `tasks/152-cli/spec.md`, and “159” of `tasks/159-api-stub-run-changes/spec.md`.

Kinds, and who runs a case:

- **A**: acceptance test, written by the acceptance test author from the specification, before development, in the new target `tests/acceptance/tests/cli_run_changes/`. It runs in `scripts/check.sh`.
- **U**: unit test next to the code, written by the developer, in `crates/pero-api/src/tests/cli_run_changes.rs`.
- **R**: read by the code reviewer in the local diff between main and the task branch.
- **C**: a command that the integration tester runs in the task worktree; it changes no tracked file.
- **F**: a seeded fault. The code reviewer changes the product code in a scratch copy under `target/`, runs the named cases there, sees them fail, and commits nothing.

Counts: 43 A (1 to 38 and 61 to 65), 5 U (39 to 43), 6 R (44 to 49), 4 C (50 to 53), 12 F (54 to 60 and 66 to 70).

The exit code of a case is the one that the binary gives for its result (specification, 5.5): `Ok` of a function is the code 0; an `Err` of a function is the code 1; a command line that is refused is the code 2. The cases 1 to 38 start no binary, so such a case checks the result and names the code it stands for. The cases 61 to 65 start the binary and compare its exit code.

## What an acceptance case may check

- A case that runs against the stub compares no text that only the model of the stub gives. A message of an error of the stub is never a literal of this document: it is `msg`, the message of the answer that the same request gets from the same server (below).
- No case rests on what design review 1 of 159 (F2) and 152, section 11, name as the stub’s own: not a second resume; not the status in an answer of a resume, of a cancel or of a start; not that a created run stays `queued`; not the parameters of a rerun; not the limit on parallel runs outside the states of 159, LM2; not a base of a rerun that is `queued` or needs attention; not a NUL in a value, and not which of two faulty parameters an answer names; not the texts of 159, section 5.5; not that nothing is recorded behind `internal`; not the interval of a started run; and not the value of `RUN_ID_TRIES`, which a case names as the constant.
- So: every case that sends a faulty parameter sends exactly one; the case of the limit has one seeded run that is `running` and no other unfinished run; the base of every accepted rerun is the finished run `DONE`; behind `internal` a case asks the server nothing more.
- What a case does rest on is frozen by 159 or kept as its default: the parameters and the `overridden` names of a started run (ST5); who started a run and who sent a request (CC3); the trigger, the interval and the run attempt of a rerun (RR7); that a running base refuses a rerun and a finished one does not (RR6); the recorded request of a resume (RE3) and of a cancel (CA3, CA4); that a second cancel records nothing (CA5); that a finished run refuses a cancel (CA6) and a run that does not need attention a resume (RE5); that an answer with an error changed nothing (CG3); and that `run_list` and `run_show` answer from the changed state at once (CG7).
- A literal of this document that is the text of a command for a person is the interface of this task and is compared byte for byte.

## Safety and waiting

- No case starts a daemon. In the cases 1 to 38 every command is a function call in the test process. The cases 61 to 65 start the binary, only through `Sandbox::pero`, which gives the process the socket and the clock file of the sandbox, and only with the command `run`; what answers on the socket is the stub that the test process serves.
- No case uses the network. The only socket is the Unix socket of a `Sandbox`, in its temporary folder.
- No case sleeps and none measures time: no command of this task waits. The waits are those of `Served::start`, of `http_request`, of `within` and of `Sandbox::run`, which have the watchdog of the harness.
- No case depends on the user that runs it: a seed names the user id of the test itself, whatever it is. No document and no file of the target holds a user id.
- The stub reads and writes no file; every path of a seed or of a body is a text.
- No case has a value of a secret. The value `not-for-the-output` of case 33 is a made-up text of a parameter.
- Every case runs wherever the target is built, on Linux and on macOS, as any user. None is skipped.

## Conventions

The helpers of 152 are taken in as they are: `main.rs` of the target has `#[path = "../cli/support.rs"] #[allow(dead_code)] mod support;`. What is new in this document is in a file of the target, `kit.rs`. The names `pero_exe`, `get_program`, `get_envs` and `current_exe` stand in no file of the target.

From the conventions of 152, unchanged, with the helper of `support.rs` in brackets:

- `me` is `pero_platform::current_uid()`. `ME` is `Seed::new().user(me, "tester")` (`me_seed()`). `tester` is `Actor::User { name: "tester" }`.
- `stub(seed)` serves `Commands::new(stub)` of a stub of this seed, with a clock at `t0()`, on the socket of a new sandbox (`stub`). `canned(c)` serves a `Canned` in the same way (`canned`); `Canned::new().answer(name, status, body)` fixes the answer of a command, `.error(name, code, message)` is `answer` with `encode_error(&ApiError::new(code, message))`, and a command without an answer gets the error `internal` with the message `nothing is canned for <name>`.
- “Requests: `[(name, J), …]`” means: the `Canned` got exactly these requests in this order, and each body, read as JSON, equals the value of the text `J` (`On::assert_requests`). The comparison is one of JSON values: the number `3` and the number `3.0` are different values, and so are `250` and `"250"`.
- A *body* of this document is a JSON text; inside a body, `\n`, `\"` and `\u001b` are escapes of JSON. A case whose body is meant to read asserts first that it reads (`reads::<C>(body)`).
- A *text* of this document is what a command writes. Every line of a text ends with a line feed, the last one too.
- `call(f, args)` runs `f(args, &client, &mut out)` inside `within` on a test of the flavor `local`, with the client of the server of the case (`On::call`, or `call` with a client of its own). “→ `Ok`, text `X`” also means one write (`Called::assert_ok`). “→ `Err(e)`, nothing written” means an empty text and no write (`Called::assert_failed_silently`).
- `parse::<A>(args)` parses through the wrapper of `support` (`parse`, and `parsed` where the case means the arguments to be accepted). “Refused” means an `Err` whose `exit_code()` is 2 and whose `use_stderr()` is true (`assert_refused`).
- `L(e)` is the text of `e` followed, for every source in turn, by `: ` and its text (`chain`, `Called::line`).
- `msg(name, J)` is the message of the error that this server answers to a `POST` of the command `name` with the body `J` (`On::msg`). `answer_of::<C>(J)` is the answer that this server gives to the command `C` with the body `J`, which must have the status 200 and read (`On::answer_of`).
- `rec(space, workflow, version, text, file)` is the `AcceptedWorkflow` of 152 (`rec`).
- `VERSION` is `pero_api::cli::VERSION`. `OTHER` is the body of 152 that names the version `9.9.9-other` (`OTHER`). `SAME` is the status body that names `VERSION` (`same()`). `TAIL` is the text `: the daemon has the version 9.9.9-other and this pero has the version <VERSION>, so the daemon has to be restarted` (`tail()`).
- `unread::<C>(status, body)` gives the text of the `decode_response` error of the command `C` for a body that does not read, and the text of its `serde_json` cause (`unread`).

New in this target:

- A name such as `demo`, `export`, `ghost`, `fetch` or `load` stands for the value of its base type.
- “Refused as `K`” means refused, and `kind()` of the error is `clap::error::ErrorKind::K`. `T(e)` is `e.render().to_string()`, the text of an error of `clap`.
- `api(e)`: `e` is `CliError::Client(ClientError::Response(ResponseError::Api(error)))`, and `api(e)` is `error.code`.
- `EXPORT` is this text of a workflow; every line ends with a line feed, the last one too, and the text has no other character:

  ```yaml
  format: 1
  name: export
  params:
    full_refresh:
      type: bool
      default: false
    label:
      type: string
      default: "plain"
    limit:
      type: number
      default: 10
    region:
      type: choice
      choices: [eu, us]
      default: eu
  steps:
    - id: fetch
      run: echo fetch
      timeout: 1m
    - id: load
      needs: [fetch]
      run: echo load
      timeout: 1m
  ```

- `FILE` is `/srv/pero/spaces/demo/main/pero/export.yaml`.
- `DEMO(level)` is `ME.space(&demo, ManagedBy::Folder).grant(&demo, "tester", level).workflow(rec(demo, export, 1, EXPORT, FILE), EXPORT)`.
- The run ids: `DONE` is `2026-12-24T03-00-00Z_done`, `LOST` is `2026-12-24T04-00-00Z_lost`, `LIVE` is `2026-12-24T05-00-00Z_live`, `GONE` is `2026-12-24T06-00-00Z_gone`, which no seed has, and `NEW` is `2026-12-25T03-00-00Z_k7f2`, the run id of the bodies `R` and `R_ODD`. `at(id)` is `RunRef { space: demo, workflow: export, run_id: id }`.
- `DAY` is `Interval::new(2026-12-23T00:00:00.000Z, 2026-12-24T00:00:00.000Z)`.
- `done` is `RunSeed::new(&at(DONE), 1, EXPORT, RunStatus::Success, DAY).ended_at(2026-12-24T03:05:00.000Z)`. `lost` is `RunSeed::new(&at(LOST), 1, EXPORT, RunStatus::NeedsAttention, DAY)`. `live` is `RunSeed::new(&at(LIVE), 1, EXPORT, RunStatus::Running, DAY)`.
- `RUNS(level)` is `DEMO(level).run(done).run(lost).run(live)`.
- `NOBODY` is `Seed::new().space(&demo, ManagedBy::Folder).workflow(rec(demo, export, 1, EXPORT, FILE), EXPORT).run(done).run(lost).run(live)`: a seed without a user, so every request of the test process is `unauthenticated`.
- `FULL(seed)` is `seed` with `.unusable_run(&at(RunId::new(t0(), e)))` for every `e` from 0 up to, and not including, `pero_api::stub::RUN_ID_TRIES`: every address that a start or a rerun at `t0()` tries is taken.
- `listed` is the set of the run ids of `answer_of::<RunListRequest>(SHOW).runs`. `shown(id)` is `answer_of::<RunShowRequest>(ADDR(id))`, a `RunDetail`.
- The bodies of the requests: `SHOW` is `{"space":"demo","workflow":"export"}`. `ADDR(id)` is `{"space":"demo","workflow":"export","run_id":"<id>"}`. `RERUN(id, step)` is `{"space":"demo","workflow":"export","run_id":"<id>","from_step":"<step>"}`. `START(P)` is `{"space":"demo","workflow":"export","params":P}`.
- `REFUSED` is the text `the request was refused`.
- `STRANGE` is the body `{"added_later":true}`, which reads as the answer of none of the five commands that the four functions send. `U(C)` is the first text of `unread::<C>(200, STRANGE)`.
- `R` is this body, which reads as a `RunResponse`:

  ```json
  {"run":{"space":"demo","workflow":"export","run_id":"2026-12-25T03-00-00Z_k7f2","status":"queued","started_at":"2026-12-25T03:00:00.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"tester"},"interval":{"start":"2026-12-25T03:00:00.000Z","end":"2026-12-25T03:00:00.000Z"},"workflow_version":1}}
  ```

- `R_ODD` is `R` with a name that holds the characters U+001B, U+202E and U+007F, written as escapes of JSON:

  ```json
  {"run":{"space":"demo","workflow":"export","run_id":"2026-12-25T03-00-00Z_k7f2","status":"queued","started_at":"2026-12-25T03:00:00.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"a\u001b[2Jb\u202ec\u007f"},"interval":{"start":"2026-12-25T03:00:00.000Z","end":"2026-12-25T03:00:00.000Z"},"workflow_version":1}}
  ```

- `R_ASKED` is `R` with `"cancel_requested":true` in the place of `"cancel_requested":false`, and no other difference: the answer for a run that already has a cancel request. It reads as a `RunResponse`.
- `USAGE_RUN` is the line `Usage: pero run [OPTIONS] <SPACE> <WORKFLOW>`.
- For a case that starts the binary, `out` is what `Sandbox::pero` returns: `out.code` is the exit code, `out.stdout` the standard output and `out.stderr` the standard error, each as a text. “A line of `out.stderr` equals `X`” means that one of its lines, without its line feed, is `X`.

- `W` is this body, which reads as a `WorkflowDetail`; it is what the stub answers to `workflow_show` with `SHOW` for `DEMO(AccessLevel::Member)`, written down:

  ```json
  {"summary":{"space":"demo","workflow":"export","accepted":{"version":1,"hash":"sha256:719000ffd1224a56859c56d2c04e8920ea5c72df1930341f9b9da3502c49ca88","accepted_at":"2026-12-25T03:00:00.000Z","accepted_by":{"kind":"user","name":"tester"},"through":"reload","source_root":"/srv/pero/spaces/demo/main","source_file":"/srv/pero/spaces/demo/main/pero/export.yaml"},"schedule":{"paused":false,"active":false}},"definition":{"format":1,"name":"export","params":{"full_refresh":{"type":"bool","default":false},"label":{"type":"string","default":"plain"},"limit":{"type":"number","default":10},"region":{"type":"choice","choices":["eu","us"],"default":"eu"}},"steps":[{"id":"fetch","run":"echo fetch","timeout":"1m"},{"id":"load","needs":["fetch"],"run":"echo load","timeout":"1m"}]},"yaml":"format: 1\nname: export\nparams:\n  full_refresh:\n    type: bool\n    default: false\n  label:\n    type: string\n    default: \"plain\"\n  limit:\n    type: number\n    default: 10\n  region:\n    type: choice\n    choices: [eu, us]\n    default: eu\nsteps:\n  - id: fetch\n    run: echo fetch\n    timeout: 1m\n  - id: load\n    needs: [fetch]\n    run: echo load\n    timeout: 1m\n"}
  ```

- `W_ODD` is this body, which reads as a `WorkflowDetail` and which no daemon gives: its `definition` declares `limit` as a number, and its `yaml` declares it as a string:

  ```json
  {"summary":{"space":"demo","workflow":"export","accepted":{"version":1,"hash":"sha256:719000ffd1224a56859c56d2c04e8920ea5c72df1930341f9b9da3502c49ca88","accepted_at":"2026-12-25T03:00:00.000Z","accepted_by":{"kind":"user","name":"tester"},"through":"reload","source_root":"/srv/pero/spaces/demo/main","source_file":"/srv/pero/spaces/demo/main/pero/export.yaml"},"schedule":{"paused":false,"active":false}},"definition":{"format":1,"name":"export","params":{"limit":{"type":"number","default":10}},"steps":[{"id":"fetch","run":"echo fetch","timeout":"1m"}]},"yaml":"format: 1\nname: export\nparams:\n  limit:\n    type: string\n    default: \"ten\"\nsteps:\n  - id: fetch\n    run: echo fetch\n    timeout: 1m\n"}
  ```

## Arguments (A)

Every case of this section is a `parse` and sends nothing: an arguments type that is not built cannot be given to a function, which is PAR6 for the cases 2 to 4.

**1.** `parse::<RunArgs>` accepts these, each with the code 0 (ARG1, PAR1, PAR5, 5.1):

| Arguments | Result |
| --- | --- |
| `["demo", "export"]` | `RunArgs { space: demo, workflow: export, output: OutputArgs { json: false }, params: ParamArgs::default() }`, and `params.values` is empty |
| `["demo", "--param", "limit=250", "export", "--param=label=a=b", "--json", "--param", "region="]` | `space`, `workflow` and `output` as above with `json` true; `params.values` is exactly `label` → `a=b`, `limit` → `250`, `region` → the empty text |
| `["demo", "export", "--param", "label=a,limit=2"]` | `params.values` is exactly `label` → `a,limit=2` |
| `["demo", "export", "--param", "limit=-3", "--param", "label= a b "]` | `params.values` is exactly `label` → the five characters ` a b `, with its spaces, and `limit` → `-3` |

**2.** An argument of `--param` without `=`. For each `a` of `limit`, `a b` and the empty text, `parse::<RunArgs>(&["demo", "export", "--param", a])` is refused as `ValueValidation` (the code 2), and `T` holds the reason of 5.2: `the parameter `, `a` as `{:?}` writes it, and ` has no '=': a parameter is given as NAME=VALUE`. For `limit` that is `the parameter "limit" has no '=': a parameter is given as NAME=VALUE`. `T` also holds `'--param <NAME=VALUE>'`. `["demo", "export", "--param="]` is refused in the same way, with the reason of the empty text (PAR2, 5.2).

**3.** A name that is no parameter name. For each `n` of the empty text, `Limit`, `1x`, `a b`, `limit` with one space in front of it, `limit` with one space behind it, and the letter `a` 65 times, `parse::<RunArgs>(&["demo", "export", "--param", "<n>=5"])` is refused as `ValueValidation` (the code 2), and `T` holds the text of `ParamName::new(n).unwrap_err()`. The two arguments with a space are the eight characters of a space and `limit=5`, and of `limit`, a space and `=5`: the name is not trimmed (PAR1, PAR3, 5.2).

**4.** A name that is given twice (PAR4, 5.2). `parse::<RunArgs>` of each row is refused (the code 2):

| Arguments | Kind | `T` |
| --- | --- | --- |
| `["demo", "export", "--param", "limit=1", "--param", "limit=2"]` | `ArgumentConflict` | holds `the argument '--param limit=<VALUE>' cannot be used multiple times`; no line of it starts with `Usage: ` |
| `["demo", "export", "--param", "limit=1", "--param", "limit=1"]` | `ArgumentConflict` | the same two |
| `["demo", "export", "--param", "a=1", "--param", "b=2", "--param", "a=3"]` | `ArgumentConflict` | holds `the argument '--param a=<VALUE>' cannot be used multiple times`; no line starts with `Usage: ` |
| `["--param=b=1", "demo", "--param", "a=1", "export", "--param", "b="]` | `ArgumentConflict` | holds `the argument '--param b=<VALUE>' cannot be used multiple times`; no line starts with `Usage: ` |
| `["demo", "--param", "a=1", "--param", "a=2"]` | `MissingRequiredArgument` | what `clap` refuses itself comes first |
| `["demo", "export", "--param", "a=1", "--param", "a=2", "--param", "b"]` | `ValueValidation` | holds the reason of case 2 for `b` |
| `["demo", "export", "--param", "a=1", "--param", "a=2", "--json", "--json"]` | `ArgumentConflict` | holds `the argument '--json' cannot be used multiple times` |

**5.** Other command lines that `RunArgs` refuses, each with the code 2 (ARG4, ARG5, ARG6):

| Arguments | Kind |
| --- | --- |
| `["demo", "export", "--param"]` | `InvalidValue` |
| `["demo", "export", "--params", "a=2"]`; `["demo", "export", "-p", "a=2"]`; `["demo", "export", "--param", "a=1", "b=2"]`; `["demo", "export", "extra"]` | `UnknownArgument` |
| `["demo", "export", "--from", "2026-12-01", "--to", "2026-12-02"]`; `["demo", "export", "--to", "2026-12-02"]`; `["demo", "export", "--interval", "x"]`; `["demo", "export", "--run-after", "other"]`; `["demo", "export", "--with-dependents"]`; `["demo", "export", "--token", "x"]` | `UnknownArgument` |
| `["demo"]`; `[]`; `["demo", "--param", "a=1"]` | `MissingRequiredArgument` |
| `["demo", "export", "--json", "--json"]` | `ArgumentConflict` |
| `["demo", "export", "--json=true"]` | refused; the kind is not compared |
| `["Demo", "export", "--param", "a=1"]`; `["demo", "Export", "--param", "a=1"]` | `ValueValidation` |

**6.** `parse::<RerunArgs>` accepts these, each with the code 0 (ARG2, 5.1): `["demo", "export", DONE, "--from", "load"]` → `RerunArgs { space: demo, workflow: export, run_id: DONE, from: load, output: OutputArgs { json: false } }`; `["--from=load", "demo", "--json", "export", DONE]` → the same with `json` true.

**7.** Command lines that `RerunArgs` refuses, each with the code 2 (ARG4, ARG5, ARG6):

| Arguments | Kind |
| --- | --- |
| `["demo", "export", DONE]`; `["demo", "export", "--from", "load"]`; `[]` | `MissingRequiredArgument` |
| `["demo", "export", DONE, "--from"]` | `InvalidValue` |
| `["demo", "export", DONE, "--from", "load", "--from", "fetch"]` | `ArgumentConflict` |
| `["demo", "export", DONE, "--from", "Load"]`; `["demo", "export", DONE, "--from", ""]`; `["Demo", "export", DONE, "--from", "load"]`; `["demo", "Export", DONE, "--from", "load"]` | `ValueValidation` |
| `["demo", "export", "2026-12-24T03:00:00Z_done", "--from", "load"]`; `["demo", "export", "latest", "--from", "load"]` | `ValueValidation`; for `latest`, `T` holds the text of `"latest".parse::<RunId>().unwrap_err()` |
| `["demo", "export", DONE, "extra", "--from", "load"]`; `["demo", "export", DONE, "--from", "load", "--param", "a=1"]`; `["demo", "export", DONE, "--step", "load"]`; `["demo", "export", DONE, "-f", "load"]` | `UnknownArgument` |
| `["demo", "export", DONE, "--from=load", "--json=true"]` | refused; the kind is not compared |

**8.** `parse::<ResumeArgs>` of `["demo", "export", LOST]` → `ResumeArgs { space: demo, workflow: export, run_id: LOST, output: OutputArgs { json: false } }`, and of `["--json", "demo", "export", LOST]` → the same with `json` true. `parse::<CancelArgs>` of `["demo", "export", LIVE]` → `CancelArgs { space: demo, workflow: export, run_id: LIVE, output: OutputArgs { json: false } }`, and of `["--json", "demo", "export", LIVE]` → the same with `json` true. Each with the code 0 (ARG3, 5.1).

**9.** Command lines that `ResumeArgs` and `CancelArgs` refuse; every row is parsed as both types, each with the code 2 (ARG4, ARG5, ARG6):

| Arguments | Kind |
| --- | --- |
| `["demo", "export"]`; `[]` | `MissingRequiredArgument` |
| `["demo", "export", "latest"]`; `[LOST]` | `ValueValidation` |
| `["demo", "export", LOST, "extra"]`; `["demo", "export", LOST, "--from", "load"]`; `["demo", "export", LOST, "--force"]`; `["demo", "export", LOST, "--param", "a=1"]`; `["demo", "export", LOST, "-f"]` | `UnknownArgument` |
| `["demo", "export", LOST, "--json", "--json"]` | `ArgumentConflict` |
| `["demo", "export", LOST, "--json=true"]` | refused; the kind is not compared |

**10.** The help. For each of the four types, `parse::<A>(&["--help"])` is an `Err` whose `exit_code()` is 0 and whose `use_stderr()` is false, and `T`, line by line, has what this table names (ARG7, SEC3, HLP2, 5.2, 5.6):

| Type | One line equals | One line holds the first text and ends with the second |
| --- | --- | --- |
| `RunArgs` | `Usage: pero [OPTIONS] <SPACE> <WORKFLOW>` | `<SPACE>` and `The space of the workflow`; `<WORKFLOW>` and `The name of the workflow`; `--json` and `Print the answer of the daemon as one line of JSON, for a script`; `--param <NAME=VALUE>` and `Give a parameter a value, once for each parameter. Not for a secret: the process list shows it` |
| `RerunArgs` | `Usage: pero [OPTIONS] --from <STEP> <SPACE> <WORKFLOW> <RUN_ID>` | `<SPACE>` and `The space of the workflow`; `<WORKFLOW>` and `The name of the workflow`; `<RUN_ID>` and `The run id of the earlier run`; `--from <STEP>` and `The first step that runs again. The steps before it are not run: the new run reuses their results` |
| `ResumeArgs` | `Usage: pero [OPTIONS] <SPACE> <WORKFLOW> <RUN_ID>` | `<SPACE>` and `The space of the workflow`; `<WORKFLOW>` and `The name of the workflow`; `<RUN_ID>` and `The run id of the run that needs attention` |
| `CancelArgs` | `Usage: pero [OPTIONS] <SPACE> <WORKFLOW> <RUN_ID>` | `<SPACE>` and `The space of the workflow`; `<WORKFLOW>` and `The name of the workflow`; `<RUN_ID>` and `The run id of the run to stop` |

For each of the four, `T` holds `--json`, and no line of `T` but the first holds the word `wrapper`: the first line is the sentence of the wrapper of `support` itself. In the help of `RunArgs` the line that holds `--json` and ends with its text stands in front of the line that holds `--param <NAME=VALUE>`. The help of `RerunArgs`, of `ResumeArgs` and of `CancelArgs` holds no `--param`.

## `pero run` against the stub (A)

**11.** `stub(DEMO(AccessLevel::Member))`. `call(run, parse(&["demo", "export", "--param", "limit=250", "--param", "full_refresh=true", "--param", "region=us", "--param", "label=a=b"]))` → `Ok` (the code 0). Afterwards `listed` has exactly one run id `N`, and the text is `N` and a line feed. For `shown(N)`: `params`, as a JSON value, equals `{"full_refresh":true,"label":"a=b","limit":250,"region":"us"}`; `overridden` is exactly the four names; `run.trigger` is `Trigger::Manual`; `run.started_by` is `tester` (RUN2, RUN4, CNV1 to CNV4, 5.4; 159, ST5 and CC3).

**12.** `stub(DEMO(AccessLevel::Member))`. `call(run, parse(&["demo", "export", "--json", "--param", "limit=0.5"]))` → `Ok` (the code 0), written with one write. The text is one line; read strictly as a `RunResponse` `a`, its run has the space `demo` and the workflow `export`, and the text equals `serde_json::to_string(&a)` and a line feed. Afterwards `listed` is exactly the run id of `a`, and for `shown` of it `params` equals `{"full_refresh":false,"label":"plain","limit":0.5,"region":"eu"}` and `overridden` is exactly `limit` (RUN2, RUN4, 5.4; 152, G4).

**13.** `stub(DEMO(AccessLevel::Member))`. `call(run, parse(&["demo", "export"]))` → `Ok` (the code 0). Afterwards `listed` has exactly one run id `N`, and the text is `N` and a line feed. For `shown(N)`: `params` equals `{"full_refresh":false,"label":"plain","limit":10,"region":"eu"}`, `overridden` is empty, and `run.started_by` is `tester` (RUN1, 5.4).

**14.** `stub(DEMO(AccessLevel::Member))`. `call(run, parse(&["demo", "export", "--param", "label="]))` → `Ok` (the code 0); the text is the one run id of `listed` and a line feed; `shown` of it has the empty JSON string as `params["label"]` (PAR1, CNV2).

**15.** What the daemon judges. Each row on a new `stub(DEMO(AccessLevel::Member))`: `call(run, parse(&["demo", "export", "--param", G]))` → `Err(e)`, nothing written (the code 1); `api(e)` is `invalid`; `L(e)` equals `msg("run_start", START(P))`; afterwards `listed` is empty (CNV5, PAR6, 5.3, 5.5; 152, E2):

| Row | `G` | `P` |
| --- | --- | --- |
| a | `ghost=1` | `{"ghost":"1"}` |
| b | `limit=abc` | `{"limit":"abc"}` |
| c | `limit=` | `{"limit":""}` |
| d | `limit= 250`, with a space behind the `=` | `{"limit":" 250"}` |
| e | `full_refresh=yes` | `{"full_refresh":"yes"}` |
| f | `full_refresh=True` | `{"full_refresh":"True"}` |
| g | `region=asia` | `{"region":"asia"}` |
| h | `region=` | `{"region":""}` |

**16.** The other errors of a start. Each row on a new `stub` of its seed → `Err(e)`, nothing written (the code 1); `api(e)` is the code; `L(e)` equals the message of the last column (RUN3, ALL2, 5.5; 152, E2):

| Row | Seed | Arguments | Code | `L(e)` equals |
| --- | --- | --- | --- | --- |
| a | `DEMO(AccessLevel::Member)` | `["ghost", "export", "--param", "limit=1"]` | `not_found` | `msg("workflow_show", {"space":"ghost","workflow":"export"})` |
| b | `DEMO(AccessLevel::Member)` | `["demo", "ghost", "--param", "limit=1"]` | `not_found` | `msg("workflow_show", {"space":"demo","workflow":"ghost"})` |
| c | `DEMO(AccessLevel::Reader)` | `["demo", "export", "--param", "limit=1"]` | `forbidden` | `msg("run_start", START({"limit":1}))`: a reader may ask `workflow_show` and may not start. Afterwards `listed` is empty |
| d | `NOBODY` | `["demo", "export", "--param", "limit=1"]` | `unauthenticated` | `msg("workflow_show", SHOW)` |
| e | `DEMO(AccessLevel::Member).run(live)` | `["demo", "export", "--param", "limit=1"]` | `conflict` | `msg("run_start", START({"limit":1}))`. Afterwards `listed` is exactly `LIVE` |
| f | `DEMO(AccessLevel::Reader)` | `["demo", "export"]` | `forbidden` | `msg("run_start", SHOW)`. Afterwards `listed` is empty |
| g | `NOBODY` | `["demo", "export"]` | `unauthenticated` | `msg("run_start", SHOW)` |

**17.** `stub(FULL(DEMO(AccessLevel::Member)))`. `call(run, parse(&["demo", "export", "--param", "limit=1"]))` → `Err(e)`, nothing written (the code 1); `api(e)` is `internal`. The case asks the server nothing more (5.5; 152, E2).

## `pero rerun` against the stub (A)

**18.** `stub(DEMO(AccessLevel::Member).run(done))`. `call(rerun, parse(&["demo", "export", DONE, "--from", "load"]))` → `Ok` (the code 0). Afterwards `listed` has exactly two run ids, `DONE` and one other, `N`, and the text is `N` and a line feed. For `shown(N)`: `run.trigger` is `Trigger::Rerun { based_on: DONE, from_step: load }`; `run.interval` equals `DAY`; `run_attempt` is 2; `run.started_by` is `tester` (RER1, RER2, 5.4; 159, RR6, RR7 and CC3).

**19.** `stub(DEMO(AccessLevel::Member).run(done))`. `call(rerun, parse(&["demo", "export", DONE, "--from", "fetch", "--json"]))` → `Ok` (the code 0), written with one write. The text is one line; read strictly as a `RunResponse` `a`, the text equals `serde_json::to_string(&a)` and a line feed; the run id of `a` is not `DONE` and is one of the two of `listed`; `a.run.trigger` is `Trigger::Rerun { based_on: DONE, from_step: fetch }`; `a.run.started_by` is `tester` (RER2; 152, G4).

**20.** The errors of a rerun. Each row on a new `stub` of its seed; `before` is `listed` before the action, where the row has one → `Err(e)`, nothing written (the code 1); `api(e)` is the code; `L(e)` equals `msg("run_rerun", J)` with the body of the row; afterwards `listed` equals `before` (5.5; 152, E2). `TWO` is `DEMO(AccessLevel::Member).run(done).run(live)`:

| Row | Seed | Arguments | Code | `J` |
| --- | --- | --- | --- | --- |
| a | `TWO` | `["demo", "export", GONE, "--from", "load"]` | `not_found` | `RERUN(GONE, "load")` |
| b | `TWO` | `["demo", "export", DONE, "--from", "ghost"]` | `invalid` | `RERUN(DONE, "ghost")` |
| c | `TWO` | `["demo", "export", LIVE, "--from", "load"]` | `conflict`: the base is running | `RERUN(LIVE, "load")` |
| d | `TWO` | `["demo", "export", DONE, "--from", "load"]` | `conflict`: the limit on parallel runs | `RERUN(DONE, "load")` |
| e | `TWO` | `["ghost", "export", DONE, "--from", "load"]` | `not_found` | `{"space":"ghost","workflow":"export","run_id":"<DONE>","from_step":"load"}` |
| f | `TWO` | `["demo", "ghost", DONE, "--from", "load"]` | `not_found` | `{"space":"demo","workflow":"ghost","run_id":"<DONE>","from_step":"load"}` |
| g | `RUNS(AccessLevel::Reader)` | `["demo", "export", DONE, "--from", "load"]` | `forbidden` | `RERUN(DONE, "load")` |
| h | `NOBODY` | `["demo", "export", DONE, "--from", "load"]` | `unauthenticated` | `RERUN(DONE, "load")`; no `before` and no `listed`, which the server would refuse |

**21.** `stub(FULL(DEMO(AccessLevel::Member).run(done)))`. `call(rerun, parse(&["demo", "export", DONE, "--from", "load"]))` → `Err(e)`, nothing written (the code 1); `api(e)` is `internal`. The case asks the server nothing more (5.5; 152, E2).

## `pero resume` and `pero cancel` against the stub (A)

**22.** `stub(RUNS(AccessLevel::Member))`. `call(resume, parse(&["demo", "export", LOST]))` → `Ok` (the code 0), and the text is the line `resume requested for the run 2026-12-24T04-00-00Z_lost`. Afterwards `shown(LOST).requests` has exactly one entry, of the kind `RunRequestKind::Resume` and with `by` equal to `tester`, and `shown(DONE).requests` and `shown(LIVE).requests` are empty (RES1, RES2, 5.4; 159, RE3 and CC3).

**23.** `stub(RUNS(AccessLevel::Member))`. `call(resume, parse(&["demo", "export", LOST, "--json"]))` → `Ok` (the code 0), written with one write. The text is one line; read strictly as a `RunResponse` `a`, the text equals `serde_json::to_string(&a)` and a line feed, and the run id of `a` is `LOST`. The status of `a` is not compared (RES2; 152, G4).

**24.** `stub(RUNS(AccessLevel::Member))`. `call(cancel, parse(&["demo", "export", LIVE]))`, twice → each time `Ok` (the code 0), and the text is the line `cancel requested for the run 2026-12-24T05-00-00Z_live`. Afterwards `shown(LIVE).run.cancel_requested` is true, and `shown(LIVE).requests` has exactly one entry, of the kind `RunRequestKind::Cancel` and with `by` equal to `tester` (CAN1, CAN2, CAN3, 5.4; 159, CA3 to CA5 and CC3).

**25.** `stub(RUNS(AccessLevel::Member))`. `call(cancel, parse(&["demo", "export", LOST, "--json"]))` → `Ok` (the code 0), written with one write. The text is one line; read strictly as a `RunResponse` `a`, the text equals `serde_json::to_string(&a)` and a line feed; the run id of `a` is `LOST` and `a.run.cancel_requested` is true. Afterwards `shown(LOST).requests` has exactly one entry, of the kind `RunRequestKind::Cancel`. The status of `a` is not compared (CAN2; 152, G4; 159, CA3 and CA4).

**26.** The errors of the two, on one `stub(RUNS(AccessLevel::Member))`, in this order. Each → `Err(e)`, nothing written (the code 1); `api(e)` is the code; `L(e)` equals the message of the last column. Afterwards `shown(id).requests` is empty for `DONE`, `LOST` and `LIVE` (5.5; 152, E2):

| Row | Action | Code | `L(e)` equals |
| --- | --- | --- | --- |
| a | `call(resume, parse(&["demo", "export", GONE]))` | `not_found` | `msg("run_resume", ADDR(GONE))` |
| b | `call(resume, parse(&["demo", "export", LIVE]))` | `conflict`: the run does not need attention | `msg("run_resume", ADDR(LIVE))` |
| c | `call(resume, parse(&["demo", "export", DONE]))` | `conflict` | `msg("run_resume", ADDR(DONE))` |
| d | `call(cancel, parse(&["demo", "export", GONE]))` | `not_found` | `msg("run_cancel", ADDR(GONE))` |
| e | `call(cancel, parse(&["demo", "export", DONE]))` | `conflict`: the run is finished | `msg("run_cancel", ADDR(DONE))` |

**27.** A reader, and a caller that the daemon does not know. Each → `Err(e)`, nothing written (the code 1); `api(e)` is the code; `L(e)` equals the message of the last column (5.5; 152, E2):

| Row | Server | Action | Code | `L(e)` equals |
| --- | --- | --- | --- | --- |
| a | `stub(RUNS(AccessLevel::Reader))` | `call(resume, parse(&["demo", "export", LOST]))` | `forbidden` | `msg("run_resume", ADDR(LOST))` |
| b | the server of row a | `call(cancel, parse(&["demo", "export", LIVE]))` | `forbidden` | `msg("run_cancel", ADDR(LIVE))` |
| c | `stub(NOBODY)` | `call(resume, parse(&["demo", "export", LOST]))` | `unauthenticated` | `msg("run_resume", ADDR(LOST))` |
| d | the server of row c | `call(cancel, parse(&["demo", "export", LIVE]))` | `unauthenticated` | `msg("run_cancel", ADDR(LIVE))` |

After the rows a and b, `listed` has the three run ids and `shown(id).requests` is empty for each of them.

## The requests and the output, through `Canned` (A)

**28.** `canned` with `run_start` → 200 `R`. One call, with the arguments built as a literal: `call(run, RunArgs { space: demo, workflow: export, output: OutputArgs { json: false }, params: ParamArgs::default() })` → `Ok` (the code 0) with the text `2026-12-25T03-00-00Z_k7f2` and a line feed. Requests: `[("run_start", SHOW)]`. So `run` with an empty `params` sends `run_start` without a member `params` and asks no `workflow_show`, as `run` of 152 did, and `RunArgs` has exactly these four public fields (RUN1, RUN5, 5.1, 5.4).

**29.** `canned` with `workflow_show` → 200 `W` and `run_start` → 200 `R`. `call(run, parse(&["demo", "export", "--param", "limit=1e3", "--param", "full_refresh=false", "--param", "ghost=true", "--param", "label=250", "--param", "region=250"]))` → `Ok` (the code 0), text `2026-12-25T03-00-00Z_k7f2` and a line feed. Requests: `[("workflow_show", SHOW), ("run_start", START({"full_refresh":false,"ghost":"true","label":"250","limit":1000.0,"region":"250"}))]` (RUN2, CNV1 to CNV4, 5.3).

**30.** The rows of the conversion. The case asserts first that, as `serde_json::Value`, `3` differs from `3.0`, `1000` from `1000.0` and `250` from `"250"`. Then each row on a new `canned` with `workflow_show` → 200 `W` and `run_start` → 200 `R`: `call(run, parse(&["demo", "export", "--param", G]))` → `Ok` (the code 0), text `2026-12-25T03-00-00Z_k7f2` and a line feed; requests `[("workflow_show", SHOW), ("run_start", START(P))]` (CNV1 to CNV5, 5.3):

| `G` | `P` | `G` | `P` |
| --- | --- | --- | --- |
| `limit=250` | `{"limit":250}` | `limit=true` | `{"limit":"true"}` |
| `limit=-3` | `{"limit":-3}` | `limit=abc` | `{"limit":"abc"}` |
| `limit=0` | `{"limit":0}` | `full_refresh=true` | `{"full_refresh":true}` |
| `limit=0.5` | `{"limit":0.5}` | `full_refresh=false` | `{"full_refresh":false}` |
| `limit=3` | `{"limit":3}` | `full_refresh=True` | `{"full_refresh":"True"}` |
| `limit=3.0` | `{"limit":3.0}` | `full_refresh=TRUE` | `{"full_refresh":"TRUE"}` |
| `limit=2.50` | `{"limit":2.5}` | `full_refresh=1` | `{"full_refresh":"1"}` |
| `limit=1E3` | `{"limit":1000.0}` | `full_refresh=yes` | `{"full_refresh":"yes"}` |
| `limit=18446744073709551615` | `{"limit":18446744073709551615}` | `full_refresh=` | `{"full_refresh":""}` |
| `limit=007` | `{"limit":"007"}` | `label=250` | `{"label":"250"}` |
| `limit=+5` | `{"limit":"+5"}` | `label=true` | `{"label":"true"}` |
| `limit=.5` | `{"limit":".5"}` | `label=` | `{"label":""}` |
| `limit=5.` | `{"limit":"5."}` | `label= a b `, with a space at both ends of the value | `{"label":" a b "}` |
| `limit=0x10` | `{"limit":"0x10"}` | `region=us` | `{"region":"us"}` |
| `limit=1_000` | `{"limit":"1_000"}` | `region=asia` | `{"region":"asia"}` |
| `limit=NaN` | `{"limit":"NaN"}` | `region=250` | `{"region":"250"}` |
| `limit=1e999` | `{"limit":"1e999"}` | `ghost=250` | `{"ghost":"250"}` |
| `limit=` | `{"limit":""}` | `ghost=true` | `{"ghost":"true"}` |
| `limit= 250`, with a space behind the `=` | `{"limit":" 250"}` | `limit=250 `, with a space at the end | `{"limit":"250 "}` |
| `full_refresh= true`, with a space behind the `=` | `{"full_refresh":" true"}` | `full_refresh=true `, with a space at the end | `{"full_refresh":"true "}` |
| `region= us`, with a space behind the `=` | `{"region":" us"}` | | |

These are 41 rows. In the last three the text of a boolean and of a choice keeps its space and is sent as a JSON string: nothing is trimmed (CNV2, CNV3).

**31.** `canned` with `workflow_show` → 200 `W_ODD` and `run_start` → 200 `R`. `call(run, parse(&["demo", "export", "--param", "limit=250"]))` → `Ok` (the code 0); requests `[("workflow_show", SHOW), ("run_start", START({"limit":250}))]`: the type is the one of `definition` (CNV6).

**32.** `canned` with `run_rerun`, `run_resume` and `run_cancel` → 200 `R` each. In this order, each → `Ok` (the code 0):

- `call(rerun, parse(&["demo", "export", LOST, "--from", "load"]))`, text `2026-12-25T03-00-00Z_k7f2` and a line feed;
- `call(resume, parse(&["demo", "export", LOST]))`, text the line `resume requested for the run 2026-12-25T03-00-00Z_k7f2`;
- `call(cancel, parse(&["demo", "export", LIVE]))`, text the line `cancel requested for the run 2026-12-25T03-00-00Z_k7f2`.

Requests: `[("run_rerun", RERUN(LOST, "load")), ("run_resume", ADDR(LOST)), ("run_cancel", ADDR(LIVE))]`. The run id of each text is the one of the answer and not the one of the arguments (RER1, RER2, RES1, RES2, CAN1, CAN2, 5.4).

Then a cancel that was already asked for. The case asserts first that `R_ASKED` reads and that its `run.cancel_requested` is true. On a new `canned` with `run_cancel` → 200 `R_ASKED`: `call(cancel, parse(&["demo", "export", LIVE]))` → `Ok` (the code 0), text the line `cancel requested for the run 2026-12-25T03-00-00Z_k7f2`. Requests: `[("run_cancel", ADDR(LIVE))]`. On another new `canned` with the same answer: `call(cancel, parse(&["demo", "export", LIVE, "--json"]))` → `Ok` (the code 0), text `R_ASKED` and one line feed. Requests: `[("run_cancel", ADDR(LIVE))]`. So a cancel is one request and a success whatever `cancel_requested` the answer has (CAN1, CAN3, ALL3).

**33.** The output with `--json`, and what no output holds. Once for each body `B` of `R` and `R_ODD`: `canned` with `workflow_show` → 200 `W`, and `run_start`, `run_rerun`, `run_resume` and `run_cancel` → 200 `B` each. Every call → `Ok` (the code 0):

| Action | Text |
| --- | --- |
| `call(run, parse(&["demo", "export", "--json"]))` | `B` and one line feed |
| `call(run, parse(&["demo", "export", "--param", "label=not-for-the-output", "--json"]))` | `B` and one line feed |
| `call(rerun, parse(&["demo", "export", LOST, "--from", "load", "--json"]))` | `B` and one line feed |
| `call(resume, parse(&["demo", "export", LOST, "--json"]))` | `B` and one line feed |
| `call(cancel, parse(&["demo", "export", LIVE, "--json"]))` | `B` and one line feed |
| `call(run, parse(&["demo", "export", "--param", "label=not-for-the-output"]))` | `2026-12-25T03-00-00Z_k7f2` and a line feed |
| `call(run, parse(&["demo", "export"]))` | `2026-12-25T03-00-00Z_k7f2` and a line feed |
| `call(rerun, parse(&["demo", "export", LOST, "--from", "load"]))` | `2026-12-25T03-00-00Z_k7f2` and a line feed |
| `call(resume, parse(&["demo", "export", LOST]))` | the line `resume requested for the run 2026-12-25T03-00-00Z_k7f2` |
| `call(cancel, parse(&["demo", "export", LIVE]))` | the line `cancel requested for the run 2026-12-25T03-00-00Z_k7f2` |

“`B` and one line feed” is character for character the body as it is written in this document: for `R_ODD` the escapes `\u001b`, `\u202e` and `\u007f` stay six characters each, so the text has no unsafe character but its line feed (`assert_safe_lines(text, 1)`). No text holds `not-for-the-output`, and for `R_ODD` the texts without `--json` hold nothing of the name.

Requests, for the ten calls in the order of the table, with `LABEL` for `START({"label":"not-for-the-output"})`: `[("run_start", SHOW), ("workflow_show", SHOW), ("run_start", LABEL), ("run_rerun", RERUN(LOST, "load")), ("run_resume", ADDR(LOST)), ("run_cancel", ADDR(LIVE)), ("workflow_show", SHOW), ("run_start", LABEL), ("run_start", SHOW), ("run_rerun", RERUN(LOST, "load")), ("run_resume", ADDR(LOST)), ("run_cancel", ADDR(LIVE))]`. So `--json` changes no request, a start without a parameter asks no `workflow_show`, and the value of the parameter is in the `run_start` request and nowhere else (RUN1, RUN4, RER2, RES2, CAN2, SEC2, 5.4; 152, G3 and G4).

## The failures, through `Canned` (A)

The six *situations*: where a request of the four functions can fail.

| Situation | Action | The failing request | Answered besides it | The requests up to the failure |
| --- | --- | --- | --- | --- |
| a | `call(run, parse(&["demo", "export"]))` | `run_start` | nothing | `[("run_start", SHOW)]` |
| b | `call(run, parse(&["demo", "export", "--param", "limit=1"]))` | `workflow_show` | `run_start` → 200 `R` | `[("workflow_show", SHOW)]`: `run_start` is not sent |
| c | the action of b | `run_start` | `workflow_show` → 200 `W` | `[("workflow_show", SHOW), ("run_start", START({"limit":1}))]` |
| d | `call(rerun, parse(&["demo", "export", DONE, "--from", "load"]))` | `run_rerun` | nothing | `[("run_rerun", RERUN(DONE, "load"))]` |
| e | `call(resume, parse(&["demo", "export", LOST]))` | `run_resume` | nothing | `[("run_resume", ADDR(LOST))]` |
| f | `call(cancel, parse(&["demo", "export", LIVE]))` | `run_cancel` | nothing | `[("run_cancel", ADDR(LIVE))]` |

The command `C` of a situation is the one of its failing request: `RunStartRequest` for a and c, `WorkflowShowRequest` for b, `RunRerunRequest` for d, `RunResumeRequest` for e, `RunCancelRequest` for f. Every case below runs every situation, each on a new `canned` with the answers of its row and those that the case names. Every result is an `Err` with nothing written, which is the code 1.

**34.** An error of the daemon. For each situation and each `code` of `unauthenticated`, `forbidden`, `not_found`, `method_not_allowed`, `conflict`, `too_large`, `invalid`, `internal` and `unavailable`: the failing request → `encode_error(&ApiError::new(code, REFUSED))`, and `daemon_status` → 200 `OTHER`. → `Err(e)`, nothing written; `api(e)` is `code`; `L(e)` is `the request was refused`; the requests are exactly those of the situation, and no `daemon_status` among them (ALL2, ALL4, RUN3, 5.5; 152, E2 and V2).

**35.** A daemon of another version that refuses the request. For each situation and each `code` of `unknown_command` and `bad_request`: the failing request → `encode_error(&ApiError::new(code, REFUSED))`, and `daemon_status` → 200 `OTHER`. → `Err(CliError::OtherVersion { daemon, client, .. })` with `daemon` equal to `9.9.9-other` and `client` equal to `VERSION`, nothing written; `L` of it is `the request was refused` followed by `TAIL`; the requests are those of the situation and then `("daemon_status", {})` (ALL2, RUN3; 152, V2 and V3).

**36.** As case 35, with `daemon_status` → 200 `SAME`. → `Err(e)`, nothing written; `api(e)` is `code`; `L(e)` is `the request was refused`; the requests are those of the situation and then `("daemon_status", {})` (ALL2; 152, V4 and E2).

**37.** An answer that does not read. For each situation the failing request → 200 `STRANGE`, three times (ALL2, ALL4, RUN3; 152, V1 to V5):

| Row | `daemon_status` | Result |
| --- | --- | --- |
| i | → 200 `OTHER` | `Err(CliError::OtherVersion { daemon, client, .. })` with `daemon` equal to `9.9.9-other` and `client` equal to `VERSION`; `L` of it is `U(C)` followed by `TAIL` |
| ii | → 200 `SAME` | `Err(CliError::Unreadable { .. })`; `L` of it is `U(C)`, and it holds the text of the `serde_json` cause of `unread::<C>(200, STRANGE)` once |
| iii | nothing is canned for it | `Err(CliError::Unreadable { .. })`; `L` of it is `U(C)` |

Nothing is written, and the requests are those of the situation and then `("daemon_status", {})`, in every row.

**38.** Nothing serves the socket of `sb`. For each of the actions of the situations a, b, d, e and f, with `Client::new(sb.socket())`: → `Err(e)`, nothing written (the code 1); `e` is `CliError::Client(ClientError::Connect { .. })`, and `L(e)` starts with `cannot connect to the daemon on the socket `, the path of the socket and `: ` (ALL2; 152, E1 and G2).

## `pero run --param` through the binary (A)

The cases 61 to 65 were added by design iteration 2 and have the numbers behind those of iteration 1. Each is a test that is not async, as the cases 47 to 52 of 152 are: it serves the stub with `stub(seed)`, starts the binary with `on.sb.pero(&[…])` and reads `out`; `listed`, `shown` and `msg` ask the same server afterwards. Nothing but the command `run` is started.

**61.** `stub(DEMO(AccessLevel::Member))`. `out` is `on.sb.pero(&["run", "demo", "export", "--param", "limit=250", "--param", "full_refresh=true"])`. → `out.code` is `Some(0)`; `out.stderr` is empty. Afterwards `listed` has exactly one run id `N`, and `out.stdout` is `N` and a line feed. For `shown(N)`: `params`, as a JSON value, equals `{"full_refresh":true,"label":"plain","limit":250,"region":"eu"}`, and `overridden` is exactly `full_refresh` and `limit` (BIN1, RUN2, CNV3, CNV4; 159, ST5).

**62.** `stub(DEMO(AccessLevel::Member))`. `out` is `on.sb.pero(&["run", "demo", "export", "--param", "limit=1", "--param", "limit=2"])`. → `out.code` is `Some(2)`; `out.stdout` is empty; a line of `out.stderr` equals `error: the argument '--param limit=<VALUE>' cannot be used multiple times`, and a line of it equals `USAGE_RUN`; `out.stderr` holds neither `limit=1` nor `limit=2`. Afterwards `listed` is empty (BIN2, PAR4, PAR6, 5.2).

**63.** `stub(DEMO(AccessLevel::Member))`. `out` is `on.sb.pero(&["run", "demo", "export", "--param", "limit"])`. → `out.code` is `Some(2)`; `out.stdout` is empty; a line of `out.stderr` equals `error: invalid value 'limit' for '--param <NAME=VALUE>': the parameter "limit" has no '=': a parameter is given as NAME=VALUE`, and a line of it equals `USAGE_RUN`. Afterwards `listed` is empty (BIN3, PAR2, PAR6, 5.2).

**64.** `stub(DEMO(AccessLevel::Member))`. `out` is `on.sb.pero(&["run", "demo", "export", "--param", "limit=abc"])`. → `out.code` is `Some(1)`; `out.stdout` is empty; `out.stderr` is exactly `pero: `, `msg("run_start", START({"limit":"abc"}))` and one line feed. Afterwards `listed` is empty (BIN4, CNV5, 5.5; 166, EL1 and EL2).

**65.** Nothing serves the socket. `out` is `Sandbox::new().pero(&["run", "--help"])`. → `out.code` is `Some(0)`; `out.stderr` is empty. Of `out.stdout`: the first line equals `Starts a run of a workflow and prints its run id, or with --json the answer of the daemon`; a line equals `USAGE_RUN`; one line holds `--json` and ends with `Print the answer of the daemon as one line of JSON, for a script`; a later line holds `--param <NAME=VALUE>` and ends with `Give a parameter a value, once for each parameter. Not for a secret: the process list shows it`; and no line holds the word `wrapper` (BIN5, ARG7, SEC3, 5.6; 166, HP3 and HP4).

## Unit cases (U)

| # | What | Statement |
| --- | --- | --- |
| 39 | The conversion, as the function that gives the value for a definition and a text: every row of the two tables of 5.3, for the type `number`; and for it also `-0` (written back as `-0.0`), `18446744073709551616` and `-9223372036854775809` (a number for which `is_f64()` is true), `-9223372036854775808` (a whole number), `1e-7`, `1.0e0` (written back as `1.0`), `0.30000000000000004` (written back as it is), the digits U+0661 U+0662, `-`, `1 2`, and `250` with a line feed behind it or a tab in front of it, each of the last five as a text. For the type `bool` only `true` and `false` are no text. For `string`, for `choice` and without a definition every text of the list is a text. The function has no error | CNV1 to CNV5, 5.3 |
| 40 | The parser of one `--param`: `a=b`; `a==b` gives the name `a` and the value `=b`; `a=` gives the empty value; a value with `é` and with a character outside the basic plane is kept; `=` and `=x` give the error of the name with the text of `ParamName::new("")`; `abc`, the empty text and a text with a space give the reason of 5.2, whose `Display` text is compared whole | PAR1 to PAR3, 5.2 |
| 41 | `ParamArgs` on a `clap::Command` that `ParamArgs::augment_args` built: no occurrence gives the empty map; three occurrences give three entries; `update_from_arg_matches` replaces the values that were there; a name twice gives an error of the kind `ArgumentConflict` whose context has `ContextKind::InvalidArg` and `ContextKind::PriorArg`, both the text `--param <name>=<VALUE>`, and no `ContextKind::Usage` | PAR4, PAR5, 5.2 |
| 42 | A writer that refuses every write: each of `run` without a parameter, `run` with one, `rerun`, `resume` and `cancel`, with and without `--json`, against a `Dispatch` served in the test, returns `CliError::Output` with the error of the writer. A writer that counts: one call of `write_all` for every success, and none for every failure of the cases 34 to 37 that the test repeats | ALL1; 152, G2 and G5 |
| 43 | `run` against a `Dispatch` served in the test that records its requests: with a parameter, `workflow_show` comes first and `run_start` second; a workflow whose definition has no parameter at all, with `--param x=1`, sends `{"x":"1"}`; an answer of `workflow_show` with the status 503 and a body that is no JSON ends the command before `run_start` | RUN2, RUN3, CNV2 |

## Reading (R)

| # | What the code reviewer reads | Statement |
| --- | --- | --- |
| 44 | The diff of `crates/pero-api/src/cli/mod.rs` between main and the branch touches the five places of WRK2 and no other line: the added line `mod run_changes;` (or `pub(crate) mod run_changes;`) between `mod daemon;` and `pub(crate) mod text;`; the added statement `pub use run_changes::{CancelArgs, ParamArgs, RerunArgs, ResumeArgs, cancel, rerun, resume};` between `pub use daemon::{…};` and `pub use text::safe_text;`; in `RunArgs` the two added lines `#[command(flatten)]` and `pub params: ParamArgs,` behind the field `output`, with the three fields in front of them, their doc comments and the derives as on main; the doc comment and the body of `run`, with its signature line as on main; and `use` lines at the top, where only a name that the file no longer uses is gone. The module documentation, `VERSION`, `OutputArgs`, `CliError`, `ask`, `explain` and `emit` are as on main. The file holds no parser of a parameter, no conversion and no `WorkflowShowRequest`: `run` reaches them in `run_changes.rs`. In the two unit test files, `git diff main...HEAD` shows the one added line `params: crate::cli::ParamArgs::default(),` in each `RunArgs` literal, the one added line `mod cli_run_changes;` in `tests.rs`, and nothing else | WRK2, WRK4, RUN5, ALL4 |
| 45 | The code of `crates/pero-api/src/cli/run_changes.rs`, and the changed `run` of `cli/mod.rs` with it in the cases 45 to 49, opens no file, reads no environment variable and no standard input, takes no clock, starts no process, writes no log record and prints with no macro; it names nothing of `pero_api::stub` and nothing of `pero_config`. No argument has an `env` attribute, and nothing asks the caller a question | SEC1, ALL3; 152, G1 |
| 46 | No arguments type of the file has a field, and no function a behaviour, for a feature of the list of `CLAUDE.md`, “Do not build second and third wave features”: no interval of a run, no `run_after`, no token | ARG6; 152, G8 |
| 47 | Every request of the four functions, `workflow_show` of `run` among them, goes through `ask` of `cli/mod.rs`; the new file calls neither `Client::call` nor `Client::daemon_version` itself; no function sends a request again after an answer, whatever the answer holds; nothing is retried and nothing sleeps; the file defines no exit code and no variant of an error that a function returns | ALL2, ALL3, ALL4; 152, E3, V2 and V5 |
| 48 | The doc comment of every field of the four types, and of the option `--param`, is the line of 5.6 with a full stop at its end, in one paragraph, and none holds the word `wrapper`. The file gives no command an `about`: the line of a command is written by 172 | HLP1, HLP2, SEC3, 5.6 |
| 49 | The text of a parameter value goes from the parser into `ParamArgs::values` and from there into the `run_start` request, and to no other place: it is in no `format!`, in no error of the file and in no log record. Of the answer of `workflow_show` the code reads `definition.params` and nothing else | SEC2, CNV6 |

## Commands (C)

Each is run in the task worktree.

**50.** `scripts/check.sh` passes (`CLAUDE.md`, “Commands”).

**51.** `git diff --name-only main...HEAD` lists only files of section 9 of the specification: none under `crates/pero/`, `crates/pero-api/src/stub/`, `crates/pero-api/src/server/` or `tests/acceptance/src/`, of `tests/acceptance/tests/cli/` only `arguments.rs`, and neither `crates/pero-api/Cargo.toml` nor `Cargo.lock`. The three lines that the developer adds to the two unit test files are the whole of their difference (WRK1, WRK4):

```
git diff --name-only main...HEAD
git diff --numstat main...HEAD -- crates/pero-api/src/tests.rs crates/pero-api/src/tests/cli_commands.rs
```

The second command prints two lines: 2 added and 0 removed for `tests.rs`, and 1 added and 0 removed for `tests/cli_commands.rs`.

**52.** The frozen file of 152 differs from main by the one added line of section 7.1, no other file of that target differs, and the frozen targets and the crate `pero` pass (WRK3, 7.1, RUN5):

```
git diff --numstat main...HEAD -- tests/acceptance/tests/cli
git diff main...HEAD -- tests/acceptance/tests/cli/arguments.rs
cargo fmt --all --check
cargo test -p pero-acceptance --test cli --test cli_wire --test skeleton --locked
cargo test -p pero --locked
git diff --exit-code main...HEAD -- crates/pero
```

The first command prints one line, for `tests/acceptance/tests/cli/arguments.rs`, with 1 added and 0 removed lines. The second shows the added line `        params: pero_api::cli::ParamArgs::default(),` behind the line `        output: json(on),` of case 5. The formatter reports nothing. The three targets pass 54, 27 and 42 tests, the unit tests of the crate `pero` pass, and the last command prints nothing: no file of that crate differs.

**53.** The search of 027 finds nothing in the target (specification, section 7; 027, section 12):

```
git grep -n -E 'pero_exe|get_program|get_envs|current_exe' -- tests/acceptance/tests/cli_run_changes
```

## Seeded faults (F)

Each is made in a scratch copy and never committed. The named cases must fail, and pass again without the fault.

| # | The fault | Cases that must fail | Statement |
| --- | --- | --- | --- |
| 54 | The conversion sends every value as a text | 11, 12, 29, 30, 31 | CNV1, CNV3, CNV4 |
| 55 | A name that is given twice is accepted, and the last value wins | 4 | PAR4 |
| 56 | `run_start` is sent although `workflow_show` failed, with every value as a text | 34, 35, 37 (each in situation b) | RUN3 |
| 57 | `resume` and `cancel` write the run id of their arguments | 32, 33 | RES2, CAN2, 5.4 |
| 58 | The text of a number is trimmed before it is read | 15 (row d), 30 | CNV4 |
| 59 | `rerun` sends its request with `Client::call`, without the check of the version | 35, 37 (each in situation d) | ALL2 |
| 60 | `run` asks `workflow_show` also when no `--param` is given | 28, 33, 34 (situation a) | RUN1 |
| 66 | The name of a parameter is trimmed before it is checked | 3 (the two names with a space) | PAR1, PAR3 |
| 67 | The text of a `bool` is trimmed before it is compared with `true` and `false` | 30 (the two rows of `full_refresh` with a space) | CNV3 |
| 68 | The text of a `choice` is trimmed before it is sent | 30 (the row `region= us`) | CNV2 |
| 69 | `cancel` sends `run_cancel` a second time when the answer has `cancel_requested` true | 32 (its second part) | CAN3, ALL3 |
| 70 | The field `params` of `RunArgs` is declared in front of `output` | 10, 65 | 5.1, ARG7, BIN5 |

The faults 60 and 66 to 70 ran in the prototype of design iteration 2, one run each, and the named cases failed. With 66, 67, 68 and 69 no case of design iteration 1 failed: each is caught only by what this iteration added. With 60, the frozen case 51 of 152 failed too.

## Where each error code comes from

| Code | `pero run` | `pero rerun` | `pero resume` | `pero cancel` |
| --- | --- | --- | --- | --- |
| `invalid` | stub: 15 | stub: 20 b | canned: 34 | canned: 34 |
| `not_found` | stub: 16 a, b | stub: 20 a, e, f | stub: 26 a | stub: 26 d |
| `forbidden` | stub: 16 c, f | stub: 20 g | stub: 27 a | stub: 27 b |
| `unauthenticated` | stub: 16 d, g | stub: 20 h | stub: 27 c | stub: 27 d |
| `conflict` | stub: 16 e | stub: 20 c, d | stub: 26 b, c | stub: 26 e |
| `internal` | stub: 17 | stub: 21 | canned: 34 | canned: 34 |
| `too_large`, `unavailable`, `method_not_allowed` | canned: 34 | canned: 34 | canned: 34 | canned: 34 |
| `unknown_command`, `bad_request` | canned: 35, 36 | canned: 35, 36 | canned: 35, 36 | canned: 35, 36 |

The stub answers `bad_request` only to a body that does not read as the request, which no command of this task sends, and it never answers the codes of the last two rows to these commands; for `pero resume` and `pero cancel` it has no `invalid` and no `internal`. Case 34 holds every code for every command all the same. Through the binary, case 64 holds the one line and the exit code 1 for an `invalid` of `pero run`; the line and the code are the same for every error, because the code chooses neither (specification, 5.5).

## Statements and cases

| Statement | Cases |
| --- | --- |
| ARG1 | 1 |
| ARG2 | 6 |
| ARG3 | 8 |
| ARG4 | 5, 7, 9 |
| ARG5 | 2, 5, 7, 9 |
| ARG6 | 5, 7, 9, 46 |
| ARG7 | 10, 65, 70 |
| PAR1 | 1, 3, 14, 40, 66 |
| PAR2 | 2, 40, 63 |
| PAR3 | 3, 40, 66 |
| PAR4 | 4, 41, 55, 62 |
| PAR5 | 1, 41 |
| PAR6 | 2, 3, 4, 15, 62, 63 |
| CNV1 | 11, 29, 30, 39, 54 |
| CNV2 | 14, 29, 30, 43, 68 |
| CNV3 | 11, 29, 30, 39, 61, 67 |
| CNV4 | 11, 12, 30, 39, 58, 61 |
| CNV5 | 15, 30, 39, 64 |
| CNV6 | 31, 49 |
| RUN1 | 13, 28, 33, 60 |
| RUN2 | 11, 12, 29, 43, 61 |
| RUN3 | 16, 34, 35, 37, 43, 56 |
| RUN4 | 11, 12, 33 |
| RUN5 | 28, 44, 52 |
| RER1 | 18, 32 |
| RER2 | 18, 19, 32, 33 |
| RES1 | 22, 32 |
| RES2 | 22, 23, 32, 33, 57 |
| CAN1 | 24, 32 |
| CAN2 | 24, 25, 32, 33, 57 |
| CAN3 | 24, 32, 69 |
| ALL1 | 42, and every case with “one write” or “nothing written” |
| ALL2 | 34, 35, 36, 37, 38, 47, 59 |
| ALL3 | 32, 45, 47, 69, and the exact requests of the cases 28 to 37 |
| ALL4 | 34, 37, 44, 47 |
| SEC1 | 45 |
| SEC2 | 33, 49 |
| SEC3 | 10, 48, 65 |
| HLP1 | 48 |
| HLP2 | 10, 48 |
| BIN1 | 61 |
| BIN2 | 62 |
| BIN3 | 63 |
| BIN4 | 64 |
| BIN5 | 65, 70 |
| WRK1 | 51 |
| WRK2 | 44 |
| WRK3 | 52 |
| WRK4 | 44, 51 |
| 5.1 (the types and the signatures) | 1, 6, 8, 28, 70, and every `call` |
| 5.2 | 2, 3, 4, 10, 40, 41, 62, 63 |
| 5.3 | 29, 30, 39 |
| 5.4 | 11, 12, 13, 18, 22, 24, 28, 32, 33 |
| 5.5 | 15, 16, 17, 20, 21, 26, 27, 34 to 38, 64 |
| 5.6 | 10, 48, 65 |
| 5.7 | 52 (no file of the crate `pero` differs, and its tests pass) and 61 to 65 (the variant `Run` as it is takes `--param`). The variants `Rerun`, `Resume` and `Cancel` and their arms are 172’s, which has the cases that run those three as processes |
| 7.1 | 52 |
