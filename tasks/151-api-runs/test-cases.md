# 151-api-runs: test cases

Design iteration 3, which changes one thing: the member `source` of `SeedError::RunCopy` is a `Box` (`spec.md`, D19 and 5.4). Case 59 is new, a unit case for RU5 that stands after case 47, and case 9 got a sentence; no case of kind A changes what it does, and no line of the written acceptance tests has to change (`notes.md`, “Design 3”). Design iteration 2 resolved `design-review-1.md`: case 58 is new and stands with the cases of `run_list`, after case 30; cases 7, 12, 51, 52 and 56 got a sentence each; and `walk` has the bound of RL8. No case has a new number. The statement numbers refer to `spec.md`, section 6, and RU1 to RU5 to its section 8; “5.1” to “5.7” are sections of it. “154, V4” is a statement of 154; “013, B11” is a rule of the specification of 013, in the wording that 021 gave it.

Kinds:

- **A**: acceptance test, written in `tests/acceptance/tests/api_stub_runs/` from the specification, before development. The folder is one new test target, `api_stub_runs`, with a `main.rs` that lists its modules and with helpers and values of its own; Cargo finds it by its folder, and no manifest changes. Cases 1 to 7 call the builders and the seed alone, and cases 8 to 37 and case 58 call the stub in the test process. Cases 38 and 39 serve it on a socket through `Served`.
- **U**: unit test next to the code, written by the developer, in `crates/pero-api/src/tests/`.
- **C**: a command that the integration tester or the code reviewer runs in the task worktree; it changes no tracked file.
- **R**: read by the code reviewer in the local diff between main and the task branch.
- **I**: what the integration tester runs in the task worktree.

Counts: 40 A, 9 U, 5 C, 4 R, 1 I.

## What an acceptance case may check

`spec.md`, FS1 to FS4, in short. A case of kind A checks statements tagged *frozen* and nothing that only the model of the stub gives. It may rest on a statement tagged *default*, which `spec.md`, 5.7 keeps for the seeds of these cases.

- The message of a `run_show` that is answered `not_found` for a run is checked with `form` (below) and never compared with a text.
- No case writes the value of `RUN_LIST_SLACK`. A seed that is meant to lead to a cut answer, or to stay clear of one, is built from the constant, written `S` below.
- No case gives a stub a run of the list that ends RS10: every finished run has an `ended_at` and no other run has one; every `started_at` is in the second of its run id; every state is for a step or a hook command that the copy has; the attempts of a step are numbered from 1; `not_run`, `reused_from` and `retry_at` stand beside the status that they go with; and every parameter is declared by the copy. The builders are called with other values in cases 1 to 6, which give the result to no stub.
- No case calls `set_run` between two answers of a walk (RL8; 021, note 151.7).
- Two answers of the stub are compared with each other only where a rule says that they are equal: a stub and the stub made from its snapshot (154, V4: case 11), and a command of 154 or of 156 from the stub of a seed and from the stub of the same seed with runs (RG6: case 14). An answer of `run_list` or of `run_show` before and after something that changes nothing it reads is compared with the same text of this file both times.
- Where a case checks what a view holds, it compares the answer with a JSON text of this file (FS4). A case that is about which runs an answer holds compares the addresses alone.
- An error of a request that does not read is compared with what `decode_request` returns for the same body in the test, and never with a text.

Cases 40 to 47, of kind U, hold what these rules leave out.

## Safety and waiting

- No test of this target starts a process: `pero` is never started, and no test sends a signal.
- No test uses the network. The only socket is the Unix socket of a `Sandbox`, in its temporary folder, in cases 38 and 39.
- No test sleeps and none measures time. Time is a `ManualClock` that the test owns, and no case of this task moves it but case 33, for the `accepted_at` of an apply. Cases 1 to 37 and 58 wait for nothing: `call` polls the future of a call once and fails when it is pending (RG4), so none of them has a runtime and none can hang. Cases 38 and 39 wait only inside `Served::start`, `Served::stop` and `http_request`, which have the watchdog of the harness.
- Every walk is bounded: `walk` (below) fails when it has sent more requests than the scope of its request has addresses, plus one (RL8). So a stub that never ends a walk fails the test and does not hang it.
- No test depends on the user that runs it. Cases 1 to 37 and 58 name their callers by user ids of the seed. Cases 38 and 39 seed the user id of the test itself, whatever it is, the user id 0 included.
- The code of a test and the code of the stub write and read no file. A `Sandbox` is made in cases 38 and 39 only for its temporary folder and the path of its socket.
- No case depends on the time zone database of the machine: a seed and a copy are read with `pero_workflow::parse`, which looks no zone up, and the one text that a case applies, `YM2B` of 156, names no zone.
- No test has a value of a secret.

## Conventions

Those of 154 and 156, `test-cases.md`, written again in the helpers of this target:

- `T(n)` is `t0()` of the harness, `2026-12-25T03:00:00.000Z`, plus `n` seconds.
- A name such as `team`, `portal-export` or `fetch` stands for the value of its base type: a `SpaceName`, a `WorkflowName`, a `StepId`. `start(seed)` makes `clock = ManualClock::new(T(0))` and `stub = Stub::new(seed, Arc::new(clock.clone()))`, which must be `Ok`.
- `call(uid, name, body)` is `Commands::new(stub.clone()).dispatch(route("POST", &command_path(name)).unwrap(), &Caller::Local { uid }, body)`, polled once: a status and a body. A body is written as the JSON text that is sent; “no body” is zero bytes.
- “→ 200 `J`” means: the status is 200, and the body, read as JSON, equals the value of the text `J`. “Exactly” means that the bytes are equal.
- `err(code, message)` is `encode_error(&ApiError::new(code, message))`. `no_user(uid)` is `err(Unauthenticated, "no user has the user id <uid>")`. `no_space(s)` is `err(NotFound, "no space <s> is visible to the caller")`.
- The users, by user id: 1001 `alice`, 1002 `bob`, 1003 `carol`, 1004 `dave`, 1005 `erin`. 1999 and 0 are user ids that no seed has. A case names a caller by its name.
- **Unchanged** means `stub.snapshot() == seed`, with the seed that the stub was started from. Every case of kind A that starts a stub ends with this assertion unless it says what changed. **As before** means that the snapshot equals the one that the case took before the call.

New in this task:

- `ts(text)` is `text.parse::<Timestamp>().unwrap()`. `iv(a, b)` is `Interval::new(ts(a), ts(b)).unwrap()`. `id(text)` is `text.parse::<RunId>().unwrap()`. `key(text)` is `text.parse::<StepKey>().unwrap()`, for the command of a hook: `key("on_failure.0")`. `addr(space, workflow, run_id)` is the `RunRef` of the three.
- `ref(a)`, for an address `a`, is the JSON object `{"space":…,"workflow":…,"run_id":…}`.
- `list(uid, body)` is `call(uid, "run_list", body)`. `show(uid, a)` is `call(uid, "run_show", ref(a))`. Both fail the test when the status of the answer is none of 200, 400, 401, 404 and 413: the two commands have no other (`spec.md`, 5.6).
- `addrs(answer)` is the list of the addresses of the members of `runs` of a body that reads as `RunListResponse`. “→ runs `[a, b]`, next `c`” means: the status is 200, `addrs` is that list, and `next` is `ref(c)`. “No next” means that the body has no member `next`.
- `walk(uid, body)` sends `list(uid, body)` and then the same body with the member `after` set to the `next` of the answer before, until an answer has no `next`. It fails when an answer is not 200, and when it has sent more than `n + 1` requests, where `n` is the number of addresses of the seed that are in the scope of the request (`spec.md`, RL2 and RL8): those whose space is the `space` of the body or, without one, a space in which the caller has a level by the table of “Seeds”, and whose workflow is the `workflow` of the body when it names one. A `Seed` lists no addresses, so the helpers of this target keep, beside every seed that they build, the addresses that they gave it, the unusable ones among them. It returns the answers.
- `refused(C, body)` is `encode_error(&decode_request::<C>(body).unwrap_err())`, and the case asserts that its status is 400, or 413 where the case says so. The prototype put every such body of the cases through `decode_request`: each is refused (`notes.md`).
- `form(m)` holds for a message `m` when `m` is not empty, its first character is not an upper-case letter, it does not end with `.` and it holds no line break. “→ not found naming `v`” means: the status is 404, the body reads as an `ErrorBody` whose `error.code` is `not_found`, `form(error.message)` holds, and the message contains the text `v` (FS3).
- `json(x)` is `serde_json::to_value(x).unwrap()`. A document of a builder is compared as `json(run.state())`, `json(run.context())` and `json(&run.step_states())` with a text of “Values”.
- `S` is `RUN_LIST_SLACK` as a number. `x×n` is the mark `x` written `n` times.
- `ok(from, to)` is `AttemptSeed::new(1, ts(from)).ended_at(ts(to)).exit_code(0)`.
- The workflow commands of 154 and 156, written again in the helpers of this target: `apply(uid, space, yaml)` is `call(uid, "workflow_apply", {"space":…,"yaml":…})`, with the body written by `serde_json` so that the text is escaped; `delete(uid, space, workflow)`, `pause(…)`, `resume(…)` and `wshow(…)` are `call` with `workflow_delete`, `workflow_pause`, `workflow_resume` and `workflow_show` and the body `{"space":…,"workflow":…}`.
- `G(space)` is `RunSeed::new(&addr(space, portal-export, "2026-12-20T00-00-00Z_g001"), 1, ONE(portal-export), Queued, DAY).manual("alice")`: a sound run in the space that a case names. `unread(a)` is `RunSeed::new(&a, 1, UNREAD, Queued, DAY)`, a run whose copy does not read, and `misnamed(a)` is `RunSeed::new(&a, 1, YM3, Queued, DAY)`, a run whose copy names `prune`; no address of a case that uses them has that workflow.

## Seeds

Every seed is built through the functions of the seed and of the builders, never as a literal of a state document.

`EMPTY` is `Seed::new()`. `BASE` is the seed of that name of 154, `test-cases.md`, section “Seeds”, call for call. Its levels:

| | `team` (folder) | `sandbox` (API, child of `team`) | `archive` (folder) | `system` (API) |
| --- | --- | --- | --- | --- |
| `alice` | member | none | none | none |
| `bob` | reader | member | member | none |
| `carol` | administrator | administrator | administrator | administrator |
| `dave` | none | none | none | none |
| `erin` | none | reader | none | none |

The addresses and the intervals of the nine runs:

```text
E    = "2026-12-05T00-00-00Z_0000"                       N1 = id("2026-12-24T02-00-00Z_n1gh")
XR   = addr(team,    nightly-sync,  "2026-12-25T02-59-58Z_cccc")
Q1   = addr(sandbox, adhoc-report,  "2026-12-25T02-59-30Z_zzzz")
S1   = addr(system,  prune,         "2026-12-25T02-30-00Z_sys1")
PB   = addr(team,    portal-export, "2026-12-24T09-30-00Z_b0b0")
PA   = addr(team,    portal-export, "2026-12-09T02-00-01Z_aaaa")
E1   = addr(sandbox, adhoc-report,  E)
E2   = addr(sandbox, zeta-wf,       E)
E3   = addr(team,    alpha-wf,      E)
E4   = addr(team,    old-import,    E)
DEAD = addr(team,    portal-export, "2026-12-20T00-00-00Z_dead")     an address that is seeded as unusable
NONE = addr(team,    portal-export, "2026-12-10T00-00-00Z_none")     an address that no seed has

FIRST = iv("2026-12-08T02:00:00.000Z", "2026-12-09T02:00:00.000Z")
DAY   = iv("2026-12-23T02:00:00.000Z", "2026-12-24T02:00:00.000Z")
SYS   = iv("2026-12-24T02:30:00.000Z", "2026-12-25T02:30:00.000Z")
OLD   = iv("2026-12-04T00:00:00.000Z", "2026-12-05T00:00:00.000Z")
NOW_Q = iv("2026-12-25T02:59:30.000Z", "2026-12-25T02:59:30.000Z")
NOW_E = iv("2026-12-05T00:00:00.000Z", "2026-12-05T00:00:00.000Z")
API   = "https://portal.example/api"
LINUX = "linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51"
```

The nine runs. `R_XR` holds every member of the two views at once and is not a state that a daemon leaves (a resume request after a cancel request in a run that is `running`); the stub compares none of it (RS10), and FS4 is why it is seeded. The other eight are written as a daemon would write them.

```text
R_XR = RunSeed::new(&XR, 4, YMN, Running, DAY)
  .rerun("alice", &N1, &transform, 2)
  .started_at(ts("2026-12-25T02:59:58.250Z"))
  .default_param("full_refresh", ParamValue::Bool(false))
  .given_param("region", ParamValue::String("us"))
  .var("BUCKET", "exports")
  .request(Cancel, "alice", ts("2026-12-25T02:59:59.000Z"))
  .request(Resume, "carol", ts("2026-12-25T02:59:59.500Z"))
  .step(StepSeed::new(fetch, Reused).reused_from(&N1))
  .step(StepSeed::new(transform, WaitingForRetry)
      .retry_at(ts("2026-12-25T03:00:59.250Z"))
      .invocation("uv run transform.py", "/srv/pero/apps", "etl-1",
                  &[("PERO_PARAM_REGION", "us"), ("PERO_RUN_ATTEMPT", "2")])
      .attempt(AttemptSeed::new(1, ts("2026-12-25T02:59:58.500Z"))
          .ended_at(ts("2026-12-25T02:59:59.250Z")) .signal(9) .reason(Signal)
          .detail("killed by the signal 9") .process(5151, LINUX + ":9000001")))
  // no state for the step `load` and none for the hook

R_Q1 = RunSeed::new(&Q1, 3, YM2, Queued, NOW_Q)
  .manual("bob")
  .var("BUCKET", "scratch") .var("NOTE", "") .var("PORTAL_API_URL", API)

R_S1 = RunSeed::new(&S1, 1, YM3, Running, SYS)
  .step(StepSeed::new(prune, Running).attempt(AttemptSeed::new(1, ts("2026-12-25T02:30:01.000Z"))))

R_PB = RunSeed::new(&PB, 7, YML, Failed, DAY)
  .manual("alice")
  .started_at(ts("2026-12-24T09:30:00.100Z")) .ended_at(ts("2026-12-24T09:41:30.000Z"))
  .default_param("full_refresh", ParamValue::Bool(false))
  .given_param("region", ParamValue::String("us"))
  .var("BUCKET", "exports") .var("PORTAL_API_URL", API)
  .step(StepSeed::new(fetch, Failed)
      .attempt(AttemptSeed::new(1, ts("2026-12-24T09:30:01.000Z")).ended_at(ts("2026-12-24T09:40:01.000Z"))
          .signal(15) .reason(Timeout) .detail("the step ran longer than its timeout of 10m")))
  .step(StepSeed::new(load, NotRun).not_run(NotRunReason::StepFailed { step: fetch }))
  .step(StepSeed::new(key("on_failure.0"), Success)
      .attempt(ok("2026-12-24T09:40:02.000Z", "2026-12-24T09:41:29.000Z")))

R_PA = RunSeed::new(&PA, 7, YML, Failed, FIRST)
  .started_at(ts("2026-12-09T02:00:01.250Z")) .ended_at(ts("2026-12-09T02:04:10.000Z"))
  .default_param("full_refresh", ParamValue::Bool(false))
  .default_param("region", ParamValue::String("eu"))
  .var("BUCKET", "old-exports") .var("PORTAL_API_URL", API)
  .step(StepSeed::new(fetch, Success)
      .invocation("uv run fetch.py", "/srv/pero/apps/tasks/portal", "etl-1",
                  &[("PATH", "/usr/local/bin:/usr/bin:/bin"), ("PERO_RUN_ID", "2026-12-09T02-00-01Z_aaaa")])
      .attempt(ok("2026-12-09T02:00:02.000Z", "2026-12-09T02:02:00.000Z").process(4242, LINUX + ":8412345")))
  .step(StepSeed::new(load, Failed)
      .attempt(AttemptSeed::new(1, ts("2026-12-09T02:02:01.000Z")).ended_at(ts("2026-12-09T02:04:05.000Z"))
          .exit_code(3) .reason(ExitCode)))
  .step(StepSeed::new(key("on_failure.0"), Success)
      .attempt(ok("2026-12-09T02:04:06.000Z", "2026-12-09T02:04:09.500Z")))

R_E1 = RunSeed::new(&E1, 2, YM2A, Success, NOW_E)
  .manual("bob") .ended_at(ts("2026-12-05T00:05:00.000Z"))
  .step(StepSeed::new(report, Success).attempt(ok("2026-12-05T00:00:01.000Z", "2026-12-05T00:04:59.000Z")))

R_E2 = RunSeed::new(&E2, 1, ONE(zeta-wf), Cancelled, NOW_E)
  .manual("bob") .ended_at(ts("2026-12-05T00:01:00.000Z"))
  .request(Cancel, "bob", ts("2026-12-05T00:00:30.000Z"))
  .step(StepSeed::new(only, Failed)
      .attempt(AttemptSeed::new(1, ts("2026-12-05T00:00:01.000Z")).ended_at(ts("2026-12-05T00:00:31.000Z"))
          .signal(15) .reason(Stopped)))

R_E3 = RunSeed::new(&E3, 1, DAILY(alpha-wf), NeedsAttention, OLD)
  .step(StepSeed::new(only, Lost)
      .attempt(AttemptSeed::new(1, ts("2026-12-05T00:00:01.000Z")).ended_at(ts("2026-12-05T00:10:00.000Z"))
          .reason(Lost) .process(777, LINUX + ":1234")))

R_E4 = RunSeed::new(&E4, 2, DAILY(old-import), Success, OLD)
  .ended_at(ts("2026-12-05T00:02:00.000Z"))
  .step(StepSeed::new(only, Success).attempt(ok("2026-12-05T00:00:01.000Z", "2026-12-05T00:01:59.000Z")))

RUNS   = BASE.run(R_XR).run(R_Q1).run(R_S1).run(R_PB).run(R_PA).run(R_E1).run(R_E2).run(R_E3).run(R_E4)
RUNS_U = RUNS.unusable_run(&DEAD)
```

What `RUNS` gives, which the cases use. The list order is `XR`, `Q1`, `S1`, `PB`, `PA`, `E1`, `E2`, `E3`, `E4`: the four runs with the run id `E` stand in the order of their spaces and then of their workflows, which another order of the two would not give. Not finished: `XR`, `Q1`, `S1`, `E3`. The workflows `nightly-sync`, `zeta-wf`, `alpha-wf` and `old-import` have no record in `BASE`; `E1` started from the version 2 of `adhoc-report`, with another text than the record has; `portal-export` is paused in `BASE`.

| Caller | The runs it sees |
| --- | --- |
| `carol` | all nine |
| `bob` | all but `S1` |
| `alice` | `XR`, `PB`, `PA`, `E3`, `E4` |
| `erin` | `Q1`, `E1`, `E2` |
| `dave` | none |

The run `Q1` as a test moves it on (cases 12 and 39), and the runs that case 12 puts in place:

```text
Q1_RUN  = R_Q1.status(Running)
            .step(StepSeed::new(report, Running).attempt(AttemptSeed::new(1, ts("2026-12-25T03:00:01.000Z"))))
Q1_DONE = Q1_RUN.status(Success).ended_at(ts("2026-12-25T03:04:00.000Z"))
            .step(StepSeed::new(report, Success).attempt(ok("2026-12-25T03:00:01.000Z", "2026-12-25T03:03:59.000Z")))
Q1_C    = RunSeed::new(&Q1, 4, YM2C, Queued, NOW_Q).manual("bob")
NEW     = addr(team, portal-export, "2026-12-25T03-00-05Z_new1")
R_NEW   = RunSeed::new(&NEW, 7, YML, Queued, iv("2026-12-24T02:00:00.000Z", "2026-12-25T02:00:00.000Z")).manual("alice")
R_DEAD  = RunSeed::new(&DEAD, 7, YML, Success, iv("2026-12-18T02:00:00.000Z", "2026-12-19T02:00:00.000Z"))
            .manual("alice").ended_at(ts("2026-12-20T00:05:00.000Z"))
```

The lines, for the cases of the list. A line is a seed whose addresses are the neighbours of one history, stated by a text of marks:

```text
HIST    = Seed::new().user(1001, "alice").user(1003, "carol").administrator("carol")
            .space(team, Folder).grant(team, "alice", Reader)
Q       = ts("2026-12-01T01:00:00.000Z")
item(k) = addr(team, portal-export, RunId::new(Q minus k seconds, 0))
            item(0) is …/2026-12-01T01-00-00Z_0000, item(1) is …/2026-12-01T00-59-59Z_0000: item(k + 1) follows item(k)
LINE_IV = iv("2026-11-30T00:00:00.000Z", "2026-12-01T00:00:00.000Z")
LINE(marks) = HIST, and for the mark number k of the text, counted from 0:
   u        .unusable_run(&item(k))
   q, a, n  .run(RunSeed::new(&item(k), 1, DAILY(portal-export), Queued | Running | NeedsAttention, LINE_IV).manual("alice"))
   r, f, c  the same with Success | Failed | Cancelled, and .ended_at(ts("2026-12-01T02:00:00.000Z"))
```

The families, for a limit `L`, with what the first answers of `list(alice, {"limit":L})` are by RL6. The prototype checked each for the limits 1 to 5 with the slack of today (`notes.md`):

| Name | Marks | First answer | Then, with `after` set to that `next` |
| --- | --- | --- | --- |
| `NONE(L)` | `u×(L+1+S)`, `r` | no run, next `item(L+S)` | runs `[item(L+1+S)]`, no next |
| `AHEAD(L)` | `r×L`, `u×(S+1)`, `r` | the `L` runs `item(0)` to `item(L-1)`, next `item(L+S)`, which is not the last of them | runs `[item(L+S+1)]`, no next |
| `LAST(L)`, `L` ≥ 2 | `r`, `u×(S+1)`, `r×(L-1)`, `r` | `L` runs, `item(0)` and `item(S+2)` to `item(S+L)`, next `item(L+S)`, which is the last of them | runs `[item(L+S+1)]`, no next |
| `PARTIAL(L)`, `L` ≥ 2 | `r`, `u×(L+S)`, `r` | runs `[item(0)]`, fewer than `L`, next `item(L+S)` | runs `[item(L+S+1)]`, no next |
| `SLACK(L)` | `u×S`, `r×(L+1)` | the `L` runs `item(S)` to `item(S+L-1)`, next `item(S+L-1)`: full, not cut | runs `[item(S+L)]`, no next |
| `EDGE(L)` | `r×L`, `u×(S+1)` | the `L` runs, no next: the window ends at the last address | |
| `GONE(L)` | `r×L`, `u×(S+2)` | the `L` runs, next `item(L+S)` | no run, no next |

`ACT` is `LINE("rfcr" + "a" + u×(S+2) + "q")`, and `QUIET` is `LINE("a" + r×(S+5) + "q")`. `MANY` is `LINE(r×501)`. `SIX` is `LINE("qanrfc")`.

The seed of case 58, for the scope of a request: `RUNS` with two groups of unusable addresses between its runs.

```text
far(k)  = addr(system, prune,        RunId::new(ts("2026-12-25T00:00:00.000Z") minus k seconds, 0))
            far(0) is system/prune/2026-12-25T00-00-00Z_0000, far(1) is …/2026-12-24T23-59-59Z_0000
near(k) = addr(team,   nightly-sync, RunId::new(ts("2026-12-15T00:00:00.000Z") minus k seconds, 0))
            near(0) is team/nightly-sync/2026-12-15T00-00-00Z_0000, near(1) is …/2026-12-14T23-59-59Z_0000
OUT     = RUNS, and .unusable_run(&far(k)) for k of 0 to S, and .unusable_run(&near(k)) for k of 0 to S + 1
```

The list order of `OUT` is `XR`, `Q1`, `S1`, `far(0)` to `far(S)`, `PB`, `near(0)` to `near(S + 1)`, `PA`, `E1`, `E2`, `E3`, `E4`, for every value of the constant below 50 000. `far` is in `system`, where only `carol` has a level. `near` is in `team`, in the workflow of `XR`, which is not the workflow of `PB`, `PA`, `E3` or `E4`. There are `S + 1` of the first and `S + 2` of the second: with the limit 1 the window is `S + 2` addresses, so `S + 1` unusable addresses behind a run fill it, and `S + 2` fill it alone.

## Values

Every text below was written by the prototype of this design (`notes.md`), and every workflow text was put through `pero_workflow::parse` and `pero_workflow::check_bytes` there: each but `UNREAD` reads and has no finding of layer 1.

`YML`, `YM2`, `YM3`, `AW`, `AA`, `AS` and `PP` are the texts of those names of 154, `test-cases.md`, section “Values”, byte for byte. `YM2B` is the text of that name of 156, `test-cases.md`, byte for byte.

`YMN`, 481 bytes, `sha256:2ed0e6f9d8ef27eb0c0abaa8addec67f317dd513564c1ff242fd4e5088fb11ef`, as the JSON string that holds it:

```json
"format: 1\nname: nightly-sync\nparams:\n  full_refresh:\n    type: bool\n    default: false\n  region:\n    type: choice\n    choices: [eu, us]\n    default: eu\nschedule:\n  cron: \"0 2 * * *\"\n  timezone: UTC\ndefaults:\n  timeout: 10m\n  retries: {attempts: 3, delay: 1m}\nsteps:\n  - id: fetch\n    run: uv run fetch.py\n  - id: transform\n    needs: [fetch]\n    run: uv run transform.py\n  - id: load\n    needs: [fetch, transform]\n    run: uv run load.py\non_failure:\n  - run: ./quarantine_files.sh\n"
```

`YM2A`, 101 bytes, `sha256:f5631c9d8dae264d28c11d1df4c00809698cf0210e4fb9b32518b894209ab924`: the text of `adhoc-report` before its version 3:

```json
"format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py --draft\n    timeout: 5m\n"
```

`YM2C`, 172 bytes, `sha256:9ca82295d49e35a26082f7e0a4125cf20e3403f3b29497ebe3fa74024697a51a`: `adhoc-report` with a second step:

```json
"format: 1\nname: adhoc-report\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n  - id: publish\n    needs: [report]\n    run: uv run publish.py\n    timeout: 5m\n"
```

`DAILY(name)` is the text `"format: 1\nname: <name>\nschedule:\n  cron: \"0 0 * * *\"\n  timezone: UTC\nsteps:\n  - id: only\n    run: echo\n    timeout: 1m\n"`. `DAILY(alpha-wf)` has 121 bytes and the hash `sha256:e3226258804a7b9dbcd9e04de494fcbcbf00fa5e69d291b629a1b4aa13d8f20f`; `DAILY(old-import)` 123 bytes and `sha256:48506b46b95641ef4c9d2e9eefa3028c1ab01709c500871e2f8b09dc4f4569db`; `DAILY(portal-export)` 126 bytes and `sha256:109097f7d4df18c52660037edef424cb020e9b27035ff82b6380c25ffbe714a2`.

`ONE(name)` is the text `"format: 1\nname: <name>\nsteps:\n  - id: only\n    run: echo\n    timeout: 1m\n"`. `ONE(zeta-wf)` has 74 bytes and the hash `sha256:deb283fca55e724a295342aff94c180c9fe5a761bae8942af9c88a331a52897e`; `ONE(ghost-wf)` 75 bytes and `sha256:5c89b3864e3da426b620fd346ec2674ae3909b932b595aae78b9206cbc377b3d`.

`UNREAD` is the text `"format: 1\nname: portal-export\nsteps: [\n"`, which `pero_workflow::parse` refuses.

`S_XR`, the summary of `XR`:

```json
{"space":"team","workflow":"nightly-sync","run_id":"2026-12-25T02-59-58Z_cccc","status":"running","started_at":"2026-12-25T02:59:58.250Z","cancel_requested":true,"trigger":{"kind":"rerun","based_on":"2026-12-24T02-00-00Z_n1gh","from_step":"transform"},"started_by":{"kind":"user","name":"alice"},"interval":{"start":"2026-12-23T02:00:00.000Z","end":"2026-12-24T02:00:00.000Z"},"workflow_version":4}
```

`S_Q1`, the summary of `Q1`:

```json
{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-25T02-59-30Z_zzzz","status":"queued","started_at":"2026-12-25T02:59:30.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"bob"},"interval":{"start":"2026-12-25T02:59:30.000Z","end":"2026-12-25T02:59:30.000Z"},"workflow_version":3}
```

`D_XR`, the detail of `XR`:

```json
{"run":{"space":"team","workflow":"nightly-sync","run_id":"2026-12-25T02-59-58Z_cccc","status":"running","started_at":"2026-12-25T02:59:58.250Z","cancel_requested":true,"trigger":{"kind":"rerun","based_on":"2026-12-24T02-00-00Z_n1gh","from_step":"transform"},"started_by":{"kind":"user","name":"alice"},"interval":{"start":"2026-12-23T02:00:00.000Z","end":"2026-12-24T02:00:00.000Z"},"workflow_version":4},"workflow_hash":"sha256:2ed0e6f9d8ef27eb0c0abaa8addec67f317dd513564c1ff242fd4e5088fb11ef","run_attempt":2,"params":{"full_refresh":false,"region":"us"},"overridden":["region"],"vars":{"BUCKET":"exports"},"requests":[{"kind":"cancel","by":{"kind":"user","name":"alice"},"at":"2026-12-25T02:59:59.000Z"},{"kind":"resume","by":{"kind":"user","name":"carol"},"at":"2026-12-25T02:59:59.500Z"}],"steps":[{"step":"fetch","needs":[],"status":"reused","reused_from":"2026-12-24T02-00-00Z_n1gh","attempts":[]},{"step":"transform","needs":["fetch"],"status":"waiting_for_retry","retry_at":"2026-12-25T03:00:59.250Z","invocation":{"command":"uv run transform.py","workdir":"/srv/pero/apps","machine":"etl-1","env":{"PERO_PARAM_REGION":"us","PERO_RUN_ATTEMPT":"2"}},"attempts":[{"number":1,"started_at":"2026-12-25T02:59:58.500Z","ended_at":"2026-12-25T02:59:59.250Z","signal":9,"reason":"signal","detail":"killed by the signal 9","process":{"pid":5151,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:9000001"}}]},{"step":"load","needs":["fetch","transform"],"status":"waiting","attempts":[]}]}
```

`D_Q1`, the detail of `Q1`:

```json
{"run":{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-25T02-59-30Z_zzzz","status":"queued","started_at":"2026-12-25T02:59:30.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"bob"},"interval":{"start":"2026-12-25T02:59:30.000Z","end":"2026-12-25T02:59:30.000Z"},"workflow_version":3},"workflow_hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","run_attempt":1,"params":{},"overridden":[],"vars":{"BUCKET":"scratch","NOTE":"","PORTAL_API_URL":"https://portal.example/api"},"requests":[],"steps":[{"step":"report","needs":[],"status":"waiting","attempts":[]}]}
```

The other summaries and details, and the documents that the builders give. Each is one JSON text on one line, as the prototype printed it.

`S_S1`, the summary of `S1`:

```json
{"space":"system","workflow":"prune","run_id":"2026-12-25T02-30-00Z_sys1","status":"running","started_at":"2026-12-25T02:30:00.000Z","cancel_requested":false,"trigger":{"kind":"schedule","scheduled_for":"2026-12-25T02:30:00.000Z"},"started_by":{"kind":"daemon"},"interval":{"start":"2026-12-24T02:30:00.000Z","end":"2026-12-25T02:30:00.000Z"},"workflow_version":1}
```

`S_PB`, the summary of `PB`:

```json
{"space":"team","workflow":"portal-export","run_id":"2026-12-24T09-30-00Z_b0b0","status":"failed","started_at":"2026-12-24T09:30:00.100Z","ended_at":"2026-12-24T09:41:30.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"alice"},"interval":{"start":"2026-12-23T02:00:00.000Z","end":"2026-12-24T02:00:00.000Z"},"workflow_version":7}
```

`S_PA`, the summary of `PA`:

```json
{"space":"team","workflow":"portal-export","run_id":"2026-12-09T02-00-01Z_aaaa","status":"failed","started_at":"2026-12-09T02:00:01.250Z","ended_at":"2026-12-09T02:04:10.000Z","cancel_requested":false,"trigger":{"kind":"schedule","scheduled_for":"2026-12-09T02:00:00.000Z"},"started_by":{"kind":"daemon"},"interval":{"start":"2026-12-08T02:00:00.000Z","end":"2026-12-09T02:00:00.000Z"},"workflow_version":7}
```

`S_E1`, the summary of `E1`:

```json
{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-05T00-00-00Z_0000","status":"success","started_at":"2026-12-05T00:00:00.000Z","ended_at":"2026-12-05T00:05:00.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"bob"},"interval":{"start":"2026-12-05T00:00:00.000Z","end":"2026-12-05T00:00:00.000Z"},"workflow_version":2}
```

`S_E2`, the summary of `E2`:

```json
{"space":"sandbox","workflow":"zeta-wf","run_id":"2026-12-05T00-00-00Z_0000","status":"cancelled","started_at":"2026-12-05T00:00:00.000Z","ended_at":"2026-12-05T00:01:00.000Z","cancel_requested":true,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"bob"},"interval":{"start":"2026-12-05T00:00:00.000Z","end":"2026-12-05T00:00:00.000Z"},"workflow_version":1}
```

`S_E3`, the summary of `E3`:

```json
{"space":"team","workflow":"alpha-wf","run_id":"2026-12-05T00-00-00Z_0000","status":"needs_attention","started_at":"2026-12-05T00:00:00.000Z","cancel_requested":false,"trigger":{"kind":"schedule","scheduled_for":"2026-12-05T00:00:00.000Z"},"started_by":{"kind":"daemon"},"interval":{"start":"2026-12-04T00:00:00.000Z","end":"2026-12-05T00:00:00.000Z"},"workflow_version":1}
```

`S_E4`, the summary of `E4`:

```json
{"space":"team","workflow":"old-import","run_id":"2026-12-05T00-00-00Z_0000","status":"success","started_at":"2026-12-05T00:00:00.000Z","ended_at":"2026-12-05T00:02:00.000Z","cancel_requested":false,"trigger":{"kind":"schedule","scheduled_for":"2026-12-05T00:00:00.000Z"},"started_by":{"kind":"daemon"},"interval":{"start":"2026-12-04T00:00:00.000Z","end":"2026-12-05T00:00:00.000Z"},"workflow_version":2}
```

`S_Q1_RUN`, the summary of `Q1_RUN`:

```json
{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-25T02-59-30Z_zzzz","status":"running","started_at":"2026-12-25T02:59:30.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"bob"},"interval":{"start":"2026-12-25T02:59:30.000Z","end":"2026-12-25T02:59:30.000Z"},"workflow_version":3}
```

`D_S1`, the detail of `S1`:

```json
{"run":{"space":"system","workflow":"prune","run_id":"2026-12-25T02-30-00Z_sys1","status":"running","started_at":"2026-12-25T02:30:00.000Z","cancel_requested":false,"trigger":{"kind":"schedule","scheduled_for":"2026-12-25T02:30:00.000Z"},"started_by":{"kind":"daemon"},"interval":{"start":"2026-12-24T02:30:00.000Z","end":"2026-12-25T02:30:00.000Z"},"workflow_version":1},"workflow_hash":"sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a","run_attempt":1,"params":{},"overridden":[],"vars":{},"requests":[],"steps":[{"step":"prune","needs":[],"status":"running","attempts":[{"number":1,"started_at":"2026-12-25T02:30:01.000Z"}]}]}
```

`D_PB`, the detail of `PB`:

```json
{"run":{"space":"team","workflow":"portal-export","run_id":"2026-12-24T09-30-00Z_b0b0","status":"failed","started_at":"2026-12-24T09:30:00.100Z","ended_at":"2026-12-24T09:41:30.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"alice"},"interval":{"start":"2026-12-23T02:00:00.000Z","end":"2026-12-24T02:00:00.000Z"},"workflow_version":7},"workflow_hash":"sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f","run_attempt":1,"params":{"full_refresh":false,"region":"us"},"overridden":["region"],"vars":{"BUCKET":"exports","PORTAL_API_URL":"https://portal.example/api"},"requests":[],"steps":[{"step":"fetch","needs":[],"status":"failed","attempts":[{"number":1,"started_at":"2026-12-24T09:30:01.000Z","ended_at":"2026-12-24T09:40:01.000Z","signal":15,"reason":"timeout","detail":"the step ran longer than its timeout of 10m"}]},{"step":"load","needs":["fetch"],"status":"not_run","not_run":{"kind":"step_failed","step":"fetch"},"attempts":[]},{"step":"on_failure.0","needs":[],"status":"success","attempts":[{"number":1,"started_at":"2026-12-24T09:40:02.000Z","ended_at":"2026-12-24T09:41:29.000Z","exit_code":0}]}]}
```

`D_PA`, the detail of `PA`:

```json
{"run":{"space":"team","workflow":"portal-export","run_id":"2026-12-09T02-00-01Z_aaaa","status":"failed","started_at":"2026-12-09T02:00:01.250Z","ended_at":"2026-12-09T02:04:10.000Z","cancel_requested":false,"trigger":{"kind":"schedule","scheduled_for":"2026-12-09T02:00:00.000Z"},"started_by":{"kind":"daemon"},"interval":{"start":"2026-12-08T02:00:00.000Z","end":"2026-12-09T02:00:00.000Z"},"workflow_version":7},"workflow_hash":"sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f","run_attempt":1,"params":{"full_refresh":false,"region":"eu"},"overridden":[],"vars":{"BUCKET":"old-exports","PORTAL_API_URL":"https://portal.example/api"},"requests":[],"steps":[{"step":"fetch","needs":[],"status":"success","invocation":{"command":"uv run fetch.py","workdir":"/srv/pero/apps/tasks/portal","machine":"etl-1","env":{"PATH":"/usr/local/bin:/usr/bin:/bin","PERO_RUN_ID":"2026-12-09T02-00-01Z_aaaa"}},"attempts":[{"number":1,"started_at":"2026-12-09T02:00:02.000Z","ended_at":"2026-12-09T02:02:00.000Z","exit_code":0,"process":{"pid":4242,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345"}}]},{"step":"load","needs":["fetch"],"status":"failed","attempts":[{"number":1,"started_at":"2026-12-09T02:02:01.000Z","ended_at":"2026-12-09T02:04:05.000Z","exit_code":3,"reason":"exit_code"}]},{"step":"on_failure.0","needs":[],"status":"success","attempts":[{"number":1,"started_at":"2026-12-09T02:04:06.000Z","ended_at":"2026-12-09T02:04:09.500Z","exit_code":0}]}]}
```

`D_E1`, the detail of `E1`:

```json
{"run":{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-05T00-00-00Z_0000","status":"success","started_at":"2026-12-05T00:00:00.000Z","ended_at":"2026-12-05T00:05:00.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"bob"},"interval":{"start":"2026-12-05T00:00:00.000Z","end":"2026-12-05T00:00:00.000Z"},"workflow_version":2},"workflow_hash":"sha256:f5631c9d8dae264d28c11d1df4c00809698cf0210e4fb9b32518b894209ab924","run_attempt":1,"params":{},"overridden":[],"vars":{},"requests":[],"steps":[{"step":"report","needs":[],"status":"success","attempts":[{"number":1,"started_at":"2026-12-05T00:00:01.000Z","ended_at":"2026-12-05T00:04:59.000Z","exit_code":0}]}]}
```

`D_E2`, the detail of `E2`:

```json
{"run":{"space":"sandbox","workflow":"zeta-wf","run_id":"2026-12-05T00-00-00Z_0000","status":"cancelled","started_at":"2026-12-05T00:00:00.000Z","ended_at":"2026-12-05T00:01:00.000Z","cancel_requested":true,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"bob"},"interval":{"start":"2026-12-05T00:00:00.000Z","end":"2026-12-05T00:00:00.000Z"},"workflow_version":1},"workflow_hash":"sha256:deb283fca55e724a295342aff94c180c9fe5a761bae8942af9c88a331a52897e","run_attempt":1,"params":{},"overridden":[],"vars":{},"requests":[{"kind":"cancel","by":{"kind":"user","name":"bob"},"at":"2026-12-05T00:00:30.000Z"}],"steps":[{"step":"only","needs":[],"status":"failed","attempts":[{"number":1,"started_at":"2026-12-05T00:00:01.000Z","ended_at":"2026-12-05T00:00:31.000Z","signal":15,"reason":"stopped"}]}]}
```

`D_E3`, the detail of `E3`:

```json
{"run":{"space":"team","workflow":"alpha-wf","run_id":"2026-12-05T00-00-00Z_0000","status":"needs_attention","started_at":"2026-12-05T00:00:00.000Z","cancel_requested":false,"trigger":{"kind":"schedule","scheduled_for":"2026-12-05T00:00:00.000Z"},"started_by":{"kind":"daemon"},"interval":{"start":"2026-12-04T00:00:00.000Z","end":"2026-12-05T00:00:00.000Z"},"workflow_version":1},"workflow_hash":"sha256:e3226258804a7b9dbcd9e04de494fcbcbf00fa5e69d291b629a1b4aa13d8f20f","run_attempt":1,"params":{},"overridden":[],"vars":{},"requests":[],"steps":[{"step":"only","needs":[],"status":"lost","attempts":[{"number":1,"started_at":"2026-12-05T00:00:01.000Z","ended_at":"2026-12-05T00:10:00.000Z","reason":"lost","process":{"pid":777,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:1234"}}]}]}
```

`D_E4`, the detail of `E4`:

```json
{"run":{"space":"team","workflow":"old-import","run_id":"2026-12-05T00-00-00Z_0000","status":"success","started_at":"2026-12-05T00:00:00.000Z","ended_at":"2026-12-05T00:02:00.000Z","cancel_requested":false,"trigger":{"kind":"schedule","scheduled_for":"2026-12-05T00:00:00.000Z"},"started_by":{"kind":"daemon"},"interval":{"start":"2026-12-04T00:00:00.000Z","end":"2026-12-05T00:00:00.000Z"},"workflow_version":2},"workflow_hash":"sha256:48506b46b95641ef4c9d2e9eefa3028c1ab01709c500871e2f8b09dc4f4569db","run_attempt":1,"params":{},"overridden":[],"vars":{},"requests":[],"steps":[{"step":"only","needs":[],"status":"success","attempts":[{"number":1,"started_at":"2026-12-05T00:00:01.000Z","ended_at":"2026-12-05T00:01:59.000Z","exit_code":0}]}]}
```

`D_Q1_RUN`, the detail of `Q1_RUN`:

```json
{"run":{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-25T02-59-30Z_zzzz","status":"running","started_at":"2026-12-25T02:59:30.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"bob"},"interval":{"start":"2026-12-25T02:59:30.000Z","end":"2026-12-25T02:59:30.000Z"},"workflow_version":3},"workflow_hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","run_attempt":1,"params":{},"overridden":[],"vars":{"BUCKET":"scratch","NOTE":"","PORTAL_API_URL":"https://portal.example/api"},"requests":[],"steps":[{"step":"report","needs":[],"status":"running","attempts":[{"number":1,"started_at":"2026-12-25T03:00:01.000Z"}]}]}
```

`D_Q1_DONE`, the detail of `Q1_DONE`:

```json
{"run":{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-25T02-59-30Z_zzzz","status":"success","started_at":"2026-12-25T02:59:30.000Z","ended_at":"2026-12-25T03:04:00.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"bob"},"interval":{"start":"2026-12-25T02:59:30.000Z","end":"2026-12-25T02:59:30.000Z"},"workflow_version":3},"workflow_hash":"sha256:87a146f07a8fb4d32e85b3f379d7dd81d85d6aaf9f18aae2b84aa667f375cd3f","run_attempt":1,"params":{},"overridden":[],"vars":{"BUCKET":"scratch","NOTE":"","PORTAL_API_URL":"https://portal.example/api"},"requests":[],"steps":[{"step":"report","needs":[],"status":"success","attempts":[{"number":1,"started_at":"2026-12-25T03:00:01.000Z","ended_at":"2026-12-25T03:03:59.000Z","exit_code":0}]}]}
```

`D_Q1_C`, the detail of `Q1_C`:

```json
{"run":{"space":"sandbox","workflow":"adhoc-report","run_id":"2026-12-25T02-59-30Z_zzzz","status":"queued","started_at":"2026-12-25T02:59:30.000Z","cancel_requested":false,"trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"bob"},"interval":{"start":"2026-12-25T02:59:30.000Z","end":"2026-12-25T02:59:30.000Z"},"workflow_version":4},"workflow_hash":"sha256:9ca82295d49e35a26082f7e0a4125cf20e3403f3b29497ebe3fa74024697a51a","run_attempt":1,"params":{},"overridden":[],"vars":{},"requests":[],"steps":[{"step":"report","needs":[],"status":"waiting","attempts":[]},{"step":"publish","needs":["report"],"status":"waiting","attempts":[]}]}
```

`RS_XR`, the run state of `R_XR`, which is `json(R_XR.state())`:

```json
{"format":1,"run_id":"2026-12-25T02-59-58Z_cccc","space":"team","workflow":"nightly-sync","status":"running","started_at":"2026-12-25T02:59:58.250Z","requests":[{"kind":"cancel","by":{"kind":"user","name":"alice"},"at":"2026-12-25T02:59:59.000Z"},{"kind":"resume","by":{"kind":"user","name":"carol"},"at":"2026-12-25T02:59:59.500Z"}]}
```

`RC_XR`, the run context of `R_XR`, which is `json(R_XR.context())`:

```json
{"format":1,"run_id":"2026-12-25T02-59-58Z_cccc","space":"team","workflow":"nightly-sync","workflow_version":4,"workflow_hash":"sha256:2ed0e6f9d8ef27eb0c0abaa8addec67f317dd513564c1ff242fd4e5088fb11ef","trigger":{"kind":"rerun","based_on":"2026-12-24T02-00-00Z_n1gh","from_step":"transform"},"started_by":{"kind":"user","name":"alice"},"started_at":"2026-12-25T02:59:58.250Z","interval":{"start":"2026-12-23T02:00:00.000Z","end":"2026-12-24T02:00:00.000Z"},"run_attempt":2,"params":{"full_refresh":false,"region":"us"},"overridden":["region"],"vars":{"BUCKET":"exports"}}
```

`SS_XR`, the step states of `R_XR`, which is `json(&R_XR.step_states())`:

```json
[{"format":1,"run_id":"2026-12-25T02-59-58Z_cccc","step":"fetch","status":"reused","reused_from":"2026-12-24T02-00-00Z_n1gh","attempts":[]},{"format":1,"run_id":"2026-12-25T02-59-58Z_cccc","step":"transform","status":"waiting_for_retry","retry_at":"2026-12-25T03:00:59.250Z","invocation":{"command":"uv run transform.py","workdir":"/srv/pero/apps","machine":"etl-1","env":{"PERO_PARAM_REGION":"us","PERO_RUN_ATTEMPT":"2"}},"attempts":[{"number":1,"started_at":"2026-12-25T02:59:58.500Z","ended_at":"2026-12-25T02:59:59.250Z","signal":9,"reason":"signal","detail":"killed by the signal 9","process":{"pid":5151,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:9000001"}}]}]
```

`RS_S1`, the run state of `R_S1`, and of `RunSeed::new(&S1, 1, YM3, Running, SYS)`:

```json
{"format":1,"run_id":"2026-12-25T02-30-00Z_sys1","space":"system","workflow":"prune","status":"running","started_at":"2026-12-25T02:30:00.000Z","requests":[]}
```

`RC_S1`, the run context of `R_S1`, and of `RunSeed::new(&S1, 1, YM3, Running, SYS)`:

```json
{"format":1,"run_id":"2026-12-25T02-30-00Z_sys1","space":"system","workflow":"prune","workflow_version":1,"workflow_hash":"sha256:86470dda18adfb6350a18ac037b648faaeb9c4a64cce1b4b16b2624bfcb6a05a","trigger":{"kind":"schedule","scheduled_for":"2026-12-25T02:30:00.000Z"},"started_by":{"kind":"daemon"},"started_at":"2026-12-25T02:30:00.000Z","interval":{"start":"2026-12-24T02:30:00.000Z","end":"2026-12-25T02:30:00.000Z"},"run_attempt":1,"params":{},"overridden":[],"vars":{}}
```

`RS_PB`, the run state of `R_PB`:

```json
{"format":1,"run_id":"2026-12-24T09-30-00Z_b0b0","space":"team","workflow":"portal-export","status":"failed","started_at":"2026-12-24T09:30:00.100Z","ended_at":"2026-12-24T09:41:30.000Z","requests":[]}
```

`RC_PB`, the run context of `R_PB`:

```json
{"format":1,"run_id":"2026-12-24T09-30-00Z_b0b0","space":"team","workflow":"portal-export","workflow_version":7,"workflow_hash":"sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f","trigger":{"kind":"manual"},"started_by":{"kind":"user","name":"alice"},"started_at":"2026-12-24T09:30:00.100Z","interval":{"start":"2026-12-23T02:00:00.000Z","end":"2026-12-24T02:00:00.000Z"},"run_attempt":1,"params":{"full_refresh":false,"region":"us"},"overridden":["region"],"vars":{"BUCKET":"exports","PORTAL_API_URL":"https://portal.example/api"}}
```

`SS_PB`, the step states of `R_PB`:

```json
[{"format":1,"run_id":"2026-12-24T09-30-00Z_b0b0","step":"fetch","status":"failed","attempts":[{"number":1,"started_at":"2026-12-24T09:30:01.000Z","ended_at":"2026-12-24T09:40:01.000Z","signal":15,"reason":"timeout","detail":"the step ran longer than its timeout of 10m"}]},{"format":1,"run_id":"2026-12-24T09-30-00Z_b0b0","step":"load","status":"not_run","not_run":{"kind":"step_failed","step":"fetch"},"attempts":[]},{"format":1,"run_id":"2026-12-24T09-30-00Z_b0b0","step":"on_failure.0","status":"success","attempts":[{"number":1,"started_at":"2026-12-24T09:40:02.000Z","ended_at":"2026-12-24T09:41:29.000Z","exit_code":0}]}]
```

`SS_PA`, the step states of `R_PA`:

```json
[{"format":1,"run_id":"2026-12-09T02-00-01Z_aaaa","step":"fetch","status":"success","invocation":{"command":"uv run fetch.py","workdir":"/srv/pero/apps/tasks/portal","machine":"etl-1","env":{"PATH":"/usr/local/bin:/usr/bin:/bin","PERO_RUN_ID":"2026-12-09T02-00-01Z_aaaa"}},"attempts":[{"number":1,"started_at":"2026-12-09T02:00:02.000Z","ended_at":"2026-12-09T02:02:00.000Z","exit_code":0,"process":{"pid":4242,"start":"linux:2b0e8f6c-7d0a-4d39-9d7e-0c2f8d1c6a51:8412345"}}]},{"format":1,"run_id":"2026-12-09T02-00-01Z_aaaa","step":"load","status":"failed","attempts":[{"number":1,"started_at":"2026-12-09T02:02:01.000Z","ended_at":"2026-12-09T02:04:05.000Z","exit_code":3,"reason":"exit_code"}]},{"format":1,"run_id":"2026-12-09T02-00-01Z_aaaa","step":"on_failure.0","status":"success","attempts":[{"number":1,"started_at":"2026-12-09T02:04:06.000Z","ended_at":"2026-12-09T02:04:09.500Z","exit_code":0}]}]
```

`RS_NEW_PA`, the run state of `RunSeed::new(&PA, 7, YML, Failed, FIRST)`, with nothing set:

```json
{"format":1,"run_id":"2026-12-09T02-00-01Z_aaaa","space":"team","workflow":"portal-export","status":"failed","started_at":"2026-12-09T02:00:01.000Z","requests":[]}
```

`RC_NEW_PA`, the run context of `RunSeed::new(&PA, 7, YML, Failed, FIRST)`, with nothing set:

```json
{"format":1,"run_id":"2026-12-09T02-00-01Z_aaaa","space":"team","workflow":"portal-export","workflow_version":7,"workflow_hash":"sha256:fc7c0e3d24a1b7e9fa866847a83a25f504d78d1fdc9a09f862cbc8f904883f1f","trigger":{"kind":"schedule","scheduled_for":"2026-12-09T02:00:00.000Z"},"started_by":{"kind":"daemon"},"started_at":"2026-12-09T02:00:01.000Z","interval":{"start":"2026-12-08T02:00:00.000Z","end":"2026-12-09T02:00:00.000Z"},"run_attempt":1,"params":{},"overridden":[],"vars":{}}
```

## The builders

**1 (A; RS1).** `r = RunSeed::new(&PA, 7, YML, Failed, FIRST)`: `json(r.state())` is `RS_NEW_PA` (`started_at` is `2026-12-09T02:00:01.000Z`, the second of the run id; no `ended_at`; `requests` empty) and `json(r.context())` is `RC_NEW_PA` (the version 7, the hash of `YML`, the trigger `schedule` with `scheduled_for` equal to the end of `FIRST`, started by the daemon, `run_attempt` 1, and `params`, `overridden` and `vars` empty). `r.yaml() == YML`, `r.step_states()` is empty, `r.run_ref() == PA`. For each of the six statuses, `RunSeed::new(&PA, 7, YML, status, FIRST).state().status` is that status and `ended_at` is none. `RunSeed::new(&S1, 1, YM3, Running, SYS)` gives `RS_S1` and `RC_S1`. A text that is no workflow is taken as it is: `RunSeed::new(&PA, 1, "x", Failed, FIRST)` has `yaml()` equal to `x` and `context().workflow_hash` equal to `ContentHash::of(b"x")`.

**2 (A; RS2).** From `r` of case 1. `r.status(Success)`: the status of the state, and the context as before. `r.started_at(t)` with `t = ts("2026-12-09T02:00:01.250Z")`: `started_at` of the state and of the context are `t`, and `run_ref()` is still `PA`. `r.ended_at(e)`: `ended_at` of the state, and the context as before. `r.manual("alice")`: the trigger is `{"kind":"manual"}`, `started_by` is the user `alice`, `run_attempt` is 1. `r.rerun("alice", &N1, &transform, 2)`: the trigger is `{"kind":"rerun","based_on":"2026-12-24T02-00-00Z_n1gh","from_step":"transform"}`, `started_by` is `alice`, `run_attempt` is 2. The last of several decides all three: `.rerun("alice", &N1, &transform, 2).manual("bob")` is manual, by `bob`, with `run_attempt` 1; `.manual("bob").rerun("carol", &N1, &fetch, 3)` is a rerun by `carol` with `run_attempt` 3. After each of these calls the interval is `FIRST`, the version 7, the hash that of `YML`, and `yaml()` is `YML`.

**3 (A; RS3).** `R_PB` of “Seeds”: `json(state())` is `RS_PB` and `json(context())` is `RC_PB`: `params` is `{"full_refresh":false,"region":"us"}`, `overridden` is `["region"]`, and `vars` holds the two variables. A later call takes the place of an earlier one: `.given_param("region", String("us")).default_param("region", String("eu"))` has `params.region` equal to `"eu"` and no `region` in `overridden`; the two calls in the other order have `"us"` and `region` in `overridden`; `.var("BUCKET", "a").var("BUCKET", "b")` has `b`. A number stays the number that was given: `given_param("count", ParamValue::Number(3.into()))` gives the JSON value `3`, and `Number` of `2.5` gives `2.5`; `Bool(true)` gives `true`. These runs are given to no stub.

**4 (A; RS4, RS5).** `R_XR` of “Seeds”: `json(state())` is `RS_XR`, with the cancel request before the resume request; `json(context())` is `RC_XR`; `json(&step_states())` is `SS_XR`: the state of `fetch` before that of `transform`, each with the format 1 and the run id of `XR`. The requests stand in the order of the calls: with the two `request` calls in the other order the resume request is first, though its time is later; the same request given twice stands twice. `step` replaces by key: `.step(StepSeed::new(fetch, Waiting)).step(StepSeed::new(fetch, Reused).reused_from(&N1))` has one state for `fetch`, the second. The order of calls with different keys does not matter: `R_PA` with its three `step` calls in the order `on_failure.0`, `load`, `fetch` has `json(&step_states())` equal to `SS_PA`, in the order `fetch`, `load`, `on_failure.0`, and equals `R_PA`. `json(&R_PB.step_states())` is `SS_PB`: the command of the hook stands after the two steps.

**5 (A; RS5).** Through `RunSeed::new(&PA, 7, YML, Failed, FIRST).step(x).step_states()[0]`, as JSON. `StepSeed::new(fetch, Waiting)` → `{"format":1,"run_id":"2026-12-09T02-00-01Z_aaaa","step":"fetch","status":"waiting","attempts":[]}`. `StepSeed::new(key("on_failure.0"), Success)` has the `step` `"on_failure.0"`. `not_run`, `reused_from` and `retry_at` set their member and leave the status: `StepSeed::new(load, NotRun).not_run(NotRunReason::Cancelled)` has `"not_run":{"kind":"cancelled"}` and the status `not_run`. `invocation` with the pairs `[("A","1"),("B","2"),("A","3")]` has the `env` `{"A":"3","B":"2"}`; with no pair, `{}`; a second call replaces the command, the folder, the machine and the variables together. `attempt` keeps the order of the calls: the attempts of `.attempt(AttemptSeed::new(2, t)).attempt(AttemptSeed::new(1, t))` have the numbers 2 and 1. `AttemptSeed::new(1, t)` is `{"number":1,"started_at":t}` and nothing else; each of `ended_at`, `exit_code`, `signal`, `reason`, `detail` and `process` adds its member, as the texts of `SS_XR` and `SS_PA` show, and a second call of one replaces the first (`.exit_code(1).exit_code(0)` has 0). These values are given to no stub.

**6 (A; RS6, 5.2).** `R_XR` built twice by the same calls: equal. Built with its calls in another order where they set different members (`var` before `rerun`, `started_at` last, the steps in the other order): equal. Not equal to `R_XR`: with another status; with another `started_at`; with one more request; with its two requests in the other order; with another `retry_at` of `transform`; with one more attempt. `RunSeed::new(&Q1, 3, YM2, Queued, NOW_Q) != RunSeed::new(&Q1, 3, YM2C, Queued, NOW_Q)`. `AttemptSeed::new(1, t).exit_code(0).ended_at(e) == AttemptSeed::new(1, t).ended_at(e).exit_code(0)`, and `!= AttemptSeed::new(2, t).exit_code(0).ended_at(e)`. `StepSeed::new(fetch, Waiting) == StepSeed::new(key("fetch"), Waiting)`; two `StepSeed`s with the same two attempts in another order are not equal. A clone equals its origin. These compile: a function with the bound `T: Clone + Debug + PartialEq + Eq + Send + Sync + 'static` taken with each of `AttemptSeed`, `StepSeed` and `RunSeed`, and the bound of 154, case 13 taken with `Seed`.

## The seed and the stub as a value

**7 (A; RS7).** `EMPTY.run_seed(&XR)` is none. `BASE.run(R_Q1).run_seed(&Q1) == Some(&R_Q1)`, and `run_seed` of `E1`, of `addr(team, adhoc-report, Q1.run_id)` and of `addr(sandbox, zeta-wf, Q1.run_id)` is none. A later call takes the place: `BASE.run(R_Q1).run(Q1_RUN).run_seed(&Q1) == Some(&Q1_RUN)`; `BASE.run(R_Q1).unusable_run(&Q1).run_seed(&Q1)` is none; `BASE.unusable_run(&Q1).run(R_Q1).run_seed(&Q1) == Some(&R_Q1)`. Runs with one run id do not touch each other: `BASE.run(R_E1).run(R_E2)` has both. Equality: `BASE.run(R_E1).run(R_Q1) == BASE.run(R_Q1).run(R_E1)`; `EMPTY.run(R_XR).space(team, Folder) == EMPTY.space(team, Folder).run(R_XR)`; `BASE.run(R_Q1) != BASE`; `BASE.unusable_run(&Q1) != BASE`; `BASE.unusable_run(&Q1) != BASE.run(R_Q1)`; `BASE.run(R_Q1).unusable_run(&Q1) == BASE.unusable_run(&Q1)`; `BASE.unusable_run(&Q1).run(R_Q1) == BASE.run(R_Q1)`, so the run leaves no mark beside it; `BASE.unusable_run(&Q1).unusable_run(&Q1) == BASE.unusable_run(&Q1)`; `BASE.run(R_Q1) != BASE.run(Q1_RUN)`. No stub is started.

**8 (A; RS8, RS9 step 6).** `Stub::new` of each is `Err(SeedError::NoSpace { space })`: `EMPTY.run(R_XR)` with `team`; `BASE.run(G(ghost))` with `ghost`; `BASE.unusable_run(&addr(ghost, portal-export, E))` with `ghost`; `BASE.run(G(zeta)).run(G(alpha)).unusable_run(&addr(beta, x, E))` with `alpha`, the least; `BASE.run(G(beta)).unusable_run(&addr(aaa, x, E))` with `aaa`. The steps of 154 come first: `BASE.run(G(ghost)).workflow(AA, YM2A)` is `Err(SeedError::Hash { .. })` for `adhoc-report` of `sandbox`; `BASE.run(G(ghost)).parent(archive, archive)` is `Err(SeedError::OwnParent { space })` with `archive`; and `BASE.run(G(aaa)).parent(archive, zzz)` is `NoSpace` with `zzz`, the space that step 1 finds, though `aaa` is less. `Stub::new(BASE.run(G(archive)))` is `Ok`: a run in a space without workflows.

**9 (A; RS9 step 7).** `Stub::new(BASE.run(unread(PA)))` is `Err(SeedError::RunCopy { space, workflow, run_id, source })` with `team`, `portal-export` and the run id of `PA`; `source.to_string()` equals the text of the error that `pero_workflow::parse(UNREAD)` returns in the test, and `std::error::Error::source` of the error is some. The member is a `Box<pero_workflow::ParseError>` (5.4, D19); the case reads its text alone and builds no value of the variant, so it is written the same as for a member without the `Box`. `Stub::new(BASE.run(RunSeed::new(&PA, 1, YM2, Queued, DAY)))` is `Err(SeedError::RunName { space, workflow, run_id, found })` with the same three and `found` equal to `adhoc-report`. The order of the runs: `BASE.run(unread(E3)).run(misnamed(E2))` gives `RunName` for `zeta-wf` of `sandbox` (the space first); `BASE.run(unread(PA)).run(misnamed(E3))` gives `RunName` for `alpha-wf` (then the workflow); `BASE.run(misnamed(PB)).run(unread(PA))` gives `RunCopy` with the run id of `PA` (then the run id, rising, which is not the list order). Step 6 comes before step 7: `BASE.run(unread(PA)).run(G(ghost))` is `NoSpace` with `ghost`. The steps of 154 come before both: `BASE.run(unread(PA)).workflow(AA, YM2A)` is `Hash`. An unusable address has no copy: `Stub::new(BASE.unusable_run(&PA))` is `Ok`.

**10 (A; RS10, the promise of 5.7).** `start` is `Ok` for: `RUNS` (runs of four workflows without a record; `E1` with another version and text than the record; four runs with one run id; a rerun based on a run that the seed does not hold, with a step reused from it; requests of both kinds); `RUNS_U.unusable_run(&addr(archive, ghost-wf, E))` (an unusable address beside the runs of its workflow, and one of a workflow that the seed does not know, in a space without workflows); `LINE("qanrfcaaqq")` (ten runs of one workflow, several of them running); `LINE(u×5)` (no run at all). For each, `list(carol, "{}")` is 200.

**11 (A; RV1; 154, V3 and V4).** `start(RUNS_U)`: `stub.snapshot() == RUNS_U`, `snapshot().run_seed(&XR) == Some(&R_XR)`, and `snapshot().run_seed(&DEAD)` is none. Then `stub.set_run(Q1_RUN)` and `pause(bob, sandbox, adhoc-report)`, both successful. `copy = Stub::new(stub.snapshot(), Arc::new(clock.clone()))` is `Ok` and `copy.snapshot() == stub.snapshot()`. The same status and the same bytes from `copy` and from `stub` for: `list` with `{}` as `carol`, `bob`, `erin` and `dave`; `list(carol, {"active":true,"limit":1})`; `list(alice, {"space":"team","workflow":"portal-export","limit":1})`; `show(carol, a)` for each of the nine addresses and for `DEAD`. State: the snapshot differs from `RUNS_U` by the run of `Q1` and by the paused state of `adhoc-report`: `snapshot().run_seed(&Q1) == Some(&Q1_RUN)`, and `snapshot().paused_state(sandbox, adhoc-report)` is some.

**12 (A; RV2, RV4).** `start(RUNS_U)`; `before = stub.snapshot()`.
1. `stub.set_run(Q1_RUN)` is `Ok(())`. `stub.snapshot() == before.run(Q1_RUN)`. `show(bob, Q1)` → 200 `D_Q1_RUN`; `list(erin, {"space":"sandbox","active":true})` → 200 `{"runs":[S_Q1_RUN]}`.
2. `set_run(Q1_DONE)` is `Ok`. `show(bob, Q1)` → 200 `D_Q1_DONE`; `list(erin, {"active":true})` → 200 exactly `{"runs":[]}`.
3. Backwards: `set_run(R_Q1)` is `Ok`; `show(bob, Q1)` → 200 `D_Q1`; `stub.snapshot() == before`.
4. Another copy: `set_run(Q1_C)` is `Ok`; `show(bob, Q1)` → 200 `D_Q1_C`, with the two steps of `YM2C`, both `waiting`, the version 4 and the hash of `YM2C`. `snapshot().accepted_workflow(sandbox, adhoc-report)` is still `AA`, and `snapshot().workflow_yaml(sandbox, adhoc-report)` is still `YM2`.
5. A new address: `set_run(R_NEW)` is `Ok`; `list(alice, {"limit":1})` → runs `[NEW]`, next `NEW`; `snapshot().run_seed(&NEW) == Some(&R_NEW)`.
6. In the place of a mark: `show(alice, DEAD)` is 404 before, and `mid = stub.snapshot()`; `set_run(R_DEAD)` is `Ok`; `show(alice, DEAD)` is 200 with `run.status` equal to `success`; `snapshot().run_seed(&DEAD) == Some(&R_DEAD)`; and `stub.snapshot() == mid.run(R_DEAD)`, the whole value, so the state holds the run and no mark at that address.
7. A workflow that the seed does not know, in a space without workflows: `set_run(RunSeed::new(&addr(archive, ghost-wf, E), 1, ONE(ghost-wf), Queued, NOW_E).manual("bob"))` is `Ok`, and `list(bob, {"space":"archive"})` has one run.
8. The clones share the state: `other = stub.clone()`; after `other.set_run(Q1_RUN)`, `stub.snapshot().run_seed(&Q1) == Some(&Q1_RUN)`.

**13 (A; RV3).** `start(RUNS_U)`; `before = stub.snapshot()`. `set_run(G(ghost))` is `Err(SeedError::NoSpace { space })` with `ghost`. `set_run(unread(Q1))` is `Err(SeedError::RunCopy { .. })` with `sandbox`, `adhoc-report` and the run id of `Q1`. `set_run(misnamed(Q1))` is `Err(SeedError::RunName { .. })` with `found` equal to `prune`. `set_run(unread(DEAD))` is `RunCopy`, at an address that holds a mark. After each: the snapshot is as before, `show(bob, Q1)` → 200 `D_Q1`, and `show(alice, DEAD)` is 404. Unchanged.

**14 (A; RG6; 154, Q1 and Q10).** Two stubs, `plain = start(BASE)` and `full = start(RUNS_U)`, both at `T(0)`. The same status, which is 200, and the same bytes from both for: as `carol`, `daemon_status`, `workflow_list` with `{}`, `workflow_show` of each of the three workflows of `BASE`, `workflow_schema` with `{}`, and `secret_names` and `space_vars` of `team` and of `sandbox`; as `bob`, `daemon_status` and `workflow_list`; as `dave`, `daemon_status`. From `full`, `daemon_status` as `dave` → 200 exactly `{"version":"0.1.0","steps":{"limit":8,"running":3,"waiting":2},"spaces":[]}`, the text `ST_DAVE` of 154: the loads are those of the seed, whatever runs it holds. Then `pause(bob, sandbox, adhoc-report)` on both: the same status, 200, and the same bytes. `plain` and `full` each differ from their seed by that pause alone: `full.snapshot().run_seed(&Q1) == Some(&R_Q1)`.

## Callers and the order of the checks

**15 (A; RC1, RG2; 5.6).** `start(RUNS)`. The caller: `list(1999, "{}")`, `list(1999, {"space":"ghost"})`, `show(1999, XR)` and `show(1999, addr(ghost, x, E))` → `no_user(1999)`; the same four for the user id 0 → `no_user(0)`. A request that does not read is answered before the caller is looked at, so for the user id 1999 and for `alice` alike, `call(u, "run_list", b)` is `refused(RunListRequest, b)` for each `b` of: `[]`, `{"limit":0}`, `{"limit":-1}`, `{"limit":"3"}`, `{"limit":4294967296}`, `{"workflow":"portal-export"}`, `{"unknown":1}`, `{"space":"Bad Name"}`, `{"active":"yes"}`, `{"after":{"space":"team","workflow":"portal-export"}}`, `{"after":{"space":"team","workflow":"portal-export","run_id":"nope"}}`; and `call(u, "run_show", b)` is `refused(RunShowRequest, b)` for each of: no body, `{}`, `[]`, `{"space":"team","workflow":"portal-export"}`, `{"space":"team","workflow":"portal-export","run_id":"2026-12-25"}`, and `ref(PA)` with one more member `"extra":1`. A body of `MAX_REQUEST_BYTES + 1` letters `a`, sent as `run_list` and as `run_show` by `alice` and by the user id 1999, is `refused` of that body, and the case asserts that the error has the code `too_large`, so the status is 413. Then the space before the run: `show(dave, XR)` → `no_space("team")`; `show(alice, Q1)` → `no_space("sandbox")`; `show(alice, addr(sandbox, ghost-wf, E))` → `no_space("sandbox")`; `show(alice, addr(ghost, nightly-sync, XR.run_id))` → `no_space("ghost")`. Unchanged.

**16 (A; RC2).** `start(RUNS)`. `list(alice, {"space":"sandbox"})` → `no_space("sandbox")`; `list(alice, {"space":"ghost"})` → `no_space("ghost")`; `list(dave, {"space":"team"})` → `no_space("team")`; `list(erin, {"space":"team","workflow":"portal-export","active":true,"limit":1,"after":ref(PB)})` → `no_space("team")`. `show(erin, PA)` → `no_space("team")`; `show(bob, S1)` → `no_space("system")`. Any level passes: `show(bob, PA)` (reader), `show(alice, PA)` (member), `show(erin, Q1)` (reader), `show(carol, S1)` (administrator, without a grant) → 200 each; `list(bob, {"space":"team"})` and `list(erin, {"space":"sandbox"})` → 200. No answer of this target has the status 403. Unchanged.

## `run_list`

**17 (A; RC3, RL1, RC5).** `start(RUNS)`. `list(carol, "{}")` → 200 `{"runs":[S_XR,S_Q1,S_S1,S_PB,S_PA,S_E1,S_E2,S_E3,S_E4]}`, with no `next`; `list(carol, no body)` → the same. `list(bob, "{}")` → 200 `{"runs":[S_XR,S_Q1,S_PB,S_PA,S_E1,S_E2,S_E3,S_E4]}`. `list(alice, "{}")` → 200 `{"runs":[S_XR,S_PB,S_PA,S_E3,S_E4]}`. `list(erin, "{}")` → 200 `{"runs":[S_Q1,S_E1,S_E2]}`. `list(dave, "{}")` → 200 exactly `{"runs":[]}`. The summaries hold who started each run as the seed states it, whoever asks: `S_XR` names `alice` for `bob` and for `carol` too. Unchanged.

**18 (A; RL2).** `start(RUNS)`, as `carol`. `{"space":"team"}` → 200 `{"runs":[S_XR,S_PB,S_PA,S_E3,S_E4]}`; `{"space":"sandbox"}` → `{"runs":[S_Q1,S_E1,S_E2]}`; `{"space":"system"}` → `{"runs":[S_S1]}`; `{"space":"archive"}` → exactly `{"runs":[]}`. `{"space":"team","workflow":"portal-export"}` → `{"runs":[S_PB,S_PA]}`; `{"space":"sandbox","workflow":"adhoc-report"}` → `{"runs":[S_Q1,S_E1]}`. A workflow without a record: `{"space":"team","workflow":"nightly-sync"}` → `{"runs":[S_XR]}`; `{"space":"sandbox","workflow":"zeta-wf"}` → `{"runs":[S_E2]}`. A name of another space: `{"space":"team","workflow":"adhoc-report"}` → exactly `{"runs":[]}`. `list(bob, {"space":"team"})` → the answer of `carol` for `team`, from the same text. Unchanged.

**19 (A; RL3).** `start(RUNS)`. `list(carol, {"active":true})` → 200 `{"runs":[S_XR,S_Q1,S_S1,S_E3]}`; `list(carol, {"active":false})` → the nine of case 17. `list(alice, {"active":true})` → `{"runs":[S_XR,S_E3]}`; `list(erin, {"active":true})` → `{"runs":[S_Q1]}`. `list(carol, {"space":"team","workflow":"portal-export","active":true})` → exactly `{"runs":[]}`; `list(carol, {"space":"team","workflow":"alpha-wf","active":true})` → `{"runs":[S_E3]}`. `start(SIX)`: `list(alice, {"active":true})` → runs `[item(0), item(1), item(2)]`, no next; `list(alice, "{}")` → the six items, no next. Unchanged.

**20 (A; RL4).** `start(RUNS)`. As `carol`: `{"after":ref(PB)}` → 200 `{"runs":[S_PA,S_E1,S_E2,S_E3,S_E4]}`; `{"after":ref(E1)}` → `{"runs":[S_E2,S_E3,S_E4]}`; `{"after":ref(E4)}` → exactly `{"runs":[]}`. An `after` that names no run: `{"after":ref(NONE)}` → `{"runs":[S_PA,S_E1,S_E2,S_E3,S_E4]}`; `{"after":{"space":"aaa","workflow":"x","run_id":"2027-01-01T00-00-00Z_0000"}}` → the nine; `{"after":{"space":"zzz","workflow":"x","run_id":"2020-01-01T00-00-00Z_0000"}}` → exactly `{"runs":[]}`; `{"after":{"space":"sandbox","workflow":"zzz","run_id":E}}` → `{"runs":[S_E3,S_E4]}`. An `after` outside what the caller sees and outside the scope: `list(alice, {"after":ref(Q1)})` → `{"runs":[S_PB,S_PA,S_E3,S_E4]}`; `list(erin, {"space":"sandbox","after":ref(S1)})` → `{"runs":[S_E1,S_E2]}`. With a scope and with `active`: `list(carol, {"space":"team","workflow":"portal-export","after":ref(PB)})` → `{"runs":[S_PA]}`; `list(carol, {"active":true,"after":ref(Q1)})` → `{"runs":[S_S1,S_E3]}`. Unchanged.

**21 (A; RL5).** `start(MANY)`, as `alice`. `{}` → runs `item(0)` to `item(49)`, fifty, next `item(49)`, whose run id is `2026-12-01T00-59-11Z_0000`. `{"limit":500}` → runs `item(0)` to `item(499)`, next `item(499)`, whose run id is `2026-12-01T00-51-41Z_0000`; then `{"limit":500,"after":ref(item(499))}` → runs `[item(500)]`, no next. `{"limit":501}` and `{"limit":4294967295}` → the same five hundred and the same `next` as with 500. `{"limit":1}` → runs `[item(0)]`, next `item(0)`. `{"limit":3,"after":ref(item(10))}` → runs `[item(11), item(12), item(13)]`, next `item(13)`. Unchanged.

**22 (A; RL6 full and end, RL7).** `start(RUNS)`, `walk(carol, {"limit":n})`. For 2: five answers: runs `[XR, Q1]` next `Q1`; `[S1, PB]` next `PB`; `[PA, E1]` next `E1`; `[E2, E3]` next `E3`; `[E4]`, no next; and the first, whole, is 200 `{"runs":[S_XR,S_Q1],"next":ref(Q1)}`. For 3: `[XR, Q1, S1]` next `S1`; `[PB, PA, E1]` next `E1`; `[E2, E3, E4]`, no next. For 1: nine answers of one run each, the first eight with a `next` that is the address of their run, the ninth without. For 8: eight runs and next `E3`, then `[E4]`. For 9 and for 10: one answer of nine runs, no next. `walk(carol, {"active":true,"limit":1})`: `[XR]` next `XR`; `[Q1]` next `Q1`; `[S1]` next `S1`; `[E3]`, no next. In every answer of this case a `next` is the address of the last run of its answer, and the answer then has `limit` runs: a seed without an unusable address leads to no cut. Unchanged.

**23 (A; RL6, RL7; the slack).** For each `L` of 1, 2 and 3: `start(SLACK(L))` and `start(EDGE(L))`, as `alice` with `{"limit":L}`: the answers of the table of “Seeds”. So `S` unusable addresses bring no cut, and a window that ends at the last address is the end of the list. Unchanged.

**24 (A; RL6 cut, RL7; an answer without a run).** For each `L` of 1, 2 and 3: `start(NONE(L))`: `list(alice, {"limit":L})` → 200 `{"runs":[],"next":ref(item(L+S))}`, a body with no run and with a `next`; with `after` set to it → runs `[item(L+1+S)]`, no next; and `list(alice, {"limit":L+1})` → runs `[item(L+1+S)]`, no next, in one answer. With the default limit: `start(NONE(50))`, `list(alice, "{}")` → no run, next `item(50+S)`. Every answer is 200: an unusable address is never an error. Unchanged.

**25 (A; RL6 cut; a `next` that is not the last run).** For each `L` of 1, 2 and 3: `start(AHEAD(L))`: the two answers of the table, and the `next` of the first is not the address of its last run; `list(alice, {"limit":L+1})` → the `L + 1` runs of the line in one answer, no next. Unchanged.

**26 (A; RL6 cut; fewer runs than the limit, and a cut that looks full).** For each `L` of 2, 3 and 4: `start(PARTIAL(L))` and `start(LAST(L))`: the answers of the table. Unchanged.

**27 (A; RL6 cut; an empty end).** For each `L` of 1, 2 and 3: `start(GONE(L))`: the first answer of the table, and with `after` set to its `next` → 200 exactly `{"runs":[]}`. Unchanged.

**28 (A; RL6 with `active`; 5.7, points 1 and 2).** `start(ACT)`, as `alice`. `walk({"active":true,"limit":1})`: runs `[item(4)]` next `item(S+5)`; then `[item(S+7)]`, no next: the unusable addresses are candidates with `active` too. `list({"active":true})` → runs `[item(4), item(S+7)]`, no next. `walk({"limit":1})`: four answers with `item(0)` to `item(3)`, each with its run as `next`; then `[item(4)]` next `item(S+5)`; then `[item(S+7)]`, no next. `start(QUIET)`: `walk({"active":true,"limit":1})`: `[item(0)]` next `item(0)`; then `[item(S+6)]`, no next: the finished runs between the two are no candidates and bring no cut. Unchanged.

**29 (A; RL8).** The lines `W1` = `r`, `u×(S+3)`, `rr`, `u×(2S+5)`, `a`, `u×(S+1)`, `q`, `u×(S+4)`; `W2` = `u×(3S+7)`; `W3` = the empty text; `W4` = `af`, `u×(S+2)`, `cqunrrr`. For each, for each limit of 1 to 5, with and without `"active":true`: `walk(alice, …)` ends (the bound of `walk`); the runs of its answers, one after the other, are the runs of the line that the request asks for, each once, in the list order; no answer has more runs than the limit; and every `next` follows the `after` of its request. The same for `RUNS_U` as each of the five callers with the limits 1, 2 and 3, where the runs are those of the table of “Seeds”. No case calls `set_run` during a walk. Unchanged.

**30 (A; RL9, RG3; the cells without an error).** `start(BASE)`, a seed without runs: `list(carol, "{}")` and `list(carol, {"space":"team","workflow":"portal-export"})` → 200 exactly `{"runs":[]}`. `start(RUNS)`: `list(carol, {"space":"system","workflow":"ghost"})` → exactly `{"runs":[]}`. `start(HIST.unusable_run(&item(0)).unusable_run(&item(1)))`: `list(alice, "{}")` and `list(alice, {"space":"team","workflow":"portal-export","limit":1})` → exactly `{"runs":[]}`. Read-only, on `start(RUNS_U)`: after each of a `list` that is 200, a `list` that is 404, a `show` that is 200, a `show` that is 404 for a run, one that is 404 for a space, one that is 401 and one that is 400, `stub.snapshot() == RUNS_U`.

**58 (A; RL10, RL2, RL6, RC3; added by design 2).** `start(OUT)`. Each answer of a walk is given as its runs and its `next`. The values are those that the prototype of design 2 printed (`notes.md`, “Design 2”); it holds them, by these formulas, for the slack 0, 1, 2, 3, 5 and 32.

Neither group is in the scope. No answer is cut: every `next` is the address of the last run of its answer.

- `walk(erin, {"limit":1})`: `[Q1]` next `Q1`; `[E1]` next `E1`; `[E2]`, no next.
- `walk(bob, {"space":"sandbox","limit":2})`: `[Q1, E1]` next `E1`; `[E2]`, no next.
- `walk(erin, {"active":true,"limit":1})`: `[Q1]`, no next.
- `walk(carol, {"space":"team","workflow":"portal-export","limit":1})`, and the same as `alice`: `[PB]` next `PB`; `[PA]`, no next.
- `walk(carol, {"space":"team","workflow":"alpha-wf","active":true,"limit":1})`: `[E3]`, no next.
- `walk(alice, {"space":"team","workflow":"old-import","limit":1})`: `[E4]`, no next.
- `list(dave, {"limit":1})` → 200 exactly `{"runs":[]}`.

`near` is in the scope and `far` is not. `near` cuts an answer, and no `next` is an address of `system`.

- `walk(alice, {"limit":1})`: `[XR]` next `XR`; `[PB]` next `near(S)`; `[PA]` next `PA`; `[E3]` next `E3`; `[E4]`, no next.
- `walk(alice, {"active":true,"limit":1})`: `[XR]` next `near(S)`; `[E3]`, no next.

Both groups are in the scope, and each cuts an answer.

- `walk(carol, {"limit":1})`: `[XR]` next `XR`; `[Q1]` next `Q1`; `[S1]` next `far(S)`; `[PB]` next `near(S)`; `[PA]` next `PA`; `[E1]` next `E1`; `[E2]` next `E2`; `[E3]` next `E3`; `[E4]`, no next.

In every answer of the case a `next` is an address of the scope of its request. What the case fails for: a stub that counts the unusable addresses of every space answers the first walk with `[Q1]` next `far(S)`, and the walk of `alice` with `[XR]` next `far(S)`, an address of a space that she may not see; a stub that keeps the space and forgets the workflow of a request answers the walk for `portal-export` with `[PB]` next `near(S)`, and the two for `alpha-wf` and `old-import` with no run and next `near(S + 1)`. Unchanged.

## `run_show`

**31 (A; RH1, RC5).** `start(RUNS)`. `show(alice, XR)` → 200 `D_XR`: `fetch` with `reused_from`; `transform` with `retry_at`, its invocation and its attempt; `load`, which has no state, as `waiting` with no attempt; no entry for the hook, which has no state; and the context of a rerun by `alice` with `run_attempt` 2. `show(bob, XR)` and `show(carol, XR)` → the same text. Unchanged.

**32 (A; RH1).** `start(RUNS)`. `show(carol, a)` → 200 with the text `D_Q1`, `D_S1`, `D_PB`, `D_PA`, `D_E1`, `D_E2`, `D_E3`, `D_E4` for each of the eight other addresses. `show(bob, PA)` → `D_PA`; `show(erin, E2)` → `D_E2`. In `D_PB` and `D_PA` the command `on_failure.0` stands after the two steps. Unchanged.

**33 (A; RH2, RG6; 016, B31).** `start(RUNS)`, `clock.set(T(100))`. `apply(bob, sandbox, YM2B)` → 200 with the outcome `replaced` and `accepted.version` 4. Then `show(bob, Q1)` → 200 `D_Q1`, still with the version 3 and the hash of `YM2`; `show(erin, E1)` → 200 `D_E1`; `list(erin, {"space":"sandbox","workflow":"adhoc-report"})` → 200 `{"runs":[S_Q1,S_E1]}`; `snapshot().run_seed(&Q1) == Some(&R_Q1)` and `snapshot().run_seed(&E1) == Some(&R_E1)`. State: `RUNS` with the record and the text of the apply.

**34 (A; RH2, RG6, RL2; 016, B32).** `start(RUNS)`. `delete(bob, sandbox, adhoc-report)` → 200, and `wshow(bob, sandbox, adhoc-report)` is 404. Then `show(bob, Q1)` → 200 `D_Q1`; `show(erin, E1)` → 200 `D_E1`; `list(bob, {"space":"sandbox"})` → 200 `{"runs":[S_Q1,S_E1,S_E2]}`; `list(bob, {"space":"sandbox","workflow":"adhoc-report"})` → `{"runs":[S_Q1,S_E1]}`; `list(erin, {"active":true})` → `{"runs":[S_Q1]}`; `snapshot().run_seed(&Q1) == Some(&R_Q1)`. `delete(carol, system, prune)` → 200, and `show(carol, S1)` → 200 `D_S1`. State: `RUNS` without the two workflows, as 156, DL3 says.

**35 (A; RH2, RL9; 016, B33).** `start(RUNS)`; `portal-export` is paused in the seed. `resume(alice, team, portal-export)` → 200; then `show(alice, PB)` → 200 `D_PB` and `list(alice, {"space":"team","workflow":"portal-export"})` → 200 `{"runs":[S_PB,S_PA]}`, the answers of cases 32 and 18. `pause(bob, sandbox, adhoc-report)` → 200; then `show(bob, Q1)` → 200 `D_Q1` and `list(bob, {"space":"sandbox","active":true})` → `{"runs":[S_Q1]}`: a pause stops no run. `snapshot().run_seed(&Q1) == Some(&R_Q1)`. State: `RUNS` with the two paused states.

**36 (A; RH3, FS3).** `start(RUNS_U)`. Each → not found naming the run id of the request: `show(alice, NONE)`; `show(alice, addr(team, portal-export, XR.run_id))`, the run id of a run of another workflow; `show(bob, addr(team, adhoc-report, Q1.run_id))`, of a run of another space; `show(bob, addr(archive, adhoc-report, E))`, in a space without runs; `show(alice, addr(team, ghost, E))`, a workflow that the seed does not know; and `show(alice, DEAD)`, the unusable address. No message is compared with a text or with another answer. Unchanged.

**37 (A; RH4).** `start(SIX)`: `show(alice, item(k))` for `k` of 0 to 5 → 200 with `run.status` equal to `queued`, `running`, `needs_attention`, `success`, `failed`, `cancelled`. With cases 31 and 32 (a run with two requests, one with one, runs of a paused workflow, of a folder-managed and of two API-managed spaces) and 34 and 35, every state in which another run command answers `invalid` or `conflict` is answered 200 here. Unchanged.

## On the socket

`sb`, `me`, `served` and `post(name, body)` are as in 154, `test-cases.md`, section “On the socket”: the stub is served with `Served::start(sb.socket(), SocketAccess::Owner, clock.clone(), Limits::default(), move || Commands::new(served_stub))`, the test keeps `stub`, and each case ends with `served.stop()`.

**38 (A; RG1, RG2, RC1, RC2, RC3).** `start(RUNS.user(me, "me").grant(sandbox, "me", Reader))`, served. `post("run_list", no body)` → 200 `{"runs":[S_Q1,S_E1,S_E2]}`. `post("run_list", {"active":true,"limit":1})` → 200 `{"runs":[S_Q1]}`. `post("run_show", ref(Q1))` → 200 `D_Q1`. `post("run_show", ref(XR))` → `no_space("team")`. `post("run_show", {"space":"sandbox","workflow":"adhoc-report"})` → `refused(RunShowRequest, body)`, with the status 400. `post("run_show", ref(addr(sandbox, adhoc-report, NONE.run_id)))` → not found naming that run id. Unchanged.

**39 (A; RV2, RV4, RC1).** `start(RUNS.user(me, "me").administrator("me"))`, served. On the thread of the test, while the server runs: `stub.set_run(Q1_RUN)` is `Ok`; `post("run_show", ref(Q1))` → 200 `D_Q1_RUN`. `stub.set_run(Q1_DONE)` is `Ok`; `post("run_list", {"space":"sandbox","active":true})` → 200 exactly `{"runs":[]}`; `post("run_show", ref(Q1))` → 200 `D_Q1_DONE`; and `stub.snapshot().run_seed(&Q1) == Some(&Q1_DONE)`. Then `start(EMPTY)`, served: `post("run_list", no body)` and `post("run_show", ref(Q1))` → `no_user(me)`.

## Unit tests of the developer

**40 (U; RG1, RU1; 154, N1 and N2).** The cases 60 to 62 of 154 for six and thirteen: each of `run_start`, `run_rerun`, `run_resume`, `run_cancel`, `run_log` and `daemon_reload`, with a request that reads, → `err(Unavailable, "the stub engine does not serve the command <name>")`, the same for `alice` and for the user id 1999, at the first poll; with the body `[]` → `bad_request`; and a walk over `COMMANDS` as `carol` has exactly six answers with the status 503, thirteen with 200 and none with 500. The seed of these tests has a run, and the request of `run_show` names it.

**41 (U; RU3).** The search of the source as RU3 says: comment lines are left out; the two numbers of `.await` are compared with the number of served commands and are not written; `.now()` and `clock.now()` stand twice each; `check_bytes(` once; `pero_workflow::parse(` in the places that the test names; and the list of words is the one of 156. That its list of files is the folder is checked by case 52, with a command. Beside it, one test of the filter itself: a line that starts with `//` after its indentation is not searched, and a line of code with a comment at its end is.

**42 (U; RU4, 5.4).** The messages of the nine variants of `SeedError`: for the two new ones, `the copy seeded for the run 2026-12-09T02-00-01Z_aaaa of the workflow portal-export of the space team does not read` and `the copy seeded for the run 2026-12-09T02-00-01Z_aaaa of the workflow portal-export of the space team names the workflow adhoc-report`; `source()` is present for `RunCopy` and absent for `RunName`.

**43 (U; 5.5, RH3, D11).** `show(alice, NONE)` → `err(NotFound, "the workflow portal-export of the space team has no run 2026-12-10T00-00-00Z_none")`; the unusable address `DEAD` → the same text with its run id; an address in a space that the caller does not see → `no_space`, the text of 140.

**44 (U; RS10, the list that a later task may refuse).** `Stub::new` is `Ok`, and `run_show` is 200, for a seed with: a finished run without `ended_at`; an unfinished run with one; a `started_at` an hour after the run id; a state for a step `ghost` and one for `on_failure.7`; attempts numbered 2, 2 and 1; a `retry_at` beside `success`, a `reused_from` beside `failed` and a `not_run` beside `running`; a parameter that the copy does not declare.

**45 (U; RV5, RG5, D10).** With a clock whose `now`, `sleep` and `sleep_until` panic: `Stub::new`, `snapshot`, `set_run` (accepted and refused), `run_list` (an end, a full and a cut answer) and `run_show` (200 and 404) complete.

**46 (U; 5.1, RL6, D7).** `RUN_LIST_SLACK` is 2. With that value: `LINE("uuuur")` and `{"limit":1}` → exactly `{"runs":[],"next":ref(item(3))}`. The largest limit: five hundred runs and three unusable addresses after them give five hundred runs and no `next`, and four give a `next`, `item(502)`; `{"limit":4294967295}` gives the same, without an overflow of the window.

**47 (U; RG4; 154, G5).** Through `Handle::handle`, with typed requests: `RunListRequest::default()` and a `RunShowRequest` are complete at the first poll, with `Ok` values equal to `RunListResponse { runs, next }` built from `RunSummary::new` of the seeded documents and to `RunDetail::new` of them; a `RunShowRequest` of an address without a run is `Err` with the code `not_found`, at the first poll.

**59 (U; RU5, 5.4, D19; added by design 3).** In `crates/pero-api/src/tests/stub.rs`: `std::mem::size_of::<SeedError>() < 128`, with a failure message that names the size that was found and says that the large member of a new variant goes behind a `Box`. The test runs on macOS by the local check and on Linux by the check on GitHub, so it holds the bound on both. It compares with 128, where the linter begins to report, and not with the present size. The values, from the scratch of design 3 (`notes.md`, “Design 3”), where the sizes are printed by a run on macOS and held for Linux by an assertion at compile time: the type has 112 bytes with the shape of 5.4, on both, and this test, run on macOS, passes; with `source: pero_workflow::ParseError` in `RunCopy`, the shape of design 2, it has 128 bytes on both, and the test fails.

## Checks

**48 (C; all).** `scripts/check.sh` passes in the task worktree.

**49 (C; `spec.md`, sections 9 and 10).** `git diff --stat main...HEAD -- tests/acceptance` names only files under `tests/acceptance/tests/api_stub_runs/`. `git diff --stat main...HEAD -- Cargo.toml Cargo.lock tests/acceptance/Cargo.toml tests/acceptance/src crates/pero-api/Cargo.toml crates/pero-api/src/server crates/pero-api/src/client.rs crates/pero-api/src/cli.rs crates/pero-api/src/stub/check.rs crates/pero-api/src/stub/change.rs crates/pero-api/src/tests/server.rs crates/pero-api/src/tests/socket.rs crates/pero-api/src/tests/limits.rs crates/pero crates/pero-contracts crates/pero-access crates/pero-workflow crates/pero-config crates/pero-state crates/pero-platform crates/pero-wrapper` prints nothing. `git diff main...HEAD -- crates/pero-api/src/tests.rs` adds one line, `mod stub_runs;`, and removes none.

**50 (C; RG7, D13; 154, M1 and M2).** `crates/pero-api/src/lib.rs` has the line `pub mod stub;` without a `cfg` above it, and `crates/pero-api/Cargo.toml` has no `[features]`. `grep -rn "stub::" crates/pero/src crates/pero-api/src/server crates/pero-api/src/client.rs crates/pero-api/src/cli.rs` finds nothing. After `cargo build -p pero`: `nm target/debug/pero | grep -c 'pero_api4stub'` prints `0`, and `nm target/debug/pero | grep -c 'pero_api6server'` prints a number above 0.

**51 (C; RC4; 154, X5).** `grep -rn "is visible to the caller\|needs the level\|no user has the user id" crates/pero-api/src/stub/` prints no line and exits with the status 1. The status 2, which a path that does not exist gives, fails the check. The control, so that a pattern with a mistake does not pass: the same pattern over `crates/pero-access/src/` prints at least one line, with the status 0, because the three texts are written there.

**52 (C; RG2, FS2, RU3).** Each search below has a control that must find something, and the status 2 of a `grep`, which a path that does not exist gives, fails the check. `grep -n "validate(" crates/pero-api/src/stub/*.rs` exits with the status 0 or 1 and prints no line of code: a line that it prints is a comment line. Its control: `grep -l "RUN_LIST_SLACK" crates/pero-api/src/stub/*.rs` names at least one file, so the files that are searched hold the code of this task. `grep -rn "of the space [^ ]* has no run" tests/acceptance/tests/api_stub_runs` prints no line and exits with the status 1: the message of `spec.md`, 5.5 is no literal there. Its two controls: the same pattern over `crates/pero-api/src/` prints at least one line, because the stub writes the message there and unit case 43 holds it as a literal; and `grep -rl "RUN_LIST_SLACK" tests/acceptance/tests/api_stub_runs` names at least one file, so the folder of the target is the one that was searched. `ls crates/pero-api/src/stub/*.rs` names the files that the search of the source of case 41 reads, no more and no fewer.

## Read by the code reviewer

**53 (R; RG4, RG7, RV4, D1, D10; 154, M3 and G6).** By reading the code of this task in the module of the stub: no `spawn`, no `std::thread`, no `std::process`, no `std::fs`, no `std::env::var`, no socket; `run_list`, `run_show` and `set_run` do not name the clock; no guard of the lock lives across an `.await`; each of the two commands builds its answer from one view of the state; `set_run` makes its checks before it changes the state; `pero_workflow::parse` is called on a copy in `Stub::new` and in `set_run` only, and `run_show` reads the definition that is kept beside the run; and nothing derives a status, an end time or an attempt from other members of a run.

**54 (R; FS1 to FS4, RL8; 021, note 151.7).** By reading `tests/acceptance/tests/api_stub_runs/`: the text of `spec.md`, 5.5 stands nowhere; the slack is always `RUN_LIST_SLACK` and never a number; no run that is given to a stub is of the list that ends RS10; no two answers of the stub are compared outside the two rules of “What an acceptance case may check”; the views are compared with the texts of this file; no test calls `set_run` between two answers of a walk; every walk is bounded; and no file is taken from another target with `#[path]`.

**55 (R; RU1, RU2, RU3).** By reading `crates/pero-api/src/tests/stub.rs`, `stub_runs.rs` and `tests.rs`: the two lists hold six and thirteen commands; the tests of the new file await nothing but `Handle::handle` and `Commands::dispatch`, polled once, and open no socket; `until`, `rest` and `exchange` are neither called by them nor changed; and the search of the source writes no number of `.await`.

**56 (R; D2, 5.7; the notes for 019 and 024).** By reading the module of the stub: each of `RunState`, `RunContext`, `StepState`, `Attempt`, `Invocation` and `ProcessRef` is built in one place; `StepResult` is not named; the fields of the three builders are private; `RUN_LIST_SLACK` is a `pub const`; the doc comment of the module names the thirteen commands that are served; and the doc comment of `Stub::snapshot` says that the snapshot follows a call of `set_run` as it follows a command (`spec.md`, 5.4 and section 10, point 2).

## Integration

**57 (I; all).** In the task worktree: `scripts/check.sh` passes; `cargo test -p pero-acceptance --test api_stub_runs` passes three times in a row with the same list of tests; `cargo test -p pero-acceptance --test api_stub`, `--test api_stub_apply` and `--test api_server` pass with their frozen files unchanged; and the end-to-end tests of the skeleton pass, the lightness budget among them.

## The cells, case by case

The eight cells of the two rows (`spec.md`, section 4):

| Command | Effect and answer | `not_found` | `invalid` | `conflict` |
| --- | --- | --- | --- | --- |
| `run_list` | 17 to 29, 58 | 30 | 30 | 30 |
| `run_show` | 31 to 35 | 36 | 37 | 37 |

A “none” cell is covered by a case that puts the command into the states in which a neighbouring command gives that code, and sees a success: for the list, a seed without runs, a workflow that the seed does not know, an `after` that names nothing (20) and a scope in which every address is unusable (30); for `run_show`, a run in each of the six statuses, with and without requests, of a paused workflow and of a deleted one (31 to 35, 37).

## Statements and their cases

| Statement | Cases |
| --- | --- |
| FS1 to FS4 | 54; FS3 also 36; FS4 also 17, 31, 32 |
| RS1 to RS7 | 1, 2, 3, 4, 4 and 5, 6, 7 |
| RS8, RS9 | 8, 9 |
| RS10 | 10; 44 for the list that a later task may refuse |
| RV1 to RV5 | 11; 12 and 39; 13; 12, 39 and 53; 45 |
| RG1 | 38, 40 |
| RG2 | 15, 38, 52 |
| RG3 | 30, and the last assertion of every case of kind A |
| RG4 | 47, 53, and `call` of every case of kind A |
| RG5 | 45 |
| RG6 | 14, 33, 34 |
| RG7 | 50, 53 |
| RC1 to RC5 | 15 and 39; 16; 17 and 58; 51; 17 and 31 |
| RL1 to RL5 | 17; 18 and 58; 19; 20; 21 |
| RL6, RL7 | 22 to 28; 58 for the unusable addresses that are no candidates; 46 for the value of the slack |
| RL8 | 29; 54 for what no case does |
| RL9 | 30, 35 |
| RL10 | 58 |
| RH1 to RH4 | 31 and 32; 33, 34 and 35; 36 and 43; 37 |
| RU1 to RU5 | 40; 55; 41 and 55; 42; 59 |
| 5.1, 5.5, 5.6 | 46; 43; 15, 16 and 36 |
| Sections 9 and 10 | 49 |

## What 158, 159 and 155 change, and why no frozen case breaks

- They serve their commands: each rewrites its part of case 40, which is a unit test, and takes its request out of the list of the commands that are not served. No case of kind A calls one of the six commands.
- They add functions to the builders, to `Seed` and to `Stub`. Every seed above is built through the functions of 154 and of this task, and a seed that calls no new function behaves as before (`spec.md`, 5.7).
- A variant that one of them adds to `SeedError` keeps the type below 128 bytes (RU5). Case 59, a unit test, holds the bound, and with it the line of 154 that returns the error stays clean under the linter (`spec.md`, D19).
- 158 gives an attempt a log: `RunSeed`s that call none of its functions compare as today (RS6), and no case above reads a log.
- 159 lets commands create runs and add requests: no case above expects the number of runs of a seed to stay what it is after a command of 159, because none calls one; and the loads of `daemon_status` stay those of the seed (154, Q10; case 14).
- A task that changes the value of `RUN_LIST_SLACK` breaks no case of kind A: every line is built from the constant. Case 46, a unit test, holds the value.
- If the person refuses assumption A2 of 114, the cut answers go: cases 24 to 28 and parts of 23, 29 and 58 change through a specification review (`spec.md`, section 12).
