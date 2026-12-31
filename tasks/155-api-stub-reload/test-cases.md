# 155-api-stub-reload: test cases

Design iteration 1. The statement numbers refer to `spec.md`: F1 to F4, FO1 to FO7, SC1 to SC4, SF1 to SF3 and RL1 to RL17 to its section 6, UT1 to UT6 to its section 8, and “5.3” and “5.4” to its sections. “016, B39” is a rule of `tasks/016-contracts-api-workflows-daemon/spec.md` as 023 words it; “kind B case 174” is a case of the test cases of 016 (174 to 204) or of 023 (205 to 221); “154, V4” is a statement of the specification of 154.

Kinds:

- **A**: acceptance test, written in `tests/acceptance/tests/api_stub_reload/` from the specification, before development. The folder is one new test target, `api_stub_reload`, with a `main.rs` that lists its modules and with helpers and values of its own; Cargo finds it by its folder, and no manifest changes. Cases 1 to 82 call the stub in the test process. Case 83 serves it on a socket through `Served`.
- **U**: unit test next to the code, written by the developer, in `crates/pero-api/src/tests/`.
- **C**: a command that the integration tester or the code reviewer runs in the task worktree; it changes no tracked file.
- **R**: read by the code reviewer in the local diff between main and the task branch.
- **I**: what the integration tester runs in the task worktree.

Counts: 83 A, 11 U, 5 C, 4 R, 1 I.

The 48 kind B cases that the task owes are cases of kind A here: the 46 cases with a start and files of their own are the rows 1 to 51 of the table, case 202 is case 58 and case 221 is case 59. The section “The owed cases” at the end lists them one by one. None is left to 222 alone, and none is dropped.

Every expected entry and every expected record of the table was checked against a model of the rules B38 to B41, written for this design under `target/design1-155/` and not part of the product (`notes.md`). The model ran layer 1 as `pero_workflow::check_bytes` and the rest of layer 2 as `workflow_check` of the stub of main. It also ran the three more actions of the cases 58 to 60 on every row, and the reloads of the cases 67 to 70, 82 and 83.

## What an acceptance case may check

`spec.md`, F1 to F4, in short. A case of kind A checks statements tagged *frozen* and nothing that only the model of the stub gives. It may rest on the statement tagged *default* (RL4), in its form only.

- A message of a finding of the layer `environment` is checked with `form` (below) and never compared with a text. The findings of a file that the rest of layer 2 rejects are compared with the findings that `workflow_check` of the same stub gives (`F`, below).
- A finding of a file that fails layer 1 is compared with what `pero_workflow::check_bytes` returns in the test for the same bytes, never with a text.
- A finding of an unreadable path or of a folder that cannot be read is the message that the case seeded, compared whole.
- The entry of a folder that the seed does not state (case 66) is checked for its form: no path and no message of it is compared with a text.
- No case names a text of `spec.md`, 5.3 or 5.4. A refused seed is matched by its variant and its members, never by its message. `SPACES_ROOT` is `pub(crate)` and cannot be named in this target.
- No case looks at the answer for a version without a successor, at the version of a workflow that returns after a removal, or at a paused state after a removal.
- Two answers of the stub are compared with each other only where F2 names a rule for it: the `rejected` entries of two reloads between which nothing changed (cases 58 to 60 and 66); `F`; a stub and the stub made from its snapshot (case 73); two requests that read as the same value (case 65); and, for a command other than the reload, a stub and the stub of the same seed with a folder (case 71).
- After a reload that changed the state, a case reads the state through `accepted_workflow`, `workflow_yaml` and `folder_seed` of the snapshot and through `workflow_show` and `workflow_list`. After a reload that changed nothing and after an error it compares the whole snapshot.

Cases 84 to 91, of kind U, hold what these rules leave out.

## Safety and waiting

- No test of this target starts a process: `pero` is never started, no probe is run, and no test sends a signal.
- No test uses the network. The only socket is the Unix socket of a `Sandbox`, in its temporary folder, in case 83.
- No test sleeps and none measures time. Time is a `ManualClock` that the test owns. Cases 1 to 82 wait for nothing: `call` polls the future of a call once and fails when it is pending (RL1), so none of them has a runtime and none can hang. Case 83 waits only inside `Served::start`, `Served::stop` and `http_request`, which have the watchdog of the harness.
- No test depends on the user that runs it. Cases 1 to 82 name their callers by user ids of the seed. Case 83 seeds the user id of the test itself, whatever it is, the user id 0 included.
- The code of a test and the code of the stub write and read no file, and neither looks for a folder: every path of a seed (`/srv/pero/spaces/team/…`) is a text. A `Sandbox` is made in case 83 only for its temporary folder and the path of its socket.
- No text of these cases has a `timezone`, so layer 1 reads nothing but the bytes that it is given (156, GE6), and no case depends on the time zone database of the machine. A hash is SHA-256 over the bytes of a text.
- Case 68 holds one file of 262 145 bytes in memory; nothing else is large.
- Every name of a secret is made up, and no test has a value of a secret.
- **Every case runs wherever the target is built.** No case has a condition under which it is skipped, on Linux or on macOS, as any user. A test function that walks several rows of the table asserts at its end the number of rows that it ran, and each of the cases 58 to 60 asserts the number of its rows and the list of the rows without a `rejected` entry; so no case passes by counting nothing. Should the author ever need a condition under which a case cannot run, the case fails there or writes a line that starts with `did not run` straight to standard error, as the harness does; it never returns quietly.

## Conventions

Those of 154 and 156, written again in the helpers of this target:

- `T0` is `2026-12-08T14:00:00.000Z`, `T1` is `2026-12-20T09:00:00.000Z` and `T2` is `2026-12-20T09:05:00.000Z`, as in the kind B cases.
- A name such as `team` stands for the value of its base type. `start(seed)` makes `clock = ManualClock::new(T1)` and `stub = Stub::new(seed, Arc::new(clock.clone()))`, which must be `Ok`. `at(T)` is `clock.set(T)`.
- `call(uid, name, body)` is `Commands::new(stub.clone()).dispatch(route("POST", &command_path(name)).unwrap(), &Caller::Local { uid }, body)`, polled once: a status and a body. A call that is pending at its first poll fails the test.
- “→ 200 `J`” means: the status is 200, and the body, read as JSON, equals the value of the text `J`.
- `err(code, message)` is `encode_error(&ApiError::new(code, message))`. `no_user(uid)` is `err(Unauthenticated, "no user has the user id <uid>")`. `no_space(s)` is `err(NotFound, "no space <s> is visible to the caller")`. `low(command, s, level)` is `err(Forbidden, "<command> needs the level member in the space <s>, and the caller has the level <level>")`. `no_workflow(w, s)` is `err(NotFound, "the workflow <w> has no accepted version in the space <s>")`. These are the texts of 140 and of 154, W5, which the cases of those tasks hold.
- The users, by user id: 1001 `alice`, 1002 `bob`, 1003 `carol`, 1004 `dave`, 1005 `erin`. 1999 and 0 are user ids that no seed has. A case names a caller by its name.
- `form(m)` holds for a message `m` when `m` is not empty, its first character is not an upper-case letter, it does not end with `.` and it holds no line break. `form(m, v)` holds when `form(m)` holds and `m` contains the text `v` (F3).
- `H(text)` is `ContentHash::of(text.as_bytes())`.
- `show(user, space, workflow)` is `call(uid, "workflow_show", {"space":…,"workflow":…})`, `list(user, space)` is `call(uid, "workflow_list", {"space":…})`, and `check(user, space, yaml, root)` is `call(uid, "workflow_check", {"space":…,"yaml":…,"source_root":…})`. A body is written with `serde_json`, so that the text of a file is escaped.

New in this task:

- `reload(user)` is `call(uid, "daemon_reload", "{}")`, and `reload(user, space)` is `call(uid, "daemon_reload", {"space":"<space>"})`.
- “→ files `E1`, `E2`, …” means: the status is 200, `decode_response::<DaemonReloadRequest>(status, &body)` is `Ok(answer)`, and `answer.files` has exactly these entries in this order. “→ no files” means: → 200 `{"files":[]}`.
- The paths. `S` is `/srv/pero/spaces/team`, the folder of `team`; `P` is `S/portal`, `Q` is `S/billing` and `P2` is `S/portal-eu`, three source roots. `EU` is `/srv/pero/spaces/team-eu`, the folder of `team-eu`; `A` is `/srv/pero/spaces/archive`, the folder of `archive`. `OLD` is `/srv/pero/old/team/portal`, a root outside every folder. A path written `P/pero/x.yaml` is the text `/srv/pero/spaces/team/portal/pero/x.yaml`. As texts, every path under `Q` is before `P`, `P` is before every path under `P2`, and every path under `P2` is before every path under `P/`.
- `root(path)` is the path without its last two names: `root(P/pero/x.yaml)` is `P`, `root(S/pero/nightly.yaml)` is `S`, and `root(EU/main/pero/nightly.yaml)` is `EU/main`.
- `rec(space, workflow, version, text, at, by, file)` is the record `AcceptedWorkflow { format: FormatVersion::V1, space, workflow, version, hash: H(text), accepted_at: at, accepted_by: Actor::User { name: by }, through: AcceptedThrough::Reload, source_root: Some(root(file)), source_file: Some(file) }`. A seed holds it with its text, as `.workflow(rec(…), text)`.
- An expected entry is written as in the kind B cases, and its space is `team` unless its path lies in `EU` (then `team-eu`) or in `A` (then `archive`):
  - `accepted(file, workflow, version)` is `ReloadedFile { space, file, workflow: Some(workflow), outcome: ReloadOutcome::Accepted, version: Some(version), findings: vec![] }`, compared whole;
  - `removed(file, workflow, version)` is the same with `ReloadOutcome::Removed`, compared whole;
  - `rejected(file, workflow, version; findings)` has `ReloadOutcome::Rejected`, and `–` says that the member is `None`. The space, the file, the workflow, the outcome and the version are compared with these values, and the findings as their word below says.
- The findings of a `rejected` entry:
  - `L1`: the findings equal `pero_workflow::check_bytes(bytes).findings()`, with the bytes that the folder of the case has at the path of the entry. The case asserts that they are not empty and that each has the layer `file`.
  - `F`: the findings equal `report.findings`, where `report` is what `check(bob, space, text, root(file))` answers on the same stub right before the reload, with the text that the folder has at the path of the entry: → 200, read with `decode_response::<WorkflowCheckRequest>`. The case asserts that `report.layers` is `[File, Environment]`, that the findings are not empty, that `form(m)` holds for the message of each, and that the message of at least one holds the name that the space lacks (016, B28).
  - `FU`: exactly the findings `CheckFinding { layer: CheckLayer::File, step: None, message }` for the messages of `FU(path)`, in their order, where `path` is the path of the entry.
  - `FS`: the same for the messages of `FS(folder)`, where `folder` is the path of the entry.
  - `also(p1)`, `also(p2)`, …: exactly as many findings as paths are listed, in this order. Finding `i` has the layer `environment` and no `step`, and for its message `m`, `form(m, w)` and `form(m, pi)` hold, where `w` is the workflow of the entry and `pi` the full text of the path.
- `FU(path)` is the one message `cannot read <path>: permission denied`. `FS(folder)` is the two messages `cannot list <folder>: no such file or directory` and `the sources of the space cannot be found under <folder>`, in this order. They are texts of these cases, seeded and read back; the stub has no text of its own for them.
- In a folder, `path = TEXT` is `.file(path, TEXT)`, `path = U` is `.unreadable(path, FU(path))`, “no file” is `FolderSeed::new(folder)` alone, and “cannot be read: `FS`” is `FolderSeed::new(folder).cannot_be_read(FS(folder))`. The folder of `team` is at `S`, that of `team-eu` at `EU`. *Forward*, the calls are made in the order in which the case writes them; *backward*, in the opposite order.
- The state after a reload, for one space:
  - **Unchanged**: `stub.snapshot()` equals the snapshot that the case took right before the reload.
  - `kept(w)`: `accepted_workflow(space, w)` and `workflow_yaml(space, w)` of the snapshot equal those of the snapshot before.
  - `gone(w)`: both are `None`, and `show(bob, space, w)` → `no_workflow(w, space)`.
  - `moved(w, file)`: the record equals the record before with `source_file` set to `Some(file)` and `source_root` to `Some(root(file))`; the text is the text before.
  - `new(w, v, TEXT, file)`: the record equals `rec(space, w, v, TEXT, T1, bob, file)`, with the caller and the time of the reload where a case names another caller or time; the text equals `TEXT`; and `show(bob, space, w)` → 200, read with `decode_response::<WorkflowShowRequest>`, with `yaml` equal to `TEXT` and `summary.accepted` equal to `AcceptedVersion::new(&record)`.

  Where the state is not “Unchanged”, the words name every workflow that the space has afterwards, and the case asserts that there is no other: `list(bob, space)` → 200, and the names of its `workflows` are exactly the workflows of the words `kept`, `moved` and `new`, in the order of the names.
- **As before** means that the snapshot equals the one that the case took before the call.

## Values

Every text below was put through `pero_workflow::check_bytes` by the prototype of this design; the sizes and the hashes are what it printed. Each is given as the JSON string that holds it. The texts that name `nightly` name the variable `NIGHTLY_BUCKET`, and those that name `report` name the secret `REPORT_KEY`; a space that lacks the name gives the file a finding of layer 2, and nothing else in these texts can fail layer 2 when a source root is given.

`N2`, 146 bytes, `sha256:a6ec6891330e4e176dd381f2b909eb01ee9b9b1864ae328c2dd63daac6e2d333`. It passes layer 1 and names `nightly`:

```json
"format: 1\nname: nightly\ndescription: Loads the nightly export\nvars: [NIGHTLY_BUCKET]\nsteps:\n  - id: load\n    run: uv run load.py\n    timeout: 10m\n"
```

`N3`, 182 bytes, `sha256:ff39118601f7b183cac93132c6a66afcee53660145a44fb146348b71341c848c`. It passes layer 1 and names `nightly`. Its step has the working directory `./loader`, which is a finding of layer 2 when no source root is given; so a reload that accepts `N3` has passed a root (RL10):

```json
"format: 1\nname: nightly\ndescription: Loads the nightly export, second draft\nvars: [NIGHTLY_BUCKET]\nsteps:\n  - id: load\n    workdir: ./loader\n    run: uv run load.py\n    timeout: 10m\n"
```

`N4`, 165 bytes, `sha256:acb414b747b91c464bbf38502c7c2f049ba13ea9f22a23e1d963898febf1618f`. It passes layer 1 and names `nightly`:

```json
"format: 1\nname: nightly\ndescription: Loads the nightly export, third draft\nvars: [NIGHTLY_BUCKET]\nsteps:\n  - id: load\n    run: uv run load.py --all\n    timeout: 20m\n"
```

`NP`, 194 bytes, `sha256:653cf3c0dcef28d9b553f8adab7a9dfd33634cb4c7bc5c0b59ba68405d6b675f`. It passes layer 1 and names `nightly`; its step `load` has a probe (case 70):

```json
"format: 1\nname: nightly\ndescription: Loads the nightly export, with a probe\nvars: [NIGHTLY_BUCKET]\nsteps:\n  - id: load\n    run: uv run load.py\n    timeout: 10m\n    probe: uv run load.py --check\n"
```

`R1`, 113 bytes, `sha256:d9b13e2755bf54ef1e44f0e249b43a7106243198e4a1090557d1f4a07c795b07`. It passes layer 1 and names `report`:

```json
"format: 1\nname: report\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n    secrets: [REPORT_KEY]\n"
```

`R2`, 138 bytes, `sha256:baaf24b96db921a8429ff13cdf596991691318d6430014451765802a2bf71a85`. It passes layer 1 and names `report`:

```json
"format: 1\nname: report\ndescription: Wide\nsteps:\n  - id: report\n    run: uv run report.py --wide\n    timeout: 5m\n    secrets: [REPORT_KEY]\n"
```

`E1`, 102 bytes, `sha256:ee69a1de087f590f891e0d0d553ecd7506554b4e34dbaa804a871709662a4b61`. It passes layer 1 and names `report-eu`; it names nothing of a space:

```json
"format: 1\nname: report-eu\nsteps:\n  - id: report\n    run: uv run report.py --region eu\n    timeout: 5m\n"
```

`X`, 183 bytes, `sha256:bc24953d9346cca31b00696bd6a070a0200da1bb3f8a21ce3894dea1811d1366`. It fails layer 1 with one finding: it is `N3` with a fault of the syntax after its `name`:

```json
"format: 1\nname: nightly\ndescription: Loads the nightly export, second draft\nvars: [NIGHTLY_BUCKET]\nsteps:\n  - id: load\n    workdir: ./loader\n    run: [uv run load.py\n    timeout: 10m\n"
```

`W(n)`, for `n` from 1 to 25, is the text `"format: 1\nname: w<nn>\nsteps:\n  - id: only\n    run: echo <n>\n    timeout: 1m\n"`, where `<nn>` is `n` with two digits and `<n>` is `n` as it is: `W(1)` names `w01` and has 72 bytes, `W(25)` names `w25` and has 73. Each passes layer 1 and names nothing of a space (case 69).

A case that seeds one of these texts as a file that it expects to pass layer 1 asserts nothing about that itself: a text that failed would show in the entries.

## Seeds

Every seed is built through the functions of the seed, never as a literal.

**The starts** of the table, as the kind B cases define them. Each is a list of records with their texts:

| Start | Records |
| --- | --- |
| none | no workflow |
| S1 | `rec(team, nightly, 2, N2, T0, alice, P/pero/nightly.yaml)` |
| S2 | S1, and `rec(team, report, 5, R1, T0, alice, P/pero/report.yaml)` |
| S3 | S1, and `rec(team, report-eu, 1, E1, T1, bob, P/pero/nightly.yaml)`: two records with one `source_file`, the state that kind B case 196 ends in |
| S5 | S1, and `rec(team, report, 5, R1, T0, alice, Q/pero/report.yaml)` |
| S6 | S1, and `rec(team, report, 5, R1, T0, alice, P2/pero/report.yaml)` |
| S7 | `rec(team, nightly, 2, N2, T0, alice, OLD/pero/nightly.yaml)`: a record whose file and root lie outside `S` |
| S9 | S1 with `source_root` set to `Some(OLD)`: the file of the record is `P/pero/nightly.yaml`, and its root is another one |

S4 of 016 and the end of kind B case 215 are not seeded: the rows that start there start “after” the row that ends there.

**`ROW`**, the seed of a row of the table:

- the users 1001 `alice`, 1002 `bob` and 1003 `carol`; no administrator;
- the space `team`, managed through its folder, with `alice`, `bob` and `carol` as members;
- in `team` the own variable `NIGHTLY_BUCKET`, with the value `nightly-exports`, and the own secret `REPORT_KEY`, each unless the column “Lacks” names it;
- the records and the texts of the start;
- `.folder(team, …)` with the folder of the row, built forward.

A row that names two spaces adds the space `team-eu`, managed through its folder, with the parent `team`, the same three members, an own variable `NIGHTLY_BUCKET` and an own secret `REPORT_KEY`, the records of its start and its folder.

**`GOOD`** is `ROW` of row 1: S1, and the folder `FolderSeed::new(S).file(P/pero/nightly.yaml, N2)`.

**`ACCESS`**, for the cases 61 to 65 and 71:

- the users 1001 `alice`, 1002 `bob`, 1003 `carol`, 1004 `dave` and 1005 `erin`; `carol` is an administrator (`.administrator("carol")`);
- three spaces, with these levels:

  | | `team` (folder) | `archive` (folder) | `sandbox` (API, child of `team`) |
  | --- | --- | --- | --- |
  | `alice` | member | none | none |
  | `bob` | member | reader | member |
  | `carol` | administrator | administrator | administrator |
  | `dave` | none | none | none |
  | `erin` | reader | reader | none |

- in `team` the own variable `NIGHTLY_BUCKET` and the own secret `REPORT_KEY`; in `archive` the own secret `REPORT_KEY`;
- in `team` the record of S1 with `N2`. In `sandbox` the record `AR` with `R1`, where `AR` is `AcceptedWorkflow { format: FormatVersion::V1, space: sandbox, workflow: report, version: 4, hash: H(R1), accepted_at: T0, accepted_by: Actor::User { name: "bob" }, through: AcceptedThrough::Apply, source_root: None, source_file: None }`. In `archive` no workflow;
- `.folder(team, FolderSeed::new(S).file(P/pero/nightly.yaml, N3))` and `.folder(archive, FolderSeed::new(A).file(A/pero/report.yaml, R1))`. So a reload of `team` accepts version 3 of `nightly`, and a reload of `archive` accepts version 1 of `report`, whose root is the folder of the space itself.

**`PLAIN`**, for the cases 66 and 81: the users 1001 `alice` and 1003 `carol`, with `carol` as an administrator; the spaces `team` and `archive`, managed through their folders, and `sandbox`, API-managed; `alice` as a member of `team`; and in `team` the record `AW0` with `N2`, where `AW0` is `rec(team, nightly, 2, N2, T0, alice, P/pero/nightly.yaml)` with `source_root` and `source_file` set to `None`, the form that the records of the seeds of 154 have. No call of `folder`.

## The table of the reloads

**1 to 57 (A; RL3, RL5 to RL11, RL14, RL15; the statements of each row are in “The statements, case by case”).** Each row is one case. A row is run like this, with its folders built forward:

1. `start(ROW)` of the row. A row whose start is “after row n” runs the steps 1 and 3 of row n first, without the checks of that row, and then calls `stub.set_folder(team, folder)` with its own folder, which must return `Ok(())`. Its column “Lacks” is that of row n.
2. The case takes the snapshot, and for every expected entry with `F` the report of `check`.
3. `reload(bob, team)`; in a row that names two spaces, `reload(bob)`. The clock stands at `T1`.
4. → files, the entries of the column “Expected entries”.
5. The state of the column “State afterwards”, for each space of the row.
6. `stub.snapshot().folder_seed(space)` equals the folder that the row gave, for each space of the row: a reload changes no folder (RL15).

The column “Owed” names the kind B case that the row is, and `–` there says that the row is a case of this task alone. “Lacks” names what the space `team` lacks of its variable and its secret, and `–` says that it lacks neither. “None” as the expected entries says that the answer has no entry: → no files. A row that names two spaces gives the start, the folder and the state of each.

The author is free to write one test function for a row or for a group of rows; the name of the function or the message of a failure names the row, and a function that walks several rows asserts their number at its end.

| # | Owed | Start | Lacks | Folder | Expected entries | State afterwards |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 174 | S1 | – | `P/pero/nightly.yaml` = `N2` | None | Unchanged |
| 2 | 175 | S1 | – | `P/pero/nightly.yaml` = `N3` | `accepted(P/pero/nightly.yaml, nightly, 3)` | `new(nightly, 3, N3, P/pero/nightly.yaml)` |
| 3 | 176 | S1 | `NIGHTLY_BUCKET` | `P/pero/nightly.yaml` = `N3` | `rejected(P/pero/nightly.yaml, nightly, 2; F)` | Unchanged |
| 4 | 177 | S1 | – | `P/pero/nightly.yaml` = `X`; `Q/pero/invoices.yaml` = `X` | `rejected(Q/pero/invoices.yaml, –, –; L1)`, `rejected(P/pero/nightly.yaml, nightly, 2; L1)` | Unchanged |
| 5 | 178 | S1 | – | no file | `removed(P/pero/nightly.yaml, nightly, 2)` | `gone(nightly)` |
| 6 | 179 | S1 | – | `P/pero/nightly.yaml` = `N3`; `P/pero/nightly-copy.yaml` = `N4` | `rejected(P/pero/nightly-copy.yaml, nightly, 2; also(P/pero/nightly.yaml))`, `rejected(P/pero/nightly.yaml, nightly, 2; also(P/pero/nightly-copy.yaml))` | Unchanged |
| 7 | 180 | S1 | – | `P/pero/nightly.yaml` = `N2`; `Q/pero/nightly.yaml` = `N2` | `rejected(Q/pero/nightly.yaml, nightly, 2; also(P/pero/nightly.yaml))`, `rejected(P/pero/nightly.yaml, nightly, 2; also(Q/pero/nightly.yaml))` | Unchanged |
| 8 | 181 | S1 | `REPORT_KEY` | `P/pero/nightly.yaml` = `N2`; `P/pero/a.yaml` = `R1`; `P/pero/b.yaml` = `R1`; `Q/pero/a.yaml` = `R2` | `rejected(Q/pero/a.yaml, report, –; also(P/pero/a.yaml), also(P/pero/b.yaml))`, `rejected(P/pero/a.yaml, report, –; also(Q/pero/a.yaml), also(P/pero/b.yaml))`, `rejected(P/pero/b.yaml, report, –; also(Q/pero/a.yaml), also(P/pero/a.yaml))` | Unchanged |
| 9 | 182 | S1 | – | `P/pero/nightly.yaml` = `N3`; `P/pero/nightly-copy.yaml` = `X` | `rejected(P/pero/nightly-copy.yaml, –, –; L1)`, `accepted(P/pero/nightly.yaml, nightly, 3)` | `new(nightly, 3, N3, P/pero/nightly.yaml)` |
| 10 | 183 | S1 | – | `P/pero/night.yaml` = `N2` | None | `moved(nightly, P/pero/night.yaml)` |
| 11 | 184 | S1 | – | `Q/pero/nightly.yaml` = `N2` | None | `moved(nightly, Q/pero/nightly.yaml)` |
| 12 | 185 | S1 | `NIGHTLY_BUCKET` | `Q/pero/nightly.yaml` = `N2` | `rejected(Q/pero/nightly.yaml, nightly, 2; F)` | Unchanged |
| 13 | 186 | S1 | – | `Q/pero/night.yaml` = `N3` | `accepted(Q/pero/night.yaml, nightly, 3)` | `new(nightly, 3, N3, Q/pero/night.yaml)` |
| 14 | 187 | S1 | `NIGHTLY_BUCKET` | `P/pero/night.yaml` = `N3` | `rejected(P/pero/night.yaml, nightly, 2; F)` | Unchanged |
| 15 | 188 | S1 | – | `P/pero/night.yaml` = `X` | `rejected(P/pero/night.yaml, –, –; L1)`, `removed(P/pero/nightly.yaml, nightly, 2)` | `gone(nightly)` |
| 16 | 189 | S1 | – | `P/pero/a.yaml` = `N3`; `Q/pero/b.yaml` = `N2` | `rejected(Q/pero/b.yaml, nightly, 2; also(P/pero/a.yaml))`, `rejected(P/pero/a.yaml, nightly, 2; also(Q/pero/b.yaml))` | Unchanged |
| 17 | 190 | S1 | – | `P/pero/nightly.yaml` = `R1` | `accepted(P/pero/nightly.yaml, report, 1)`, `removed(P/pero/nightly.yaml, nightly, 2)` | `gone(nightly)`, `new(report, 1, R1, P/pero/nightly.yaml)` |
| 18 | 191 | S1 | `REPORT_KEY` | `P/pero/nightly.yaml` = `R1` | `rejected(P/pero/nightly.yaml, report, –; F)` | Unchanged |
| 19 | 192 | S1 | – | `P/pero/nightly.yaml` = `X`; `Q/pero/nightly.yaml` = `N3` | `accepted(Q/pero/nightly.yaml, nightly, 3)`, `rejected(P/pero/nightly.yaml, –, –; L1)` | `new(nightly, 3, N3, Q/pero/nightly.yaml)` |
| 20 | 193 | S2 | – | `P/pero/nightly.yaml` = `R2`; `P/pero/report.yaml` = `R1` | `rejected(P/pero/nightly.yaml, report, 5; also(P/pero/report.yaml))`, `rejected(P/pero/report.yaml, report, 5; also(P/pero/nightly.yaml))` | Unchanged |
| 21 | 194 | S2 | – | `P/pero/nightly.yaml` = `R1`; `P/pero/report.yaml` = `N2` | None | `moved(nightly, P/pero/report.yaml)`, `moved(report, P/pero/nightly.yaml)` |
| 22 | 195 | S2 | – | `P/pero/nightly.yaml` = `R1` | `removed(P/pero/nightly.yaml, nightly, 2)` | `gone(nightly)`, `moved(report, P/pero/nightly.yaml)` |
| 23 | 196 | S1 | – | `P/pero/nightly.yaml` = `E1`; `Q/pero/a.yaml` = `N3`; `Q/pero/b.yaml` = `N4` | `rejected(Q/pero/a.yaml, nightly, 2; also(Q/pero/b.yaml))`, `rejected(Q/pero/b.yaml, nightly, 2; also(Q/pero/a.yaml))`, `accepted(P/pero/nightly.yaml, report-eu, 1)` | `kept(nightly)`, `new(report-eu, 1, E1, P/pero/nightly.yaml)` |
| 24 | 197 | S3 | – | `P/pero/nightly.yaml` = `X` | `rejected(P/pero/nightly.yaml, –, –; L1)` | Unchanged |
| 25 | 198 | S3 | – | no file | `removed(P/pero/nightly.yaml, nightly, 2)`, `removed(P/pero/nightly.yaml, report-eu, 1)` | `gone(nightly)`, `gone(report-eu)` |
| 26 | 199 | S3 | – | `P/pero/nightly.yaml` = `E1` | `removed(P/pero/nightly.yaml, nightly, 2)` | `gone(nightly)`, `kept(report-eu)` |
| 27 | 200 | S1 | – | `P/pero/nightly.yaml` = `N2`; `Q/pero/report.yaml` = `R1` | `accepted(Q/pero/report.yaml, report, 1)` | `kept(nightly)`, `new(report, 1, R1, Q/pero/report.yaml)` |
| 28 | 201 | S1 | `REPORT_KEY` | `P/pero/nightly.yaml` = `N2`; `Q/pero/report.yaml` = `R1` | `rejected(Q/pero/report.yaml, report, –; F)` | Unchanged |
| 29 | 203 | `team`: none; `team-eu`: none | – | `team`: `P/pero/nightly.yaml` = `N3`; `P/pero/copy.yaml` = `N4`. `team-eu`: `EU/main/pero/nightly.yaml` = `N2` | `rejected(P/pero/copy.yaml, nightly, –; also(P/pero/nightly.yaml))`, `rejected(P/pero/nightly.yaml, nightly, –; also(P/pero/copy.yaml))`, `accepted(EU/main/pero/nightly.yaml, nightly, 1)` | `team`: Unchanged. `team-eu`: `new(nightly, 1, N2, EU/main/pero/nightly.yaml)` |
| 30 | 204 (a) | S2 | `NIGHTLY_BUCKET` | `P/pero/nightly.yaml` = `R1`; `Q/pero/x.yaml` = `N3` | `rejected(Q/pero/x.yaml, nightly, 2; F)` | `kept(nightly)`, `moved(report, P/pero/nightly.yaml)` |
| 31 | 204 (b) | after row 30 | `NIGHTLY_BUCKET` | `P/pero/nightly.yaml` = `X` | `rejected(P/pero/nightly.yaml, –, –; L1)` | Unchanged |
| 32 | 204 (c) | after row 30 | `NIGHTLY_BUCKET` | `P/pero/nightly.yaml` = `R1` | `removed(P/pero/nightly.yaml, nightly, 2)` | `gone(nightly)`, `kept(report)` |
| 33 | 205 | S1 | – | `P/pero/nightly.yaml` = `U` | `rejected(P/pero/nightly.yaml, nightly, 2; FU)` | Unchanged |
| 34 | 206 | S1 | – | `Q/pero/nightly.yaml` = `N3`; `P/pero/nightly.yaml` = `U` | `accepted(Q/pero/nightly.yaml, nightly, 3)`, `rejected(P/pero/nightly.yaml, –, –; FU)` | `new(nightly, 3, N3, Q/pero/nightly.yaml)` |
| 35 | 207 | S1 | `NIGHTLY_BUCKET` | `Q/pero/nightly.yaml` = `N3`; `P/pero/nightly.yaml` = `U` | `rejected(Q/pero/nightly.yaml, nightly, 2; F)`, `rejected(P/pero/nightly.yaml, nightly, 2; FU)` | Unchanged |
| 36 | 208 | S1 | – | `P/pero/night.yaml` = `U` | `rejected(P/pero/night.yaml, –, –; FU)`, `removed(P/pero/nightly.yaml, nightly, 2)` | `gone(nightly)` |
| 37 | 209 | S1 | – | `P/pero/nightly.yaml` = `N3`; `P/pero/other.yaml` = `U` | `accepted(P/pero/nightly.yaml, nightly, 3)`, `rejected(P/pero/other.yaml, –, –; FU)` | `new(nightly, 3, N3, P/pero/nightly.yaml)` |
| 38 | 210 | S3 | – | `P/pero/nightly.yaml` = `U` | `rejected(P/pero/nightly.yaml, –, –; FU)` | Unchanged |
| 39 | 211 | S1 | – | `P/pero` = `U` | `rejected(P/pero, –, –; FU)` | Unchanged |
| 40 | 212 | S1 | – | `P/pero/nightly.yaml` = `N2`; `Q/pero` = `U` | `rejected(Q/pero, –, –; FU)` | Unchanged |
| 41 | 213 | S5 | – | `P/pero` = `U` | `removed(Q/pero/report.yaml, report, 5)`, `rejected(P/pero, –, –; FU)` | `kept(nightly)`, `gone(report)` |
| 42 | 214 | S6 | – | `P` = `U` | `rejected(P, –, –; FU)`, `removed(P2/pero/report.yaml, report, 5)` | `kept(nightly)`, `gone(report)` |
| 43 | 215 | S1 | – | `Q/pero/nightly.yaml` = `N3`; `P/pero` = `U` | `accepted(Q/pero/nightly.yaml, nightly, 3)`, `rejected(P/pero, –, –; FU)` | `new(nightly, 3, N3, Q/pero/nightly.yaml)` |
| 44 | 216 | S1 | – | `Q/pero/nightly.yaml` = `N2`; `P/pero` = `U` | `rejected(P/pero, –, –; FU)` | `moved(nightly, Q/pero/nightly.yaml)` |
| 45 | 217, first | S2 | – | `P/pero` = `U` | `rejected(P/pero, –, –; FU)` | Unchanged |
| 46 | 217, second | after row 45 | – | `P/pero/nightly.yaml` = `N2` | `removed(P/pero/report.yaml, report, 5)` | `kept(nightly)`, `gone(report)` |
| 47 | 218, start 1 | S2 | – | cannot be read: `FS` | `rejected(S, –, –; FS)` | Unchanged |
| 48 | 218, start 2 | none | – | cannot be read: `FS` | `rejected(S, –, –; FS)` | Unchanged |
| 49 | 218, start 3 | S7 | – | cannot be read: `FS` | `rejected(S, –, –; FS)` | Unchanged |
| 50 | 219 | after row 47 | – | `P/pero/nightly.yaml` = `N2` | `removed(P/pero/report.yaml, report, 5)` | `kept(nightly)`, `gone(report)` |
| 51 | 220 | `team`: S1; `team-eu`: none | – | `team`: cannot be read: `FS`. `team-eu`: `EU/main/pero/nightly.yaml` = `N2` | `rejected(S, –, –; FS)`, `accepted(EU/main/pero/nightly.yaml, nightly, 1)` | `team`: Unchanged. `team-eu`: `new(nightly, 1, N2, EU/main/pero/nightly.yaml)` |
| 52 | – | after row 43 | – | `P/pero/nightly.yaml` = `N2`; `Q/pero/nightly.yaml` = `N3` | `rejected(Q/pero/nightly.yaml, nightly, 3; also(P/pero/nightly.yaml))`, `rejected(P/pero/nightly.yaml, nightly, 3; also(Q/pero/nightly.yaml))` | Unchanged |
| 53 | – | `team`: S6; `team-eu`: none | – | `team`: `P` = `U`. `team-eu`: `EU/main/pero/nightly.yaml` = `N2` | `rejected(P, –, –; FU)`, `removed(P2/pero/report.yaml, report, 5)`, `accepted(EU/main/pero/nightly.yaml, nightly, 1)` | `team`: `kept(nightly)`, `gone(report)`. `team-eu`: `new(nightly, 1, N2, EU/main/pero/nightly.yaml)` |
| 54 | – | S1 | `NIGHTLY_BUCKET` | `P/pero/nightly.yaml` = `N2` | None | Unchanged |
| 55 | – | S9 | – | `P/pero/nightly.yaml` = `N2` | None | `moved(nightly, P/pero/nightly.yaml)` |
| 56 | – | S9 | `NIGHTLY_BUCKET` | `P/pero/nightly.yaml` = `N2` | `rejected(P/pero/nightly.yaml, nightly, 2; F)` | Unchanged |
| 57 | – | none | – | `S/pero/nightly.yaml` = `N2` | `accepted(S/pero/nightly.yaml, nightly, 1)` | `new(nightly, 1, N2, S/pero/nightly.yaml)` |

What the rows 52 to 57 add to the kind B cases:

- Row 52 is the reload after kind B case 215 with `P/pero` readable again: the file there and the file that was accepted elsewhere now name one workflow, and both are rejected (016, B39, the last point of the paragraph after the steps; 023, design review 1, finding 4).
- Row 53 holds the two orders of a text and a longer text that starts with it in one answer: `team` before `team-eu`, and `P` before `P2/pero/report.yaml` (016, M4). Rows 29 and 51 hold the first, row 42 the second.
- Rows 54 to 56 are the three ways of step 3 (a) and (b) that the kind B cases do not have: an unchanged file is not checked again, also when the space now lacks a name of it (54); a record with the same file and another root follows the file (55); and it is rejected, with the record as it was, when the rest of layer 2 finds something (56).
- Row 57 is a space with one source whose root is the folder of the space itself.

## More actions on every row

**58 (A; FO4, RL16; kind B case 202).** For each of the rows 1 to 28 and 30 to 32, three more actions:

1. *The opposite order.* The row is run again, on a stub of its own, with every folder built backward; for a row that starts after another row, the folders of both. The case asserts that each folder built backward equals (`==`) the folder built forward, and it makes every check of the row: the same entries in the same order, and the same state.
2. *A second reload.* On the stub of action 1, after the reload of the row: the case takes the snapshot, `at(T2)`, and `reload(carol, team)` → files, exactly the entries of the first answer whose outcome is `rejected`, in their order and with every member equal, and no other entry. As before: so no record has `carol` as `accepted_by` or `T2` as `accepted_at`.
3. *One to one.* For a row whose first answer has no `rejected` entry: the folder of the row has no unreadable path and is not marked as one that cannot be read; `list(bob, team)` has as many workflows as the folder has files; and for every file of the folder, with `w` as the workflow that its text names (“Values”), `workflow_yaml(team, w)` equals the text, and the record of `w` has the hash `H(text)`, `source_file` equal to `Some(path)` and `source_root` equal to `Some(root(path))`.

The case asserts that it ran 31 rows, and that the rows without a `rejected` entry are exactly 1, 2, 5, 10, 11, 13, 17, 21, 22, 25, 26, 27 and 32: the twelve that kind B case 202 names, and row 32, the last reload of kind B case 204, for which 016, B41 says the same.

**59 (A; FO4, RL16; kind B case 221).** The three actions of case 58 for each of the rows 33 to 50: every start of kind B case 218 and both reloads of kind B case 217. The case asserts that it ran 18 rows, and that the rows without a `rejected` entry are exactly 46 and 50.

**60 (A; FO4, RL16).** The three actions of case 58 for each of the rows 29 and 51 to 57. In a row that names two spaces the second reload is `reload(carol)`, and action 3 is made for each space. The case asserts that it ran 8 rows, and that the rows without a `rejected` entry are exactly 54, 55 and 57. Row 51 is kind B case 220, which case 221 leaves out (023, design review 1, finding 4).

## Callers, spaces and requests

**61 (A; RL1).** `start(ACCESS)`. For each of the user ids 1999 and 0, and each of the bodies `{}`, `{"space":"team"}`, `{"space":"sandbox"}` and `{"space":"nowhere"}`: `call(uid, "daemon_reload", body)` → `no_user(uid)`. As before.

**62 (A; RL1, RL2, RL3).** `start(ACCESS)`. After each call the snapshot is as before.

- `reload(dave, team)` → `no_space("team")`. `reload(alice, archive)` → `no_space("archive")`. `reload(alice, sandbox)` → `no_space("sandbox")`: a member of the parent has no level in the child. `reload(dave, sandbox)` → `no_space("sandbox")`. `reload(carol, nowhere)` → `no_space("nowhere")`, for a space that the seed does not have.
- `reload(erin, team)` → `low("daemon_reload", "team", "reader")`. `reload(bob, archive)` → `low("daemon_reload", "archive", "reader")`. `reload(erin, archive)` → `low("daemon_reload", "archive", "reader")`.
- `reload(dave)` → no files. `reload(erin)` → no files: a reader of two spaces whose folders each hold a file that a reload would accept is a member of none, so nothing is read.

**63 (A; RL3, RL15).** `start(ACCESS)`. `reload(bob, sandbox)` → no files, and `reload(carol, sandbox)` → no files; as before after each: an API-managed space, whose record has no `source_file`, is neither read nor changed. Then `reload(bob)` → files `accepted(P/pero/nightly.yaml, nightly, 3)`, and no other entry. In `team`: `new(nightly, 3, N3, P/pero/nightly.yaml)`. `accepted_workflow(archive, report)` is `None`: `bob` is a reader of `archive`, and its file was not read. `accepted_workflow(sandbox, report)` equals `AR`, and `workflow_yaml(sandbox, report)` equals `R1`.

**64 (A; RL3, RL12, RL14).** Three stubs, each from `start(ACCESS)`.

- `reload(carol)` → files `accepted(A/pero/report.yaml, report, 1)`, `accepted(P/pero/nightly.yaml, nightly, 3)`: the entry of `archive` stands first. The record of `report` in `archive` equals `rec(archive, report, 1, R1, T1, carol, A/pero/report.yaml)`, whose `source_root` is `A`, the folder of the space; `workflow_yaml(archive, report)` equals `R1`. The record of `nightly` in `team` equals `rec(team, nightly, 3, N3, T1, carol, P/pero/nightly.yaml)`. `accepted_workflow(sandbox, report)` equals `AR`.
- `at(T2)`, `reload(carol, archive)` → files `accepted(A/pero/report.yaml, report, 1)`. The record equals `rec(archive, report, 1, R1, T2, carol, A/pero/report.yaml)`. `accepted_workflow(team, nightly)` is the record of S1: a request that names one space reads no other.
- `reload(alice)` → files `accepted(P/pero/nightly.yaml, nightly, 3)`. The record equals `rec(team, nightly, 3, N3, T1, alice, P/pero/nightly.yaml)`, and `accepted_workflow(archive, report)` is `None`.

**65 (A; RL1).** `start(ACCESS)`. For each body of `[]`, `null`, `{"space":"team","x":1}`, `{"spaces":"team"}`, `{"space":"Team"}` and `{"space":7}`, as `bob` and as the user id 1999: the answer of `call(uid, "daemon_reload", body)` is `encode_error(&decode_request::<DaemonReloadRequest>(body).unwrap_err())`; the case asserts that this error has the code `bad_request`, so the status is 400. As before.

Then three stubs, each from `start(ACCESS)`, one for each of the bodies `{}`, no body at all, and `{"space":null}`: `call(bob, "daemon_reload", body)` → files `accepted(P/pero/nightly.yaml, nightly, 3)`, and the three bodies of the answers have the same bytes: the three requests read as the same value.

## Folders that are not stated or cannot be read, and files of every kind

**66 (A; RL4, SC4, RL16).** `start(PLAIN)`, which is `Ok` although the record of `team` has no `source_file`: no folder is stated. An *entry of an unstated folder* of a space is an entry with that space, the outcome `rejected`, no `workflow` and no `version`, a `file` that starts with `/` and does not end with `/`, and at least one finding, each with the layer `file`, no `step` and a message for which `form(m)` holds.

- `reload(alice, team)` → 200 with exactly one entry, an entry of an unstated folder of `team`. As before.
- `at(T2)`, `reload(alice, team)` → 200 with `files` equal to those of the first answer: the space is listed by every reload.
- `reload(alice)` → 200 with `files` equal to those of the first answer.
- `reload(carol)` → 200 with exactly two entries: an entry of an unstated folder of `archive`, then one of `team`. None for `sandbox`. As before.

**67 (A; RL5, FO3).** `M3` is the three messages `zeta: the folder of the space is not there`, `alpha: its sources cannot be found` and `mid: nothing of it was read`, in this order, which is not the order of their texts. `start(seed)`, where `seed` is `ROW` with the start S2 and the folder `FolderSeed::new(S).file(P/pero/nightly.yaml, N3).file(Q/pero/report.yaml, R2).unreadable(P/pero/other.yaml, FU(P/pero/other.yaml)).cannot_be_read(M3)`.

- `reload(bob, team)` → files, one entry and no other: `rejected(S, –, –; …)` with exactly the three findings `CheckFinding { layer: CheckLayer::File, step: None, message }` of `M3`, in the order of `M3`. Unchanged: nothing of the value was read, although both of its files would be accepted as new versions and its unreadable path would have an entry.
- `stub.set_folder(team, folder)` is `Ok(())`, where `folder` is the same value without the call of `cannot_be_read`. `reload(bob, team)` → files `accepted(Q/pero/report.yaml, report, 6)`, `accepted(P/pero/nightly.yaml, nightly, 3)`, `rejected(P/pero/other.yaml, –, –; FU)`. State: `new(report, 6, R2, Q/pero/report.yaml)`, `new(nightly, 3, N3, P/pero/nightly.yaml)`.

**68 (A; RL6, RL14, SC3).** `start(seed)`, where `seed` is `ROW` with the start S1 and a folder at `S` with three files: `P/pero/nightly.yaml` with the three bytes `0xff 0xfe 0x00`, which are not UTF-8; `P/pero/empty.yaml` with no bytes; and `P/pero/big.yaml` with `pero_workflow::MAX_WORKFLOW_BYTES + 1` bytes, each the letter `a`. `Stub::new` accepts them (SC3). `reload(bob, team)` → files `rejected(P/pero/big.yaml, –, –; L1)`, `rejected(P/pero/empty.yaml, –, –; L1)`, `rejected(P/pero/nightly.yaml, nightly, 2; L1)`. Unchanged: the file of the record is a rejected path, so `nightly` stays, and its entry has the workflow and the version of that record.

**69 (A; RL9, RL14; 016, M4).** `start(seed)`, where `seed` is `ROW` with these 25 records in the place of a start: for `n` from 1 to 25, `rec(team, w<nn>, n, W(n), T0, alice, P/pero/all.yaml)` with the text `W(n)`; and the folder `FolderSeed::new(S).file(P/pero/all.yaml, E1)`. `Stub::new` accepts 25 records with one `source_file` (SC3). `reload(bob, team)` → files, 26 entries, all with the file `P/pero/all.yaml`: `accepted(P/pero/all.yaml, report-eu, 1)` first, then `removed(P/pero/all.yaml, w01, 1)`, `removed(P/pero/all.yaml, w02, 2)` and so on to `removed(P/pero/all.yaml, w25, 25)`, in the order of the workflows. State: `new(report-eu, 1, E1, P/pero/all.yaml)`, and `gone(w<nn>)` for each of the 25. `at(T2)`, `reload(carol, team)` → no files.

**70 (A; RL10; 016, B25).** `start(seed)`, where `seed` is `ROW` with the start S1, the folder `FolderSeed::new(S).file(P/pero/nightly.yaml, NP)` and `.probe_exit(team, nightly, load, 3)`. `check(bob, team, NP, P)` → 200, a report whose `layers` are `[File, Environment, Probe]` and whose findings are not empty and have the layer `probe` each: the probe of the step fails in this seed. `reload(bob, team)` → files `accepted(P/pero/nightly.yaml, nightly, 3)`. State: `new(nightly, 3, NP, P/pero/nightly.yaml)`. A reload runs two layers and looks at no probe.

**71 (A; FO7).** Two stubs: `with` from `start(ACCESS)`, and `without` from `start` of `ACCESS` built without its two calls of `folder`. Each of these calls is made on both, and the two answers have the same status, 200, and the same bytes:

- `call(carol, "workflow_list", "{}")` and `call(bob, "workflow_list", "{}")`;
- `show(alice, team, nightly)`;
- `call(carol, "daemon_status", "{}")`;
- `call(alice, "space_vars", {"space":"team"})` and `call(alice, "secret_names", {"space":"team"})`;
- `call(alice, "workflow_schema", "{}")`;
- `check(bob, team, N3, P)`;
- `call(carol, "run_list", "{}")`;
- `call(alice, "workflow_pause", {"space":"team","workflow":"nightly"})`, the last call, which changes both stubs alike.

Afterwards `with.snapshot()` equals `without.snapshot()` with the two calls of `folder` applied to it.

## The folder as a value

In the cases 72 to 82, `a` is `P/pero/nightly.yaml`, `b` is `Q/pero/nightly.yaml`, `m` is the message `cannot read it` and `m2` is `it is not there`.

**72 (A; FO1 to FO4; `spec.md`, 5.2).** No stub. Each line names two values built from `FolderSeed::new(S)`, by the calls written.

Equal (`==`):

- `.file(a, N2).unreadable(b, [m])` and `.unreadable(b, [m]).file(a, N2)`;
- `.file(a, N2).file(a, N3)` and `.file(a, N3)`;
- `.file(a, N2).unreadable(a, [m])` and `.unreadable(a, [m])`;
- `.unreadable(a, [m]).file(a, N2)` and `.file(a, N2)`;
- `.unreadable(a, [m]).unreadable(a, [m2])` and `.unreadable(a, [m2])`;
- `.cannot_be_read([m]).cannot_be_read([m2, m])` and `.cannot_be_read([m2, m])`;
- `.cannot_be_read([m]).file(a, N2)` and `.file(a, N2).cannot_be_read([m])`;
- `.file(a, N2)` with the path given as a `&str` and as a `String`, and with the bytes given as a `&str`, as a `String`, as a `Vec<u8>` and as a `&[u8]`; and `.file(a, [0xff_u8, 0xfe, 0x00])` and `.file(a, vec![0xff_u8, 0xfe, 0x00])`;
- `.unreadable(b, ["x"])`, `.unreadable(b, vec!["x"])` and `.unreadable(b, vec![String::from("x")])`;
- a value and its clone.

Not equal:

- `FolderSeed::new(S)` and `FolderSeed::new(P)`;
- `FolderSeed::new(S)` and each of `.file(a, N2)`, `.unreadable(a, [m])`, `.unreadable(a, Vec::<String>::new())` and `.cannot_be_read([m])`;
- `.file(a, N2)` and each of `.file(a, N3)`, `.file(b, N2)` and `.unreadable(a, [m])`;
- `.unreadable(a, [m, m2])` and each of `.unreadable(a, [m2, m])` and `.unreadable(a, [m])`;
- `.cannot_be_read([m, m2])` and `.cannot_be_read([m2, m])`;
- `.file(a, N2).cannot_be_read([m])` and `.cannot_be_read([m])`: the files stay in a value that cannot be read.

And the type has the bounds `Clone + Debug + PartialEq + Eq + Send + Sync + 'static`, which a function with those bounds on its type parameter shows at compile time.

**73 (A; FO5, RL15; 154, V3 and V4).** `F1` is the folder of `GOOD`, and `F2` is `FolderSeed::new(S).file(b, N3)`.

- `Seed::new().folder_seed(team)` is `None`. `GOOD.folder_seed(team)` is `Some(&F1)`, and `GOOD.folder_seed(archive)` is `None`, for a space that the seed does not have.
- `GOOD.folder(team, F2)` has `folder_seed(team)` equal to `Some(&F2)`, equals the seed that was built with `F2` in the first place, and does not equal `GOOD`. The seed of `GOOD` built with its call of `folder` before every other call equals `GOOD`.
- `start(GOOD)`: `stub.snapshot() == GOOD`.
- `start(ROW)` of row 9, and `reload(bob, team)` → the files of row 9, one `accepted` and one `rejected`. Then `copy = Stub::new(stub.snapshot(), Arc::new(clock.clone()))` is `Ok`, `copy.snapshot() == stub.snapshot()`, and `folder_seed(team)` of both snapshots equals the folder of row 9. `at(T2)`. On each of the two: `reload(carol, team)` → files `rejected(P/pero/nightly-copy.yaml, –, –; L1)`, with the same bytes on both; and `list(carol, team)` has the same bytes on both.

**74 (A; SF1 to SF3).** `F2` as in case 73.

- `start(GOOD)`, and `other = stub.clone()`. `stub.set_folder(team, F2)` is `Ok(())`. `stub.snapshot()` equals `GOOD.folder(team, F2)`: the record is the seeded one, so no reload was run. `other.snapshot()` equals `stub.snapshot()`. Then, on `other`: `reload(bob, team)` → files `accepted(Q/pero/nightly.yaml, nightly, 3)`, and the state `new(nightly, 3, N3, Q/pero/nightly.yaml)`.
- A space without a folder gets one. `start(BARE)`, where `BARE` is `ROW` with no workflow and without the call of `folder`. `reload(bob, team)` → 200 with exactly one entry, an entry of an unstated folder of `team` (case 66). `stub.set_folder(team, FolderSeed::new(S))` is `Ok(())`, and `reload(bob, team)` → no files: an empty folder and a space without workflows agree. `stub.set_folder(team, FolderSeed::new(S).file(S/pero/nightly.yaml, N2))` is `Ok(())`, and `reload(bob, team)` → files `accepted(S/pero/nightly.yaml, nightly, 1)`.
- Refused calls, each on a stub from `start(GOOD)`, and after each the snapshot is as before and `reload(bob, team)` → no files, as in row 1: `stub.set_folder(nowhere, FolderSeed::new("/srv/pero/spaces/nowhere"))` is `Err(SeedError::NoSpace { space })` with `space` equal to `nowhere`; and `stub.set_folder(team, FolderSeed::new("spaces/team"))` is `Err(SeedError::FolderPath { space, folder })` with `team` and `spaces/team`.

## The check of a seed

`SeedError` has no `PartialEq`: a case matches the variant and compares its members. `BARE` is the seed of case 74: `team`, managed through its folder, with its three members, its variable and its secret, no workflow and no folder. In the cases 76 to 80 a refused folder `f` is checked twice: `Stub::new(BARE.folder(team, f), clock)` is the `Err` that the case names; and on a stub from `start(GOOD)`, `stub.set_folder(team, f)` is the same variant with the same members, and the snapshot is as before. Each such folder has one fault. A folder that a case calls *accepted* gives `Ok` in both places.

**75 (A; SC2, 1).** `Stub::new(ACCESS.folder(sandbox, FolderSeed::new("/srv/pero/spaces/sandbox")), clock)` is `Err(SeedError::NotFolderManaged { space })` with `space` equal to `sandbox`. On a stub from `start(ACCESS)`, `stub.set_folder(sandbox, FolderSeed::new("/srv/pero/spaces/sandbox"))` is the same, and the snapshot is as before.

**76 (A; SC2, 2).** For each text `t` of the empty text, `/`, `spaces/team`, `./team`, `/srv/pero/spaces/team/` and `/srv//team`: the folder `FolderSeed::new(t)` is refused with `SeedError::FolderPath { space, folder }`, where `space` is `team` and `folder` is `t`.

**77 (A; SC2, 3).** For each path `p` below, the folder `FolderSeed::new(S).file(p, N2)` and the folder `FolderSeed::new(S).unreadable(p, [m])` are each refused with `SeedError::FolderEntry { space, path }`, where `space` is `team` and `path` is `p`:

- `/srv/pero/spaces/team-eu/main/pero/a.yaml`, whose text starts with the text of `S` and goes on with `-`;
- `/srv/pero/other/pero/a.yaml`, and `/srv/pero/spaces`, the folder above `S`;
- `portal/pero/a.yaml`, a relative path;
- `S` itself;
- `S/`, `S/portal/pero/` and `S/portal//pero/a.yaml`, each with an empty name.

**78 (A; SC2, 4; SC3).** For each path `p` of `S/nightly.yaml`, `P/nightly.yaml`, `S/pero`, `P/pero` and `P/pero/sub/nightly.yaml`: the folder `FolderSeed::new(S).file(p, N2)` is refused with `SeedError::NoWorkflowFile { space, path }`, where `space` is `team` and `path` is `p`. The folder `FolderSeed::new("/srv/pero").file("/srv/pero/x.yaml", N2)` is refused with the same variant and the path `/srv/pero/x.yaml`: the names of the folder itself do not count.

Accepted: `FolderSeed::new("/srv/pero").file("/srv/pero/pero/x.yaml", N2)`; `FolderSeed::new(S).file(S/pero/nightly.yaml, N2)`; `FolderSeed::new(S).file(S/a/b/c/pero/x.yaml, N2)`; and `FolderSeed::new(S).unreadable(p, [m])` for each of the five paths `p` above: an unreadable path need not have the form of a workflow file.

**79 (A; SC2, 5).** `FolderSeed::new(S).unreadable(P/pero, Vec::<String>::new())` is refused with `SeedError::NoFinding { space, path }`, where `space` is `team` and `path` is `P/pero`. `FolderSeed::new(S).cannot_be_read(Vec::<String>::new())` and `FolderSeed::new(S).file(a, N2).cannot_be_read(Vec::<String>::new())` are each refused with the same variant and the path `S`.

**80 (A; SC2, 6; FO3).** Each of these folders, built from `FolderSeed::new(S)`, is refused with `SeedError::BelowUnreadable { space, path, unreadable }`, where `space` is `team`:

- `.unreadable(P/pero, [m]).file(a, N2)`: `path` is `a` and `unreadable` is `P/pero`;
- `.unreadable(P, [m]).file(a, N2)`: `path` is `a` and `unreadable` is `P`;
- `.unreadable(P, [m]).unreadable(P/pero, [m])`: `path` is `P/pero` and `unreadable` is `P`;
- `.unreadable(P, [m]).file(a, N2).cannot_be_read([m])`: `path` is `a` and `unreadable` is `P`. The paths of a folder that cannot be read are checked like those of every folder.

Accepted: `.unreadable(P, [m]).file(P2/pero/report.yaml, R1)`, where the text of the file starts with the text of `P` and goes on with `-`; `.unreadable(a, [m]).file(P/pero/night.yaml, N2)`; `.unreadable(P/pero, [m]).file(b, N2)`; and `.unreadable(P/pero/a, [m]).unreadable(P/pero/a-b, [m])`.

**81 (A; SC2, 7; SC4).** `Stub::new(PLAIN.folder(team, FolderSeed::new(S)), clock)` is `Err(SeedError::NoSourceFile { space, workflow })` with `team` and `nightly`: the record `AW0` has no `source_file`. So it is for `PLAIN` with `AW0` given the `source_file` `Some("portal/pero/nightly.yaml")`, a relative path. On a stub from `start(PLAIN)`, `stub.set_folder(team, FolderSeed::new(S))` is the same variant with the same members, and the snapshot is as before.

**82 (A; SC1, SC3; RL8, RL9, RL14).** The earlier steps come first:

- `Stub::new(GOOD.folder(nowhere, FolderSeed::new("spaces/nowhere")), clock)` is `Err(SeedError::NoSpace { space })` with `nowhere`: a space that only `folder` names is refused by step 1 of 154, before the path of its folder is looked at.
- `Stub::new(seed, clock)` is `Err(SeedError::Hash { .. })`, where `seed` is `ROW` with the record of S1 given the hash `H(N3)` while its text is `N2`, and the folder `FolderSeed::new("spaces/team")`: a fault of 154 is returned before a fault of the folder.

What the check accepts, and what a reload makes of it. Each seed is `ROW` with what the line names, and `start` of it is `Ok`:

- The record of S1 with `source_root` set to `None`, and the folder `FolderSeed::new(S).file(a, N2)`. `reload(bob, team)` → no files, and the state is `moved(nightly, a)`: the record has the root `P` now, and nothing else of it changed.
- The record of S1 with `source_file` set to `Some(S/nightly.yaml)`, which no file of a folder could have, and `source_root` to `Some(S)`; the folder `FolderSeed::new(S)`. `reload(bob, team)` → files `removed(S/nightly.yaml, nightly, 2)`, and `gone(nightly)`.
- No workflow, and the folder `FolderSeed::new(S).file(P/pero/README, E1).file(P/pero/.hidden, N2)`: a file has any name. `reload(bob, team)` → files `accepted(P/pero/.hidden, nightly, 1)`, `accepted(P/pero/README, report-eu, 1)`.
- Two spaces, `team` and `team-eu` as in a row that names two, without a workflow, each with the folder `FolderSeed::new(S).file(a, N2)`: two folders at one path. `reload(bob)` → files, two entries: `accepted(a, nightly, 1)` with the space `team`, then the same with the space `team-eu`. Each space has the record `rec(space, nightly, 1, N2, T1, bob, a)`.

## On the socket

**83 (A; RL1, RL12, RL14, SF3).** `me` is `pero_platform::current_uid()`. `SERVED` is `Seed::new().user(me, "me")` with the space `team`, managed through its folder, `me` as a member, the variable `NIGHTLY_BUCKET` and the secret `REPORT_KEY`, the record of S1 with `N2`, and the folder `FolderSeed::new(S).file(a, N3).unreadable(P/pero/other.yaml, FU(P/pero/other.yaml))`, the folder of row 37. The stub is started with a clock at `T1`, and a clone of it is served as the cases 37 and 38 of 156 serve theirs: `Served::start(sb.socket(), SocketAccess::Owner, clock.clone(), Limits::default(), move || Commands::new(stub))`. `post(name, body)` is `http_request(sb.socket(), "POST", &command_path(name), &[], body)`.

- `post("daemon_reload", {"space":"team"})` → 200 and this JSON, which the contract and the seed fix whole:

  ```json
  {"files":[{"space":"team","file":"/srv/pero/spaces/team/portal/pero/nightly.yaml","workflow":"nightly","outcome":"accepted","version":3,"findings":[]},{"space":"team","file":"/srv/pero/spaces/team/portal/pero/other.yaml","outcome":"rejected","findings":[{"layer":"file","message":"cannot read /srv/pero/spaces/team/portal/pero/other.yaml: permission denied"}]}]}
  ```

  On the thread of the test, `accepted_workflow(team, nightly)` of the snapshot equals `rec(team, nightly, 3, N3, T1, me, a)`.
- On the thread of the test, `set_folder(team, FolderSeed::new(S))` on the clone that the test kept is `Ok(())`. `post("daemon_reload", "{}")` → 200 with `files` equal to the one entry `removed(a, nightly, 3)`: the served clone saw the new folder.
- `post("daemon_reload", "[]")` → the status 400 and the bytes of `encode_error(&decode_request::<DaemonReloadRequest>(b"[]").unwrap_err())`.

## Unit tests of the developer

These hold the statements tagged *shown*, and the unit tests of `spec.md`, section 8. They stand in `crates/pero-api/src/tests/stub_reload.rs`, except the cases 92 to 94, which change tests of `crates/pero-api/src/tests/stub.rs`. The seeds and the texts are those of this file, written again there.

**84 (U; RL4; `spec.md`, 5.1 and 5.4).** `start(PLAIN)`. `reload(alice, team)` → 200 and exactly this JSON:

```json
{"files":[{"space":"team","file":"/srv/pero/spaces/team","outcome":"rejected","findings":[{"layer":"file","message":"the seed of the stub states no folder for the space team"}]}]}
```

`reload(carol)` → two entries: the same with `archive`, `/srv/pero/spaces/archive` and `the seed of the stub states no folder for the space archive`, and then that of `team`.

**85 (U; RL7; `spec.md`, 5.4).** The answer of row 23, whole:

```json
{"files":[{"space":"team","file":"/srv/pero/spaces/team/billing/pero/a.yaml","workflow":"nightly","outcome":"rejected","version":2,"findings":[{"layer":"environment","message":"the workflow nightly is also defined in /srv/pero/spaces/team/billing/pero/b.yaml"}]},{"space":"team","file":"/srv/pero/spaces/team/billing/pero/b.yaml","workflow":"nightly","outcome":"rejected","version":2,"findings":[{"layer":"environment","message":"the workflow nightly is also defined in /srv/pero/spaces/team/billing/pero/a.yaml"}]},{"space":"team","file":"/srv/pero/spaces/team/portal/pero/nightly.yaml","workflow":"report-eu","outcome":"accepted","version":1,"findings":[]}]}
```

And in row 8 the messages of the entry of `Q/pero/a.yaml` are `the workflow report is also defined in /srv/pero/spaces/team/portal/pero/a.yaml` and `the workflow report is also defined in /srv/pero/spaces/team/portal/pero/b.yaml`, in this order.

**86 (U; RL10; 156, 5.4).** The findings of row 3 are `[{"layer":"environment","message":"the space team has no variable NIGHTLY_BUCKET"}]`, and those of row 18 are `[{"layer":"environment","step":"report","message":"the secret REPORT_KEY is not defined in the space team"}]`. `check(bob, team, N3)`, without a source root, has a finding for the step `load` about its working directory, and the reload of row 2 accepts `N3`.

**87 (U; RL13; `spec.md`, 5.4).** `start(seed)`, where `seed` is `ROW` with the record `rec(team, nightly, 4294967295, N2, T0, alice, a)` and the folder `FolderSeed::new(S).file(a, N3)`. `reload(bob, team)` → 200 and exactly:

```json
{"files":[{"space":"team","file":"/srv/pero/spaces/team/portal/pero/nightly.yaml","workflow":"nightly","outcome":"rejected","version":4294967295,"findings":[{"layer":"environment","message":"the workflow nightly of the space team has the version 4294967295, and there is no next one"}]}]}
```

Unchanged, and a second reload answers the same. With the folder `FolderSeed::new(S).file(a, N2)`, the accepted bytes: no files. With `ROW` of S1, `.removed(team, report, 4294967295)` and the folder `FolderSeed::new(S).file(a, N2).file(Q/pero/report.yaml, R1)`: one entry, `rejected`, with the file `Q/pero/report.yaml`, the workflow `report`, no version and that message for `report`; unchanged.

**88 (U; RL15; decision D14).** `start(seed)`, where `seed` is `ROW` with the start S2, a paused state `PR` of `report` in `team` (`paused` true, changed by `alice` at `T0`) and the folder `FolderSeed::new(S).file(a, N2)`. `reload(bob, team)` → `removed(P/pero/report.yaml, report, 5)`. The whole snapshot equals the seed without the workflow `report`, with `.removed(team, report, 5)` and with `PR` still in it. Then `set_folder(team, FolderSeed::new(S).file(a, N2).file(P/pero/report.yaml, R1))`, `at(T2)`, `reload(carol, team)` → `accepted(P/pero/report.yaml, report, 6)`: the same bytes return as the next version, by `carol` at `T2`, and `show(bob, team, report)` has `summary.schedule.paused` true with `changed` from `PR`.

**89 (U; RL15; 151, the note for 155).** A seed as in case 88 with one run of `report` (`RunSeed::new` with the version 5 and the text `R1`). After the reload that removes `report`: `run_list` and `run_show` of that run answer the bytes that they answered before the reload, and `run_seed` of the snapshot equals the seeded run.

**90 (U; SC2, the order with several faults).** Each seed has two faults, and `Stub::new` returns the first by the order of SC2:

- an API-managed space with the folder `FolderSeed::new("relative")` → `NotFolderManaged`;
- the folder `FolderSeed::new("/srv/pero/spaces/team/").file("/elsewhere/pero/a.yaml", N2)` → `FolderPath`;
- `FolderSeed::new(S).file(S/nightly.yaml, N2).file("/elsewhere/pero/a.yaml", N2)` → `FolderEntry` with `/elsewhere/pero/a.yaml`; and with the two paths `/b/pero/x.yaml` and `/a/pero/x.yaml`, `FolderEntry` with the second, the least;
- `FolderSeed::new(S).file(P/nightly.yaml, N2).unreadable(Q/pero, [])` → `NoWorkflowFile`; and with the two files `P/nightly.yaml` and `Q/nightly.yaml`, the path of `Q`;
- `FolderSeed::new(S).unreadable(P/pero, []).cannot_be_read([])` → `NoFinding` with the path `S`; `.unreadable(P/pero, []).unreadable(Q/pero, [])` → `NoFinding` with `Q/pero`; `.unreadable(P/pero, []).file(a, N2)` → `NoFinding`;
- `FolderSeed::new(S).unreadable(P, [m]).unreadable(P/pero, [m]).file(a, N2)` → `BelowUnreadable` with the path `P/pero` and the unreadable path `P`;
- a record without a `source_file` and the folder `FolderSeed::new(S).unreadable(P, [m]).file(a, N2)` → `BelowUnreadable`; two records without a `source_file`, `nightly` and `report`, and the folder `FolderSeed::new(S)` → `NoSourceFile` with `nightly`;
- two spaces, `archive` with the folder `FolderSeed::new("archive")` and `team` with `FolderSeed::new(S).file(S/nightly.yaml, N2)` → `FolderPath` for `archive`.

**91 (U; RL12).** The stub of this case has a clock of the test that counts the calls of `now` and gives the time of a `ManualClock`. From `start(ACCESS)`: the count grows by one for `reload(carol)`, which accepts a file in each of two spaces, and both records have the same `accepted_at`; by one for a second `reload(carol)`, which accepts nothing; by one for `reload(carol, sandbox)`; and not at all for `reload(dave, team)`, for a call of the user id 1999, for the body `[]` and for `set_folder`.

**92 (U; UT1).** The lists of the served and the unserved commands in `crates/pero-api/src/tests/stub.rs` are rewritten: `daemon_reload` leaves the unserved, with every assertion of its `unavailable`, and joins the served, with the body `{}`. The walk over `COMMANDS` as an administrator answers 503 for exactly the commands that `not_served!` lists and 200 for every other, and none answers 500.

**93 (U; UT2).** `the_source_of_the_stub_names_nothing_that_reads_beyond_its_state_and_its_clock` passes with its list of files equal to the `.rs` files of `crates/pero-api/src/stub/`, the two counts of the clock at 3, and every other number and word as it stands on main: `check_bytes(` once, in `check.rs`; `parse(` twice; one `await` for every served command, the one on `admit`, and one more.

**94 (U; UT3, UT4).** `std::mem::size_of::<SeedError>()` is below 128; the test of 151 is not changed. The test of the messages holds the text of each of the seven variants, as `spec.md`, 5.3 has it, for the values of the cases 75 to 81, and that `source()` of each is `None`.

## Checks

**95 (C; all).** `scripts/check.sh` passes in the task worktree.

**96 (C; `spec.md`, section 10).** `git diff --stat main...HEAD -- tests/acceptance` names only files under `tests/acceptance/tests/api_stub_reload/`. `git diff --stat main...HEAD -- Cargo.toml Cargo.lock tests/acceptance/Cargo.toml tests/acceptance/src crates/pero-api/Cargo.toml crates/pero-api/src/server crates/pero-api/src/client.rs crates/pero-api/src/cli.rs crates/pero-api/src/stub/list.rs crates/pero-api/src/stub/log.rs crates/pero-api/src/stub/runs.rs crates/pero-api/src/tests/server.rs crates/pero-api/src/tests/socket.rs crates/pero-api/src/tests/limits.rs crates/pero-api/src/tests/stub_runs.rs crates/pero-api/src/tests/stub_log.rs crates/pero crates/pero-contracts crates/pero-access crates/pero-workflow crates/pero-config crates/pero-state crates/pero-platform crates/pero-wrapper crates/pero-dashboard crates/pero-preflight crates/pero-engine crates/pero-scheduler crates/pero-ops docs/concept.md docs/later.md` prints nothing.

**97 (C; RL17; 154, M1 and M2).** `crates/pero-api/src/lib.rs` has the line `pub mod stub;` without a `cfg` above it, and `crates/pero-api/Cargo.toml` has no `[features]`. `grep -rn "stub::" crates/pero/src crates/pero-api/src/server crates/pero-api/src/client.rs crates/pero-api/src/cli.rs` finds nothing. After `cargo build -p pero`: `nm target/debug/pero | grep -c 'pero_api4stub'` prints `0`. The binary is built and looked at, and never started.

**98 (C; RL1; 154, X5).** `grep -rn "is visible to the caller\|needs the level\|no user has the user id" crates/pero-api/src/stub/` finds nothing: the three refusals of a caller are those of `pero_access::admit`.

**99 (C; UT2).** `ls crates/pero-api/src/stub/` prints exactly the files that the list of the test of case 93 names.

## Read by the code reviewer

**100 (R; RL1, RL15, RL17; 154, G6).** By reading the code of the module of the stub: the code of the reload and of the folder names no `spawn`, no `std::thread`, no `std::process`, no `std::fs`, no `std::env`, no `std::net` and no socket, and reads the time only through `now` of the clock, in one place; no guard of the lock lives across an `.await`; the reload builds its answer and every record that it will write before the first change of the state, so that nothing of it can fail half way; it adds, replaces and removes a workflow only through the functions of 156 that keep the record, the text and the definition together; and it calls `check_bytes` only through the one place that calls it today.

**101 (R; F1 to F4).** By reading `tests/acceptance/tests/api_stub_reload/`: no text of `spec.md`, 5.3 or 5.4 stands in it as a literal; no message of a finding of the layer `environment` is compared with a text; the `file` and the message of the entry of an unstated folder are not compared with a text; no two answers of the stub are compared with each other outside the five rules that F2 names; no test asserts the version of a workflow that returns after a removal, a paused state after a removal, or the whole snapshot after a reload that removed a workflow; no text that a test expects to pass layer 1 has a `timezone`; no test is skipped under a condition; and no file is taken from another target with `#[path]`.

**102 (R; `spec.md`, 5.1 and 5.4; UT6).** By reading the module of the stub: `SPACES_ROOT` is `pub(crate)`; every text of 5.4 is written once; and the doc comment of the module names fifteen served commands, `daemon_reload` among them, and says which part of the reload is the code of the daemon and which is a model over the seed.

**103 (R; UT5).** By reading `crates/pero-api/src/tests/stub_reload.rs`: its tests await nothing but `Handle::handle` and `Commands::dispatch`, each polled once, and open no socket; none reads a time or sleeps.

## Integration

**104 (I; all).** In the task worktree: `scripts/check.sh` passes; `cargo test -p pero-acceptance --test api_stub_reload` passes three times in a row with the same list of tests, and its output has no line that starts with `did not run`; `cargo test -p pero-acceptance --test api_stub`, `--test api_stub_apply`, `--test api_stub_runs`, `--test api_stub_log`, `--test api_server` and `--test dashboard_ui` pass with their frozen files unchanged; and the end-to-end tests of the skeleton pass, the lightness budget among them. No `pero` binary is started by hand.

## The owed cases

Every kind B case that the board line names, and the case of this file that is its test on the stub:

| Kind B case | Here | | Kind B case | Here |
| --- | --- | --- | --- | --- |
| 174 to 201 | rows 1 to 28, in their order | | 205 to 216 | rows 33 to 44, in their order |
| 202 | case 58 | | 217 | rows 45 and 46 |
| 203 | row 29 | | 218 | rows 47, 48 and 49 |
| 204 | rows 30, 31 and 32 | | 219 | row 50 |
| | | | 220 | row 51 |
| | | | 221 | case 59 |

The four that are each the only catcher of one fault (023, design review 1): 206 is row 34, 208 is row 36, 209 is row 37 and 214 is row 42. The order of a text and a longer text that starts with it (016, M4; 023, the acceptance step): rows 29, 42, 51 and 53.

What 016 says both the stub and the daemon owe beyond the kind B cases (its coverage table, the row of B38 to B41): an API-managed space is passed over with no entry (case 63); a reload without a space is about the folder-managed spaces in which the caller is a member (cases 62 to 64); and the configuration is not read again, which holds for a stub by construction (`spec.md`, section 7).

What the stub cannot show, and 222 owes alone (`spec.md`, section 7): that the root of the *file* decides the rest of layer 2; the order in which a real folder is read; which real conditions make an unreadable path or a space that cannot be read; and which files of a `pero/` folder are workflow files. No kind B case is among them: each of the 48 has its row or its case above.

## The statements, case by case

| Statement | Cases |
| --- | --- |
| FO1 to FO4 | 72; 58 to 60 (action 1); 67 for FO3 |
| FO5 | 73; 82 for a space that only `folder` names |
| FO6 | 97, 100 |
| FO7 | 71; 104, the frozen targets of 154, 156, 151 and 158 |
| SC1 | 82 |
| SC2 | 75 to 81, one variant each; 90 for several faults |
| SC3 | 68 (any bytes), 78 and 80 (what is accepted), 82; rows 24 to 26 and 38 (two records with one file), 49 (a record outside the folder), 39 and 42 (an unreadable `pero` folder and source root), 57 (a root that is the folder) |
| SC4 | 66, 81 |
| SF1 to SF3 | 74; the rows that start “after” a row; 67; 83 for a served stub |
| RL1 | 61, 62, 65, 83; every call of the cases 1 to 82 is complete at its first poll |
| RL2 | 62 to 70: a rejected file, an unreadable path, a space that cannot be read and an unstated folder are all answered 200 |
| RL3 | 62, 63, 64; rows 29, 51 and 53 |
| RL4 | 66 (form), 74; 84 (the path and the text) |
| RL5 | rows 47, 48, 49 and 51; 67 |
| RL6 | rows 4, 9, 15, 19, 24, 31 (layer 1) and 33 to 45 (unreadable paths); 68 |
| RL7 | rows 6, 7, 8, 16, 20, 23, 29 and 52; 85 (the text) |
| RL8 (a) | rows 1, 54 |
| RL8 (b) | rows 10, 11, 21, 22, 30, 44, 55; rejected: 12, 56; 82 for a record without a root |
| RL8 (c) | rows 2, 9, 13, 17, 19, 23, 27, 34, 37, 43, 57; rejected: 3, 14, 18, 28, 30, 35 |
| RL9 | removed: rows 5, 15, 17, 22, 25, 26, 32, 36, 41, 42, 46, 50, 53; kept by a rejected path or a path below one: rows 4, 6, 18, 24, 33, 35, 38, 39, 42, 45; 68, 69, 82 |
| RL10 | the rows with `F`: 3, 12, 14, 18, 28, 30, 35, 56; 70 (no probe); every row that accepts `N3` (a root was passed); 86 (the texts) |
| RL11 | rows 9, 19, 23, 34, 37, 43 |
| RL12 | every `new` of the table (`bob`, `T1`); 64 (`carol`, `alice`, `T2`); 83 (`me`); 91 (how often the clock is read) |
| RL13 | 87 |
| RL14 | the table; 68 and 69; the order: rows 17, 25, 29, 41, 42, 51, 53, and 64 |
| RL15 | step 6 of every row; 63 and 64 for the other spaces; 88 and 89 |
| RL16 | 58, 59, 60; 66; 69 |
| RL17 | 93, 97, 100 |
| F1 to F4 | 101 |
| UT1 to UT6 | 92, 93, 94, 94, 103, 102 |

The cells of the row of `daemon_reload` (`spec.md`, section 4): the effect and the answer are the table and the cases 58 to 70; the three “none” cells are covered by cases that put the command where a neighbouring command gives that code and see a success: a file whose workflow does not exist (rows 27, 57) and a workflow whose file is gone (row 5) for `not_found`; a file that is no workflow (rows 4, 15; case 68) and one that the space refuses (row 3) for `invalid`; and several files with one name (row 6) and a version that a second reload meets again (cases 58 to 60) for `conflict`.

## What 159, 163, 222 and a contracts task change, and why no frozen case breaks

- 159 serves the four run commands that are left: it rewrites its part of case 92, a unit test. No case above calls one of them.
- 163 brings the apply and the delete of the stub into line with 221. The cases above call neither, and case 87 is a unit test.
- 222 decides what the daemon does with a version that has no successor, with a record that has no `source_file`, and what its texts are. The cases 84 to 91 are unit tests and are changed with the stub. No case of kind A holds a text of 5.3 or 5.4, a message of layer 2, the path or the message of the entry of an unstated folder, a version after a removal or a paused state after one (case 101 is the check).
- A contracts task that settles the open points of `spec.md`, section 12 changes sentences of 016 and adds kind B cases. If it allows what the stub refuses today (a record without a `source_file` next to a stated folder; a path at or below an unreadable path; the folder `/`), the cases 76, 80 and 81 change through specification review; every other case stands.
- A task that gives the stub a model of a folder that is not stated keeps the default of `spec.md`, 5.6 for a seed that calls only the functions of today. The cases 66 and 74 rest on it, in its form only.
