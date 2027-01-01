# 159-api-stub-run-changes: test cases

Design iteration 1. The statement numbers refer to `spec.md`, section 6, and UT1 to UT6 to its section 8; “5.1” to “5.7” are sections of it. “154, V4” is a statement of 154; “013, B5” a rule of 013.

Kinds:

- **A**: acceptance test, written in `tests/acceptance/tests/api_stub_run_changes/` from the specification, before development. The folder is one new test target with a `main.rs` that lists its modules and with helpers and values of its own. Case 1 calls the seed alone, cases 2 to 37 call the stub in the test process, and cases 38 and 39 serve it on a socket through `Served`.
- **U**: unit test next to the code, written by the developer, in `crates/pero-api/src/tests/`.
- **C**: a command that the integration tester or the code reviewer runs in the task worktree; it changes no tracked file.
- **R**: read by the code reviewer in the local diff between main and the task branch.
- **I**: what the integration tester runs in the task worktree.

Counts: 39 A, 12 U, 4 C, 3 R, 1 I.

## What an acceptance case may check

`spec.md`, FS1 to FS4, in short. A case of kind A checks statements tagged *frozen* or *default* and nothing that only the model of the stub gives.

- A message of `spec.md`, 5.5 is checked with `form` (below) and one value, and never compared with a text. The messages of the callers are those of 140 and are compared whole.
- No case writes the value of `RUN_ID_TRIES`; a seed that fills the addresses of a start is built from the constant, written `N` below.
- No case depends on a *shown* statement. So no case sends a NUL in a parameter value; none sends two faulty parameters at once; none compares the parameters of a rerun, which is why the reruns that are compared whole are of a workflow without parameters; none starts or reruns a workflow that has, in its seed, a run that needs attention or a `queued` run without `max_runs` `running` ones beside it; none reruns from a base that is `queued` or needs attention; none resumes a run twice; and none names a request for which two checks with one code fail at once.
- No case gives a stub a run of the list that ends 151, RS10.
- Two answers of the stub are compared with each other only in case 35, where 154, V4 says that they are equal.
- An answer is compared, read as JSON, with a text of “Values”. What was recorded is compared with a value that “Seeds” builds through the builders.
- An error of a request that does not read is compared with what `decode_request` returns for the same body in the test, and never with a text.

Cases 40 to 51, of kind U, hold what these rules leave out.

## Safety and waiting

- No test of this target starts a process: `pero` is never started, and no test sends a signal.
- No test uses the network. The only socket is the Unix socket of a `Sandbox`, in its temporary folder, in cases 38 and 39.
- No test sleeps and none measures time. Time is a `ManualClock` that the test owns and moves with `clock.set(…)`. Cases 1 to 37 wait for nothing: `call` polls the future of a call once and fails when it is pending (CG4), so none of them has a runtime and none can hang. Cases 38 and 39 wait only inside `Served::start`, `Served::stop` and `http_request`, which have the watchdog of the harness.
- No test depends on the user that runs it. Cases 1 to 37 name their callers by user ids of the seed. Cases 38 and 39 seed the user id of the test itself, whatever it is, the user id 0 included.
- The code of a test and the code of the stub write and read no file. A `Sandbox` is made in cases 38 and 39 only for its temporary folder and the path of its socket.
- No case depends on the time zone database of the machine: a text is read with `pero_workflow::parse`, which looks no zone up.
- No test has a value of a secret, and no test walks a list.

## Conventions

Those of 154 and 151, `test-cases.md`, written again in the helpers of this target:

- `T(n)` is `t0()` of the harness, `2026-12-25T03:00:00.000Z`, plus `n` seconds. `ts(text)` is `text.parse::<Timestamp>().unwrap()`, `iv(a, b)` is `Interval::new(ts(a), ts(b)).unwrap()`, `at(t)` is `Interval::new(t, t).unwrap()`, and `id(text)` is `text.parse::<RunId>().unwrap()`.
- A name such as `team`, `adhoc-report` or `report` stands for the value of its base type. `addr(space, workflow, run_id)` is the `RunRef` of the three, and `ref(a)` the JSON object `{"space":…,"workflow":…,"run_id":…}` of an address.
- `start(seed)` makes `clock = ManualClock::new(T(0))` and `stub = Stub::new(seed, Arc::new(clock.clone()))`, which must be `Ok`.
- `call(uid, name, body)` is `Commands::new(stub.clone()).dispatch(route("POST", &command_path(name)).unwrap(), &Caller::Local { uid }, body)`, polled once: a status and a body. A body is written as the JSON text that is sent.
- “→ 200 `J`” means: the status is 200, and the body, read as JSON, equals the value of the text `J`.
- `err(code, message)` is `encode_error(&ApiError::new(code, message))`. `no_user(uid)` is `err(Unauthenticated, "no user has the user id <uid>")`. `no_space(s)` is `err(NotFound, "no space <s> is visible to the caller")`. `low(command, s)` is `err(Forbidden, "<command> needs the level member in the space <s>, and the caller has the level reader")`.
- `refused(C, body)` is `encode_error(&decode_request::<C>(body).unwrap_err())`, and the case asserts that its status is 400.
- `form(m)` holds for a message `m` when `m` is not empty, its first character is not an upper-case letter, it does not end with `.` and it holds no line break. “→ 404 naming `v`” means: the status is 404, the body reads as an `ErrorBody` whose `error.code` is `not_found`, `form(error.message)` holds, and the message contains the text `v`. “→ 409 naming `v`” and “→ 422 naming `v`” are the same with `conflict` and `invalid`.
- The users, by user id: 1001 `alice`, 1002 `bob`, 1003 `carol`, 1004 `dave`, 1005 `erin`. 1999 and 0 are user ids that no seed has. A case names a caller by its name.
- **Unchanged** means `stub.snapshot() == seed`, with the seed that the stub was started from. Every case that starts a stub ends with this assertion unless it says what the state is, or which runs of it the case compares; where it names runs, the rest of the state is not compared. **As before** means that the snapshot equals the one that the case took before the call.

The commands:

- `run_start(uid, space, workflow)` is `call(uid, "run_start", {"space":…,"workflow":…})`, and `run_start(uid, space, workflow, P)` the same with the member `"params":P`.
- `run_rerun(uid, a, step)` is `call(uid, "run_rerun", …)` with `ref(a)` and the member `"from_step":"<step>"`.
- `run_resume(uid, a)` and `run_cancel(uid, a)` are `call` with `ref(a)`. `show(uid, a)` is `call(uid, "run_show", ref(a))`, and `list(uid, body)` is `call(uid, "run_list", body)`.
- `apply(uid, space, yaml)`, `delete(uid, space, workflow)` and `pause(uid, space, workflow)` are `call` with `workflow_apply`, `workflow_delete` and `workflow_pause`, as in 151.

## Seeds

Every seed is built through the functions of the seed and of the builders, never as a literal of a state document.

`BASE` is the seed of that name of 154, `test-cases.md`, section “Seeds”, call for call, with its texts `YML`, `YM2`, `YM3` and its records. Its levels: `alice` is a member of `team`; `bob` a reader of `team` and a member of `sandbox` and of `archive`; `carol` an administrator; `dave` has no level; `erin` is a reader of `sandbox`. `team` is folder-managed, `sandbox` and `system` are API-managed, `sandbox` is a child of `team` with its schedules off, and `portal-export` is paused. `BASE` has no daemon variable.

```text
REC(name, text) = the record that reads from
    {"format":1,"space":"sandbox","workflow":"<name>","version":1,"hash":"<the hash of text>",
     "accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"bob"},"through":"apply"}
CH  = BASE.workflow(REC(typed, YT), YT).workflow(REC(wide, YW), YW).workflow(REC(pair, YP), YP)

API = "https://portal.example/api"
SV(run) = run.var("BUCKET", "scratch").var("NOTE", "").var("PORTAL_API_URL", API)     the variables of sandbox
TV(run) = run.var("BUCKET", "exports").var("PORTAL_API_URL", API)                     the variables of team
OLD = iv("2026-12-04T00:00:00.000Z", "2026-12-05T00:00:00.000Z")
DAY = iv("2026-12-23T02:00:00.000Z", "2026-12-24T02:00:00.000Z")
```

The runs of the seeds:

```text
B    = addr(sandbox, adhoc-report, "2026-12-05T00-00-00Z_base")
R_B  = RunSeed::new(&B, 2, YM2A, Failed, OLD).manual("bob").ended_at(ts("2026-12-05T00:05:00.000Z"))
         .step(StepSeed::new(report, Failed).attempt(AttemptSeed::new(1, ts("2026-12-05T00:00:01.000Z"))
             .ended_at(ts("2026-12-05T00:04:59.000Z")).exit_code(3).reason(ExitCode)))
C    = addr(sandbox, adhoc-report, "2026-12-06T00-00-00Z_twos")
R_C  = RunSeed::new(&C, 2, YM2C, Success, OLD).manual("bob").ended_at(ts("2026-12-06T00:05:00.000Z"))
         its copy has the step publish, which the accepted version has not
L    = addr(sandbox, adhoc-report, "2026-12-24T22-00-00Z_lost")
R_L  = RunSeed::new(&L, 3, YM2, NeedsAttention, OLD).manual("bob")
         .step(StepSeed::new(report, Lost).attempt(AttemptSeed::new(1, ts("2026-12-24T22:00:01.000Z"))
             .ended_at(ts("2026-12-24T22:10:00.000Z")).reason(Lost)))
P    = addr(team, portal-export, "2026-12-25T02-00-00Z_runs")
R_P  = TV(RunSeed::new(&P, 7, YML, Running, iv("2026-12-24T02:00:00.000Z", "2026-12-25T02:00:00.000Z"))
         .default_param("full_refresh", ParamValue::Bool(false))
         .default_param("region", ParamValue::String("eu")))
         .step(StepSeed::new(fetch, Running).attempt(AttemptSeed::new(1, ts("2026-12-25T02:00:01.000Z"))))
F    = addr(team, portal-export, "2026-12-24T09-30-00Z_b0b0")
R_F  = TV(RunSeed::new(&F, 7, YML, Failed, DAY).manual("alice").ended_at(ts("2026-12-24T09:41:30.000Z"))
         .default_param("full_refresh", ParamValue::Bool(false))
         .given_param("region", ParamValue::String("us")))
E    = addr(sandbox, adhoc-report, "2026-12-07T00-00-00Z_gone")
R_E  = RunSeed::new(&E, 3, YM2, Cancelled, OLD).manual("bob").ended_at(ts("2026-12-07T00:01:00.000Z"))
         .request(Cancel, "bob", ts("2026-12-07T00:00:30.000Z"))
DEAD = addr(sandbox, wide, "2026-12-20T00-00-09Z_dead")        an address that is seeded as unusable
NONE = addr(sandbox, wide, "2026-12-10T00-00-00Z_none")        an address that no seed has

ST(k) = RunSeed::new(&addr(sandbox, wide, "2026-12-20T00-00-0<k>Z_stat"), 1, YW, status, OLD).manual("bob"),
        with the status Queued, Running, NeedsAttention, Success, Failed, Cancelled for k of 0 to 5,
        and .ended_at(ts("2026-12-20T01:00:00.000Z")) for k of 3 to 5
SIX   = CH.run(ST(0)).run(ST(1)).run(ST(2)).run(ST(3)).run(ST(4)).run(ST(5)).unusable_run(&DEAD)

U(w, k, status) = RunSeed::new(&addr(sandbox, w, "2026-12-25T02-00-0<k>Z_busy"), 1, text, status, OLD).manual("bob"),
        with the text YM2 for adhoc-report, YW for wide and YP for pair,
        and .ended_at(ts("2026-12-25T02:30:00.000Z")) for Success, Failed and Cancelled
X(k)  = RunSeed::new(&addr(sandbox, adhoc-report, RunId::new(T(0), k)), 3, YM2, Success, OLD).manual("bob")
        .ended_at(ts("2026-12-25T03:00:00.000Z"))               a finished run at the id of the entropy k
```

The runs that the commands create, as the cases expect them in the snapshot. `I0` is `id("2026-12-25T03-00-00Z_0000")`, `I1` and `I2` the ids with `_0001` and `_0002`.

```text
N1   = SV(RunSeed::new(&addr(sandbox, adhoc-report, I0), 3, YM2, Queued, at(T(0))).manual("bob"))
N1(i) is N1 at the run id i
LATE = ts("2026-12-25T03:00:05.250Z")
N2   = TV(RunSeed::new(&addr(team, portal-export, "2026-12-25T03-00-05Z_k7f2"), 7, YML, Queued, at(LATE))
         .manual("alice").started_at(LATE)
         .default_param("full_refresh", ParamValue::Bool(false))
         .given_param("region", ParamValue::String("us")))
N3   = RunSeed::new(&addr(system, prune, I1), 1, YM3, Queued, at(T(0))).manual("carol")
N4   = SV(RunSeed::new(&addr(sandbox, typed, I0), 1, YT, Queued, at(T(0))).manual("bob")
         .given_param("count", ParamValue::Number(250.into()))
         .given_param("label", ParamValue::String("plain")))
N4D  = the same with .default_param("count", ParamValue::Number(10.into()))
         and .default_param("label", ParamValue::String("plain")) in the place of the two given ones
N5   = SV(RunSeed::new(&addr(sandbox, adhoc-report, "2026-12-25T03-01-40Z_0000"), 4, YM2B, Queued, at(T(100)))
         .manual("bob"))
RR   = SV(RunSeed::new(&addr(sandbox, adhoc-report, I0), 3, YM2, Queued, OLD).rerun("carol", &B.run_id, &report, 2))
RR2  = SV(RunSeed::new(&addr(sandbox, adhoc-report, "2026-12-25T03-00-09Z_0001"), 3, YM2, Queued, OLD)
         .rerun("bob", &I0, &report, 3))
```

`RunSeed::new` sets `started_at` to the start of the run id, which is the clock of each of these cases but for `N2`, whose clock has milliseconds.

## Values

Every text below was printed by the prototype of this design from the builder values above (`notes.md`), and every workflow text was put through `pero_workflow::parse` and `pero_workflow::check_bytes` there: each reads and has no finding of layer 1.

`YML`, `YM2` and `YM3` are the texts of 154, `test-cases.md`, section “Values”, byte for byte; `YM2A` and `YM2C` those of 151; `YM2B` the one of 156. Their hashes, as `H(text)` below:

```text
H(YML)  = sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f
H(YM2)  = sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f
H(YM3)  = sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a
H(YM2B) = sha256:10eaf678df0da8b445d9f3f07fb2994e6fe1324835d372a93036fc873cf23183     126 bytes
H(YT)   = sha256:c85ec947f0e71e826cd265b7da7ff796efefed8af1614ad6de6331752703cc19     169 bytes
H(YW)   = sha256:6236ca707323fb71d598fa5a8a18380f02d7b0639aaaa2ae8df477646cf7f423     117 bytes
H(YP)   = sha256:6591b8b3c4abc7869983a21959c9e8f16c875707a2375e499e59f0147429d692     116 bytes
```

`YT`, a workflow with a parameter of the type `number` and one of the type `string`, as the JSON string that holds it:

```json
"format: 1\nname: typed\nparams:\n  count:\n    type: number\n    default: 10\n  label:\n    type: string\n    default: \"plain\"\nsteps:\n  - id: only\n    run: echo\n    timeout: 1m\n"
```

`YW`, with two runs at once and a queue, and `YP`, with two runs at once and no queue:

```json
"format: 1\nname: wide\nconcurrency: {max_runs: 2, on_overlap: queue}\nsteps:\n  - id: only\n    run: echo\n    timeout: 1m\n"
```

```json
"format: 1\nname: pair\nconcurrency: {max_runs: 2, on_overlap: skip}\nsteps:\n  - id: only\n    run: echo\n    timeout: 1m\n"
```

`YML`, `YM2`, `YM2A`, `YM2B`, `YM2C`, `YM3` and `YT` have the default limit: one run, `skip`.

The parts of the texts:

```text
VS = {"BUCKET":"scratch","NOTE":"","PORTAL_API_URL":"https://portal.example/api"}
VT = {"BUCKET":"exports","PORTAL_API_URL":"https://portal.example/api"}
W(step) = [{"step":"<step>","needs":[],"status":"waiting","attempts":[]}]
BOB = {"kind":"user","name":"bob"}, and so ALICE and CAROL
NEW(space, workflow, run_id, by, version, t) =
  {"space":"<space>","workflow":"<workflow>","run_id":"<run_id>","status":"queued","started_at":"<t>","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":<by>,"interval":{"start":"<t>","end":"<t>"},"workflow_version":<version>}
DET(S, hash, attempt, params, overridden, vars, requests, steps) =
  {"run":S,"workflow_hash":"<hash>","run_attempt":<attempt>,"params":<params>,"overridden":<overridden>,"vars":<vars>,"requests":<requests>,"steps":<steps>}
```

The summaries and the details. `S_N1` and `D_N1` are written in full; the others are their formulas, each of which the prototype printed as one text.

`S_N1`:

```json
{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-25T03-00-00Z_0000","status":"queued","started_at":"2026-12-25T03:00:00.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"bob"},"interval":{"start":"2026-12-25T03:00:00.000Z","end":"2026-12-25T03:00:00.000Z"},"workflow_version":3}
```

`D_N1`:

```json
{"run":{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-25T03-00-00Z_0000","status":"queued","started_at":"2026-12-25T03:00:00.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"bob"},"interval":{"start":"2026-12-25T03:00:00.000Z","end":"2026-12-25T03:00:00.000Z"},"workflow_version":3},"workflow_hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","run_attempt":1,"params":{},"overridden":[],"vars":{"BUCKET":"scratch","NOTE":"","PORTAL_API_URL":"https://portal.example/api"},"requests":[],"steps":[{"step":"report","needs":[],"status":"waiting","attempts":[]}]}
```

```text
S_N1     = NEW(sandbox, adhoc-report, 2026-12-25T03-00-00Z_0000, BOB, 3, 2026-12-25T03:00:00.000Z)
S_N1(i)  = S_N1 with the run id i
D_N1     = DET(S_N1, H(YM2), 1, {}, [], VS, [], W(report))
S_N2     = NEW(team, portal-export, 2026-12-25T03-00-05Z_k7f2, ALICE, 7, 2026-12-25T03:00:05.250Z)
D_N2     = DET(S_N2, H(YML), 1, {"full_refresh":false,"region":"us"}, ["region"], VT, [],
               [{"step":"fetch","needs":[],"status":"waiting","attempts":[]},{"step":"load","needs":["fetch"],"status":"waiting","attempts":[]}])
S_N3     = NEW(system, prune, 2026-12-25T03-00-00Z_0001, CAROL, 1, 2026-12-25T03:00:00.000Z)
D_N3     = DET(S_N3, H(YM3), 1, {}, [], {}, [], W(prune))
S_N4     = NEW(sandbox, typed, 2026-12-25T03-00-00Z_0000, BOB, 1, 2026-12-25T03:00:00.000Z)
D_N4     = DET(S_N4, H(YT), 1, {"count":250,"label":"plain"}, ["count","label"], VS, [], W(only))
D_N4D    = DET(S_N4, H(YT), 1, {"count":10,"label":"plain"}, [], VS, [], W(only))
S_N5     = NEW(sandbox, adhoc-report, 2026-12-25T03-01-40Z_0000, BOB, 4, 2026-12-25T03:01:40.000Z)
D_N5     = DET(S_N5, H(YM2B), 1, {}, [], VS, [], W(report))
S_NEW(w, i) = NEW(sandbox, w, i, BOB, 1, 2026-12-25T03:00:00.000Z), for w of wide and pair
```

`S_RR`, the summary of the rerun of `B`:

```json
{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-25T03-00-00Z_0000","status":"queued","started_at":"2026-12-25T03:00:00.000Z","cancel_requested":false,"trigger":{"kind":"rerun","based_on":"2026-12-05T00-00-00Z_base","from_step":"report"},"started_by":{"kind":"user","name":"carol"},"interval":{"start":"2026-12-04T00:00:00.000Z","end":"2026-12-05T00:00:00.000Z"},"workflow_version":3}
```

```text
D_RR     = DET(S_RR, H(YM2), 2, {}, [], VS, [], W(report))
S_RR2    = S_RR with "run_id":"2026-12-25T03-00-09Z_0001", "started_at":"2026-12-25T03:00:09.000Z",
           "based_on":"2026-12-25T03-00-00Z_0000" and "started_by":BOB
D_RR2    = DET(S_RR2, H(YM2), 3, {}, [], VS, [], W(report))
S_RP     = S_RR with "space":"team", "workflow":"portal-export", "based_on":"2026-12-24T09-30-00Z_b0b0", "from_step":"load",
           "started_by":ALICE, "interval":{"start":"2026-12-23T02:00:00.000Z","end":"2026-12-24T02:00:00.000Z"} and "workflow_version":7
```

`S_L`, the summary of `L`, and what the requests add:

```json
{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-24T22-00-00Z_lost","status":"needs_attention","started_at":"2026-12-24T22:00:00.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"bob"},"interval":{"start":"2026-12-04T00:00:00.000Z","end":"2026-12-05T00:00:00.000Z"},"workflow_version":3}
```

```text
LOST     = [{"step":"report","needs":[],"status":"lost","attempts":[{"number":1,"started_at":"2026-12-24T22:00:01.000Z","ended_at":"2026-12-24T22:10:00.000Z","reason":"lost"}]}]
Q_R(by, t) = {"kind":"resume","by":<by>,"at":"<t>"}        Q_C(by, t) = {"kind":"cancel","by":<by>,"at":"<t>"}
D_L_R    = DET(S_L, H(YM2), 1, {}, [], {}, [Q_R(BOB, 2026-12-25T03:00:07.000Z)], LOST)
S_L_C    = S_L with "cancel_requested":true
D_L_CR   = DET(S_L_C, H(YM2), 1, {}, [], {}, [Q_C(CAROL, 2026-12-25T03:00:09.000Z), Q_R(BOB, 2026-12-25T03:00:11.000Z)], LOST)
```

`S_P_C`, the summary of `P` after a cancel:

```json
{"space":"team","workflow":"portal-export","run_id":"2026-12-25T02-00-00Z_runs","status":"running","started_at":"2026-12-25T02:00:00.000Z","cancel_requested":true,"trigger":{"kind":"schedule","scheduled_for":"2026-12-25T02:00:00.000Z"},"started_by":{"kind":"daemon"},"interval":{"start":"2026-12-24T02:00:00.000Z","end":"2026-12-25T02:00:00.000Z"},"workflow_version":7}
```

```text
D_P_C    = DET(S_P_C, H(YML), 1, {"full_refresh":false,"region":"eu"}, [], VT, [Q_C(ALICE, 2026-12-25T03:00:09.000Z)],
               [{"step":"fetch","needs":[],"status":"running","attempts":[{"number":1,"started_at":"2026-12-25T02:00:01.000Z"}]},{"step":"load","needs":["fetch"],"status":"waiting","attempts":[]}])
S_N1_C   = S_N1 with "cancel_requested":true
D_N1_C   = DET(S_N1_C, H(YM2), 1, {}, [], VS, [Q_C(BOB, 2026-12-25T03:00:03.000Z)], W(report))
S_ST(k)  = {"space":"sandbox","workflow":"wide","run_id":"2026-12-20T00-00-0<k>Z_stat","status":"<status>","started_at":"2026-12-20T00:00:0<k>.000Z",
            "cancel_requested":false,"trigger":{"kind":"manual"},"started_by":BOB,"interval":{"start":"2026-12-04T00:00:00.000Z","end":"2026-12-05T00:00:00.000Z"},"workflow_version":1},
           with the status queued, running, needs_attention for k of 0 to 2
S_ST(k)_C = S_ST(k) with "cancel_requested":true
```

## The seed

**1 (A; CS1, CS2, CS3).** `Seed::new().entropy(0) == Seed::new()`. `Seed::new().entropy(5) != Seed::new()`. `Seed::new().entropy(5).entropy(7) == Seed::new().entropy(7)`. `CH.entropy(7) != CH`, and `CH.entropy(0) == CH`. `start(CH.entropy(u32::MAX))` is `Ok`, and its snapshot equals that seed. `start(CH)`: the snapshot equals `CH`.

## Callers

The four requests of a member of `sandbox`, each of which is answered 200 in a stub of `ALL = SIX.run(R_B)`:

```text
F1 = run_start   {"space":"sandbox","workflow":"typed"}
F2 = run_rerun   ref(B) with "from_step":"report"
F3 = run_resume  ref(ST(2).run_ref())
F4 = run_cancel  ref(ST(1).run_ref())
```

**2 (A; CC1, CG3).** `start(ALL)`. Each of `F1` to `F4` as the user id 1999 → `no_user(1999)`, and as the user id 0 → `no_user(0)`. As `dave` and as `alice` → `no_space("sandbox")`. The same four bodies with the space `ghost`, as `bob` and as `carol` → `no_space("ghost")`. As `erin` → `low(<command>, "sandbox")`. `run_cancel(bob, P)` in a stub of `ALL.run(R_P)` → `low("run_cancel", "team")`. Unchanged.

**3 (A; CC1, CC3).** `start(ALL)`: each of `F1` to `F4` as `bob`, in this order → the status 200. In a second stub of `ALL`: the four as `carol` → the status 200, and the body of `F1` is `{"run":S}` with `S` equal to `S_N4` but for `"started_by":CAROL`. In a stub of `ALL.run(R_P)`: `run_cancel(alice, P)` → 200, in the folder-managed space. The states are not compared in this case; cases 6, 20, 26 and 30 compare them.

**4 (A; CC2).** `start(ALL)`. As `erin`, each → `low(<command>, "sandbox")`: `run_start(erin, sandbox, ghost)`; `run_start(erin, sandbox, typed, {"ghost":1})`; `run_rerun(erin, NONE, only)`; `run_rerun(erin, B, ghost)`; `run_resume(erin, ST(3).run_ref())`; `run_cancel(erin, DEAD)`; `run_cancel(erin, ST(5).run_ref())`. As `dave`, the same seven → `no_space("sandbox")`. Unchanged.

**5 (A; CG2, CG3).** `start(ALL)`. Each body below → `refused(C, body)` with the status 400, as `bob` and as the user id 1999 alike. Unchanged.

```text
run_start    []
             {"space":"team"}
             {"space":"team","workflow":"portal-export","interval":{"start":"2026-12-24T02:00:00.000Z","end":"2026-12-25T02:00:00.000Z"}}
             {"space":"team","workflow":"portal-export","run_id":"2026-12-25T03-00-00Z_0000"}
             {"space":"team","workflow":"portal-export","from_step":"fetch"}
             {"space":"team","workflow":"portal-export","params":null}
             {"space":"team","workflow":"portal-export","params":{"region":null}}
             {"space":"team","workflow":"portal-export","params":{"region":["us"]}}
             {"space":"team","workflow":"portal-export","params":{"region":{"is":"us"}}}
             {"space":"team","workflow":"portal-export","params":{"Region":"us"}}
             {"space":"team","workflow":"portal-export","params":{"":"us"}}
             {"space":"sandbox","workflow":"typed","params":{"count":1e400}}
run_rerun    []
             {"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-05T00-00-00Z_base"}
             {"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-05T00-00-00Z_base","from_step":"report","params":{}}
             {"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-05T00-00-00Z_base","from_step":"on_failure.0"}
             {"space":"sandbox","workflow":"adhoc-report","run_id":"yesterday","from_step":"report"}
run_resume and run_cancel, each
             []
             {"space":"sandbox","workflow":"adhoc-report"}
             {"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-24T22-00-00Z_lost","step":"report"}
             {"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-24T22:00:00Z_lost"}
```

The prototype put every body through `decode_request`: each is refused.

## `run_start`

**6 (A; ST5 to ST8, ID1, ID2, ID5, CG6, CG7).** `start(CH)`. `run_start(bob, sandbox, adhoc-report)` → 200 `{"run":S_N1}`. Then `stub.snapshot() == CH.run(N1).entropy(1)`, `stub.snapshot().run_seed(&N1.run_ref()) == Some(&N1)` and `N1.step_states()` is empty. `show(bob, N1.run_ref())` → 200 `D_N1`; `show(erin, …)` → the same text. `list(erin, {"space":"sandbox"})` → 200 `{"runs":[S_N1]}`.

**7 (A; ST5, ST6, ST9, ID1, ID5, CS3).** `start(CH.entropy(942734))`, `clock.set(LATE)`. `run_start(alice, team, portal-export, {"region":"us"})` → 200 `{"run":S_N2}`: the run id has the second of the clock and the suffix `k7f2`, `started_at` and the interval have its milliseconds, and the workflow is paused and has a schedule. `show(alice, N2.run_ref())` → 200 `D_N2`. State: `CH.run(N2).entropy(942735)`, in which `portal-export` is still paused.

**8 (A; ST5, ST3).** `start(CH)`: `run_start(bob, sandbox, typed, {"count":250,"label":"plain"})` → 200 `{"run":S_N4}`, and `show(bob, N4.run_ref())` → 200 `D_N4`: `label` is overridden though its value is the default. State: `CH.run(N4).entropy(1)`. In a second stub of `CH`: `run_start(bob, sandbox, typed, {})` → 200 `{"run":S_N4}` and `show` → 200 `D_N4D`; state: `CH.run(N4D).entropy(1)`. In a third: `run_start(bob, sandbox, typed)`, without the member → the same two answers and the same state.

**9 (A; CC1, CC3, ID1, ID2, ID4).** `start(CH.unusable_run(&addr(sandbox, typed, I0)).unusable_run(&addr(team, adhoc-report, I0)))`, written `seed`. `run_start(bob, sandbox, adhoc-report)` → 200 `{"run":S_N1}`: the two marks, of another workflow and of another space, take nothing. `run_start(carol, system, prune)` → 200 `{"run":S_N3}`: an administrator without a grant, the next entropy, and a context without variables, so `show(carol, N3.run_ref())` → 200 `D_N3`. State: `seed.run(N1).run(N3).entropy(2)`.

**10 (A; ID1, ID2, CG6).** `seed = CH.unusable_run(&addr(sandbox, adhoc-report, I0)).run(X(1))`; `start(seed)`. `run_start(bob, sandbox, adhoc-report)` → 200 `{"run":S_N1(I2)}`. State: `seed.run(N1(I2)).entropy(3)`, and `stub.snapshot().run_seed(&X(1).run_ref()) == Some(&X(1))`. In a stub of `CH.run(X(0)).entropy(1679616)`, whose entropy gives the suffix `0000` again: → 200 `{"run":S_N1(I1)}`, and the state is that seed with `.run(N1(I1)).entropy(1679618)`.

**11 (A; ID3, CG3, ID1).** `N` is `RUN_ID_TRIES`. `full = CH` with `.run(X(k))` for every `k` below `N`; `start(full)`: `run_start(bob, sandbox, adhoc-report)` → the status 500, a body that reads as an `ErrorBody` with the code `internal`, and `form(message)`. Unchanged. `CH.entropy(7)` with `.run(X(k))` for `k` of 7 to `N + 6` → the same answer, unchanged. `CH` with `.run(X(k))` for `k` below `N - 1` → 200 `{"run":S_N1(i)}` with `i = RunId::new(T(0), N - 1)`, and the state is that seed with `.run(N1(i)).entropy(N)`. `CH` with `.unusable_run(&X(k).run_ref())` for every `k` below `N` → the status 500 and the code `internal`, unchanged.

**12 (A; ST2, ST1).** `start(ALL)`. `run_start(bob, sandbox, ghost)` → 404 naming `ghost`. `run_start(alice, team, adhoc-report)`, a workflow of another space → 404 naming `adhoc-report`. `run_start(bob, sandbox, ghost, {"extra":1})` → 404 naming `ghost`: before the parameters. Unchanged. Then `delete(bob, sandbox, adhoc-report)` → 200 and `before = stub.snapshot()`; `run_start(bob, sandbox, adhoc-report)` → 404 naming `adhoc-report`, as before, while `show(bob, B)` is 200 and `stub.snapshot().run_seed(&B) == Some(&R_B)` (016, B32).

**13 (A; ST3, ST1, CG3).** `start(CH.run(U(adhoc-report, 0, Running)).run(R_P))`. Each → 422 naming the parameter: `run_start(bob, sandbox, typed, {"ghost":true})`, `ghost`; `run_start(bob, sandbox, typed, {"count":"250"})`, `count`; `run_start(bob, sandbox, typed, {"label":5})`, `label`; `run_start(bob, sandbox, adhoc-report, {"extra":1})`, `extra`, for a workflow that declares no parameter and is at its limit: before the conflict. As `alice` in `team`: `{"region":"mars"}` → 422 naming `region`; `{"full_refresh":"yes"}` → 422 naming `full_refresh`; `{"region":5}` → 422 naming `region`; `{"ghost":"x"}` → 422 naming `ghost`. Unchanged.

**14 (A; LM2, CG3).** The default limit. `start(CH.run(U(adhoc-report, 0, Running)))`: `run_start(bob, sandbox, adhoc-report)` → 409 naming `adhoc-report`, and the snapshot equals the seed; then `run_start(bob, sandbox, typed)` → 200 `{"run":S_N4}`: a run of another workflow takes no place. `start(CH.run(U(adhoc-report, 0, Success)).run(U(adhoc-report, 1, Failed)).run(U(adhoc-report, 2, Cancelled)).run(U(wide, 0, Running)).run(R_P))`: `run_start(bob, sandbox, adhoc-report)` → 200 `{"run":S_N1}`.

**15 (A; LM2).** Two runs at once, no queue. `start(CH.run(U(pair, 0, Running)))`: `run_start(bob, sandbox, pair)` → 200 `{"run":S_NEW(pair, I0)}`. `start(CH.run(U(pair, 0, Running)).run(U(pair, 1, Running)).run(U(pair, 2, Success)))`: → 409 naming `pair`; unchanged.

**16 (A; LM2).** Two runs at once and a queue. `start(CH.run(U(wide, 0, Running)).run(U(wide, 1, Running)))`: `run_start(bob, sandbox, wide)` → 200 `{"run":S_NEW(wide, I0)}`. `start(CH.run(U(wide, 0, Running)).run(U(wide, 1, Running)).run(U(wide, 2, Queued)))`: → 409 naming `wide`; unchanged.

**17 (A; LM2, ID2, CG3).** The runs that the stub created. `start(CH)`: `run_start(bob, sandbox, adhoc-report)` → 200 `{"run":S_N1}`; again → 409 naming `adhoc-report`, and the snapshot is as before, with the entropy 1. `run_start(bob, sandbox, pair)` → 200 `{"run":S_NEW(pair, I1)}`; again → 200 `{"run":S_NEW(pair, I2)}`; again → 409 naming `pair`. `run_start(bob, sandbox, wide)` three times → 200 with the suffixes `0003`, `0004` and `0005`; a fourth → 409 naming `wide`. Then `stub.set_run(N1.status(Success).ended_at(ts("2026-12-25T03:00:30.000Z")))` is `Ok`, and `run_start(bob, sandbox, adhoc-report)` → 200 `{"run":S_N1(i)}` with the suffix `0006`: a finished run takes no place.

**18 (A; ST5; 016, B31).** `start(CH)`, `clock.set(T(100))`. `apply(bob, sandbox, YM2B)` → 200 with `accepted.version` 4. `run_start(bob, sandbox, adhoc-report)` → 200 `{"run":S_N5}`, and `show(bob, N5.run_ref())` → 200 `D_N5`, with the version 4 and the hash of `YM2B`. `stub.snapshot().run_seed(&N5.run_ref()) == Some(&N5)`.

**19 (A; ST9; 016, B33).** `start(CH)`. `pause(bob, sandbox, adhoc-report)` → 200. `before = stub.snapshot()`. `run_start(bob, sandbox, adhoc-report)` → 200 `{"run":S_N1}`. `stub.snapshot() == before.run(N1).entropy(1)`: the paused state is as the pause left it.

## `run_rerun`

`RS = CH.run(R_B).run(R_C)`.

**20 (A; RR7, RR6, RR8, CG6, CG7).** `start(RS)`. `run_rerun(carol, B, report)` → 200 `{"run":S_RR}`: the version 3 of today and not the version 2 of the base, the interval of the base, the trigger with the base and the step. `show(bob, RR.run_ref())` → 200 `D_RR`, with `run_attempt` 2. `show(bob, B)` is 200, and `stub.snapshot().run_seed(&B) == Some(&R_B)`. State: `RS.run(RR).entropy(1)`.

**21 (A; RR7, RR6).** After case 20, in the same stub: `stub.set_run(RR.status(Success).ended_at(T(8)))` is `Ok`; `clock.set(T(9))`. `run_rerun(bob, RR.run_ref(), report)` → 200 `{"run":S_RR2}`, and `show(bob, RR2.run_ref())` → 200 `D_RR2`, with `run_attempt` 3 and the interval of the first base. `stub.snapshot().run_seed(&RR2.run_ref()) == Some(&RR2)`.

**22 (A; RR7, CC3).** `start(CH.run(R_F))`. `run_rerun(alice, F, load)` → 200 `{"run":S_RP}`: a step that is not the first, in a folder-managed space, of a paused workflow. `stub.snapshot().run_seed(&F) == Some(&R_F)`. The parameters of the new run are not compared (RR8 is *shown*).

**23 (A; RR2, RR3, CG3).** `start(SIX.run(R_B))`. Each → 404 naming the run id of the request: `run_rerun(bob, NONE, only)`; `run_rerun(bob, DEAD, only)`, the unusable address; `run_rerun(bob, addr(sandbox, wide, B.run_id), only)`, the run id of a run of another workflow; `run_rerun(bob, addr(sandbox, pair, ST(3).run_ref().run_id), only)`. `run_rerun(alice, addr(team, portal-export, B.run_id), fetch)`, the run id of a run of another space → 404 naming that run id. Unchanged. Then `delete(bob, sandbox, adhoc-report)` → 200, and `run_rerun(bob, B, report)` → 404 naming `adhoc-report`.

**24 (A; RR4, RR1, CG3).** `start(RS.run(U(pair, 0, Running)))`. `run_rerun(bob, B, ghost)` → 422 naming `ghost`. `run_rerun(bob, C, publish)` → 422 naming `publish`: a step of the copy of the base that the accepted version has not. `run_rerun(bob, U(pair, 0, Running).run_ref(), ghost)` → 422 naming `ghost`: before the conflict of its base. Unchanged.

**25 (A; RR6, LM2, RR1, CG3).** `start(RS.run(U(pair, 0, Running)))`: `run_rerun(bob, U(pair, 0, Running).run_ref(), only)` → 409 naming the run id of the request. Unchanged. `start(RS.run(U(adhoc-report, 0, Running)))`: `run_rerun(bob, B, report)` → 409 naming `adhoc-report`: the limit. Unchanged.

## `run_resume`

`RQ = CH.run(R_L).run(R_P).run(R_E)`.

**26 (A; RE3, CC3, CG5, CG6, CG7).** `start(RQ)`, `clock.set(T(7))`. `run_resume(bob, L)` → 200 `{"run":S_L}`: the status is still `needs_attention`. `show(bob, L)` → 200 `D_L_R`. State: `RQ.run(R_L.request(Resume, "bob", T(7)))`.

**27 (A; RE4, CA3, CC3).** `start(RQ)`, `clock.set(T(9))`: `run_cancel(carol, L)` → 200 `{"run":S_L_C}`. `clock.set(T(11))`: `run_resume(bob, L)` → 200 `{"run":S_L_C}`. `show(bob, L)` → 200 `D_L_CR`. State: `RQ.run(R_L.request(Cancel, "carol", T(9)).request(Resume, "bob", T(11)))`.

**28 (A; RE5, CG3).** `start(SIX)`. `run_resume(bob, ST(k).run_ref())` for `k` of 0, 1, 3, 4 and 5 → 409 naming the run id. Unchanged. Then for `k` of 2 → 200 `{"run":S_ST(2)}`.

**29 (A; RE2, CG3; 016, B32).** `start(SIX.run(R_L))`. Each → 404 naming the run id of the request: `run_resume(bob, NONE)`; `run_resume(bob, DEAD)`; `run_resume(bob, addr(sandbox, wide, L.run_id))`; `run_resume(bob, addr(sandbox, ghost, L.run_id))`, a workflow that the seed does not know. Unchanged. Then `delete(bob, sandbox, wide)` → 200, and `run_resume(bob, ST(2).run_ref())` → 200: the run of a deleted workflow.

## `run_cancel`

**30 (A; CA3, CA4, CC3, CG5, CG6).** `start(RQ)`, `clock.set(T(9))`. `run_cancel(alice, P)` → 200 `{"run":S_P_C}`: the status is still `running`. `show(alice, P)` → 200 `D_P_C`. State: `RQ.run(R_P.request(Cancel, "alice", T(9)))`.

**31 (A; CA5, CG5).** After case 30, in the same stub: `before = stub.snapshot()`; `clock.set(T(20))`. `run_cancel(carol, P)` → 200 `{"run":S_P_C}`, and `run_cancel(alice, P)` → the same. As before: one request, of `alice`, at `T(9)`. `show(alice, P)` → 200 `D_P_C`.

**32 (A; CA3, CA6, CG3).** `start(SIX)`, `clock.set(T(9))`. `run_cancel(bob, ST(k).run_ref())` for `k` of 0, 1 and 2 → 200 `{"run":S_ST(k)_C}`. For `k` of 3, 4 and 5 → 409 naming the run id. State: `SIX` with `.run(ST(k).request(Cancel, "bob", T(9)))` for `k` of 0 to 2.

**33 (A; CA6, CG3).** `start(RQ)`. `run_cancel(bob, E)`, a finished run that has a cancel request → 409 naming its run id. Unchanged.

**34 (A; CA2, CG3; 016, B32).** `start(SIX.run(R_L))`. Each → 404 naming the run id of the request: `run_cancel(bob, NONE)`; `run_cancel(bob, DEAD)`; `run_cancel(bob, addr(sandbox, wide, L.run_id))`; `run_cancel(bob, addr(sandbox, ghost, L.run_id))`. Unchanged. Then `delete(bob, sandbox, wide)` → 200, and `run_cancel(bob, ST(1).run_ref())` → 200 `{"run":S_ST(1)_C}`.

## Every command

**35 (A; CS3; 154, V4).** `start(CH.entropy(5))`. `run_start(bob, sandbox, pair)` → 200. `second = Stub::new(stub.snapshot(), Arc::new(clock.clone()))` is `Ok`. `run_start(bob, sandbox, pair)` on `stub` and on `second` → two answers with the status 200 and equal bodies, whose run id has the suffix `0006`. `stub.snapshot() == second.snapshot()`.

**36 (A; CG7, CG8, CA3, LM2; 158, section 12).** `start(CH)`. `run_start(bob, sandbox, adhoc-report)` → 200 `{"run":S_N1}`. `clock.set(T(3))`: `run_cancel(bob, N1.run_ref())` → 200 `{"run":S_N1_C}`, and `show(bob, N1.run_ref())` → 200 `D_N1_C`: the run is still `queued`. `clock.set(T(1000))`: `show` → 200 `D_N1_C` again, and `list(bob, {"space":"sandbox","active":true})` → 200 `{"runs":[S_N1_C]}`: nothing happened. `call(bob, "run_log", ref(N1.run_ref()) with "step":"report")` → the status 404 and the code `not_found`. `run_start(bob, sandbox, adhoc-report)` → 409 naming `adhoc-report`: the run still takes its place. State: `CH.run(N1.request(Cancel, "bob", T(3))).entropy(1)`.

**37 (A; CG6; 154, Q10; 151, RG6).** `start(RQ.run(R_B))`, `before = stub.snapshot()`. After `run_start(bob, sandbox, typed)`, `run_resume(bob, L)`, `run_cancel(alice, P)`, each answered 200, and `run_rerun(alice, addr(team, portal-export, B.run_id), fetch)`, answered 404, the snapshot equals `before.run(N4D).run(R_L.request(Resume, "bob", T(0))).run(R_P.request(Cancel, "alice", T(0))).entropy(1)`: every record, text, paused state, variable and other run is as it was.

## On the socket

`sb`, `me`, `served` and `post(name, body)` are as in 154, `test-cases.md`, section “On the socket”: the stub is served with `Served::start(sb.socket(), SocketAccess::Owner, clock.clone(), Limits::default(), move || Commands::new(served_stub))`, the test keeps `stub`, and each case ends with `served.stop()`. `ME` is `{"kind":"user","name":"me"}`.

**38 (A; CG1, CC3, CG7).** `start(RQ.user(me, "me").grant(sandbox, "me", Member))`, served. `post("run_start", {"space":"sandbox","workflow":"typed"})` → 200 `{"run":S}` with `S` equal to `S_N4` but for `"started_by":ME`. `post("run_show", ref(N4.run_ref()))` → 200, and its `run` equals `S`. `post("run_cancel", ref(N4.run_ref()))` → 200 `{"run":S}` with `"cancel_requested":true`. `post("run_resume", ref(L))` → 200, and `stub.snapshot().run_seed(&L) == Some(&R_L.request(Resume, "me", T(0)))`. No answer has the status 503.

**39 (A; CG2, CC1, CG3).** `start(RQ.user(me, "me").grant(sandbox, "me", Reader))`, served: `post("run_start", {"space":"sandbox","workflow":"typed"})` → `low("run_start", "sandbox")`, and `post("run_cancel", {"space":"sandbox"})` → `refused(RunCancelRequest, body)`, with the status 400. `start(RQ.user(me, "me").administrator("me"))`, served: `post("run_start", {"space":"sandbox","workflow":"ghost"})` → 404 naming `ghost`; `post("run_start", {"space":"sandbox","workflow":"typed","params":{"count":"250"}})` → 422 naming `count`; `post("run_resume", ref(P))` → 409 naming the run id of `P`; `post("run_cancel", ref(E))` → 409 naming the run id of `E`. Unchanged. `start(Seed::new())`, served: each of the four with a body that reads → `no_user(me)`.

## Unit tests of the developer

**40 (U; UT1, CG1).** The walk over `COMMANDS` as `carol`: nineteen answers with the status 200, in the order of `SERVED`, none with 500 or 503; `SERVED` names every command of `COMMANDS` once. The list `NOT_SERVED` and the text `does not serve` stand nowhere in `crates/pero-api/src`.

**41 (U; UT3).** The search of the source as UT3 says: the list of files is the folder; `.now()` and `clock.now()` five times each, with the five places named in a comment; `parse(` twice, `check_bytes(` once; one `admit` line for every served command and one `.await` more, with no number written.

**42 (U; UT5).** Unit case 44 of 151 with its two new runs and the literals of UT5. The developer shows in `notes.md` that each of the three faults of UT5, put into `runs.rs` for a moment, fails this test.

**43 (U; CG2, CG4).** Each of the four commands with the body `[]` → `err(BadRequest, "the request of <name> is not valid: expected a JSON object")`, as `alice` and as the user id 1999, with the state unchanged. Through `Handle::handle` with typed requests: each of the four is complete at the first poll; the `Ok` value of a start equals `RunResponse { run: RunSummary::new(run.state(), run.context()) }` of the run that `snapshot().run_seed(…)` returns, and an `Err` has the code that the dispatch answers.

**44 (U; CG5).** With a clock that counts the calls of `now` and whose `sleep` and `sleep_until` panic: an accepted `run_start`, an accepted `run_rerun`, a recorded resume and a recorded cancel read it once each; a start that is answered `internal` reads it once; every refused call of cases 2, 4, 12, 13, 14, 23 to 25, 28, 29, 33 and 34, and a second cancel, read it never.

**45 (U; LM1).** The count, for seeds of runs of one workflow, as a table of (limit, `on_overlap`, statuses of the seeded runs, answer): (1, skip, `[queued]`, 409); (1, skip, `[needs_attention]`, 409); (1, queue, `[running]`, 200); (1, queue, `[queued]`, 200); (1, queue, `[running, needs_attention]`, 409); (2, skip, `[queued]`, 200); (2, skip, `[queued, needs_attention]`, 409); (3, skip, `[running, running]`, 200); (2, queue, `[needs_attention, needs_attention]`, 200); (2, queue, `[queued, queued, queued]`, 409); and with an unusable address beside each seed the answer is the same. The same table through `run_rerun` of a finished base of that workflow.

**46 (U; 5.5).** The twelve messages as literals, one request for each: M1 `the workflow ghost has no accepted version in the space sandbox`; M2 `the workflow wide of the space sandbox has no run 2026-12-10T00-00-00Z_none`, for the three commands and for the unusable address; M3 `the workflow typed has no parameter ghost`; M4 `the value of the parameter count of the workflow typed is refused: the value "250" does not match the parameter type number`, and for `region` of `portal-export` with `"mars"`: `… is refused: the value "mars" is not one of the choices ["eu","us"]`; M5 `the value of the parameter label of the workflow typed holds a NUL character`; M6 `the workflow adhoc-report has no step ghost`; M7 `the limit on parallel runs of the workflow adhoc-report refuses a new run`; M8, M9, M10 and M11 with the run id and the workflow of the request; M12 `no free run id for the workflow adhoc-report of the space sandbox after 16 tries`, with the number written by `RUN_ID_TRIES`.

**47 (U; ST3, ST4).** The order of the faults of one request for `typed` and for `portal-export`: `{"zeta":1,"alpha":1,"count":"x"}` names `alpha`; `{"label":5,"count":"x"}` names `count`; `{"label":"a\u0000b","count":"x"}` names `count`; `{"label":"a\u0000b"}` is `invalid` with M5, and the state is unchanged; `{"label":""}` and `{"count":2.5}` are accepted, and the context holds the values as they were sent. A NUL in a value of `region`, which is no choice, is M4.

**48 (U; RR5, RR8, RR4, RR1, ST8, ST10).** A base that is `queued` and one that is `needs_attention` → `conflict` with M8; a base that is `cancelled` or `success` without `ended_at` → 200; a base with `run_attempt` `u32::MAX` → M9, and with `u32::MAX - 1` → 200 with `run_attempt` `u32::MAX`. A rerun of `R_F`: `params` is `{"full_refresh":false,"region":"eu"}` and `overridden` is empty. A `from_step` that the accepted version has and the copy of the base has not → 200. A request without a record and without a run → M1; an unfinished base at a limit that is full → M8. `source_root` of the context of a started run and of a rerun is `None`, also when the record has one, and `step_states()` is empty. A seeded text that layer 1 refuses starts.

**49 (U; ID1 to ID4).** `entropy(u32::MAX)`: the first run has the suffix `41z3`, the snapshot has the entropy 0, and the next run the suffix `0000`. A mark and a run at the first three ids: the suffix `0003` and the entropy 4. After an answer `internal` the entropy is as before. `RUN_ID_TRIES` is 16.

**50 (U; RE4, CA1, CA5).** A second resume → 200, and the run has two resume requests with their two times. A cancel of a finished run with a cancel request → M11. A second cancel by another caller at another time → 200, and the one request is unchanged.

**51 (U; UT4).** Unit case 59 of 151 passes unchanged: `size_of::<SeedError>()` is below 128.

## Checks

**52 (C; all).** `scripts/check.sh` passes in the task worktree.

**53 (C; `spec.md`, sections 9 and 10).** `git diff --stat main...HEAD -- tests/acceptance` names only files under `tests/acceptance/tests/api_stub_run_changes/`. `git diff --stat main...HEAD -- Cargo.toml Cargo.lock tests/acceptance/Cargo.toml tests/acceptance/src crates/pero-api/Cargo.toml crates/pero-api/src/server crates/pero-api/src/client.rs crates/pero-api/src/cli.rs crates/pero-api/src/stub/check.rs crates/pero-api/src/stub/change.rs crates/pero-api/src/stub/folder.rs crates/pero-api/src/stub/reload.rs crates/pero-api/src/tests/server.rs crates/pero-api/src/tests/socket.rs crates/pero-api/src/tests/limits.rs crates/pero-api/src/tests/stub_log.rs crates/pero-api/src/tests/stub_reload.rs crates/pero crates/pero-contracts crates/pero-access crates/pero-workflow crates/pero-config crates/pero-state crates/pero-platform crates/pero-wrapper` prints nothing. `git diff main...HEAD -- crates/pero-api/src/tests.rs` adds one line, `mod stub_run_changes;`, and removes none.

**54 (C; FS2, FS3).** `grep -rnE "has no parameter|is refused:|holds a NUL|has no step|limit on parallel runs|base of a rerun|cannot be resumed|cannot be cancelled|no free run id" tests/acceptance/tests/api_stub_run_changes` prints no line and exits with the status 1; the status 2 fails the check. Its two controls: the same pattern over `crates/pero-api/src/stub/` prints at least nine lines, and `grep -rl "RUN_ID_TRIES" tests/acceptance/tests/api_stub_run_changes` names at least one file.

**55 (C; CG1, CG9, UT3; 154, M2 and X5).** `grep -rn "not_served\|does not serve" crates/pero-api/src` prints no line and exits with the status 1. `grep -rn "is visible to the caller\|needs the level\|no user has the user id" crates/pero-api/src/stub/` prints no line and exits with the status 1, and the same pattern over `crates/pero-access/src/` prints at least one. `ls crates/pero-api/src/stub/*.rs` names the files that the search of case 41 reads, no more and no fewer. After `cargo build -p pero`: `nm target/debug/pero | grep -c 'pero_api4stub'` prints `0`.

## Read by the code reviewer

**56 (R; CG4, CG5, CG9, D2, UT6; 151, case 56).** By reading the code of this task in the module of the stub: no `spawn`, no thread, no process, no file, no environment variable, no random number and no call of the `log` facade; each of the four commands calls `admit` once and reads and changes the state under one view of it, with every check before the first change; the clock is read in two places, after the checks; `RunState`, `RunContext` and `RunRequest` are still built in one place each, and a created run comes from `RunSeed::new`; no command parses a text; `not_served!` is gone; no public function of a builder is added; and the two doc comments say that every command is served.

**57 (R; FS1 to FS4).** By reading `tests/acceptance/tests/api_stub_run_changes/`: no text of `spec.md`, 5.5 stands there; `RUN_ID_TRIES` is always the constant; no case does what the third point of “What an acceptance case may check” lists; the answers are compared with the texts of this file and the recorded runs with builder values; and no file is taken from another target with `#[path]`.

**58 (R; UT1, UT2, UT3, UT5).** By reading `crates/pero-api/src/tests/stub.rs`, `stub_runs.rs`, `stub_run_changes.rs` and `tests.rs`: the list holds nineteen commands and no second list is left; the new tests await nothing but `Handle::handle` and `Commands::dispatch`, polled once, and open no socket; the search of the source writes no number of `.await`; and case 44 of 151 compares literals with the JSON of the answer for the three members of UT5.

## Integration

**59 (I; all).** In the task worktree: `scripts/check.sh` passes; `cargo test -p pero-acceptance --test api_stub_run_changes` passes three times in a row with the same list of tests; `cargo test -p pero-acceptance --test api_stub`, `--test api_stub_apply`, `--test api_stub_runs`, `--test api_stub_log`, `--test api_stub_reload`, `--test contracts_run_source_root` and `--test dashboard_ui` pass with their frozen files unchanged; and the end-to-end tests of the skeleton pass, the lightness budget among them.

## The cells, case by case

| Command | Effect and answer | `not_found` | `invalid` | `conflict` |
| --- | --- | --- | --- | --- |
| `run_start` | 6 to 11, 18, 19 | 12 | 13 | 14 to 17 |
| `run_rerun` | 20 to 22 | 23 | 24 | 25 |
| `run_resume` | 26, 27 | 29 | 28 | 28 |
| `run_cancel` | 30 to 32, 36 | 34 | 32 | 32, 33 |

A “none” cell is covered by a case that puts the command into the states in which a neighbouring command gives that code and sees another answer: a resume and a cancel of a run in each of the six statuses (28, 32).

## Statements and their cases

| Statement | Cases |
| --- | --- |
| FS1 to FS4 | 57; FS2 and FS3 also 54 |
| CS1 to CS3 | 1; CS3 also 7 and 35 |
| CG1 | 38, 40, 55 |
| CG2 | 5, 39, 43 |
| CG3 | the last assertion of every case that ends “Unchanged” |
| CG4 | 43, 56, and `call` of every case of kind A |
| CG5 | 26, 30, 31 for the times; 44 for the count |
| CG6 | 6, 10, 20, 26, 30, 37 |
| CG7 | 6, 20, 26, 36, 38 |
| CG8 | 36 |
| CG9 | 55, 56 |
| CC1 to CC3 | 2 and 3; 4; 3, 9, 22, 26, 27, 30, 38 |
| ID1 to ID5 | 6, 9 and 10; 6, 10 and 17; 11; 9; 6 and 7; 49 for what is shown of them |
| LM1 | 45 |
| LM2 | 14 to 17, 25, 36 |
| ST1 to ST4 | 12 and 13; 12; 8 and 13; 47 |
| ST5 to ST10 | 6 to 9 and 18; 6 and 7; 6; 6 and 48; 7 and 19; 48 |
| RR1 to RR8 | 24 and 25; 23; 23; 24; 48; 20, 21 and 25; 20 to 22; 48 |
| RE1 to RE5 | 28 and 29; 29; 26; 27 and 50; 28 |
| CA1 to CA6 | 32 to 34; 34; 27, 30, 32 and 36; 30; 31 and 50; 32 and 33 |
| 5.5 | 46 |
| UT1 to UT6 | 40; 58; 41; 51; 42; 56 |
| Sections 9 and 10 | 53 |
