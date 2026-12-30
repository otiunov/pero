# 156-api-stub-apply: test cases

Design iteration 2; `notes.md`, “Design 2”, lists the cases that changed after design review 1. No case was added or removed. The statement numbers refer to `spec.md`, section 6, and UT1 to UT4 to its section 8; “5.4” and “5.5” are sections of it. “154, W5” is a statement of 154; “016, `Ex21`” is an example of the specification of 016.

Kinds:

- **A**: acceptance test, written in `tests/acceptance/tests/api_stub_apply/` from the specification, before development. The folder is one new test target, `api_stub_apply`, with a `main.rs` that lists its modules and with helpers and values of its own; Cargo finds it by its folder, and no manifest changes. Cases 1 to 36 call the stub in the test process. Cases 37 and 38 serve it on a socket through `Served`.
- **U**: unit test next to the code, written by the developer, in `crates/pero-api/src/tests/`.
- **C**: a command that the integration tester or the code reviewer runs in the task worktree; it changes no tracked file.
- **R**: read by the code reviewer in the local diff between main and the task branch.
- **I**: what the integration tester runs in the task worktree.

Counts: 38 A, 14 U, 5 C, 4 R, 1 I.

## What an acceptance case may check

`spec.md`, F1 to F4, in short. A case of kind A checks statements tagged *frozen* and nothing that only the model of the stub gives. It may rest on a statement tagged *default*, which `spec.md`, 5.6 keeps for the seeds of these cases.

- A message of a finding of the layers `environment` and `probe`, a message of a `conflict`, and the message of a delete that is answered `not_found` are checked with `form` (below) and never compared with a text.
- Two answers of the stub are compared with each other, as bytes or as values, only where a rule says that they are equal: two reports of the same text against the same state of the space (016, B26: cases 7 and 10), the error of an apply and `refusal()` of the report that the check gave for the same space, text and source root (016, B29: cases 9, 21 and 22), a stub and the stub made from its snapshot (154, V4: case 36), and an answer of a command of 154 before and after a command that changes nothing it reads (case 28). So no case says that two `conflict` answers, or two `not_found` answers of a delete, have the same bytes: each is checked for its code and for what its message names. An answer that a contract fixes whole (a report of layer 1, `refusal()` of a report, an answer of an apply or of a delete that succeeds, an error of `decode_request`) is compared with the value that the contract gives, each time.
- A finding of the layer `file` is compared with what `pero_workflow::check_bytes` returns in the test for the same bytes, never with a text.
- A `workdir` is checked for being present or absent and for how it starts, as each case says; never for its whole text.
- No case counts the findings of layer 2 for one name or for one command of a workflow (a step, a hook, a notification command), and none looks at the order of the findings of one such command. What is checked is which keys have findings and the order of the keys (CK4, 1 and 2). The findings of layer 3 are counted: CK7 gives one for a step.
- No case looks at the version of a workflow that returns after a delete or at a paused state after a delete. `APPS_ROOT` and `Seed::removed` are `pub(crate)` and cannot be named in this target.
- After a command that changed the state, a case reads the state through `accepted_workflow`, `workflow_yaml` and `paused_state` of the snapshot and through the commands of 154. After an error, after a `workflow_check` and after an apply that changed nothing, it compares the whole snapshot.

Cases 39 to 52, of kind U, hold what these rules leave out.

## Safety and waiting

- No test of this target starts a process: `pero` is never started, no probe is run, and no test sends a signal.
- No test uses the network. The only socket is the Unix socket of a `Sandbox`, in its temporary folder, in cases 37 and 38.
- No test sleeps and none measures time. Time is a `ManualClock` that the test owns. Cases 1 to 36 wait for nothing: `call` polls the future of a call once and fails when it is pending (GE4), so none of them has a runtime and none can hang. Cases 37 and 38 wait only inside `Served::start`, `Served::stop` and `http_request`, which have the watchdog of the harness.
- No test depends on the user that runs it. Cases 1 to 36 name their callers by user ids of the seed. Cases 37 and 38 seed the user id of the test itself, whatever it is, the user id 0 included.
- The code of a test and the code of the stub write and read no file, and neither looks for a folder: the paths in a request (`/home/bob/portal`) are texts. A `Sandbox` is made in cases 37 and 38 only for its temporary folder and the path of its socket.
- One read leaves the process all the same, and it is the library’s: cases 5 and 21 check and apply `NOZONE`, whose `schedule.timezone` is `Mars/Olympus`, so `check_bytes` looks that name up in the time zone database of the machine, inside the stub and once more in the test for `L1(NOZONE)` (`spec.md`, GE6; 102, G2 and Z6). It reads the files of the system’s database, or finds none; it writes nothing.
- No case depends on what that database holds, and no hash does. The reasons:
  - no text that a case expects to pass layer 1 names a zone: `NIGHTLY`, `YM2`, `YM2B`, `YM3B`, `LISTS`, `FAULTS` and the three templates have no `timezone`, so layer 1 reads nothing for them;
  - `NOZONE` is never compared with a text. The stub and the test call `check_bytes` in one process, so both see the same database and give the same finding: one finding on a machine with a database (the zone is unknown) and one on a machine without (there is no database). The case asserts that there is a finding, and its equality with the answer;
  - `NEVER` is a fault of the expression, which looks no zone up;
  - a seed is read with `parse`, which looks no zone up, so `YML` of `BASE`, which names `Europe/Warsaw`, is accepted on every machine; no case checks or applies `YML`;
  - a hash is SHA-256 over the bytes of a text.
- Every name of a secret is made up, and no test has a value of a secret.

## Conventions

Those of 154, `test-cases.md`, written again in the helpers of this target:

- `T(n)` is `t0()` of the harness, `2026-12-25T03:00:00.000Z`, plus `n` seconds. `T(100)` is `2026-12-25T03:01:40.000Z`.
- A name such as `sandbox` stands for the value of its base type. `start(seed)` makes `clock = ManualClock::new(T(0))` and `stub = Stub::new(seed, Arc::new(clock.clone()))`, which must be `Ok`. `at(n)` is `clock.set(T(n))`.
- `call(uid, name, body)` is `Commands::new(stub.clone()).dispatch(route("POST", &command_path(name)).unwrap(), &Caller::Local { uid }, body)`, polled once: a status and a body.
- “→ 200 `J`” means: the status is 200, and the body, read as JSON, equals the value of the text `J`. “Exactly” means that the bytes are equal.
- `err(code, message)` is `encode_error(&ApiError::new(code, message))`. `no_user(uid)` is `err(Unauthenticated, "no user has the user id <uid>")`. `no_space(s)` is `err(NotFound, "no space <s> is visible to the caller")`. `low(command, s, level)` is `err(Forbidden, "<command> needs the level member in the space <s>, and the caller has the level <level>")`. `no_workflow(w, s)` is `err(NotFound, "the workflow <w> has no accepted version in the space <s>")`.
- The users, by user id: 1001 `alice`, 1002 `bob`, 1003 `carol`, 1004 `dave`, 1005 `erin`, 1006 `frank`. 1999 and 0 are user ids that no seed has. A case names a caller by its name.

New in this task:

- `check(uid, space, yaml)` is `call(uid, "workflow_check", body)` with the body `{"space":…,"yaml":…}`; `check(uid, space, yaml, root)` adds the member `source_root`. `apply(uid, space, yaml)` is the same for `workflow_apply`, with `root=` and `base=` for the members `source_root` and `base_version` where a case gives them. `delete(uid, space, workflow)` is `call(uid, "workflow_delete", {"space":…,"workflow":…})`. `show(uid, space, workflow)`, `pause(…)` and `resume(…)` are the same for `workflow_show`, `workflow_pause` and `workflow_resume`; `list(uid)` is `call(uid, "workflow_list", "{}")` and `list(uid, space)` names the space. A body is written with `serde_json`, so that the text of a file is escaped.
- “→ report `R`” means: the status is 200 and `decode_response::<WorkflowCheckRequest>(status, &body)` is `Ok(R)`, a `CheckReport`.
- `L1(yaml)` is `CheckReport { layers: vec![CheckLayer::File], findings: pero_workflow::check_bytes(yaml.as_bytes()).findings(), commands: Vec::new() }`. A case that uses it also asserts that its `findings` are not empty.
- `refusal(R)` is `encode_error(&R.refusal().unwrap())`: the status 422 and a body.
- `keys(R)` is the list of the texts of `step` of the entries of `R.commands`. `steps(R)` is the list of `step` of the findings of `R`, each a text or none, with every run of equal neighbours written once: `[none, fetch, fetch, on_failure.0]` is `[none, fetch, on_failure.0]`.
- `form(m)` holds for a message `m` when `m` is not empty, its first character is not an upper-case letter, it does not end with `.` and it holds no line break. `form(m, v)` holds when `form(m)` holds and `m` contains the text `v` (F3).
- “→ conflict naming `v1`, `v2`” means: the status is 409, the body reads as an `ErrorBody` whose `error.code` is `conflict`, and `form(error.message, v)` holds for each of the values. “→ not found naming `v`” is the same with the status 404 and the code `not_found`; it is used for a delete, whose message is *shown* beyond the workflow that it names (DL2; 013, 5.3: a message names the offending value). `no_workflow(w, s)` is used for `workflow_show`, `workflow_pause` and `workflow_resume`, whose message 154, W5 fixes.
- `H(text)` is `ContentHash::of(text.as_bytes())`.
- `rec(space, name, version, text, at, by, root)` is the record of AP5: `AcceptedWorkflow` with the format 1, that space and name, that version, the hash `H(text)`, `accepted_at` equal to `at`, `accepted_by` the user `by`, `through` equal to `apply`, the `source_root` `root`, or none where the case writes `none`, and no `source_file`. `ver(record)` is `AcceptedVersion::new(&record)`, written as JSON.
- **Unchanged** means `stub.snapshot() == seed`, with the seed that the stub was started from. **As before** means that the snapshot equals the one that the case took before the call.
- **The rest is as seeded** means: for every workflow that the seed of the case has, other than the one of the command, `accepted_workflow`, `workflow_yaml` and `paused_state` of the snapshot equal those of the seed. The workflows of `BASE` are `portal-export` in `team`, `adhoc-report` in `sandbox` and `prune` in `system`; `TWO` has two more.

## Seeds

Every seed is built through the functions of the seed, never as a literal.

`BASE` and `INHERIT` are the seeds of those names of 154, `test-cases.md`, section “Seeds”, call for call. The levels in `BASE`:

| | `team` (folder) | `sandbox` (API, child of `team`) | `archive` (folder) | `system` (API) |
| --- | --- | --- | --- | --- |
| `alice` | member | none | none | none |
| `bob` | reader | member | member | none |
| `carol` | administrator | administrator | administrator | administrator |
| `dave` | none | none | none | none |
| `erin` | none | reader | none | none |

What the spaces of `BASE` give a step, which is what `space_vars`, `secret_names` and `daemon_status` answer:

| Space | Variables | Secrets | Pools |
| --- | --- | --- | --- |
| `team` | `PORTAL_API_URL`, `BUCKET` | `PORTAL_TOKEN`, `S3_KEY` | `browsers`, `db` |
| `sandbox` | `PORTAL_API_URL`, `BUCKET`, `NOTE` | `PORTAL_TOKEN`, `S3_KEY`, `REPORT_KEY` | `browsers`, `db` |
| `archive` | none | none | none |
| `system` | none | none | none |

`TWO` is `BASE.workflow(AF, FAULTS).workflow(AX, YM2)`: a second workflow in `sandbox`, and a workflow in `system` with the name of the one of `sandbox`.

## Values

`YML`, `YM2`, `YM3`, `AW`, `AA`, `AS` and `PP` are the texts of those names of 154, `test-cases.md`, section “Values”, byte for byte: three workflow files, the records of `portal-export` in `team` (version 7), of `adhoc-report` in `sandbox` (version 3, `through` `apply`, `source_root` `/home/bob/reports`) and of `prune` in `system` (version 1, `through` `built_in`), and the paused state of `portal-export`.

Every text below was put through `pero_workflow::check_bytes` by the prototype of this design (`notes.md`); the hashes are what it printed. Each is given as the JSON string that holds it.

`NIGHTLY`, 471 bytes, `sha256:10a48b72631efa620dc04b3f15cba9063e2334639f202c5f4d35997ac0aa0fc9`. It passes layer 1. In `sandbox`, with a source root, it passes layer 2:

```json
"format: 1\nname: nightly-load\ndescription: Loads the nightly export\nvars: [PORTAL_API_URL, BUCKET]\ndefaults:\n  timeout: 10m\nsteps:\n  - id: fetch\n    workdir: tasks/portal\n    run: uv run fetch.py\n    secrets: [PORTAL_TOKEN]\n    pool: browsers\n    probe: uv run fetch.py --check\n  - id: load\n    needs: [fetch]\n    workdir: ./loader\n    run: uv run load.py\n    secrets: [REPORT_KEY]\n    pool: db\n    probe: uv run load.py --check\non_failure:\n  - run: ./quarantine_files.sh\n"
```

`YM2B`, 126 bytes, `sha256:10eaf678df0da8b445d9f3f07fb2994e6fe1324835d372a93036fc873cf23183`: `adhoc-report` again, with other bytes. It passes both layers in every space:

```json
"format: 1\nname: adhoc-report\ndescription: Second draft\nsteps:\n  - id: report\n    run: uv run report.py --wide\n    timeout: 5m\n"
```

`YM3B`, 149 bytes, `sha256:339499938842c2817d1de98da3147f24925fa28f1a82b9aba5d0056a4e6b6f59`: `prune` again, with other bytes:

```json
"format: 1\nname: prune\ndescription: Deletes old runs and logs\nschedule:\n  cron: \"45 2 * * *\"\nsteps:\n  - id: prune\n    run: pero prune\n    timeout: 2h\n"
```

`LISTS`, 323 bytes: two steps that are not in the order of their ids, and a command in each of the five lists, two in one of them:

```json
"format: 1\nname: lists\ndefaults:\n  timeout: 5m\nsteps:\n  - id: zeta\n    run: echo zeta\n  - id: alpha\n    run: echo alpha\non_success:\n  - run: echo done\non_failure:\n  - run: echo failed\n  - run: echo again\nalways:\n  - run: echo end\nnotify:\n  failed:\n    - run: echo notify failed\n  recovered:\n    - run: echo notify recovered\n"
```

`FAULTS`, 322 bytes, `sha256:22f31433ae891e173de1b1d5420acceecce4e768a1f0c84a9c0b2e246cd4deee`. It passes layer 1. In `sandbox` the variable `REGION`, the secrets `GHOST_KEY` and `OTHER_KEY` and the pool `gpu` do not exist; the step `clean` names only what exists:

```json
"format: 1\nname: env-faults\nvars: [BUCKET, REGION]\ndefaults:\n  timeout: 5m\nsteps:\n  - id: clean\n    run: echo clean\n    secrets: [REPORT_KEY]\n    pool: db\n  - id: fetch\n    workdir: ./fetcher\n    run: echo fetch\n    secrets: [PORTAL_TOKEN, GHOST_KEY]\n    pool: gpu\non_failure:\n  - run: echo failed\n    secrets: [OTHER_KEY]\n"
```

`UNREAD`, 92 bytes: a field that format 1 does not have, so the text does not read:

```json
"format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py\n    timout: 5m\n"
```

`INVALID`, 137 bytes: it reads, and validation finds three faults, each about a step:

```json
"format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    needs: [ghost]\n    run: uv run report.py\n  - id: send\n    run: \"\"\n    timeout: 5m\n"
```

`NEVER`, 124 bytes, `sha256:33922136055d15a337100d8ee38c9b271083e0885dbbd696a717ffe7f4536d4d`: a schedule that never fires, which is a fault since 102:

```json
"format: 1\nname: adhoc-report\nschedule:\n  cron: \"0 0 30 2 *\"\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n"
```

`NOZONE`, 148 bytes: a zone that no system has, which is a fault since 102, with or without a time zone database:

```json
"format: 1\nname: adhoc-report\nschedule:\n  cron: \"0 3 * * *\"\n  timezone: Mars/Olympus\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n"
```

`BIG` is `YM2`, then the character `#`, then the letter `a` as often as it takes to make `pero_workflow::MAX_WORKFLOW_BYTES + 1` bytes: one comment too long for a workflow file, in a request that is well below `MAX_REQUEST_BYTES`.

`N_VAR(v)`, `N_SECRET(s)` and `N_POOL(p)` are three texts with one name each, for case 11. All pass layer 1:

```json
"format: 1\nname: names\nvars: [<v>]\nsteps:\n  - id: only\n    run: echo\n    timeout: 1m\n"
"format: 1\nname: names\nsteps:\n  - id: only\n    run: echo\n    timeout: 1m\n    secrets: [<s>]\n"
"format: 1\nname: names\nsteps:\n  - id: only\n    run: echo\n    timeout: 1m\n    pool: <p>\n"
```

`AF`, the record of `env-faults` in `sandbox`; its file is `FAULTS`:

```json
{"format":1,"space":"sandbox","workflow":"env-faults","version":2,"hash":"sha256:22f31433ae891e173de1b1d5420acceecce4e768a1f0c84a9c0b2e246cd4deee","accepted_at":"2026-12-10T08:00:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply"}
```

`AX`, the record of `adhoc-report` in `system`; its file is `YM2`:

```json
{"format":1,"space":"system","workflow":"adhoc-report","version":57,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-11T09:00:00.000Z","accepted_by":{"kind":"user","name":"carol"},"through":"apply","source_root":"/home/carol/reports"}
```

`PA`, a paused state of `adhoc-report` in `sandbox`: a resume, in a space whose schedules are off:

```json
{"format":1,"space":"sandbox","workflow":"adhoc-report","paused":false,"changed_at":"2026-12-10T09:45:00.000Z","changed_by":{"kind":"user","name":"carol"}}
```

`PG`, a paused state of a workflow of `sandbox` that has no record:

```json
{"format":1,"space":"sandbox","workflow":"ghost","paused":true,"changed_at":"2026-12-02T08:00:00.000Z","changed_by":{"kind":"user","name":"bob"}}
```

`CREATED`, the answer of case 16:

```json
{"space":"sandbox","workflow":"nightly-load","outcome":"created","accepted":{"version":1,"hash":"sha256:10a48b72631efa620dc04b3f15cba9063e2334639f202c5f4d35997ac0aa0fc9","accepted_at":"2026-12-25T03:01:40.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/portal"}}
```

`REPLACED`, the answer of case 17, as the prototype wrote it with `WorkflowApplyResponse::new`:

```json
{"space":"sandbox","workflow":"adhoc-report","outcome":"replaced","accepted":{"version":4,"hash":"sha256:10eaf678df0da8b445d9f3f07fb2994e6fe1324835d372a93036fc873cf23183","accepted_at":"2026-12-25T03:01:40.000Z","accepted_by":{"kind":"user","name":"carol"},"through":"apply"},"previous":{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"}}
```

`SAME`, the answer of case 18 (016, `Ex20`, the third value):

```json
{"space":"sandbox","workflow":"adhoc-report","outcome":"unchanged","accepted":{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports-2"},"previous":{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"}}
```

`DELETED`, the answer of case 28 (016, `Ex21`):

```json
{"space":"sandbox","workflow":"adhoc-report","deleted":{"version":3,"hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply","source_root":"/home/bob/reports"}}
```

`ROOT` is the text `/home/bob/portal`.

## Callers, the order of the checks, and requests that do not read

**1 (A; GE2, GE3).** `start(BASE)`. For each of the three commands, with `S` as the space of its request: `workflow_check` and `workflow_apply` with `{"space":S,"yaml":YM2}`, `workflow_delete` with `{"space":S,"workflow":"adhoc-report"}`.

- The user ids 1999 and 0, with `sandbox` → `no_user(uid)`.
- `dave` with `sandbox`; `alice` with `sandbox`, who is a member of its parent; `alice` with `system`; `dave` with `team`; `carol` with `nowhere`, a space that the seed does not have → `no_space(S)`.
- `erin` with `sandbox` → `low(name, "sandbox", "reader")`. `bob` with `team` → `low(name, "team", "reader")`: `team` is folder-managed, and the level is looked at before AP1 and DL1.

Unchanged.

**2 (A; GE2, GE3).** `start(BASE)`. For each body below, as `bob` and as the user id 1999: the answer is `encode_error(&decode_request::<C>(body).unwrap_err())` with the request type `C` of the command; the case asserts that this error has the code `bad_request`, so the status is 400.

- `workflow_check`: `[]`; no body; `{"space":"sandbox"}`; `{"space":"sandbox","yaml":7}`; `{"space":"sandbox","yaml":"x","base_version":1}`; `{"space":"sandbox","yaml":"x","probes":false}`; `{"space":"sandbox","yaml":"x","source_root":"reports"}`; `{"space":"sandbox","yaml":"x","source_root":""}`.
- `workflow_apply`: `[]`; no body; `{"space":"sandbox"}`; `{"space":"sandbox","yaml":"x","workflow":"adhoc-report"}`; `{"space":"sandbox","yaml":"x","draft":true}`; `{"space":"sandbox","yaml":"x","source_root":"./reports"}`; `{"space":"sandbox","yaml":"x","base_version":-1}`; `{"space":"sandbox","yaml":"x","base_version":4294967296}`.
- `workflow_delete`: `[]`; no body; `{"space":"sandbox"}`; `{"space":"sandbox","workflow":"Adhoc Report"}`; `{"space":"sandbox","workflow":"adhoc-report","base_version":3}`.

And for each of the three commands, as `bob` and as the user id 1999, a body of `MAX_REQUEST_BYTES + 1` letters `a`: the answer is that same expression, and the case asserts that the error has the code `too_large`, so the status is 413 (`spec.md`, 5.5, the first row).

Unchanged.

## `workflow_check`

**3 (A; CK1, CK9, CK10).** `start(BASE)`. For each text of `UNREAD`, the empty text, the text `x` and `BIG`: `check(bob, sandbox, text)` → report equal to `L1(text)`. So `layers` is `["file"]`, `commands` is empty, and every finding has the layer `file`. `check(bob, sandbox, text, ROOT)` → report equal to `L1(text)` too: the source root plays no part. Unchanged.

**4 (A; CK1).** `start(BASE)`. `check(bob, sandbox, INVALID)` → report equal to `L1(INVALID)`. Unchanged.

**5 (A; CK1; 102, section 10, the note for 156).** `start(BASE)`. `check(bob, sandbox, NEVER)` → report equal to `L1(NEVER)`, and `check(bob, sandbox, NOZONE)` → report equal to `L1(NOZONE)`. Unchanged. `NOZONE` is the one text of these cases for which layer 1 looks at the time zone database of the machine (GE6); the stub and `L1` look in the same process, so the case holds with and without a database (“Safety and waiting”).

**6 (A; CK2, CK3, CK7, CK9).** `start(BASE)`. `check(bob, sandbox, NIGHTLY, ROOT)` → report `R`: `layers` is `["file","environment","probe"]`; `findings` is empty; `keys(R)` is `[fetch, load, on_failure.0]`; every entry has a `workdir` that starts with `/`; the `workdir` of `load` starts with `/home/bob/portal/`. The same with the source root `/home/bob/portal///`: no finding, and the `workdir` of `load` starts with `/home/bob/portal/`. Then `show(bob, sandbox, nightly-load)` → `no_workflow("nightly-load", "sandbox")`: the check accepted nothing. Unchanged.

**7 (A; CK7, CK8, CK10).** `start(BASE)`. `check(bob, sandbox, YM2)` → report `R`: three layers, no finding, `keys(R)` is `[report]`, with a `workdir`. `check(carol, sandbox, YM2)` has the same bytes: the same text against the same state of the space gives the same report (016, B26), whoever asks. `check(carol, system, YM2)`, a space that has no workflow `adhoc-report`, → 200 with three layers and no finding. Unchanged.

**8 (A; CK2).** `start(BASE)`. `check(bob, sandbox, LISTS)` → report `R`: no finding, and `keys(R)` is `[zeta, alpha, on_success.0, on_failure.0, on_failure.1, always.0, notify_failed.0, notify_recovered.0]`; every entry has a `workdir`. Unchanged.

**9 (A; CK3, CK4, CK6, AP2).** `start(BASE)`. `check(bob, sandbox, NIGHTLY)`, without a source root, → report `R`: `layers` is `["file","environment"]`; `keys(R)` is `[fetch, load, on_failure.0]`, and `load` is the one entry without a `workdir`; there is at least one finding; every finding has the layer `environment` and the step `load`; and `form(message, "./loader")` holds for one of them. Unchanged. `apply(bob, sandbox, NIGHTLY)` → `refusal(R)`. Unchanged.

**10 (A; CK4, CK6, CK8).** `start(BASE)`. `check(bob, sandbox, FAULTS, ROOT)` → report `R`: `layers` is `["file","environment"]`; `keys(R)` is `[clean, fetch, on_failure.0]`, each with a `workdir`; every finding has the layer `environment`; `steps(R)` is `[none, fetch, on_failure.0]`, so no finding is about `clean`; `form(m, "REGION")` holds for a finding without a step, `form(m, "GHOST_KEY")` for one of `fetch`, `form(m, "gpu")` for one of `fetch`, and `form(m, "OTHER_KEY")` for one of `on_failure.0`. The same request again has the same bytes. `check(bob, sandbox, FAULTS)`, without a source root: `fetch` is the one entry without a `workdir`, and `steps` is the same list. Unchanged.

**11 (A; CK4; 016, B37, B42 and B43).** For each seed of `BASE` and `INHERIT`, started, and as `carol`: read `daemon_status`, and for every space `S` of the seed `secret_names` and `space_vars`. Then, for every space `S`:

- for each `v` of `PORTAL_API_URL`, `BUCKET`, `NOTE`, `REGION` and `GHOST`: the report of `check(carol, S, N_VAR(v))` has no finding exactly when `v` is a key of `vars` in the answer of `space_vars` for `S`. Otherwise every finding has the layer `environment` and no step, and `form(m, v)` holds for one;
- for each `s` of `PORTAL_TOKEN`, `S3_KEY`, `REPORT_KEY`, `DB_PASSWORD`, `DEV_TOKEN` and `GHOST_KEY`: the same with `N_SECRET(s)` and `secrets` of `secret_names`; a finding has the step `only`;
- for each `p` of `browsers`, `db`, `gpu` and `ghost`: the same with `N_POOL(p)` and the keys of `pools` of `S` in `daemon_status`; a finding has the step `only`.

A report without a finding has three layers, and one with a finding has `["file","environment"]`. So that the case cannot pass on empty answers, it also asserts these results by name. In `BASE`: `NOTE` is accepted in `sandbox` and refused in `team`; `PORTAL_API_URL` is accepted in `sandbox` and refused in `archive`; `REPORT_KEY` is accepted in `sandbox` and refused in `team`; `PORTAL_TOKEN` is accepted in `sandbox`; `db` is accepted in `sandbox` and refused in `archive`. In `INHERIT`: `gpu` is accepted in `other` and in `dev`; `browsers` is accepted in `lab` and refused in `other`; `DEV_TOKEN` is accepted in `dev` and refused in `lab`; `DB_PASSWORD` is accepted in `lab` and refused in `other`; `REGION` is accepted in `other`. Unchanged.

**12 (A; CK9, CK10).** `start(BASE)`, the two folder-managed spaces. `check(alice, team, YM2)` → 200, three layers, no finding. `check(alice, team, UNREAD)` → report equal to `L1(UNREAD)`. `check(bob, archive, NIGHTLY, ROOT)` → report `R` with `layers` equal to `["file","environment"]` and `steps(R)` equal to `[none, fetch, load]`. Unchanged.

**13 (A; CK7, SE1, SE4, AP2).** `start(BASE.probe_exit(sandbox, nightly-load, fetch, 3))`, which is `Ok` although `BASE` has no record of `nightly-load`, and so no file of it with that step (SE4). `check(bob, sandbox, NIGHTLY, ROOT)` → report `R`: three layers; exactly one finding, with the layer `probe`, the step `fetch` and `form(message)`; `keys(R)` is `[fetch, load, on_failure.0]`, each with a `workdir`. Unchanged. Then `apply(bob, sandbox, NIGHTLY, root=ROOT)` → 200 with the outcome `created`.

**14 (A; CK7, CK4, SE1).** `start(BASE.probe_exit(sandbox, nightly-load, fetch, 3).probe_exit(sandbox, nightly-load, load, 1))`: `check(bob, sandbox, NIGHTLY, ROOT)` → three layers and two findings, both of the layer `probe`, with the steps `fetch` and `load` in this order. `start(BASE.probe_exit(sandbox, nightly-load, fetch, 3).probe_exit(sandbox, nightly-load, fetch, 0))`: the same check → three layers and no finding. Unchanged in both. As values: `BASE.probe_exit(sandbox, nightly-load, fetch, 3).probe_exit(sandbox, nightly-load, fetch, 0)` equals `BASE.probe_exit(sandbox, nightly-load, fetch, 0)`, and that seed differs from `BASE` and from `BASE.probe_exit(sandbox, nightly-load, fetch, 3)`.

**15 (A; CK1, CK6).** `start(BASE.probe_exit(sandbox, nightly-load, fetch, 3))`. `check(bob, sandbox, NIGHTLY)`, without a source root, → `layers` is `["file","environment"]`, and no finding has the layer `probe`. `check(bob, sandbox, UNREAD)` → report equal to `L1(UNREAD)`. Unchanged.

## `workflow_apply`

**16 (A; AP3, AP5, AP7, AP9, AP10, GE4).** `start(BASE)`, `at(100)`. `show(bob, sandbox, nightly-load)` → `no_workflow("nightly-load", "sandbox")`. `apply(bob, sandbox, NIGHTLY, root=ROOT)` → 200 `CREATED`. The state: `accepted_workflow(sandbox, nightly-load)` is `rec(sandbox, nightly-load, 1, NIGHTLY, T(100), bob, ROOT)`; `workflow_yaml` is `NIGHTLY`; `paused_state` is none; the rest is as seeded. Then `show(bob, sandbox, nightly-load)` → 200 with `yaml` equal to `NIGHTLY`, `summary.accepted` equal to `accepted` of `CREATED`, `summary.workflow` equal to `nightly-load`, `summary.schedule` equal to `{"paused":true,"active":false}`, and `definition` equal to the JSON of `pero_workflow::parse(NIGHTLY)`. `list(bob, sandbox)` → 200 with two summaries, `adhoc-report` and then `nightly-load`. `pause(bob, sandbox, nightly-load)` → 200, and then `resume(bob, sandbox, nightly-load)` → 200 with `schedule.paused` false.

**17 (A; AP5, AP7).** `start(BASE)`, `at(100)`. `apply(carol, sandbox, YM2B)` → 200 `REPLACED`. The state: `accepted_workflow(sandbox, adhoc-report)` is `rec(sandbox, adhoc-report, 4, YM2B, T(100), carol, none)`; `workflow_yaml` is `YM2B`; the rest is as seeded.

**18 (A; AP6, AP7).** `start(BASE)`, `at(100)`. `apply(carol, sandbox, YM2, root="/home/bob/reports-2")` → 200 `SAME`. The state: `accepted_workflow(sandbox, adhoc-report)` is `AA` with the `source_root` `/home/bob/reports-2`; `workflow_yaml` is `YM2`; the rest is as seeded.

**19 (A; AP6, AP7).** `start(BASE)`, `at(100)`. `apply(bob, sandbox, YM2, root="/home/bob/reports")` → 200 with the outcome `unchanged` and `accepted` equal to `previous`, both `ver(AA)`. Unchanged. `apply(bob, sandbox, YM2)`, without a source root, → 200 with the outcome `unchanged`, `previous` equal to `ver(AA)`, and `accepted` equal to `ver(AA)` without the member `source_root`; `accepted_workflow(sandbox, adhoc-report)` is `AA` without a `source_root`. The same request again → `accepted` equal to `previous`, and the snapshot is as before.

**20 (A; AP1, GE3).** `start(BASE)`. Each of these → conflict naming `team`: `apply(alice, team, YM2)`; `apply(alice, team, UNREAD)`, a text with faults; `apply(alice, team, YM2, base=99)`; and `apply(carol, team, NIGHTLY, root=ROOT)`, a workflow that the space does not have. `apply(bob, archive, YM2)` → conflict naming `archive`. No answer is compared with another. Unchanged.

**21 (A; AP2, GE3).** `start(BASE)`. For each text of `UNREAD`, `INVALID`, `NEVER`, `NOZONE`, the empty text and `BIG`: `apply(bob, sandbox, text)` → `refusal(L1(text))`, which is also `refusal(R)` for the report `R` of `check(bob, sandbox, text)`. `apply(bob, sandbox, text, base=3)` → `refusal(L1(text))`, and `apply(bob, sandbox, text, base=99)` → `refusal(L1(text))`: a file with faults is `invalid` whatever `base_version` is (016, B30). Unchanged.

**22 (A; AP2, GE3).** `start(BASE)`. `apply(bob, sandbox, FAULTS, root=ROOT)` → `refusal(R)` for the report `R` of `check(bob, sandbox, FAULTS, ROOT)`, which the case takes first; the same request with `base=1` → `refusal(R)` (016, B29: the check with the same three members gives every finding; B30: whatever `base_version` is). Unchanged. `start(TWO)`: `apply(bob, sandbox, FAULTS)`, whose bytes are the accepted ones of `env-faults`, → `refusal(R)` for the report `R` of `check(bob, sandbox, FAULTS)`. Unchanged.

**23 (A; AP4, GE3).** `start(TWO)`. `apply(carol, system, YM2B, base=41)` → conflict naming `adhoc-report`, `41` and `57`. `apply(carol, system, YM2B, base=0)` → conflict naming `adhoc-report` and `57`. `apply(carol, system, YM2, base=41)`, the accepted bytes, → conflict naming `41` and `57`. For `n` of 0, 1 and 41: `apply(bob, sandbox, NIGHTLY, root=ROOT, base=n)` → conflict naming `nightly-load`, and for 41 also `41`. Unchanged.

**24 (A; AP4, AP5, AP6, GE4; 016, the note for 153).** `start(BASE)`. `v` is `summary.accepted.version` of `show(bob, sandbox, adhoc-report)`, which is 3. `at(100)`: `apply(bob, sandbox, YM2B, base=v)` → 200, `replaced`, `accepted.version` 4. `at(200)`: `apply(carol, sandbox, YM2, base=3)` → conflict naming `adhoc-report`, `3` and `4`; as before. `apply(carol, sandbox, YM2, base=4)` → 200, `replaced`: `accepted` is `ver(rec(sandbox, adhoc-report, 5, YM2, T(200), carol, none))`, and `previous` is `ver(rec(sandbox, adhoc-report, 4, YM2B, T(100), bob, none))`. So a text that was accepted before is a new version. `at(300)`: `apply(bob, sandbox, YM2, base=5)` → 200, `unchanged`, with `accepted.accepted_at` equal to `T(200)` and `accepted.accepted_by` the user `carol`.

**25 (A; AP3, AP8).** `start(BASE)`, `at(100)`. `apply(carol, system, YM2)` → 200 with the space `system`, the workflow `adhoc-report`, the outcome `created` and `accepted.version` 1. `accepted_workflow(system, adhoc-report)` is `rec(system, adhoc-report, 1, YM2, T(100), carol, none)`; `accepted_workflow(sandbox, adhoc-report)` is still `AA`; the rest is as seeded.

**26 (A; AP5, AP7; 016, the note for 231).** `start(BASE)`, `at(100)`. `apply(carol, system, YM3B)` → 200, `replaced`, `accepted.version` 2, and `previous` equal to `ver(AS)`: `through` is `built_in` and `accepted_by` is `{"kind":"daemon"}`.

**27 (A; AP8).** `start(BASE.paused(PA))`, `at(100)`. `apply(bob, sandbox, YM2B)` → 200, `replaced`. `paused_state(sandbox, adhoc-report)` is `PA`, and the summary of `list(bob, sandbox)` has the `schedule` `{"paused":false,"changed":{"at":"2026-12-10T09:45:00.000Z","by":{"kind":"user","name":"carol"}},"active":false}`. `apply(bob, sandbox, YM2B, root="/srv/x")` → 200, `unchanged`; `paused_state` is still `PA`.

## `workflow_delete`

**28 (A; DL3, DL7).** `start(BASE)`. As `carol`, keep the bodies of `daemon_status`, of `secret_names` for `sandbox` and of `space_vars` for `sandbox`. `delete(bob, sandbox, adhoc-report)` → 200 `DELETED`. The state: `accepted_workflow(sandbox, adhoc-report)` and `workflow_yaml(sandbox, adhoc-report)` are none; the rest is as seeded, `portal-export` with `AW`, `YML` and `PP`. The three bodies, asked again, are the same bytes.

**29 (A; DL4, DL2).** After the delete of case 28: `list(bob, sandbox)` → 200 exactly `{"workflows":[]}`. `list(carol)` → 200 with two summaries, `prune` and `portal-export`, in the order of their spaces. `show`, `pause` and `resume` of `adhoc-report` in `sandbox`, as `bob`, → `no_workflow("adhoc-report", "sandbox")` each, and a second `delete(bob, sandbox, adhoc-report)` → not found naming `adhoc-report`. The snapshot is as before these four.

**30 (A; DL1, GE3).** `start(BASE)`. `delete(alice, team, portal-export)` → conflict naming `team`. `delete(alice, team, ghost)`, a workflow that does not exist, → conflict naming `team`: the code is 409 and not 404. `delete(bob, archive, ghost)` → conflict naming `archive`. No answer is compared with another. Unchanged.

**31 (A; DL2, GE3; 111, design review 2, finding 11).** `start(TWO.paused(PG))`. `delete(bob, sandbox, ghost)` → not found naming `ghost`. `delete(bob, sandbox, portal-export)`, a workflow of `team`, → not found naming `portal-export`. `delete(bob, sandbox, prune)`, a workflow of `system`, → not found naming `prune`. Unchanged: `paused_state(sandbox, ghost)` is still `PG`.

**32 (A; DL3, DL7).** `start(TWO.probe_exit(sandbox, nightly-load, fetch, 3))`. `delete(bob, sandbox, adhoc-report)` → 200 with `deleted.version` 3. `accepted_workflow(system, adhoc-report)` is `AX`; `accepted_workflow(sandbox, env-faults)` is `AF`, and its text is `FAULTS`; `list(bob, sandbox)` has one summary, `env-faults`. Then `delete(carol, system, adhoc-report)` → 200 with `deleted` equal to `ver(AX)`; `accepted_workflow(sandbox, env-faults)` is still `AF`. The code of the seed is still there after the two deletes: `check(bob, sandbox, NIGHTLY, ROOT)` → three layers and one finding, of the layer `probe`, with the step `fetch`.

**33 (A; DL8).** `start(TWO)`. The report of `check(bob, sandbox, FAULTS)` has findings: the space would refuse the file today. `delete(bob, sandbox, env-faults)` → 200 with `deleted` equal to `ver(AF)`.

**34 (A; DL3; 016, the note for 231).** `start(BASE)`. `delete(carol, system, prune)` → 200 with the space `system`, the workflow `prune` and `deleted` equal to `ver(AS)`. `list(carol, system)` → 200 exactly `{"workflows":[]}`.

**35 (A; DL4, AP4, AP7).** `start(BASE)`. `delete(bob, sandbox, adhoc-report)` → 200. `at(100)`. `apply(bob, sandbox, YM2, base=3)` → conflict naming `adhoc-report` and `3`; as before. `apply(bob, sandbox, YM2)`, the bytes that were deleted, → 200 with the outcome `created`, no member `previous`, `accepted.hash` equal to `H(YM2)`, `accepted.accepted_at` equal to `T(100)`, `accepted.accepted_by` the user `bob` and `accepted.through` equal to `apply`. `accepted.version` is not looked at. `show(bob, sandbox, adhoc-report)` → 200 with `yaml` equal to `YM2`.

## The stub as a value

**36 (A; GE5).** `start(BASE)`, `at(100)`. `apply(bob, sandbox, NIGHTLY, root=ROOT)`, `apply(carol, sandbox, YM2B)`, `pause(bob, sandbox, nightly-load)` and `delete(bob, sandbox, adhoc-report)`, each → 200. Then `copy = Stub::new(stub.snapshot(), Arc::new(clock.clone()))` is `Ok`, and `copy.snapshot() == stub.snapshot()`. `list(carol)`, `daemon_status` as `carol` and `show(bob, sandbox, nightly-load)` have the same bytes on both. `at(200)`, and on each of the two: `apply(bob, sandbox, YM2)` → 200, with the same bytes on both.

## On the socket

`me` is `pero_platform::current_uid()`. `SERVED` is `BASE.user(me, "me").grant(sandbox, "me", Member).grant(team, "me", Member)`, started and served as the cases 56 to 59 of 154 do: `Served::start(sb.socket(), SocketAccess::Owner, clock.clone(), Limits::default(), move || Commands::new(stub))`. `post(name, body)` is `http_request(sb.socket(), "POST", &command_path(name), &[], body)`.

**37 (A; GE1, GE2, AP5, DL3).** `post("workflow_check", {"space":"sandbox","yaml":NIGHTLY,"source_root":ROOT})` → 200, a report with three layers and no finding. `post("workflow_apply", …)` with the same members → 200 with the outcome `created` and `accepted.accepted_by` equal to `{"kind":"user","name":"me"}`; on the thread of the test, `stub.snapshot().accepted_workflow(sandbox, nightly-load)` is then some record. `post("workflow_delete", {"space":"sandbox","workflow":"nightly-load"})` → 200, and the snapshot has no such record.

**38 (A; AP1, AP2, DL2, GE3).** `post("workflow_apply", {"space":"team","yaml":YM2})` → conflict naming `team`. `post("workflow_apply", {"space":"sandbox","yaml":UNREAD})` → `refusal(L1(UNREAD))`: the status 422 and those bytes. `post("workflow_delete", {"space":"sandbox","workflow":"ghost"})` → not found naming `ghost`. Unchanged.

## Unit tests of the developer

These hold the statements tagged *shown*. Every expected text below was written by the prototype of this design.

**39 (U; CK2 to CK7, 5.4).** `start(BASE)`. The whole report, as JSON, of these checks:

- `check(bob, sandbox, NIGHTLY, ROOT)`, which is the first report of 016, `Ex19`:

  ```json
  {"layers":["file","environment","probe"],"findings":[],"commands":[{"step":"fetch","workdir":"/srv/pero/apps/tasks/portal"},{"step":"load","workdir":"/home/bob/portal/loader"},{"step":"on_failure.0","workdir":"/srv/pero/apps"}]}
  ```

- `check(bob, sandbox, NIGHTLY)`:

  ```json
  {"layers":["file","environment"],"findings":[{"layer":"environment","step":"load","message":"the working directory \"./loader\" is relative to the source of the workflow, and the workflow has no source root"}],"commands":[{"step":"fetch","workdir":"/srv/pero/apps/tasks/portal"},{"step":"load"},{"step":"on_failure.0","workdir":"/srv/pero/apps"}]}
  ```

- `check(bob, archive, NIGHTLY, ROOT)`:

  ```json
  {"layers":["file","environment"],"findings":[{"layer":"environment","message":"the space archive has no variable PORTAL_API_URL"},{"layer":"environment","message":"the space archive has no variable BUCKET"},{"layer":"environment","step":"fetch","message":"the secret PORTAL_TOKEN is not defined in the space archive"},{"layer":"environment","step":"fetch","message":"the pool browsers is not defined in the space archive"},{"layer":"environment","step":"load","message":"the secret REPORT_KEY is not defined in the space archive"},{"layer":"environment","step":"load","message":"the pool db is not defined in the space archive"}],"commands":[{"step":"fetch","workdir":"/srv/pero/apps/tasks/portal"},{"step":"load","workdir":"/home/bob/portal/loader"},{"step":"on_failure.0","workdir":"/srv/pero/apps"}]}
  ```

- `check(bob, sandbox, FAULTS)`:

  ```json
  {"layers":["file","environment"],"findings":[{"layer":"environment","message":"the space sandbox has no variable REGION"},{"layer":"environment","step":"fetch","message":"the working directory \"./fetcher\" is relative to the source of the workflow, and the workflow has no source root"},{"layer":"environment","step":"fetch","message":"the secret GHOST_KEY is not defined in the space sandbox"},{"layer":"environment","step":"fetch","message":"the pool gpu is not defined in the space sandbox"},{"layer":"environment","step":"on_failure.0","message":"the secret OTHER_KEY is not defined in the space sandbox"}],"commands":[{"step":"clean","workdir":"/srv/pero/apps"},{"step":"fetch"},{"step":"on_failure.0","workdir":"/srv/pero/apps"}]}
  ```

  and the apply of the same request is `err(Invalid, "the workflow file fails the preflight check, finding 1 of 5: the space sandbox has no variable REGION")`.

**40 (U; CK3, 5.4).** `DIRS` is this text, which passes layer 1:

```json
"format: 1\nname: dirs\ndefaults:\n  timeout: 5m\nsteps:\n  - id: a\n    run: echo\n  - id: b\n    workdir: tasks/portal\n    run: echo\n  - id: c\n    workdir: ./loader\n    run: echo\n  - id: d\n    workdir: .\n    run: echo\n  - id: e\n    workdir: \".//app/./x/\"\n    run: echo\n  - id: f\n    workdir: .config\n    run: echo\n  - id: g\n    workdir: \"\"\n    run: echo\n  - id: h\n    workdir: /etc\n    run: echo\n  - id: i\n    workdir: tasks/../etc\n    run: echo\n  - id: j\n    workdir: \"tasks\\tportal\"\n    run: echo\n"
```

`check(bob, sandbox, DIRS, "/home/bob/portal/")` → the four findings below, in this order, and these folders: `a` `/srv/pero/apps`, `b` `/srv/pero/apps/tasks/portal`, `c` `/home/bob/portal/loader`, `d` `/home/bob/portal`, `e` `/home/bob/portal/app/x`, `f` `/srv/pero/apps/.config`, and none for `g`, `h`, `i` and `j`. With the source root `/`: `c` `/loader`, `d` `/`, `e` `/app/x`, and the rest as before. Without a source root: one more finding each for `c`, `d` and `e`, with the text of 5.4 for a directory relative to the source.

```json
[{"layer":"environment","step":"g","message":"the working directory is empty: leave it out to run in the apps root itself"},{"layer":"environment","step":"h","message":"the working directory \"/etc\" is an absolute path: a working directory is relative to the apps root, or to the source of the workflow when it starts with ./"},{"layer":"environment","step":"i","message":"the working directory \"tasks/../etc\" holds the path component \"..\""},{"layer":"environment","step":"j","message":"the working directory \"tasks\\tportal\" holds a control character"}]
```

**41 (U; CK7, 5.4).** With the codes 3 for `fetch` and -1 for `load` of `nightly-load` in `sandbox`: the findings of `check(bob, sandbox, NIGHTLY, ROOT)` are `{"layer":"probe","step":"fetch","message":"the probe ended with the exit code 3"}` and `{"layer":"probe","step":"load","message":"the probe ended with the exit code -1"}`. A code 3 for `report` of `adhoc-report`, whose file `YM2` has no probe, gives no finding. A code for `fetch` of `nightly-load` under `team`, and one under the workflow name `other` in `sandbox`, give none for a check in `sandbox`.

**42 (U; CK5).** `check(bob, sandbox, CHECKED)` → three layers and no finding, where `CHECKED` is `"format: 1\nname: checked\nsteps:\n  - id: only\n    run: no-such-program --flag\n    timeout: 1m\n    check:\n      file: out.json\n      schema: schemas/out.schema.json\n"`. In a seed whose space has the time zone `Mars/Olympus`, a check of `YM3`, which has a schedule and names no zone, has no finding.

**43 (U; AP1, AP4, DL1, DL2, 5.4).** `start(BASE)`. `apply(alice, team, YM2)`, `apply(alice, team, UNREAD)`, `apply(alice, team, YM2, base=99)`, `apply(carol, team, NIGHTLY, root=ROOT)`, `delete(alice, team, portal-export)` and `delete(alice, team, ghost)` → `err(Conflict, "the space team is managed through its folder: its workflows are changed there")` each: the text holds nothing of the request but its space. `delete(bob, sandbox, ghost)` → `no_workflow("ghost", "sandbox")`, the bytes that `show(bob, sandbox, ghost)` gives. `apply(bob, sandbox, YM2B, base=2)` → `err(Conflict, "the workflow adhoc-report of the space sandbox is not at the version 2: its accepted version is 3")`. `apply(bob, sandbox, NIGHTLY, root=ROOT, base=1)` → `err(Conflict, "the workflow nightly-load of the space sandbox is not at the version 1: it does not exist")`.

**44 (U; AP5, AP6).** A seed with a record of the version 4294967295 for `adhoc-report` in `sandbox`: `apply(bob, sandbox, YM2B)` → `err(Conflict, "the workflow adhoc-report of the space sandbox has the version 4294967295, and there is no next one")`, unchanged; `apply(bob, sandbox, YM2)`, the accepted bytes, → 200 `unchanged`. `BASE.removed(sandbox, nightly-load, 4294967295)`: `apply(bob, sandbox, NIGHTLY, root=ROOT)` → the same conflict for `nightly-load`, unchanged. And the `source_file` of AP6: with `AXF`, which is `AX` with the member `"source_file":"/home/carol/reports/pero/adhoc-report.yaml"`, `start(BASE.workflow(AXF, YM2))`: `apply(carol, system, YM2, root="/srv/other")` → 200 `unchanged`, and `accepted_workflow(system, adhoc-report)` is `AXF` with the `source_root` `/srv/other`: the `source_file` stayed.

**45 (U; AP5, DL5, DL7, SE2).** `start(S)`, where `S` is `BASE.probe_exit(sandbox, adhoc-report, report, 3).probe_exit(sandbox, nightly-load, fetch, 3)`. After `delete(bob, sandbox, adhoc-report)` the snapshot equals the seed that is `S` without the workflow, with `removed(sandbox, adhoc-report, 3)`: both codes are still in it, the one of the deleted workflow too. `at(100)`, `apply(bob, sandbox, YM2)` → `created`, `accepted.version` 4, no `previous`; the removed version is still 3. A second delete makes it 4. `start(BASE.removed(sandbox, nightly-load, 9))`: `apply(bob, sandbox, NIGHTLY, root=ROOT)` → `created` with the version 10. `start(BASE.removed(sandbox, adhoc-report, 9))`: `apply(bob, sandbox, YM2B)` → `replaced` with the version 4: a removed version is not read while the workflow exists.

**46 (U; DL6, AP8).** `start(BASE.paused(PA))`: after `delete(bob, sandbox, adhoc-report)`, `paused_state(sandbox, adhoc-report)` is none; after `apply(bob, sandbox, YM2)` the summary has the `schedule` `{"paused":true,"active":false}`, the default of `sandbox`. `start(BASE.paused(PN))`, where `PN` is a paused state of `nightly-load` in `sandbox` with `paused` true: after `apply(bob, sandbox, NIGHTLY, root=ROOT)` the paused state is still `PN`, and the summary has `schedule.changed` from it.

**47 (U; SE1 to SE4).** `Seed::new()` equals `Seed::default()` and has no code and no removed version. Two seeds with the same calls of `probe_exit` and `removed` in another order are equal; a later call with the same key takes the place of the earlier one; a seed with `probe_exit(…, 0)` differs from one without the call. `Stub::new` accepts `Seed::new().probe_exit(ghost, w, s, 3).removed(ghost, w, 7)`, where no space is defined, and its snapshot equals that seed.

**48 (U; SE4, AP2; decision D3).** `start(BASE.workflow(AN, NEVER))`, where `AN` is a record of `adhoc-report` in `system` with the hash of `NEVER`: `Stub::new` is `Ok`; `list(carol, system)` holds the workflow with `schedule.definition.cron` equal to `0 0 30 2 *`; `apply(carol, system, NEVER)` → `refusal(L1(NEVER))`, unchanged; `delete(carol, system, adhoc-report)` → 200.

**49 (U; GE4, GE5, GE7).** After each of these, the whole snapshot equals a seed that the test builds by hand, and `Stub::new` of the snapshot is `Ok`: the apply of case 16, of case 17 and of case 18, and the delete of case 28. After each, `list(carol)` holds exactly the workflows that the snapshot has a record for. The stub of this case has a clock of the test that counts the calls of `now` and gives the time of a `ManualClock`: the count grows by one for the applies of cases 16 and 17, which record a new version, and not at all for the apply of case 18, for the delete, and for a `check(bob, sandbox, NIGHTLY, ROOT)`.

**50 (U; GE1; 154, cases 60 to 62, rewritten).** `start(BASE)`. Each of the eight commands that are not served, the seven run commands and `daemon_reload`, with a request that reads, is answered `err(Unavailable, "the stub engine does not serve the command <name>")`, for `alice` and for the user id 1999, at the first poll, and `[]` is `bad_request` for each. A walk over `COMMANDS` as `carol`, with a request that reads for every command: those of 154, case 14 for its eight, `{"space":"sandbox","yaml":YM2}` for `workflow_check` and `workflow_apply`, and `{"space":"sandbox","workflow":"adhoc-report"}` for `workflow_delete`, a workflow that no later request of the walk names. Exactly eight have the status 503, the other eleven have 200, and none has 500.

**51 (U; UT2).** `skipped_for_root("a test", "a reason")` returns `pero_platform::current_uid() == 0`.

**52 (U; UT1).** Every unit test of `pero-api` that passed before still passes, and `notes.md` names the largest number of passes that a wait of a passing run took, as 154, T3 asks.

## Checks

**53 (C; all).** `scripts/check.sh` passes in the task worktree.

**54 (C; `spec.md`, section 10).** `git diff --stat main...HEAD -- tests/acceptance` names only files under `tests/acceptance/tests/api_stub_apply/`. `git diff --stat main...HEAD -- Cargo.toml Cargo.lock tests/acceptance/Cargo.toml tests/acceptance/src crates/pero-api/Cargo.toml crates/pero-api/src/server crates/pero-api/src/client.rs crates/pero-api/src/cli.rs crates/pero crates/pero-contracts crates/pero-access crates/pero-workflow crates/pero-config crates/pero-state crates/pero-platform crates/pero-wrapper` prints nothing.

**55 (C; 154, M1 and M2).** `crates/pero-api/src/lib.rs` has the line `pub mod stub;` without a `cfg` above it, and `crates/pero-api/Cargo.toml` has no `[features]`. `grep -rn "stub::" crates/pero/src crates/pero-api/src/server crates/pero-api/src/client.rs crates/pero-api/src/cli.rs` finds nothing. After `cargo build -p pero`: `nm target/debug/pero | grep -c 'pero_api4stub'` prints `0`, and `nm target/debug/pero | grep -c 'pero_api6server'` prints a number above 0.

**56 (C; GE2; 154, X5).** `grep -rn "is visible to the caller\|needs the level\|no user has the user id" crates/pero-api/src/stub.rs crates/pero-api/src/stub/` finds nothing; a path that does not exist is ignored.

**57 (C; UT2, UT3).** `grep -n "eprintln!\|println!\|dbg!" crates/pero-api/src/tests.rs crates/pero-api/src/tests/*.rs` finds nothing. `grep -c "stderr()" crates/pero-api/src/tests.rs` prints `1`, and `grep -n "stderr()" crates/pero-api/src/tests/*.rs` finds nothing: the helper is the one place that writes there.

## Read by the code reviewer

**58 (R; GE4, GE6, GE7).** By reading the code of the module of the stub itself: no `spawn`, no `std::thread`, no `std::process`, no `std::fs`, no `std::env::var`, no `std::net` and no socket, no call that reads the time other than `now` of the clock; no guard of the lock lives across an `.await`; each of the three commands builds its answer and its new values before the first change of the state; and one function adds or replaces the record, the text and the definition of a workflow together, and one removes them. The reading covers the module and not what it calls. One call leaves it for code that reads beyond its arguments, and GE6 names it: `pero_workflow::check_bytes`, which reads the time zone database of the system for a text that names a zone other than `UTC`. The reviewer confirms that this is the only such call: `check_bytes` is called in one place, on the text of a request of `workflow_check` or `workflow_apply`; `Stub::new` still calls `parse`; and the module calls nothing else of `pero-workflow` that looks a zone up (`validate`, `Zone::named`, `Timetable::of`).

**59 (R; F1 to F4).** By reading `tests/acceptance/tests/api_stub_apply/`: no text of `spec.md`, 5.4 stands in it as a literal, except its fifth row inside `no_workflow`, which is used for `workflow_show`, `workflow_pause` and `workflow_resume` only and never for a delete; no two answers of the stub are compared with each other outside the four rules that F2 names; no test asserts the version of a workflow after a delete, or the whole snapshot after a command that changed the state; no text that a test expects to pass layer 1 has a `timezone`; and no file is taken from another target with `#[path]`. By reading the module of the stub: `APPS_ROOT` and `Seed::removed` are `pub(crate)`.

**60 (R; UT1, UT2, UT4).** By reading `crates/pero-api/src/tests.rs` and `crates/pero-api/src/tests/`: every `await` of `Client::post`, `Client::call` and `cli::run` is inside `bounded`, with a text that says what is waited for; the four tests that are skipped for the user id 0 call `skipped_for_root` before they prepare anything; no bound reads a time; and the unit tests that this task adds await nothing but `Handle::handle` and `Commands::dispatch`, and open no socket.

**61 (R; 5.4, D6).** By reading the module of the stub: every text of 5.4 is written once, and the texts taken from 134 and 111 are the same characters as `pero_config::WorkdirError` and `pero_state::ChangeWorkflowError` have today.

## Integration

**62 (I; all).** In the task worktree: `scripts/check.sh` passes; `cargo test -p pero-acceptance --test api_stub_apply` passes three times in a row with the same list of tests; `cargo test -p pero-acceptance --test api_stub` and `--test api_server` pass with their frozen files unchanged; and the end-to-end tests of the skeleton pass, the lightness budget among them.

## The cells, case by case

The twelve cells of the three rows (`spec.md`, section 4):

| Command | Effect and answer | `not_found` | `invalid` | `conflict` |
| --- | --- | --- | --- | --- |
| `workflow_check` | 3 to 15 | 7 | 3, 4, 5 | 12 |
| `workflow_apply` | 16 to 19, 24 to 27 | 16, 25 | 9, 21, 22 | 20, 23, 24 |
| `workflow_delete` | 28, 29, 32, 34 | 31 | 33 | 30 |

A “none” cell is covered by a case that puts the command into the state in which a neighbouring command gives that code, and sees a success: for the check, a name that the space does not have (7), a text that is no workflow (3 to 5) and a folder-managed space (12); for the apply, a name that the space does not have (16, 25); for the delete, a workflow whose file the space would refuse (33).

## What 155, 220 and 221 change, and why no frozen case breaks

- 155 serves `daemon_reload`: it rewrites its part of case 50, which is a unit test, and adds functions to `Seed`. Every seed above is built through the functions of 154 and `probe_exit`.
- 220 and 221 fix the wording and the order that the stub only shows. The cases 39 to 49 are unit tests and are changed with the stub. No case of kind A holds a text of 5.4 for one of the three commands, a whole path, the number of findings of layer 2 for one command, a version after a delete, or a paused state after a delete, and none says that two answers of the model are equal where no rule does (case 59 is the check).
- A task that gives the stub folders, programs, schema files, a second apps root or default notifications of a space keeps the defaults of `spec.md`, 5.6: a seed that does not call its new functions has every folder, never a finding about a program, a schema file or the zone of the space, no notification command but those of the file, probes that pass unless a code says otherwise, and a check that is complete at its first poll. The cases 6 to 19, 24 to 27 and 32 to 37 rest on these, and their seeds call only the functions of 154 and `probe_exit`.
- One reading of 016 is frozen by cases 13 and 14: every probe is looked at, and each that fails gives one finding. If 220 decides otherwise, these two cases change through a specification review of this task (`spec.md`, section 12, the note for 220).
