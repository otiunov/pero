# 231-ops-system-space: test cases

Design iteration 3. The statements are those of `spec.md`, sections 6 and 11. The cases 1 to 50 keep their numbers of iteration 1; the cases 51 to 62 are new in iteration 2. Changed in iteration 2: 1, 2, 8, 9, 12 to 24, the fixture of 25 to 29, 27 to 31, 34 to 38, 40, 43 and 47 to 49. Changed in iteration 3, for design review 2, N1: the value of `BUCKET` in `VARS_TEXT`, with it the expected pair of case 52, the start of case 60, and the conventions of the block “`pero prune --step`”. No case was added or removed, and no statement changed.

## Kinds

| Kind | Cases | Count | Who writes them |
| --- | --- | --- | --- |
| Acceptance, in the test process, no process started | 1 to 24, 51 to 59 | 33 | The acceptance test author, target `ops_system_space` |
| Acceptance with a real process: the engine in the test process and a real `pero wrapper` for the step | 25 to 29 | 5 | The same target |
| Acceptance with a real process: `pero prune --step` through `PruneSandbox` | 30, 31, 60 | 3 | The same target |
| Unit | 32 to 38, 61, 62 | 9 | The developer, in `pero-ops` |
| Reading | 39 to 44 | 6 | The code reviewer |
| Command | 45 to 50 | 6 | The developer, the code reviewer and the integration tester |

62 cases, 41 of them acceptance cases. The acceptance cases are written from section 5 of the specification, the public interface of the merged crates and the harness. Every case can fail: what would make it fail is said where it is not plain.

## Conventions

- `TEXT` is `pero_ops::PRUNE_WORKFLOW_YAML`. `HASH` is the hash of section 4 of the specification. `EXPECTED` is the text of section 4, written into the test as a constant from `tasks/231-ops-system-space/prune.yaml`.
- `SYS` is the `SpaceName` `system`, `PRUNE` the `WorkflowName` `prune`, `OPS` the `SpaceName` `ops`. A test builds a name with a helper that fails the test on an error.
- `T1` is `2026-12-25T03:00:00.000Z` and `T2` is `2026-12-26T03:00:00.000Z`.
- `TMP` is a `tempfile::TempDir` of the test. `ROOT` is the folder `TMP/data`, which the test creates. `STORE` is `pero_state::FileStore::new(ROOT)`. `DIR` is `ROOT/workflows/system/prune`.
- `TREE` is `pero_acceptance::tree(ROOT)`: every name below `ROOT` with its kind and its bytes. “Nothing is written” means that `TREE` after the call equals `TREE` before it.
- The checks, the last argument of `ensure_built_in`:
  - `PASS` fails the test when the bytes that it is given are not the bytes of the text of the call, counts its calls, and returns a `CheckReport` with the layers `file` and `environment`, no finding and no command.
  - `NEVER` fails the test when it is called.
  - `REPORT(layers, findings)` counts its calls and returns a `CheckReport` with these layers, these findings and no command.
  - `REAL(env)` returns `pero_preflight::check_file(bytes, &env).report`.
- `NEW` is the state after `ensure_built_in(&STORE, &SYS, &PRUNE, TEXT, T1, PASS)` on a `ROOT` that holds nothing; case 14 holds that call.
- `APPS` is the folder `TMP/apps`, which the test creates. `BIN` is the folder `TMP/bin`, which the test creates with one file in it, `tell`, that holds the line `#!/bin/sh` and has the mode `0o755`.
- `ENV(vars, apps)` is a `pero_preflight::CheckEnvironment` that the test fills by hand: the space `SYS`; `vars` with the value `x` for each name; no pool; `secrets` equal to `Ok` of an empty set; `apps_roots` equal to `[apps]`; `path` equal to `/nonexistent-231`, at which nothing is; no default notification; no source root.
- `ENVN(failed, recovered, path)` is `ENV([PERO_EXE, PRUNE_DATA_ROOT], APPS)` with these two lists as `notify_failed` and `notify_recovered` and this `path`.
- `TELL` is the `Hook` with `run` equal to `tell failed`, the `timeout` 1 minute, no `workdir` and no secret. `CHAT` is the `Hook` with `run` equal to `tell chat`, the `timeout` 1 minute, no `workdir` and the one secret `CHAT_TOKEN`.
- `CFG(more)` is `Config::load(None, &Environment::new(pairs))`, where the pairs are `PERO_DAEMON_SPACES_ROOT`, `PERO_DAEMON_APPS_ROOT` and `PERO_DAEMON_DATA_ROOT` with three folders below the temporary folder of the test, and `more`. `MAIN(text, more)` is the same with `Some` of the path of a file `TMP/pero.toml` that holds `text`. `RULES` is `PERO_DAEMON_KEEP_LOGS` = `30d`, `PERO_DAEMON_KEEP_RUNS` = `90d` and `PERO_DAEMON_MAX_SIZE_MB` = `100`.
- `PREFIXED(pairs)` is the pairs with `pero_ops::STEP_VAR_PREFIX` in front of every key.
- In `EnsureError::Unreadable` and `EnsureError::NotAccepted` the member `source` is a box; a case that names a variant of the source looks at the error in the box.

Two texts of a main file. `VARS_TEXT`:

```toml
[vars]
BUCKET = "backups"
MY_PRUNE_X = "m"
PERO_EXE = "/bin/false"
PRUNES = "kept"
PRUNE_DATA_ROOT = "/"
PRUNE_EXTRA = "x"
PRUNE_KEEP_RUNS = "1d"
REGION = "eu"
```

The four values of `VARS_TEXT` that the system space takes (`backups`, `m`, `kept`, `eu`) hold no `/`, because case 60 hands them to `PruneSandbox`, which refuses a value with a `/` that is no path below its own folder (the block of that case says the rule). The two values with a `/` belong to the keys `PERO_EXE` and `PRUNE_DATA_ROOT`, which the system space does not take from the main file (V7), so they reach no call. A value with a `/` that is passed on unchanged is held in the test process, by case 51.

`NOTIFY_TEXT`:

```toml
[[notify.failed]]
run = "tell chat"
timeout = "1m"
secrets = ["CHAT_TOKEN"]

[[notify.failed]]
run = "tell mail"
timeout = "1m"

[[notify.recovered]]
run = "tell chat"
timeout = "1m"
secrets = ["CHAT_TOKEN", "CHAT_ROOM"]
```

The fixture of the cases 25 to 29, `FIX(program)`, follows `tests/acceptance/tests/engine_core_real/support.rs`, which is private to its target: the new target brings a copy of what it needs and changes no existing file.

- A `pero_acceptance::Sandbox` `S`, whose apps root exists (the fixture creates it if the sandbox does not), and a folder `ops` in its spaces root.
- `P`, the program of the case: a file that the test writes below the temporary folder of `S` and makes executable (mode `0o755`). It is a shell script, never the `pero` binary (T4).
- An empty main file next to the roots of `S`, and `C` = `Config::load` of that file with the three roots of `S`, `PERO_DAEMON_PATH` = `pero_acceptance::STEP_PATH` and `PERO_DAEMON_KEEP_RUNS` = `90d` in the environment.
- `VARS` = the `pairs` of `pero_ops::system_vars(&C, P)`. The space file `spaces.d/ops.toml` next to the main file holds `VARS` as its `[vars]`. Then `Spaces::load(&C)`.
- `CHECK` = `REAL(CheckEnvironment::of(&C, the space ops of these Spaces, Ok of an empty set, None))`: the real check against the environment that `pero-config` built.
- A `FileStore` over the data root of `S`, in which `ensure_built_in(&store, &OPS, &PRUNE, TEXT, t0(), CHECK)` answered `Created`.
- The engine as in `engine_core_real`: that store, those spaces, a secret provider without secrets, `pero_acceptance::launcher(&S)`, a `ManualClock` at `t0()`, and `EngineSettings::new(STEP_PATH, "testhost")`.
- The run: `RunStart::manual(OPS, PRUNE, a user, an interval, 7)`, started with `start_run` and awaited with `end()`, both inside `pero_acceptance::within`.

Two programs. `RECORD(code)`:

```sh
#!/bin/sh
printf '%s\n' "$#" "$@" > "$0.args"
env > "$0.env"
pwd -P > "$0.cwd"
exit <code>
```

`HOLD`, which ends by itself, also when the test fails:

```sh
#!/bin/sh
: > "$0.ready"
exec sleep 25
```

## Acceptance, in the test process

### The definition

| # | Start | Action | Expected | Statement |
| --- | --- | --- | --- | --- |
| 1 | Nothing | Compare `TEXT` with `EXPECTED`; look at its bytes; hash it; `WorkflowName::new(PRUNE_WORKFLOW_NAME)` | `TEXT == EXPECTED`. 566 bytes; every byte is ASCII; no carriage return; the last byte is a line feed and the byte before it is not. `ContentHash::of(TEXT.as_bytes())` written as text is `HASH`. `PRUNE_WORKFLOW_NAME` is `prune` and a `WorkflowName` | W1 |
| 2 | Nothing | `pero_workflow::check_bytes(TEXT.as_bytes())` | `hash` is `HASH`. `result` is `Ok` of a workflow that equals, member by member, the workflow of W2, with the `cron` `30 4 * * *` and the `timeout` of 3 hours: it is compared with a `Workflow` value that the test builds, so a member that W2 does not name must be absent or empty | W2 |
| 3 | `APPS` exists | `pero_preflight::check_file(TEXT.as_bytes(), &ENV([PERO_EXE, PRUNE_DATA_ROOT], APPS))` | `workflow` is `Some`. The report has the layers `file` and `environment`, no finding, and one command: the step `prune` with the working directory `APPS`. (Fails when the command names a program that layer 2 looks up: nothing is at the `path`) | W3 |
| 4 | `APPS` exists | The same with the five variables `PERO_EXE`, `PRUNE_DATA_ROOT`, `PRUNE_KEEP_LOGS`, `PRUNE_KEEP_RUNS`, `PRUNE_MAX_SIZE_MB` | No finding | W3 |
| 5 | `APPS` exists | `check_file` with (a) `ENV([PRUNE_DATA_ROOT], APPS)`, (b) `ENV([PERO_EXE], APPS)`, (c) `ENV([], APPS)` | (a) exactly one finding: layer `environment`, no step, and the message holds `PERO_EXE`. (b) the same with `PRUNE_DATA_ROOT`. (c) exactly two findings, one for each name | W4 |
| 6 | Nothing is at `TMP/none` | `check_file` with `ENV([PERO_EXE, PRUNE_DATA_ROOT], TMP/none)` | Exactly one finding: layer `environment`, for the step `prune` | W5 |
| 54 | `APPS` and `BIN` exist | `check_file(TEXT.as_bytes(), &ENVN([TELL], [TELL], BIN))` | The layers `file` and `environment`, no finding, and exactly three commands, in this order: the step `prune`; `StepKey::Entry` with the list `NotifyFailed` and the index 0; `StepKey::Entry` with the list `NotifyRecovered` and the index 0. Each has the working directory `APPS`. (Fails when the definition gets a `notify` block that replaces the list) | W10 |
| 55 | `APPS` and `BIN` exist | `check_file` with (a) `ENVN([TELL, CHAT], [], BIN)`, (b) `ENVN([TELL], [], /nonexistent-231)` | (a) exactly one finding: layer `environment`, for the entry 1 of the list `NotifyFailed`, with the message `the secret CHAT_TOKEN is not defined in the space system`. (b) exactly one finding: layer `environment`, for the entry 0 of the list `NotifyFailed`. (This is the case of design review 1, F2: a default notification that names a secret is a finding of the definition in a space without that secret, which is why the system space does not take it; case 58 holds the same through the write) | W11, D18 |

### What the daemon gives the system space

| # | Start | Action | Expected | Statement |
| --- | --- | --- | --- | --- |
| 7 | Nothing | Look at `PERO_EXE_VAR` | It is `PERO_EXE`; `VarName::new` accepts it; it does not begin with `PRUNE_` | V1 |
| 8 | `C` = `CFG()` with no rule | `system_vars(&C, "/opt/pero/bin/pero")` | `Ok`. `pairs` are exactly two, in this order: (`PERO_EXE`, `/opt/pero/bin/pero`), (`PRUNE_DATA_ROOT`, the data root of `C`). `reserved` is empty | V2, V7 |
| 9 | `C` = `CFG(RULES)` | The same call | `Ok`. `pairs` are exactly five, in this order: `PERO_EXE`; `PRUNE_DATA_ROOT`; (`PRUNE_KEEP_LOGS`, `30d`); (`PRUNE_KEEP_RUNS`, `90d`); (`PRUNE_MAX_SIZE_MB`, `100`). The pairs after the first equal `pero_ops::step_vars(&C)`, key for key and value for value. `reserved` is empty | V2 |
| 10 | `C` = `CFG()` | `system_vars(&C, e)` for (a) the empty text, (b) `/a`, a line feed, `b`, (c) `/a` and the character U+007F, (d) `pero`, (e) `./pero`, (f) `a`, a tab, `b` | (a) `Err(Empty)`, whose message is `the path of the executable is empty`. (b) `Err(ControlCharacter)` with the text as `value`; its message is `the path of the executable "/a\nb" holds a control character`, the line feed written as the two characters `\n`. (c) `ControlCharacter`. (d) `Err(NotAbsolute)` with `pero`; its message is `the path of the executable "pero" is not absolute`. (e) `NotAbsolute`. (f) `ControlCharacter`, not `NotAbsolute`: the order of V3 | V3 |
| 11 | `C` = `CFG()`; nothing is at `TMP/no/such` | `system_vars(&C, e)` for (a) `/opt/a b/$x/../pe'ro*`, (b) the text of `TMP/no/such` | `Ok` both times, and the value of the first pair is `e`, unchanged | V3 |
| 12 | `C` = `MAIN(VARS_TEXT, RULES)` | `system_vars(&C, "/opt/pero")`; look at every pair | `VarName::new` accepts every key; no key comes twice; no value holds a character for which `char::is_control` is true | V2, V4 |
| 13 | (a) `C` = `CFG()`, (b) `C` = `CFG(RULES)`, (c) `C` = `MAIN(VARS_TEXT)` with no rule, (d) `C` = `MAIN(VARS_TEXT, RULES)` | `PruneSettings::from_step(PREFIXED(pairs))` with the `pairs` of `system_vars(&C, "/opt/a b/pero")` | `Ok` of a value that equals `PruneSettings::from_config(&C)`. In (c) that value has no rule: the `PRUNE_KEEP_RUNS` of the main file did not become one. (Fails when the key of the executable begins with `PRUNE_`, and when a key of the main file with that prefix is passed on: the strict reading of 230 refuses an unknown name with it and reads a known one) | V5 |
| 51 | `C` = `MAIN(text)` where `text` is `[vars]` with `REGION = "eu"` and `BUCKET = "s3://b"`, in this order | `system_vars(&C, "/opt/pero")` | `pairs` are exactly four, in this order: `PERO_EXE`; `PRUNE_DATA_ROOT`; (`BUCKET`, `s3://b`); (`REGION`, `eu`). `reserved` is empty | V2, V7 |
| 52 | `C` = `MAIN(VARS_TEXT)` with no rule | `system_vars(&C, "/opt/pero")` | `pairs` are exactly six, in this order: (`PERO_EXE`, `/opt/pero`); (`PRUNE_DATA_ROOT`, the data root of `C`); (`BUCKET`, `backups`); (`MY_PRUNE_X`, `m`); (`PRUNES`, `kept`); (`REGION`, `eu`). `reserved` is exactly `PERO_EXE`, `PRUNE_DATA_ROOT`, `PRUNE_EXTRA`, `PRUNE_KEEP_RUNS`, in this order. (Fails when the value `/bin/false` or `/` of the main file wins, and when `PRUNE_KEEP_RUNS` or `PRUNE_EXTRA` is a pair) | V2, V7, D12 |
| 53 | (a) no command; (b) the list `TELL`, `CHAT`, `TELL` with the `workdir` `tools`, `CHAT` with a second secret `CHAT_ROOM`; (c) the list `CHAT`, `CHAT`; (d) `C` = `MAIN(NOTIFY_TEXT)` | `system_notify` of the list; in (d) of `C.notify_failed()` and of `C.notify_recovered()` | (a) both members are empty. (b) `commands` are the entries 0 and 2, each equal to the entry; `with_secrets` is `[1, 3]`. (c) `commands` is empty; `with_secrets` is `[0, 1]`. (d) for `failed`: one command, whose `run` is `tell mail`, and `with_secrets` equal to `[0]`; for `recovered`: no command, and `with_secrets` equal to `[0]` | N1, N2 |

### The built-in definition in the store

| # | Start | Action | Expected | Statement |
| --- | --- | --- | --- | --- |
| 14 | `ROOT` holds nothing | `ensure_built_in(&STORE, &SYS, &PRUNE, TEXT, T1, PASS)` | `Ok(Created { accepted, damaged: None })`. `PASS` was called once. `accepted` has the version 1, the hash `HASH`, `accepted_at` `T1`, `accepted_by` `Actor::Daemon`, `through` `BuiltIn`, and no `source_root` and no `source_file`. `DIR/accepted.json`, read as JSON, is an object with exactly the members `format`, `space` (`system`), `workflow` (`prune`), `version` (1), `hash`, `accepted_at`, `accepted_by` (`{"kind": "daemon"}`) and `through` (`built_in`). `STORE.accepted_workflow(&SYS, &PRUNE)` is `Some` with that record and `yaml == TEXT`. `STORE.audit_trail` has exactly one record: at `T1`, by the daemon, `WorkflowAccepted` with the version 1, `HASH` and `BuiltIn`. Every name of `TREE` lies at or below `ROOT/workflows` | E1, E2, E3, E11 |
| 15 | `NEW` | `ensure_built_in(&STORE, &SYS, &PRUNE, TEXT, T2, NEVER)` | `Ok(Kept { accepted, what: Current })`, with `accepted` equal to the record of `NEW`, so its `accepted_at` is `T1`. Nothing is written | E4, E13, D4 |
| 16 | `NEW` | `ensure_built_in` with `TEXT` followed by the line `# a later definition`, at `T2`, with `NEVER` | `Ok(Kept { what: EarlierBuiltIn, .. })` with the record of `NEW`. Nothing is written, and `accepted_workflow` still returns `TEXT` | E4, E13, D5 |
| 17 | `NEW`; then `STORE.accept_workflow` with the base version 1 of `TEXT` in which `30 4` is replaced by `0 5`, at `T2`, by a user, through `Apply`, with a source root | `ensure_built_in(&STORE, &SYS, &PRUNE, TEXT, T2, NEVER)` | `Ok(Kept { accepted, what: Changed })`, and `accepted` has the version 2 and `through` `Apply`. Nothing is written, and `accepted_workflow` returns the changed text | E4, E13, D5 |
| 18 | `ROOT` holds nothing; `STORE.accept_workflow` of `TEXT` for `SYS` and `PRUNE`, by a user, through `Apply` | `ensure_built_in(&STORE, &SYS, &PRUNE, TEXT, T2, NEVER)` | `Ok(Kept { what: Current, .. })`: the hash decides before `through`. Nothing is written | E4 |
| 19 | `NEW`, then one change of a file, a new `NEW` for each: (a) `DIR/accepted.json` is empty; (b) it is the one byte `{`; (c) its member `format` is 2; (d) its member `workflow` is `other`; (e) `DIR/v1.yaml` is renamed to `DIR/gone`; (f) `DIR/v1.yaml` holds `format: 1` and a line feed; (g) `DIR/v1.yaml` holds the two bytes `FF FE` | `ensure_built_in(&STORE, &SYS, &PRUNE, TEXT, T2, NEVER)` | Each time `Err(Unreadable { space, workflow, source })` with the two names, and nothing is written. `source` holds: (a), (b), (c) `ReadWorkflowError::Document`; (d) `Misplaced`; (e) `CopyMissing`; (f), (g) `CopyHash` | E5, E13, D6 |
| 20 | `ROOT` holds the plain file `ROOT/workflows` | `ensure_built_in(&STORE, &SYS, &PRUNE, TEXT, T1, NEVER)` | `Err(Unreadable)` whose source holds `ReadWorkflowError::Storage`. Nothing is written | E5, E13 |
| 21 | `NEW`; `STORE.remove_workflow(&SYS, &PRUNE, T2, &Actor::Daemon)`; then the member `format` of `DIR/removed.json` is set to 2 | `ensure_built_in(&STORE, &SYS, &PRUNE, TEXT, T2, PASS)` | `Err(NotAccepted { space, workflow, source })` with the two names and a source that holds `ChangeWorkflowError::Document`. `PASS` was called once in this call. Nothing is written, and `accepted_workflow` is `None` | E6, E11 |
| 22 | `ROOT` holds the folder `DIR` and in it the plain file `audit` | `ensure_built_in(&STORE, &SYS, &PRUNE, TEXT, T1, PASS)` | `Err(NotAccepted)` with a source that holds `ChangeWorkflowError::Storage`. Nothing is written | E6 |
| 23 | `NEW`; `STORE.remove_workflow` at `T2` | `ensure_built_in(&STORE, &SYS, &PRUNE, TEXT, T2, PASS)`, then once more with `NEVER` | First `Ok(Created { accepted, damaged: None })` with the version 2, `accepted_at` `T2` and `through` `BuiltIn`, and `PASS` was called once in this call: a workflow that was removed is checked again. `accepted_workflow` returns `TEXT`. Then `Kept` with `Current`, and nothing is written by the second call | E7, E11, D4 |
| 24 | `NEW`. `STORE.write_paused_state` with `paused: true` and `STORE.write_last_interval` for `SYS` and `PRUNE`; a workflow `other` accepted in `SYS` and a workflow `prune` accepted in `OPS`, each with a text of its own. Then (a) nothing more; (b) `STORE.remove_workflow` of `SYS` and `PRUNE`, and `DIR/removed.json` replaced by the one byte `{` | `ensure_built_in(&STORE, &SYS, &PRUNE, TEXT, T2, check)` with (a) `NEVER`, (b) `PASS` | (a) `Kept` with `Current`. (b) `Ok(Created { damaged, .. })` with `damaged` equal to `Some` of the path of `DIR/removed.json`. In both: `paused_state` and `last_interval` return what was written, and every entry of `TREE` that is not at or below `DIR` has its bytes of before the call | E7, E8 |
| 56 | `ROOT` holds nothing. `F` is a finding of the layer `environment`, for no step, with the message `the space system has no variable PERO_EXE` | `ensure_built_in(&STORE, &SYS, &PRUNE, TEXT, T1, check)` where `check` is `REPORT([file, environment], [F])` and keeps the bytes that it was given | `Err(Refused { space, workflow, report })` with the two names and a `report` equal to the one that `check` returned. `check` was called once, with the bytes of `TEXT`. `TREE` has no entry: not a file and not a folder is below `ROOT`. `STORE.accepted_workflow(&SYS, &PRUNE)` is `None`. The message of the error is `the built-in definition of the workflow prune of the space system did not pass the preflight check and was not written` | E11, E12, D8 |
| 57 | A `ROOT` that holds nothing, a new one for each | `ensure_built_in(&STORE, &SYS, &PRUNE, TEXT, T1, REPORT(layers, []))` for the layers (a) none, (b) `file`, (c) `environment`, (d) `file` and `probe`, (e) `file`, `environment` and `probe`, (f) `environment` and `file`, in this order | (a) to (d) `Err(Refused)` with that report, and `TREE` has no entry. (e) and (f) `Ok(Created)` with the version 1. (Fails in (b) when the function takes a check of layer 1 alone as passed) | E11, E12, D19 |
| 58 | `APPS` and `BIN` exist; nothing is at `TMP/none`. A `ROOT` that holds nothing, a new one for each of (a), (b), (c) | `ensure_built_in(&STORE, &SYS, &PRUNE, TEXT, T1, REAL(env))` with (a) `ENV([PERO_EXE, PRUNE_DATA_ROOT], TMP/none)`; then the test creates the folder `TMP/none` and calls again, at `T2`. (b) `ENV([], APPS)`. (c) `ENVN([TELL, CHAT], [], BIN)`; then once more with `ENVN(commands, [], BIN)`, where `commands` are those of `system_notify(&[TELL, CHAT])` | (a) `Err(Refused)`, whose report has the layers `file` and `environment` and exactly one finding, for the step `prune`; `TREE` has no entry. The second call is `Ok(Created)` with the version 1 and `accepted_at` `T2`: the next start tries again. (b) `Err(Refused)` with exactly two findings, each for no step; `TREE` has no entry. (c) `Err(Refused)` with exactly one finding, whose message is `the secret CHAT_TOKEN is not defined in the space system`; `TREE` has no entry. The second call is `Ok(Created)` with the version 1 | E11, E12, D4, D8, D13, D18 |
| 59 | `APPS` exists; `ROOT` holds nothing. `NOT` is the text `not a workflow` and a line feed | (a) `ensure_built_in(&STORE, &OPS, &PRUNE, NOT, T1, REAL(ENV([PERO_EXE, PRUNE_DATA_ROOT], APPS)))`. (b) then `ensure_built_in(&STORE, &OPS, &PRUNE, NOT, T1, PASS)` | (a) `Err(Refused)`, whose report has the one layer `file` and at least one finding, each of the layer `file`; `TREE` has no entry. (b) `Ok(Created)` with the version 1, and `STORE.accepted_workflow(&OPS, &PRUNE)` returns `NOT` byte for byte: the function itself does not read the text. Nothing is at `ROOT/workflows/system` | E9, E12, D16 |

Case 24 also holds D16: the function works for the names it is given, and a workflow of the same name in another space is another workflow.

## Acceptance with a real process: the wrapper

No case of this block starts the cleanup: the program of the step is a script of the test (T4).

| # | Start | Action | Expected | Statement |
| --- | --- | --- | --- | --- |
| 25 | `FIX(RECORD(0))` | Start the run and await its end | The end is `Ok(RunStatus::Success)`. `P.args` holds the three lines `2`, `prune`, `--step`. In `P.env`: `PERO_VAR_PERO_EXE` is `P`; `PERO_VAR_PRUNE_DATA_ROOT` is the data root of `S`; `PERO_VAR_PRUNE_KEEP_RUNS` is `90d`; the names that begin with `PERO_VAR_` are exactly these three; no line begins with `HOME=`, `PERO_CONFIG=`, `PERO_TEST_CLOCK=` or `PERO_DAEMON_`. `P.cwd` names the apps root of `S` (both paths made canonical). (The fixture also holds W3 for a space that `pero-config` built: `CHECK` passed) | W6, W7, W8, W3 |
| 26 | `FIX(RECORD(0))` where `P` lies in a folder of the test named `a b$c` | Start the run and await its end | `Ok(RunStatus::Success)`, and `P.args` holds `2`, `prune`, `--step`. (Fails when the command does not quote the variable) | W6 |
| 27 | `FIX(RECORD(1))` | Start the run and await its end | `Ok(RunStatus::Failed)`. The state of the step `prune` is `Failed` with exactly one attempt, whose exit code is 1. `P.args` holds `2`, `prune`, `--step` | W8, D14 |
| 28 | `FIX(RECORD(0))` with a space file of `ops` that has no `[vars]`. In the fixture the call with `CHECK` is looked at first, and then the definition is written with `PASS` | Start the run and await its end | The call with `CHECK` is `Err(Refused)` with exactly two findings, which name `PERO_EXE` and `PRUNE_DATA_ROOT`, and `accepted_workflow` of the store is `None` afterwards. After the call with `PASS`: `Ok(RunStatus::Failed)`. The step `prune` has exactly one attempt, with an exit code that is not 0. Nothing is at `P.args`: the program was not started | W8, W4, D8, D15 |
| 29 | `FIX(HOLD)` | Start the run; await the end in a task; poll for `P.ready`. Then look at `active_runs()` of the store. Then set the clock file of `S` to `t0()` + 3 hours and, while the run has not ended, advance it by `pero_wrapper::GROUP_POLL` at every poll, as case 72 of 200 does; the `ManualClock` of the engine is not moved. Then look at `active_runs()` again | Before the clock moves, `active_runs()` holds the run. The end is `Ok(RunStatus::Failed)`; the step has one attempt with the reason `FailureReason::Timeout`, and the result of the attempt ended at or after `t0()` + 3 hours. Afterwards `active_runs()` is empty. (Fails, by the watchdog, when the definition has a longer limit or none. A shorter limit is not seen here: the cases 1 and 2 hold the 3 hours exactly) | W9, T6 |

## Acceptance with a real process: `pero prune --step`

The command is started only through `pero_acceptance::PruneSandbox` (T2). `S` is `PruneSandbox::new()` with its clock set to `2027-03-20T03:00:00.000Z`; the test creates the data root of `S` as an empty folder. `C` is `Config::load` with the three roots of `S` and what the case names. `VARS` are the `pairs` of `system_vars(&C, E)`, where `E` is the text of `S.below("bin/pero")`, at which nothing is.

Every value that a case hands to `PruneCall::env` is a plain word or a path of the sandbox. A plain word is a text without `/` that is not `.` and not `..`; a path of the sandbox is a path below the temporary folder of `S`. The sandbox refuses a call with any other value by a panic, before it starts anything (233, the check `text` of `PruneSandbox`; the frozen case 37 of `ops_wire_prune` holds that refusal). The values of these three cases:

- `E` and the data root of `S` are paths of the sandbox. `Config::load` keeps the text of a root as it is given, so the value of `PRUNE_DATA_ROOT` is the text of `S.data_root()`.
- `30d`, `90d` and `100`, the rules of case 30, and `backups`, `m`, `kept` and `eu`, the values of the main file in case 60, are plain words.
- The names are `PERO_VAR_` in front of the keys `PERO_EXE`, `PRUNE_DATA_ROOT`, `PRUNE_KEEP_LOGS`, `PRUNE_KEEP_RUNS`, `PRUNE_MAX_SIZE_MB`, `BUCKET`, `MY_PRUNE_X`, `PRUNES` and `REGION`: upper-case letters, digits and `_`, as the check `name` asks, and none of them is `HOME`, `PERO_CONFIG`, `PERO_TEST_CLOCK` or a `PERO_DAEMON_` name.

A call of these cases has nothing in front of the word `prune` and the one argument `--step` behind it, names no configuration file and sets no `HOME`: it is made with `.without_home()`, as the step of a workflow has none. The test writes nothing below the temporary folder of `S` but the empty data root.

The main file of case 60 is not written with `PruneSandbox::write_config`, which refuses a line that holds a `/`, and `VARS_TEXT` has two. The test writes it with `std::fs::write` into a `tempfile::TempDir` of its own, which is not the folder of `S`, and gives its path to `Config::load` alone. No call names the file, so no check of the sandbox looks at it.

An implementation that let the `/bin/false` or the `/` of the main file win fails case 60 without harm: the sandbox refuses the value before it starts the command.

| # | Start | Action | Expected | Statement |
| --- | --- | --- | --- | --- |
| 30 | `C` with `RULES` and no main file | `S.call().behind(&["--step"])`, with `.env(name, value)` for every pair of `PREFIXED(VARS)` and `.without_home()`; `.run().unchanged()` | The exit code is 0 and standard error is empty. The first two lines of standard output are `cleanup of <data root of S> at 2027-03-20T03:00:00.000Z` and `rules: keep_logs=30d keep_runs=90d max_size_bytes=104857600`. `S.started()` is 1 | V6 |
| 31 | `C` with no rule and no main file | The same | The exit code is 0, standard error is empty, and the second line is `rules: keep_logs=none keep_runs=none max_size_bytes=none`. (Both cases fail when a key of `system_vars` is not the name that the command reads, and when the variable of the executable trips the strict reading) | V6 |
| 60 | `C` with no rule and a main file that holds `VARS_TEXT`, written as said above the table | The same | The exit code is 0, standard error is empty, the first line names the data root of `S`, and the second line is `rules: keep_logs=none keep_runs=none max_size_bytes=none`. Among the variables that the test set are `PERO_VAR_REGION` and `PERO_VAR_MY_PRUNE_X`, and none is named `PERO_VAR_PRUNE_KEEP_RUNS` or `PERO_VAR_PRUNE_EXTRA`. (Fails, with a rule of one day or with a refusal, when a `PRUNE_` key of the main file reaches the step) | V6, V7, D12 |

## Unit cases

Written by the developer in `crates/pero-ops/src/system.rs` or below `crates/pero-ops/src/system/`. `FAKE` is a `WorkflowStore` of the test that answers `accepted_workflow` and `accept_workflow` from values it was given, writes every call with its arguments into a list, and fails the test in every other method. The check of a unit case writes its call into the same list, so the list shows the order.

| # | Start | Action | Expected | Statement |
| --- | --- | --- | --- | --- |
| 32 | Nothing | Look at `PRUNE_WORKFLOW_YAML` | 566 bytes, and its hash is the one of section 4 | W1 |
| 33 | A `Config` with and without rules | `system_vars` for the texts of the cases 8 to 11 | The answers of those cases | V2, V3 |
| 34 | `FAKE` answers `Ok(None)` to the read and `Ok` of an `Acceptance` with `damaged: Some("p")` to the accept; the check returns a report that passes | `ensure_built_in(&FAKE, &SYS, &PRUNE, "any text", T1, check)` | `Ok(Created)` with the record and `Some("p")` of that `Acceptance`. The list holds exactly three calls, in this order: the read with the two names; the check with the bytes of `any text`; the accept with the base version `None` and a `NewVersion` equal to the one of E2. (Also holds E9: the text is no workflow, and it is passed on as it is) | E1, E2, E9, E11 |
| 35 | `FAKE` answers the read with `Ok(Some(copy))`, for three copies: the hash of the text; another hash with `through` `BuiltIn`; another hash with `through` `Reload` | `ensure_built_in` with a check that fails the test when it is called | `Kept` with `Current`, `EarlierBuiltIn`, `Changed`, each with the record of the copy. The list holds one call, the read | E4, E13 |
| 36 | `FAKE` answers the read with `Err(ReadWorkflowError::CopyNotText { .. })` | `ensure_built_in` with a check that fails the test when it is called | `Err(Unreadable)` with that error, in a box, as the source; `std::error::Error::source` of the answer is that error. The list holds one call. The message is `the workflow prune of the space system cannot be read, and the built-in definition was not written over it` | E5, E13 |
| 37 | `FAKE` answers the read with `Ok(None)` and the accept with `Err(ChangeWorkflowError::VersionOverflow { .. })`; the check returns a report that passes | `ensure_built_in` | `Err(NotAccepted)` with that error, in a box, as the source. The list holds three calls. The message is `the built-in definition of the workflow prune of the space system was not accepted` | E6 |
| 38 | A `FileStore` over a temporary folder | The calls of the cases 14, 15 and 23, in one test | Their answers | E2 to E4, E7 |
| 61 | `FAKE` answers the read with `Ok(None)`. The check returns (a) a report with the two layers and one finding, (b) a report with the layer `file` alone and no finding | `ensure_built_in` | `Err(Refused)` with that report, both times. The list holds exactly two calls, in this order: the read, the check. The message is `the built-in definition of the workflow prune of the space system did not pass the preflight check and was not written` | E11, E12 |
| 62 | The configurations and the lists of the cases 51, 52 and 53 | `system_vars` and `system_notify` | The answers of those cases | V2, V7, N1, N2 |

## Reading cases

| # | What is read | Expected | Statement |
| --- | --- | --- | --- |
| 39 | `crates/pero-ops/src/lib.rs` | Every name of section 5 is exported from the crate root; there is no `pub mod` | C1 |
| 40 | `crates/pero-ops/src/system.rs` and the files below `crates/pero-ops/src/system/`, outside their tests | No `std::fs`, no `std::process`, no `cfg(target_os)`, no `unsafe`, no clock, no `log::`, no `println!`, `eprintln!` or `dbg!`; nothing of `pero_preflight` and nothing of `pero_workflow`; the only calls of the store are `accepted_workflow` and `accept_workflow`, and the check is called at one place, after the read and before the accept | C2, E9, E11 |
| 41 | `git diff main -- crates Cargo.toml Cargo.lock` | The only changed files are `crates/pero-ops/src/lib.rs`, `crates/pero-ops/src/system.rs` and files below `crates/pero-ops/src/system/`. `crates/pero-ops/Cargo.toml` is unchanged | C3; specification, section 9 |
| 42 | The crate documentation in `crates/pero-ops/src/lib.rs` | It has the section “The system space” with the points of C4, and the sentence on what the crate creates names the built-in definition | C4 |
| 43 | The files of `tests/acceptance/tests/ops_system_space/` | No `Command`; the program of the cases 25 to 29 is a script that the test writes; no workflow text and no call but the cases 30, 31 and 60 hands `prune` to the `pero` binary, and those three go through `PruneSandbox`; no path outside a temporary folder of the test | T1, T2, T4 |
| 44 | `git diff main --stat -- tests/acceptance` | Only files below `tests/acceptance/tests/ops_system_space/` are added; no existing file is changed | Specification, section 9 |

## Command cases

| # | Command | Expected | Statement |
| --- | --- | --- | --- |
| 45 | `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone, before the first whole check on a tree | Passes | T7 |
| 46 | `cmp crates/pero-ops/src/system/prune.yaml tasks/231-ops-system-space/prune.yaml` | No output, exit code 0 | W1 |
| 47 | `cargo test -p pero-ops` | Passes, with the unit cases 32 to 38, 61 and 62 | Section 6 |
| 48 | `cargo test -p pero-acceptance --test ops_system_space` | Passes, with the cases 1 to 31 and 51 to 60 | Section 6 |
| 49 | `git grep -n -e pero_exe -e get_program -e get_envs -e current_exe -- tests/acceptance/tests/ops_system_space` | No output. The search tells upper case from lower case: `PERO_EXE` and `PERO_EXE_VAR` pass, a function or a local named with the lower-case text does not | T3 |
| 50 | `scripts/check.sh`, after case 45; and `ls -d ~/.pero` before and after | The check passes. The folder does not exist, before and after | T7 |

## Statements and their cases

| Statement | Cases |
| --- | --- |
| W1 | 1, 32, 46 |
| W2 | 2 |
| W3 | 3, 4, 25 |
| W4 | 5, 28 |
| W5 | 6, 58 |
| W6 | 25, 26 |
| W7 | 25 |
| W8 | 25, 27, 28 |
| W9 | 29 |
| W10 | 54 |
| W11 | 55, 58 |
| V1 | 7 |
| V2 | 8, 9, 12, 51, 52, 33, 62 |
| V3 | 10, 11, 33 |
| V4 | 12 |
| V5 | 13 |
| V6 | 30, 31, 60 |
| V7 | 8, 51, 52, 60, 62 |
| N1, N2 | 53, 62 |
| E1 | 14, 34 |
| E2 | 14, 34, 38 |
| E3 | 14 |
| E4 | 15 to 18, 35 |
| E5 | 19, 20, 36 |
| E6 | 21, 22, 37 |
| E7 | 23, 24 |
| E8 | 24 |
| E9 | 59, 34, 40 |
| E10 | No case: it is a condition on the caller, 300 (specification, section 7) |
| E11 | 14, 21, 23, 56, 57, 58, 34, 61, 40 |
| E12 | 56 to 59, 61 |
| E13 | 15 to 17, 19, 20, 35, 36 |
| C1 to C4 | 39 to 42 |
| T1 to T7 | 29, 43 to 45, 49, 50 |

Sections 7 and 8 of the specification are requirements on 300 and on `142-config-system-space`; their cases belong to those tasks, and section 7 lists the ones that only a daemon can hold.
