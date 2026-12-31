# 032-contracts-run-source-root: test cases

Design pass 1, iteration 1. The statements named under “Checks” are those of section 5 of `spec.md`.

## Kinds

- **A, acceptance.** Written by the acceptance test author from the specification alone, in the new target `tests/acceptance/tests/contracts_run_source_root/`, and frozen. A test function is named `case_<number>_…` after its case. Every expected value of a case of kind A was an assertion of the design’s scratch probe and passed on the prototype (`notes.md`).
- **U, unit.** The developer’s, in `crates/pero-contracts/src/state/run.rs`.
- **R, reading.** The code reviewer reads the diff.
- **C, command.** The integration tester runs a command.

No case sleeps, uses the network, moves a clock or starts a process. Cases 30 to 33 use one temporary folder each, made with `tempfile::tempdir()`; no other case needs a file or a folder. A case that cannot run where it must run fails; a case of kind C or R that cannot be carried out is reported as `did not run` and counts as failed. No case passes by counting: where a case names a number of bytes, it also compares the bytes.

## Values and texts

The values E1, C3, X1, X2, X3 and the text T3, the texts of E1 (in 012), of X1 and of X2 (indented and in one line), the member of X3 as it is written, the member of X3A, the state C1, the YAML and the answer D are in sections 4.2 and 6 of `spec.md`, byte for byte. Five more texts are used here. Each is one line with no line feed at its end.

- **X2N,** X2 with `null` for the member, 468 bytes:

  ```json
  {"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","workflow_version":7,"workflow_hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"alice"},"started_at":"2026-12-10T03:00:02.417Z","interval":{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"},"run_attempt":1,"params":{},"overridden":[],"vars":{},"source_root":null}
  ```

- **X2W,** X2 with a number for the member, 465 bytes:

  ```json
  {"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","workflow_version":7,"workflow_hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"alice"},"started_at":"2026-12-10T03:00:02.417Z","interval":{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"},"run_attempt":1,"params":{},"overridden":[],"vars":{},"source_root":5}
  ```

- **X2F,** X2 with the member first, before `format`, 488 bytes:

  ```json
  {"source_root":"/home/alice/src/portal","format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","workflow_version":7,"workflow_hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"alice"},"started_at":"2026-12-10T03:00:02.417Z","interval":{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"},"run_attempt":1,"params":{},"overridden":[],"vars":{}}
  ```

- **X2M,** X2 with the member in the middle, before `trigger`, 488 bytes:

  ```json
  {"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","workflow_version":7,"workflow_hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","source_root":"/home/alice/src/portal","trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"alice"},"started_at":"2026-12-10T03:00:02.417Z","interval":{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"},"run_attempt":1,"params":{},"overridden":[],"vars":{}}
  ```

- **X3A,** X3 in ASCII only, 530 bytes. The backslashes are part of the text: in a Rust source it is a raw string.

  ```json
  {"format":1,"run_id":"2026-12-10T03-00-02Z_k7f2","space":"team","workflow":"portal-export","workflow_version":7,"workflow_hash":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"alice"},"started_at":"2026-12-10T03:00:02.417Z","interval":{"start":"2026-12-09T03:00:00.000Z","end":"2026-12-10T03:00:00.000Z"},"run_attempt":1,"params":{},"overridden":[],"vars":{},"source_root":"/home/zo\u00eb/\u30c7\u30fc\u30bf/a\tb\nc\u001b[31m\u202ed\"e\\f"}
  ```

**Words.**

- “The text of X” is what `to_json` gives, indented and with a line feed at its end. “The line of X” is what `serde_json::to_string` gives.
- “X with V for N” is the text or the line of X read as a `serde_json::Value`, with the member N of the root set to V, written as bytes with `serde_json::to_vec`. “X with V for the member” is that with `source_root` for N. “X without N” has that member removed. “X with the member N” has one more member of the name N at the root, with the value `"/srv/pero/spaces/team/portal"`.
- `Invalid(K)` is `Err(ReadError::Invalid { kind: K, .. })` whose `std::error::Error::source` is `Some`.
- **The nine values** are those of R5: `5`, `0`, `1.5`, `true`, `false`, `["/srv/pero/spaces/team/portal"]`, `[]`, `{}`, `{"path":"/srv/pero/spaces/team/portal"}`.
- **The six names** are those of R8: `sourceRoot`, `source`, `source_roots`, `root`, `source_file`, `workdir`.
- **The ten texts** are those of R4: the empty text; one space; `portal`; `./portal`; `/`; `/srv/pero/spaces/team/portal/`; ` /srv ` with a space at each end; the one character U+0000; the four letters `null`; a slash and 100 000 times `a`.
- **The seven run commands** are `run_list`, `run_show`, `run_log`, `run_start`, `run_rerun`, `run_resume`, `run_cancel`.
- “A store” is `pero_state::FileStore::new(root)` with `root` the text of the path `data` inside a fresh temporary folder whose path was resolved once with `canonicalize`. A future of the store is polled once and must be ready, as the frozen targets of 110 do it. “The run of N” is a `NewRun` with `state` C1 as `RunState::from_json` reads it, `context` N, `workflow` `b"abc".to_vec()`, whose hash the contexts name, and `steps` `Vec::new()`; `run` is its `run_ref()`. The file of the context is `store.run_files(&run).context_file`; a case reads it with `std::fs::read`.

## The interface

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | Nothing | Build E1 with one struct literal of `RunContext` that names fifteen members, the last of them `source_root: None`; build X1, C3, X2 and X3 from it with `..` | It compiles. `e1.source_root == None`, `x1.source_root == Some("/srv/pero/spaces/team/portal".to_string())`, `x1 != e1`, and `x2.source_root.as_deref() == Some("/home/alice/src/portal")` | I1 | A |
| 2 | Nothing | Read `RunContext::FORMAT` and `RunContext::KIND` | `FormatVersion::V1` and `"run context"` | F1 | A |

## Writing

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 3 | E1 | `to_json` | Exactly the text of E1 in 012, 753 bytes. It does not hold `source_root` | W1 | A |
| 4 | C3 | `serde_json::to_string`, and `to_json` | The line of C3 in 012, 449 bytes. The text has 546 bytes and is the text of X2 without the comma after `"vars": {}`, the line feed and the line `  "source_root": "/home/alice/src/portal"`. Neither holds `source_root` | W1 | A |
| 5 | X1 | `to_json`, and `serde_json::to_string` | Exactly the text of X1, 802 bytes. It is the text of E1 in which `api"`, a line feed, two spaces, `}`, a line feed, `}` is replaced by `api"`, a line feed, two spaces, `},`, a line feed, two spaces, `"source_root": "/srv/pero/spaces/team/portal"`, a line feed, `}`. The line is the line of X1, 652 bytes | W2 | A |
| 6 | X2 | `serde_json::to_string`, and `to_json` | The line of X2, 488 bytes: the line of C3 with `,"source_root":"/home/alice/src/portal"` before its closing brace. Exactly the text of X2, 589 bytes | W2 | A |
| 7 | X3 | `serde_json::to_string`, and `to_json` | The line has 514 bytes: the line of C3 without its closing brace, a comma, the member of X3 as section 6 gives it, 64 bytes, and a closing brace. It holds the character U+202E and does not hold the six characters `\u202e`. The text has 615 bytes and ends with `  "vars": {},`, a line feed, two spaces, that member with one space after its colon, a line feed, `}`, a line feed | W3 | A |
| 8 | C3 with `source_root: Some("\u{0}".to_string())` | `serde_json::to_string` | The line ends with `"vars":{},"source_root":"\u0000"}`, where `\u0000` is six characters | W3 | A |
| 9 | X1 with `format` set to `FormatVersion::new(2)` | `to_json` | `Err(WriteError::WrongFormat { kind: "run context", found: 2, expected: 1 })` | W4 | A |

## Reading

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 10 | The text of E1; the line of C3; X1 without `source_root` | `RunContext::from_json` of each | E1 with `source_root == None`; C3; E1 | R1 | A |
| 11 | X2N; X1 with `null` for the member; E1 with `null` for the member | `RunContext::from_json` of each | C3; E1; E1 | R2 | A |
| 12 | The text of X1; the line of X2; the text of X1 with every line feed replaced by a carriage return and a line feed; the text of X1 without its last byte | `RunContext::from_json` of each | X1; X2; X1; X1 | R3 | A |
| 13 | X2F and X2M | `RunContext::from_json` of each; `serde_json::to_string` of what X2F reads as | X2 both times. The line of X2: the member is written last again | R3, W2 | A |
| 14 | For each of the ten texts T: C3 with T for the member | `RunContext::from_json`; then `to_json` of the value and `from_json` of that | `source_root.as_deref() == Some(T)` for each of the ten, and the second reading gives the same value | R4, W3 | A |
| 15 | X3A; the line of X3; the text of X3 | `RunContext::from_json` of each | X3 three times, so `source_root.as_deref() == Some(T3)` | R4, R11 | A |
| 16 | For each of the nine values V: X1 with V for the member, and X2 with V for the member; and X2W | `RunContext::from_json` of the first and of X2W; `serde_json::from_value::<RunContext>` of the second read as a value | `Invalid("run context")` for each of the nine and for X2W; an error for each of the nine | R5 | A |
| 17 | The line of X2 with `/home/alice/src/portal` replaced by the six characters `\ud800`; the bytes of the line of X2 with the byte `h` of `/home` replaced by the byte `0xFF` | `RunContext::from_json` of each | `Invalid("run context")` both times | R6 | A |
| 18 | The line of X2 with `"source_root":"/home/alice/src/portal"` replaced by `"source_root":"/home/alice/src/portal","source_root":"/home/alice/src/portal"`; the same with `"source_root":null,"source_root":"/home/alice/src/portal"`; the text of X1 with the line of the member written twice, the first with a comma at its end | `RunContext::from_json` of each | `Invalid("run context")` three times | R7 | A |
| 19 | For each of the six names N: X1 with the member N, and E1 with the member N | `RunContext::from_json` of each | `Invalid("run context")` twelve times | R8 | A |
| 20 | C1; C1 with the member `source_root`; the line of X2 with `"trigger":{"kind":"manual"}` replaced by `"trigger":{"kind":"manual","source_root":"/x"}` | `RunState::from_json` of the first two; `RunContext::from_json` of the third | C1 reads. `Invalid("run state")`. `Invalid("run context")` | R8 | A |
| 21 | X1 with `2` for `format`; the bytes `{"format":2,"source_root":5}`; X1 with `0` for `format` | `RunContext::from_json` of each | `Err(ReadError::Unsupported { kind: "run context", source: FormatVersionError::Unsupported { found: 2, newest: 1 } })`; `Err(ReadError::Unsupported { .. })`; `Invalid("run context")` | R9 | A |
| 22 | The 802 bytes of the text of X1 | `RunContext::from_json` of the first `n` bytes, for every `n` from 0 to 800; then of the first 801 bytes | An error for each of the 801 lengths, and no panic. The first 801 bytes read as X1 | R10, R3 | A |
| 23 | The text of X1 with `"/srv/pero/spaces/team/portal"` replaced by 100 000 times `[` and 100 000 times `]` | `RunContext::from_json` | `Invalid("run context")`, and no panic | R10 | A |
| 24 | E1, X1, C3, X2, X3; the texts of E1 and of X1; the lines of C3 and of X2 | For each value, `from_json` of its `to_json`, and `serde_json::from_str` of its `serde_json::to_string`. For each text, `to_json` of its `from_json`. For each line, `serde_json::to_string` of its `serde_json::from_str::<RunContext>` | The value, ten times. The text, byte for byte, twice: a context written before this task is written back as it was. The line, twice | R11, R1, W1 | A |

## Schemas

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 25 | `schemars::schema_for!(RunContext)` as a JSON value | Read the root | `type` is `"object"` and `additionalProperties` is `false`. `required` has fourteen entries, and as a set they are `format`, `run_id`, `space`, `workflow`, `workflow_version`, `workflow_hash`, `trigger`, `started_by`, `started_at`, `interval`, `run_attempt`, `params`, `overridden`, `vars`. The names in `properties` are, as a set, those fourteen and `source_root` | S1 | A |
| 26 | `jsonschema::validator_for` of that schema | `is_valid` of: the text of E1, the line of C3, the text of X1, the line of X2, X3 as `serde_json::to_value`, X1 with `null` for the member, X1 with `""` for the member; then of X1 with each of the nine values for the member; of X1 with the member N for each of the six names; of X1 without `vars` | `true` for the seven. `false` for each of the nine, for each of the six and for the last | S2 | A |
| 27 | `schemars::schema_for!(RunState)` and `schemars::schema_for!(RunDetail)` as JSON texts; for each of the seven run commands, `route("POST", &command_path(name))` | Search each text for `source_root`; for each command, the JSON texts of `(info.request_schema)()` and of `(info.response_schema)()` | `route` finds each of the seven. None of the sixteen texts holds `source_root` | S3 | A |

## The answers of the API

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 28 | `state`: C1 read with `RunState::from_json`, with `status` set to `RunStatus::Running`. `workflow`: `pero_workflow::parse` of the YAML of section 6 | `RunSummary::new(&state, &context)`, `RunDetail::new(&state, &context, &workflow, Vec::new())` and `encode_response::<RunShowRequest>(&Ok(detail))`, each for `context` X2 and for `context` C3 | The two summaries are equal, and the two details are equal. Both answers are the status 200 and exactly the 575 bytes of D, which hold neither `source_root` nor `/home/alice/src/portal` | V1 | A |

## The stub of `pero-api`

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 29 | `seed`: `RunSeed::new(&run, 7, yaml, RunStatus::Running, interval)`, with `run` the address of C3, `yaml` the YAML of section 6 and `interval` that of C3 | Read `context().source_root` and `serde_json::to_string(context())` of: `seed`; `seed` after `.status(RunStatus::Failed)`, `.started_at(…)`, `.ended_at(…)`, `.manual("alice")`, `.default_param("limit", ParamValue::Number(250.into()))`, `.given_param("region", ParamValue::String("eu".to_string()))`, `.var("BUCKET", "exports")`, `.request(RunRequestKind::Cancel, "alice", …)` and `.step(StepSeed::new(…, StepStatus::Waiting))`, with `2026-12-10T03:00:02.417Z`, `2026-12-10T03:05:00Z` and `2026-12-10T03:04:00Z` for the three moments and the step `fetch`; `seed` after `.rerun("alice", &based_on, &from_step, 2)` with the run id `2026-12-09T03-00-02Z_abcd` and the step `fetch` | `None` three times, and none of the three lines holds `source_root` | B1 | A |

## Through the store

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 30 | A store | `create_run` of the run of X2; read the file of the context; `run_context(&run)` | `Ok`. The file holds exactly the text of X2, 589 bytes, which is `to_json` of X2: its last lines are `  "vars": {},`, `  "source_root": "/home/alice/src/portal"` and `}`. `Ok(Some(context))` with `context == X2` | P1 | A |
| 31 | A store | `create_run` of the run of X3; read the file of the context; `run_context(&run)` | `Ok`. The file holds exactly `to_json` of X3, 615 bytes, with the character U+202E in it. `Ok(Some(context))` with `context == X3` and `context.source_root.as_deref() == Some(T3)` | P1, R4 | A |
| 32 | A store with the run of X2 created, and the bytes of the file of the context kept | `write_run_state` of the state with `status` set to `RunStatus::Running`; read the file again. Then a second `FileStore::new` of the same root: `active_runs()`, `run_context(&run)`, `run_state(&run)` | `Ok`, and the file holds the same bytes. `active_runs()` is the one run. `run_context` gives X2, so `source_root.as_deref() == Some("/home/alice/src/portal")`. `run_state` gives the running state | P2 | A |
| 33 | A store | `create_run` of the run of C3; read the file of the context; `run_context(&run)` | `Ok`. The file has 546 bytes, is `to_json` of C3 and does not hold `source_root`. `Ok(Some(context))` with `context == C3` and `context.source_root == None` | P3, W1 | A |

## A build that does not know the member

No case, and why: a reader from before this task cannot be built inside this workspace, and a struct that a test defines to stand for it tests no code of Pero (024 design review 1, finding 4). The design measured the row with the real types of main, and section 7 of `spec.md` has the result:

| The document | `RunContext::from_json` of main 40cd2fb |
| --- | --- |
| The text of E1 | The value; written back in the same 753 bytes |
| The line of C3 | The value |
| The text and the line of X1, the text and the line of X2, the line of X3, and X2N | `ReadError::Invalid`, kind `run context`, with the source ``unknown field `source_root`, expected one of `format`, `run_id`, `space`, `workflow`, `workflow_version`, `workflow_hash`, `trigger`, `started_by`, `started_at`, `interval`, `run_attempt`, `params`, `overridden`, `vars` `` |

The design reviewer can repeat it while `crates/pero-contracts` of the task branch is that of main, which it is until development: `cargo run --offline` in `target/design1-032/probe-old`, a scratch program that depends on that crate by its path and reads the texts in `target/design1-032/out/` (`notes.md`). What the cases do check of F3: the bytes of a context without the member are those of before (cases 3, 4, 24 and 33), and a real type of this build that does not have the member answers `Invalid` for it (case 20, the run state).

## Commands

Each is run in the task worktree. A command that cannot be run is reported as `did not run`.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 34 | The task branch after development, nothing built by another command of this list | `cargo test -p pero-acceptance --test ops_wire_prune case_67`, alone and before every other test command | 1 passed, 0 failed: the source of the crate `pero` still passes the case of 233 that reads it | K1, K2 | C |
| 35 | The same | `cargo test -p pero-acceptance --test contracts_run_source_root`, and the same with `-- --list` | 0 failed and 0 ignored. The list names at least one test `case_<n>_…` for every `n` from 1 to 33 | Every statement with a case of kind A | C |
| 36 | The same | `cargo test -p pero-acceptance --test contracts_state` | 50 passed, 0 failed, among them `schemas::case_44_the_schema_of_a_document_is_a_closed_object_with_the_members_of_d1` | S1, Q1, K1 | C |
| 37 | The same | `cargo test -p pero-acceptance --test <target>` for `skeleton`, `state_runs`, `state_logs`, `state_prune`, `state_history`, `state_commands`, `ops_prune`, `ops_wire_prune`, `contracts_api`, `api_stub_runs`, `api_stub_log`, at most four at once | 0 failed in each, with the number of tests of main 40cd2fb: 43, 76, 67, 73, 62, 66, 93, 47, 85, 40 and 42. A target that main has changed since has the number of main | W1, V1, B1, K1 | C |
| 38 | The same | `scripts/check.sh` | Exit status 0 | K5 | C |
| 39 | The same | The search of section 9.4 of `spec.md`, typed from there, and for every hit that opens a struct literal without `..`, the lines of the literal | Every such literal names the member `source_root`, and outside the new target it is the line `source_root: None,` directly after the line of the `vars` member. Outside `tests/acceptance/tests/contracts_run_source_root/` the hits are the 41 of section 9.4, unless main has added one | K1, I1 | C |
| 40 | The same | `git diff --stat main...HEAD -- '*.toml' Cargo.lock` | No output | K3 | C |
| 41 | The same | `git diff --stat main...HEAD -- tests/acceptance`, and `git diff main...HEAD` of the nine files of section 9.1 | The files of the new folder, and the nine files: ten added lines and one changed line, those of section 9.1 | K1 | C |
| 42 | The same | `git cat-file -e main:tasks/300-assembly/spec.md`, and `git cat-file -e HEAD:tasks/300-assembly/spec.md` | Both fail: neither main nor the task branch holds the specification of 300-assembly | F2 | C |

## Unit

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 43 | The unit tests of `run.rs` as they are on main, with the line `source_root: None,` in the literal of `context()` | `cargo test -p pero-contracts` | They pass unchanged; on main 40cd2fb the crate has 164 unit tests, before the cases 44 and 45 are added | W1, K1 | U |
| 44 | The context of `context()` with `source_root: Some("/srv/pero/spaces/team/portal".to_string())` | `to_json`, then `from_json` of the bytes | The text ends with a line feed, `  "source_root": "/srv/pero/spaces/team/portal"`, a line feed, `}` and a line feed. The value is read back | W2, R3, R11 | U |
| 45 | The JSON of `context()` as a value, with `null`, with `5`, and with one more member `sourceRoot` | `from_json` of each | `source_root == None`; `ReadError::Invalid`; `ReadError::Invalid` | R2, R5, R8 | U |

## Reading

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 46 | `git diff main...HEAD -- crates/pero-contracts` | Read it | Only `src/state/run.rs` changes: the seven lines of the member as section 4.1 gives them, after the member `vars`; one line in the literal of `context()`; the unit tests. No line of `src/api/`, `src/lib.rs` or `src/state/mod.rs` | I1, V2, F1 | R |
| 47 | `git diff main...HEAD -- crates/pero-api crates/pero-state crates/pero` | Read it | Eight added lines `source_root: None,`, in the eight files of section 11 and at its places, and nothing else. In `crates/pero` the text `source_root` stands in these two lines only | K1, K2, K4, B1 | R |
| 48 | `git diff main...HEAD -- tasks/012-contracts-state/spec.md` | Compare with section 8 | Exactly T1 to T5. No other specification of a merged task changes | Q1 | R |
| 49 | `git diff main...HEAD` of the nine files of section 9.1 | Compare with section 9.1 | Exactly the eleven lines | K1 | R |
| 50 | `git diff --stat main...HEAD` | Read the list of files | Only files that section 11 names | K1, K3, K4 | R |

## Coverage

| Statement | Cases |
| --- | --- |
| I1 | 1, 39, 46 |
| W1 | 3, 4, 24, 33, 37, 43 |
| W2 | 5, 6, 13, 30, 44 |
| W3 | 7, 8, 14, 31 |
| W4 | 9 |
| R1 | 10, 24 |
| R2 | 11, 45 |
| R3 | 12, 13, 22, 44 |
| R4 | 14, 15, 31 |
| R5 | 16, 45 |
| R6 | 17 |
| R7 | 18 |
| R8 | 19, 20, 45 |
| R9 | 21 |
| R10 | 22, 23 |
| R11 | 15, 24, 44 |
| S1 | 25, 36 |
| S2 | 26 |
| S3 | 27 |
| M1 to M5 | No code of this task: 200 builds them and owns their tests (its R5, R11, W2). What the type and the store carry is checked by 30 to 33 |
| M6 | 47 (the crate `pero` sets `None` and reads no record) |
| F1 | 2, 46 |
| F2 | 42, and R1 with 10 and 24 |
| F3 | Measured by the design with the types of main (the section “A build that does not know the member”); its first half by 3, 4, 24 and 33, the mechanism on a real type by 20 |
| V1 | 28, 37 |
| V2 | 46 |
| B1 | 29, 37, 47 |
| P1 | 30, 31 |
| P2 | 32 |
| P3 | 33 |
| Q1 | 48, 36 |
| K1 | 34, 37, 39, 41, 47, 49, 50 |
| K2 | 34, 47 |
| K3 | 40, 50 |
| K4 | 47, 50 |
| K5 | 38 |

## What the launch asked to be covered

| Asked | Cases |
| --- | --- |
| A document with the member | 5, 6, 12, 30 |
| Without it | 3, 4, 10, 33 |
| With `null` | 11 (X2N), 26 |
| With a wrong type | 16 (X2W and the nine values), 26 |
| A text with control characters and letters outside ASCII | 7, 8, 15 (X3A), 31 |
| The order of the members when written | 5, 6, 13, 30, 44 |
| An older document read by the new type and written back byte for byte | 10, 24 |
| What an older build says of a document with the member | The section “A build that does not know the member”: a measurement of the design, with 20 for the mechanism |
| The schema | 25, 26, 27, 36 |
| A new acceptance target of its own | 35 |

## Counts

| Kind | Cases | Number |
| --- | --- | --- |
| A | 1 to 33 | 33 |
| C | 34 to 42 | 9 |
| U | 43 to 45 | 3 |
| R | 46 to 50 | 5 |
| All | 1 to 50 | 50 |
