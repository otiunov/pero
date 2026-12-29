# 154-api-stub: test cases

Design iteration 1. The statement numbers refer to `spec.md`, section 6, and T1 to T5 to its section 8; “5.2” to “5.5” are sections of it. “016, `Ex18`” is an example of the specification of 016.

Kinds:

- **A**: acceptance test, written in `tests/acceptance/tests/api_stub/` from the specification, before development. The folder is one new test target, `api_stub`, with a `main.rs` that lists its modules; Cargo finds it by its folder, and no manifest changes. Cases 1 to 55 call the stub in the test process. Cases 56 to 59 serve it on a socket through `Served`.
- **U**: unit test next to the code, written by the developer, in `crates/pero-api/src/tests/`.
- **C**: a check by reading the local diff between main and the task branch, or by a command that changes no tracked file. The code reviewer and the integration tester make it.
- **I**: what the integration tester runs in the task worktree.

Counts: 59 A, 6 U, 8 C, 1 I.

## Where the acceptance tests run, and why

Cases 1 to 55 call the stub in the test process: `Commands::new(stub.clone()).dispatch(info, &Caller::Local { uid }, body)`, with `info` from `route`. Cases 56 to 59 go through the real server: `Served` of the harness (`tests/acceptance/src/served.rs`) serves `Commands::new(stub)` on a socket, and the test sends HTTP with `http_request`. The reasons:

- The callers. A level is tested with several callers, and over a socket every connection is a connection of the user that runs the test. A call in the process takes any user id.
- The transport is frozen already. `api_server` holds the socket, the request and the answer of the server; repeating them here would test 150 twice.
- The bytes are the same. `dispatch` takes the body of a request and returns the status and the body of the answer, which is what the server sends. So a case states a request and an answer as JSON, as a client sees them.
- The four cases on the socket show what a call in the process cannot: that the stub crosses to the server thread, that a test reads the state back on its own thread while the server runs, and that the caller is the peer of the connection.

No frozen file of another task changes. `tests/acceptance/tests/api_server/` and the harness in `tests/acceptance/src/` stay as they are, and the harness needs no new helper: `Served`, `Sandbox`, `http_request` and `t0` are enough. `tests/acceptance/Cargo.toml` does not change (`spec.md`, section 9).

## Safety and waiting

- No test of this target starts a process: `pero` is never started, and no test sends a signal.
- No test uses the network. The only socket is the Unix socket of a `Sandbox`, in its temporary folder, in cases 56 to 59.
- No test sleeps and none measures time. Time is a `ManualClock` that the test owns. Cases 1 to 55 wait for nothing: every call is complete when it returns (G5). Cases 56 to 59 wait only inside `Served::start`, `Served::stop` and `http_request`, which have the watchdog of the harness.
- No test depends on the user that runs it. Cases 1 to 55 name their callers by user ids of the seed. Cases 56 to 59 seed the user id of the test itself, whatever it is, the user id 0 included.
- No test writes a file. A `Sandbox` is made in cases 56 to 59 only for its temporary folder and the path of its socket.

## Conventions

- `T(n)` is `t0()` of the harness, `2026-12-25T03:00:00.000Z`, plus `n` seconds. So `T(100)` is `2026-12-25T03:01:40.000Z`.
- A name such as `team` stands for the value of its base type: `SpaceName::new("team")`, `WorkflowName::new("tidy")`, `VarName::new("BUCKET")`, `SecretName::new("S3_KEY")`, `PoolName::new("db")`. `load(a, b, c)` is `StepLoad { limit: a, running: b, waiting: c }`.
- `start(seed)` makes `clock = ManualClock::new(T(0))` and `stub = Stub::new(seed, Arc::new(clock.clone()))`, which must be `Ok`.
- `call(uid, name, body)` is `Commands::new(stub.clone()).dispatch(route("POST", &command_path(name)).unwrap(), &Caller::Local { uid }, body).await`: a status and a body. A body is written as the JSON text that is sent; “no body” is zero bytes.
- “→ 200 `J`” means: the status is 200, and the body, read as JSON, equals the value of the text `J`. “Exactly” means that the bytes of the body are the bytes of `J`.
- `err(code, message)` is `encode_error(&ApiError::new(code, message))`: a status and a body. “→ `err(…)`” means that the status and the bytes of the body are that pair.
- `no_user(uid)` is `err(Unauthenticated, "no user has the user id <uid>")`. `no_space(s)` is `err(NotFound, "no space <s> is visible to the caller")`. `low(command, s, level)` is `err(Forbidden, "<command> needs the level member in the space <s>, and the caller has the level <level>")`. `no_workflow(w, s)` is `err(NotFound, "the workflow <w> has no accepted version in the space <s>")`.
- `X / sched`, for a summary `X` of the values below, is `X` with its member `schedule` replaced by the JSON `sched`.
- **The state.** “Unchanged” means `stub.snapshot() == seed`, with the seed that the stub was started from. Every case of kind A ends with this assertion unless it says what changed.
- The users, by user id: 1001 `alice`, 1002 `bob`, 1003 `carol`, 1004 `dave`, 1005 `erin`, 1006 `frank`. 1999 and 0 are user ids that no seed has. A case names a caller by its name.

## Seeds

Every seed is built through the functions of 5.2, never as a literal. `AW` and the other records are read from the texts of “Values” with `serde_json::from_str`.

`EMPTY` is `Seed::new()`.

`BASE`:

```text
Seed::new()
  .version("0.1.0") .steps(load(8, 3, 2))
  .user(1001, "alice") .user(1002, "bob") .user(1003, "carol") .user(1004, "dave") .user(1005, "erin")
  .administrator("carol")
  .space(team, Folder) .timezone(team, "Europe/Warsaw")
  .grant(team, "alice", Member) .grant(team, "bob", Reader)
  .var(team, PORTAL_API_URL, "https://portal.example/api") .var(team, BUCKET, "exports")
  .secret(team, PORTAL_TOKEN) .secret(team, S3_KEY)
  .pool(team, browsers, load(2, 2, 1)) .pool(team, db, load(4, 0, 0))
  .space(sandbox, Api) .parent(sandbox, team) .schedules_on(sandbox, false)
  .grant(sandbox, "bob", Member) .grant(sandbox, "erin", Reader)
  .var(sandbox, BUCKET, "scratch") .var(sandbox, NOTE, "")
  .secret(sandbox, REPORT_KEY)
  .space(archive, Folder) .grant(archive, "bob", Member)
  .space(system, Api)
  .workflow(AW, YML) .paused(PP)
  .workflow(AA, YM2)
  .workflow(AS, YM3)
```

The levels in `BASE`, which the cases use:

| | `team` | `sandbox` | `archive` | `system` |
| --- | --- | --- | --- | --- |
| `alice` | member | none | none | none |
| `bob` | reader | member | member | none |
| `carol` | administrator | administrator | administrator | administrator |
| `dave` | none | none | none | none |
| `erin` | none | reader | none | none |

`MORE` is `BASE.workflow(AT, YM4).workflow(AAT, YM2)`: two more workflows in `team`, one of them with the name of the workflow of `sandbox`.

`INHERIT`:

```text
Seed::new()
  .version("2.0.0-rc.1")
  .user(1003, "carol") .administrator("carol") .user(1006, "frank")
  .daemon_var(REGION, "eu") .daemon_var(BUCKET, "default")
  .daemon_pool(db, load(4, 1, 0)) .daemon_pool(gpu, load(1, 0, 2))
  .space(prod, Folder) .timezone(prod, "Europe/Warsaw") .schedules_on(prod, false)
  .var(prod, BUCKET, "prod-bucket") .secret(prod, DB_PASSWORD)
  .pool(prod, db, load(2, 2, 3)) .pool(prod, browsers, load(3, 1, 0))
  .space(dev, Api) .parent(dev, prod)
  .var(dev, REGION, "us") .secret(dev, DEV_TOKEN) .pool(dev, browsers, load(1, 0, 0))
  .grant(dev, "frank", Reader)
  .space(lab, Api) .parent(lab, prod) .timezone(lab, "America/New_York")
  .space(other, Folder)
```

`PLAIN` is `Seed::new().user(1003, "carol").administrator("carol").space(plain, Api)`.

## Values

Every text below was written by the prototype of this design (`notes.md`). The texts of 016 that they repeat are named.

`YML`, a workflow file of 593 bytes with the hash `sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f`, as the JSON string that holds it:

```json
"format: 1\nname: portal-export\ndescription: Daily data export from the portal\nvars: [PORTAL_API_URL]\nparams:\n  full_refresh:\n    type: bool\n    default: false\n    description: Reload all data\n  region:\n    type: choice\n    choices: [eu, us]\n    default: eu\nschedule:\n  cron: \"0 3 * * *\"\n  timezone: Europe/Warsaw\ndefaults:\n  timeout: 10m\nsteps:\n  - id: fetch\n    workdir: tasks/portal\n    run: uv run fetch.py\n    secrets: [PORTAL_TOKEN]\n    probe: uv run fetch.py --check\n  - id: load\n    needs: [fetch]\n    workdir: ./loader\n    run: uv run load.py\non_failure:\n  - run: ./quarantine_files.sh\n"
```

`YM2`, a workflow file of 93 bytes with the hash `sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f`, as the JSON string that holds it:

```json
"format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n"
```

`YM3`, a workflow file of 149 bytes with the hash `sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a`, as the JSON string that holds it:

```json
"format: 1\nname: prune\ndescription: Deletes old runs and logs\nschedule:\n  cron: \"30 2 * * *\"\nsteps:\n  - id: prune\n    run: pero prune\n    timeout: 1h\n"
```

`YM4`, a workflow file of 227 bytes with the hash `sha256:0f3eb92e1fba61d31c13f4a238f09c54047c8522eccb1132661c8468cc53e482`, as the JSON string that holds it:

```json
"# Tidies the share: café → archive\nformat: 1\nname: tidy\ndescription: \"Räumt auf\"\nschedule:\n  cron: \"15 4 * * 1\"\n  enabled: false\nsteps:\n  - id: tidy\n    run: find /srv/share -mtime +30 -delete  # old files\n    timeout: 15m\n"
```

`AW`, the record of `portal-export` in `team`, read as `state::AcceptedWorkflow`; its file is `YML`:

```json
{"format":1,"space":"team","workflow":"portal-export","version":7,"hash":"sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"reload","source_root":"/srv/pero/spaces/team/portal","source_file":"/srv/pero/spaces/team/portal/pero/portal-export.yaml"}
```

`AA`, the record of `adhoc-report` in `sandbox`; its file is `YM2`:

```json
{"format":1,"space":"sandbox","workflow":"adhoc-report","version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"}
```

`AS`, the record of `prune` in `system`; its file is `YM3`:

```json
{"format":1,"space":"system","workflow":"prune","version":1,"hash":"sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a","accepted_at":"2026-12-01T00:00:05.000Z","accepted_by":{"kind":"daemon"},"through":"built_in"}
```

`AT`, the record of `tidy` in `team`; its file is `YM4`:

```json
{"format":1,"space":"team","workflow":"tidy","version":2,"hash":"sha256:0f3eb92e1fba61d31c13f4a238f09c54047c8522eccb1132661c8468cc53e482","accepted_at":"2026-12-12T07:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"reload","source_root":"/srv/pero/spaces/team/ops","source_file":"/srv/pero/spaces/team/ops/pero/tidy.yaml"}
```

`AAT`, the record of `adhoc-report` in `team`; its file is `YM2`:

```json
{"format":1,"space":"team","workflow":"adhoc-report","version":1,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-11T12:00:00.000Z","accepted_by":{"kind":"daemon"},"through":"reload","source_root":"/srv/pero/spaces/team/reports","source_file":"/srv/pero/spaces/team/reports/pero/adhoc-report.yaml"}
```

`PP`, a paused state of `portal-export` in `team`, read as `state::PausedState`:

```json
{"format":1,"space":"team","workflow":"portal-export","paused":true,"changed_at":"2026-12-10T09:30:00.000Z","changed_by":{"kind":"user","name":"carol"}}
```

`S_ADHOC`, the summary of `adhoc-report` in `sandbox` (016, `Ex15`, the second value):

```json
{"space":"sandbox","workflow":"adhoc-report","accepted":{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"},"schedule":{"paused":true,"active":false}}
```

`S_PRUNE`, the summary of `prune` in `system` (016, `Ex15`, the third value):

```json
{"space":"system","workflow":"prune","description":"Deletes old runs and logs","accepted":{"version":1,"hash":"sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a","accepted_at":"2026-12-01T00:00:05.000Z","accepted_by":{"kind":"daemon"},"through":"built_in"},"schedule":{"definition":{"cron":"30 2 * * *"},"paused":false,"active":true}}
```

`S_ADHOC_TEAM`, the summary of `adhoc-report` in `team`:

```json
{"space":"team","workflow":"adhoc-report","accepted":{"version":1,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-11T12:00:00.000Z","accepted_by":{"kind":"daemon"},"through":"reload","source_root":"/srv/pero/spaces/team/reports","source_file":"/srv/pero/spaces/team/reports/pero/adhoc-report.yaml"},"schedule":{"paused":false,"active":false}}
```

`S_PORTAL`, the summary of `portal-export` in `team` (016, `Ex15`, the first value):

```json
{"space":"team","workflow":"portal-export","description":"Daily data export from the portal","accepted":{"version":7,"hash":"sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"reload","source_root":"/srv/pero/spaces/team/portal","source_file":"/srv/pero/spaces/team/portal/pero/portal-export.yaml"},"schedule":{"definition":{"cron":"0 3 * * *","timezone":"Europe/Warsaw"},"paused":true,"changed":{"at":"2026-12-10T09:30:00.000Z","by":{"kind":"user","name":"carol"}},"active":false}}
```

`S_TIDY`, the summary of `tidy` in `team`:

```json
{"space":"team","workflow":"tidy","description":"Räumt auf","accepted":{"version":2,"hash":"sha256:0f3eb92e1fba61d31c13f4a238f09c54047c8522eccb1132661c8468cc53e482","accepted_at":"2026-12-12T07:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"reload","source_root":"/srv/pero/spaces/team/ops","source_file":"/srv/pero/spaces/team/ops/pero/tidy.yaml"},"schedule":{"definition":{"cron":"15 4 * * 1","enabled":false},"paused":false,"active":false}}
```

`D_PORTAL`, the detail of `portal-export` in `team` (016, `Ex16`, the first value, on one line):

```json
{"summary":{"space":"team","workflow":"portal-export","description":"Daily data export from the portal","accepted":{"version":7,"hash":"sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"reload","source_root":"/srv/pero/spaces/team/portal","source_file":"/srv/pero/spaces/team/portal/pero/portal-export.yaml"},"schedule":{"definition":{"cron":"0 3 * * *","timezone":"Europe/Warsaw"},"paused":true,"changed":{"at":"2026-12-10T09:30:00.000Z","by":{"kind":"user","name":"carol"}},"active":false}},"definition":{"format":1,"name":"portal-export","description":"Daily data export from the portal","vars":["PORTAL_API_URL"],"params":{"full_refresh":{"type":"bool","default":false,"description":"Reload all data"},"region":{"type":"choice","choices":["eu","us"],"default":"eu"}},"schedule":{"cron":"0 3 * * *","timezone":"Europe/Warsaw"},"defaults":{"timeout":"10m"},"steps":[{"id":"fetch","workdir":"tasks/portal","run":"uv run fetch.py","secrets":["PORTAL_TOKEN"],"probe":"uv run fetch.py --check"},{"id":"load","needs":["fetch"],"workdir":"./loader","run":"uv run load.py"}],"on_failure":[{"run":"./quarantine_files.sh"}]},"yaml":"format: 1\nname: portal-export\ndescription: Daily data export from the portal\nvars: [PORTAL_API_URL]\nparams:\n  full_refresh:\n    type: bool\n    default: false\n    description: Reload all data\n  region:\n    type: choice\n    choices: [eu, us]\n    default: eu\nschedule:\n  cron: \"0 3 * * *\"\n  timezone: Europe/Warsaw\ndefaults:\n  timeout: 10m\nsteps:\n  - id: fetch\n    workdir: tasks/portal\n    run: uv run fetch.py\n    secrets: [PORTAL_TOKEN]\n    probe: uv run fetch.py --check\n  - id: load\n    needs: [fetch]\n    workdir: ./loader\n    run: uv run load.py\non_failure:\n  - run: ./quarantine_files.sh\n"}
```

`D_ADHOC`, the detail of `adhoc-report` in `sandbox` (016, `Ex16`, the second value):

```json
{"summary":{"space":"sandbox","workflow":"adhoc-report","accepted":{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"},"schedule":{"paused":true,"active":false}},"definition":{"format":1,"name":"adhoc-report","steps":[{"id":"report","run":"uv run report.py","timeout":"5m"}]},"yaml":"format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n"}
```

`D_PRUNE`, the detail of `prune` in `system`:

```json
{"summary":{"space":"system","workflow":"prune","description":"Deletes old runs and logs","accepted":{"version":1,"hash":"sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a","accepted_at":"2026-12-01T00:00:05.000Z","accepted_by":{"kind":"daemon"},"through":"built_in"},"schedule":{"definition":{"cron":"30 2 * * *"},"paused":false,"active":true}},"definition":{"format":1,"name":"prune","description":"Deletes old runs and logs","schedule":{"cron":"30 2 * * *"},"steps":[{"id":"prune","run":"pero prune","timeout":"1h"}]},"yaml":"format: 1\nname: prune\ndescription: Deletes old runs and logs\nschedule:\n  cron: \"30 2 * * *\"\nsteps:\n  - id: prune\n    run: pero prune\n    timeout: 1h\n"}
```

`D_TIDY`, the detail of `tidy` in `team`:

```json
{"summary":{"space":"team","workflow":"tidy","description":"Räumt auf","accepted":{"version":2,"hash":"sha256:0f3eb92e1fba61d31c13f4a238f09c54047c8522eccb1132661c8468cc53e482","accepted_at":"2026-12-12T07:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"reload","source_root":"/srv/pero/spaces/team/ops","source_file":"/srv/pero/spaces/team/ops/pero/tidy.yaml"},"schedule":{"definition":{"cron":"15 4 * * 1","enabled":false},"paused":false,"active":false}},"definition":{"format":1,"name":"tidy","description":"Räumt auf","schedule":{"cron":"15 4 * * 1","enabled":false},"steps":[{"id":"tidy","run":"find /srv/share -mtime +30 -delete","timeout":"15m"}]},"yaml":"# Tidies the share: café → archive\nformat: 1\nname: tidy\ndescription: \"Räumt auf\"\nschedule:\n  cron: \"15 4 * * 1\"\n  enabled: false\nsteps:\n  - id: tidy\n    run: find /srv/share -mtime +30 -delete  # old files\n    timeout: 15m\n"}
```

`ST_ALICE`, the status of BASE for `alice`:

```json
{"version":"0.1.0","steps":{"limit":8,"running":3,"waiting":2},"spaces":[{"space":"team","level":"member","managed_by":"folder","timezone":"Europe/Warsaw","schedules_on":true,"pools":{"browsers":{"limit":2,"running":2,"waiting":1},"db":{"limit":4,"running":0,"waiting":0}}}]}
```

`ST_BOB`, the status of BASE for `bob` (016, `Ex22`, the first value, on one line):

```json
{"version":"0.1.0","steps":{"limit":8,"running":3,"waiting":2},"spaces":[{"space":"archive","level":"member","managed_by":"folder","timezone":"UTC","schedules_on":true,"pools":{}},{"space":"sandbox","level":"member","managed_by":"api","parent":"team","timezone":"Europe/Warsaw","schedules_on":false,"pools":{"browsers":{"limit":2,"running":2,"waiting":1},"db":{"limit":4,"running":0,"waiting":0}}},{"space":"team","level":"reader","managed_by":"folder","timezone":"Europe/Warsaw","schedules_on":true,"pools":{"browsers":{"limit":2,"running":2,"waiting":1},"db":{"limit":4,"running":0,"waiting":0}}}]}
```

`ST_CAROL`, the status of BASE for `carol`:

```json
{"version":"0.1.0","steps":{"limit":8,"running":3,"waiting":2},"spaces":[{"space":"archive","level":"administrator","managed_by":"folder","timezone":"UTC","schedules_on":true,"pools":{}},{"space":"sandbox","level":"administrator","managed_by":"api","parent":"team","timezone":"Europe/Warsaw","schedules_on":false,"pools":{"browsers":{"limit":2,"running":2,"waiting":1},"db":{"limit":4,"running":0,"waiting":0}}},{"space":"system","level":"administrator","managed_by":"api","timezone":"UTC","schedules_on":true,"pools":{}},{"space":"team","level":"administrator","managed_by":"folder","timezone":"Europe/Warsaw","schedules_on":true,"pools":{"browsers":{"limit":2,"running":2,"waiting":1},"db":{"limit":4,"running":0,"waiting":0}}}]}
```

`ST_DAVE`, the status of BASE for `dave`:

```json
{"version":"0.1.0","steps":{"limit":8,"running":3,"waiting":2},"spaces":[]}
```

`ST_ERIN`, the status of BASE for `erin`:

```json
{"version":"0.1.0","steps":{"limit":8,"running":3,"waiting":2},"spaces":[{"space":"sandbox","level":"reader","managed_by":"api","timezone":"Europe/Warsaw","schedules_on":false,"pools":{"browsers":{"limit":2,"running":2,"waiting":1},"db":{"limit":4,"running":0,"waiting":0}}}]}
```

`ST_I_CAROL`, the status of INHERIT for `carol`:

```json
{"version":"2.0.0-rc.1","steps":{"limit":8,"running":0,"waiting":0},"spaces":[{"space":"dev","level":"administrator","managed_by":"api","parent":"prod","timezone":"Europe/Warsaw","schedules_on":true,"pools":{"browsers":{"limit":1,"running":0,"waiting":0},"db":{"limit":2,"running":2,"waiting":3},"gpu":{"limit":1,"running":0,"waiting":2}}},{"space":"lab","level":"administrator","managed_by":"api","parent":"prod","timezone":"America/New_York","schedules_on":true,"pools":{"browsers":{"limit":3,"running":1,"waiting":0},"db":{"limit":2,"running":2,"waiting":3},"gpu":{"limit":1,"running":0,"waiting":2}}},{"space":"other","level":"administrator","managed_by":"folder","timezone":"UTC","schedules_on":true,"pools":{"db":{"limit":4,"running":1,"waiting":0},"gpu":{"limit":1,"running":0,"waiting":2}}},{"space":"prod","level":"administrator","managed_by":"folder","timezone":"Europe/Warsaw","schedules_on":false,"pools":{"browsers":{"limit":3,"running":1,"waiting":0},"db":{"limit":2,"running":2,"waiting":3},"gpu":{"limit":1,"running":0,"waiting":2}}}]}
```

`ST_I_FRANK`, the status of INHERIT for `frank`:

```json
{"version":"2.0.0-rc.1","steps":{"limit":8,"running":0,"waiting":0},"spaces":[{"space":"dev","level":"reader","managed_by":"api","timezone":"Europe/Warsaw","schedules_on":true,"pools":{"browsers":{"limit":1,"running":0,"waiting":0},"db":{"limit":2,"running":2,"waiting":3},"gpu":{"limit":1,"running":0,"waiting":2}}}]}
```

## The seed and the stub as a value

**1 (A; S1, X1, X4, Q1).** `Seed::new() == Seed::default()`. `start(EMPTY)`: `call(1004, "daemon_status", "{}")` → `no_user(1004)`. `start(EMPTY.user(1004, "dave"))`: `call(dave, "daemon_status", "{}")` → 200 and a body that reads as `DaemonStatus` with `version` equal to `pero_api::stub::DEFAULT_VERSION`, `steps` equal to `DEFAULT_STEPS`, which is `load(8, 0, 0)`, and no space; `call(dave, "workflow_list", "{}")` → 200 exactly `{"workflows":[]}`.

**2 (A; S2).** Each pair is equal (`==`):

- `Seed::new().version("a").version("b")` and `Seed::new().version("b")`; the same for `steps` with `load(1, 0, 0)` then `load(2, 0, 0)`.
- `Seed::new().user(7, "a").user(7, "b")` and `Seed::new().user(7, "b")`.
- `Seed::new().daemon_var(BUCKET, "a").daemon_var(BUCKET, "b")` and `Seed::new().daemon_var(BUCKET, "b")`; the same for `daemon_pool(db, …)`.
- With `s = Seed::new().space(team, Api)`: `s.var(team, BUCKET, "a").var(team, BUCKET, "b")` and `s.var(team, BUCKET, "b")`; the same for `pool`, `timezone`, `schedules_on(team, false)` then `schedules_on(team, true)`, `grant(team, "alice", Reader)` then `grant(team, "alice", Member)`, and `parent(team, x)` then `parent(team, y)`.
- `s.secret(team, S3_KEY).secret(team, S3_KEY)` and `s.secret(team, S3_KEY)`; `Seed::new().administrator("carol").administrator("carol")` and `Seed::new().administrator("carol")`.
- `Seed::new().space(team, Folder).timezone(team, "X").space(team, Api)` and `Seed::new().space(team, Api).timezone(team, "X")`.
- `BASE.workflow(AW2, YML)` holds `AW2` and not `AW`, where `AW2` is `AW` with `version` 8: `accepted_workflow(team, portal-export)` is `Some(&AW2)`. `BASE.paused(PP2)`, where `PP2` is `PP` with `paused` false, holds `PP2`.

**3 (A; S3).** `BASE` built with the same calls in the opposite order equals `BASE`. `Seed::new().parent(dev, prod).space(prod, Folder).space(dev, Api)` equals `Seed::new().space(dev, Api).space(prod, Folder).parent(dev, prod)`, and `Stub::new` accepts both.

**4 (A; S4).** With `s = Seed::new().space(team, Api)`: `s.schedules_on(team, true) == s`; `s.timezone(team, "UTC") != s`; `s.var(team, BUCKET, "") != s`; `s.user(7, "a") != s`; `Seed::new().space(team, Folder) != s`; `BASE != MORE`; `BASE.clone() == BASE`.

**5 (A; S5).** On `BASE`: `accepted_workflow(team, portal-export)` is `Some(&AW)`, `workflow_yaml(team, portal-export)` is `Some(YML)` and `paused_state(team, portal-export)` is `Some(&PP)`. For `(sandbox, adhoc-report)`: `Some(&AA)`, `Some(YM2)`, `None`. For `(team, adhoc-report)` and `(team, nope)`: `None` three times. On `Seed::new().paused(PP)`: `paused_state(team, portal-export)` is `Some(&PP)` and `accepted_workflow(team, portal-export)` is `None`.

**6 (A; S6 step 1).** `Stub::new` of each of these seeds is `Err(SeedError::NoSpace { space })` with `space` equal to `ghost`:

- `Seed::new().space(team, Folder).parent(ghost, team)`; `Seed::new().space(team, Folder).parent(team, ghost)`;
- `Seed::new().timezone(ghost, "UTC")`; `Seed::new().schedules_on(ghost, true)`; `Seed::new().grant(ghost, "alice", Reader)`; `Seed::new().var(ghost, BUCKET, "1")`; `Seed::new().secret(ghost, S3_KEY)`; `Seed::new().pool(ghost, db, load(1, 0, 0))`;
- `Seed::new().workflow(R, YM2)`, where `R` is `AA` with the space `ghost`; `Seed::new().paused(P)`, where `P` is `PP` with the space `ghost`.

And `Seed::new().timezone(c, "UTC").timezone(b, "UTC").space(a, Folder)` gives `NoSpace` with `b`: the least name.

**7 (A; S6 steps 2 and 3).** `Seed::new().space(a, Folder).parent(a, a)` gives `OwnParent { space: a }`. `Seed::new().space(a, Folder).space(b, Folder).space(c, Folder).parent(c, b).parent(b, a)` gives `ParentHasParent { space: c, parent: b }`. `Seed::new().space(a, Folder).space(b, Folder).parent(a, b).parent(b, a)` gives `ParentHasParent { space: a, parent: b }`.

**8 (A; S6 step 4).** Each gives `SeedError::Access { source }`:

- `Seed::new().space(team, Folder).grant(team, "alice", Administrator)`, with `source` equal to `AccessMapError::AdministratorGrant { space: team, subject: Subject::user("alice") }`;
- `Seed::new().administrator("")`, with `AccessMapError::EmptyAdministrator`;
- `Seed::new().space(team, Folder).grant(team, "", Reader)`, with `AccessMapError::EmptySubject { space: team }`.

**9 (A; S6 step 5).** With `s = Seed::new().space(team, Folder).space(sandbox, Api)`:

- `s.workflow(AA, BROKEN)`, where `BROKEN` is the text `"format: 1\nname: adhoc-report\nsteps: [\n"`, gives `Workflow { space: sandbox, workflow: adhoc-report, source }`, and `source.to_string()` equals `pero_workflow::parse(BROKEN).unwrap_err().to_string()`.
- `s.workflow(AW, YM2)` gives `Hash { space: team, workflow: portal-export, recorded, found }` with `recorded` equal to `AW.hash` and `found` equal to `ContentHash::of(YM2.as_bytes())`.
- `s.workflow(AW, T)`, where `T` is `YML` without its last line feed, gives `Hash` too.
- `s.workflow(R, YM2)`, where `R` is `AA` with the workflow `other-name`, gives `Name { space: sandbox, workflow: other-name, found: adhoc-report }`.

**10 (A; S6, the order).** `Seed::new().space(team, Folder).workflow(AW, YM2).timezone(ghost, "UTC")` gives `NoSpace`. `Seed::new().space(a, Folder).parent(a, a).administrator("")` gives `OwnParent`. `Seed::new().space(team, Folder).workflow(AW, YM2).administrator("")` gives `Access`. `Seed::new().space(team, Folder).space(sandbox, Api).workflow(AW, YM2).workflow(AA, BROKEN)` gives `Workflow` for `sandbox`: the order of the spaces, not of the calls.

**11 (A; S7).** `Stub::new` accepts `Seed::new().user(1003, "carol").user(1010, "carol").administrator("carol").administrator("zed").space(mars, Api).timezone(mars, "Mars/Olympus").grant(mars, "nobody", Reader).space(system, Folder).parent(system, mars).grant(system, "erin", Member)`. `call(1003, "daemon_status", "{}")` and `call(1010, "daemon_status", "{}")` give the same answer: 200, with the space `mars` having the `timezone` `Mars/Olympus`.

**12 (A; S5, S7, W1, W5, G3).** `ORPHAN` is the paused state `{"format":1,"space":"team","workflow":"gone","paused":true,"changed_at":"2026-12-02T08:00:00.000Z","changed_by":{"kind":"user","name":"alice"}}`. `start(BASE.paused(ORPHAN))`, `clock.set(T(9))`. `call(alice, "workflow_list", {"space":"team"})` → 200 `{"workflows":[S_PORTAL]}`. `workflow_show`, `workflow_pause` and `workflow_resume` of `{"space":"team","workflow":"gone"}`, as `alice`, → `no_workflow("gone", "team")` each. State unchanged: `paused_state(team, gone)` is still `Some(&ORPHAN)`.

**13 (A; V1 to V4, G1).** These compile: a function with the bound `T: Clone + Send + Sync + 'static + Backend` taken with `Stub`; one with `T: Clone + Debug + PartialEq + Eq + Default + Send + Sync + 'static` taken with `Seed`; one with `T: std::error::Error + Send + Sync + 'static` taken with `SeedError`; and `format!("{:?}", stub)`. `start(BASE)`: `stub.snapshot() == BASE`. Then `clock.set(T(100))` and, with `other = stub.clone()`, after `call(alice, "workflow_resume", {"space":"team","workflow":"portal-export"})` on `stub`: `other.snapshot() == stub.snapshot()`, and both differ from `BASE`. Then `copy = Stub::new(stub.snapshot(), Arc::new(clock.clone()))` is `Ok`, and `workflow_list` with `{}` as `carol` gives the same status and the same bytes from `copy` and from `stub`. State: as in case 34.

**14 (A; G5).** `start(BASE)`; the clock stays at `T(0)`. For each of the eight commands, in the order of `COMMANDS`, as `carol`, with the request of the table below, the future of `dispatch` is polled once with a `Context` of `Waker::noop()` and is `Poll::Ready` with the status 200.

| Command | Request |
| --- | --- |
| `workflow_list`, `workflow_schema`, `daemon_status` | `{}` |
| `workflow_show`, `workflow_pause`, `workflow_resume` | `{"space":"team","workflow":"portal-export"}` |
| `secret_names`, `space_vars` | `{"space":"team"}` |

State: the pause records nothing, because the workflow is paused, and the resume after it records: `BASE.paused(N)` with `N` equal to `{"format":1,"space":"team","workflow":"portal-export","paused":false,"changed_at":"2026-12-25T03:00:00.000Z","changed_by":{"kind":"user","name":"carol"}}`.

## Callers and levels

**15 (A; X1, G3).** `start(BASE)`. For each of the eight commands with the request of case 14: `call(1999, …)` → `no_user(1999)`, and `call(0, …)` → `no_user(0)`.

**16 (A; G2).** `start(BASE)`. For each of the eight commands `name`: `call(1999, name, "[]")` → `err(BadRequest, "the request of <name> is not valid: expected a JSON object")`. The request is read before the caller is looked at.

**17 (A; X2, X3).** `start(BASE)`. For each of the six commands that can name a space, with the request `{"space":"<s>"}` for `workflow_list`, `secret_names` and `space_vars` and `{"space":"<s>","workflow":"portal-export"}` for `workflow_show`, `workflow_pause` and `workflow_resume`, the answer is `no_space(s)` for these callers and spaces:

- `alice` and `sandbox`: a child of a space in which she is a member;
- `alice` and `system`; `alice` and `nowhere`, which no seed has;
- `dave` and `team`; `dave` and `nowhere`;
- `erin` and `team`: the parent of the space in which she is a reader;
- `bob` and `system`.

**18 (A; X3, G3).** `start(BASE)`. `call(bob, "workflow_pause", {"space":"team","workflow":"portal-export"})` → `low("workflow_pause", "team", "reader")`. The same with `workflow_resume` → `low("workflow_resume", "team", "reader")`. `call(erin, "workflow_pause", {"space":"sandbox","workflow":"adhoc-report"})` → `low("workflow_pause", "sandbox", "reader")`, and with `workflow_resume` → `low("workflow_resume", "sandbox", "reader")`.

**19 (A; G2).** `start(BASE)`. The first failing check answers:

- `call(bob, "workflow_pause", {"space":"team","workflow":"nope"})` → `low("workflow_pause", "team", "reader")`: the level before the workflow.
- `call(dave, "workflow_show", {"space":"team","workflow":"nope"})` → `no_space("team")`: the space before the workflow.
- `call(1999, "workflow_show", {"space":"nowhere","workflow":"nope"})` → `no_user(1999)`: the caller before the space.

**20 (A; X2, W1, W4, Q7, Q8).** `start(BASE)`, as `carol`, who has no grant: `workflow_list` with `{"space":"system"}` → 200 `{"workflows":[S_PRUNE]}`; `workflow_show` with `{"space":"system","workflow":"prune"}` → 200 exactly `D_PRUNE`; `secret_names` with `{"space":"system"}` → 200 exactly `{"space":"system","secrets":[]}`; `space_vars` with `{"space":"system"}` → 200 exactly `{"space":"system","vars":{}}`.

**21 (A; X4, W2, W6, Q1, Q2).** `start(BASE)`, as `dave`, who has a level in no space: `workflow_list` with `{}` → 200 exactly `{"workflows":[]}`; `daemon_status` with `{}` → 200 exactly `ST_DAVE`; `workflow_schema` with `{}` → 200.

## `workflow_list`

**22 (A; W1, W2; the cell “Effect and answer”).** `start(BASE)`. `call(carol, "workflow_list", "{}")` → 200 exactly `{"workflows":[S_ADHOC,S_PRUNE,S_PORTAL]}`, which is the second text of 016, `Ex18`. With no body: the same status and bytes.

**23 (A; W1, X4).** `start(BASE)`, with `{}`: as `bob` → 200 exactly `{"workflows":[S_ADHOC,S_PORTAL]}`; as `alice` → `{"workflows":[S_PORTAL]}`; as `erin` → `{"workflows":[S_ADHOC]}`.

**24 (A; W1).** `start(BASE)`: `call(alice, "workflow_list", {"space":"team"})` → 200 exactly `{"workflows":[S_PORTAL]}`; `call(bob, "workflow_list", {"space":"sandbox"})` → `{"workflows":[S_ADHOC]}`; `call(carol, "workflow_list", {"space":"team"})` → `{"workflows":[S_PORTAL]}`.

**25 (A; W3; the cell `not_found`).** `start(BASE)`: `call(bob, "workflow_list", {"space":"archive"})` → 200 exactly `{"workflows":[]}`. `start(PLAIN)`: `call(carol, "workflow_list", {"space":"plain"})` and `call(carol, "workflow_list", "{}")` → 200 exactly `{"workflows":[]}`.

**26 (A; W1, W2).** `start(MORE)`: `call(carol, "workflow_list", "{}")` → 200 exactly `{"workflows":[S_ADHOC,S_PRUNE,S_ADHOC_TEAM,S_PORTAL,S_TIDY]}`; `call(alice, "workflow_list", {"space":"team"})` → `{"workflows":[S_ADHOC_TEAM,S_PORTAL,S_TIDY]}`; `call(bob, "workflow_list", {"space":"sandbox"})` → `{"workflows":[S_ADHOC]}`.

**27 (A; W10, X3, G4; the cells `invalid` and `conflict`).** `start(MORE)`. For every caller of `alice`, `bob`, `carol`, `dave`, `erin` and every request of `{}`, `{"space":"team"}`, `{"space":"sandbox"}`, `{"space":"archive"}`, `{"space":"system"}`: with `{}` the status is 200; with a space it is 200 when the table of levels gives the caller a level there, and otherwise the answer is `no_space(s)`. No status is 409 or 422. Every body with the status 200 reads as `WorkflowListResponse` with `decode_response`, and each of its summaries has a `space` in which the caller has a level.

## `workflow_show`

**28 (A; W4; the cell “Effect and answer”).** `start(BASE)`. `call(bob, "workflow_show", {"space":"team","workflow":"portal-export"})` → 200 exactly `D_PORTAL`. With the body read as `WorkflowDetail`: `ContentHash::of(yaml.as_bytes()) == summary.accepted.hash`, `definition == pero_workflow::parse(&yaml).unwrap()`, `summary.workflow == definition.name`, and `yaml == YML`. `alice` and `carol` get the same bytes.

**29 (A; W4).** `start(BASE)`. `call(bob, "workflow_show", {"space":"sandbox","workflow":"adhoc-report"})` → 200 exactly `D_ADHOC`; `erin` gets the same bytes. `call(carol, "workflow_show", {"space":"system","workflow":"prune"})` → 200 exactly `D_PRUNE`.

**30 (A; W4).** `start(MORE)`. `call(bob, "workflow_show", {"space":"team","workflow":"tidy"})` → 200 exactly `D_TIDY`. `yaml` is `YM4`, byte for byte, with its comments and its characters outside ASCII; `definition.steps[0].run` is `find /srv/share -mtime +30 -delete`, without the comment of that line. `call(bob, "workflow_show", {"space":"team","workflow":"adhoc-report"})` → 200 with `summary` equal to `S_ADHOC_TEAM` and `yaml` equal to `YM2`: the workflow of `team`, not the one of `sandbox`.

**31 (A; W5; the cell `not_found`).** `start(BASE)`. `call(alice, "workflow_show", {"space":"team","workflow":"nope"})` → `no_workflow("nope", "team")`. `call(alice, "workflow_show", {"space":"team","workflow":"adhoc-report"})` → `no_workflow("adhoc-report", "team")`: the workflow exists in `sandbox` only. `call(bob, "workflow_show", {"space":"archive","workflow":"portal-export"})` → `no_workflow("portal-export", "archive")`.

**32 (A; W10, W4, G4; the cells `invalid` and `conflict`).** `start(MORE)`, as `carol`. For each of the five workflows of `MORE` (`sandbox`/`adhoc-report`, `system`/`prune`, `team`/`adhoc-report`, `team`/`portal-export`, `team`/`tidy`): the status is 200 and the three properties of case 28 hold. Among them are a paused workflow, one without a schedule, one whose schedule is switched off, a folder-managed and an API-managed space. Then `call(carol, "workflow_pause", {"space":"team","workflow":"tidy"})` at `T(3)`, and `workflow_show` of `team`/`tidy` → 200 again, with `summary.schedule.paused` true and the same `definition` and `yaml` as before. State: `MORE` with the paused state `{"format":1,"space":"team","workflow":"tidy","paused":true,"changed_at":"2026-12-25T03:00:03.000Z","changed_by":{"kind":"user","name":"carol"}}`.

## `workflow_schema`

**33 (A; W6, X4, G4; all four cells).** `EXPECTED` is `encode_response::<WorkflowSchemaRequest>(&Ok(workflow_schema_response()))`, the status 200 and the bytes of `{"schema":…}` with `workflow_schema()`. `start(BASE)`: for each of `alice`, `bob`, `carol`, `dave`, `erin`, `call(…, "workflow_schema", "{}")` is `EXPECTED`, and with no body too. `start(EMPTY.user(1004, "dave"))`: `call(dave, …)` is `EXPECTED`. `start(INHERIT)`: `call(frank, …)` is `EXPECTED`. The answer is the same whatever the seed holds, and no status is 404, 409 or 422.

## `workflow_pause` and `workflow_resume`

In these cases `R` is `{"space":"team","workflow":"portal-export"}`, `A` is `{"space":"sandbox","workflow":"adhoc-report"}` and `P` is `{"space":"system","workflow":"prune"}`.

**34 (A; W7, W9, G7; `workflow_resume`, the cell “Effect and answer”).** `start(BASE)`, `clock.set(T(100))`. `call(alice, "workflow_resume", R)` → 200 `S_PORTAL / {"definition":{"cron":"0 3 * * *","timezone":"Europe/Warsaw"},"paused":false,"changed":{"at":"2026-12-25T03:01:40.000Z","by":{"kind":"user","name":"alice"}},"active":true}`. State: `stub.snapshot() == BASE.paused(N)`, where `N` is `{"format":1,"space":"team","workflow":"portal-export","paused":false,"changed_at":"2026-12-25T03:01:40.000Z","changed_by":{"kind":"user","name":"alice"}}`. `team` is folder-managed.

**35 (A; W7, W8; `workflow_pause`, the cell `conflict`).** `start(BASE)`, `clock.set(T(100))`. `call(alice, "workflow_pause", R)` → 200 exactly `S_PORTAL`, the first text of 016, `Ex15`: the workflow was paused by `carol` on the 10th, and the answer still names her and that time. State unchanged. The same call as `carol` gives the same bytes.

**36 (A; W7, W8; `workflow_pause`, the cell “Effect and answer”).** `start(BASE)`, `clock.set(T(100))`. `call(bob, "workflow_pause", A)` → 200 `S_ADHOC / {"paused":true,"changed":{"at":"2026-12-25T03:01:40.000Z","by":{"kind":"user","name":"bob"}},"active":false}`. The default of `sandbox` already paused the workflow, and the command records a state all the same. State: `BASE.paused(N)` with `N` equal to `{"format":1,"space":"sandbox","workflow":"adhoc-report","paused":true,"changed_at":"2026-12-25T03:01:40.000Z","changed_by":{"kind":"user","name":"bob"}}`. `sandbox` is API-managed.

**37 (A; W7).** `start(BASE)`, `clock.set(T(100))`. `call(carol, "workflow_resume", P)` → 200 `S_PRUNE / {"definition":{"cron":"30 2 * * *"},"paused":false,"changed":{"at":"2026-12-25T03:01:40.000Z","by":{"kind":"user","name":"carol"}},"active":true}`. The default of `system` already had the workflow running. State: `BASE.paused(N)` with `N` equal to `{"format":1,"space":"system","workflow":"prune","paused":false,"changed_at":"2026-12-25T03:01:40.000Z","changed_by":{"kind":"user","name":"carol"}}`.

**38 (A; W7).** `start(BASE)`, `clock.set(T(100))`. `call(carol, "workflow_pause", P)` → 200 `S_PRUNE / {"definition":{"cron":"30 2 * * *"},"paused":true,"changed":{"at":"2026-12-25T03:01:40.000Z","by":{"kind":"user","name":"carol"}},"active":false}`. State: `BASE.paused(N)` with `N` as in case 37 with `paused` true.

**39 (A; W7, W8, G7, V3; `workflow_resume`, the cell `conflict`).** `start(BASE)`. Five commands with `A`, each after `clock.set` of its time. After each: the status is 200, the body is `S_ADHOC / sched`, and `paused_state(sandbox, adhoc-report)` of the snapshot is the state of the row.

| Time | Caller | Command | `sched` | State after it: `paused`, `changed_at`, `changed_by` |
| --- | --- | --- | --- | --- |
| `T(1)` | `bob` | `workflow_pause` | `{"paused":true,"changed":{"at":"2026-12-25T03:00:01.000Z","by":{"kind":"user","name":"bob"}},"active":false}` | true, `T(1)`, `bob` |
| `T(2)` | `carol` | `workflow_pause` | as the row above | as the row above: nothing is recorded |
| `T(3)` | `carol` | `workflow_resume` | `{"paused":false,"changed":{"at":"2026-12-25T03:00:03.000Z","by":{"kind":"user","name":"carol"}},"active":false}` | false, `T(3)`, `carol` |
| `T(4)` | `bob` | `workflow_resume` | as the row above | as the row above: nothing is recorded |
| `T(5)` | `bob` | `workflow_pause` | `{"paused":true,"changed":{"at":"2026-12-25T03:00:05.000Z","by":{"kind":"user","name":"bob"}},"active":false}` | true, `T(5)`, `bob` |

State at the end: `BASE.paused(N)` with `N` equal to `{"format":1,"space":"sandbox","workflow":"adhoc-report","paused":true,"changed_at":"2026-12-25T03:00:05.000Z","changed_by":{"kind":"user","name":"bob"}}`.

**40 (A; W8; both commands, the cell `invalid`).** A workflow that has no schedule to pause. `start(BASE)`, `clock.set(T(100))`: `call(bob, "workflow_resume", A)` → 200 `S_ADHOC / {"paused":false,"changed":{"at":"2026-12-25T03:01:40.000Z","by":{"kind":"user","name":"bob"}},"active":false}`. State: `BASE.paused(N)` with `N` as in case 36 with `paused` false. `start(MORE)`, `clock.set(T(7))`, with `Y` equal to `{"space":"team","workflow":"tidy"}`, whose file switches its schedule off: `call(alice, "workflow_pause", Y)` → 200 `S_TIDY / {"definition":{"cron":"15 4 * * 1","enabled":false},"paused":true,"changed":{"at":"2026-12-25T03:00:07.000Z","by":{"kind":"user","name":"alice"}},"active":false}`; then `clock.set(T(8))` and `call(alice, "workflow_resume", Y)` → 200 `S_TIDY / {"definition":{"cron":"15 4 * * 1","enabled":false},"paused":false,"changed":{"at":"2026-12-25T03:00:08.000Z","by":{"kind":"user","name":"alice"}},"active":false}`. State: `MORE.paused(N)` with `N` equal to `{"format":1,"space":"team","workflow":"tidy","paused":false,"changed_at":"2026-12-25T03:00:08.000Z","changed_by":{"kind":"user","name":"alice"}}`.

**41 (A; W5, G3; both commands, the cell `not_found`).** `start(BASE)`, `clock.set(T(100))`. `call(alice, "workflow_pause", {"space":"team","workflow":"nope"})` and the same with `workflow_resume` → `no_workflow("nope", "team")`. `call(alice, "workflow_pause", {"space":"team","workflow":"adhoc-report"})` → `no_workflow("adhoc-report", "team")`. `call(bob, "workflow_resume", {"space":"archive","workflow":"portal-export"})` → `no_workflow("portal-export", "archive")`.

**42 (A; W9, W1, W4).** `start(MORE)`, `clock.set(T(100))`. `before` is the answer of `call(carol, "workflow_list", "{}")`. `call(alice, "workflow_resume", R)` → 200. Then `call(carol, "workflow_list", "{}")` → 200 `{"workflows":[S_ADHOC,S_PRUNE,S_ADHOC_TEAM,X,S_TIDY]}`, where `X` is the answer of the resume: only the fourth summary differs from `before`. `call(bob, "workflow_show", R)` → 200 with `summary` equal to `X`, and `definition` and `yaml` as in `D_PORTAL`. `accepted_workflow(team, portal-export)` and `workflow_yaml(team, portal-export)` of the snapshot are `Some(&AW)` and `Some(YML)`. State: `MORE.paused(N)` with `N` as in case 34.

## `daemon_status`

**43 (A; Q1 to Q6; the cell “Effect and answer”).** `start(BASE)`. `call(bob, "daemon_status", "{}")` → 200 exactly `ST_BOB`, which is the first value of 016, `Ex22`, on one line: `sandbox` names its parent and shows the two pools of `team` with the numbers of `team`.

**44 (A; Q2, Q3, Q4, X2).** `start(BASE)`. `call(carol, …)` → 200 exactly `ST_CAROL`: four spaces with the level `administrator`, `system` among them. `call(alice, …)` → exactly `ST_ALICE`. `call(erin, …)` → exactly `ST_ERIN`: `sandbox` alone, without the member `parent`, with the time zone and the pools that it takes from `team`. `call(dave, …)` → exactly `ST_DAVE`.

**45 (A; Q4, Q5, Q6, Q3).** `start(INHERIT)`. `call(carol, "daemon_status", "{}")` → 200 exactly `ST_I_CAROL`. In it: `dev` has the zone of `prod`, its own pool `browsers`, the pool `db` of `prod` and the pool `gpu` of the daemon; `lab` has its own zone and the pools `browsers` and `db` of `prod`; `other` has `UTC` and the two pools of the daemon; `prod` has `schedules_on` false, and its children have `true`. `call(frank, …)` → exactly `ST_I_FRANK`: `dev` without `parent`.

**46 (A; Q2, Q4, Q5, Q6, S1).** `start(PLAIN)`. `call(carol, "daemon_status", "{}")` → 200 and a body that reads as `DaemonStatus` with `version` equal to `DEFAULT_VERSION`, `steps` equal to `load(8, 0, 0)` and one space, equal to the value of `{"space":"plain","level":"administrator","managed_by":"api","timezone":"UTC","schedules_on":true,"pools":{}}`.

**47 (A; Q1, 016 B35).** `start(BASE)`. For each of `alice`, `bob`, `carol`, `dave`, `erin`: `call(…, "daemon_status", "{}")` and the same call with no body give the same status and bytes; `daemon_version(body)` is `Some("0.1.0")`; and the members `version` and `steps` are the same for all five: `"0.1.0"` and `{"limit":8,"running":3,"waiting":2}`.

**48 (A; Q9, G4, Q10; the cells `not_found`, `invalid` and `conflict`).** For each of `start(BASE)` with its five users, `start(INHERIT)` with `carol` and `frank`, `start(PLAIN)` with `carol` and `start(EMPTY.user(1004, "dave"))` with `dave`: `call(…, "daemon_status", "{}")` has the status 200, and its body reads as `DaemonStatus` with one entry for every space in which the caller has a level and no other.

## `secret_names`

**49 (A; Q7; the cell “Effect and answer”).** `start(BASE)`. `call(bob, "secret_names", {"space":"team"})` → 200 exactly `{"space":"team","secrets":["PORTAL_TOKEN","S3_KEY"]}`, the first text of 016, `Ex24`: the secret of the child is not in it. `call(bob, "secret_names", {"space":"sandbox"})` → exactly `{"space":"sandbox","secrets":["PORTAL_TOKEN","REPORT_KEY","S3_KEY"]}`. `call(erin, "secret_names", {"space":"sandbox"})`, who has no level in the parent, → the same bytes. `call(bob, "secret_names", {"space":"archive"})` → exactly `{"space":"archive","secrets":[]}`.

**50 (A; Q7).** `start(INHERIT)`, as `carol`: `prod` → exactly `{"space":"prod","secrets":["DB_PASSWORD"]}`; `dev` → `{"space":"dev","secrets":["DB_PASSWORD","DEV_TOKEN"]}`; `lab` → `{"space":"lab","secrets":["DB_PASSWORD"]}`; `other` → `{"space":"other","secrets":[]}`. As `frank`: `dev` → the same bytes as for `carol`.

**51 (A; Q9, X3, G4; the cells `not_found`, `invalid` and `conflict`).** `start(BASE)`. For every caller of `alice`, `bob`, `carol`, `dave`, `erin` and every space of `team`, `sandbox`, `archive`, `system`: the status is 200 when the table of levels gives the caller a level in the space, and otherwise the answer is `no_space(s)`. No status is 409 or 422. With the status 200 the bytes depend on the space alone: those of case 49, and `{"space":"system","secrets":[]}` for `system`.

## `space_vars`

**52 (A; Q8; the cell “Effect and answer”).** `start(BASE)`. `call(bob, "space_vars", {"space":"team"})` → 200 exactly `{"space":"team","vars":{"BUCKET":"exports","PORTAL_API_URL":"https://portal.example/api"}}`, the third text of 016, `Ex24`. `call(bob, "space_vars", {"space":"sandbox"})` → exactly `{"space":"sandbox","vars":{"BUCKET":"scratch","NOTE":"","PORTAL_API_URL":"https://portal.example/api"}}`: its own `BUCKET`, a variable with an empty value, and the variable of the parent. `call(erin, "space_vars", {"space":"sandbox"})` → the same bytes. `call(bob, "space_vars", {"space":"archive"})` → exactly `{"space":"archive","vars":{}}`.

**53 (A; Q8).** `start(INHERIT)`, as `carol`: `prod` → exactly `{"space":"prod","vars":{"BUCKET":"prod-bucket","REGION":"eu"}}`; `dev` → `{"space":"dev","vars":{"BUCKET":"prod-bucket","REGION":"us"}}`; `lab` → `{"space":"lab","vars":{"BUCKET":"prod-bucket","REGION":"eu"}}`; `other` → `{"space":"other","vars":{"BUCKET":"default","REGION":"eu"}}`. As `frank`: `dev` → the same bytes as for `carol`.

**54 (A; Q9, X3, G4; the cells `not_found`, `invalid` and `conflict`).** As case 51, with `space_vars`: with the status 200 the bytes are those of case 52, and `{"space":"system","vars":{}}` for `system`.

**55 (A; Q10, G4, V3).** `start(INHERIT)`. After every call of cases 45, 50 and 53, made on this one stub, `stub.snapshot() == INHERIT`, and `call(carol, "daemon_status", "{}")` is still exactly `ST_I_CAROL`.

## On the socket

In these cases `sb` is `Sandbox::new()`, which starts nothing; `me` is `pero_platform::current_uid()`; `served` is `Served::start(sb.socket(), SocketAccess::Owner, clock.clone(), Limits::default(), move || Commands::new(served_stub))`, where `served_stub` is a clone of `stub` and the test keeps `stub`; and `post(name, body)` is `http_request(sb.socket(), "POST", &command_path(name), &[], body)`. Each case ends with `served.stop()`.

**56 (A; G1, V1, W1, X1).** `start(BASE.user(me, "me").administrator("me"))`. `post("workflow_list", "{}")` has the status 200 and exactly the body `{"workflows":[S_ADHOC,S_PRUNE,S_PORTAL]}`. `post("workflow_schema", "")` has the status and the bytes of `EXPECTED` of case 33. State unchanged.

**57 (A; W7, G7, V2, X1).** The same start. `clock.set(T(42))`. `post("workflow_resume", {"space":"team","workflow":"portal-export"})` has the status 200 and a body equal, as JSON, to `S_PORTAL / {"definition":{"cron":"0 3 * * *","timezone":"Europe/Warsaw"},"paused":false,"changed":{"at":"2026-12-25T03:00:42.000Z","by":{"kind":"user","name":"me"}},"active":true}`. Then, on the thread of the test and while the server runs, `stub.snapshot().paused_state(team, portal-export)` is the state `{"format":1,"space":"team","workflow":"portal-export","paused":false,"changed_at":"2026-12-25T03:00:42.000Z","changed_by":{"kind":"user","name":"me"}}`. Then `post("workflow_show", {"space":"team","workflow":"portal-export"})` has the status 200 and `summary.schedule.paused` false.

**58 (A; X1).** `start(EMPTY)`, which names no user. `post("daemon_status", "")` is `no_user(me)`, and `post("workflow_schema", "{}")` too. State unchanged.

**59 (A; X2, X3, Q2).** `start(BASE.user(me, "me").grant(team, "me", Reader))`. `post("workflow_pause", {"space":"team","workflow":"portal-export"})` is `low("workflow_pause", "team", "reader")`. `post("workflow_show", {"space":"sandbox","workflow":"adhoc-report"})` is `no_space("sandbox")`. `post("daemon_status", "{}")` has the status 200 and one space, `team`, with the level `reader`. State unchanged.

## Unit tests of the developer

**60 (U; N1, N2, G3, G5).** `start(BASE)`. For each of the eleven commands of N1, with a request that reads (for example `{"space":"team","workflow":"portal-export"}` for `run_start` and `workflow_delete`, `{}` for `run_list` and `daemon_reload`, `{"space":"team","yaml":"x"}` for `workflow_check` and `workflow_apply`): the answer is `err(Unavailable, "the stub engine does not serve the command <name>")`, the same for `alice` and for the user id 1999, at the first poll. State unchanged.

**61 (U; N2, G2).** For each of the eleven commands, `call(alice, name, "[]")` → `err(BadRequest, "the request of <name> is not valid: expected a JSON object")`.

**62 (U; G1, N1).** `start(BASE)`. A walk over `COMMANDS` as `carol`, with a request that reads for every command (those of cases 14 and 60): exactly the eleven commands of N1 have the status 503, the other eight have 200, and none has 500. A task that serves one more command changes the two numbers.

**63 (U; 5.3).** The message of each of the seven variants of `SeedError` is the text of 5.3 with its values, and `source()` is present for `Access` and `Workflow` and absent for the others.

**64 (U; T1, T2).** Three tests with `#[should_panic(expected = "gave up after 100000 passes waiting for …")]`: `until` with a condition that never holds; `rest` on one end of a socket pair whose other end stays open and silent; and `exchange`, or `send`, against a peer that never reads a body larger than the buffers of the socket.

**65 (U; T3).** Every unit test of `pero-api` that passed before still passes with the bounds, and `notes.md` names the largest number of passes that a wait of a passing run took.

## Checks

**66 (C; all).** `scripts/check.sh` passes in the task worktree.

**67 (C; `spec.md`, section 10).** `git diff --stat main -- tests/acceptance` names only files under `tests/acceptance/tests/api_stub/`. `git diff --stat main -- crates/pero crates/pero-contracts crates/pero-access crates/pero-workflow crates/pero-api/src/server crates/pero-api/src/client.rs crates/pero-api/src/cli.rs Cargo.toml tests/acceptance/Cargo.toml` prints nothing.

**68 (C; M1, M2).** `crates/pero-api/src/lib.rs` has the line `pub mod stub;` without a `cfg` above it, and `crates/pero-api/Cargo.toml` has no `[features]`. `grep -rn "stub::" crates/pero/src crates/pero-api/src/server crates/pero-api/src/client.rs crates/pero-api/src/cli.rs` finds nothing.

**69 (C; M2).** After `cargo build -p pero`: `nm target/debug/pero | grep -c 'pero_api4stub'` prints `0`, and `nm target/debug/pero | grep -c 'pero_api6server'` prints a number above 0, which shows that the search finds the symbols of the crate.

**70 (C; X5).** `grep -rn "is visible to the caller\|needs the level\|no user has the user id" crates/pero-api/src/stub.rs crates/pero-api/src/stub/` finds nothing; a path that does not exist is ignored.

**71 (C; M3, G6).** By reading the module: no `spawn`, no `std::thread`, no `std::process`, no `std::fs`, no `std::env::var`, no call that reads the time other than `now` of the clock, and no guard of the lock that lives across an `.await`.

**72 (C; `spec.md`, section 9).** `git diff main -- crates/pero-api/Cargo.toml` adds exactly the two lines of section 9, and `git diff main -- Cargo.lock` adds exactly two lines, both in the list of `pero-api`.

**73 (C; T1, T2, T4).** By reading `crates/pero-api/src/tests.rs` and `crates/pero-api/src/tests/`: `until`, `send`, `rest`, `exchange` and the wait for the end of the test server are bounded as T1 says; every call of `until` gives a text that says what is waited for; and unit case 63 returns early for the user id 0, before it connects, with a message that names the test.

## Integration

**74 (I; all).** In the task worktree: `scripts/check.sh` passes; `cargo test -p pero-acceptance --test api_stub` passes three times in a row with the same list of tests; `cargo test -p pero-acceptance --test api_server` passes with its frozen files unchanged; and the end-to-end tests of the skeleton pass, the lightness budget among them.

## The cells, case by case

The 32 cells of the eight rows that this task owns (`spec.md`, section 4):

| Command | Effect and answer | `not_found` | `invalid` | `conflict` |
| --- | --- | --- | --- | --- |
| `workflow_list` | 22, 23, 24, 26 | 25 | 27 | 27 |
| `workflow_show` | 28, 29, 30 | 31 | 32 | 32 |
| `workflow_schema` | 33 | 33 | 33 | 33 |
| `workflow_pause` | 36, 38, 39 | 41 | 40 | 35, 39 |
| `workflow_resume` | 34, 37, 39 | 41 | 40 | 39 |
| `daemon_status` | 43, 44, 45, 46 | 48 | 48 | 48 |
| `secret_names` | 49, 50 | 51 | 51 | 51 |
| `space_vars` | 52, 53 | 54 | 54 | 54 |

A “none” cell is covered by a case that puts the command into the states in which a neighbouring command gives that code, and sees a success: a space without workflows for `not_found` of the list, a workflow without a schedule for `invalid` of a pause, a workflow that is already paused and a folder-managed space for `conflict`.

The 12 cells of `workflow_check`, `workflow_apply` and `workflow_delete` are owed by 156, and the 4 cells of `daemon_reload` by 155. Until then the stub answers these commands as case 60 says, and no frozen test holds that answer.

## What 151, 155 and 156 change, and why no frozen case breaks

- They replace the answers of cases 60 and 61 for their commands. Those cases are unit tests of the developer, and the task that serves a command rewrites its part of them.
- They add functions to `Seed`. Every seed above is built through the functions of 5.2, and a seed that calls no new function behaves as before (`spec.md`, 5.6).
- No case above fixes the version number of a workflow that returns after a removal, a load that a run changes, or what a delete does with a paused state.
