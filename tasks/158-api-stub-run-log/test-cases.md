# 158-api-stub-run-log: test cases

Design iteration 2; `notes.md`, “Design 2” lists what changed since iteration 1, case by case. The statement numbers refer to `spec.md`, section 6, and LU1 to LU5 to its section 8; “5.1” to “5.8” are sections of it. “151, RS9” is a statement of 151; “013, B15” is a rule of the specification of 013, in the wording that 021 gave it.

Kinds:

- **A**: acceptance test, written in `tests/acceptance/tests/api_stub_log/` from the specification, before development. The folder is one new test target, `api_stub_log`, with a `main.rs` that lists its modules and with helpers and values of its own; Cargo finds it by its folder, and no manifest changes. Cases 1 to 3 call the builders alone, cases 4 to 6 `Stub::new`, and cases 7 to 40 call the stub in the test process. Cases 41 and 42 serve it on a socket through `Served`.
- **U**: unit test next to the code, written by the developer, in `crates/pero-api/src/tests/`.
- **C**: a command that the integration tester or the code reviewer runs in the task worktree; it changes no tracked file.
- **R**: read by the code reviewer in the local diff between main and the task branch.
- **I**: what the integration tester runs in the task worktree.

Counts: 42 A, 9 U, 5 C, 4 R, 1 I.

## What an acceptance case may check

`spec.md`, FS1 to FS4, in short. A case of kind A checks statements tagged *frozen* and nothing that only the model of the stub gives. It may rest on the statement tagged *default*, which `spec.md`, 5.8 keeps for the seeds of these cases.

- A message of `spec.md`, 5.6 is checked with `form` (below) and for the one value that the case names, and never compared with a text.
- No case writes the value of `RUN_LOG_SLACK`, written `S` below. A log that is meant to lead to a cut answer is built from the constant (cases 22 to 25). Every other case that sends `after` together with `search` sends no `limit` for a log of at most 200 entries, or a `limit` that is at least the number of entries of its log: the window of LF2 is then larger than the log, whatever the constant is.
- No case gives a stub a log of the list that ends LS5, the logs that a later task may refuse: in every log that a stub gets, an entry with `continued` follows an entry of its stream or stands in a log with a note, and a note has at least 30 `bytes` for each of its `lines`. The logs of this file also keep what a wrapper with a steady clock keeps, though LS5 promises to accept the other too: the times of the lines do not go back, and no entry is earlier than the start of its attempt. The builders are called with other values in cases 1 to 3, which give the result to no stub. A log that a case expects to be refused (cases 4, 5 and 7) has its one fault and is a log of this kind otherwise; the one exception is the note `gap(X, 0, 2)` of case 4, whose fault is its `bytes`.
- No case gives a stub a run of the list that ends RS10 of 151.
- Where a case calls `set_run` between two answers of a walk, the new log is a later version of the one before it, as 015, F7 and F6.3 describe one (cases 26, 28, 30 and 42). Case 7, which is no walk, replaces a log by a shorter one, to hold LS6.
- Two answers of the stub are compared with each other nowhere. An answer of a stub and of the stub made from its snapshot, and an answer before and after something that changes nothing it reads, are compared with the same value of this file both times.
- An answer with the status 200 is compared whole, as JSON, with a value that this file gives: the entries by their names of “Values”, each with its position as a number of this file. No position is taken from an answer of the stub or computed from `AttemptSeed::log()`. The two exceptions: the formulas of cases 21 to 25; and case 13, the one case that FS4 lets encode `AttemptSeed::log()` and read the positions of that file through `LogMap`, beside the numbers of this file.
- An error of a request that does not read is compared with what `decode_request` returns for the same body in the test, and never with a text.

Cases 43 to 51, of kind U, hold what these rules leave out.

## Safety and waiting

- No test of this target starts a process: `pero` is never started, and no test sends a signal.
- No test uses the network. The only socket is the Unix socket of a `Sandbox`, in its temporary folder, in cases 41 and 42.
- No test sleeps and none measures time. Time is a `ManualClock` that the test owns, and no case of this task moves it: no answer of `run_log` depends on it. Cases 1 to 40 wait for nothing: `call` polls the future of a call once and fails when it is pending (LG4), so none of them has a runtime and none can hang. A log grows only when the test calls `set_run`, on its own thread, and the next request sees it: following a log needs no wait. Cases 41 and 42 wait only inside `Served::start`, `Served::stop` and `http_request`, which have the watchdog of the harness. No test sets a time limit of its own.
- Every walk is bounded: `follow` (below) fails when it has sent more requests than the log has entries, plus one (LF5). So a stub that never ends a walk fails the test and does not hang it.
- No test depends on the user that runs it. Cases 7 to 40 name their callers by user ids of the seed. Cases 41 and 42 seed the user id of the test itself, whatever it is, the user id 0 included.
- The code of a test and the code of the stub write and read no file. A `Sandbox` is made in cases 41 and 42 only for its temporary folder and the path of its socket.
- No case depends on the time zone database of the machine: the copy `YL` names no zone.
- No test has a value of a secret, and no log of this file holds one.
- A case that cannot run fails: no test is skipped by a condition, and none is ignored.

## Conventions

Those of 154, 156 and 151, `test-cases.md`, written again in the helpers of this target:

- A name such as `team`, `portal-export` or `fetch` stands for the value of its base type: a `SpaceName`, a `WorkflowName`, a `StepId`. `start(seed)` makes `clock = ManualClock::new(ts("2026-12-25T03:00:00.000Z"))` and `stub = Stub::new(seed, Arc::new(clock.clone()))`, which must be `Ok`.
- `call(uid, name, body)` is `Commands::new(stub.clone()).dispatch(route("POST", &command_path(name)).unwrap(), &Caller::Local { uid }, body)`, polled once: a status and a body. A body is written as the JSON text that is sent.
- “Exactly” means that the bytes of the body are equal to the text.
- `err(code, message)` is `encode_error(&ApiError::new(code, message))`. `no_user(uid)` is `err(Unauthenticated, "no user has the user id <uid>")`. `no_space(s)` is `err(NotFound, "no space <s> is visible to the caller")`.
- The users, by user id: 1001 `alice`, 1002 `bob`, 1003 `carol`, 1004 `dave`, 1005 `erin`. 1999 and 0 are user ids that no seed has. A case names a caller by its name.
- **Unchanged** means `stub.snapshot() == seed`, with the seed that the stub was started from. Every case of kind A that starts a stub ends with this assertion unless it says what changed. **As before** means that the snapshot equals the one that the case took before the call.
- `ts(text)` is `text.parse::<Timestamp>().unwrap()`. `iv(a, b)` is `Interval::new(ts(a), ts(b)).unwrap()`. `id(text)` is `text.parse::<RunId>().unwrap()`. `key(text)` is `text.parse::<StepKey>().unwrap()`. `addr(space, workflow, run_id)` is the `RunRef` of the three.
- `refused(C, body)` is `encode_error(&decode_request::<C>(body).unwrap_err())`, and the case asserts that its status is 400, or 413 where the case says so. The prototype put the bodies of cases 35 and 37 through `decode_request`: each is refused; `notes.md` names the one body that was not run.
- `form(m)` holds for a message `m` when `m` is not empty, its first character is not an upper-case letter, it does not end with `.` and it holds no line break.
- `json(x)` is `serde_json::to_value(x).unwrap()`.

New in this task:

- `log(uid, a, step; members)` is `call(uid, "run_log", body)` with the body `{"space":…,"workflow":…,"run_id":…,"step":…}` of the address `a` and the step key, and after them the members that the case names, in this order: `attempt` as a number, `after` as a text of digits, `search` as a text that `serde_json` wrote, `limit` and `max_bytes` as numbers. `log(alice, RO, fetch; attempt 1, after 97, limit 2)` sends `{"space":"team","workflow":"portal-export","run_id":"2026-12-10T03-00-00Z_k7f2","step":"fetch","attempt":1,"after":"97","limit":2}`. A request without `after` is called *a tail*.
- `log` fails the test when the status of the answer is none of 200, 400, 401, 404, 413 and 422: the command has no other (`spec.md`, 5.7). For an answer with the status 200 it also holds LT2, with `budget = LogBudget::of(&decode_request::<RunLogRequest>(body).unwrap())` and `bytes` the sum of `log_entry_bytes` of the entries of the answer: the answer has at most `budget.limit()` entries; `bytes` is at most `budget.max_bytes()`, or the answer has one entry; and the body has at most `6 × bytes + 128` bytes.
- “→ `[e1@0, e2@45]`, next 97, more” means: the status is 200, and the body, read as JSON, equals `{"attempt":1,"entries":[{"position":"0","entry":J(e1)},{"position":"45","entry":J(e2)}],"next":"97","more":true,"ended":false}`, with `J` of “Values”. “No more” stands for `"more":false`. `attempt` is 1 and `ended` is false unless the case says “attempt 2” or “ended”. “→ `[]`” is an answer with no entry. “All of `L`” is every entry of the log `L` with its position of the table of “Seeds”, the end of `L` as `next`, and no more.
- “→ not found naming `v`” means: the status is 404, the body reads as an `ErrorBody` whose `error.code` is `not_found`, `form(error.message)` holds, and the message contains the text `v`. “→ invalid naming `v`” is the same with the status 422 and the code `invalid` (FS3). Every `v` of this file stands nowhere else in the message that `spec.md`, 5.6 gives for its request, so the assertion fails for a message that does not name it: a position that is sent to be named has digits that are neither in the run id of the request nor its attempt number, such as 5 and 44 for the run `RO` and 7 for the run `RR`.
- `follow(uid, a, step, n; members)` sends `log(uid, a, step; attempt n, after 0, members)` and then the same request with `after` set to the `next` of the answer before, as long as that answer has `more` true. It fails when an answer is not 200; when a `next` is below the `after` that was sent; when `more` is true and `next` is not above that `after`; and when it has sent more than `k + 1` requests, where `k` is the number of entries of the log (LF5). It returns the answers.
- `S` is `RUN_LOG_SLACK` as a number. `x×n` is the entry `x` added `n` times, and `"a"×n` is the text of `n` letters `a`.

## Seeds

Every seed is built through the functions of the seed and of the builders, never as a literal of a state document or of an entry.

```text
USERS = Seed::new()
  .user(1001, "alice").user(1002, "bob").user(1003, "carol").user(1004, "dave").user(1005, "erin")
  .administrator("carol")
  .space(&team, ManagedBy::Folder).space(&sandbox, ManagedBy::Api)
  .grant(&team, "alice", Member).grant(&team, "bob", Reader).grant(&sandbox, "erin", Reader)
```

| | `team` (folder) | `sandbox` (API) |
| --- | --- | --- |
| `alice` | member | none |
| `bob` | reader | none |
| `carol` | administrator | administrator |
| `dave` | none | none |
| `erin` | none | reader |

The addresses and the intervals:

```text
RO   = addr(team,    portal-export, "2026-12-10T03-00-00Z_k7f2")     the run of `one`
RR   = addr(team,    portal-export, "2026-12-10T04-00-00Z_r2r2")     a rerun, in STEPS
RF   = addr(team,    portal-export, "2026-12-09T03-00-00Z_f41d")     a failed run, in STEPS
RS   = addr(sandbox, portal-export, "2026-12-10T03-00-00Z_k7f2")     a run of sandbox with the run id of RO
RZ   = addr(team,    portal-export, "2026-12-11T00-00-00Z_zzzz")     a run of case 5
DEAD = addr(team,    portal-export, "2026-12-08T03-00-00Z_dead")     an address that is seeded as unusable
NONE = addr(team,    portal-export, "2026-12-07T03-00-00Z_none")     an address that no seed has
SIX(k) = addr(team,  portal-export, "2026-12-10T03-00-00Z_six<k>")   for k of 0 to 5

DAY  = iv("2026-12-09T03:00:00.000Z", "2026-12-10T03:00:00.000Z")
PREV = iv("2026-12-08T03:00:00.000Z", "2026-12-09T03:00:00.000Z")
```

The attempt, and the run that holds it:

```text
A          = AttemptSeed::new(1, ts("2026-12-10T03:00:02.000Z"))
done(a)    = a.ended_at(ts("2026-12-10T03:00:07.000Z")).exit_code(0)
run_of(a)  = RunSeed::new(&RO, 7, YL, Running, DAY).manual("alice").step(StepSeed::new(fetch, Running).attempt(a))
run_done(a)= RunSeed::new(&RO, 7, YL, Running, DAY).manual("alice").step(StepSeed::new(fetch, Success).attempt(done(a)))
one(a)     = USERS.run(run_of(a))
one_done(a)= USERS.run(run_done(a))
```

The entries. `.x` on an attempt is the call that adds the entry `x`: `line(at, stream, text)` for a line, `continued(at, stream, text)` for a part that continues a line, `gap(at, bytes, lines)` for a note. `O` is `LogStream::Out`, `E` is `LogStream::Err`, and a time `hh:mm:ss.mmm` is `ts("2026-12-10Thh:mm:ss.mmmZ")` unless a date is written. The bytes are those of `log_entry_bytes`.

| Name | Call | Bytes |
| --- | --- | --- |
| `e1` | `line(03:00:02.500, O, "fetching page 1")` | 45 |
| `e2` | `line(03:00:02.731, E, "warning: slow response")` | 52 |
| `e3` | `line(03:00:03.004, O, "done")` | 34 |
| `e4` | `line(03:00:04.000, O, "fetching page 2")` | 45 |
| `e5` | `continued(03:00:04.250, O, " (retry)")` | 38 |
| `e6` | `line(03:00:05.000, E, "")` | 30 |
| `e7` | `line(03:00:06.000, O, "bye")` | 33 |
| `g3` | `gap(03:00:05.100, 86, 2)` | 46 |
| `g4` | `gap(03:00:06.100, 131, 3)` | 47 |
| `x1` | `line(03:00:02.100, O, "\u{1b}[31mFAILED\u{1b}[0m\u{7} 3 rows\tskipped\r")` | 62 |
| `x2` | `line(03:00:02.200, E, "  größe: 5 µs ✓  ")`, with two spaces at each end and the micro sign U+00B5; `J(x2)` below has the text with escapes | 52 |
| `x3` | `line(03:00:02.300, O, "Error: disk")` | 41 |
| `x4` | `line(03:00:02.400, O, "error: disk")` | 41 |
| `x5` | `line(03:00:02.500, O, "")` | 30 |
| `x6` | `line(03:00:02.600, E, "2026-12-10T03:00:09.000Z out fake")` | 63 |
| `x7` | `line(03:00:02.700, O, "2026-12-10T03:00:09.000Z gap bytes=5 lines=1")` | 74 |
| `x8` | `line(03:00:02.800, O, "cafe\u{301}")`, the letter `e` and the combining accent U+0301 | 36 |
| `x9` | `line(03:00:02.900, O, "caf\u{e9}")`, the one character U+00E9 | 35 |
| `l1` | `line(03:00:03.000, O, "a"×16384)` | 16414 |
| `l2` | `continued(03:00:03.000, O, "b"×16384)` | 16414 |
| `l3` | `continued(03:00:03.000, O, "c"×100)` | 130 |
| `l4` | `line(03:00:03.500, E, "after the long line")` | 49 |
| `h1` | `line(03:00:02.500, O, "connecting as ")`, with a space at its end | 44 |
| `h2` | `continued(03:00:05.500, O, "portal-reader")` | 43 |
| `h3` | `line(03:00:05.600, O, "connected")` | 39 |
| `q` | `line(03:00:02.000, O, "tick")` | 34 |
| `n` | `line(03:00:02.000, O, "needle")` | 36 |
| `big` | `line(03:00:02.000, O, "a"×16384)` | 16414 |
| `b1` | `line(03:01:04.200, O, "second try")` | 40 |
| `t1` | `line(04:00:01.200, O, "transform started")` | 47 |
| `t2` | `line(04:00:02.900, E, "error: connection reset")` | 53 |
| `t3` | `line(04:01:03.100, O, "transform started")` | 47 |
| `f1` | `line(ts("2026-12-09T03:00:01.500Z"), E, "fetch failed: 503")` | 47 |
| `m1` | `line(ts("2026-12-09T03:00:05.200Z"), O, "moved 3 files to quarantine")` | 57 |
| `s1` | `line(03:00:02.500, O, "sandbox run")` | 41 |
| `gx` | `gap(03:00:05.100, 18446744073709551584, 1)`, which is `u64::MAX − 31` | 64 |
| `bad` | `line(03:00:03.000, O, "two\nlines")`, with a line feed at byte 3: `LogEntry::encode` refuses it. `bad(t)` is the same line with the time `t` | |

The logs, each as a function of an attempt, with the positions of its entries and its end (`spec.md`, LP1). The prototype computed them and held each against `LogMap` (`notes.md`).

| Log | Entries | Positions | End |
| --- | --- | --- | --- |
| `E1(a)` | `a.e1.e2.e3` | 0, 45, 97 | 131 |
| `E2(a)` | `a.e1.e2.e3.e4.e5` | 0, 45, 97, 131, 176 | 214 |
| `E3(a)` | `a.e1.g3.e4.e5.e6` | 0, 45, 131, 176, 214 | 244 |
| `E4(a)` | `a.e1.g4.e5.e6.e7` | 0, 45, 176, 214, 244 | 277 |
| `TXT(a)` | `a.x1.x2.x3.x4.x5.x6.x7.x8.x9` | 0, 62, 114, 155, 196, 226, 289, 363, 399 | 434 |
| `LONG(a)` | `a.l1.l2.l3.l4` | 0, 16414, 32828, 32958 | 33007 |
| `HELD1(a)` | `a.h1` | 0 | 44 |
| `HELD2(a)` | `a.h1.h2.h3` | 0, 44, 87 | 126 |
| `NOTE_ONLY(a)` | `a.g3` | 0 | 86 |
| `NOTE_FIRST(a)` | `a.g3.e4` | 0, 86 | 131 |
| `NOTE_LAST(a)` | `a.e1.g3` | 0, 45 | 131 |
| `EDGE(a)` | `a.gx.e6` | 0, 18446744073709551584 | 18446744073709551614 |
| `MANY(a)` | `a.q×1001` | `34 × k` for the entry number `k`, from 0 | 34034 |
| `BIG(a)` | `a.big×65` | `16414 × k` | 1066910 |

`E2`, `E3` and `E4` are three versions of one log, the examples of 015, section 7: in `E3` the wrapper has dropped `e2` and `e3` and written `e6`, and in `E4` it has dropped `e4` too and written `e7`. The times of `g3` and `g4` are those of 015; the wrapper of 123 gives a note the time of the entry that made the drop necessary (123, CD11), which would be 03:00:05.000 and 03:00:06.000. `HELD2` is a later version of `HELD1`: a first part of 14 bytes of a line, and then the rest of the line in an entry with `continued`. 015 allows that log, and the wrapper of 121 does not write it today: it writes a line that has not ended only when the line fills an entry, so the first part of a cut line has 16 381 to 16 384 bytes (121, D4 and V4), as the first entry of `LONG`. The same holds for `e5` after `e4` in the examples of 015. `EDGE` has a note with more bytes than one line can hold. The stub compares none of this (LS5), so no answer of a case depends on it.

The logs of cases 22 to 25, for a number `L`; the position of every entry follows from the bytes of `q` and `n`:

| Log | Entries | Number of entries |
| --- | --- | --- |
| `SCAN(L)` | `q×(L+1+S)`, `n` | `L + 2 + S` |
| `NEAR(L)` | `q×(L+S)`, `n` | `L + 1 + S` |
| `PART(L)` | `n`, `q×(L+S)`, `n` | `L + 2 + S` |
| `FULL(L)` | `n×L`, `q×(S+1)`, `n` | `L + 2 + S` |
| `DRY(L)` | `q×(L+2+S)` | `L + 2 + S` |

The seed with several steps. `R_RR` is a rerun whose step `fetch` is reused and whose step `transform` is at its second attempt; `R_RF` is a run that failed at its first step and ran its hook.

```text
R_RR = RunSeed::new(&RR, 7, YL, Running, DAY)
  .rerun("alice", &RO.run_id, &transform, 2)
  .step(StepSeed::new(fetch, Reused).reused_from(&RO.run_id))
  .step(StepSeed::new(transform, Running)
      .attempt(AttemptSeed::new(1, ts("2026-12-10T04:00:01.000Z"))
          .ended_at(ts("2026-12-10T04:00:03.000Z")).exit_code(3).reason(FailureReason::ExitCode)
          .t1.t2)
      .attempt(AttemptSeed::new(2, ts("2026-12-10T04:01:03.000Z")).t3))

R_RF = RunSeed::new(&RF, 7, YL, Failed, PREV)
  .started_at(ts("2026-12-09T03:00:00.400Z")).ended_at(ts("2026-12-09T03:00:06.000Z"))
  .step(StepSeed::new(fetch, Failed)
      .attempt(AttemptSeed::new(1, ts("2026-12-09T03:00:01.000Z"))
          .ended_at(ts("2026-12-09T03:00:04.000Z")).exit_code(3).reason(FailureReason::ExitCode)
          .f1))
  .step(StepSeed::new(transform, NotRun).not_run(NotRunReason::StepFailed { step: fetch }))
  .step(StepSeed::new(load, NotRun).not_run(NotRunReason::StepFailed { step: fetch }))
  .step(StepSeed::new(key("on_failure.0"), Success)
      .attempt(AttemptSeed::new(1, ts("2026-12-09T03:00:05.000Z"))
          .ended_at(ts("2026-12-09T03:00:05.500Z")).exit_code(0)
          .m1))

R_RS = RunSeed::new(&RS, 1, YL, Running, DAY).manual("erin")
  .step(StepSeed::new(fetch, Running).attempt(A.s1))

STEPS = USERS.run(R_RR).run(R_RF).run(R_RS).unusable_run(&DEAD)
```

The positions in `STEPS`: `t1` 0, `t2` 47, end 100; `t3` 0, end 47; `f1` 0, end 47; `m1` 0, end 57; `s1` 0, end 41.

`SIX` is `USERS` with six runs, `SIX(0)` to `SIX(5)`, each `RunSeed::new(&SIX(k), 7, YL, status, DAY).manual("alice")` with the statuses `Queued`, `Running`, `NeedsAttention`, `Success`, `Failed` and `Cancelled`; the three last have `.ended_at(ts("2026-12-10T03:00:08.000Z"))`. `SIX(0)` has no step state. `SIX(1)` has `StepSeed::new(fetch, Running).attempt(E1(A))`. `SIX(2)`, `SIX(3)` and `SIX(5)` have `StepSeed::new(fetch, Success).attempt(done(E1(A)))`. `SIX(4)` has `StepSeed::new(fetch, Failed).attempt(E1(A).ended_at(ts("2026-12-10T03:00:07.000Z")).exit_code(3).reason(FailureReason::ExitCode))`.

`WF` is `one(E2(A)).run(R_RS).workflow(record(AW_L), YL).workflow(record(AW_S), YL).paused(paused(PP))`, where `record(text)` and `paused(text)` read the JSON text as an `AcceptedWorkflow` and as a `PausedState`.

`REUSE` is `STEPS.run(run_done(E1(A)))`: the run `RO`, which the step `fetch` of `RR` is reused from, with a log for its own step `fetch`. `REQ` is `USERS.run(run_of(E2(A)).request(RunRequestKind::Cancel, "carol", ts("2026-12-10T03:00:04.500Z")))`: the run of `one(E2(A))` with a cancel request.

The prototype gave `USERS`, `one(A)`, `STEPS`, `SIX` and `WF`, without their logs, to the stub of today: each is accepted (`notes.md`). `REUSE` and `REQ` were added by design 2 and were not run; they hold only what 151, RS10 promises to accept: one more run at an address of its own, and a request in a run.

## Values

`YL`, the copy of every run, 270 bytes, with the hash `sha256:e08d4f5051775c94de866aeddfa8bccab610b11f3c726e9943050345a5d148dc`; `pero_workflow::parse` reads it, with the steps `fetch`, `transform` and `load`:

```text
"format: 1\nname: portal-export\ndefaults:\n  timeout: 10m\nsteps:\n  - id: fetch\n    run: uv run fetch.py\n  - id: transform\n    needs: [fetch]\n    run: uv run transform.py\n  - id: load\n    needs: [transform]\n    run: uv run load.py\non_failure:\n  - run: ./quarantine_files.sh\n"
```

`UNREAD` is the text `"format: 1\nname: portal-export\nsteps: [\n"`, which `pero_workflow::parse` refuses.

```text
AW_L = {"format":1,"space":"team","workflow":"portal-export","version":7,"hash":"sha256:e08d4f5051775c94de866aeddfa8bccab610b11f3c726e9943050345a5d148dc","accepted_at":"2026-12-08T14:00:00.000Z","accepted_by":{"kind":"user","name":"alice"},"through":"reload","source_root":"/srv/pero/spaces/team/portal","source_file":"/srv/pero/spaces/team/portal/pero/portal-export.yaml"}
AW_S = {"format":1,"space":"sandbox","workflow":"portal-export","version":1,"hash":"sha256:e08d4f5051775c94de866aeddfa8bccab610b11f3c726e9943050345a5d148dc","accepted_at":"2026-12-09T10:15:00.000Z","accepted_by":{"kind":"user","name":"carol"},"through":"apply","source_root":"/home/carol/portal"}
PP   = {"format":1,"space":"team","workflow":"portal-export","paused":true,"changed_at":"2026-12-10T02:30:00.000Z","changed_by":{"kind":"user","name":"carol"}}
```

`J(x)`, the JSON text of the entry `x` in an answer (015, J1). For a line it is `{"kind":"line","at":"<at>","stream":"<out or err>","continued":<true or false>,"text":<the text as JSON>}`, and for a note `{"kind":"gap","at":"<at>","bytes":<bytes>,"lines":<lines>}`, with the values of the table of “Seeds”. Written out for the entries of 015 and for the texts that need an escape:

```text
J(e1) = {"kind":"line","at":"2026-12-10T03:00:02.500Z","stream":"out","continued":false,"text":"fetching page 1"}
J(e2) = {"kind":"line","at":"2026-12-10T03:00:02.731Z","stream":"err","continued":false,"text":"warning: slow response"}
J(e3) = {"kind":"line","at":"2026-12-10T03:00:03.004Z","stream":"out","continued":false,"text":"done"}
J(e4) = {"kind":"line","at":"2026-12-10T03:00:04.000Z","stream":"out","continued":false,"text":"fetching page 2"}
J(e5) = {"kind":"line","at":"2026-12-10T03:00:04.250Z","stream":"out","continued":true,"text":" (retry)"}
J(e6) = {"kind":"line","at":"2026-12-10T03:00:05.000Z","stream":"err","continued":false,"text":""}
J(e7) = {"kind":"line","at":"2026-12-10T03:00:06.000Z","stream":"out","continued":false,"text":"bye"}
J(g3) = {"kind":"gap","at":"2026-12-10T03:00:05.100Z","bytes":86,"lines":2}
J(g4) = {"kind":"gap","at":"2026-12-10T03:00:06.100Z","bytes":131,"lines":3}
J(gx) = {"kind":"gap","at":"2026-12-10T03:00:05.100Z","bytes":18446744073709551584,"lines":1}
J(x1) = {"kind":"line","at":"2026-12-10T03:00:02.100Z","stream":"out","continued":false,"text":"\u001b[31mFAILED\u001b[0m\u0007 3 rows\tskipped\r"}
J(x2) = {"kind":"line","at":"2026-12-10T03:00:02.200Z","stream":"err","continued":false,"text":"  gr\u00f6\u00dfe: 5 \u00b5s \u2713  "}
J(x6) = {"kind":"line","at":"2026-12-10T03:00:02.600Z","stream":"err","continued":false,"text":"2026-12-10T03:00:09.000Z out fake"}
J(x7) = {"kind":"line","at":"2026-12-10T03:00:02.700Z","stream":"out","continued":false,"text":"2026-12-10T03:00:09.000Z gap bytes=5 lines=1"}
J(x8) = {"kind":"line","at":"2026-12-10T03:00:02.800Z","stream":"out","continued":false,"text":"cafe\u0301"}
J(x9) = {"kind":"line","at":"2026-12-10T03:00:02.900Z","stream":"out","continued":false,"text":"caf\u00e9"}
J(h1) = {"kind":"line","at":"2026-12-10T03:00:02.500Z","stream":"out","continued":false,"text":"connecting as "}
J(h2) = {"kind":"line","at":"2026-12-10T03:00:05.500Z","stream":"out","continued":true,"text":"portal-reader"}
```

The whole answer for `E1` of an attempt that has ended, 455 bytes, and the answer for a log with no entry, 64 bytes:

```text
X_E1  = {"attempt":1,"entries":[{"position":"0","entry":{"kind":"line","at":"2026-12-10T03:00:02.500Z","stream":"out","continued":false,"text":"fetching page 1"}},{"position":"45","entry":{"kind":"line","at":"2026-12-10T03:00:02.731Z","stream":"err","continued":false,"text":"warning: slow response"}},{"position":"97","entry":{"kind":"line","at":"2026-12-10T03:00:03.004Z","stream":"out","continued":false,"text":"done"}}],"next":"131","more":false,"ended":true}
X_NONE = {"attempt":1,"entries":[],"next":"0","more":false,"ended":false}
```

`SS_A`, the step states of `run_of(a)` for every attempt `a` that is `A` with a log or without one:

```text
SS_A = [{"format":1,"run_id":"2026-12-10T03-00-00Z_k7f2","step":"fetch","status":"running","attempts":[{"number":1,"started_at":"2026-12-10T03:00:02.000Z"}]}]
```

The answers of the cases 8 to 34 below are what the prototype printed for the model of `spec.md`, section 6, and the model without its window agreed with `pero_state::FileStore::read_log` over the file with the same entries. A few answers follow from the same rules by arithmetic and were not printed; `notes.md` lists them.

## The builders

**1 (A; LS1).** No stub.

1. `A.log()` is `Some` of an empty slice, and `json(A.log())` is `[]`.
2. `json(E2(A).log())` is `[J(e1),J(e2),J(e3),J(e4),J(e5)]`, and `json(E3(A).log())` is `[J(e1),J(g3),J(e4),J(e5),J(e6)]`: `line` gives `continued` false, `continued` gives it true, and `gap` gives the note.
3. The order is the order of the calls: `json(A.e3.e1.log())` is `[J(e3),J(e1)]`, and `json(A.e1.e1.log())` is `[J(e1),J(e1)]`.
4. A builder refuses nothing: `json(A.bad.log())` is `[{"kind":"line","at":"2026-12-10T03:00:03.000Z","stream":"out","continued":false,"text":"two\nlines"}]`, and `json(A.gap(ts("2026-12-10T03:00:05.100Z"), 0, 0).log())` is `[{"kind":"gap","at":"2026-12-10T03:00:05.100Z","bytes":0,"lines":0}]`.
5. `text` takes a `&str` and a `String`: `A.line(t, O, "done")` equals `A.line(t, O, String::from("done"))`.
6. A log does not change the attempt: `json(&run_of(E2(A)).step_states())`, `json(&run_of(A).step_states())` and `json(&run_of(A.without_log()).step_states())` each equal `SS_A`.
7. The functions of 151 do not change the log: `E2(A).ended_at(ts("2026-12-10T03:00:07.000Z")).exit_code(0).signal(15).reason(FailureReason::Timeout).detail("x").process(4242, "linux:1:2").log()` equals `E2(A).log()`.

**2 (A; LS2).** No stub. `A.without_log().log()` is `None`, and so is `E2(A).without_log().log()`. `json(E2(A).without_log().e7.log())` is `[J(e7)]`, `json(A.without_log().g3.log())` is `[J(g3)]`, and `json(A.without_log().e5.log())` is `[J(e5)]`. `A.without_log().without_log() == A.without_log()`.

**3 (A; LS3; 5.2, 5.3).** No stub.

1. `A == A`, `E2(A) == E2(A)` and `E2(A).clone() == E2(A)`.
2. `A.e1 != A`; `A.e1.e2 != A.e2.e1`; `A != A.without_log()`; `A.e1 != A.continued(ts("2026-12-10T03:00:02.500Z"), O, "fetching page 1")`; `A.e1 != A.line(ts("2026-12-10T03:00:02.500Z"), E, "fetching page 1")`.
3. `A.e1.without_log() == A.without_log()`, and `A.without_log().e1 == A.e1`.
4. The calls of a log and the calls of 151 do not see each other’s order: `done(A.e1) == done(A).e1`.
5. `StepSeed::new(fetch, Running).attempt(E2(A)) != StepSeed::new(fetch, Running).attempt(A)`, and each equals itself built again.
6. `run_of(E2(A)) != run_of(A)`, though their `state()`, `context()`, `yaml()` and `step_states()` are equal; `run_of(E2(A)) == run_of(E2(A))`.
7. `one(E2(A)) != one(A)` and `one(E2(A)) == one(E2(A))`; `one(E2(A)).run_seed(&RO) == Some(&run_of(E2(A)))`, and it is not `Some(&run_of(A))`.
8. A function with the bound `T: Clone + Debug + PartialEq + Eq + Send + Sync + 'static` accepts `AttemptSeed`, `StepSeed`, `RunSeed` and `SeedLogError`; `SeedLogError` is a `std::error::Error`; and `RUN_LOG_SLACK` is a `u32`.

## The check of a seed

`X` is `ts("2026-12-10T03:00:05.100Z")`. “Refused with `c`” means: `Stub::new(seed, clock)`, or the call of `set_run` that the case names, is `Err(SeedError::RunLog { space, workflow, run_id, source })` with the three names of the address `RO` unless the case names another, and `*source == c`. Where a case writes `..` or leaves members out, it compares the members that it names. For every such error `std::error::Error::source()` of the `SeedError` is present and its text is `source.to_string()`.

**4 (A; LS4; 5.3).** Each seed is `one(a)`, and for the last row `one_done(a)`.

| The attempt `a` | Refused with |
| --- | --- |
| `A.e1.bad` | `Entry { step: fetch, attempt: 1, index: 1, source: LogEncodeError::LineFeed { index: 3 } }` |
| `A.line(X, O, "a"×16385)` | `Entry { step: fetch, attempt: 1, index: 0, source: LogEncodeError::TextTooLong { len: 16385 } }` |
| `A.e1.gap(X, 0, 2)` | `Entry { step: fetch, attempt: 1, index: 1, source: LogEncodeError::EmptyGap { bytes: 0, lines: 2 } }` |
| `A.e1.gap(X, 86, 0)` | `Entry { step: fetch, attempt: 1, index: 1, source: LogEncodeError::EmptyGap { bytes: 86, lines: 0 } }` |
| `A.e1.g3.e4.g4` | `SecondNote { step: fetch, attempt: 1, index: 3 }` |
| `A.gap(X, 18446744073709551615, 1)` | `End { step: fetch, attempt: 1 }` |
| `A.gap(X, 18446744073709551585, 1).e6`, whose end is `u64::MAX` | `End { step: fetch, attempt: 1 }` |
| `A.e1.gap(X, 18446744073709551605, 1).e6`, whose end is beyond `u64::MAX` | `End { step: fetch, attempt: 1 }` |
| `A.e1.bad`, in `one_done`: an attempt that has ended, of a step with the status `success` | as the first row |

For `Entry` the `source()` of the `SeedLogError` is present and is the `LogEncodeError`; for `SecondNote` and `End` it is absent. `one(A.bad.without_log())` is accepted: a missing log has nothing to check. The seeds beside the bounds are accepted: `one(A.line(X, O, "a"×16384))`, `one(A.gap(X, 18446744073709551614, 1))` and `one(EDGE(A))`.

Two more seeds, for the names of the place. `USERS.run(R)` with `R` equal to `R_RR` whose second attempt of `transform` is `AttemptSeed::new(2, ts("2026-12-10T04:01:03.000Z")).t3.bad(04:01:03.500)`: refused with `Entry { step: transform, attempt: 2, index: 1, source: LineFeed { index: 3 } }` and the names of `RR`. `USERS.run(R)` with `R` equal to `R_RF` whose attempt of `on_failure.0` has `.m1.gap(ts("2026-12-09T03:00:05.300Z"), 86, 2).gap(ts("2026-12-09T03:00:05.400Z"), 131, 3)` in the place of `.m1`: refused with `SecondNote { step: key("on_failure.0"), attempt: 1, index: 2 }` and the names of `RF`.

**5 (A; LS4, the order; LS6; 151, RS8 and RS9).**

1. Step 6 before step 8: `one(A.bad).run(RunSeed::new(&addr(ghost, portal-export, RZ.run_id), 1, YL, Queued, DAY))` → `Err(SeedError::NoSpace { space })` with `ghost`.
2. Step 7 before step 8, though the run of the log comes first: `one(A.bad).run(RunSeed::new(&RZ, 1, UNREAD, Queued, DAY))` → `Err(SeedError::RunCopy { run_id, .. })` with the run id of `RZ`.
3. The order of the runs: `one(A.bad).run(R)` with `R` equal to `R_RS` whose attempt is `A.s1.bad` → refused with `Entry { step: fetch, attempt: 1, index: 1, .. }` and the names of `RS`: `sandbox` comes before `team`. `one(A.bad).run(R)` with `R` equal to `R_RF` whose attempt of `fetch` has `.f1.bad(ts("2026-12-09T03:00:01.600Z"))` → `index: 1` and the names of `RF`, whose run id is the lesser.
4. The order of the steps. A step before a command of a hook: `USERS.run(R)` with `R` equal to `R_RF` with `.f1.bad(ts("2026-12-09T03:00:01.600Z"))` for `fetch` and `.m1.bad(ts("2026-12-09T03:00:05.300Z"))` for `on_failure.0` → `step: fetch`, with the names of `RF`. Two steps by their ids, set in the other order: `USERS.run(RunSeed::new(&RO, 7, YL, Running, DAY).manual("alice").step(StepSeed::new(transform, Running).attempt(AttemptSeed::new(1, ts("2026-12-10T03:00:08.000Z")).bad(03:00:08.500))).step(StepSeed::new(fetch, Success).attempt(done(A.e1.bad))))` → `Entry { step: fetch, attempt: 1, index: 1, .. }`. In both the test asserts that the expected key is the lesser of the two by `Ord` of `StepKey`.
5. The order of the attempts: `USERS.run(R)` with `R` equal to `R_RR` whose two attempts of `transform` have `.t1.t2.bad(04:00:02.950)` and `.t3.bad(04:01:03.500)` → `attempt: 1, index: 2`.
6. The order within a log, each as `one(a)`. `A.g3.g4.bad` → `SecondNote { index: 1 }`. `A.bad.g3.g4` → `Entry { index: 0, source: LineFeed { index: 3 } }`. `A.e1.g3.gap(X, 0, 0)` → `Entry { index: 2, source: EmptyGap { bytes: 0, lines: 0 } }`: `encode` is asked before the note is counted. `A.gap(X, 18446744073709551615, 1).bad` → `Entry { index: 1, .. }`: the entries before the end.
7. `set_run` makes the same steps for its run, in the same order. `start(one(E2(A)))`: `stub.set_run(RunSeed::new(&addr(ghost, portal-export, RZ.run_id), 1, YL, Queued, DAY).step(StepSeed::new(fetch, Running).attempt(A.bad)))` → `NoSpace` with `ghost`; `stub.set_run(RunSeed::new(&RZ, 1, UNREAD, Queued, DAY).step(StepSeed::new(fetch, Running).attempt(A.bad)))` → `RunCopy`; `stub.set_run(RunSeed::new(&addr(ghost, portal-export, RZ.run_id), 1, UNREAD, Queued, DAY))`, a run with the faults of step 6 and of step 7 → `NoSpace` with `ghost`, and not `RunCopy`: step 6 comes before step 7 (151, RV2 with RS9; code review 1 of 151, finding 1); `stub.set_run(run_of(A.bad))` → refused with `Entry { step: fetch, attempt: 1, index: 0, source: LineFeed { index: 3 } }`. Unchanged after the four.

**6 (A; LS5).** `start` is `Ok`, and the snapshot equals the seed, for each of: `RETRY`, which is `USERS.run(RunSeed::new(&RO, 7, YL, Running, DAY).manual("alice").step(StepSeed::new(fetch, WaitingForRetry).retry_at(ts("2026-12-10T03:01:04.000Z")).attempt(E1(A).ended_at(ts("2026-12-10T03:00:04.000Z")).exit_code(3).reason(FailureReason::ExitCode))))`, a log of an attempt that has ended in a step that waits; `one(A.without_log())`; `one_done(A.without_log())`; `one_done(A)`; `one(NOTE_ONLY(A))`; `one(NOTE_FIRST(A))`; `one(NOTE_LAST(A))`; `one(E4(A))`, where an entry with `continued` follows the note; `one(TXT(A))`; `one(A.big)`; `one(MANY(A))`; `one(EDGE(A))`; `STEPS`, with a log for each of two attempts of one step and for a command of a hook; and `SIX`. For each of these seeds but `one_done(A.without_log())`, `STEPS` and `SIX`, `log(alice, RO, fetch)` is answered 200; cases 29, 32 and 38 read the logs of the two others.

## The stub as a value

**7 (A; LS6, LS7; 151, RV2 to RV4).** `start(one(E2(A)))`.

1. `stub.set_run(run_of(A.e1.bad))` → refused with `Entry { step: fetch, attempt: 1, index: 1, source: LineFeed { index: 3 } }`. As before, and `log(alice, RO, fetch)` → all of `E2`.
2. `stub.set_run(run_of(E3(A)))` is `Ok`. The snapshot equals `one(E3(A))`, and `stub.snapshot().run_seed(&RO) == Some(&run_of(E3(A)))`. `log(alice, RO, fetch)` → all of `E3`.
3. A log is replaced by a shorter one: `stub.set_run(run_of(E1(A)))` is `Ok`, and `log(alice, RO, fetch)` → all of `E1`.
4. By a missing one: `stub.set_run(run_of(A.without_log()))` is `Ok`, and `log(alice, RO, fetch)` → `[]`, next 0, no more.
5. By the first again: `stub.set_run(run_done(E2(A)))` is `Ok`, and `log(alice, RO, fetch)` → all of `E2`, ended. The snapshot equals `one_done(E2(A))`.
6. `other = Stub::new(stub.snapshot(), Arc::new(clock.clone()))` is `Ok`, and through `other`: `log(alice, RO, fetch)` → all of `E2`, ended; `log(alice, RO, fetch; attempt 1, after 97, limit 1)` → `[e3@97]`, next 131, more, ended.

## The answer

**8 (A; LG1, LP1, LE1, LT1, LR4; 5.5).** `start(one_done(E1(A)))`: `log(alice, RO, fetch)` → 200 exactly `X_E1`. `start(one(E2(A)))`: `log(alice, RO, fetch)` → all of `E2`, which is `[e1@0, e2@45, e3@97, e4@131, e5@176]`, next 214, no more; `log(alice, RO, fetch; attempt 1)` → the same. `start(one(A))`: `log(alice, RO, fetch)` → 200 exactly `X_NONE`. Unchanged.

**9 (A; LT1, LT2).** `start(one(E2(A)))`. Each is a tail, `log(alice, RO, fetch; …)`, and each answer has next 214 and no more:

| Members | Entries |
| --- | --- |
| `limit 1` | `[e5@176]` |
| `limit 2` | `[e4@131, e5@176]` |
| `limit 5`, `limit 6`, `limit 1000`, `limit 4294967295` | all five |
| `max_bytes 214`, `max_bytes 4294967295` | all five |
| `max_bytes 213` | `[e2@45, e3@97, e4@131, e5@176]` |
| `max_bytes 83` | `[e4@131, e5@176]` |
| `max_bytes 82`, `max_bytes 1` | `[e5@176]` |
| `limit 3, max_bytes 83` | `[e4@131, e5@176]` |

Unchanged.

**10 (A; LP2, LF1, LF2 point 2).** `start(one(E2(A)))`. `log(alice, RO, fetch; attempt 1, after p)`:

| `p` | Answer |
| --- | --- |
| 0 | all of `E2` |
| 45 | `[e2@45, e3@97, e4@131, e5@176]`, next 214, no more |
| 97 | `[e3@97, e4@131, e5@176]`, next 214, no more |
| 131 | `[e4@131, e5@176]`, next 214, no more |
| 176 | `[e5@176]`, next 214, no more |
| 214 | `[]`, next 214, no more |
| 5, 44, 46, 96, 213, 215, 18446744073709551615 | invalid naming the digits of `p` |

`log(alice, RO, fetch; attempt 1, after 44, search "page")` and `…; attempt 1, after 44, limit 1` → invalid naming `44`. Unchanged.

**11 (A; LF2 point 1, LF3, LT2).** `start(one(E2(A)))`. `log(alice, RO, fetch; attempt 1, …)`:

| Members | Answer |
| --- | --- |
| `after 0, limit 2` | `[e1@0, e2@45]`, next 97, more |
| `after 97, limit 2` | `[e3@97, e4@131]`, next 176, more |
| `after 176, limit 2` | `[e5@176]`, next 214, no more |
| `after 0, limit 4` | `[e1@0, e2@45, e3@97, e4@131]`, next 176, more |
| `after 0, limit 5` | all of `E2` |
| `after 0, max_bytes 97` | `[e1@0, e2@45]`, next 97, more |
| `after 0, max_bytes 96` | `[e1@0]`, next 45, more |
| `after 0, max_bytes 1` | `[e1@0]`, next 45, more |
| `after 214, limit 1` | `[]`, next 214, no more |

Unchanged.

**12 (A; LP1, LP2, LF4, LT1; the note).** `start(one(E3(A)))`. `log(alice, RO, fetch; …)`:

| Members | Answer |
| --- | --- |
| none | all of `E3`: `[e1@0, g3@45, e4@131, e5@176, e6@214]`, next 244, no more |
| `limit 2` | `[e5@176, e6@214]`, next 244, no more |
| `limit 4` | `[g3@45, e4@131, e5@176, e6@214]`, next 244, no more |
| `attempt 1, after 0` | all of `E3` |
| `attempt 1, after p` for `p` of 45, 46, 97 and 130 | `[g3@45, e4@131, e5@176, e6@214]`, next 244, no more |
| `attempt 1, after 131` | `[e4@131, e5@176, e6@214]`, next 244, no more |
| `attempt 1, after 244` | `[]`, next 244, no more |
| `attempt 1, after p` for `p` of 44, 132, 175 and 245 | invalid naming the digits of `p` |
| `attempt 1, after 97, limit 1` | `[g3@45]`, next 131, more: the note below `after`, and `next` above it |
| `attempt 1, after 0, limit 2` | `[e1@0, g3@45]`, next 131, more |

Unchanged.

**13 (A; LP1; against `LogMap`).** For each log `L` of `E1`, `E2`, `E3`, `E4`, `TXT`, `LONG`, `HELD2`, `NOTE_FIRST` and `NOTE_LAST`: `start(one(L(A)))`, and `log(alice, RO, fetch; limit 1000, max_bytes 1048576)` → all of `L`. The test then writes the file of the log: `LogHeader { gap_at }.encode`, with `gap_at` the position that the table of “Seeds” gives the note of `L`, or `None` for a log without a note, and after it `LogEntry::encode` of every entry of `L(A).log()`, in order. With `header_len` from `LogHeader::decode` of the first bytes, `map` is `LogMap::with_gap(header_len, gap_at, &note)` or `LogMap::without_gap(header_len)`. For the entry number `k` of the answer, which starts at the offset `o(k)` of the file: `map.position_of(o(k))` is its `position`, and `map.offset_of(position)` is `o(k)`. And `map.position_of` of the length of the file is the `next` of the answer.

**14 (A; LP2, LS5; the note at an end).** `log(alice, RO, fetch; …)`:

| Seed | Members | Answer |
| --- | --- | --- |
| `one(NOTE_ONLY(A))` | none | `[g3@0]`, next 86, no more |
| | `attempt 1, after p` for `p` of 0, 1 and 85 | `[g3@0]`, next 86, no more |
| | `attempt 1, after 86` | `[]`, next 86, no more |
| | `attempt 1, after 87` | invalid naming `87` |
| `one(NOTE_FIRST(A))` | none, and `attempt 1, after p` for `p` of 0 and 50 | `[g3@0, e4@86]`, next 131, no more |
| | `attempt 1, after 86` | `[e4@86]`, next 131, no more |
| | `attempt 1, after 131` | `[]`, next 131, no more |
| `one(NOTE_LAST(A))` | none | `[e1@0, g3@45]`, next 131, no more |
| | `attempt 1, after p` for `p` of 45 and 100 | `[g3@45]`, next 131, no more |
| | `attempt 1, after 131` | `[]`, next 131, no more |
| | `attempt 1, after 132` | invalid naming `132` |

**15 (A; LS4, LP1, LP2; the largest log).** `start(one(EDGE(A)))`. `log(alice, RO, fetch)` → `[gx@0, e6@18446744073709551584]`, next 18446744073709551614, no more; `…; attempt 1, after 5` → the same; `…; attempt 1, after 18446744073709551584` → `[e6@18446744073709551584]`, next 18446744073709551614, no more; `…; attempt 1, after 18446744073709551614` → `[]`, next 18446744073709551614, no more; `…; attempt 1, after 18446744073709551615` → invalid naming `18446744073709551615`. The numbers are compared as `u64`, not as floating point. Unchanged.

**16 (A; LE1).** `start(one(TXT(A)))`. `log(alice, RO, fetch)` → all of `TXT`: `[x1@0, x2@62, x3@114, x4@155, x5@196, x6@226, x7@289, x8@363, x9@399]`, next 434, no more. Read as a `RunLogResponse` with `decode_response::<RunLogRequest>(200, body)`, the text of the first entry has 32 bytes, begins with the byte `0x1b` and ends with a carriage return; the text of the second begins and ends with two spaces; the text of the fifth is empty; and the texts of the last two differ, with 6 and 5 bytes. `log(alice, RO, fetch; limit 2)` → `[x8@363, x9@399]`, next 434, no more. Unchanged.

## The search

**17 (A; LQ1).** `start(one(E2(A)))`. `log(alice, RO, fetch; …)`, each with next 214 and no more:

| Members | Entries |
| --- | --- |
| `search "page"` | `[e1@0, e4@131]` |
| `search "page", limit 2`: the three lines that are passed over count against no limit | `[e1@0, e4@131]` |
| `search "page", limit 1` | `[e4@131]` |
| `search "page", max_bytes 90` | `[e1@0, e4@131]` |
| `search "page", max_bytes 89` | `[e4@131]` |
| `search "Page"`, `search "out"`, `search "err"`, `search "2026"`, `search "+"` | `[]` |
| `search "done"` | `[e3@97]` |
| `search "(retry)"` | `[e5@176]` |
| `attempt 1, after 0, search "page"` | `[e1@0, e4@131]` |
| `attempt 1, after 45, search "page"` | `[e4@131]` |
| `attempt 1, after 0, search "zzz"` | `[]` |
| `attempt 1, after 214, search "page"` | `[]` |

`start(one(TXT(A)))`. `log(alice, RO, fetch; search t)`, each with next 434 and no more; the search text is given as the JSON text that is sent:

| `t` | Entries |
| --- | --- |
| `"\u001b[31m"`, `"\t"`, `"\r"`, `"\u0007"` | `[x1@0]` |
| `"\u00b5"`, and `"  "` of two spaces | `[x2@62]` |
| `"Error"` | `[x3@114]` |
| `"error"` | `[x4@155]` |
| `"rror: disk"` | `[x3@114, x4@155]` |
| `"out"` | `[x6@226]` |
| `"gap"` | `[x7@289]` |
| `"2026-12-10T03:00:09.000Z"` | `[x6@226, x7@289]` |
| `"2026-12-10T03:00:02"`: the time of a line is not searched | `[]` |
| `"\u00e9"` | `[x9@399]` |
| `"e\u0301"` | `[x8@363]` |
| `"caf"` | `[x8@363, x9@399]` |

Unchanged.

**18 (A; LQ3, LG2; 013, code review 1, finding 5).** `start(one(E2(A)))`: `log(alice, RO, fetch; search " ")` → `[e1@0, e2@45, e4@131, e5@176]`, next 214, no more, a status 200 and not 400; `log(alice, RO, fetch; attempt 1, after 0, search " ")` → the same. `start(one(TXT(A)))`: `log(alice, RO, fetch; search " ")` → `[x1@0, x2@62, x3@114, x4@155, x6@226, x7@289]`, next 434, no more. And the empty text is no request: with `b` the body of `log(alice, RO, fetch; search "")`, `call(alice, "run_log", b)` is `refused(RunLogRequest, b)`. Unchanged.

**19 (A; LQ2).** `start(one(E3(A)))`. `log(alice, RO, fetch; …)`, each with next 244 and no more:

| Members | Entries |
| --- | --- |
| `search "page"` | `[e1@0, g3@45, e4@131]` |
| `search "page", limit 2`: the note is an entry of the answer | `[g3@45, e4@131]` |
| `search "page", limit 1` | `[e4@131]` |
| `search "zzz"`: the note alone | `[g3@45]` |
| `attempt 1, after 0, search "zzz"` | `[g3@45]` |
| `attempt 1, after 97, search "zzz"` | `[g3@45]` |
| `attempt 1, after 131, search "zzz"` | `[]` |
| `attempt 1, after 0, search "page"` | `[e1@0, g3@45, e4@131]` |

Unchanged.

## Long lines and the limits

**20 (A; LE1, LT2, LF2, LF4, LQ1; a long line).** `start(one(LONG(A)))`. `log(alice, RO, fetch; …)`:

| Members | Answer |
| --- | --- |
| none | all of `LONG`: `[l1@0, l2@16414, l3@32828, l4@32958]`, next 33007, no more |
| `max_bytes 20000` | `[l2@16414, l3@32828, l4@32958]`, next 33007, no more: the first entry has `continued` |
| `max_bytes 100` | `[l4@32958]`, next 33007, no more |
| `attempt 1, after 0, max_bytes 100` | `[l1@0]`, next 16414, more: the first entry is taken though it is larger |
| `attempt 1, after 0, max_bytes 32828` | `[l1@0, l2@16414]`, next 32828, more |
| `attempt 1, after 0, max_bytes 32827` | `[l1@0]`, next 16414, more |
| `attempt 1, after 16414` | `[l2@16414, l3@32828, l4@32958]`, next 33007, no more |
| `attempt 1, after 16384` | invalid naming `16384` |
| `search "ab"`, `search "bc"`: a text across two entries is not found | `[]`, next 33007, no more |
| `search "c"` | `[l3@32828]`, next 33007, no more |
| `search "a"` | `[l1@0, l4@32958]`, next 33007, no more |

In the first answer the texts of the first three entries, joined, are `"a"×16384`, then `"b"×16384`, then `"c"×100`: the line as the command wrote it. Unchanged.

**21 (A; LT2; the limits of the contract).** `start(one(MANY(A)))`. `log(alice, RO, fetch; …)`, where “entries `i` to `j`” are `q` at the positions `34 × k` for `k` from `i` to `j`:

| Members | Answer |
| --- | --- |
| none | entries 801 to 1000, next 34034, no more: 200 entries |
| `limit 1000`, `limit 1001`, `limit 4294967295` | entries 1 to 1000, next 34034, no more: 1000 entries |
| `attempt 1, after 0` | entries 0 to 199, next 6800, more |
| `attempt 1, after 0, limit 4294967295` | entries 0 to 999, next 34000, more |
| `attempt 1, after 34000, limit 4294967295` | entry 1000, next 34034, no more |

`start(one(BIG(A)))`, with `big` at the positions `16414 × k`:

| Members | Answer |
| --- | --- |
| none | entries 50 to 64, next 1066910, no more: 15 entries, 246 210 bytes |
| `max_bytes 1048576`, `max_bytes 4294967295`, `max_bytes 1034082` | entries 2 to 64, next 1066910, no more: 63 entries, 1 034 082 bytes |
| `max_bytes 1034081` | entries 3 to 64, next 1066910, no more: 62 entries |
| `max_bytes 1` | entry 64, next 1066910, no more |
| `attempt 1, after 0` | entries 0 to 14, next 246210, more |
| `attempt 1, after 0, max_bytes 4294967295` | entries 0 to 62, next 1034082, more |

`log` holds LT2 on each of these answers, the bound of the body among it. Unchanged.

## The cut read

In cases 22 to 25 every position is a formula of `S`, and `n@p` is the entry `n` at the position `p`. Every request is `log(alice, RO, fetch; attempt 1, after a, search "needle", limit L)` unless the case says otherwise; “the first answer” has `a` equal to 0, and “the second” has `a` equal to the `next` that this file gives for the first.

**22 (A; LF2 point 3, LF3; an answer without an entry).** For each `L` of 1, 2 and 3: `start(one(SCAN(L)(A)))`. The first answer → `[]`, next `34 × (L + 1 + S)`, more: a body with no entry and with `more` true. The second → `[n@34×(L+1+S)]`, next `34 × (L + 1 + S) + 36`, no more. And with `limit L + 1` from 0 → `[n@34×(L+1+S)]`, next `34 × (L + 1 + S) + 36`, no more, in one answer. With the default limit: `start(one(SCAN(200)(A)))`, `log(alice, RO, fetch; attempt 1, after 0, search "needle")` → `[]`, next `34 × (201 + S)`, more. Unchanged.

**23 (A; LF2 point 3; a cut answer with entries).** For each `L` of 1, 2 and 3: `start(one(PART(L)(A)))`: the first answer → `[n@0]`, next `36 + 34 × (L + S)`, more: a `next` that is not right after the last entry of the answer; the second → `[n@36+34×(L+S)]`, next `72 + 34 × (L + S)`, no more. `start(one(FULL(L)(A)))`: the first answer → `n` at the positions `36 × k` for `k` from 0 to `L − 1`, next `36 × L + 34 × (S + 1)`, more: `L` entries and a cut; the second → `[n@36×L+34×(S+1)]`, next `36 × (L + 1) + 34 × (S + 1)`, no more. Unchanged.

**24 (A; LF2 points 2 and 3; an empty end, and a log that stays clear).** For each `L` of 1, 2 and 3: `start(one(DRY(L)(A)))`: the first answer → `[]`, next `34 × (L + 1 + S)`, more; the second → `[]`, next `34 × (L + 2 + S)`, no more: after an answer that asked the client to read on, nothing comes. `start(one(NEAR(L)(A)))`: the first answer → `[n@34×(L+S)]`, next `34 × (L + S) + 36`, no more: the log has exactly as many entries as the window, and the answer is not cut. Unchanged.

**25 (A; LF3, LT1; what is never cut).** For each `L` of 1, 2 and 3, `start(one(SCAN(L)(A)))`:

1. Without a search: `follow(alice, RO, fetch, 1; limit L)`: every answer with `more` true holds exactly `L` entries; the entries of all answers, joined, are `q` at the positions `34 × k` for `k` from 0 to `L + S`, and then `n@34×(L+1+S)`; and the last answer has the next `34 × (L + 1 + S) + 36`.
2. Without `after`: `log(alice, RO, fetch; search "needle", limit L)` → `[n@34×(L+1+S)]`, next `34 × (L + 1 + S) + 36`, no more.

And for a search from the end that passes over more lines than any window: `start(one(A.n.q×(L+5+S)))`, `log(alice, RO, fetch; search "needle", limit L)` → `[n@0]`, next `36 + 34 × (L + 5 + S)`, no more. `start(one(DRY(L)(A)))`, `log(alice, RO, fetch; search "needle")` → `[]`, next `34 × (L + 2 + S)`, no more. Unchanged.

## Following

**26 (A; LF5, LF4, LS6, LG4; a log whose middle is dropped twice under a follower).** `start(one(E2(A)))`. Every request is `log(alice, RO, fetch; attempt 1, …)`.

1. `after 0, limit 2` → `[e1@0, e2@45]`, next 97, more.
2. `stub.set_run(run_of(E3(A)))` is `Ok`. `after 97, limit 1` → `[g3@45]`, next 131, more.
3. `stub.set_run(run_of(E4(A)))` is `Ok`. `after 131` → `[g4@45, e5@176, e6@214, e7@244]`, next 277, no more.
4. `after 277` → `[]`, next 277, no more: nothing new, and the attempt has not ended.
5. `stub.set_run(run_done(E4(A)))` is `Ok`. `after 277` → `[]`, next 277, no more, ended: the whole log.

The position 45 came three times, with `e2`, with `g3` and with `g4`: a position alone is no key of an entry. The lines that the follower got are `e1`, `e2`, `e5`, `e6` and `e7`, each once and in order, and no `next` was below the `after` of its request. The snapshot equals `one_done(E4(A))`.

**27 (A; LF5; a walk gives every entry once).** For each log `L` of `E2`, `E3`, `E4` and `TXT`, `start(one(L(A)))`, and for each of the members `limit 1`, `limit 2`, `limit 3`, `max_bytes 60`, `max_bytes 100` and none: the entries of all answers of `follow(alice, RO, fetch, 1; members)`, joined, are all of `L`, each entry once and in order, and the last answer has the end of `L` as `next`. With a search, and no `limit`: the entries of `follow(alice, RO, fetch, 1; search "page")` are `[e1@0, e4@131]` for `E2` and `[e1@0, g3@45, e4@131]` for `E3`. Unchanged.

**28 (A; LF5, LE1; a line that stays cut short until the stream goes on).** `start(one(HELD1(A)))`.

1. `log(alice, RO, fetch)` → `[h1@0]`, next 44, no more: the line has no end yet, and the answer does not say so.
2. `log(alice, RO, fetch; attempt 1, after 44)` → `[]`, next 44, no more.
3. `stub.set_run(run_of(HELD2(A)))` is `Ok`. `log(alice, RO, fetch; attempt 1, after 44)` → `[h2@44, h3@87]`, next 126, no more: the first entry has `continued`, and the texts of `h1` and `h2`, joined, are `connecting as portal-reader`.
4. `stub.set_run(run_done(HELD2(A)))` is `Ok`. `log(alice, RO, fetch; attempt 1, after 126)` → `[]`, next 126, no more, ended.

The snapshot equals `one_done(HELD2(A))`.

## The run, the step and the attempt

**29 (A; LR3, LR4).** `start(STEPS)`.

| Request | Answer |
| --- | --- |
| `log(alice, RR, transform)` | `[t3@0]`, next 47, no more, attempt 2 |
| `log(alice, RR, transform; attempt 2)` | the same |
| `log(alice, RR, transform; attempt 1)` | `[t1@0, t2@47]`, next 100, no more, ended |
| `log(alice, RR, transform; attempt 1, after 47)` | `[t2@47]`, next 100, no more, ended |
| `log(alice, RR, transform; attempt 2, after 47)` | `[]`, next 47, no more, attempt 2 |
| `log(alice, RR, transform; attempt 2, after 100)` | invalid naming `100`: a position of the log of the other attempt |
| `log(alice, RF, fetch)` | `[f1@0]`, next 47, no more, ended |
| `log(erin, RS, fetch)` | `[s1@0]`, next 41, no more |

Unchanged.

**30 (A; LR3, LR4, LF5; a new attempt beside a follower).** `start(one(E1(A)))`. `log(alice, RO, fetch)` → all of `E1`: next 131, no more, attempt 1. Then `stub.set_run(R)` is `Ok`, with `R` equal to `RunSeed::new(&RO, 7, YL, Running, DAY).manual("alice").step(StepSeed::new(fetch, Running).attempt(E1(A).ended_at(ts("2026-12-10T03:00:04.000Z")).exit_code(3).reason(FailureReason::ExitCode)).attempt(AttemptSeed::new(2, ts("2026-12-10T03:01:04.000Z")).b1))`.

- `log(alice, RO, fetch; attempt 1, after 131)` → `[]`, next 131, no more, ended: the follower of the first attempt has its whole log.
- `log(alice, RO, fetch)` → `[b1@0]`, next 40, no more, attempt 2.
- `log(alice, RO, fetch; attempt 2, after 0)` → `[b1@0]`, next 40, no more, attempt 2.
- `log(alice, RO, fetch; attempt 1)` → all of `E1`, ended.

The snapshot equals `USERS.run(R)`.

**31 (A; LR2, LR3, FS3).** `start(STEPS)`. Each → not found naming the text of the step key of the request:

- no state: `log(alice, RR, load)`; `log(alice, RR, load; attempt 1)`; `log(alice, RF, nosuch)`, `log(alice, RF, on_failure.1)` and `log(alice, RF, on_success.0)`, keys that the copy does not have; `log(alice, RR, on_failure.0)`, a command of a hook that has not run;
- a state and no attempt: `log(alice, RR, fetch)` and `log(alice, RR, fetch; attempt 1)`, the reused step; `log(alice, RF, transform)` and `log(alice, RF, load; attempt 1)`, steps that were not run;
- no such attempt: `log(alice, RR, transform; attempt 3)`, `…; attempt 0` and `…; attempt 4294967295`; `log(alice, RF, fetch; attempt 2)`.

Then `start(REUSE)`, in which the run that `RR` reuses `fetch` from has a log for that step: `log(alice, RO, fetch)` → all of `E1`, ended; and `log(alice, RR, fetch)` and `log(alice, RR, fetch; attempt 1)` → not found naming `fetch`, as with `STEPS`: the stub does not follow `reused_from` to the log of the other run (112, N7).

No message is compared with a text or with another answer. Unchanged, for both seeds.

**32 (A; LR3, LE1; the command of a hook).** `start(STEPS)`. `log(alice, RF, on_failure.0)`, whose body has `"step":"on_failure.0"` → `[m1@0]`, next 57, no more, ended; `log(alice, RF, on_failure.0; attempt 1, after 57)` → `[]`, next 57, no more, ended. Unchanged.

**33 (A; LR1, FS3).** `start(STEPS)`. Each → not found naming the run id of the request: `log(alice, NONE, fetch)`; `log(alice, DEAD, fetch)`, the unusable address; `log(carol, addr(sandbox, portal-export, RR.run_id), transform)`, the run id of a run of another space; `log(alice, addr(team, other-wf, RF.run_id), fetch)`, of a run of another workflow; and `log(alice, NONE, nosuch; attempt 9, after 7)`. Unchanged.

**34 (A; LR5, LR6).** `log(alice, RO, fetch; …)`:

| Seed | Members | Answer |
| --- | --- | --- |
| `one(A)`, a log with no entry | none, and `attempt 1, after 0` | 200 exactly `X_NONE` |
| | `search "x", limit 1, max_bytes 1`, and `attempt 1, after 0, search "x"` | `[]`, next 0, no more |
| | `attempt 1, after 5` | invalid naming `5` |
| `one_done(A)`, the same of an attempt that has ended | none, and `attempt 1, after 0` | `[]`, next 0, no more, ended |
| | `attempt 1, after 5` | invalid naming `5` |
| `one(A.without_log())`, a missing log | none, and `attempt 1, after 0` | 200 exactly `X_NONE` |
| | `attempt 1, after 5` | invalid naming `5` |
| `one_done(A.without_log())`, a missing log of an attempt that has ended | none; `attempt 1`; `attempt 1, after 0`; `attempt 1, after 5`; `search "x"` | not found naming `fetch` |

Unchanged, for each.

## The order of the checks, and callers

`ORD` is `STEPS.run(run_done(A.without_log()))`.

**35 (A; LG2, LR5; 5.7).** `start(ORD)`. Each request has the faults of two rows of `spec.md`, 5.7, and is answered for the first:

| Request | Answer |
| --- | --- |
| `call(1999, "run_log", b)` and `call(alice, "run_log", b)`, with `b` the body of `log(alice, RR, transform; limit 0)` | `refused(RunLogRequest, b)` |
| `log(1999, addr(ghost, portal-export, NONE.run_id), fetch)` | `no_user(1999)` |
| `log(dave, NONE, fetch)` | `no_space("team")` |
| `log(erin, RR, transform; attempt 3)` | `no_space("team")` |
| `log(alice, NONE, nosuch; attempt 9, after 7)` | not found naming the run id of `NONE` |
| `log(alice, RR, load; attempt 9, after 7)` | not found naming `load` |
| `log(alice, RR, transform; attempt 3, after 7)` | not found naming `transform`, and not `invalid` |
| `log(alice, RO, fetch; attempt 1, after 7)`, a missing log of an attempt that has ended | not found naming `fetch`, and not `invalid` |
| `log(alice, RR, transform; attempt 1, after 7)` | invalid naming `7` |
| `log(alice, RR, transform; attempt 1, after 7, search "x", limit 2)` | invalid naming `7` |

Unchanged.

**36 (A; LC1, LC2, LC3).** `start(STEPS)`.

- A caller that the seed does not have: `log(1999, RR, transform)` and `log(1999, addr(ghost, portal-export, NONE.run_id), fetch)` → `no_user(1999)`; the same two for the user id 0 → `no_user(0)`.
- Every level passes: `log(u, RR, transform)` for `u` of `alice`, `bob` and `carol` → `[t3@0]`, next 47, no more, attempt 2. None is answered `forbidden`.
- No level: `log(dave, RR, transform)` → `no_space("team")`; `log(dave, RS, fetch)` → `no_space("sandbox")`; `log(erin, RR, transform)` → `no_space("team")`; `log(alice, RS, fetch)` and `log(bob, RS, fetch)` → `no_space("sandbox")`.
- A space that the seed does not have, with the message of a space that the caller does not see: `log(alice, addr(ghost, portal-export, RR.run_id), transform)` and `log(carol, …)` of the same address → `no_space("ghost")`.
- `log(erin, RS, fetch)` and `log(carol, RS, fetch)` → `[s1@0]`, next 41, no more.

Unchanged.

**37 (A; LG2; requests that do not read).** `start(STEPS)`. `B` is `"space":"team","workflow":"portal-export","run_id":"2026-12-10T04-00-00Z_r2r2"`. For the user id 1999 and for `alice` alike, `call(u, "run_log", b)` is `refused(RunLogRequest, b)` for each `b` of: no body; `[]`; `{B}`, without a step; `{"space":"team","workflow":"portal-export","step":"transform"}`, without a run id; `{B,"step":"Bad Step"}`; `{B,"step":""}`; `{B,"step":"on_nothing.0"}`; `{"space":"Bad Name","workflow":"portal-export","run_id":"2026-12-10T04-00-00Z_r2r2","step":"transform"}`; `{"space":"team","workflow":"portal-export","run_id":"yesterday","step":"transform"}`; `{B,"step":"transform","unknown":1}`; `{B,"step":"transform","limit":0}`, and the same with `-1`, `"3"` and `4294967296`; `{B,"step":"transform","max_bytes":0}`; `{B,"step":"transform","attempt":-1}`, and the same with `"1"` and `4294967296`; `{B,"step":"transform","after":"0"}`, an `after` without `attempt`; `{B,"step":"transform","attempt":1,"after":0}`, and the same with `"-1"`, `"01"`, `""` and `"18446744073709551616"`; `{B,"step":"transform","search":""}`; `{B,"step":"transform","search":5}`; and `{B,"step":"transform","attempt":1,"after":"0","search":""}`. And a body of `MAX_REQUEST_BYTES + 1` letters `a` → `refused(RunLogRequest, body)` with the status 413.

Requests that read, as `alice`: `{B,"step":"transform","limit":4294967295,"max_bytes":4294967295}` → `[t3@0]`, next 47, no more, attempt 2; `{B,"step":"transform","attempt":1,"after":null}` → `[t1@0, t2@47]`, next 100, no more, ended, the tail, because `null` reads as no `after`; `{B,"step":"transform","attempt":0}` → not found naming `transform`; `{B,"step":"transform","attempt":1,"after":"18446744073709551615"}` → invalid naming `18446744073709551615`; `{B,"step":"on_failure"}`, a step id that looks like the name of a list → not found naming `on_failure`. Unchanged.

## The codes, and what does not change

**38 (A; LX1, LR4).** `start(SIX)`. `log(alice, SIX(0), fetch)` → not found naming `fetch`: the queued run has no step state, and the answer is not `conflict`. `log(alice, SIX(1), fetch)` → all of `E1`. `log(alice, SIX(k), fetch)` for `k` of 2 to 5, the runs with the statuses `needs_attention`, `success`, `failed` and `cancelled` → all of `E1`, ended. Unchanged.

Then `start(WF)`: `log(alice, RO, fetch)` → all of `E2`, for a run of a workflow that is paused, in a space that the folder manages. `call(carol, "workflow_resume", {"space":"team","workflow":"portal-export"})` is 200, and `log(alice, RO, fetch)` → all of `E2`. `log(erin, RS, fetch)` → `[s1@0]`, next 41, no more, in a space that the API manages. `call(carol, "workflow_delete", {"space":"sandbox","workflow":"portal-export"})` is 200, and `log(erin, RS, fetch)` → the same: a run of a workflow that has no record any more. The seeds `one(…)` and `STEPS` of every other case have no record at all for the workflow of their runs.

Then `start(REQ)`, a run with a cancel request: `log(alice, RO, fetch)` → all of `E2`, and `log(alice, RO, fetch; attempt 1, after 97, limit 2)` → `[e3@97, e4@131]`, next 176, more: the answers of cases 8 and 11 for the same run without a request (LR4), and not `conflict`. Unchanged.

**39 (A; LG3, LG6, LS7).** `start(STEPS)`.

1. The snapshot equals the seed after each of: a tail that is answered 200; `log(alice, RR, transform; attempt 1, after 47)`; `log(alice, RR, transform; attempt 1, after 7)`, answered `invalid`; `log(alice, NONE, fetch)`; `log(dave, RR, transform)`; `log(1999, RR, transform)`; and a body that does not read.
2. `without` is `STEPS` built again with no call of `line`, `continued`, `gap` and `without_log`. With `other = start(without)`: for each address `a` of `RR`, `RF` and `RS`, the body of `call(carol, "run_show", ref(a))` from `stub` and from `other` are both 200 and both equal, as JSON, to `json(&RunDetail::new(r.state(), r.context(), &pero_workflow::parse(YL).unwrap(), r.step_states()))` of the run `r` of `without`; and `call(carol, "run_list", "{}")` from both are 200 and equal, as JSON, to `{"runs":[…]}` with `json(&RunSummary::new(r.state(), r.context()))` of the three runs in the order `RR`, `RS`, `RF`, which is the list order of `RunRef::list_order`: the later run id first. `ref(a)` is `{"space":…,"workflow":…,"run_id":…}`.
3. `again = Stub::new(stub.snapshot(), Arc::new(clock.clone()))` is `Ok`, and through `again` the eight requests of case 29 have the answers of case 29.

**40 (A; LG5, FS3).** `start(ORD)`. `Z` is the text `zq-search-text`. For each of these requests the answer is an error whose message does not contain `Z`, and `form` holds for it: `log(alice, NONE, fetch; search Z)`; `log(alice, RR, load; search Z)`; `log(alice, RR, transform; attempt 3, search Z)`; `log(alice, RO, fetch; attempt 1, search Z)`, the missing log; `log(alice, RR, transform; attempt 1, after 7, search Z)`; `log(dave, RR, transform; search Z)`; `log(1999, RR, transform; search Z)`. And for a text of an entry: the message of `log(alice, RR, transform; attempt 1, after 7)` contains neither `transform started` nor `connection reset`. Unchanged.

## On the socket

`sb`, `me`, `served` and `post(name, body)` are as in 154 and 151, `test-cases.md`, section “On the socket”: the stub is served with `Served::start(sb.socket(), SocketAccess::Owner, clock.clone(), Limits::default(), move || Commands::new(served_stub))`, the test keeps `stub`, and each case ends with `served.stop()`. `me` is `pero_platform::current_uid()`. `post` fails the test when the status is none of 200, 400, 401, 404, 413 and 422. `plog(a, step; members)` is `post("run_log", body)` with the body of `log`.

**41 (A; LG1, LG2, LC1, LC2, LR1, LF1).** `start(STEPS.user(me, "me").grant(sandbox, "me", Reader))`, served.

- `plog(RS, fetch)` → `[s1@0]`, next 41, no more.
- `plog(RS, fetch; attempt 1, after 41)` → `[]`, next 41, no more.
- `plog(RS, fetch; attempt 1, after 5)` → invalid naming `5`.
- `plog(RR, transform)` → `no_space("team")`.
- `plog(addr(sandbox, portal-export, NONE.run_id), fetch)` → not found naming that run id.
- `post("run_log", {"space":"sandbox","workflow":"portal-export","run_id":"2026-12-10T03-00-00Z_k7f2"})` → `refused(RunLogRequest, body)`, with the status 400.

Unchanged. Then `start(Seed::new())`, which names no user, served: `plog(RS, fetch)` → `no_user(me)`.

**42 (A; LS6, LG4, LF5; following on the socket).** `start(one(HELD1(A)).user(me, "me").administrator("me"))`, served. On the thread of the test, while the server runs:

1. `plog(RO, fetch)` → `[h1@0]`, next 44, no more.
2. `plog(RO, fetch; attempt 1, after 44)` → `[]`, next 44, no more.
3. `stub.set_run(run_of(HELD2(A)))` is `Ok`. `plog(RO, fetch; attempt 1, after 44)` → `[h2@44, h3@87]`, next 126, no more.
4. `stub.set_run(run_done(HELD2(A)))` is `Ok`. `plog(RO, fetch; attempt 1, after 126)` → `[]`, next 126, no more, ended.
5. `stub.snapshot().run_seed(&RO) == Some(&run_done(HELD2(A)))`.

No step waits for anything but the answer of its own request.

## Unit tests of the developer

**43 (U; LG1, LU1; 154, N1 and N2).** Case 40 of 151 for one command more: each of the commands that are not served, with a request that reads, → `err(Unavailable, "the stub engine does not serve the command <name>")`, the same for `alice` and for the user id 1999, at the first poll; with the body `[]` → `bad_request`; and a walk over `COMMANDS` as `carol` has no answer with the status 500, the status 503 for exactly the commands of the first list and 200 for those of the second, `run_log` among them. With 155 and 159 not merged the lists hold five and fourteen commands. The run of the seed of these tests has a step with one attempt, and the request of `run_log` names it.

**44 (U; LU3).** The search of the source of 151, RU3 with the source file of this task in its list: no word of the list stands in it; `.now()`, `clock.now()`, `check_bytes(` and `pero_workflow::parse(` stand as often as before this task; and the number of `self.admit(caller, &request).await?` equals the number of served commands, taken from the list of case 43.

**45 (U; LU4, LU5; 5.3).** The message of `SeedError::RunLog`: `the log seeded for the run 2026-12-10T03-00-00Z_k7f2 of the workflow portal-export of the space team is refused`, with `source()` present. The three messages of `SeedLogError`: `the entry 3 of the log of the attempt 1 of the step fetch cannot be written to a log`, with `source()` present and equal in text to the `LogEncodeError`; `the entry 4 of the log of the attempt 2 of the step on_failure.0 is a second note` and `the log of the attempt 1 of the step fetch ends beyond the largest position`, both without a `source()`. No message holds the text of an entry. Unit case 59 of 151, which holds `size_of::<SeedError>() < 128`, passes unchanged.

**46 (U; 5.6, D10).** The five messages, each as `err(code, text)`, for the seeds of this file: `the step load of the run 2026-12-10T04-00-00Z_r2r2 has no state`; `the step transform of the run 2026-12-10T04-00-00Z_r2r2 has no attempt 3`; `the step fetch of the run 2026-12-10T04-00-00Z_r2r2 has no attempt`, for the reused step without `attempt` in the request; `the attempt 1 of the step fetch of the run 2026-12-10T03-00-00Z_k7f2 has ended and has no log`; and `7 is not a position of the log of the attempt 1 of the step transform of the run 2026-12-10T04-00-00Z_r2r2`, with the code `invalid`. An address without a run → the text of 151, 5.5 with its run id. An address in a space that the caller does not see → `no_space`, the text of 140.

**47 (U; LS5).** `Stub::new` is `Ok`, and the tail is answered 200 with the entries as stated, for a seed with each of these logs. Under the promise of `spec.md`, 5.8, which no acceptance case holds: `A.e3.e1`, two lines whose times go back; `A.line(ts("2026-12-10T03:00:01.000Z"), O, "early")`, a line before the start of its attempt; and a log of a command of a notification: the copy of the run is `YL` with the block `notify:\n  failed:\n    - run: ./notify_slack.sh\n` at its end, and the run has a state for `notify_failed.0` with one attempt that has ended and a log of one line, which `run_log` with the step `notify_failed.0` returns. Of the list that a later task may refuse: `A.e5`, an entry with `continued` that nothing precedes; and `A.e1.gap(ts("2026-12-10T03:00:05.100Z"), 1, 2).e4`, a note of 1 byte in 2 lines, whose next entry has the position 46.

**48 (U; LG5, D9).** With a clock whose `now`, `sleep` and `sleep_until` panic: `Stub::new` with logs, `set_run` (accepted, and refused by step 8) and `run_log` (a tail, a forward read that ends, one that is refused, one that is cut, a `not_found` of each of the four kinds and an `invalid`) complete. With a logger installed that fails the test on every record, the same calls write no record.

**49 (U; 5.1, LF2, D6).** `RUN_LOG_SLACK` is 2. With that value: for the log `q×4`, `n` and the request `attempt 1, after 0, search "needle", limit 1` the answer is exactly `{"attempt":1,"entries":[],"next":"136","more":true,"ended":false}`; for `q×3`, `n` it holds `n` at 102 with `next` 138 and no more. The largest limit: for a log of 1003 lines `q` and one `n` after them, `attempt 1, after 0, search "needle", limit 4294967295` → no entry, `next` 34102, more, and with 1002 lines `q` before `n` → `n` at 34068, no more: the window is 1003, without an overflow.

**50 (U; LW1, D11).** Through `Handle::handle`, with typed requests for `STEPS`: a request for `transform` with `after` equal to 47 and `attempt` absent → `Ok` with no entry, `next` 47, `attempt` 2; with `after` equal to 100 and `attempt` absent → `Err` with the code `invalid`; and a request with `search` equal to the empty text → the `Ok` value of the same request without `search`.

**51 (U; LG4; 154, G5).** Through `Handle::handle`: a `RunLogRequest` for the tail of `E2` is complete at the first poll, with an `Ok` value equal to a `RunLogResponse` whose `entries` are `LogItem`s built from `E2(A).log()` and the positions 0, 45, 97, 131 and 176, `next` 214, `more` false and `ended` false; a request for an address without a run is `Err` with the code `not_found`, at the first poll.

## Checks

**52 (C; all).** `scripts/check.sh` passes in the task worktree.

**53 (C; `spec.md`, sections 9 and 10).** `git diff --stat main...HEAD -- tests/acceptance` names only files under `tests/acceptance/tests/api_stub_log/`. `git diff --stat main...HEAD -- Cargo.toml Cargo.lock tests/acceptance/Cargo.toml tests/acceptance/src crates/pero-api/Cargo.toml crates/pero-api/src/server crates/pero-api/src/client.rs crates/pero-api/src/cli.rs crates/pero-api/src/stub/check.rs crates/pero-api/src/stub/change.rs crates/pero-api/src/stub/list.rs crates/pero-api/src/tests/server.rs crates/pero-api/src/tests/socket.rs crates/pero-api/src/tests/limits.rs crates/pero-api/src/tests/stub_runs.rs crates/pero crates/pero-contracts crates/pero-access crates/pero-workflow crates/pero-config crates/pero-state crates/pero-platform crates/pero-wrapper` prints nothing. `git diff main...HEAD -- crates/pero-api/src/tests.rs` adds one line, `mod stub_log;`, and removes none.

**54 (C; LG7, D13; 154, M1 and M2).** `grep -rn "stub::" crates/pero/src crates/pero-api/src/server crates/pero-api/src/client.rs crates/pero-api/src/cli.rs` finds nothing. The stub does not call the state store. `grep -n "pero-state\|pero_state" crates/pero-api/Cargo.toml` prints no line and exits with the status 1: without the dependency no code of the crate can name `pero_state`. And `grep -rn "pero_state" crates/pero-api/src | grep -v "^[^:]*:[0-9]*:[[:space:]]*//"` prints no line: whatever the first `grep` of the pipe finds is a comment line. Today it finds one, line 6 of `stub/change.rs`, a doc comment of 156 that names an error type of the store; this task does not touch that file (case 53). The two controls, so that a path or a filter with a mistake does not pass: `grep -c "pero-access" crates/pero-api/Cargo.toml` prints a number above 0, and `grep -rn "pero_access" crates/pero-api/src | grep -v "^[^:]*:[0-9]*:[[:space:]]*//"` prints at least one line, because the stub calls `pero_access::admit`: the filter keeps lines of code. A build that calls the state store fails both searches: it has the dependency, and a line of code that names the crate. The filter takes out only a line that is a comment from its first character on, so a line of code with a comment at its end that names the crate fails the check too. After `cargo build -p pero`: `nm target/debug/pero | grep -c 'pero_api4stub'` prints `0`, and `nm target/debug/pero | grep -c 'pero_api6server'` prints a number above 0.

**55 (C; LC3; 154, X5).** `grep -rn "is visible to the caller\|needs the level\|no user has the user id" crates/pero-api/src/stub/` prints no line and exits with the status 1. The status 2, which a path that does not exist gives, fails the check. The control: the same pattern over `crates/pero-access/src/` prints at least one line.

**56 (C; LG2, FS2, LU3).** Each search below has a control that must find something, and the status 2 of a `grep` fails the check. `grep -n "validate(" crates/pero-api/src/stub/*.rs` prints no line of code: a line that it prints is a comment line. `grep -rnE "has no state|has no attempt|has ended and has no log|is not a position of the log" tests/acceptance/tests/api_stub_log` prints no line and exits with the status 1: the messages of `spec.md`, 5.6 are no literals there; the control is the same pattern over `crates/pero-api/src/`, which prints at least four lines. `grep -rl "RUN_LOG_SLACK" tests/acceptance/tests/api_stub_log` names at least one file, and `grep -rnE "RUN_LOG_SLACK[^;]*== *[0-9]|SLACK: u32 = " tests/acceptance/tests/api_stub_log` prints no line. And the list of files of the search of the source is the folder: every name that `ls crates/pero-api/src/stub/*.rs` prints stands in `crates/pero-api/src/tests/stub.rs` in an `include_str!`.

## Read by the code reviewer

**57 (R; LG4, LG5, LG7, D5, D9; 154, M3 and G6).** By reading the code of this task in the module of the stub: no `spawn`, no `std::thread`, no `std::process`, no `std::fs`, no `std::env::var`, no socket; `run_log` and the check of a log do not name the clock and call nothing of the `log` facade; no guard of the lock lives across an `.await`; the command builds its answer from one view of the state and with one `LogBudget::of(&request)`; `set_run` makes its checks before it changes the state; the positions are computed with sums that cannot overflow for a log that the check accepted; the search is `str::contains` or a search of the same cost; and no message is built from the search text or from the text of an entry.

**58 (R; FS1 to FS4).** By reading `tests/acceptance/tests/api_stub_log/`: no text of `spec.md`, 5.6 stands there; the slack is always `RUN_LOG_SLACK` and never a number; every request with `after` and `search` on a log that is not built from the constant has no `limit` or one that is at least the number of entries of the log; no log that is given to a stub is of the list that ends LS5, outside the seeds that the test expects to be refused; every value that a test looks for in a message stands nowhere else in that message; no two answers of the stub are compared with each other; the answers are compared with the values of this file; every walk is bounded; no test waits, sleeps or sets a time limit; and no file is taken from another target with `#[path]`.

**59 (R; LU1, LU2, LU3).** By reading `crates/pero-api/src/tests/stub.rs`, `stub_log.rs` and `tests.rs`: the two lists hold the commands of case 43; the tests of the new file await nothing but `Handle::handle` and `Commands::dispatch`, polled once, and open no socket; `until`, `rest` and `exchange` are neither called by them nor changed; and the search of the source writes no number of `.await`.

**60 (R; D1, D15, 5.8; the note for 024).** By reading the module of the stub: the fields behind the five functions of `AttemptSeed` are private; an `Attempt` is still built in one place; `LogLine` and `LogGap` are built in the three functions that add an entry and nowhere else; `RUN_LOG_SLACK` is a `pub const`; the member `source` of `RunLog` is a `Box`; `SeedLogError` holds no text of an entry; and the doc comment of the module names the fourteen commands that are served.

## Integration

**61 (I; all).** In the task worktree: `scripts/check.sh` passes; `cargo test -p pero-acceptance --test api_stub_log` passes three times in a row with the same list of tests; `cargo test -p pero-acceptance --test api_stub`, `--test api_stub_apply`, `--test api_stub_runs`, `--test api_server` and `--test dashboard_ui`, the fourth frozen target that builds a `Stub` (160), pass with their frozen files unchanged; and the end-to-end tests of the skeleton pass, the lightness budget among them.

## The cells, case by case

| Cell of the row of `run_log` | Cases |
| --- | --- |
| Effect and answer | 8 to 30, 32, 34, 38, 41, 42 |
| `not_found` | 31 (the step and the attempt), 33 (the run), 34 (the log), 35, 36 (the space), 41 |
| `invalid` | 10, 12, 14, 15, 20, 29, 34, 35, 41 |
| `conflict`: none | 38 |

## Statements and their cases

| Statement | Cases |
| --- | --- |
| FS1 to FS4 | 58, and the section “What an acceptance case may check” |
| LS1 | 1 |
| LS2 | 2 |
| LS3 | 3 |
| LS4 | 4, 5, 15 |
| LS5 | 6, 14, 47 |
| LS6 | 5, 7, 26, 42 |
| LS7 | 7, 39 |
| LP1 | 8, 12, 13, 15 |
| LP2 | 10, 12, 14, 15 |
| LG1 | 8, 41, 43 |
| LG2 | 18, 35, 37, 41, 56 |
| LG3 | 39, and the assertion “Unchanged” of every case |
| LG4 | 26, 42, 51, 57, and `call` of every case |
| LG5 | 40, 48, 57 |
| LG6 | 39 |
| LG7 | 54, 57 |
| LC1 | 36, 41 |
| LC2 | 36, 41 |
| LC3 | 36, 55 |
| LR1 | 33, 41 |
| LR2 | 31 |
| LR3 | 29, 30, 31, 32 |
| LR4 | 8, 29, 30, 38 |
| LR5 | 34, 35 |
| LR6 | 34 |
| LT1 | 8, 9, 12, 25 |
| LT2 | 9, 11, 20, 21, and `log` of every case |
| LF1 | 10, 41 |
| LF2 | 10, 11, 20, 22, 23, 24, 49 |
| LF3 | 11, 22, 25 |
| LF4 | 12, 20, 26 |
| LF5 | 26, 27, 28, 30, 42 |
| LQ1 | 17, 20 |
| LQ2 | 19 |
| LQ3 | 18 |
| LE1 | 8, 16, 20, 28, 32 |
| LX1 | 38 |
| LW1 | 50 |
| LU1 | 43, 59 |
| LU2 | 59 |
| LU3 | 44, 56, 59 |
| LU4 | 45 |
| LU5 | 45 |

## What 159 and 155 change, and why no frozen case breaks

- They serve their commands: each rewrites its part of case 43, which is a unit test, and takes its request out of the list of the commands that are not served. No case of kind A calls one of the five commands.
- A run that `run_start` or `run_rerun` of 159 creates has no step state, so no case of this file meets it; the seeds of these cases create no run through a command.
- If a later task changes `RUN_LOG_SLACK`, cases 22 to 25 follow, because their logs and their expected positions are formulas of the constant, and no other case of kind A sends a request that the window can cut. Unit case 49 holds the value and changes with it.
