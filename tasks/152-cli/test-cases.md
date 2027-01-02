# 152-cli: test cases

Design iteration 1. The statement numbers refer to `spec.md`: G1 to G8, E1 to E3, V1 to V5, ST1 and ST2, SE1, VA1, RL1 to RL8 and RN1 to RN3 to its section 6, and “5.4” to “5.9” to its sections.

Kinds, and who runs a case:

- **A**: acceptance test, written by the acceptance test author from the specification, before development, in the new target `tests/acceptance/tests/cli/`. It runs in `scripts/check.sh`.
- **U**: unit test next to the code, written by the developer, in `crates/pero-api/src/tests/`.
- **R**: read by the code reviewer in the local diff between main and the task branch.
- **C**: a command that the integration tester runs in the task worktree; it changes no tracked file.
- **F**: a seeded fault. The code reviewer changes the product code in a scratch copy under `target/`, runs the named cases there, sees them fail, and commits nothing.

Counts: 52 A, 5 U, 4 R, 3 C, 3 F.

## What an acceptance case may check

- A case that runs against the stub compares no text that only the model of the stub gives. A message of an error of the stub is never a literal of this document: it is `msg`, the message of the answer that the same request gets from the same server (below). A message that the case itself seeded, such as the finding of an unreadable path, is compared whole (155, F3).
- No case rests on what 159 (design review 1, F2), 151 (FS2), 155 (F2), 156 (F2) or 158 (FS2) name as the stub’s own: not the status in an answer of a start, not a second start, not the interval of a run, not the value of a slack constant, not the entry of a folder that a seed does not state, not a finding of layer 2. Every folder-managed space that a case reloads has its folder stated in the seed.
- A literal of this document that is the text of a command for a person is the interface of this task and is compared byte for byte.

## Safety and waiting

- No case starts a daemon. The only process that a case starts is `pero run`, through `Sandbox::pero`, in the cases 47 to 52. No case names the executable, builds a `Command` of its own or sends a signal.
- No case uses the network. The only socket is the Unix socket of a `Sandbox`, in its temporary folder.
- No case sleeps and none measures time: no command of this slice waits. The waits are those of `Served::start`, of `Sandbox::run` and of `within`, which have the watchdog of the harness. The process of the cases 47 to 52 gets `PERO_TEST_CLOCK` from the sandbox, as every process of the harness does.
- No case depends on the user that runs it: a seed names the user id of the test itself, whatever it is.
- The stub reads and writes no file; every path of a seed or of a body is a text.
- Every name of a secret is made up, and no case has a value of a secret.
- Every case runs wherever the target is built, on Linux and on macOS, as any user. None is skipped.

## Conventions

The helpers are in `tests/acceptance/tests/cli/support.rs`.

- `me` is `pero_platform::current_uid()`. A name such as `team`, `sandbox`, `archive`, `demo`, `ghost`, `hello` or `REPORT_KEY` stands for the value of its base type.
- `sb` is a `Sandbox::new()`, made for its temporary folder and the path of its socket. `client` is `Client::new(sb.socket())`.
- `ME` is `Seed::new().user(me, "tester")`. `TEAM` is `ME.space(&team, ManagedBy::Folder).grant(&team, "tester", AccessLevel::Member)`.
- `stub(seed)`: `clock = ManualClock::new(t0())`, `stub = Stub::new(seed, Arc::new(clock.clone()))`, which must be `Ok`, and `Served::start(sb.socket(), SocketAccess::Owner, clock, Limits::default(), move || Commands::new(stub))` with a clone of the stub.
- `Canned` is a `Dispatch` of the target, `Clone` and `Send`, whose clones share one state. `Canned::new().answer(name, status, body)` fixes the status and the body that every request of the command `name` gets; a command without an answer gets `encode_error(&ApiError::new(ErrorCode::Internal, "nothing is canned for <name>"))`. `calls()` returns the name and the body of every request so far, in their order. `canned(c)` serves a clone of it as `stub` serves a stub.
- “Requests: `[(name, J), …]`” means: `calls()` has exactly these entries in this order, and each body, read as JSON, equals the value of the text `J`; a body of zero bytes counts as `{}`.
- A *body* of this document is a JSON text; inside a body, `\n`, `\\` and `\u001b` are escapes of JSON. A case whose body is meant to read asserts first that `decode_response::<C>(200, body)` is `Ok` for the command `C` of the body.
- A *text* of this document is what a command writes. Inside a text every character is itself: `\u{1b}` is six characters, the first a backslash. Every line of a text ends with a line feed, the last one too.
- `call(f, args)` runs `f(args, &client, &mut out)` inside `within("the command", …)` on a test of the flavor `local`, where `out` keeps the bytes and counts the calls of `write`. It gives the result, the bytes as a text, and the number of writes. “→ `Ok`, text `X`” also means one write, or none when `X` is empty. “→ `Err(e)`, nothing written” means an empty text and no write.
- `parse::<A>(args)` is `Line::<A>::try_parse_from(args).map(|line| line.args)`, with `#[derive(clap::Parser)] #[command(name = "pero", no_binary_name = true)] struct Line<A: clap::Args> { #[command(flatten)] args: A }`. “Refused” means: an `Err` whose `exit_code()` is 2 and whose `use_stderr()` is true.
- `L(e)` is the text of `e` followed, for every source in turn, by `: ` and its text (5.2).
- `msg(name, J)` is the message of the error that `http_request(sb.socket(), "POST", &command_path(name), &[], J)` is answered with: the status is not 200, and the body reads as an `ErrorBody`.
- `S` is `/srv/pero/spaces/team` and `A` is `/srv/pero/spaces/archive`. `root(file)` is the path without its last two names.
- `rec(space, workflow, version, text, file)` is `AcceptedWorkflow { format: FormatVersion::V1, space, workflow, version, hash: ContentHash::of(text.as_bytes()), accepted_at: t0(), accepted_by: Actor::User { name: "tester" }, through: AcceptedThrough::Reload, source_root: Some(root(file)), source_file: Some(file) }`.
- `E1` is the text of 155 that names `report-eu` and nothing of a space: `"format: 1\nname: report-eu\nsteps:\n  - id: report\n    run: uv run report.py --region eu\n    timeout: 5m\n"`. `HELLO` is the text of 020: `"format: 1\nname: hello\nsteps:\n  - id: hello\n    run: echo hello > hello.txt\n    timeout: 1m\n"`.
- `VERSION` is `pero_api::cli::VERSION`. `OTHER` is the body `{"version":"9.9.9-other","steps":{"limit":8,"running":0,"waiting":0},"spaces":[],"added_later":true}`, which names a version and does not read as a `DaemonStatus`. `SAME` is the body `{"version":"<VERSION>","steps":{"limit":8,"running":0,"waiting":0},"spaces":[]}`. `TAIL` is the text `: the daemon has the version 9.9.9-other and this pero has the version <VERSION>, so the daemon has to be restarted`.
- `BAD` is the body `{"files":[],"added_later":true}`, and `M` is the text of `decode_response::<DaemonReloadRequest>(200, BAD).unwrap_err()`.

The widths of the tables below were computed by the rule of 5.4 for this design. Where a text of this document and the rule disagree, the rule holds and the difference is a fault of this document.

## Arguments (A)

| # | Action | Expected | Statement |
| --- | --- | --- | --- |
| 1 | `parse::<StatusArgs>` of `[]`, and of `["--json"]` | `Ok` with `output.json` false, and true | G6, 5.1 |
| 2 | `parse::<StatusArgs>` of `["extra"]`, `["--json", "--json"]`, `["--json=true"]`, `["--jsn"]` | Each refused | G6, G7 |
| 3 | `parse::<ReloadArgs>` of `[]`, `["team"]`, `["team", "--json"]`, `["--json", "team"]` | `Ok`: no space and false; `team` and false; `team` and true; `team` and true | G6, 5.1 |
| 4 | `parse::<ReloadArgs>` of `["team", "other"]` and of `["Not A Space"]`; `parse::<SecretsArgs>` and `parse::<VarsArgs>` of `[]` and of `["team", "other"]` | Each refused | G7 |
| 5 | `parse::<SecretsArgs>` and `parse::<VarsArgs>` of `["team"]` and of `["--json", "team"]`; `parse::<RunArgs>` of `["demo", "hello"]`, of `["demo", "hello", "--json"]`, and of `["demo"]` | `Ok` with `team` and false, and with `team` and true; `Ok` with `demo`, `hello` and false, then true; the last refused. (Text of 167: from the merge of 167 the literal of `RunArgs` that the case compares with has one more line, `params: pero_api::cli::ParamArgs::default(),`, added through design review 1 of 167; the command lines and the expected values are unchanged.) | G6, 5.1, RN1 |
| 6 | `parse` of `["--help"]` for each of the five argument types | `Err` whose `exit_code()` is 0 and whose rendered text holds `--json` | G7 |

## `pero status` (A)

**7.** `stub(TEAM)`. `call(status, parse(&[]))` → `Ok`, and the text is these five lines, where line 1 ends with `DEFAULT_VERSION` of the stub and line 2 holds the three numbers of `DEFAULT_STEPS`, which the case formats from the constants (ST1, ST2, 5.5, 5.4):

```
daemon version <DEFAULT_VERSION>
steps: limit <limit>, running <running>, waiting <waiting>

SPACE  LEVEL   MANAGED BY  PARENT  TIMEZONE  SCHEDULES
team   member  folder      -       UTC       on
```

**8.** `canned` with `daemon_status` → 200 and this body:

```json
{"version":"0.9.0-test","steps":{"limit":8,"running":2,"waiting":1},"spaces":[{"space":"sandbox","level":"member","managed_by":"api","parent":"team","timezone":"UTC","schedules_on":false,"pools":{}},{"space":"team","level":"administrator","managed_by":"folder","timezone":"Europe/Berlin","schedules_on":true,"pools":{"db":{"limit":2,"running":1,"waiting":3},"gpu":{"limit":1,"running":0,"waiting":0}}}]}
```

`call(status, parse(&[]))` → `Ok`, text (the widths of the first table are 7, 13, 10, 6 and 13, of the second 5, 4, 5 and 7) (ST2, 5.5, 5.4):

```
daemon version 0.9.0-test
steps: limit 8, running 2, waiting 1

SPACE    LEVEL          MANAGED BY  PARENT  TIMEZONE       SCHEDULES
sandbox  member         api         team    UTC            off
team     administrator  folder      -       Europe/Berlin  on

SPACE  POOL  LIMIT  RUNNING  WAITING
team   db    2      1        3
team   gpu   1      0        0
```

**9.** `canned` with `daemon_status` → 200 `{"version":"0.9.0-test","steps":{"limit":8,"running":0,"waiting":0},"spaces":[]}`. `call(status, parse(&[]))` → `Ok`, text (5.5, point 3):

```
daemon version 0.9.0-test
steps: limit 8, running 0, waiting 0
spaces: none
```

**10.** The server of case 8. `call(status, parse(&["--json"]))` → `Ok`, and the text is the body of case 8 followed by one line feed. Read with `serde_json`, it equals the body (G4, ST2, 5.4).

**11.** `canned` with `daemon_status` → 200 and this body, whose time zone holds the character U+001B:

```json
{"version":"0.9.0","steps":{"limit":8,"running":0,"waiting":0},"spaces":[{"space":"team","level":"member","managed_by":"folder","timezone":"Mars/\u001b[31mOlympus","schedules_on":true,"pools":{}},{"space":"zeta","level":"reader","managed_by":"api","timezone":"UTC","schedules_on":true,"pools":{}}]}
```

`call(status, parse(&[]))` → `Ok`, text (the widths are 5, 6, 10, 6 and 22: the escape counts as the six characters that are written), and the text holds no character U+001B (G3, 5.4):

```
daemon version 0.9.0
steps: limit 8, running 0, waiting 0

SPACE  LEVEL   MANAGED BY  PARENT  TIMEZONE                SCHEDULES
team   member  folder      -       Mars/\u{1b}[31mOlympus  on
zeta   reader  api         -       UTC                     on
```

With `["--json"]` → `Ok`, and the text is the body followed by one line feed.

**12.** `stub(Seed::new())`: the seed has no user. `call(status, parse(&[]))` → `Err(e)`, nothing written; `e` is `CliError::Client(ClientError::Response(ResponseError::Api(_)))` and `L(e)` equals `msg("daemon_status", "{}")` (E2, G2).

**13.** Nothing serves the socket of `sb`. For each of `status` with `[]`, `reload` with `[]`, `secrets` with `["team"]` and `vars` with `["team"]`: → `Err(e)`, nothing written; `e` is `CliError::Client(ClientError::Connect { .. })`, and `L(e)` starts with `cannot connect to the daemon on the socket `, the path of the socket and `: ` (E1, G2).

**14.** The server of case 9. After `call(status, parse(&[]))`: requests `[("daemon_status", {})]` (ST1).

## `pero secrets` and `pero vars` (A)

Case 20 has a body of its own and follows the table.

| # | Server | Action | Expected | Statement |
| --- | --- | --- | --- | --- |
| 15 | `stub(TEAM.secret(&team, REPORT_KEY).secret(&team, API_TOKEN))` | `call(secrets, parse(&["team"]))` | `Ok`, the text is the two lines `API_TOKEN` and `REPORT_KEY` | SE1, 5.6 |
| 16 | `stub(TEAM)` | `call(secrets, parse(&["team"]))`, and `call(vars, parse(&["team"]))` | Each `Ok`, the text is empty, no write | SE1, VA1, G2 |
| 17 | The server of case 15, then that of case 16 | `call(secrets, parse(&["team", "--json"]))` | `Ok`, the text is the line `{"space":"team","secrets":["API_TOKEN","REPORT_KEY"]}`; on the second server the line `{"space":"team","secrets":[]}` | G4, SE1 |
| 18 | `stub(TEAM)` | `call(secrets, parse(&["ghost"]))`, and `call(vars, parse(&["ghost"]))` | Each `Err(e)`, nothing written; `L(e)` equals `msg("secret_names", {"space":"ghost"})`, and `msg("space_vars", {"space":"ghost"})` | E2 |
| 19 | `stub(TEAM.var(&team, NIGHTLY_BUCKET, "nightly-exports").var(&team, REGION, "eu"))` | `call(vars, parse(&["team"]))`, then with `["team", "--json"]` | `Ok`, the text is the two lines `NIGHTLY_BUCKET=nightly-exports` and `REGION=eu`; then the line `{"space":"team","vars":{"NIGHTLY_BUCKET":"nightly-exports","REGION":"eu"}}` | VA1, 5.6, G4 |
| 21 | `stub(TEAM)` | `call(vars, parse(&["team", "--json"]))` | `Ok`, the text is the line `{"space":"team","vars":{}}` | G4, VA1 |
| 22 | `canned` with `secret_names` → 200 `{"space":"team","secrets":[]}` and `space_vars` → 200 `{"space":"team","vars":{}}` | `call(secrets, parse(&["team"]))`, then `call(vars, parse(&["team"]))` | Requests `[("secret_names", {"space":"team"}), ("space_vars", {"space":"team"})]` | SE1, VA1 |

**20.** `canned` with `space_vars` → 200 and this body, whose values hold a line feed, U+001B, U+009B, U+2028, U+202E and a backslash:

```json
{"space":"team","vars":{"BANNER":"line one\nline two\u001b[0m","EDGE":"a\u009bb\u2028c\u202ed","PLAIN":"a=b \\ c"}}
```

`call(vars, parse(&["team"]))` → `Ok`, text (three lines; no unsafe character but the three line feeds that end them) (G3, 5.4, 5.6):

```
BANNER=line one\nline two\u{1b}[0m
EDGE=a\u{9b}b\u{2028}c\u{202e}d
PLAIN=a=b \ c
```

The case also calls `pero_api::cli::safe_text` with each of the three values of the body, as `serde_json` reads them, and gets the part of its line behind the first `=` (5.1, 5.4).

With `["team", "--json"]` → `Ok`, and the text is the body, character for character as it is written above, followed by one line feed: it holds none of the five unsafe characters, and read with `serde_json` it equals the body (G4, 5.4).

## `pero reload` with a `Dispatch` of the case (A)

**23.** The case of the board line. `canned` with `daemon_reload` → 200 and this body (one line; it is broken here after each entry):

```json
{"files":[
{"space":"team","workflow":"legacy","outcome":"removed","version":2,"findings":[]},
{"space":"team","file":"/srv/pero/spaces/team/portal/pero/nightly.yaml","workflow":"nightly","outcome":"accepted","version":3,"findings":[]},
{"space":"team","file":"/srv/pero/spaces/team/portal/pero/old.yaml","workflow":"old","outcome":"removed","version":7,"findings":[]},
{"space":"team","file":"/srv/pero/spaces/team/portal/pero/report.yaml","workflow":"report","outcome":"rejected","version":5,"findings":[{"layer":"environment","step":"report","message":"the secret REPORT_KEY is not defined in the space team"},{"layer":"environment","message":"the pool db is not defined in the space team"}]},
{"space":"team","file":"/srv/pero/spaces/team/vendor","outcome":"rejected","findings":[{"layer":"file","message":"cannot read /srv/pero/spaces/team/vendor: permission denied"}]}
]}
```

The case asserts that the body reads and that `DaemonReloadResponse::new` of its entries equals it, so it is an answer in the order of the contract, with the entry without `file` first. `call(reload, parse(&[]))` → `Err(CliError::Rejected { rejected: 2, entries: 5 })`, `L` of it is `the reload has rejected entries: 2 of 5`, one write, and the text is (RL2, RL3, RL4, RL8, 5.7):

```
removed   team  (no file)  workflow legacy, last version 2
accepted  team  /srv/pero/spaces/team/portal/pero/nightly.yaml  workflow nightly, version 3
removed   team  /srv/pero/spaces/team/portal/pero/old.yaml  workflow old, last version 7
rejected  team  /srv/pero/spaces/team/portal/pero/report.yaml  workflow report, version 5 stays
    report: the secret REPORT_KEY is not defined in the space team
    the pool db is not defined in the space team
rejected  team  /srv/pero/spaces/team/vendor
    cannot read /srv/pero/spaces/team/vendor: permission denied
1 accepted, 2 rejected, 2 removed
```

Requests: `[("daemon_reload", {})]`.

**24.** An entry without `file`, of the other outcomes. `canned` with `daemon_reload` → 200 and:

```json
{"files":[
{"space":"team","workflow":"alpha","outcome":"accepted","version":1,"findings":[]},
{"space":"team","outcome":"rejected","findings":[{"layer":"file","message":"the record of a workflow names no file"}]},
{"space":"team","workflow":"beta","outcome":"rejected","findings":[]},
{"space":"team","outcome":"removed","findings":[]}
]}
```

`call(reload, parse(&[]))` → `Err(CliError::Rejected { rejected: 2, entries: 4 })`, and the text is (RL3, 5.7; no line has an empty place, and the last entry line ends after `(no file)`):

```
accepted  team  (no file)  workflow alpha, version 1
rejected  team  (no file)
    the record of a workflow names no file
rejected  team  (no file)  workflow beta, no accepted version
removed   team  (no file)
1 accepted, 2 rejected, 1 removed
```

**25.** The server of case 23. `call(reload, parse(&["--json"]))` → `Err(CliError::Rejected { rejected: 2, entries: 5 })`, one write, and the text is the body of case 23 on one line, without the line breaks that this document added, followed by one line feed. Requests: `[("daemon_reload", {})]` (RL6, RL8, G4).

**26.** `canned` with `daemon_reload` → 200 and this body, whose path holds U+001B and whose message holds a line feed, U+009B and U+202E:

```json
{"files":[{"space":"team","file":"/srv/pero/spaces/team/a\u001b[2Jb/pero/x.yaml","outcome":"rejected","findings":[{"layer":"file","message":"cannot read: first line\nsecond line \u009b31m\u202e"}]}]}
```

`call(reload, parse(&[]))` → `Err(CliError::Rejected { rejected: 1, entries: 1 })`, and the text is these three lines, with no unsafe character but their three line feeds (G3, 5.4, 023):

```
rejected  team  /srv/pero/spaces/team/a\u{1b}[2Jb/pero/x.yaml
    cannot read: first line\nsecond line \u{9b}31m\u{202e}
0 accepted, 1 rejected, 0 removed
```

With `["--json"]` → the same error, and the text is the body, character for character as it is written above, followed by one line feed.

**27.** Two entries of one file. With `F` for `/srv/pero/spaces/team/portal/pero/nightly.yaml`, `canned` with `daemon_reload` → 200 `{"files":[{"space":"team","file":"F","workflow":"nightly","outcome":"accepted","version":3,"findings":[]},{"space":"team","file":"F","workflow":"report-eu","outcome":"removed","version":1,"findings":[]}]}`. `call(reload, parse(&[]))` → `Ok`, and the text is the three lines `accepted  team  F  workflow nightly, version 3`, `removed   team  F  workflow report-eu, last version 1` and `1 accepted, 0 rejected, 1 removed`. A second server with the two entries in the other order gives the first two lines in the other order (RL2, 016).

## `pero reload` against the stub (A)

| # | Seed | Action | Expected | Statement |
| --- | --- | --- | --- | --- |
| 28 | `TEAM.folder(&team, FolderSeed::new(S).file("S/portal/pero/report-eu.yaml", E1))` | `call(reload, parse(&[]))`, twice | First: `Ok`, the text is `accepted  team  /srv/pero/spaces/team/portal/pero/report-eu.yaml  workflow report-eu, version 1` and `1 accepted, 0 rejected, 0 removed`. Second: `Ok`, the text is the line `nothing changed: every workflow file of the reloaded spaces is accepted as it is` | RL1, RL2, RL4, RL5, RL7 |
| 29 | `TEAM.folder(&team, FolderSeed::new(S).unreadable("S/vendor", ["cannot read /srv/pero/spaces/team/vendor: permission denied"]))` | `call(reload, parse(&["team"]))` | `Err(CliError::Rejected { rejected: 1, entries: 1 })`; the text is `rejected  team  /srv/pero/spaces/team/vendor`, then four spaces and the seeded message, then `0 accepted, 1 rejected, 0 removed` | RL2, RL8, 023 |
| 30 | `TEAM.folder(&team, FolderSeed::new(S).cannot_be_read(["cannot list /srv/pero/spaces/team: no such file or directory", "the sources of the space cannot be found under /srv/pero/spaces/team"]))` | `call(reload, parse(&[]))`, twice | Each time `Err(CliError::Rejected { rejected: 1, entries: 1 })`; the text is `rejected  team  /srv/pero/spaces/team`, then the two seeded messages in their order, each after four spaces, then `0 accepted, 1 rejected, 0 removed` | RL2, RL8, 023 |
| 31 | `TEAM.workflow(rec(team, report-eu, 1, E1, "S/portal/pero/report-eu.yaml"), E1).folder(&team, FolderSeed::new(S))` | `call(reload, parse(&[]))` | `Ok`; the text is `removed   team  /srv/pero/spaces/team/portal/pero/report-eu.yaml  workflow report-eu, last version 1` and `0 accepted, 0 rejected, 1 removed` | RL2, RL7, 5.7 |
| 32 | `ME.space(&sandbox, ManagedBy::Api).grant(&sandbox, "tester", AccessLevel::Member)` | `call(reload, parse(&["sandbox"]))` | `Ok`; the text is the line `no space was reloaded: the space sandbox is not managed through its folder` | RL5, RL7, 5.7 |
| 33 | The seed of case 32 | `call(reload, parse(&[]))` | `Ok`; the text is the line `no space was reloaded: you are a member of no space that is managed through its folder` | RL5, RL7, 5.7 |
| 34 | `TEAM`, and the space `archive`, folder-managed, with `tester` as a member; the folder of `team` as in case 28, and `.folder(&archive, FolderSeed::new(A).file("A/main/pero/report-eu.yaml", E1))` | `call(reload, parse(&["team"]))`, then `call(reload, parse(&[]))` | First: `Ok`, the two lines of case 28. Second: `Ok`, `accepted  archive  /srv/pero/spaces/archive/main/pero/report-eu.yaml  workflow report-eu, version 1` and `1 accepted, 0 rejected, 0 removed` | RL1 |
| 35 | The seed of case 28 | `call(reload, parse(&["ghost"]))` | `Err(e)`, nothing written; `L(e)` equals `msg("daemon_reload", {"space":"ghost"})` | E2, G2 |
| 36 | `ME.space(&team, ManagedBy::Folder).grant(&team, "tester", AccessLevel::Reader).folder(&team, FolderSeed::new(S))` | `call(reload, parse(&["team"]))` | `Err(e)`, nothing written; `L(e)` equals `msg("daemon_reload", {"space":"team"})` | E2 |

In the cases 28 to 34 a path written `S/…` or `A/…` is the full text, as in 155.

## `pero reload`: its requests and an answer without entries (A)

`ONE` is the body `{"version":"0.9.0-test","steps":{"limit":8,"running":0,"waiting":0},"spaces":[{"space":"team","level":"member","managed_by":"folder","timezone":"UTC","schedules_on":true,"pools":{}}]}`. `NONE` is the body `{"files":[]}`.

| # | Server | Action | Expected | Statement |
| --- | --- | --- | --- | --- |
| 37 | `canned` with `daemon_reload` → 200 `NONE` and `daemon_status` → 200 `ONE` | (a) `call(reload, parse(&[]))`; (b) on a new server of the same kind, `call(reload, parse(&["team"]))`; (c) on a new one, `call(reload, parse(&["--json"]))` | (a) `Ok`, the line `nothing changed: every workflow file of the reloaded spaces is accepted as it is`, requests `[("daemon_reload", {}), ("daemon_status", {})]`. (b) the same line, requests `[("daemon_reload", {"space":"team"}), ("daemon_status", {})]`. (c) `Ok`, the text is the line `{"files":[]}`, requests `[("daemon_reload", {})]` | RL1, RL5, RL6 |
| 38 | `canned` with `daemon_reload` → 200 `NONE` and `daemon_status` → `encode_error(&ApiError::new(ErrorCode::Internal, "the status cannot be read"))` | `call(reload, parse(&[]))` | `Err(e)`, nothing written; `L(e)` is `the status cannot be read`; requests `[("daemon_reload", {}), ("daemon_status", {})]` | RL5, E2, V2 |
| 39 | `canned` with `daemon_reload` → 200 `NONE` and `daemon_status` → 200 with `ONE` changed in two ways: the level of `team` is `reader`, and a second space `sandbox` is `member` and `api` | (a) `call(reload, parse(&[]))`; (b) on a new server of the same kind, `call(reload, parse(&["team"]))` | (a) `Ok`, the line `no space was reloaded: you are a member of no space that is managed through its folder`. (b) `Ok`, the line `no space was reloaded: the space team is not managed through its folder` | RL5, 5.7 |

Case 39 (b) is an answer that no daemon gives, since a reader is refused a reload of the space; it holds the rule of 5.7 for `R` as it is written.

## The version of the daemon (A)

Every case serves `canned`. “`reload`” is `call(reload, parse(&[]))`.

| # | Answers | Action | Expected | Statement |
| --- | --- | --- | --- | --- |
| 40 | `daemon_reload` → 200 `BAD`; `daemon_status` → 200 `OTHER` | `reload` | `Err(CliError::OtherVersion { daemon, client, .. })` with `daemon` equal to `9.9.9-other` and `client` equal to `VERSION`; `L` of it is `M` followed by `TAIL`; nothing written; requests `[("daemon_reload", {}), ("daemon_status", {})]` | V1, V2, V3, 5.2 |
| 41 | `daemon_reload` → 200 `BAD`; `daemon_status` → 200 `SAME` | `reload` | `Err(CliError::Unreadable { .. })`; `L` of it is `M`, and it holds the text of the `serde_json` error once; the same two requests | V4, 5.2 |
| 42 | `daemon_reload` → `encode_error(&ApiError::new(code, "the request was refused"))`, for `code` in `unknown_command` and `bad_request`; `daemon_status` → 200 `OTHER` | `reload`, once for each code | `Err(CliError::OtherVersion { .. })`; `L` of it is `the request was refused` followed by `TAIL`; two requests | V2, V3 |
| 43 | As case 42, with `daemon_status` → 200 `SAME` | `reload`, once for each code | `Err(CliError::Client(ClientError::Response(ResponseError::Api(error))))` with that code; `L` of it is `the request was refused`; two requests | V4, E2 |
| 44 | `daemon_reload` → `encode_error(&ApiError::new(code, "the request was refused"))`, for `code` in `unauthenticated`, `forbidden`, `not_found`, `method_not_allowed`, `conflict`, `too_large`, `invalid`, `internal` and `unavailable`; `daemon_status` → 200 `OTHER` | `reload`, once for each code | `Err(CliError::Client(ClientError::Response(ResponseError::Api(error))))` with that code; `L` of it is `the request was refused`; requests `[("daemon_reload", {})]` and no other | E2, V2 |
| 45 | (a) `daemon_reload` → 200 `BAD` and nothing for `daemon_status`; (b) `daemon_reload` → 200 `BAD` and `daemon_status` → 200 `{"steps":{}}`; (c) `daemon_reload` → 503 with the three bytes `xyz`, and `daemon_status` → 200 `SAME` | `reload`, on each | Each `Err(CliError::Unreadable { .. })`; `L` of it is `M` in (a) and (b), and in (c) the text of `decode_response::<DaemonReloadRequest>(503, b"xyz").unwrap_err()`; two requests each | V1, V4 |
| 46 | `daemon_status` → 200 `OTHER`; `secret_names` → 200 `{"space":"team","secrets":[],"added_later":true}`; `space_vars` → 200 `{"space":"team","vars":{},"added_later":true}` | `call(status, parse(&[]))`, `call(secrets, parse(&["team"]))`, `call(vars, parse(&["team"]))`, each on a server of its own | Each `Err(CliError::OtherVersion { .. })`, nothing written; `L` of it is the text of the `decode_response` error of that command for that body, followed by `TAIL`. The requests of the first are `[("daemon_status", {}), ("daemon_status", {})]`, of the second `[("secret_names", {"space":"team"}), ("daemon_status", {})]`, of the third `[("space_vars", {"space":"team"}), ("daemon_status", {})]` | V5 |

## `pero run` as a process (A)

`RUN` is the seed `ME.space(&demo, ManagedBy::Folder).grant(&demo, "tester", AccessLevel::Member).workflow(rec(demo, hello, 1, HELLO, "/srv/pero/spaces/demo/main/pero/hello.yaml"), HELLO)`. `out` is the `Output` of `sb.pero(args)`. `listed` is the list of runs that `http_request` of `run_list` with `{"space":"demo","workflow":"hello"}` returns, read with `decode_response::<RunListRequest>`.

| # | Server | Action | Expected | Statement |
| --- | --- | --- | --- | --- |
| 47 | `stub(RUN)` | `sb.pero(&["run", "demo", "hello", "--json"])` | The code is 0 and the standard error is empty. The standard output is one line. Read strictly as a `RunResponse`, its run has the space `demo` and the workflow `hello`, and the standard output equals `serde_json::to_string` of that value and a line feed. Afterwards `listed` has one run, with the same run id | RN2, G4 |
| 48 | `stub(RUN)` | `sb.pero(&["run", "demo", "hello"])` | The code is 0, the standard error is empty, and the standard output is a run id and a line feed. Afterwards `listed` has one run, with that run id | RN1 |
| 49 | `stub(RUN)` | `sb.pero(&["run", "ghost", "hello", "--json"])` | The code is 1, the standard output is empty, and the standard error is `pero: `, `msg("run_start", {"space":"ghost","workflow":"hello"})` and a line feed | E2, D7, RN3 |
| 50 | `stub(RUN)` | `sb.pero(&["run", "demo", "hello", "--json", "--json"])` | The code is 2, the standard output is empty, and the standard error holds `Usage`. Afterwards `listed` is empty | G6, G7 |
| 51 | `canned` with `run_start` → 200 `{"added_later":true}` and `daemon_status` → 200 `OTHER` | `sb.pero(&["run", "demo", "hello"])` | The code is 1, the standard output is empty, and the standard error is `pero: `, the text of `decode_response::<RunStartRequest>(200, br#"{"added_later":true}"#).unwrap_err()`, `TAIL` and a line feed. Requests `[("run_start", {"space":"demo","workflow":"hello"}), ("daemon_status", {})]` | V2, V3, RN3, 5.9 |
| 52 | none | `sb.pero(&["run", "--help"])` | The code is 0, the standard error is empty, and the standard output holds `--json` | G7 |

## Unit cases (U)

| # | What | Statement |
| --- | --- | --- |
| 53 | `S`, through `safe_text`: every character from U+0000 to U+009F one by one; U+007E and U+00A0 stay; U+2027, U+202F, U+2065 and U+206A stay; U+2028, U+2029, U+202A to U+202E and U+2066 to U+2069 are escaped in lower-case hexadecimal digits; U+000A, U+000D and U+0009 have their short escapes; a backslash, a quote and a character outside the basic plane stay; the empty text stays empty | 5.4 |
| 54 | `J`: for a value whose strings hold every unsafe character, the result holds none before its last character, ends with one line feed, and reads back as the value; U+007F becomes `\u007f` and U+202E becomes `\u202e`; a value without unsafe characters equals `serde_json::to_string` and a line feed | 5.4, G4 |
| 55 | The table: the width of a column counts characters and not bytes (a cell with `é` and one with a character outside the basic plane); no line ends with a space; a table without rows writes nothing; a table with one column writes its cells alone | 5.4 |
| 56 | A writer that refuses every write: each of the five functions, with and without `--json`, returns `CliError::Output` with the error of the writer; for a reload with a rejected entry the error is `Output` and not `Rejected`. A writer that counts: at most one write for every function and every answer of the cases above | G2, G5 |
| 57 | `Client::daemon_version` against a `Dispatch` served in the test: 200 with a version; 200 with a body that `daemon_version` refuses (a list, no member, the member twice); a status other than 200 with a body that names a version; no server on the socket. `Some` in the first and `None` in the others, with one request each time a server is there | V1 |

## Reading (R)

| # | What the code reviewer reads | Statement |
| --- | --- | --- |
| 58 | The diff of `crates/pero-api/src/client.rs` has added lines only, apart from comments, and adds the one function of 5.3 | 5.3; 020, D2 |
| 59 | The code under `crates/pero-api/src/cli` opens no file, reads no environment variable, takes no clock, starts no process, writes no log record and prints with no macro; it names nothing of `pero_api::stub` and nothing of `pero_config` | G1; 154, M2 |
| 60 | No argument type of the crate has a field, and no function a behaviour, for a feature of the list of `CLAUDE.md`, “Do not build second and third wave features” | G8 |
| 61 | No answer is retried and nothing sleeps; `Client::daemon_version` is called from one place, and at most once on every path of a command | E3, V2, V5 |

## Commands (C)

Each is run in the task worktree.

**62.** `scripts/check.sh` passes (`CLAUDE.md`, “Commands”).

**63.** `git diff --name-only main...HEAD` lists only files of section 9 of the specification, and none under `crates/pero/`, `crates/pero-api/src/stub/`, `crates/pero-api/src/server/` or `tests/acceptance/src/` (section 9, D2).

**64.** The search of 027 finds nothing in the target (section 7; 027, section 12):

```
git grep -n -E 'pero_exe|get_program|get_envs|current_exe' -- tests/acceptance/tests/cli
```

## Seeded faults (F)

Each is made in a scratch copy and never committed. The named cases must fail, and pass again without the fault.

| # | The fault | Cases that must fail | Statement |
| --- | --- | --- | --- |
| 65 | `S` returns its text unchanged | 11, 20, 26 | G3, 5.4 |
| 66 | A reload with a rejected entry returns `Ok` | 23, 24, 25, 29, 30 | RL8 |
| 67 | The check of the version is skipped: a failed request is returned as it is | 40, 42, 46, 51 | V2, V3 |
