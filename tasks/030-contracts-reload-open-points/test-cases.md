# 030-contracts-reload-open-points: test cases

Design pass 1, iteration 1. The statement numbers refer to `spec.md`, section 5; `AM1` to `AM30` are the amendments of its sections 7 and 8; `T1`, `T1N`, `T2`, `T3` and `T4` are the texts of its section 4.3; `Ex28`, `Ex29`, `OL`, `OE` and the long list are those of its section 6. “016” is `tasks/016-contracts-api-workflows-daemon/spec.md`, “023” is `tasks/023-contracts-reload-faults/`, and “155” is `tasks/155-api-stub-reload/`.

The cases 1 to 44 are the cases of this task. The cases 222 to 241 are cases for a backend: they go on after the cases 174 to 204 of 016 and 205 to 221 of 023 and are not tests of this task.

Kinds:

- **A**: acceptance test, written from the specification in the new folder `tests/acceptance/tests/contracts_reload_open_points/`. A `main.rs` that lists its modules makes it a test target of the crate `pero-acceptance`, and no manifest changes. Each case is one test whose name starts with `case_` and its number. The acceptance test author also makes the lines of section 10.1 of the specification in seven frozen files of 016 and 155; those lines add no case.
- **U**: unit test next to the code, in `crates/pero-contracts/src/api/workflow_daemon_tests.rs`, written or changed by the developer.
- **R**: checked by the code reviewer by reading; no automated test. The reviewer reads the local diff between main and the task branch, `git diff main...HEAD` in the task worktree, and the files of that worktree. There is no pull request at that step.
- **C**: a command that the integration tester runs in the task worktree; it changes no tracked file.
- **B**: a case for a backend, as 016 defines the kind. It fixes what the rules B38 to B41 mean for one starting state. No function of `pero-contracts` can run it, so the acceptance test author, the developer and the integration tester of 030 write and run nothing for it. The column “Run by” names the tasks that owe it as a test. The code reviewer of 030 reads each case against the rules (case 31).

**Every case of kind A runs on every machine.** Each calls pure functions of `pero-contracts`, `serde_json`, `schemars` and `jsonschema`: no file, no folder, no clock, no process, no socket, no network and no async runtime. So no case has a condition under which it does not run, none is skipped, and none passes by counting: each compares values.

Every expected value of the kinds A and U was checked on a prototype of the type in a scratch copy of the branch. Every expected result of the kind B was checked against a model of B38 to B41 with the amendments, written for this design and not part of the product; the model also ran the two further actions of case 241 on each case, and a selection of the cases of 016 and 023 as a check of itself (`notes.md`).

Conventions for the tests:

- All names come from `pero_contracts::api`, unless a case says otherwise; `SpaceName` and `WorkflowName` come from the crate root.
- A text in double quotes is a Rust string literal. `sp("…")` stands for `"…".parse::<SpaceName>().unwrap()` and `wn("…")` for the same with `WorkflowName`.
- `entry(space, file, workflow, outcome, version)` stands for `ReloadedFile { space: sp(space), file: file.map(str::to_string), workflow: workflow.map(wn), outcome, version, findings: vec![] }`, where `file` and `workflow` are an `Option<&str>` and `version` an `Option<u32>`.
- `removed(space, file, workflow, version)` stands for `entry(space, file, Some(workflow), ReloadOutcome::Removed, Some(version))`, and `rej(space, file)` for `entry(space, Some(file), None, ReloadOutcome::Rejected, None)`.
- “Reads” means that `serde_json::from_str` for the type returns `Ok`, and “is rejected” that it returns `Err`. “Written” means `serde_json::to_string`, unless a case names `to_string_pretty`.
- “`T2` with `file` set to …” and “`T1` without `space`” mean: read the text as a `serde_json::Value`, set or remove the member, and write it with `serde_json::to_string`.
- “Valid against the schema of `T`” means: `jsonschema::validator_for` of the schema that `schemars::schema_for!(T)` gives accepts the `serde_json::Value`.

## Cases of this task

### The member

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | A test file imports `DaemonReloadRequest`, `DaemonReloadResponse`, `ReloadOutcome` and `ReloadedFile` | Build three values with a struct expression that names all six members: `ReloadedFile { space: sp("team"), file: None, workflow: Some(wn("nightly")), outcome: ReloadOutcome::Removed, version: Some(2), findings: vec![] }`; the same with `file: Some(String::from("/x.yaml"))`; the same with `file: Some(String::new())` | It compiles. The three values are unequal, each to each, and a clone of the first equals it. `file` of the first is `None`, and `file.as_deref()` of the second is `Some("/x.yaml")` | I1, I2, I3 | A |
| 2 | `removed("team", None, "nightly", 2)` | Write it; turn it into a `serde_json::Value` | The text is exactly `T1`. The object has exactly the five members `space`, `workflow`, `outcome`, `version` and `findings`: no member `file`, also not with `null` | W1 | A |
| 3 | `removed("team", Some("/srv/pero/spaces/team/portal/pero/nightly.yaml"), "nightly", 2)` | Write it | The text is exactly `T2`: `file` is the second member, so the text starts with `{"space":"team","file":"` | W2 | A |
| 4 | The texts `T1` and `T1N` | Read each as a `ReloadedFile`; write the value of `T1N` | `T1` reads as `removed("team", None, "nightly", 2)`. `T1N` reads as an equal value, and is written as exactly `T1` | R1, W1 | A |
| 5 | The texts `T2` and `T4` | Read each; write each value | `T2` reads with `file.as_deref()` equal to `Some("/srv/pero/spaces/team/portal/pero/nightly.yaml")` and is written as `T2`. `T4` reads with `file.as_deref()` equal to `Some("")` and is written as exactly `T4`. Neither value equals the value of `T1` | R2, W3, I2 | A |
| 6 | `T2` with `file` set to `7`, to `true`, to `["/a.yaml"]` and to `{"path":"/a.yaml"}` | Read each as a `ReloadedFile` | Each of the four is rejected | R3 | A |
| 7 | `T1` with the member `"path":"/a.yaml"` added; `T1` without `space`; without `outcome`; without `findings`; `T1` with `findings` set to `null`; `T1` without `workflow`; `T1` without `version` | Read each | The first five are rejected. The last two read: the one with `workflow` equal to `None`, the other with `version` equal to `None` | R4 | A |
| 8 | The text `T3` | Read it; write the value | It reads as `entry("team", None, None, ReloadOutcome::Accepted, None)` and is written as exactly `T3`: the type checks no rule between its members | R5 | A |

### The order

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 9 | The list `OL`, its eleven entries built with `rej` and `removed` in the order of its table | `DaemonReloadResponse::new(OL)`; read the space, the file and the workflow of every entry | Eleven entries, in the order `OE`: (`team`, none, `zeta`), (`team`, none, `alpha`), (`team`, `/srv/pero/spaces/team`, none), (`team`, `/srv/pero/spaces/team/portal`, none), (`team`, `/srv/pero/spaces/team/portal-eu/pero/report.yaml`, none), (`team`, `/srv/pero/spaces/team/portal/pero`, none), (`team`, `/srv/pero/spaces/team/portal/pero/nightly.yaml`, none), (`team-eu`, none, `beta`), (`team-eu`, `/a.yaml`, none), (`team-eu`, `/srv/pero/spaces/team-eu`, none), (`team-eu`, `/srv/pero/spaces/team-eu/main/pero/nightly.yaml`, none). Every entry of `OL` is in the answer as it was given: `zeta` has the version 9, `alpha` 1 and `beta` 6. So the space `team` stands before `team-eu`, an entry without a file before every file of its space and after every entry of the space before, `portal` before `portal-eu/…` before `portal/pero`, and a folder before what lies below it | O1, O2, O3 | A |
| 10 | `OL` in the opposite order, entry 11 first | `DaemonReloadResponse::new` of it | The order of case 9 with its first two entries in the other order: (`team`, none, `alpha`) and then (`team`, none, `zeta`). The other nine entries stand as in case 9. So entries of one space without a file keep the order they were given in, and nothing but the space and the file is compared | O4 | A |
| 11 | The long list of section 6: 48 entries of the space `s`, for `i` from 0 to 23 first `rej("s", "/f/NN.yaml")` with `NN` equal to `23 - i` in two digits, then `removed("s", None, "wMM", i + 1)` with `MM` equal to `(i * 7) % 24` in two digits | `DaemonReloadResponse::new` of it | 48 entries. The first 24 have no file, and their workflows are, in this order, `w00`, `w07`, `w14`, `w21`, `w04`, `w11`, `w18`, `w01`, `w08`, `w15`, `w22`, `w05`, `w12`, `w19`, `w02`, `w09`, `w16`, `w23`, `w06`, `w13`, `w20`, `w03`, `w10`, `w17`, with the versions 1 to 24: the order they were given in. The last 24 have the files `/f/00.yaml` to `/f/23.yaml`, in rising order | O2, O4 | A |

Eight faults were put into the function of the prototype, one at a time, and each made a case fail (`notes.md`): entries without a file last; a sort that is not stable; the workflow as a third key; the files compared as paths; the file before the space; longer files first; no sort; and the space as the only key. Two cases are the only one that catches a fault, so the target must not drop them: case 9 for a comparison as paths and for longer files first, and case 11 for a sort that is not stable.

### The examples and the frame

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 12 | The four entries of `Ex28`, built with `entry` and `removed` and given in the order that the example names: `entry("sandbox", Some("/srv/pero/spaces/sandbox/main/pero/nightly.yaml"), Some("nightly"), ReloadOutcome::Accepted, Some(3))`, `removed("sandbox", None, "cleanup", 3)`, `removed("archive", Some("/srv/pero/spaces/archive/pero/old-export.yaml"), "old-export", 4)`, `removed("sandbox", None, "export", 5)` | `DaemonReloadResponse::new` of them; `to_string_pretty`; read the pretty text; `to_string` | The pretty text is exactly the text of `Ex28`, and it reads back as an equal value. The compact text is exactly the compact text of `Ex28`. The second and the third entry have no `file` and the workflows `cleanup` and `export`; the first has the space `archive` | E1, W1, W2, O1, O2 | A |
| 13 | The answer of case 12 | `encode_response::<DaemonReloadRequest>(&Ok(answer.clone()))`; then `decode_response::<DaemonReloadRequest>(STATUS_OK, &body)` | The status is `STATUS_OK`, which is 200, and the body is exactly the bytes of the compact text of `Ex28`. Decoding gives `Ok` of a value equal to the answer | E2 | A |
| 14 | The compact text of `Ex28` with `"file":"/srv/pero/spaces/sandbox/main/pero/nightly.yaml"` replaced by `"file":7`; the test checks that the text changed | `decode_response::<DaemonReloadRequest>(STATUS_OK, …)` of its bytes | `Err(ResponseError::Malformed { command, status, .. })` with `command` equal to `"daemon_reload"` and `status` equal to 200 | E3 | A |
| 15 | The text of `Ex29` | Read it as a `DaemonReloadResponse`; write the value | It reads and is written as exactly the same text. It has one entry, with `version` equal to `Some(u32::MAX)` and `findings` equal to `[CheckFinding { layer: CheckLayer::Environment, step: None, message: "the workflow nightly of the space team has the version 4294967295, and there is no next one".to_string() }]` | E4 | A |

### Schemas

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 16 | `schemars::schema_for!(ReloadedFile)` as a `serde_json::Value` | Read `type`, `additionalProperties`, `required` and the names in `properties` | `type` is `"object"` and `additionalProperties` is `false`. `required`, as a set, is exactly `space`, `outcome`, `findings`. The names in `properties`, as a set, are exactly `space`, `file`, `workflow`, `outcome`, `version`, `findings` | S1 | A |
| 17 | The same schema | Check against it: `T1`, `T1N`, `T2`, `T3` and `T4`; `T2` with `file` set to `7`, to `true`, to `["/a.yaml"]` and to `{}`; `T1` with the member `"path":"/a.yaml"` added | The first five are valid. The other five are not valid | S2 | A |
| 18 | `schemars::schema_for!(DaemonReloadResponse)` | Check the text of `Ex28` and the text of `Ex29` against it | Both are valid | S3 | A |

### Unit tests: kind U, by the developer

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 19 | `crates/pero-contracts/src/api/workflow_daemon_tests.rs` | Change the two lines that the type breaks: line 57 to `file: Some(file.to_string()),` and line 558 to `.map(\|file\| (file.file.as_deref().unwrap(), file.outcome))`; run the tests of the file | Every unit test that the file has on main is still there, compares what it compared, and passes | X2 | U |
| 20 | The list `rej("team-eu", "/a")`, `removed("team", None, "b", 2)`, `rej("team", "/srv/x")`, `removed("team", None, "a", 1)`, `rej("team", "/srv/x-eu/pero/r.yaml")`, `rej("team", "/srv/x/pero")`, built with helpers of the unit tests | `DaemonReloadResponse::new` of it; read the space, the file and the workflow of every entry | (`team`, none, `b`), (`team`, none, `a`), (`team`, `/srv/x`, none), (`team`, `/srv/x-eu/pero/r.yaml`, none), (`team`, `/srv/x/pero`, none), (`team-eu`, `/a`, none) | O1 to O4 | U |
| 21 | The texts `T1` and `T1N` | Read each; write each value | Both read as an entry whose `file` is `None`, the two values are equal, and both are written as exactly `T1` | W1, R1 | U |

In the table a `\|` stands for the character `|` of the code.

### Reading: kind R, by the code reviewer

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 22 | The task worktree after development | Read `crates/pero-contracts/src/api/daemon.rs` and its local diff | `ReloadedFile`, `DaemonReloadResponse` and `new` are those of section 4.1, line for line: the attribute and the type of `file`, and the comments. The line that sorts is the line of main. `DaemonReloadRequest`, `ReloadOutcome`, the derives, `version` and `findings` are as on main | T2, I3 | R |
| 23 | The same | Read the part “The daemon commands” of the module documentation in `crates/pero-contracts/src/api/mod.rs`, and its local diff | The two points on `daemon_reload` end as section 4.2 gives them, sixteen lines after the line `//!   the last two cases the environment layer is run first, and a file with findings is`. Every other line of the file is as on main | T2 | R |
| 24 | The local diff of `crates/pero-api/` | Read it | One file, `src/stub/reload.rs`, with five removed and five added lines: at the lines 84, 248, 279, 295 and 313 of main the value of `file` stands in `Some(…)`, and nothing else changed. No check of a seed, no step of the reload and no test of the crate changed | X4, D17 | R |
| 25 | The local diff of `tests/acceptance/` | Read it against section 10.1 of the specification | The seven files of section 10.1 differ from main in exactly the lines listed there, each new line as it is given; the folder `contracts_reload_open_points` is new; no other file changed. Two expected values of frozen cases changed and no more: the required members of `ReloadedFile` in the cases 139 and 158 of 016 | X3, D16 | R |
| 26 | The local diff of `tasks/016-contracts-api-workflows-daemon/spec.md` | Read every hunk against section 7.1 | Seventeen changed places, `AM1` to `AM17`, each with its new text character for character and at its place. Untouched: the comments of `DaemonReloadRequest` and `ReloadOutcome`, the row of `daemon_reload`, the head and the steps 1 and 2 of B39, the second point and the last paragraph of B40, B41, `Ex23`, `Ex27`, D43, A41, A46 to A48 and section 11 | T1 | R |
| 27 | The local diff of `tasks/016-contracts-api-workflows-daemon/test-cases.md` | Read it against section 7.2 | Four changed places, `AM18` to `AM21`. No expected value of a case changed but the number 52 of case 139, and no row of the cases 174 to 204 | T1 | R |
| 28 | The local diffs of `tasks/023-contracts-reload-faults/`, `tasks/155-api-stub-reload/` and `tasks/131-config-spaces/` | Read them against section 8 | `AM22` and `AM23` in the specification of 023 and `AM24` in its test cases; `AM25` to `AM29` in the specification of 155; `AM30` in the specification of 131. Each mark names 030. No row of a test case of 023, no file of the test cases of 155 and nothing else of 131 changed | T1 | R |
| 29 | Section 5.6 of 016 after the edits, and `daemon.rs` | Compare the comments of `ReloadedFile`, of `space`, of `file` and of `workflow`, the type of `file`, and the comment of `files` | They are the same, line for line. The code block of 016 shows no attribute, as before | T3 | R |
| 30 | The local diff of `crates/` | Look for a change of `DaemonReloadRequest` or of its comments | There is none, so the request schema of `daemon_reload` is the one that main generates, and the description of the tool for an agent is unchanged | S4, D15 | R |
| 31 | The cases 222 to 241 below, and B38 to B41 as section 7.1 words them | Work out each case by the rules: which paths step 1 rejects, what steps 2 and 3 do with the files that name a workflow, what step 4 removes, the entries of B40 and their order by M4 | The entries and the state of every case, as the tables give them. In particular: the workflow is kept in the cases 228 (first reload), 229, 234 and 236 (`team`) and removed in 226, 230, 231, 232, 233 and 236 (`team-eu`); an entry without `file` stands first in its space; and the `version` of the `rejected` entry is 4294967295 in the cases 237 and 238 and absent in the second reload of case 240 | N1 to N9, V1 to V4 | R |
| 32 | The cases 174 to 204 of 016 and 205 to 221 of 023, and each amended sentence of B38 to B40 | Read what each amended sentence asks of a reload in which every record has a `source_file` and a `source_root`, no accepted version is 4294967295, and every unreadable path is written as the starts of those cases write it | Nothing new. `AM8` defines a word. `AM9` adds a folder that is itself a source and the folder `/`, which no case has. `AM10`: every unreadable path of the cases 205 to 221 is the folder of the space, a `/` and names, and no case has one at or below another. `AM11`: no record of those cases lacks one of the two members. `AM12`: no case has a version without a next one. `AM13`, `AM14`, `AM15`, `AM16` and `AM17` speak of a record that has no file. So every expected entry and every expected record of those 48 cases stands | P1 to P4, T1 | R |
| 33 | Section 3 of the specification, and the amended rules | Read the three things that a client may rely on, each against its rule | An entry without `file` has the outcome `removed` (`AM17`). Every `accepted` and every `rejected` entry has a `file` (`AM17`). Within one space, an answer with a `removed` entry without `file` has no `rejected` entry with a finding of the layer `file`: step 4 as `AM13` words it removes such a workflow only when step 1 rejected nothing, and only step 1 gives findings of that layer (B39, steps 1 and 2; B25) | N5, N7 | R |
| 34 | Sections 9 and 14 of the specification, and the workspace | Search for a client of the reload, `git grep -n -e DaemonReloadRequest -e daemon_reload -- crates ':!crates/pero-contracts'`, and read the hits; read the notes of section 14 | No crate calls `daemon_reload` as a client: the hits are the stub, the tables and walks over the nineteen commands, the list of `not_served!` in `crates/pero/src/backend.rs` and tests. So no pair of builds with the old and the new type exists. Each note of section 14 is advice and worded as advice; none states as a rule what sections 4, 5 and 7 do not say | D14 | R |

### Commands: kind C, by the integration tester

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 35 | The task worktree, after development | `git diff --name-only main...HEAD` | Every line is one of: `crates/pero-contracts/src/api/daemon.rs`, `crates/pero-contracts/src/api/mod.rs`, `crates/pero-contracts/src/api/workflow_daemon_tests.rs`, `crates/pero-api/src/stub/reload.rs`, `docs/open-questions.md`, the six files `daemon.rs`, `forms.rs`, `long_lists.rs`, `schemas.rs`, `skeleton.rs` and `support.rs` of `tests/acceptance/tests/contracts_api_workflows_daemon/`, `tests/acceptance/tests/api_stub_reload/expect.rs`, a file of `tests/acceptance/tests/contracts_reload_open_points/`, `tasks/016-contracts-api-workflows-daemon/spec.md`, `tasks/016-contracts-api-workflows-daemon/test-cases.md`, `tasks/023-contracts-reload-faults/spec.md`, `tasks/023-contracts-reload-faults/test-cases.md`, `tasks/155-api-stub-reload/spec.md`, `tasks/131-config-spaces/spec.md`, or a file of `tasks/030-contracts-reload-open-points/` | X2 | C |
| 36 | The same | `cargo test -p pero-acceptance --locked --test contracts_reload_open_points` | No failure and no ignored test. The list of tests holds, for every number from 1 to 18, a test whose name starts with `case_`, that number and `_` | I, W, R, O, S, E | C |
| 37 | The same | `cargo test -p pero-acceptance --locked --test contracts_api_workflows_daemon`, then the same with `--test api_stub_reload`, then with `--test contracts_api` | The first ends with `64 passed; 0 failed; 0 ignored`, the second with `83 passed; 0 failed; 0 ignored`, and the third with no failure and no ignored test | X3 | C |
| 38 | The same | `cargo test -p pero-contracts --locked --lib api::`, then `cargo test -p pero-api --locked --lib` | Neither has a failure. The tests of the cases 20 and 21 are in the list of the first | X4; the cases 19 to 21 | C |
| 39 | The same | `git diff --numstat main...HEAD -- tests/acceptance/tests/contracts_api_workflows_daemon tests/acceptance/tests/api_stub_reload` | Seven lines, added and removed: 13 and 7 for `daemon.rs`, 2 and 2 for `forms.rs`, 15 and 12 for `long_lists.rs`, 1 and 1 for `schemas.rs`, 1 and 1 for `skeleton.rs`, 1 and 1 for `support.rs`, and 2 and 2 for `api_stub_reload/expect.rs` | X3 | C |
| 40 | The same | `git diff --numstat main...HEAD -- crates/pero-contracts/src/api/daemon.rs crates/pero-contracts/src/api/mod.rs crates/pero-api` | Three lines: 19 added and 9 removed for `daemon.rs`, 13 and 9 for `mod.rs`, 5 and 5 for `crates/pero-api/src/stub/reload.rs` | T2, X4 | C |
| 41 | The same | `git diff --exit-code main...HEAD -- crates/pero Cargo.toml Cargo.lock CLAUDE.md docs/concept.md tests/acceptance/Cargo.toml crates/pero-contracts/Cargo.toml crates/pero-api/Cargo.toml` | No output and the exit code 0 | X2 | C |
| 42 | The same | `awk 'length($0) > 100' crates/pero-contracts/src/api/daemon.rs crates/pero-contracts/src/api/mod.rs`, then `grep -c 'pub file: Option<String>,' crates/pero-contracts/src/api/daemon.rs` and `grep -c 'pub file: String,' crates/pero-contracts/src/api/daemon.rs` | The first prints nothing. The second prints 1 and the third 0 | T2, I1 | C |
| 43 | The same | The `grep` of the block below, which counts the lines that hold a mark of 030 in the six amended documents | 15 for the specification of 016 and 3 for its test cases; 2 for the specification of 023 and 1 for its test cases; 5 for the specification of 155; 1 for the specification of 131 | T1 | C |
| 44 | The same | `scripts/check.sh` | It ends with “all checks passed” and the exit code 0 | X1 | C |

The command of case 43 as it is typed:

```sh
grep -c -e 'ext of 030' -e 'is of 030' -e 'Task 030-contracts-reload-open-points' \
  tasks/016-contracts-api-workflows-daemon/spec.md \
  tasks/016-contracts-api-workflows-daemon/test-cases.md \
  tasks/023-contracts-reload-faults/spec.md \
  tasks/023-contracts-reload-faults/test-cases.md \
  tasks/155-api-stub-reload/spec.md \
  tasks/131-config-spaces/spec.md
```

On main every count is 0 (measured). A `grep -c` of a file without a match ends with the exit code 1; here every file has one.

## The reload: kind B, cases for a backend

These cases are not tests of this task (see “Kinds”). They cover what this task adds to B38 to B41 and the two cases that design review 1 of 023 found missing, and they are written so that the designs of 222 and of the task proposed as 165 can copy them.

The setting is that of the cases 174 to 204 of 016 and 205 to 221 of 023. It is repeated here, with what is new marked as new:

- The space `team` is folder-managed. `S` stands for its folder, `/srv/pero/spaces/team`. `P` stands for the source root `S/portal` and `Q` for `S/billing`. A file written `P/pero/x.yaml` has the root `P`. As texts, every path under `Q` is before every path under `P`.
- The bytes of a file decide what it names. `N2`, `N3` and `N4` are three different files that pass layer 1 and name `nightly`; `R1` and `R2` are two that name `report`; `E1` is one that names `report-eu`; `X` is a file that fails layer 1.
- The rest of layer 2 finds nothing for a file, unless the case says that the file *fails layer 2 under* a root; `F` stands for the one finding then, with the layer `environment`.
- `path = U` says that the path is an unreadable path of this reload. `FU` stands for its findings: at least one, each with the layer `file`, no `step`, and a message that holds the path. `FS` stands for the findings of a space that cannot be read: at least one, each with the layer `file`, no `step`, and a message that holds `S`. `L1` stands for the findings of layer 1, at least one, each with the layer `file`. `also(path)` stands for one finding with the layer `environment`, no `step`, and a message that holds the name of the workflow and that path.
- **New:** `V` stands for the one finding of a file for whose workflow there is no next version number: exactly one, with the layer `environment`, no `step`, and a message that holds the name of the workflow.
- `T0` is `2026-12-08T14:00:00.000Z`, `T1` is `2026-12-20T09:00:00.000Z` and `T2` is `2026-12-20T09:05:00.000Z`. `alice`, `bob` and `carol` are members of `team`.
- **S1**: the space has one workflow, `nightly`, at version 2, with `N2` as its accepted copy; the record has the hash of `N2`, `accepted_at` `T0`, `accepted_by` `alice`, `through` `reload`, `source_file` `P/pero/nightly.yaml` and `source_root` `P`. **S2** is S1 and a second workflow, `report`, at version 5, with `R1` as its accepted copy, accepted by `alice` at `T0` through a reload from `P/pero/report.yaml`, root `P`.
- **New: S8** is the space as an apply left it, when it was API-managed: one workflow, `nightly`, at version 2, with `N2` as its accepted copy; the record has the hash of `N2`, `accepted_at` `T0`, `accepted_by` `alice`, `through` `apply`, no `source_file` and no `source_root`. **S9** is S8 and a second workflow, `report`, at version 5, with `R1` as its accepted copy, accepted by `alice` at `T0` through an apply, with no `source_file` and the `source_root` `/home/alice/reports`. **S10** is S1 with the version 4294967295 in the place of 2.
- “Files” lists every workflow file of the space at the time of the command. A file that the start names and the list does not, and that does not lie at or below a path marked `U`, is gone.
- The action of every case is `daemon_reload` with the space `team`, called by `bob` at `T1`, unless the case names another. It succeeds.
- The expected entries are given in the order of the answer, as `accepted(file, workflow, version)`, `removed(file, workflow, version)` and `rejected(file, workflow, version; findings)`, where `–` says that the member is absent. **New:** `removed(–, nightly, 2)` is an entry without `file`. “Unchanged” for a record means every member, and that the accepted copy is the same bytes.

### The two cases that 023 left out

| # | Start and files | Expected entries | Expected state afterwards | Checks | Run by | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| 222 | The state that case 215 of 023 ends in: `nightly` at version 3 with `N3`, by `bob` at `T1`, `source_file` `Q/pero/nightly.yaml`, root `Q`. `P/pero` can be read again: `P/pero/nightly.yaml` = `N2`; `Q/pero/nightly.yaml` = `N3` | `rejected(Q/pero/nightly.yaml, nightly, 3; also(P/pero/nightly.yaml))`, `rejected(P/pero/nightly.yaml, nightly, 3; also(Q/pero/nightly.yaml))` | The record is unchanged, at version 3 with the file in `Q`. When the folder can be read again, the file in it that names the same workflow makes both rejected: the file that the record names has no priority. Its place: after case 215, in “An unreadable path at the place of a folder” | B39 step 2, and the fifth point after its steps | 222; on the stub it is row 52 of 155 | B |
| 223 | The state after the reload of case 220 of 023: `team` is in S1 and cannot be read; `team-eu` has `nightly` at version 1, by `bob` at `T1`, from `/srv/pero/spaces/team-eu/main/pero/nightly.yaml` = `N2`. Two actions: (1) the reload of case 220 itself, with the two spaces and the file met by the daemon in the opposite order; (2) after the reload of case 220, `daemon_reload` without a space by `carol` at `T2`, with nothing changed | (1) The entries of case 220, in the same order: `rejected(S, –, –; FS)` in `team`, then `accepted(/srv/pero/spaces/team-eu/main/pero/nightly.yaml, nightly, 1)` in `team-eu`. (2) `rejected(S, –, –; FS)`, and no other entry: the file of `team-eu` is accepted as it is | (1) The records of case 220. (2) No record changed: none has `carol` as `accepted_by` or `T2` as `accepted_at`. Its place: with case 221, in “The order of the files, and a second reload”, which leaves case 220 out | B39 (the order of the files), B41, B38 (each space by itself) | 222; on the stub it is row 51 with case 60 of 155 | B |

### A record that names no file

| # | Start and files | Expected entries | Expected state afterwards | Checks | Run by | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| 224 | S8. `P/pero/nightly.yaml` = `N2`: a file with the accepted bytes names the workflow | None | `nightly` has version 2, the hash of `N2`, `accepted_at` `T0`, `accepted_by` `alice` and `through` `apply`, as before; `source_file` is `P/pero/nightly.yaml` and `source_root` is `P`. The record followed the file | B39 step 3 (b), B40 | 165, 222 | B |
| 225 | S8. `P/pero/nightly.yaml` = `N3`: a file with other bytes | `accepted(P/pero/nightly.yaml, nightly, 3)` | `nightly` has version 3, the hash of `N3`, `accepted_at` `T1`, `accepted_by` `bob`, `through` `reload`, `source_file` `P/pero/nightly.yaml` and `source_root` `P`; its accepted copy is `N3` | B39 step 3 (c) | 165, 222 | B |
| 226 | S8. No file | `removed(–, nightly, 2)` | The space has no workflow. The entry has no `file`, the workflow and its last version, and no finding | B39 step 4, B40 | 165, 222 | B |
| 227 | S8. `P/pero/nightly.yaml` = `N2`, which fails layer 2 under `P`. And the same start with `P/pero/nightly.yaml` = `N3`, which fails layer 2 under `P` | In both: `rejected(P/pero/nightly.yaml, nightly, 2; F)` | The record is unchanged in both, still without a file: the workflow is kept because a file names it | B39 steps 3 (b), 3 (c) and 4 | 165, 222 | B |
| 228 | S8. `P/pero/other.yaml` = `X`. Then, from the state that this ends in, a second reload by `bob` at `T1` with no file | First: `rejected(P/pero/other.yaml, –, –; L1)`. Then: `removed(–, nightly, 2)` | After the first the record is unchanged: no file names `nightly`, but step 1 rejected a file, which may be its file. The entry has no workflow: no record names that path. After the second the space has no workflow | B39 steps 1 and 4 | 165, 222 | B |
| 229 | S8. `Q/pero` = `U`; no file | `rejected(Q/pero, –, –; FU)` | The record is unchanged: step 1 rejected a path | B39 steps 1 and 4 | 165, 222 | B |
| 230 | S8. `P/pero/report.yaml` = `R1`, which fails layer 2 under `P` | `removed(–, nightly, 2)`, `rejected(P/pero/report.yaml, report, –; F)` | The space has no workflow. The rejected file names `report`, so it is not the file of `nightly`, and step 1 rejected nothing. The entry without a file stands first | B39 steps 3 (c) and 4, B40, M4 | 165, 222 | B |
| 231 | S8. `P/pero/a.yaml` = `R1`; `Q/pero/b.yaml` = `R2`: two files name another workflow | `removed(–, nightly, 2)`, `rejected(Q/pero/b.yaml, report, –; also(P/pero/a.yaml))`, `rejected(P/pero/a.yaml, report, –; also(Q/pero/b.yaml))` | The space has no workflow: the files that step 2 rejected keep the workflow that they name, and that workflow does not exist | B39 steps 2 and 4 | 165, 222 | B |
| 232 | S9. `P/pero/a.yaml` = `E1` | `removed(–, nightly, 2)`, `removed(–, report, 5)`, `accepted(P/pero/a.yaml, report-eu, 1)` | `report-eu` has version 1 by `bob` at `T1`, from `P/pero/a.yaml` with the root `P`. `nightly` and `report` do not exist. The two entries without a file stand first, in the order of their workflows; the `source_root` of `report` kept nothing | B39 steps 3 (c) and 4, B40, M4 | 165, 222 | B |
| 233 | S8 and `report` as in S2, read from `P/pero/report.yaml`. No file | `removed(–, nightly, 2)`, `removed(P/pero/report.yaml, report, 5)` | The space has no workflow. A removal without a file stands before a removal with one | B39 step 4, B40, M4 | 165, 222 | B |
| 234 | S9. `P/pero/nightly.yaml` = `N2`; `P/pero/x.yaml` = `X` | `rejected(P/pero/x.yaml, –, –; L1)` | `nightly` has version 2 by `alice` at `T0`, `through` `apply`, `source_file` `P/pero/nightly.yaml` and `source_root` `P`: a rejected path does not keep the record from following its file. `report` is unchanged, without a file and with its `source_root`: no file names it, and step 1 rejected a file | B39 steps 1, 3 (b) and 4 | 165, 222 | B |
| 235 | S8. The space cannot be read | `rejected(S, –, –; FS)`, and no other entry | The record is unchanged | B39 (the head), B40 | 165, 222 | B |
| 236 | `team` is in S8 and has `P/pero/other.yaml` = `X`. A second folder-managed space, `team-eu`, whose parent is `team`, has one workflow, `nightly`, at version 1 with `N2`, by `alice` at `T0` through an apply, without `source_file` and `source_root`; its folder, `/srv/pero/spaces/team-eu`, holds no file. `bob` is a member of both. The action here is `daemon_reload` without a space, by `bob` at `T1` | In `team`: `rejected(P/pero/other.yaml, –, –; L1)`. Then, in `team-eu`: `removed(–, nightly, 1)` | `nightly` of `team` is unchanged. `team-eu` has no workflow: a rejected path of another space keeps nothing. The entry without a file stands after the entry of `team`, because the space comes first | B38 (each space by itself), B39 step 4, M4 | 165, 222 | B |

### A file without a next version number

| # | Start and files | Expected entries | Expected state afterwards | Checks | Run by | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| 237 | S10. `P/pero/nightly.yaml` = `N3` | `rejected(P/pero/nightly.yaml, nightly, 4294967295; V)` | The record is unchanged, and the accepted copy is still `N2`. The command succeeded | B39 step 3 (c), B40 | 222; on the stub the unit case 87 of 155 shows it | B |
| 238 | S10. `P/pero/nightly.yaml` = `N3`, which fails layer 2 under `P` | `rejected(P/pero/nightly.yaml, nightly, 4294967295; F)` | The record is unchanged. The findings are those of layer 2 alone: `V` is given only to a file that layer 2 passed | B39 step 3 (c) | 222; 165 if it freezes RL13 of 155 | B |
| 239 | S10. `P/pero/night.yaml` = `N2`: the file was renamed, its bytes are unchanged | None | `nightly` has version 4294967295 by `alice` at `T0`, as before; `source_file` is `P/pero/night.yaml`. Step 3 (b) needs no next version number | B39 step 3 (b) | 222; 165 if it freezes RL13 of 155 | B |
| 240 | S10. No file. Then, from the state that this ends in, a second reload by `bob` at `T1` with `P/pero/nightly.yaml` = `N3` | First: `removed(P/pero/nightly.yaml, nightly, 4294967295)`. Then: `rejected(P/pero/nightly.yaml, nightly, –; V)` | After the first the space has no workflow. After the second it still has none: the store counts the versions of a name on after a removal (111, RM6), so the name has no next version number. The entry has the workflow that the file names and no version. A backend that started the count again at 1 would accept the file; the state store of 111 does not | B39 steps 3 (c) and 4, B40 | 222; on the stub the unit case 87 of 155 shows the second reload | B |

### The order of the files, and a second reload

| # | Start and files | Expected entries | Expected state afterwards | Checks | Run by | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| 241 | Each of the cases 222 and 224 to 240, with its start, its files and its unreadable paths; for the cases 228 and 240 each of their two reloads, and for case 227 each of its two files. Two more actions, as in case 202 of 016: (1) the reload of the case with the same files and paths met by the daemon in the opposite order, and in case 236 the two spaces too; (2) after the reload of the case, the same `daemon_reload` by `carol` at `T2`, with no file, no unreadable path and nothing of the environment changed | (1) The entries of the case, in the same order. (2) Exactly the `rejected` entries of the first answer, in their order and with the same members, and no other entry: nothing is `accepted` or `removed` a second time, and no entry without a file appears twice | (1) The records of the case. (2) No record changed in the second reload: none has `carol` as `accepted_by` or `T2` as `accepted_at`. (3) The first answer has no `rejected` entry in the cases 224, 225, 226, 232, 233 and 239 and in the second reload of case 228 and the first of case 240. After each of these the folder and the workflows agree one to one: the space has as many workflows as files, every file is the accepted copy of the workflow that it names, and the record of that workflow has the path of the file as `source_file` and its root as `source_root`; so no record without a file is left | B39 (the order of the files), B41 | 165 for the cases 224 to 236, 222 for all | B |

Which cases tell the rule of step 4 from its two alternatives (specification, D7), measured with the model: under “remove whenever no file names the workflow” the cases 228, 229, 234 and 236 fail; under “keep only while an unreadable path exists” the cases 228, 234 and 236 fail. So 165 and 222 must not drop them.

## Coverage

| Statement | Cases |
| --- | --- |
| I1 | 1, 42 |
| I2 | 1, 5 |
| I3 | 1, 22 |
| W1 | 2, 4, 12, 21 |
| W2 | 3, 12; the frozen cases 138 and 173 of 016, through 37 |
| W3 | 5 |
| R1 | 4, 21 |
| R2 | 5 |
| R3 | 6 |
| R4 | 7 |
| R5 | 8 |
| O1 | 9, 12, 20 |
| O2 | 9, 11, 12, 20 |
| O3 | 9, 20 |
| O4 | 10, 11, 20 |
| S1 | 16; the frozen case 158 of 016, through 37 |
| S2 | 17 |
| S3 | 18 |
| S4 | 30 |
| E1 | 12 |
| E2 | 13 |
| E3 | 14 |
| E4 | 15 |
| N1 | 31; for a backend 224, 227, 234 |
| N2 | 31; for a backend 225, 227 |
| N3 | 31; for a backend 226, 228, 229, 234 |
| N4 | 31; for a backend 230, 231, 236 |
| N5 | 31, 33; for a backend 226, 232, 233 |
| N6 | 31; for a backend 230, 232, 233, 236 |
| N7 | 33; for a backend 228 to 236 |
| N8 | 31; for a backend 241 |
| N9 | 31; for a backend 235 |
| V1 | 31; for a backend 237, 240 |
| V2 | 31; for a backend 238 |
| V3 | 31; for a backend 237, 240, 241 |
| V4 | 31; for a backend 239 |
| P1 to P4 | 32; they change no case: 134 and the stub of 155 already write every path so |
| T1 | 26, 27, 28, 43 |
| T2 | 22, 23, 40, 42 |
| T3 | 29 |
| X1 | 44 |
| X2 | 19, 35, 41 |
| X3 | 25, 37, 39 |
| X4 | 24, 38, 40 |
| The two cases of point 4 | 222 and 223, for a backend |
| B38 to B41 as this task words them | No test of this task: rules for the reload. The cases 174 to 204 of 016, 205 to 221 of 023 and 222 to 241 here, of kind B, fix them. 222 owes each as a test of the daemon; 155 holds those of 016 and 023 and the cases 222 and 223 as tests of its stub, and the task proposed as 165 owes the cases 224 to 236 |

Counts: 64 cases. Kind A: 18 (the cases 1 to 18). Kind U: 3 (the cases 19 to 21). Kind R: 13 (the cases 22 to 34). Kind C: 10 (the cases 35 to 44). Kind B: 20 (the cases 222 to 241).
