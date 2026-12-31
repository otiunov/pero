# 221-apply-versions: test cases

Design iteration 2. The statements (`GN1`, `ST3`, …) are those of section 6 of `spec.md`; `E1` to `E6` are its examples. Changed since iteration 1: the paragraph on what the cases rest on; the conventions of `REC`, with the poll number; the text `POOLED`; the cases 4, 5, 15, 27, 49, 65, 73, 74, 76, 89 and 95 to 97; `removed()` in the cases 20 to 25, 85, 94, 95, 97 and 98; and the new case 110. Every other case is as it was.

## Kinds

- **A**: an acceptance test, frozen, in `tests/acceptance/tests/apply_versions/` (one test target: `main.rs` and its modules). It is written from this file and `spec.md`, against the public interface of `pero-preflight`, `pero-state`, `pero-access`, `pero-config` and `pero-contracts`.
- **U**: a unit test of the developer, inside `crates/pero-preflight`.
- **R**: checked by reading in code review; no test can hold it.

Every case of kind A runs on Linux and on macOS, and none has a condition under which it does not run. What the cases rest on, and what they do not:

- **Not on the user.** No case needs the system to refuse something to its user. A removal that fails is made by the store of the case (`REC` with a failing method) and not by the file system, so no expected value is what a system call answers to one user and not to another. The cases were run as an ordinary user; nobody ran them as the user id 0.
- **Not on a program of the machine.** `echo` is a word of the shell, which layer 2 never looks up (220 D15). The cases name two programs: `only-here-221`, a file that case 49 creates, and `not-here-221`, which no folder of `/usr/bin:/bin` holds.
- **On one mode.** Case 49 (c) gives a file of its own the mode `0o755`. Layer 2 reads the mode of a file and never asks whether the user may run it (220 D13), so the answer is the same for every user.
- **Not on time or on scheduling.** No case sleeps, reads the system time or uses the network, and no expected value depends on when the system runs which thread. Where a case speaks of polls, it makes or counts them itself (“The poll number” below).

## Conventions

**Folders.** `TMP` is the temporary folder of the case, with its canonical path (on macOS a temporary folder is reached through a link, and the paths of messages are compared as text). `APPS` is `TMP/apps`, an empty folder that the case creates. `DATA` is `TMP/data`; the case does not create it, the store does. `DIR` is `DATA/workflows/dev/export`.

**The store.** `FileStore::new(DATA)`. *The files of `DIR`* are the files below it, by their paths relative to `DIR`. A call *changes nothing* when `pero_acceptance::tree(DATA)` is equal before and after it; for a `DATA` that does not exist, when it still does not exist.

**`REC`**, the recording store: a type of the test target that implements `WorkflowStore`, notes the name of the method of every call and passes the call on to the `FileStore`. *The calls* of an action are the names noted during it, in order.

**`REC` with failing methods** answers the calls of the methods that the case names with an error of its own, after noting the call and without passing it on, and passes every other call on. The errors: `accepted_record` answers `Err(ReadWorkflowError::Storage(X))`, and `accept_workflow` and `remove_workflow` answer `Err(ChangeWorkflowError::Storage(X))`, where `X` is `StorageError::Read { path: "/x", source: std::io::Error::other("no") }`; `remove_paused_state` answers `Err(StorageError::Remove { path: "/x/remove_paused_state", source: std::io::Error::other("no") })`, and `remove_last_interval` the same with the path `/x/remove_last_interval`.

**The poll number.** `REC` holds a counter of polls. `counted(action)` sets the counter to 0 and returns a future of the test target around the future of the action: every time it is polled, it adds 1 to the counter and then polls the action once. With every call `REC` notes, beside the name, the value that the counter has when the call starts to run, which is where it notes the name: *the poll number* of the call, which says during which poll of the action the call was made. *One poll number* means that every call of the action has the same. *Polled once by hand* means that the case polls the future itself, once, with a `Context` made of `std::task::Waker::noop()`. A case that names no poll number does not use `counted`.

**`NAMES(answer)`**, the secret provider: a type of the test target that implements `SecretProvider`; `names` counts its calls and returns a clone of the fixed answer, and `fetch` fails the test. `NONE` is `NAMES(Ok(the empty set))`. Where a case names no provider, it is `NONE`.

**The clock.** A `ManualClock` that starts at `T0` = `2026-12-25T03:00:00.000Z`, passed as `SharedClock`. `T+n` is `n` minutes after `T0`; a case sets the clock before the action that names a time. **`COUNT`** is a clock of the test target that implements `Clock`: `now` counts its calls and returns the time of a `ManualClock`, and `sleep_until` fails the test.

**The spaces.** `DEV` is

```rust
TargetSpace {
    name: dev, managed_by: ManagedBy::Api,
    vars: BTreeMap::new(), pools: BTreeMap::new(),
    apps_roots: vec![APPS], path: "/usr/bin:/bin".to_owned(),
    notify_failed: Vec::new(), notify_recovered: Vec::new(),
}
```

`DEV_FOLDER` is `DEV` with `managed_by: ManagedBy::Folder`. `TEAM` is `DEV` with the name `team`, and `TEAM_FOLDER` is `TEAM` with `ManagedBy::Folder`.

**The callers.** `Admitted { identity: Identity::new(name, no groups), scope: Scope::new(map) }`: `alice` with `{dev: Member}`, `bob` with `{dev: Administrator}`, `rita` with `{dev: Reader}`. The actor of each is `Actor::User { name }`.

**The texts.**

| Name | Text | Hash |
| --- | --- | --- |
| `Y1` | `format: 1\nname: export\nsteps:\n  - id: a\n    timeout: 1m\n    run: echo one\n` (74 bytes) | `H1` = `sha256:405b014931fd50b5f1995584cdaddf33f9b396838e5818685b0ac7abe93b7504` |
| `Y2` | `Y1` with `echo two` | `H2` = `sha256:41eb5788205a6c36861142d2010b5d115abf641cdb794d0402160d79715997d8` |
| `Y3` | `Y1` with `echo three` | `ContentHash::of` of its bytes |
| `CRLF` | `Y1` with every `\n` replaced by `\r\n` | `sha256:03cd940773fe47f68234defa4b54e584977af6524b09ffd468793f3baa769e2d` |
| `OTHER` | `Y1` with `name: nightly-load` | |
| `NOVAR` | `Y1` with the line `vars: [MISSING]\n` after the line `name: export\n` | |
| `SECRET` | `Y1` followed by the line `    secrets: [TOKEN]\n` | |
| `DOT` | `Y1` with the line `    workdir: ./app\n` before the line `    run: echo one\n` | |
| `NOTYAML` | `format: 1\nname: export\nsteps: [\n` | |
| `NUL` | `format: 1\nname: export\u{0}\nsteps: []\n` | |
| `POOLED` | `format: 1\nname: export\nsteps:\n  - id: a\n    timeout: 1m\n    pool: gpu\n    run: only-here-221 one\n` | |

`FRAME` is `the workflow file fails the preflight check, finding 1 of 1: `.

**The actions.** `apply(caller, text, root, base)` is `apply_workflow(&store, &NONE, &clock, &caller, &DEV, WorkflowApplyRequest { space: dev, yaml: text, source_root: root, base_version: base }).await`. `delete(caller, at)` is `delete_workflow(&store, &caller, &DEV, WorkflowDeleteRequest { space: dev, workflow: export }, at).await`. A case that uses another store, provider, clock or space says so. `api(error)` is `ApiError::from(error)`, written here as `code / message`.

**Records.** `rec(version, hash, at, by, through, root, file)` is `AcceptedWorkflow { format: FormatVersion::V1, space: dev, workflow: export, version, hash, accepted_at: at, accepted_by: by, through, source_root: root, source_file: file }`, and `ver(…)` is `AcceptedVersion::new` of it; `-` stands for `None`. The file `accepted.json` of a workflow is compared with `to_json` of its record, and `removed.json` likewise. *The trail* is `store.audit_trail(&dev, &export).await`: its `damaged` is empty, and its `records` are compared with a list of `acc(version, hash, through, at, by)`, which is `AuditRecord { format: AuditRecord::FORMAT, at, by, space: dev, workflow: export, event: AuditEvent::WorkflowAccepted { version, hash, through } }`, and of `del(version, at, by)`, the same with `AuditEvent::WorkflowDeleted { version }`.

**Leftovers by hand.** `PL(flag)` is the file `DIR/paused.json`, written by the case with its folders, with the bytes of `PausedState { format: PausedState::FORMAT, space: dev, workflow: export, paused: flag, changed_at: 2026-12-24T00:00:00.000Z, changed_by: Actor::User { name: "carol" } }.to_json()`. `LL` is the file `DIR/last-interval.json` with the bytes of `LastInterval { format: LastInterval::FORMAT, space: dev, workflow: export, interval: 2026-12-24T00:00:00.000Z to 2026-12-24T01:00:00.000Z }.to_json()`. `PW(flag)` and `LW` are the same two documents written through `store.write_paused_state` and `store.write_last_interval`, for a workflow that exists.

**The starts.**

- `S0`: nothing; `DATA` does not exist.
- `S1`: `S0`, then at `T0` `apply(alice, Y1, -, -)`: the version 1.
- `S2`: `S1`, then at `T+1` `apply(bob, Y2, -, -)`: the version 2.
- `SD`: `S2`, then `delete(alice, T+4)`.

**The log.** The test target installs one listener of the `log` facade, once, with the level `Trace`, as `tests/acceptance/tests/config_secrets/leaks.rs` does. It keeps the level, the text and the thread of every record. *The records of a case* are those that were written on the thread of the case or whose text holds `TMP`.

**A runtime of its own.** The cases 43 to 45 and 65 (a) build `tokio::runtime::Builder::new_current_thread().max_blocking_threads(1).build_local(Default::default())` and end it with `shutdown_background()`. *The pool is held* when a closure given to `spawn_blocking` has told the case that it runs and then waits on a `std::sync::mpsc` channel of the case; *the gate opens* when the case sends on that channel and awaits the closure. *Polled n times* means: the future of the action is polled once and the case then yields with `tokio::task::yield_now().await`, n times. Every other async case is `#[tokio::test(flavor = "local")]`.

## 1. The surface

**`LAB`, the configuration of the cases 4 and 5.** The case writes it itself. Below `TMP` it makes the empty folder `spaces`, the folder `spaces.d`, the main file `pero.toml` with the one line `path = "/opt/x:/bin"`, and the space file `spaces.d/lab.toml` with this text, in which `TMP` stands for the path of `TMP`:

```toml
managed_by = "api"
apps_root = "TMP/apps-lab"

[vars]
REGION = "eu"

[pools]
db = 2

[[notify.failed]]
workdir = "hooks"
run = "./page.sh"
timeout = "2m"

[[notify.recovered]]
run = "echo recovered"
timeout = "30s"
```

`config` is `Config::load` of `TMP/pero.toml` with an `Environment` of exactly four variables: `PERO_DAEMON_SPACES_ROOT` = `TMP/spaces`, `PERO_DAEMON_APPS_ROOT` = `TMP/apps-main`, `PERO_DAEMON_DATA_ROOT` = `/x/data` and `PERO_DAEMON_SOCKET` = `/x/pero.sock`. `space` is the space `lab` of `Spaces::load(&config)`. The folders `TMP/apps-lab`, `TMP/apps-main` and `/x` are not made; the load asks for none of them. `LAB_VALUE` is

```rust
TargetSpace {
    name: lab, managed_by: ManagedBy::Api,
    vars: {REGION: "eu"},
    pools: {db: Pool { owner: PoolOwner::Space(lab), limit: 2 }},
    apps_roots: vec![TMP/apps-lab, TMP/apps-main], path: "/opt/x:/bin",
    notify_failed: vec![Hook { workdir: Some("hooks"), run: "./page.sh", timeout: Some(2 minutes), secrets: vec![] }],
    notify_recovered: vec![Hook { workdir: None, run: "echo recovered", timeout: Some(30 seconds), secrets: vec![] }],
}
```

Each of its eight members differs from the empty value of its type and from the default of the configuration (`managed_by` is `Api`, where the default is `Folder`), and the two lists of commands differ from each other, as the two apps roots do: an `of` that leaves a member out, or that takes one member for another, fails case 4.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | | `use pero_preflight::{Applied, ApplyError, DeleteError, TargetSpace, apply_workflow, delete_workflow};` and, beside them, `CheckEnvironment`, `EnvironmentCheck`, `FileReport`, `check_environment`, `check_file`, `MAX_FINDINGS`, `MESSAGE_CHARS` | Compiles | GN1 | A |
| 2 | `S0` | A generic function `async fn through<S: WorkflowStore, P: SecretProvider>(store: &S, secrets: &P, …)` calls `apply_workflow` and `delete_workflow`; the case calls it with `REC`, which borrows the `FileStore` and holds a `RefCell`, and with `NONE`, which holds a `Cell` or a `RefCell` | Compiles; the apply of `Y1` answers `created`, the delete answers `Ok` | GN2 | A |
| 3 | `S0` | In a task started with `tokio::task::spawn_local`, which owns an `Rc<FileStore>`, clones of the clock, of `alice` and of `DEV`, and a `NONE` of its own: `apply_workflow(&*store, …)` of `Y1` | The task returns `Ok` with the outcome `created` | GN2 | A |
| 4 | `LAB` | `TargetSpace::of(&config, space)` | The value equals `LAB_VALUE`. And member by member it is what TS1 names: `name == *space.name()`, `managed_by == space.managed_by()`, `vars == *space.vars()`, `pools == *space.pools()`, `apps_roots == space.apps_roots()`, `path == config.path()`, `notify_failed == space.notify_failed()`, `notify_recovered == space.notify_recovered()`. A clone of the value equals it, and it differs from a clone with another `path` | TS1 | A |
| 5 | `LAB`; `target` is the value of case 4; `names` is a set with `TOKEN`, `error` is `SecretsError::UnknownSpace { space: lab }` | `target.environment(Ok(&names), Some("/src"))` and `target.environment(Err(&error), None)` | Each equals, member by member (`space`, `vars`, `pools`, `apps_roots`, `path`, `notify_failed`, `notify_recovered`, `source_root`, and `secrets` by `is_ok` and by the set), `CheckEnvironment::of(&config, space, …)` with the same two arguments | TS2 | A |
| 6 | `S0`. `SYS` is `DEV` with the name `system`; the caller `root` has `{system: Administrator}`; the provider is `NAMES(Err(SecretsError::UnknownSpace { space: system }))`. The case first calls `store.accept_workflow` with `NewVersion { space: system, workflow: export, yaml: Y1, accepted_at: 2026-12-25T02:00:00.000Z, accepted_by: Actor::Daemon, through: AcceptedThrough::BuiltIn, source_root: None, source_file: None }` and no base version | At `T0`, `apply_workflow` with `SYS`, `root` and a request for the space `system` with `Y2`; then `delete_workflow` for `system` and `export` at `T+4` | The apply: `replaced`, `accepted` has the version 2, `H2`, `T0`, `Actor::User { name: "root" }`, `apply`; `previous` has the version 1, `Actor::Daemon` and `built_in`. The delete: `Ok` with `deleted.version == 2`. Afterwards `accepted_record(&system, &export)` is `None` | TS3, ST7 (5), DL5 | A |

## 2. The errors as values

Each row builds the value by hand and checks `to_string()`, `code()`, whether `std::error::Error::source` is `Some`, and `ApiError::from`, which equals `ApiError::new(code, text)`. Each row of a `DeleteError`, the cases 20 to 25, also checks `removed()`: it is `true` for the values of the cases 23 and 24 and `false` for every other value, the four of case 25 included (ER7).

| # | Value | Text | Code | Source | Checks | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| 7 | `ApplyError::NotAdmitted { command: "workflow_apply", space: dev }` | `workflow_apply was called for the space dev without an admission of the caller to it` | `internal` | none | ER1, ER2, ER5 | A |
| 8 | `ApplyError::OtherSpace { command: "workflow_apply", space: dev, given: team }` | `workflow_apply was called for the space dev with the values of the space team` | `internal` | none | ER1, ER5 | A |
| 9 | `ApplyError::Request(e)` for `e` = `ApiError::new(ErrorCode::BadRequest, "x is wrong")`, and for `e` with `ErrorCode::Forbidden` | `x is wrong` | `bad_request`, and `forbidden` for the second | none | ER1, ER2: `ApiError::from` equals `e` | A |
| 10 | `ApplyError::FolderManaged { space: team }` | `the space team is managed through its folder: its workflows are changed there` | `conflict` | none | ER1; the example of 016 B24 | A |
| 11 | `ApplyError::Worker { source }`, where `source` is the `JoinError` of a task that the case started with `spawn_local(std::future::pending::<()>())` and aborted | `the check of the workflow file did not finish` | `internal` | `Some` | ER1, ER5 | A |
| 12 | `ApplyError::Refused { report }`, where `report` is `check_file(NOVAR.as_bytes(), &DEV.environment(Ok(&empty), None)).report` | `FRAME` + `the space dev has no variable MISSING` | `invalid` | none | ER1, ER2: `Some(ApiError::from(value)) == report.refusal()` | A |
| 13 | `ApplyError::Refused { report }`, where `report` is that of `check_file` for `Y1`, which has no finding | `the workflow file fails the preflight check` | `invalid` | none | 5.2, the last paragraph | A |
| 14 | `ApplyError::Leftover { space: dev, workflow: export, source: Box::new(StorageError::Remove { path: "/d/paused.json", source: io::Error::other("no") }) }` | `the workflow export of the space dev was not created: the paused state or the last interval that an earlier workflow of that name left could not be removed` | `internal` | `Some`, with the text `cannot remove the file /d/paused.json` | ER1, ER5 | A |
| 15 | `ApplyError::DamagedRecord { workflow: export, path: "/d/accepted.json", source }`, where `source` is the error of `AcceptedWorkflow::from_json(b"")` | `the record of the workflow export is damaged, and a base version cannot be compared with it: an apply without a base version replaces the file /d/accepted.json` | `internal` | `Some` | ER1, ER5 | A |
| 16 | `ApplyError::Store(ChangeWorkflowError::Conflict { space: dev, workflow: export, base: 1, found: Some(2) })`, and the same with `found: None` | `the workflow export of the space dev is not at the version 1: its accepted version is 2`, and `the workflow export of the space dev is not at the version 1: it does not exist` | `conflict` | none | ER1 | A |
| 17 | `ApplyError::Store(ChangeWorkflowError::VersionOverflow { space: dev, workflow: export })` | `the workflow export of the space dev has the version 4294967295, and there is no next one` | `internal` | none | ER1; D12 | A |
| 18 | `ApplyError::Store(ChangeWorkflowError::AuditFull { space: dev, workflow: export })` | `the audit trail of the workflow export of the space dev has the number 4294967295, and there is no next one` | `internal` | none | ER1; D12 | A |
| 19 | `ApplyError::Store(ChangeWorkflowError::Storage(StorageError::Read { path: "/d/x", source: io::Error::other("no") }))` | `cannot read the file /d/x` | `internal` | `Some` | ER1, ER5 | A |
| 20 | `DeleteError::NotAdmitted { command: "workflow_delete", space: dev }` and `DeleteError::OtherSpace { command: "workflow_delete", space: dev, given: team }` | `workflow_delete was called for the space dev without an admission of the caller to it`, and `workflow_delete was called for the space dev with the values of the space team` | `internal` | none | ER1, ER7 | A |
| 21 | `DeleteError::FolderManaged { space: team }` | The text of case 10 | `conflict` | none | ER1, ER7 | A |
| 22 | `DeleteError::NotFound { space: dev, workflow: export }` | `the workflow export has no accepted version in the space dev` | `not_found` | none | ER1, ER7 | A |
| 23 | `DeleteError::Damaged { space: dev, workflow: export, path: "/d/accepted.json", version: 3 }` | `the workflow export of the space dev was deleted, and its record /d/accepted.json was damaged: the version that was deleted cannot be shown` | `internal` | none | ER1, ER7 | A |
| 24 | `DeleteError::Leftover { space: dev, workflow: export, source }` with the source of case 14 | `the workflow export of the space dev was deleted, and its paused state or its last interval could not be removed` | `internal` | `Some` | ER1, ER5, ER7 | A |
| 25 | `DeleteError::Store(e)` for `e` of the cases 16 (with `found: Some(2)`), 17, 18 and 19 | The text of `e` | `internal` for each, also for the `Conflict` | as `e` | ER1: every `e` of a delete is `internal`; ER7 | A |
| 26 | Every value of the cases 7 to 25 | The text starts with a lower-case letter and does not end with a full stop | | | ER4 | A |
| 27 | `DeleteError::Damaged` with a `path` of 5,000 letters `a`; and `ApplyError::DamagedRecord { workflow: export, path, source }` with a `path` of `/` and 5,000 letters `a` and the source of case 15 | Of each, `ApiError::from(value).message` has exactly `MAX_MESSAGE_CHARS` characters, the first of `to_string()`. The message of the first holds `was deleted`, and that of the second holds `an apply without a base version replaces the file /aaa`: the cut takes the end of the path and leaves what the caller has to know | | | ER2; 5.3, the last paragraph | A |
| 28 | | `std::mem::size_of::<ApplyError>()` and `std::mem::size_of::<DeleteError>()` | Each is less than 128 | | ER6 | A |

## 3. Apply: what is accepted

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 29 | `S0` | At `T0`, `apply(alice, Y1, Some("/home/alice/portal"), -)` | `Ok(applied)`. `applied.response` equals `WorkflowApplyResponse { space: dev, workflow: export, outcome: ApplyOutcome::Created, previous: None, accepted: ver(1, H1, T0, alice, apply, /home/alice/portal, -) }`, and its JSON is that of E1. `applied.damaged` is `None`; `applied.definition.name` is `export`. The files of `DIR` are exactly `accepted.json` (the record), `v1.yaml` (the bytes of `Y1`) and `audit/0000000001.json`. The trail is `[acc(1, H1, apply, T0, alice)]` | ST1, ST2, ST7 (1), AN1, AN2, E1 | A |
| 30 | After 29 | `store.accepted_workflow(&dev, &export)` | `Some(AcceptedCopy { record: rec(1, H1, T0, alice, apply, /home/alice/portal, -), yaml: Y1 })` | AN3 | A |
| 31 | After 29 | At `T+1`, `apply(bob, Y1, Some("/home/alice/portal"), -)` | `Ok`: `unchanged`; `accepted` is `ver(1, H1, T0, alice, apply, /home/alice/portal, -)` and `previous` is `Some` of the same. The call changes nothing | ST7 (3), AN2 | A |
| 32 | After 29 | At `T+2`, `apply(bob, Y1, Some("/home/bob/portal"), -)`; then the same call again at `T+3` | The first: `unchanged`; `accepted` is `ver(1, H1, T0, alice, apply, /home/bob/portal, -)`, `previous` is `ver(1, H1, T0, alice, apply, /home/alice/portal, -)`; `accepted.json` is the record with Bob’s root; `v1.yaml` is as it was; the trail is `[acc(1, H1, apply, T0, alice), acc(1, H1, apply, T+2, bob)]`. The second changes nothing, and its `previous` equals its `accepted` | ST7 (3), AN2, E2; D8 | A |
| 33 | `S0`, then at `T0` `apply(alice, Y1, Some("/r"), -)` | At `T+1`, `apply(alice, Y1, -, -)`; then the same call again | The first: `unchanged`, `accepted.source_root` is `None`, `previous.source_root` is `Some("/r")`, and the one new file of `DIR` is `audit/0000000002.json`. The second changes nothing | ST7 (3) | A |
| 34 | After 32 (the version 1, Bob’s root) | At `T+3`, `apply(bob, Y2, -, Some(1))` | `Ok`: `replaced`; `accepted` is `ver(2, H2, T+3, bob, apply, -, -)`; `previous` is `ver(1, H1, T0, alice, apply, /home/bob/portal, -)`. The files of `DIR` are exactly `accepted.json`, `v2.yaml` (the bytes of `Y2`) and `audit/0000000001.json` to `audit/0000000003.json`; the third record of the trail is `acc(2, H2, apply, T+3, bob)` | ST7 (2), ST7 (4), AN2, E3 | A |
| 35 | `S1` | At `T+1`, `apply(bob, Y2, -, -)` | `replaced`, the version 2, `previous.version` 1 | ST7 (2) | A |
| 36 | `S2` | At `T+2`, `apply(alice, Y1, -, -)` | `replaced`; `accepted` is `ver(3, H1, T+2, alice, apply, -, -)`. Of the copies only `v3.yaml` is there, with the bytes of `Y1` | ST7 (2): only the accepted hash counts | A |
| 37 | `S1` | `apply(alice, OTHER, -, -)` | `Ok`: `created`; `response.workflow` and `definition.name` are `nightly-load`. `store.workflow_names(&dev)` holds `export` and `nightly-load`. Everything below `DIR` is as it was | CK6, AN2 | A |
| 38 | `S0`; the case calls `store.accept_workflow` with `NewVersion { space: dev, workflow: export, yaml: Y1, accepted_at: 2026-12-25T02:00:00.000Z, accepted_by: Actor::Daemon, through: AcceptedThrough::Reload, source_root: Some("/srv/src"), source_file: Some("/srv/src/pero/export.yaml") }` and no base version | At `T0`, `apply(alice, Y1, Some("/home/alice/portal"), -)`; then at `T+1`, `apply(bob, Y2, -, -)` | The first: `unchanged`; `accepted` is `ver(1, H1, 02:00, Actor::Daemon, reload, /home/alice/portal, /srv/src/pero/export.yaml)` and `previous` the same with the root `/srv/src`. The second: `replaced`; `accepted` is `ver(2, H2, T+1, bob, apply, -, -)`, without a `source_file`; `previous` is the `accepted` of the first | ST7 (2), ST7 (3), ST7 (5) | A |
| 39 | `S0` | `apply(alice, CRLF, -, -)` | `created`; `accepted.hash` is the hash of the table and equals `ContentHash::of(CRLF.as_bytes())`; the bytes of `v1.yaml` are those of `CRLF` | ST2, ST7 (1) | A |
| 40 | `S0`; `BIG` is `Y1` followed by 131,035 times `#\n`, which is 262,144 bytes | `apply(alice, BIG, -, -)`; then `apply(alice, BIG + "#\n", -, -)` | The first: `created`, and `v1.yaml` has 262,144 bytes. The second: `Err(Refused { .. })` with `api` = `invalid / ` + `FRAME` + `the workflow file has 262146 bytes, and a workflow file has at most 262144`, and it changes nothing | ST2, CK5 | A |
| 41 | `S0` | `apply(alice, Y1, -, -)`, then the same call again | In both answers `definition` equals `check_file(Y1.as_bytes(), &DEV.environment(Ok(&empty), None)).workflow`, which is `Some` | CK6, AN1 | A |
| 42 | `S0`; `TMP/clone/app` is a folder | (a) `apply(alice, DOT, Some(TMP/clone), -)`; (b) from `S0`, `apply(alice, DOT, -, -)`; (c) from `S0`, `apply(alice, DOT, Some("/nonexistent-221"), -)`; (d) from `S0`, `apply(alice, Y1, Some("/a/../b/"), -)` | (a) `created`, and `accepted.source_root` is `Some(TMP/clone)`. (b) `invalid / ` + `FRAME` + `a: the working directory "./app" is relative to the source of the workflow, and the workflow has no source root`. (c) `invalid / ` + `FRAME` + `a: the working directory "./app" is not found: nothing is at /nonexistent-221/app`. (d) `created`, and `accepted.source_root` is `Some("/a/../b/")`, as it was written. (b) and (c) change nothing | CK2, ST2; 016 B29 | A |

## 4. Apply: the check, its thread and the time

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 43 | `S0`; a runtime of its own; the pool is held; the store is `REC`, the provider `NONE`, the clock `COUNT` at `T0` | The apply of `Y1` by `alice` is polled 200 times; then the gate opens and the apply is awaited | While the pool is held: every poll is pending, the calls are `[]`, `names` was called once, `now` was not called, and `DATA` does not exist. After the gate: `Ok` with `created`; the calls are `[accepted_record, remove_paused_state, remove_last_interval, accept_workflow]`; `now` was called once | CK1, CK2, CK3, GN4; 220 T1 | A |
| 44 | As 43, with a `ManualClock` at `T0` | The apply is polled 50 times; the clock is set to `2026-12-25T04:00:00.000Z`; the gate opens; the apply is awaited | `accepted.accepted_at` is `2026-12-25T04:00:00.000Z`, and the trail is `[acc(1, H1, apply, 04:00, alice)]` | ST1; D7 | A |
| 45 | As 43 | The apply is polled 50 times and dropped; the gate opens; the case awaits one more `spawn_blocking(\|\| ())` | Every poll was pending. Afterwards `DATA` does not exist | CK3 | A |
| 46 | `S0`; the store is `REC`, the clock `COUNT` | `apply(alice, NOTYAML, -, -)` | `Err(Refused { report })`; `report` equals `check_file(NOTYAML.as_bytes(), &DEV.environment(Ok(&empty), None)).report`; `report.layers` is `[CheckLayer::File]`; `api` equals `report.refusal()`, its code is `invalid`, and its message starts with `FRAME`. The calls are `[]`, `names` was called once, `now` was not called, and `DATA` does not exist | CK5, GN4, ER2; 016 B29 | A |
| 47 | `S0`, and again from `S2` | `apply(alice, NOVAR, -, base)` for `base` = `-`, `Some(0)`, `Some(1)` and `Some(2)` | Each: `Err(Refused { report })` with `report.layers` = `[CheckLayer::File, CheckLayer::Environment]`, equal to the report of `check_file` in place; `api` = `invalid / ` + `FRAME` + `the space dev has no variable MISSING`. Each changes nothing | CK5, ER3, E6; 016 B30: `invalid` comes before the base version | A |
| 48 | `S0` for each | (a) `SECRET` with `NAMES(Ok({TOKEN}))`; (b) `SECRET` with `NONE`; (c) `SECRET` with `NAMES(Err(SecretsError::UnknownSpace { space: dev }))`; (d) `Y1` with the provider of (c) | (a) `created`. (b) `invalid / ` + `FRAME` + `a: the secret TOKEN is not defined in the space dev`. (c) `invalid / ` + `FRAME` + `there is no space dev`. (d) `created`. In each, `names` was called exactly once | CK1, CK2 | A |
| 49 | `S0` for each | (a) `NOVAR` with a space that is `DEV` with `vars` = `{MISSING: "x"}`. (b) `Y1` with a space that is `DEV` with `apps_roots` = `[TMP/nowhere]`, which does not exist. (c) The case makes the folder `TMP/bin` and in it the file `only-here-221` with the bytes `#!/bin/sh\n` and the mode `0o755`. `GPU` is `DEV` with `pools` = `{gpu: Pool { owner: PoolOwner::Daemon, limit: 1 }}` and `path` = `TMP/bin`. `POOLED` is applied with `GPU`, and from `S0` again with `DEV`. (d) `Y1` with a space that is `DEV` with `notify_failed` = `[Hook { workdir: None, run: "not-here-221 now", timeout: Some(30 seconds), secrets: vec![] }]`. (e) `Y1` with a space that is `DEV` with that list as `notify_recovered` | (a) `created`. (b) `Err(Refused { report })`, where `report` equals that of `check_file` in place with the environment of the same space and has one finding; `api` = `invalid / ` + `FRAME` + `a: the working directory of a command that names none is not found: nothing is at TMP/nowhere`. (c) With `GPU`: `created`. With `DEV`: `Err(Refused { report })` with the report of `check_file` in place, which has two findings; `api` = `invalid / the workflow file fails the preflight check, finding 1 of 2: a: the space dev has no pool gpu`. (d) `Err(Refused { report })` with the report of `check_file` in place, which has one finding; `api` = `invalid / ` + `FRAME` + `notify_failed.0: run starts with the program "not-here-221", which is in no folder of the PATH that the configuration gives to steps`. (e) The same with `notify_recovered.0` in the place of `notify_failed.0`. No refused call changes anything | CK2, TS3: the check uses the variables, the apps roots, the pools, the `path` and both lists of default commands of the space it is given | A |
| 50 | `S0` | `apply(alice, "", -, -)`; `apply(alice, NUL, -, -)` | The first: `invalid / ` + `FRAME` + `the workflow file is empty: it has no fields`. The second: `Err(Refused { report })` with the report of `check_file` in place. Neither panics, neither changes anything, and the case has no log record | CK5, GN5, LG2 | A |
| 51 | | Reading: `check_file` is called at one place of the code of this task, inside the closure given to `tokio::task::spawn_blocking`; the closure captures owned values only; nothing lowers the stack of the thread | | CK2; 220 T1, T2 | R |
| 52 | | Reading: a `JoinError` of that task is returned as `Worker { source }` before any store call | | CK4 | R |

## 5. Apply: the checks in front

In each case the store is `REC`, the provider counts and the clock is `COUNT`. *Untouched* means: the calls are `[]`, `names` was not called, `now` was not called, and the call changes nothing.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 53 | `S0`, and again from `S1` | `apply_workflow` with `DEV_FOLDER`, `alice` and (a) `Y1`, no base; (b) `NOTYAML`, the base `Some(9)` | Each: `Err(FolderManaged { space: dev })`; `api` = `conflict / the space dev is managed through its folder: its workflows are changed there`; untouched | FR4, ER3; 016 B24 | A |
| 54 | `S0` | `apply(caller, Y1, -, -)` for a caller named `alice` with the scope (a) `{dev: Reader}`; (b) `{team: Administrator}`; (c) `{dev: Reader, team: Administrator}`; (d) the empty map | Each: `Err(NotAdmitted { command: "workflow_apply", space: dev })`; `api` = `internal / workflow_apply was called for the space dev without an admission of the caller to it`; untouched | FR1 | A |
| 55 | `S0` | `apply_workflow` with `TEAM`, `alice` and a request for the space `dev` with `Y1` | `Err(OtherSpace { command: "workflow_apply", space: dev, given: team })`; `api` = `internal / workflow_apply was called for the space dev with the values of the space team`; untouched | FR2 | A |
| 56 | `S0` | `apply(alice, Y1, Some("relative/root"), -)`; `apply(alice, Y1, Some(""), -)` | Each: `Err(Request(e))`, where `e` equals the error of `validate()` of the same request: `bad_request / the request of workflow_apply is not valid: the member source_root is not an absolute path`; `ApiError::from` equals `e`; untouched | FR3; 016 Q13 | A |
| 57 | `S0`. `elsewhere` is a caller with `{team: Administrator}` | Requests for the space `dev`: (1) `elsewhere`, `TEAM_FOLDER`, `NOTYAML`, the root `x`; (2) `alice`, `TEAM_FOLDER`, `NOTYAML`, the root `x`; (3) `alice`, `DEV_FOLDER`, `NOTYAML`, the root `x`; (4) `alice`, `DEV_FOLDER`, `NOTYAML`, the root `/x`, the base `Some(9)`; (5) `alice`, `DEV`, `NOTYAML`, the root `/x`, the base `Some(9)` | The codes and variants, in this order: (1) `internal`, `NotAdmitted`; (2) `internal`, `OtherSpace`; (3) `bad_request`, `Request`; (4) `conflict`, `FolderManaged`; (5) `invalid`, `Refused` | FR1 to FR4, CK5: the order | A |
| 58 | `S0`; the caller is `Admitted { identity: Identity::new("alice", ["ops", "staff"]), scope: {dev: Member} }` | `apply(caller, Y1, -, -)` | `accepted.accepted_by` is `Actor::User { name: "alice" }`, and the audit record names the same actor | FR5, ST2 | A |
| 59 | `S0`; the clock is `COUNT`; the provider counts | In this order: `apply(rita, Y1, -, -)`; the call of case 55; `apply(alice, Y1, Some("x"), -)`; the call of case 53 (a); `apply(alice, NOVAR, -, -)`; `apply(alice, Y1, -, Some(1))`; `apply(alice, Y1, -, -)`; the same again; `apply(alice, Y2, -, Some(1))` | The calls of `now` during each: 0, 0, 0, 0, 0, 1, 1, 1, 1. The calls of `names` during each: 0, 0, 0, 0, 1, 1, 1, 1, 1. `sleep_until` was never called | GN4, CK1, ST1 | A |

## 6. Apply: the store calls and the base version

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 60 | `S0`; the store is `REC` | In this order: `apply(alice, Y1, -, -)`; `apply(alice, Y2, -, -)`; `apply(alice, Y2, -, -)`; `apply(alice, Y1, -, Some(2))`; `apply(alice, Y2, -, Some(2))`; `apply(alice, NOVAR, -, -)` | The calls of each: `[accepted_record, remove_paused_state, remove_last_interval, accept_workflow]` (created); `[accepted_record, accept_workflow]` (replaced); `[accepted_record, accept_workflow]` (unchanged); `[accept_workflow]` (replaced, the version 3); `[accept_workflow]` (a conflict); `[]` (refused) | ST3 | A |
| 61 | `S2` | `apply(alice, Y1, -, Some(1))`; `apply(alice, Y1, -, Some(0))`; `apply(alice, Y1, -, Some(7))`; `apply(alice, Y2, -, Some(1))`, which is the accepted text | The first: `Err(Store(ChangeWorkflowError::Conflict { space: dev, workflow: export, base: 1, found: Some(2) }))`; `api` = `conflict / the workflow export of the space dev is not at the version 1: its accepted version is 2`, and its JSON is that of E4. The second and the third: the same with `0` and with `7`. The fourth: the text of the first. Each changes nothing | ST7 (4), ER3, E4; 016 B30 | A |
| 62 | `S0`; then again from `SD` | From `S0`: `apply(alice, Y1, -, Some(1))` and `apply(alice, Y1, -, Some(0))`. From `SD`: `apply(alice, Y1, -, Some(2))` | `conflict / the workflow export of the space dev is not at the version 1: it does not exist`; the same with `0`; and `… is not at the version 2: it does not exist`. Each changes nothing; from `S0`, `DATA` still does not exist | ST7 (4), ER3 | A |
| 63 | `S1` | `apply(alice, Y1, -, Some(1))` | `unchanged`; the call changes nothing | ST7 (3), ST7 (4) | A |
| 64 | `S1` | `tokio::join!(apply(alice, Y2, -, Some(1)), apply(bob, Y3, -, Some(1)))` | Exactly one is `Ok`, with `replaced` and the version 2; the other is `Err(Store(Conflict { base: 1, found: Some(2), .. }))`. The record names the hash and the caller of the one that is `Ok` | ST4, GN6; 016 B30 | A |
| 65 | (a) `S0`, `PL(false)` and `LL`; a runtime of its own; the pool is held; the store is `REC`. (b) On the runtime of every other case: `S0`, `PL(false)` and `LL`; the store is `REC` | (a) `counted(apply(alice, Y1, -, -))` is polled 50 times; then the gate opens and it is awaited. (b) In this order, each through `counted` and awaited: `apply(alice, Y1, -, -)`; `apply(alice, Y2, -, -)`; `apply(alice, Y2, Some("/x"), -)`; `apply(alice, Y1, -, Some(2))` | (a) Each of the 50 polls is pending, and after them `REC` has noted no call. The apply is `Ok` with `created`. The calls are `[accepted_record, remove_paused_state, remove_last_interval, accept_workflow]`; they have one poll number, and it is greater than 50. Afterwards `store.paused_state` and `store.last_interval` are `None`. (b) `created` with four calls, `replaced` with two, `unchanged` with two, `replaced` with one; the calls of each action have one poll number | ST4, PS1; D11 | A |
| 66 | `S0`, `PL(true)` and `LL`; the store is `REC` with the failing method `accept_workflow` | `apply(alice, Y1, -, -)` | `Err(Store(ChangeWorkflowError::Storage(StorageError::Read { .. })))`; `api` = `internal / cannot read the file /x`; `source()` is `Some`. The calls are `[accepted_record, remove_paused_state, remove_last_interval, accept_workflow]`. `DIR/paused.json` and `DIR/last-interval.json` are gone, and no workflow exists | ST6, ER3, ER5 | A |
| 67 | `S0` and `PL(true)`; the store is `REC` with the failing method `accepted_record` | `apply(alice, Y1, -, -)` | `Ok` with `created`. The calls are `[accepted_record, accept_workflow]`. `store.paused_state` of the `FileStore` is `Some` with `paused` true | ST3, the last paragraph | A |
| 68 | | Reading: in `apply_workflow` and in `delete_workflow`, nothing is awaited between the first and the last store call but the store calls | | ST4, DL2 | R |

## 7. The paused state and the last interval

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 69 | `S0`, `PL(false)` and `LL`; then again with `PL(true)` and `LL` | `apply(alice, Y1, -, -)` | `created`, the version 1. `store.paused_state` and `store.last_interval` are `None`; the files `DIR/paused.json` and `DIR/last-interval.json` are gone | PS1, ST3 | A |
| 70 | `SD`, then `PL(true)` | At `T+6`, `apply(alice, Y2, -, -)` | `created`, the version 3, no `previous`; `store.paused_state` is `None` | PS1, DL6 | A |
| 71 | `S1`, then `PW(true)` and `LW` | In this order: `apply(alice, Y2, -, -)` (replaced); `apply(alice, Y2, Some("/x"), -)` (unchanged, the root changes); the same again (nothing changes); `apply(alice, Y1, -, Some(2))` (replaced) | After each, `store.paused_state` is `Some` of the document that was written, and `store.last_interval` too | PS2; 016 B31 | A |
| 72 | `S0`, `PL(false)` and `LL` | `apply(alice, Y1, -, Some(1))`; `apply(alice, NOVAR, -, -)` | The first is `conflict` (`… is not at the version 1: it does not exist`), the second `invalid`. Each changes nothing | PS3, ER3 | A |
| 73 | `S0`, `PL(true)` and `LL`; the store is `REC` with the failing method `remove_paused_state` | `apply(alice, Y1, -, -)` | `Err(Leftover { space: dev, workflow: export, source })`, where `*source` is `StorageError::Remove { path, .. }` with `path` = `/x/remove_paused_state`; `api` = `internal / ` + the text of case 14; `source()` is `Some`. The calls are `[accepted_record, remove_paused_state]`. The call changes nothing; no workflow exists | ST5, ER3 | A |
| 74 | `S0`, `PL(true)` and `LL`; the store is `REC` with the failing method `remove_last_interval` | `apply(alice, Y1, -, -)` | `Err(Leftover { .. })` with `StorageError::Remove { path, .. }`, `path` = `/x/remove_last_interval`. The calls are `[accepted_record, remove_paused_state, remove_last_interval]`. `DIR/paused.json` is gone, and `DIR/last-interval.json` is as it was; no workflow exists | ST5, ER3 | A |

## 8. A record that is damaged or cannot be used

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 75 | `S2`, then `PW(true)`; then `DIR/accepted.json` is replaced by an empty file. The store is `REC` | At `T+7`, `apply(alice, Y1, -, -)` | `Ok`: `created`, no `previous`, `accepted` is `ver(3, H1, T+7, alice, apply, -, -)`; `damaged` is `Some(DIR/accepted.json)`. The calls are `[accepted_record, accept_workflow]`. `store.paused_state` is still `Some` with `paused` true. The records of the case are exactly one: level `Warn`, text `the workflow export of the space dev was accepted as the version 3 over a damaged file: DIR/accepted.json` | DM1, PS2, LG1, LG2 | A |
| 76 | The start of 75 | `apply(alice, Y1, -, Some(2))` | `Err(DamagedRecord { workflow: export, path, source })` with `path` = `DIR/accepted.json` and `source` a `ReadError::Invalid`; `api` = `internal / the record of the workflow export is damaged, and a base version cannot be compared with it: an apply without a base version replaces the file DIR/accepted.json`; `source()` is `Some`. The call changes nothing, and the case has no log record | DM2, ST6, ER3, LG2 | A |
| 77 | `S1`, then `delete(alice, T+4)`; then `DIR/removed.json` is replaced by an empty file; then `PL(true)` and `LL`. The store is `REC` | At `T+5`, `apply(alice, Y1, -, -)` | `Ok`: `created`, no `previous`, the version 2; `damaged` is `Some(DIR/removed.json)`. The calls are `[accepted_record, remove_paused_state, remove_last_interval, accept_workflow]`; `DIR/paused.json` and `DIR/last-interval.json` are gone. One record of the case: `Warn`, `the workflow export of the space dev was accepted as the version 2 over a damaged file: DIR/removed.json` | DM1, PS1, LG1 | A |
| 78 | `S1`, then `PW(true)`; then in `DIR/accepted.json` the text `"format": 1` is replaced by `"format": 2` | `apply(alice, Y2, -, -)`; `apply(alice, Y2, -, Some(1))`; `delete(alice, T+4)` | The applies: `Err(Store(ChangeWorkflowError::Document { path, source }))` with `path` = `DIR/accepted.json` and a `source` that is not `ReadError::Invalid`. The delete: `Err(DeleteError::Store(ChangeWorkflowError::Document { .. }))` with the same path. `api` of each: `internal / the file DIR/accepted.json cannot be used`. Each changes nothing; the case has no log record | DM4, DL3, ER3 | A |
| 79 | `S1`; then `DIR/accepted.json` is replaced by `to_json` of its record with `version` = 4294967295, and `DIR/v1.yaml` is renamed to `DIR/v4294967295.yaml` | `apply(alice, Y2, -, -)`; `apply(alice, Y2, -, Some(4294967295))`; `apply(alice, Y1, -, Some(4294967295))` | The first and the second: `Err(Store(ChangeWorkflowError::VersionOverflow { .. }))`; `api` = `internal / the workflow export of the space dev has the version 4294967295, and there is no next one`. The third: `unchanged` | ER1; D12 | A |
| 80 | The start of 79, then `delete(alice, T+4)`, which answers `Ok` with `deleted.version` = 4294967295; then `PL(true)` and `LL`. The store is `REC` | `apply(alice, Y1, -, -)`; then `apply(alice, Y1, -, Some(4294967295))` | The first: `Err(Store(VersionOverflow { .. }))`, `internal`, with the text of case 79; the calls are `[accepted_record, remove_paused_state, remove_last_interval, accept_workflow]`; `DIR/paused.json` and `DIR/last-interval.json` are gone, and no workflow exists. The second: `conflict / the workflow export of the space dev is not at the version 4294967295: it does not exist` | ER3; D12: the error that follows a removal of leftovers is `internal` | A |
| 81 | The start of 79, then an empty file `DIR/audit/4294967295.json` | `apply(alice, Y1, Some("/elsewhere"), -)`; `delete(alice, T+4)` | The apply: `Err(Store(ChangeWorkflowError::AuditFull { .. }))`; the delete: `Err(DeleteError::Store(ChangeWorkflowError::AuditFull { .. }))`. `api` of each: `internal / the audit trail of the workflow export of the space dev has the number 4294967295, and there is no next one`. Afterwards the workflow exists, with the record of the start | ER1, DL3 | A |
| 82 | `S1`; then `DIR/v1.yaml` is replaced by the bytes of `Y1` without its last line `    run: echo one\n` | `store.accepted_workflow(&dev, &export)`; then `apply(alice, Y1, -, -)`; then `store.accepted_workflow` again. Then the case removes `DIR/v1.yaml` and calls `apply(alice, Y1, -, Some(1))` | The first read: `Err(ReadWorkflowError::CopyHash { .. })`. The apply: `unchanged`; the trail still has one record; `DIR/v1.yaml` has the bytes of `Y1`. The second read: `Some` with `yaml` = `Y1`. The last apply: `unchanged`, and `DIR/v1.yaml` has the bytes of `Y1` again | ST7 (3); section 7, the first row; D18 | A |
| 110 | `S1`, then `delete(alice, T+4)`; then in `DIR/removed.json` the text `"format": 1` is replaced by `"format": 2`; then `PL(true)` and `LL`. The store is `REC` | In this order: `apply(alice, Y1, -, Some(1))`; `delete(alice, T+5)`; `apply(alice, Y1, -, -)` | The first: `conflict / the workflow export of the space dev is not at the version 1: it does not exist`; the calls are `[accept_workflow]`; it changes nothing. The delete: `Err(NotFound { .. })`; the calls are `[remove_workflow]`; it changes nothing. The last: `Err(Store(ChangeWorkflowError::Document { path, source }))` with `path` = `DIR/removed.json` and a `source` that is not `ReadError::Invalid`; `api` = `internal / the file DIR/removed.json cannot be used`; the calls are `[accepted_record, remove_paused_state, remove_last_interval, accept_workflow]`. Afterwards the files of `DIR` are exactly `removed.json`, with the bytes it had, `audit/0000000001.json` and `audit/0000000002.json`: both leftovers are gone, and no workflow exists | DM5, ER3; 013 B6 | A |

## 9. Delete

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 83 | After 34 (the version 2 by `bob` at `T+3`), then `PW(true)` and `LW`. The store is `REC` | `delete(alice, T+4)` | `Ok(WorkflowDeleteResponse { space: dev, workflow: export, deleted: ver(2, H2, T+3, bob, apply, -, -) })`. The calls are `[remove_workflow, remove_paused_state, remove_last_interval]`. The files of `DIR` are exactly `removed.json`, which is the record of the version 2, and `audit/0000000001.json` to `audit/0000000004.json`; the fourth record of the trail is `del(2, T+4, alice)`. `store.accepted_record`, `store.paused_state` and `store.last_interval` are `None` | DL2, DL5, DL6, E5 | A |
| 84 | `S1`, then `PW(true)` and `LW`; `apply(alice, OTHER, -, -)`; a workflow `export` in the space `team`, applied with `TEAM` and a caller with `{team: Member}`; and two files by hand, `DATA/runs/dev/export/x/run.json` and `DATA/active/dev/export/x` | `delete(alice, T+4)` | `Ok`. Between the trees before and after: the files `workflows/dev/export/accepted.json`, `v1.yaml`, `paused.json` and `last-interval.json` are gone; `workflows/dev/export/removed.json` and `workflows/dev/export/audit/0000000002.json` are new; every other file has the bytes it had | DL6, GN3; 016 B32 | A |
| 85 | `S0`; the store is `REC` | `delete(alice, T0)` | `Err(NotFound { space: dev, workflow: export })`; `removed()` is `false`; `api` = `not_found / the workflow export has no accepted version in the space dev`. The calls are `[remove_workflow]`. `DATA` does not exist | DL3, ER3, ER7 | A |
| 86 | `S0`, `PL(false)` and `LL`; the store is `REC` | `delete(alice, T0)` | `Err(NotFound { .. })`. The calls are `[remove_workflow]`. The call changes nothing: both files are there with their bytes | DL3, PS3, ER3; 013 B6 | A |
| 87 | `SD` | `delete(alice, T+5)`; then at `T+6`, `apply(alice, Y2, -, -)`, the text that was deleted | The delete: `Err(NotFound { .. })`, and it changes nothing. The apply: `created`, `accepted` is `ver(3, H2, T+6, alice, apply, -, -)`, no `previous`, `damaged` is `None` | DL3, DL6, ST7 (1), E5 | A |
| 88 | `S1`; the store is `REC` | `delete(alice, T+4)`, for a workflow without a paused state and without a last interval | `Ok`. The calls are `[remove_workflow, remove_paused_state, remove_last_interval]` | DL2 | A |
| 89 | (a) `S1`, then `PW(true)` and `LW`; the store is `REC`. (b) `S0`; the store is `REC` | `counted(delete(alice, T+4))` is polled once by hand | (a) The poll answers `Poll::Ready(Ok(response))` with `response.deleted.version` = 1. The calls are `[remove_workflow, remove_paused_state, remove_last_interval]`, each with the poll number 1. Afterwards `store.accepted_record`, `store.paused_state` and `store.last_interval` are `None`. (b) The poll answers `Poll::Ready(Err(NotFound { .. }))`; the calls are `[remove_workflow]`, with the poll number 1; `DATA` does not exist | DL2, ST4; D11 | A |
| 90 | `S1` | `tokio::join!(delete(alice, T+4), delete(alice, T+4))` | One is `Ok` with `deleted.version` = 1, the other `Err(NotFound { .. })` | GN6 | A |
| 91 | `S0`, and again from `S1`; the store is `REC` | `delete_workflow` with `DEV_FOLDER` and `alice` | `Err(DeleteError::FolderManaged { space: dev })`; `api` = `conflict / the space dev is managed through its folder: its workflows are changed there`. The calls are `[]`; the call changes nothing, and from `S1` the workflow exists afterwards | DL1, FR4, ER3; 016 B24 | A |
| 92 | `S1`; the store is `REC` | `delete(rita, T+4)`; then `delete_workflow` with `TEAM`, `alice` and the request for `dev` | The first: `Err(DeleteError::NotAdmitted { command: "workflow_delete", space: dev })`, with the first text of case 20. The second: `Err(DeleteError::OtherSpace { command: "workflow_delete", space: dev, given: team })`, with its second text. Both `internal`; the calls are `[]`; the workflow exists afterwards | DL1, FR1, FR2 | A |
| 93 | `S0` | `delete_workflow` for `dev` and `export` with (1) `rita` and `TEAM_FOLDER`; (2) `alice` and `TEAM_FOLDER`; (3) `alice` and `DEV_FOLDER` | (1) `NotAdmitted`; (2) `OtherSpace`; (3) `FolderManaged`, not `NotFound` | DL1: the order | A |
| 94 | After 75 (the version 3 over a damaged record, paused); then `DIR/accepted.json` is replaced by the one byte `{`. The store is `REC` | `delete(alice, T+8)`; then at `T+9`, `apply(alice, Y1, -, -)` | The delete: `Err(Damaged { space: dev, workflow: export, path, version: 3 })` with `path` = `DIR/accepted.json`; `removed()` is `true`; `api` = `internal / the workflow export of the space dev was deleted, and its record DIR/accepted.json was damaged: the version that was deleted cannot be shown`. The calls are `[remove_workflow, remove_paused_state, remove_last_interval]`. Afterwards `store.accepted_record` and `store.paused_state` are `None`, and the last record of the trail is `del(3, T+8, alice)`. The apply: `created`, the version 4, `damaged` is `Some(DIR/removed.json)` | DM3, DM1, DL5, ER3, ER7 | A |
| 95 | `S1`, then `PW(true)` and `LW`. The store is `REC` with the failing method `remove_paused_state` | `delete(alice, T+4)` | `Err(DeleteError::Leftover { space: dev, workflow: export, source })`, where `*source` is `StorageError::Remove { path, .. }` with `path` = `/x/remove_paused_state`; `removed()` is `true`; `api` = `internal / ` + the text of case 24. The calls are `[remove_workflow, remove_paused_state, remove_last_interval]`. Afterwards no workflow exists, `DIR/removed.json` is there, `DIR/last-interval.json` is gone, and `DIR/paused.json` is as it was | DL2, DL4, ER3, ER7 | A |
| 96 | The start of 95, with (a) the failing method `remove_last_interval`; (b) the two failing methods `remove_paused_state` and `remove_last_interval` | `delete(alice, T+4)` | (a) `Leftover` with the path `/x/remove_last_interval`; `DIR/paused.json` is gone, and no workflow exists. (b) `Leftover` with the path `/x/remove_paused_state`, the first of the two that failed; the calls are `[remove_workflow, remove_paused_state, remove_last_interval]`; no workflow exists | DL2, DL4 | A |
| 97 | `S1`; then `DIR/accepted.json` is replaced by an empty file. The store is `REC` with the failing method `remove_paused_state` | `delete(alice, T+4)` | `Err(DeleteError::Leftover { .. })`, not `Damaged`; `removed()` is `true`; no workflow exists afterwards | DL4, DL5: `Leftover` is reported first; ER7 | A |
| 98 | `S1`, then `PW(true)`; the store is `REC` with the failing method `remove_workflow` | `delete(alice, T+4)` | `Err(DeleteError::Store(ChangeWorkflowError::Storage(_)))`; `removed()` is `false`; `api` = `internal / cannot read the file /x`. The calls are `[remove_workflow]`. The call changes nothing: the workflow and its paused state are there | DL3, ER7 | A |

## 10. The log, and what stays for reading and for unit tests

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 99 | `S0` | In this order: a create, an unchanged apply, a replace, a conflict of a base version, a refused file (`NOVAR`), an apply with `DEV_FOLDER`, an apply by `rita`, a delete, a delete that is not found; every error is turned into an `ApiError` | The case has no log record | LG2 | A |
| 100 | | Reading: the code of this task has one call of the `log` macros, that of LG1; no text of a request, no source root and no name of a user is given to it | | LG1, LG2; D16 | R |
| 101 | | Reading: the code of this task has no `std::fs`, no `static`, no process, no randomness and no time but the one `clock.now()` | | GN3, GN4 | R |
| 102 | | Reading: `crates/pero-preflight/Cargo.toml` has the dependencies of section 10 and no other new one; `Cargo.lock` has no new package; no function has a lint attribute | | WS1, WS2 | R |
| 103 | | `scripts/check.sh`, and `git diff --stat main` | Green; only the files of section 11 changed | WS3 | R |
| 104 | | The check of the admission, for each of no level, `Reader`, `Member` and `Administrator`, and for both commands | Covered exactly for `Member` and `Administrator` | FR1 | U |
| 105 | | `code()` of `ApplyError::Store(e)` and of `DeleteError::Store(e)` for every one of the seven variants of `ChangeWorkflowError` | `conflict` for `Conflict` in an apply alone; `internal` for every other | ER1 | U |
| 106 | | The text of `Refused` for a report with one finding, with three, and with none | `report.refusal()`’s message for the first two; `the workflow file fails the preflight check` for the third | 5.2 | U |
| 107 | | A store double of the unit tests whose `accept_workflow` answers `Ok(Acceptance { previous: Some(_), accepted, damaged: Some(path) })` | `Applied` holds `damaged`, the response is built with `WorkflowApplyResponse::new` from the two records, and the line of LG1 is written | AN1, LG1 | U |
| 108 | | A store double whose `remove_workflow` answers `Ok(Removal::Absent)` and whose two removals fail the test | `NotFound`, and the two removals are not called | DL3 | U |
| 109 | | A store double whose `accept_workflow` answers `Err(ChangeWorkflowError::Document { source })` for a `source` that is `ReadError::Invalid`, and for one that is not | `DamagedRecord` for the first, `Store` for the second | ST6 | U |

## Which statement is held by which case

| Statement | Cases |
| --- | --- |
| GN1, GN2 | 1; 2, 3 |
| GN3 | 84, 101 |
| GN4 | 43, 46, 59, 101 |
| GN5 | 50 |
| GN6 | 64, 90 |
| TS1, TS2, TS3 | 4; 5; 6, 49 |
| FR1 | 54, 57, 92, 93, 104 |
| FR2 | 55, 57, 92, 93 |
| FR3 | 56, 57 |
| FR4 | 53, 57, 91, 93 |
| FR5 | 58 |
| CK1 | 43, 48, 59 |
| CK2 | 42, 43, 48, 49, 51 |
| CK3 | 43, 45 |
| CK4 | 52 |
| CK5 | 40, 46, 47, 50, 57 |
| CK6 | 37, 41 |
| ST1 | 29, 44, 59 |
| ST2 | 29, 39, 40, 42, 58 |
| ST3 | 60, 67, 69 |
| ST4 | 65, 68, 89 |
| ST5 | 73, 74 |
| ST6 | 66, 76, 109 |
| ST7 | 6, 29, 31 to 36, 38, 39, 61 to 63, 82, 87 |
| AN1, AN2, AN3 | 29, 41, 107; 29, 31 to 34, 37; 30 |
| PS1 | 65, 69, 70, 77 |
| PS2 | 71, 75 |
| PS3 | 72, 86 |
| PS4 | 83 |
| DL1 | 91, 92, 93 |
| DL2 | 83, 88, 89, 95, 96 |
| DL3 | 78, 81, 85, 86, 87, 98, 108, 110 |
| DL4 | 95, 96, 97 |
| DL5 | 6, 83, 94, 97 |
| DL6 | 70, 83, 84, 87 |
| DM1 | 75, 77, 94 |
| DM2 | 76 |
| DM3 | 94 |
| DM4 | 78 |
| DM5 | 110 |
| ER1 | 7 to 25, 79, 81, 105 |
| ER2 | 7, 9, 12, 27, 46 |
| ER3 | 47, 53, 61, 62, 66, 72 to 74, 76, 78, 80, 85, 86, 91, 94, 95, 110 |
| ER4 | 26 |
| ER5 | 7, 8, 11, 14, 15, 19, 24, 66 |
| ER6 | 28 |
| ER7 | 20 to 25, 85, 94, 95, 97, 98 |
| LG1 | 75, 77, 100, 107 |
| LG2 | 50, 75, 76, 99, 100 |
| WS1, WS2, WS3 | 102; 102; 103 |

Kind A: the cases 1 to 50, 53 to 67, 69 to 99 and 110, which are 97. Kind R: 51, 52, 68, 100 to 103. Kind U: 104 to 109.

“One step” (ST4, DL2) is held by the cases 65 and 89, which count polls, and by the reading case 68. The cases 64 and 90 run two commands in one `join!` and hold GN6; they pass with any interleaving, because `accept_workflow` and `remove_workflow` are each one step of the store by themselves.
