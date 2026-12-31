# 117-state-probe-files: test cases

Design pass 1, iteration 1. The statements are those of `spec.md`: section 8 (CG, CC, CR, CL, CD, CS, CO, CT, CK, CN), section 4 (KL), section 6 (RS for the code, RT for the tests), section 7 (the layout and the terms) and section 9 (the table of a death).

There are 60 cases. Kind A: 1 to 12, 14 to 33, 36 to 42 and 44 to 46. Kind U: 13, 34, 35, 43 and 47 to 50. Kind R: 51 to 56. Kind C: 57 to 60. That is 42 of kind A, 8 of kind U, 6 of kind R and 4 of kind C.

Kinds:

- **A**: acceptance test, in the new target `tests/acceptance/tests/state_commands/`, written from this file and the specification before development, against the public interface of `pero_state`. The target has its own `support.rs`, needs no line in `tests/acceptance/Cargo.toml`, and changes no file of another target or of the harness. The cases are in process, except 44 and 45, which start a wrapper.
- **U**: unit test in `crates/pero-state`, written by the developer; it may use the failure switch, the count of calls and the action before a call of the file helpers (110, L4).
- **R**: a point that the code reviewer checks by reading.
- **C**: a command that the integration tester runs.

A case that cannot run on a system fails there; no case passes by counting. Case 33 needs a file system that honours the write bit of a folder for the user of the test: run as the user root it fails, and no command of this loop runs as root. The cases 44 and 45 need the built binary of `pero`, which the harness finds (`pero_exe`), and fail without it. The one exception is the last part of case 43, in the form that the crate already has for case 92 of 113: the file system of macOS refuses a name that is not UTF-8, so that part gives its verdict on Linux, where a refusal fails it, and on macOS it writes `did not run` directly to standard error and gives no verdict. The check on Linux is the required one.

The answers of the standard library that the cases rest on were observed once with the prototype of the design, on macOS and on Linux (specification, section 11). No case was run by the design.

## Removal safety of the tests

Section 6 of the specification holds for every case: RT1 to RT6. In short: every store is built over `ROOT` of the test's own `tempfile::TempDir`, or, in the cases 44 and 45, over the data root of the test's own sandbox, and nowhere else; no path comes from an argument, an environment variable or the working directory; a link that leads beside the data root leads into `OUT`, a second `TempDir` of the same test, and the case asserts that `OUT` is unchanged; no signal, no `rm`, and no process but the wrapper of the cases 44 and 45.

## Conventions for the tests

- `TMP` is a `tempfile::tempdir()` of the test, with its path resolved once by `canonicalize()`. `ROOT` is `TMP/data`; it does not exist when a test starts. `store()` is `FileStore::new(ROOT)`; before it builds the store it checks that the canonical path of the parent of `ROOT` is the canonical path of the `TempDir` it holds, and fails the test otherwise (RT3). A test uses one store value, named `A`, unless the case names a second one, `B`, which is a second `FileStore::new(ROOT)`. `tree()` is `pero_acceptance::tree(TMP)`.
- `OUT` is a second `tempfile::tempdir()` of the same test, resolved the same way, made only by the cases that name it. `outside()` is a picture of it that the test takes with `std::fs`, following no link: every path below `OUT` with its kind, the bytes of a file and the target of a link. A case that names `OUT` takes the picture before its action and asserts at its end that `outside()` is equal to it (RT4). `OUT/place` is, by hand, a folder with the two files of `filled` for the command id the case names; `OUT/file.txt` is a file with the bytes `keep`.
- `ready(future)` polls the future once with `Waker::noop()` and fails the test when it is not ready. Every call of a store method outside a runtime goes through it.
- `T0` is `2026-12-10T03:00:00Z`. `c(n)` is the command id `RunId::new(T0 + n minutes, 0)`, so `c(0)` has the text `2026-12-10T03-00-00Z_0000` and `c(5)` the text `2026-12-10T03-05-00Z_0000`.
- `COMMANDS` is `ROOT/commands`. `DIR(c)`, `RESULT(c)`, `LOG(c)` and `PARKED(c)` are those of section 7 of the specification: for `c(0)` they are `ROOT/commands/2026-12-10T03-00-00Z_0000`, that path with `/result.json`, that path with `/output.log`, and `ROOT/commands/.2026-12-10T03-00-00Z_0000.removed`.
- `create(c)`, `result(c)`, `log(c, limit, max_bytes)`, `remove(c)` and `sweep()` are the five methods of `CommandStore` on the value `A`, each called through `ready`, except `log` on a runtime (case 26). “`log(c)`” is `log(c, None, None)`.
- `res(c)` is the `StepResult` of the format of this version with `run_id` `c`, the step key `StepKey::Step` of the step id `fetch`, the attempt 1, `started_at` `T0`, `ended_at` `T0` plus 2 seconds, `exit` `Exit::Exited { code: 0 }`, no `stop` and no `log_stop`. `RES(c)` is the bytes of `res(c).to_json()`.
- `HEADER` is the 11 bytes `pero-log 1` and a line feed. `line(text)` is the bytes that `pero_contracts::step_log::encode_line` appends for the time `T0`, the stream `Out`, `continued` false and the text. `LOG3` is `HEADER`, `line("one")`, `line("two")`, `line("three")`.
- “By hand” means with `std::fs`, outside the store, with the folders above the entry. `filled(c)` is by hand the folder `DIR(c)` with `RESULT(c)` holding `RES(c)` and `LOG(c)` holding `LOG3`. `placed(c)` is `create(c)`, which must be `Ok`, and then by hand the same two files. A link is a symbolic link.
- `twin(bytes, limit, max_bytes)` is the answer of the reader of 112 for the same bytes: through `RunStore` of the value `A`, a run of the workflow `portal-export` in the space `team` with the run id `RunId::new(T0 + 59 minutes, 0)` and one step `fetch` whose state holds one attempt, number 1, with an end time, made as `full` of the test cases of 113 makes it; `bytes` by hand at `AttemptFiles::log_file` of that attempt; then `LogStore::read_log` with a `RunLogRequest` for that run and step with no `attempt`, no `after`, no `search` and the given `limit` and `max_bytes`, which must be `Ok`. Two `LogRead` values are compared with `==`.
- `M` is the nine permission bits of a folder that the test itself makes in `TMP` with `std::fs::DirBuilder` and the mode `0o777`: what the mode mask of the process leaves. The bits of an entry are `std::os::unix::fs::MetadataExt::mode` of `symlink_metadata`, and with `0o777`.
- “Unchanged” means that `tree()` after the action equals `tree()` before it. “Exactly X is gone” means that `tree()` after the action equals `tree()` before it without the paths X and everything below them.
- Where the operating system or `serde_json` names the cause of a failure, a test compares the variant and the paths of the error, never the text or the kind of the cause. No test sleeps, uses the network or reads a clock.
- A unit test counts file operations from the moment the switch is set. “Operation n fails” is the switch set to fail at that call alone; “an action before operation n” is the action of 110, L4.

## The interface

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | Nothing | Import from `pero_state`: `CommandStore`, `CommandFiles`, `CommandSweep`, `CommandError`. Build `CommandFiles` and `CommandSweep` with the fields of section 5. Match `CommandError` with all its variants and no wildcard. Build, with the path texts `/d/commands`, `/d/commands/x` and `/d/commands/.x.removed` and the id `c(0)`: `NotOwned { command }`, `IdTaken { command, path }`, `NotAFolder { path }`, `NotAFile { path }`, `Misplaced { path, found }`, `Park { from, to, source }` and `RemoveFolder { path, source }` with an `std::io::Error` of the test, `Document { path, source }` with the error of `StepResult::from_json(b"{")`, `Log(ReadLogError::NoLog { path })` and `Storage(StorageError::Inspect { path, source })`. No file is touched | It compiles; the enum has ten variants. The texts: `this store value has no place for the command 2026-12-10T03-00-00Z_0000`; `the place /d/commands/x of the command 2026-12-10T03-00-00Z_0000 exists already`; `the entry /d/commands is not a folder`; `the entry /d/commands/x is not a regular file`; `the step result in the file /d/commands/x names 2026-12-10T03-00-00Z_0000, and not the command of its place`; `cannot move the folder /d/commands/x to /d/commands/.x.removed`; `cannot remove the folder /d/commands/.x.removed`; `the file /d/commands/x cannot be used`. The texts of `Log` and of `Storage` are the texts of the errors they hold | CG1, section 5 | A |
| 2 | `ROOT` does not exist | A function `async fn all<S: CommandStore>(s: &S)` calls `create_command(c(0))`, `command_result`, `command_log` with no limits, `remove_command` and `sweep_commands`; it is called with a `FileStore` through `ready`. On `#[tokio::test(flavor = "local")]`, an `Rc<FileStore>` is moved into a task started with `spawn_local`, which does the same for `c(1)`, and the task is awaited. In the same test, on the runtime, `create_command(c(2))`, `command_result(c(2))`, `remove_command(c(2))` and `sweep_commands()` are each polled once through `ready` | It compiles. In both ways: `create_command` is `Ok`, `command_result` is `Ok(None)`, `command_log` is `Err(Log(NoLog { path: LOG(c) }))`, `remove_command` is `Ok(true)`, and the sweep has `removed` 0 and `in_use` 0. The four futures that were polled on the runtime are ready at their first poll | CG1, CT1, CT2 | A |
| 3 | `ROOT` does not exist | `sweep()`; `result(c(0))`, `log(c(0))`, `remove(c(0))` | The sweep: `removed`, `in_use`, `foreign`, `failed` 0 and no `first_failure`. The three: `Err(NotOwned { command: c(0) })`. `ROOT` still does not exist. The same with `ROOT` an empty folder, which stays empty | CG4, CS1, CR1, CL1, CD1 | A |

## Making a place

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 4 | `ROOT` does not exist | `create(c(0))` | `Ok(CommandFiles { dir, result_file, log_file })` with the texts `ROOT/commands/2026-12-10T03-00-00Z_0000`, that with `/result.json`, and that with `/output.log`. `tree()` holds exactly three paths, all folders: `data`, `data/commands` and `data/commands/2026-12-10T03-00-00Z_0000` | CC1, CC2, CC4, section 7 | A |
| 5 | `ROOT` does not exist | `create(c(0))` | The bits of `COMMANDS` and of `DIR(c(0))` are `0o700 & M`, and neither has a bit of `0o077`. The bits of `ROOT` are `M` | CC5, CC1 | A |
| 6 | By hand the folders `ROOT` and `COMMANDS`, and `COMMANDS` given the bits `0o755` with `std::fs::set_permissions` | `create(c(0))` | `Ok`. The bits of `COMMANDS` are still `0o755`; the bits of `DIR(c(0))` are `0o700 & M` | CC5 | A |
| 7 | `ROOT` does not exist | `create` of `RunId::new(T0, 0)` and of `RunId::new(T0, 1)`; then again of `RunId::new(T0, 0)`; then of `RunId::new(T0, 1_679_616)` | Two `Ok`: `COMMANDS` holds exactly the two empty folders `2026-12-10T03-00-00Z_0000` and `2026-12-10T03-00-00Z_0001`. The third and the fourth: `Err(IdTaken { command, path })` with the id of the call and `DIR(c(0))`. Unchanged by the two refusals | CC1, D3 | A |
| 8 | Four tests. By hand at `DIR(c(0))`: a folder with one file; a regular file; a link to `OUT/place`; a link to the free name `OUT/absent` | `create(c(0))`; then `result(c(0))` | `Err(IdTaken { command: c(0), path: DIR(c(0)) })`. Unchanged; `OUT` unchanged, and nothing is at `OUT/absent`. The value does not own the id: `Err(NotOwned { command: c(0) })` | CC1, CK2, CO1 | A |
| 9 | Three tests. By hand `ROOT`, and at `COMMANDS`: a regular file; a link to the folder `OUT/commands`; a link to the free name `OUT/absent` | `create(c(0))` | `Err(NotAFolder { path: COMMANDS })`. Unchanged; `OUT` unchanged: no folder was made in it | CC1, CK1 | A |
| 10 | By hand the folder `TMP/real` and the link `TMP/alias` to it. A store over `TMP/alias/data`, built after the check that the canonical path of `TMP/alias` is `TMP/real` (RT3). In a second test a store over the text of `ROOT` followed by `//` | `create(c(0))` | `Ok` in both. First: `dir` is `TMP/alias/data/commands/2026-12-10T03-00-00Z_0000`, and a look at `TMP/real/data/commands/2026-12-10T03-00-00Z_0000` shows a folder. Second: `dir` is `ROOT/commands/2026-12-10T03-00-00Z_0000`, with one slash before `commands` | CC4, section 7 | A |
| 11 | `placed(c(0))` | `remove(c(0))`; `create(c(0))`. In a second test: by hand a regular file at `DIR(c(0))`; `create(c(0))`; the file removed by hand; `create(c(0))` | First: `Ok(true)`, then `Ok` with the same three paths, and `DIR(c(0))` is an empty folder. Second: `IdTaken`, then `Ok` | CC6, CO1 | A |
| 12 | By hand, each a regular file with the bytes `keep`: `ROOT/daemon.log`, `ROOT/pero.sock`, `ROOT/runs/keep.txt`, `ROOT/active/keep.txt`, `ROOT/workflows/keep.txt`, `ROOT/other/keep.txt` | `placed(c(0))`; `result(c(0))`; `log(c(0))`; by hand `filled(c(1))`; `sweep()`; `remove(c(0))` | Every call is `Ok`. After every call the six files and their four folders are as they were. At the end `tree()` holds them and, beside them, only `data/commands`, an empty folder | CG3, CN3 | A |
| 13 | (a) By hand the folder `COMMANDS`. (b) `ROOT` does not exist. (c) and (d) as (b) | (a) `create(c(0))`, counted; then with operation 1 failing, then with operation 2 failing, each on a new value. (b) The same, counted; then with each of the operations 1 to 5 failing. (c) An action before operation 3 makes the folder `COMMANDS` by hand. (d) An action before operation 4 removes `COMMANDS` and puts a regular file there | (a) Two operations: the look at `COMMANDS`, the creation of `DIR`. A failure: `Err(Storage(_))` with the path of that operation; `remove(c(0))` is then `NotOwned`. (b) Five operations: the look, the creation of `ROOT`, the creation of `COMMANDS`, the second look, the creation of `DIR`. A failure: `Err(Storage(_))` with that path, the value does not own the id, and what the earlier operations made stays. (c) `Ok`. (d) `Err(NotAFolder { path: COMMANDS })` | CC1, CC3, KL3 | U |

## The result

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 14 | `create(c(0))` | `result(c(0))`; by hand `DIR(c(0))/.result.json.tmp` with `RES(c(0))`; `result(c(0))`; by hand `RESULT(c(0))` with `RES(c(0))`; `result(c(0))` | `Ok(None)`; `Ok(None)`; `Ok(Some(res(c(0))))`. Each call leaves `tree()` unchanged | CR1, CR3, CG4 | A |
| 15 | Two tests. `create(c(0))`, and by hand at `RESULT(c(0))`: the one byte `{`; the text of `RES(c(0))` with the value of `format` raised by one | `result(c(0))` | `Err(Document { path: RESULT(c(0)), .. })` in both. Unchanged | CR1 | A |
| 16 | `create(c(0))`, and by hand `RESULT(c(0))` with `RES(c(1))`. In a second test, `RESULT(c(0))` with the bytes of `res(c(0))` changed to the step key `StepKey::Entry { list: CommandList::NotifyFailed, index: 0 }` and the attempt 7 | `result(c(0))` | First: `Err(Misplaced { path: RESULT(c(0)), found: c(1) })`. Second: `Ok(Some(_))` with exactly the result that was written | CR1, CR2 | A |
| 17 | Three tests. `create(c(0))`, and by hand at `RESULT(c(0))`: a folder; a link to `OUT/place/result.json`, which holds `RES(c(0))`; a link to the free name `OUT/absent` | `result(c(0))` | `Err(NotAFile { path: RESULT(c(0)) })` in all three. Unchanged; `OUT` unchanged | CR1, CK4 | A |
| 18 | `create(c(0))`; then by hand the empty folder `DIR(c(0))` is removed and a link to `OUT/place` is put at its name. `OUT/place` holds the files of `filled(c(0))` | `result(c(0))`; `log(c(0))`; `remove(c(0))`; `sweep()` | The three: `Err(NotAFolder { path: DIR(c(0)) })`. The sweep: `removed` 0, `in_use` 0, `foreign` 1, `failed` 0. The link is still at `DIR(c(0))`. Unchanged; `OUT` unchanged | CR1, CL1, CD2, CS2, CK2 | A |
| 19 | `create(c(0))`; then by hand `COMMANDS` is renamed to `TMP/moved` and a link to `OUT/commands` is put at its name. `OUT/commands` holds a folder with the text of `c(0)` as its name and the files of `filled(c(0))` in it, and a folder `.2026-12-10T03-09-00Z_0000.removed` with one file | `result(c(0))`; `log(c(0))`; `remove(c(0))`; `sweep()`; `create(c(1))` | All five: `Err(NotAFolder { path: COMMANDS })`. Unchanged; `OUT` unchanged | CK1, CR1, CL1, CD1, CS1, CC1 | A |
| 20 | `placed(c(0))`; then by hand `DIR(c(0))` is removed with everything in it. In a second test `COMMANDS` is removed by hand with everything in it | `result(c(0))`; `log(c(0))`; `remove(c(0))`; `remove(c(0))` | In both: `Ok(None)`; `Err(Log(NoLog { path: LOG(c(0)) }))`; `Ok(false)`; `Err(NotOwned { command: c(0) })`. First: `COMMANDS` is an empty folder throughout. Second: nothing is at `COMMANDS` throughout: no call makes it again | CR1, CL1, CD1, CO2 | A |

## The log

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 21 | `placed(c(0))` | `log(c(0))` | `Ok(read)`: `read.answer.entries` holds three entries, the lines `one`, `two` and `three` in this order, each with the time `T0` and the stream `Out`; `read.answer.attempt` is 1; `read.answer.ended` is `true`; `read.cut` is `false`; `read.damaged` is `DamagedLines::default()`. `read == twin(LOG3, None, None)`. Unchanged | CL1, CL2 | A |
| 22 | `placed(c(0))`. In a second test `create(c(0))` and by hand `LOG(c(0))` with `BIG`: `HEADER` and `line` of the 2 000 texts `line 0000` to `line 1999` | First: `log(c(0), Some(2), None)`; `log(c(0), None, Some(1))`. Second: `log(c(0), Some(5), None)` | First: the two entries `two`, `three`, equal to `twin(LOG3, Some(2), None)`; the one entry `three`, equal to `twin(LOG3, None, Some(1))`. Second: the five entries `line 1995` to `line 1999`, equal to `twin(BIG, Some(5), None)` | CL2 | A |
| 23 | Three tests. `create(c(0))`, and: nothing more; by hand `LOG(c(0))` with no bytes; by hand only `DIR(c(0))/.output.log.tmp` with `LOG3` | `log(c(0))` | First and third: `Err(Log(NoLog { path: LOG(c(0)) }))`. Second: `Ok` with no entries, equal to `twin` of no bytes. Unchanged | CL3, CL4 | A |
| 24 | Four tests. `create(c(0))`, and by hand at `LOG(c(0))`: a folder; a link to `OUT/place/output.log`, which holds `LOG3`; a file with the bytes `not a log` and a line feed; a file with the bytes `pero-log 2` and a line feed | `log(c(0))` | `Err(Log(NotAFile { path }))`; `Err(Log(NotAFile { path }))`; `Err(Log(NotALog { path }))`; `Err(Log(Unsupported { path, .. }))`, each with `LOG(c(0))` as the path. Unchanged; `OUT` unchanged | CL3, CK4 | A |
| 25 | `create(c(0))`, and by hand `LOG(c(0))` with `DAMAGED`: `HEADER`, `line("one")`, the bytes `not an entry` and a line feed, `line("three")` | `log(c(0))` | `Ok(read)` with the two entries `one` and `three` and `read.damaged.count` 1; `read == twin(DAMAGED, None, None)` | CL3 | A |
| 26 | On `#[tokio::test(flavor = "local")]`: `placed(c(0))`, with the four in-place methods called through `ready` | `command_log(&c(0), None, None)` is awaited | `Ok(read)` equal to the answer that case 21 names. Unchanged | CT2, CL2 | A |

## Removing a place

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 27 | `placed(c(0))`, `placed(c(1))` | `remove(c(0))`; `remove(c(0))` | `Ok(true)`: exactly `DIR(c(0))` is gone; `COMMANDS` and `DIR(c(1))` with its two files are as they were, and nothing is at `PARKED(c(0))`. Then `Err(NotOwned { command: c(0) })`, unchanged | CD1, CD5, CD6, CO1 | A |
| 28 | `placed(c(0))`, and by hand in `DIR(c(0))`: `.result.json.tmp` and `.output.log.tmp` with some bytes; a folder `sub` with a file `deep.txt`; a file of 1 048 576 bytes; a link to the folder `OUT/place`; a link to `OUT/file.txt`; a link to the free name `OUT/absent` | `remove(c(0))` | `Ok(true)`. Exactly `DIR(c(0))` is gone, and nothing is at `PARKED(c(0))`. `OUT` unchanged | CD3, CK5, RS6 | A |
| 29 | `create(c(0))` | `remove(c(0))` | `Ok(true)`; `COMMANDS` is an empty folder | CD1, CD2 | A |
| 30 | `placed(c(0))`, and by hand the folder `PARKED(c(0))` with a file `old.txt`. In a second test: `placed(c(0))`, then by hand `DIR(c(0))` is renamed to `PARKED(c(0))` | `remove(c(0))` | `Ok(true)` in both; nothing is at `DIR(c(0))` or at `PARKED(c(0))`; `COMMANDS` is an empty folder | CD2, CD4 | A |
| 31 | Two tests. `placed(c(0))`, and by hand at `PARKED(c(0))`: a regular file; a link to the folder `OUT/place` | `remove(c(0))`; `result(c(0))`; then the entry at `PARKED(c(0))` is removed by hand, as a name; `remove(c(0))` | `Err(NotAFolder { path: PARKED(c(0)) })`, unchanged. `Ok(Some(res(c(0))))`: the value still owns the place. Then `Ok(true)`, and `COMMANDS` is an empty folder. `OUT` unchanged | CD2, CD4, CK3 | A |
| 32 | (a) By hand `filled(c(0))`; the value made no place. (b) The value `A` does `placed(c(1))`; `B` is a second value | (a) `remove(c(0))`, `result(c(0))`, `log(c(0))` on `A`. (b) The same three for `c(1)` on `B`; then `create_command(c(1))` on `B` | (a) and (b): three times `Err(NotOwned { command })`. Then `Err(IdTaken { command: c(1), path: DIR(c(1)) })`. Unchanged | CD1, CR1, CL1, CG5 | A |
| 33 | `placed(c(0))`; then by hand `COMMANDS` is given the bits `0o500`. The test gives it `0o700` back before it ends, also when it fails | `remove(c(0))`; then `COMMANDS` gets `0o700` by hand; `remove(c(0))` | `Err(Park { from: DIR(c(0)), to: PARKED(c(0)), .. })`; `DIR(c(0))` and its two files are as they were. Then `Ok(true)` | CD2, CD4 | A |
| 34 | `placed(c(0))` | `remove(c(0))`, counted. On new values with the same start: with each of the operations 1 to 3 failing; with operation 4 failing, then `remove(c(0))` again without a failure; with operation 5 failing, then `remove(c(0))` again, counted | Five operations: the looks at `COMMANDS`, at `PARKED(c(0))` and at `DIR(c(0))`, the rename, the tree removal. 1 to 3: `Err(Storage(_))`, unchanged, still owned. 4: `Err(Park { .. })`, unchanged; then `Ok(true)`. 5: `Err(RemoveFolder { path: PARKED(c(0)), .. })`, nothing is at `DIR(c(0))`, the parked folder is there, still owned; then `Ok(true)` with four operations: the look at `COMMANDS`, the look at `PARKED(c(0))`, the tree removal, the look at `DIR(c(0))` | CD1, CD2, CD4, KL3 | U |
| 35 | `placed(c(0))`; `OUT/place` | (a) An action before operation 4 removes `DIR(c(0))` and puts a link to `OUT/place` at its name. (b) An action before operation 5 removes `PARKED(c(0))` and puts a link to `OUT/place` at its name | `Ok(true)` in both; nothing is at `DIR(c(0))` or at `PARKED(c(0))`; `OUT` unchanged: the link was moved and removed as a link | CD3, RS6, CK5 | U |

## The sweep

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 36 | The value `A`: `placed(c(0))`, `placed(c(1))`, `placed(c(2))`, `remove(c(2))`; by hand `.result.json.tmp` and `.output.log.tmp` in `DIR(c(0))` | `B`, a second value, calls `sweep_commands()`. Then on `A`: `result(c(0))`; `log(c(0))`; `remove(c(0))`; `remove(c(0))`. Then `create_command(c(0))` on `B` | The sweep: `removed` 2, `in_use` 0, `foreign` 0, `failed` 0, no `first_failure`; `tree()` holds exactly `data` and `data/commands`. Then `Ok(None)`; `Err(Log(NoLog { path: LOG(c(0)) }))`; `Ok(false)`; `Err(NotOwned { command: c(0) })`. Then `Ok` | CS1, CS4, CO2, CC6, section 9 | A |
| 37 | `placed(c(0))`, `placed(c(1))`; by hand `filled(c(2))` and the folder `PARKED(c(3))` with one file | `sweep()` | `removed` 2, `in_use` 2, `foreign` 0, `failed` 0, no `first_failure`. Exactly `DIR(c(2))` and `PARKED(c(3))` are gone. `result(c(0))` and `result(c(1))` are still `Ok(Some(_))` | CS2, CS4, CO1 | A |
| 38 | By hand in `COMMANDS`: a file `notes.txt`; a folder `not-an-id` with a file; a regular file with the text of `c(4)` as its name; a link with the text of `c(5)` as its name, to `OUT/place`; a link `.2026-12-10T03-06-00Z_0000.removed` to `OUT/place`; a regular file `.2026-12-10T03-07-00Z_0000.removed`; a folder `.hidden` with a file; a file `.x.tmp`; a folder `2026-13-40T25-61-61Z_k7f2` with a file; a folder `.2026-13-40T25-61-61Z_k7f2.removed` with a file | `sweep()` | `removed` 0, `in_use` 0, `foreign` 10, `failed` 0, no `first_failure`. Unchanged; `OUT` unchanged | CS2, CK2, CK3, RS5 | A |
| 39 | By hand `filled(c(0))` with the entries of case 28 in it | `sweep()` | `removed` 1, the other three 0. `COMMANDS` is an empty folder. `OUT` unchanged | CS1, CD3, CK5 | A |
| 40 | Three tests. By hand `ROOT/runs/keep.txt`, and at `COMMANDS`: nothing; a regular file; a link to `OUT/commands`, which holds a folder with the text of `c(0)` as its name and one file in it | `sweep()` | First: four zeros, no `first_failure`, unchanged: no `commands` was made. Second and third: `Err(NotAFolder { path: COMMANDS })`, unchanged, `OUT` unchanged | CS1, CK1, CG4 | A |
| 41 | By hand `filled(c(0))` and `filled(c(1))` | `sweep()`; `sweep()`; `create(c(0))` | `removed` 2; then four zeros; then `Ok`, and `DIR(c(0))` is an empty folder | CS6, CC6 | A |
| 42 | By hand `filled(c(0))`, a regular file at `PARKED(c(0))`, and `filled(c(1))` | `sweep()` | `removed` 1, `in_use` 0, `foreign` 1, `failed` 1, and `first_failure` is `Some(NotAFolder { path: PARKED(c(0)) })`. Exactly `DIR(c(1))` is gone: `DIR(c(0))` with its two files and the file at `PARKED(c(0))` are as they were | CS2, CS3, CD2 | A |
| 43 | By hand `filled` of `c(0)`, `c(1)` and `c(2)`, and the folder `PARKED(c(3))` with one file | (a) `sweep()`, counted. (b) With operation 1 failing; with operation 2 failing. (c) With operation 6 failing. (d) With every operation from 3 on failing. (e) An action before operation 4 removes `DIR(c(0))` by hand. (f) Beside the start, by hand a folder in `COMMANDS` whose name is the one byte `0xff` | (a) 15 operations: the look at `COMMANDS`; the listing; the tree removal of `PARKED(c(3))`; then for `c(0)`, `c(1)`, `c(2)` in this order the look at the parked name, the look at the place, the rename, the tree removal. `removed` 4. (b) `Err(Storage(_))`, unchanged. (c) `removed` 3, `failed` 1, `first_failure` `Some(Park { from: DIR(c(0)), .. })`; `DIR(c(0))` stays. (d) `removed` 0, `failed` 4, `first_failure` `Some(RemoveFolder { path: PARKED(c(3)), .. })`. (e) `removed` 3, `failed` 0. (f) On Linux: `foreign` 1, `removed` 4, and that folder stays. On macOS, where the folder cannot be made, this part writes `did not run` to standard error and gives no verdict | CS1, CS2, CS3, KL3 | U |

## With a real wrapper

The two cases use `pero_acceptance::Sandbox`, a `FileStore` over the text of `sandbox.data_root()`, the launcher of the harness (`pero_acceptance::launcher`) and its wait (`pero_acceptance::wait_wrapper`), as the cases of 124 do. The step is `StepStart::new(c(0), key, 1, command, workdir, files.result_file).log_file(files.log_file)` with the environment `PATH` = `pero_acceptance::STEP_PATH`, where `files` is the answer of `create_command(&c(0))`, `key` is `StepKey::Step` of the step id `probe`, and `workdir` is the apps root of the sandbox. No time limit is set: each command ends by itself at once. The store methods are called on the runtime of the test; `command_log` is awaited.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 44 | `create_command(&c(0))` is `Ok` | The wrapper is started with the command `echo hello` and waited for. Then `command_result`; `command_log` with no limits; `remove_command` | The wrapper ends with success. `DIR(c(0))` holds exactly two entries, the regular files `result.json` and `output.log`. The result is `Some(r)` with `r.run_id` `c(0)`, `r.step` the key, `r.attempt` 1, `r.exit` `Exit::Exited { code: 0 }`, no `stop` and no `log_stop`. The log has one entry, the line `hello` of the stream `Out`; `answer.attempt` is 1 and `answer.ended` is `true`. Then `Ok(true)`, and `COMMANDS` is an empty folder | CC1, CC4, CR1, CL2, CD1, D4 | A |
| 45 | As case 44 | The same with the command `echo oops >&2; exit 3` | The result is `Some(r)` with `r.exit` `Exit::Exited { code: 3 }` and `r.run_id` `c(0)`. The log has one entry, the line `oops` of the stream `Err`. Then `Ok(true)` | CR1, CL2 | A |

## The neighbours

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 46 | Through `RunStore` of the value `A`, as `made` of the test cases of 113 makes them: the run `r(0)` with the status `Success` and the run `r(1)` with the status `Running`, of the workflow `portal-export` in the space `team`, with the run ids `c(0)` and `c(1)`. `LATER` is `T0` plus 30 days | The answers of `list_active()`, `read_run_state(r(0))`, `old_runs` without `after` and with the limit 100, `run_standing(r(0))` and `runs_size()` are taken. Then `placed(c(0))`, `placed(c(1))`, by hand `filled(c(2))` and the folder `PARKED(c(3))` with one file; the five answers are taken again. Then `sweep_leftovers(LATER)`; `remove_run(r(0), LATER)`. Then `remove(c(0))`; `sweep()` | The five answers are the same both times, `runs_size` in its `bytes` and its `entries`. `sweep_leftovers`: `parked` 0, `temporary` 0, `failed` 0; `remove_run`: `Removed`; neither changes a path below `COMMANDS`. `remove(c(0))` is `Ok(true)` and the sweep has `removed` 2 and `in_use` 1; neither changes a path below `ROOT/runs`, `ROOT/active` or `ROOT/workflows` | CN1, CN2, CN3, section 10 | A |

## Unit cases of the parts

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 47 | The layout of the data root `/data`, and of the data root `/` | The paths of `COMMANDS`, `DIR(c(0))`, `RESULT(c(0))`, `LOG(c(0))` and `PARKED(c(0))`; the name functions on `2026-12-10T03-00-00Z_0000`, `.2026-12-10T03-00-00Z_0000.removed`, `.hidden`, `notes.txt` and `2026-13-40T25-61-61Z_k7f2` | `/data/commands`, `/data/commands/2026-12-10T03-00-00Z_0000`, that with `/result.json`, that with `/output.log`, `/data/commands/.2026-12-10T03-00-00Z_0000.removed`; for `/` the same without `/data`. A place name, a parked name, and three that are neither | CC4, section 7, KL2 | U |
| 48 | `ROOT` does not exist | `result`, `log` and `remove` of `c(0)`, counted. `create(c(0))`; then `DIR(c(0))` is removed by hand; `create(c(0))`, counted; `remove(c(0))`; `create(c(0))`. On a new value: `create(c(0))`; `remove(c(0))` with operation 1 failing; `sweep()`; `remove(c(0))` | The three: `NotOwned` with no operation. The second `create`: `IdTaken { command: c(0), path: DIR(c(0)) }` with no operation. `Ok(false)`; `Ok`. On the new value: the failed removal leaves the id owned, the sweep answers `in_use` 1 and removes nothing, and the last call is `Ok(true)` | CO1, CO2, CC1, CD4, CS4 | U |
| 49 | `placed(c(0))` | `log(c(0))` outside a runtime, counted, through `ready`. With operation 1 failing; with operation 2 failing; with operation 3 failing | Ready at the first poll. The first two operations are the looks at `COMMANDS` and at `DIR(c(0))`; the third is the look at `LOG(c(0))`. 1 and 2: `Err(Storage(_))` with that path. 3: `Err(Log(ReadLogError::Storage(_)))` with `LOG(c(0))` | CL1, CT2 | U |
| 50 | `placed(c(0))` | `result(c(0))`, counted. With each of the operations 1 to 4 failing. An action before operation 4 removes `RESULT(c(0))` by hand | Four operations: the looks at `COMMANDS`, at `DIR(c(0))` and at `RESULT(c(0))`, and the read. A failure: `Err(Storage(_))` with that path. The action: `Ok(None)` | CR1 | U |

## Reading

| # | What the reviewer reads | Expected | Checks | Kind |
| --- | --- | --- | --- | --- |
| 51 | The new code and `src/lib.rs` | Every path and name of section 7 is built in `src/file/layout.rs` and nowhere else. No public signature holds a `Path` or a `PathBuf`. The crate root exports the four names of section 5 and has no public module | KL1, KL2, KL4 | R |
| 52 | The new code | No clock, no randomness, no process, no signal, no log record, nothing printed. Tokio is named only through `blocking::off_thread` and in no new error variant. The texts `unsafe_code` and `target_os` are nowhere below `crates/pero-state/src`. Every file operation goes through a helper of `src/file/io.rs` | KL3, KL5, KL6, CG2 | R |
| 53 | `src/file/commands.rs` | RS1 to RS6: the tree removal is called only with a parked name directly in `COMMANDS`; no call removes a single file or an empty folder; a rename goes from a place to its own parked name; a look at `COMMANDS` comes before every rename and tree removal of a call; a listed name is used only after it passed a name function of the layout | RS1 to RS6, CK1 to CK5 | R |
| 54 | The diff of `error.rs`, `logs.rs`, `io.rs`, `prune.rs` and `file.rs` | No existing error enum has a new variant or a changed text. `logs.rs` changes only in visibility. No operation, no order and no answer of `RunStore`, `WorkflowStore`, `HistoryStore`, `LogStore` or `PruneStore` changes; when `Io::rename` and `Io::remove_tree` got a neutral error, `PruneError::Park` and `PruneError::RemoveFolder` hold what they held | D13, KL3, KL7, CN1 | R |
| 55 | `impl CommandStore for FileStore` | Four methods have no `await` on anything but a ready value. `command_log` checks the ownership before the `await` and does every file operation in the one piece of work it hands over. No borrow of the ownership set lives across an `await`. Ownership changes only where CO1 says | CT1, CT2, CT3, CO1 | R |
| 56 | The documentation of the crate, of `CommandStore` and of `CommandError` | The crate documentation has the paragraph for `CommandStore`, and its paragraph on threads names the read of the log of a command. The documentation of the trait says that only the daemon calls it, that the sweep belongs to the start of the daemon and to no other process, that the caller makes the id and removes the place, and states the limit of CK6 | Section 4, section 12 (U1, U4, U8, U10), CK6 | R |

## Commands

| # | Command | Expected | Checks | Kind |
| --- | --- | --- | --- | --- |
| 57 | `cargo test -p pero-acceptance --test state_commands` | Every test passes, and the cases 44 and 45 ran with the built binary | Cases 1 to 46 of kind A | C |
| 58 | `cargo test -p pero-state`; then `cargo test -p pero-acceptance` with each of `--test state_runs`, `--test state_workflows`, `--test state_history`, `--test state_logs`, `--test state_prune`, `--test ops_prune` | Every test passes, and no file of these targets differs from main. On macOS the standard error of `cargo test -p pero-state` holds the line `did not run` of case 43 (f); on Linux that part gave its verdict | CN1, CN2, D13, case 43 | C |
| 59 | `scripts/check.sh` | Green | The whole | C |
| 60 | `git diff --stat main...HEAD`; `git diff --exit-code main...HEAD -- Cargo.lock crates/pero-state/Cargo.toml`; a search for the texts `unsafe_code` and `target_os` below `crates/pero-state/src` | Only files of section 13 of the specification changed; the second command finds no difference; the search finds nothing | Section 13, D16, KL6 | C |

## Which statement is checked where

| Statement | Cases |
| --- | --- |
| CG1 | 1, 2 |
| CG2 | 52 |
| CG3 | 12 |
| CG4 | 3, 14, 40 |
| CG5 | 32 |
| CG6 | 13, 34 |
| CC1 | 4, 5, 7, 8, 9, 13, 44, 48 |
| CC2 | 4 |
| CC3 | 13 |
| CC4 | 4, 10, 44, 47 |
| CC5 | 5, 6 |
| CC6 | 11, 36, 41 |
| CR1 | 3, 14, 15, 16, 17, 18, 19, 20, 32, 44, 45, 50 |
| CR2 | 16 |
| CR3 | 14 |
| CL1 | 3, 18, 19, 20, 21, 32, 49 |
| CL2 | 21, 22, 26, 44, 45 |
| CL3 | 23, 24, 25 |
| CL4 | 23 |
| CD1 | 3, 19, 20, 27, 29, 32, 34, 44 |
| CD2 | 18, 29, 30, 31, 33, 34, 42 |
| CD3 | 28, 35, 39 |
| CD4 | 30, 31, 33, 34, 48 |
| CD5 | 27 |
| CD6 | 27 |
| CS1 | 3, 19, 36, 39, 40, 43 |
| CS2 | 18, 37, 38, 42, 43 |
| CS3 | 42, 43 |
| CS4 | 36, 37, 48 |
| CS5 | 53 |
| CS6 | 41 |
| CO1 | 8, 11, 27, 37, 48, 55 |
| CO2 | 20, 36, 48 |
| CT1 | 2, 55 |
| CT2 | 2, 26, 49, 55 |
| CT3 | 55 |
| CK1 | 9, 19, 40, 53 |
| CK2 | 8, 18, 38 |
| CK3 | 31, 38 |
| CK4 | 17, 24 |
| CK5 | 28, 35, 39 |
| CK6 | 56 (a limit: stated, not tested) |
| CN1 | 46, 54, 58 |
| CN2 | 46, 58 |
| CN3 | 12, 46 |
| KL1 to KL7 | 13, 34, 43, 47, 51, 52, 54, 60 |
| RS1 to RS6 | 28, 35, 38, 53 |
| Section 9 | 36 (what a restart finds); the row of a wrapper that still runs rests on the prototype (specification, section 11, point 6) and has no case |
