# 020-skeleton: test cases

Design iteration 2. The statement numbers refer to `spec.md`, section 6; “013 S1” and “013 B6” are statements of section 7 of the 013 specification.

No case of iteration 1 changed its number. New are the cases 43 to 46 (kind A), 82 and 83 (kind U) and 105 (kind R). Changed in what they do or expect: 9, 11, 42, 52, 53, 58, 70, 75, 80, 81 and 91, and the workflows `fail` and `noop`. Reworded, or with more for the reviewer to read: 10, 57, 65, 71, 97, 98, 100 and 104.

Kinds:

- **A**: acceptance test, written in `tests/acceptance/tests/skeleton/` from the specification, together with the harness of section 5.8 in `tests/acceptance/src/`. By decision D5 an A case asserts only what stays true in the finished product. Cases 44 to 46 are of this kind too, but they are unit tests of the harness itself: they live in `tests/acceptance/src/` under `#[cfg(test)]`, because they replace a private part of the harness (H15), and they are written by the acceptance test author and frozen with the harness.
- **U**: unit test inside the crate that the case names, **written by the developer**. It checks what only that crate can check or what exists only while something is a stub; the case says what the test must show.
- **C**: a command that the integration tester runs in the task worktree; it changes no tracked file.
- **R**: checked by the code reviewer by reading; no automated test. The reviewer reads the local diff between main and the task branch, `git diff main...HEAD` in the task worktree, and the files of that worktree.

Two things were run as probes: the way the harness finds the binary (decision D12), and, on macOS, the exchange of case 43 with a script of one process (`notes.md`). What Linux does in case 43 is taken from its source and is first run by GitHub Actions. The other expected values follow from the statements.

## Safety rules for every test of this task

- No test, and no command of a test workflow, sends a signal. The harness sends one only at the three places of statement H11, each for a child process that it started itself and still holds: a child that it has not collected (H15). No test calls `pero_platform::send_signal`, `Child::kill`, `kill` or `pkill` itself, and no test passes the number of `Daemon::pid` to anything that signals. This holds for a probe and for an experiment of any session too.
- The cases that check what the harness does with a child it has collected, 44 and 45, use a sender that only records. So if the harness were wrong, the test would fail and still nothing would be signalled.
- Every command of a test workflow ends by itself at once. The texts below are the only ones.
- A test that starts a run waits for it with `wait_finished` before it ends, so no step outlives its test.
- No test sleeps, reads real time or asserts how long something took. Waiting is `wait_for` of the harness. A U case waits for a future of its own process and never for time.
- A U case that needs an executable in place of `pero` uses a path that does not exist, or a fixture script that is kept in the crate with the executable bit set in git, and so is there before the test starts. It does not write a script and then execute it, because that can fail with `ExecutableFileBusy` when another test thread starts a process at that moment. A fixture script starts with `#!/bin/sh` and uses only what the shell has built in and programs named by an absolute path that exists on Linux and on macOS, because a wrapper is started without a `PATH` (W1). A fixture that stands for the wrapper reads its standard input to the end before it exits, as `pero wrapper` does, so that the start of its process can be read (W3) and the step can be handed over.
- No test sends a request body of more than `MAX_REQUEST_BYTES + 1` bytes: only up to that length does the server read every byte before it answers (T4).
- A test that talks to a socket itself, and not through `http_request` or `Client`, never requires a clean end of the connection after what it has read: on Linux a connection that the peer closed with unread bytes ends with the error “connection reset”. Such a test sets a read timeout of `WATCHDOG` and treats an end and an error other than the timeout alike.

## Conventions for the A cases

- The names come from `pero_acceptance`, from `pero_contracts`, `pero_contracts::api` and `pero_contracts::state`, and from `pero_platform`.
- `sb` is `Sandbox::new()`. “With the daemon” means `let daemon = sb.start_daemon();` after the workflow files of the case are written; the daemon lives to the end of the test and is stopped by its `Drop`, unless the case says `terminate`.
- `T0` is `t0()`, `2026-12-25T03:00:00.000Z`. `ts("…")` is `"…".parse::<Timestamp>().unwrap()`.
- `me` is `user_by_uid(current_uid()).unwrap().unwrap().name`.
- “One line” means: the text ends with a line feed and holds no other line feed. “Empty” means zero bytes.
- `post(body)` is `http_request(sb.socket(), "POST", "/v1/run_start", &[], body)`. `REQ` is the 35 bytes `{"space":"demo","workflow":"hello"}`.
- “The error body of `e`” is `encode_error(&e).1`. “The code of an answer” is `serde_json::from_slice::<ErrorBody>(&answer.body).unwrap().error.code`.
- “Nothing is created” means: `tree(sb.data_root())` taken before the action equals the one taken after it.
- The workflow files, written with `sb.write_workflow("demo", <name>, <text>)`:

  | Name | Text |
  | --- | --- |
  | `hello` | HELLO of section 7 of the specification: the step `hello` with `run: echo hello > hello.txt` |
  | `fail` | As HELLO with `name: fail`, the step id `boom` and `run: sh -c 'exit 3'` |
  | `env` | As HELLO with `name: env`, the step id `show` and `run: env > env.txt` |
  | `ps` | As HELLO with `name: ps`, the step id `who` and `run: ps -o pgid= -p $$ > pgid.txt; echo $PPID > ppid.txt; ps -o args= -p $PPID > parent.txt` |
  | `noop` | As HELLO with `name: noop`, the step id `noop` and `run: "true"` |
  | `bad` | As HELLO with `name: bad` and one more top-level line `color: blue` |

  Every command begins with a program that `STEP_PATH` holds on Linux and on macOS (`echo`, `sh`, `env`, `ps`, `true`), and no step has a `workdir`. So these files also pass the check of the environment that later guards a workflow (the concept, “Preflight check”, layer 2), and the frozen cases keep their workflows when 220 to 222 are built. `exit 3` alone would not: `exit` is built into the shell and is no program of the `PATH`.

## The binary and the command, without a daemon

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | `sb` | `sb.pero(&["--help"])` | Code 0; standard error empty; standard output contains `daemon` and `run` and does not contain `wrapper` | M1 | A |
| 2 | `sb` | `sb.pero(&["--version"])` | Code 0; standard error empty; standard output is `pero `, `env!("CARGO_PKG_VERSION")` of the acceptance crate and a line feed | M2 | A |
| 3 | `sb` | `sb.pero(&[])` | Code 2; standard output empty; standard error contains `Usage` | M3 | A |
| 4 | `sb` | `sb.pero` with each of: `["nope"]`; `["run"]`; `["run", "demo"]`; `["run", "demo", "hello", "extra"]`; `["daemon", "x"]`; `["wrapper", "x"]` | Each: code 2; standard output empty; standard error contains `Usage` | M3 | A |
| 5 | `sb` | `sb.pero(&["run", "Demo", "hello"])`; `sb.pero(&["run", "demo", "Hello World"])` | Each: code 2; standard output empty; standard error contains the refused value, `Demo` or `Hello World` | M3 | A |
| 6 | `sb`; `missing` is a path in a temporary folder that does not exist | `sb.run` of `sb.command(&["run", "Demo", "hello"])` with `PERO_TEST_CLOCK` set to `missing` | Code 2, not 1: the usage is checked before the clock. `sb.data_root()` and `sb.socket()` do not exist | M3 | A |
| 7 | `sb`; `missing` as in case 6; `wrong` is a file that holds `not a time` | `sb.run` of `sb.command(args)` with `PERO_TEST_CLOCK` set to `missing`, for `args` equal to `["run", "demo", "hello"]` and to `["wrapper"]`; then with `PERO_TEST_CLOCK` set to `wrong` and `["run", "demo", "hello"]` | Each: code 1; standard output empty; standard error is one line. For `missing` it starts with `pero: cannot read the test clock file ` followed by the path; for `wrong` with `pero: the test clock file ` followed by the path and ` does not hold a timestamp` | M4, M5, H6 | A |
| 8 | `sb`; `missing` as in case 6 | `sb.spawn_daemon_with` of `sb.command(&["daemon"])` with `PERO_TEST_CLOCK` set to `missing`; then `wait_exit()` | Code 1; standard error is one line that starts with `pero: cannot read the test clock file `; `sb.socket()` and `sb.data_root()` do not exist | M4, D2, H8 | A |
| 9 | `sb`, no daemon | `sb.pero(&["run", "demo", "hello"])` | Code 1; standard output empty; standard error is one line that starts with `pero: ` and contains the path of `sb.socket()`. The rest of the text of C4 belongs to 152 and is checked by case 58 | C4, M5 | A |

## The daemon starts and stops

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 10 | `sb` | `let daemon = sb.start_daemon();` and, with nothing in between, the three looks of the next column | `sb.socket()` exists and is a socket (`FileTypeExt::is_socket`); `sb.data_root()` is a folder; one line of `daemon.stderr()` contains all three of `2026-12-25T03:00:00.000Z`, `WARN` and the path of `sb.clock()`. No wait is needed: `start_daemon` returns after the daemon has answered a request, and by then its start is done | D2, D3, D8, M7, H7 | A |
| 11 | `sb` with the daemon | `let out = daemon.terminate();` right after `start_daemon` has returned; then `sb.pero(&["run", "demo", "hello"])` | `out.code` is `Some(0)`: the handlers were installed before the daemon could answer, so the signal cannot end it in another way; `sb.socket()` does not exist; the command then gives what case 9 expects | D2, D5, D8, T8, H8, C4 | A |

## The end-to-end run

Cases 12 to 14 are one test or three, as the author prefers; each needs the same start: `hello` written, with the daemon, `out = sb.pero(&["run", "demo", "hello"])`, `id` the run id that `out.stdout` holds, and `sb.wait_finished(&id)` done before anything is compared.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 12 | As above | Look at `out` and at the `RunState` that `wait_finished` returned | `out.code` is `Some(0)` and `out.stderr` is empty. `out.stdout` is one line; without its line feed it parses as a `RunId`, starts with `2026-12-25T03-00-00Z_`, and its `start()` is `T0`. The state: `run_id` `id`; `space` `demo`; `workflow` `hello`; `status` `Success`; `started_at` `T0`; `ended_at` `Some(T0)`; `requests` empty | C1, C2, E7, R1, R2, H10 | A |
| 13 | As above | `sb.state().context(&id)` | `Some`, with: `run_id` `id`; `space` `demo`; `workflow` `hello`; `workflow_version` 1; `workflow_hash` equal to `ContentHash::of` of the bytes of the file that `write_workflow` wrote; `trigger` `Trigger::Manual`; `started_by` `Actor::User { name: me }`; `started_at` `T0`; `run_attempt` 1; `params`, `overridden` and `vars` empty. `interval` is not compared | E2, E7, T3 | A |
| 14 | As above | `let s = sb.state();` then `s.step(&id, "hello")`, `s.result(&id, "hello", 1)`, the file `hello.txt` in `sb.apps_root()`, `tree(sb.data_root())` | The step state: `status` `Success`; `not_run`, `reused_from` and `retry_at` `None`; exactly one attempt, with `number` 1, `started_at` `T0`, `ended_at` `Some(T0)`, `exit_code` `Some(0)`, `signal`, `reason` and `detail` `None`, `process` `Some` with a `pid` above 0. Its `invocation` is `Some`: `command` is `echo hello > hello.txt`; `std::fs::canonicalize` of `workdir` equals `sb.apps_root()`; `machine` equals `host_name().unwrap()`; `env` holds `PATH` with `STEP_PATH` and `PERO_RUN_ID` with the text of `id`. The result: `run_id` `id`, `attempt` 1, `started_at` `T0`, `ended_at` `T0`, `exit` `Exit::Exited { code: 0 }`, `stop` `None`. `hello.txt` holds `hello` and a line feed. One entry of the tree has exactly the bytes of the workflow file. `wait_for` finds that `sb.state().markers` holds no marker with the run id `id` | R1, R2, W4, W5, E7, R5 | A |

## The step and the wrapper

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 15 | `env` written, with the daemon | `id = sb.run_start("demo", "env")`; `wait_finished`; read the lines of `env.txt` in `sb.apps_root()` | The run has the status `Success`. One line is `PATH=/usr/bin:/bin` and one is `PERO_RUN_ID=` followed by the text of `id`. No line starts with `PERO_TEST_CLOCK=`, with `PERO_DAEMON_` or with `PERO_ACCEPTANCE_CANARY=` | R1, W4, W8, H5 | A |
| 16 | `ps` written, with the daemon | `id = sb.run_start("demo", "ps")`; `wait_finished`; read `pgid.txt` | The run has the status `Success`. The text, trimmed, is a number that is not `daemon.pid()`: the daemon leads its own process group (H7), so the step is in another one | W4 | A |
| 17 | As case 16 | Read `parent.txt` | It contains `pero wrapper` | W1, W4 | A |
| 18 | As case 16 | Read `ppid.txt` and `sb.state().step(&id, "who")` | The text, trimmed, is the number `attempts[0].process.unwrap().pid` | W3, R1 | A |
| 19 | `fail` written, with the daemon | `out = sb.pero(&["run", "demo", "fail"])`; `id` from its output; `wait_finished` | `out.code` is `Some(0)`: the command does not wait for the run. The run state: `status` `Failed`, `ended_at` `Some(T0)`. The step state of `boom`: `status` `Failed`; one attempt with `exit_code` `Some(3)`, `reason` `Some(FailureReason::ExitCode)`, `signal` `None`, `ended_at` `Some(T0)`. The result of attempt 1 has `exit` `Exit::Exited { code: 3 }` | C1, R2, W5 | A |

## The protocol on the socket

Start of every case: `hello` and `bad` written, with the daemon.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 20 | As above | `a = post(REQ)`; at once `s = sb.state()`; then `wait_finished` | `a.status` is 200; `a.header("content-type")` is `Some("application/json")`; `decode_response::<RunStartRequest>(200, &a.body)` is `Ok(r)` with `r.run`: `space` `demo`, `workflow` `hello`, `status` `Queued` or `Running`, `started_at` `T0`, `cancel_requested` false, `trigger` `Trigger::Manual`, `started_by` `Actor::User { name: me }`, `workflow_version` 1. `s.run(&r.run.run_id)` is `Some`: the run was recorded before the answer came | T2, T3, T5, T6, E1, E7, 013 B6 | A |
| 21 | As above | `http_request` with the methods `GET` and `PUT`, the target `/v1/run_start`, no headers and no body | Each: status 405; `header("allow")` is `Some("POST")`; `header("content-type")` is `Some("application/json")`; the body is the error body of `route(method, "/v1/run_start").unwrap_err()`. Nothing is created | T2, T6 | A |
| 22 | As above | `http_request` with `POST` and each target of `/v1/nope`, `/v1/run_start/`, `/v1/run_start?x=1`, `/v1/`, `/`, with the body `REQ`; and `GET` with `/v1/nope` | Each: status 404; the body is the error body of `route(method, target).unwrap_err()`, whose code is `unknown_command`. Nothing is created | T2 | A |
| 23 | As above | `post(body)` for each `body` of: `{"space":`; the empty body; `[]`; `{"space":"demo"}`; `{"space":"demo","workflow":"hello","extra":1}`; `{"space":"Demo","workflow":"hello"}` | Each: status 400; the body is the error body of `decode_request::<RunStartRequest>(body).unwrap_err()`. Nothing is created | T5, E8 | A |
| 24 | As above | `post(big)`, where `big` is 1 048 542 spaces followed by `REQ`, 1 048 577 bytes; then `post(full)`, where `full` is 1 048 541 spaces followed by `REQ`, 1 048 576 bytes; `wait_finished` for the run of the second | First: status 413 and the code `TooLarge`; nothing is created by it. Second: status 200, and the body reads as a `RunResponse` | T4 | A |
| 25 | As above | `post` of `{"space":"nope","workflow":"hello"}` | Status 404; the code `NotFound`; the message contains `nope`. Nothing is created | E3, E8 | A |
| 26 | As above | `post` of `{"space":"demo","workflow":"missing"}` and of `{"space":"demo","workflow":"bad"}` | Each: status 404; the code `NotFound`. Nothing is created | E4, E8, P1 | A |
| 27 | As above | `post` of `{"space":"demo","workflow":"hello","params":{"region":"eu"}}` | Status 422; the code `Invalid`. Nothing is created | E6, E8 | A |
| 28 | As above | `http_request(sb.socket(), "POST", "/v1/run_start", &[("Content-Type", "text/plain")], REQ)`; `wait_finished` | Status 200 | T4 | A |

## More of the daemon

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 29 | `hello` written, with the daemon | `sb.pero(&["run", "nope", "hello"])` | Code 1; standard output empty; standard error is one line that starts with `pero: ` and contains `nope` | C3, M5 | A |
| 30 | `sb` with the daemon | `let second = sb.spawn_daemon(); let out = second.wait_exit();` then `http_request(sb.socket(), "POST", "/v1/nope", &[], b"{}")` | `out.code` is `Some(1)`; the last line of `out.stderr` starts with `pero: ` and contains the path of `sb.socket()`, and no other line starts with `pero: `. The request is answered with the status 404 by the first daemon, and `sb.socket()` still exists | D4, T1 | A |
| 31 | `hello` written, with the daemon | `a = sb.run_start("demo", "hello")`; `wait_finished(&a)`; `sb.clock().set(ts("2026-12-25T03:01:30Z"))`; `b = sb.run_start(…)`; `wait_finished(&b)`; `c = sb.run_start(…)`; `wait_finished(&c)` | `a`, `b` and `c` are three different run ids. `b` and `c` start with `2026-12-25T03-01-30Z_`. The run state of `b` has `started_at` and `ended_at` equal to `2026-12-25T03:01:30.000Z`. The run state of `a` still has `started_at` `T0`, `ended_at` `Some(T0)` and the status `Success` | E7, M4, R3 | A |
| 32 | `noop` written; `spaces = tree(sb.spaces_root())` and `apps = tree(sb.apps_root())` taken before the daemon starts | With the daemon: `id = sb.run_start("demo", "noop")`; `wait_finished`; `daemon.terminate()`; take the two trees again | Both trees equal the ones taken before | D6 | A |
| 42 | `hello` written, with the daemon | Open a `std::os::unix::net::UnixStream` to `sb.socket()` with a read timeout of `WATCHDOG`; write `this is not http\r\n\r\n`; shut down the writing side; read until the connection ends or a read fails; close. Then case 20 | The reading stops before the timeout: by the end of the connection or by an error that is not the timeout, and both pass, whatever was read. Case 20 gives what it expects | T9 | A |

## The harness

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 33 | `sb` with the daemon; `pid = Pid::new(daemon.pid()).unwrap()`; `start = process_start(pid)`, which is `Ok(Some(_))` | `drop(daemon)` | `process_start(pid)` is no longer `Ok(Some(s))` with `s` equal to that start: the process is gone, and `Drop` has waited for it | H9 | A |
| 34 | A cell shared with the closure | `std::panic::catch_unwind` of a closure that makes a sandbox, starts a daemon, stores its pid and its `process_start` in the cell and then panics | The result is `Err`. For the stored pid, `process_start` is no longer `Ok(Some(s))` with the stored start | H9 | A |
| 35 | A temporary folder; `p` is `clock` in it | `c = TestClock::create(p, T0)`; `c.set(ts("2027-01-01T00:00:00Z"))`; `c.advance(Duration::from_secs(90))`; `catch_unwind` of `TestClock::create("clock", T0)` | After `create`: the file holds `2026-12-25T03:00:00.000Z`, with or without white space around it, and `c.now()` is `T0`. After `set`: `c.now()` is that time. `advance` returns `2027-01-01T00:01:30.000Z`, and `c.now()` is the same. The folder holds only the file `clock`. `c.path()` is `p`. The relative path panics | H2 | A |
| 36 | A counter | `wait_for("three", …)` with a probe that returns `None` twice and then `Some(7)`; `wait_for` with a probe that returns `Some(1)` at once | The first returns 7 after exactly three calls of the probe; the second returns 1 after one call | H1 | A |
| 37 | `sb`; keep its four paths | Look at the paths, at `sb.clock()` and at `sb.command(&["daemon"])`; then `drop(sb)` | `spaces_root()` and `apps_root()` are folders; `data_root()` and `socket()` do not exist; the three roots, the socket and the clock path are absolute, the two roots that exist equal their `canonicalize`, and the socket path has at most 100 bytes; `sb.clock().now()` is `T0`. The command: `get_program()` is `pero_exe()`; `get_args()` is `["daemon"]`; `get_envs()` holds exactly seven variables: `PERO_DAEMON_SPACES_ROOT`, `PERO_DAEMON_APPS_ROOT`, `PERO_DAEMON_DATA_ROOT` and `PERO_DAEMON_SOCKET` with the four paths, `PERO_DAEMON_PATH` with `/usr/bin:/bin`, `PERO_TEST_CLOCK` with the clock path, `PERO_ACCEPTANCE_CANARY` with `1`. After the drop, none of the kept paths exists | H4, H5 | A |
| 38 | A temporary folder `root` with: a `RunState` in `a/x.json`, a `RunContext` in `a/b/y.json`, a `StepState` in `a/b/c/state.json`, a `StepResult` in `r.json`, an `ActiveRunMarker` in `m.json`, each written with `to_json` and all for the run id `id`; a second `RunState` in `.hidden.json` and in `notes.txt`; `{}` in `junk.json` | `d = StateDocs::read(root)`; the four lookups with `id` and with another run id; `tree(root)`; `tree` of a path that does not exist | Each of the five lists of `d` has exactly one document, equal to the one written. The lookups with `id` return them, with the step key and the attempt of the written documents; with the other run id they return `None`. `tree(root)` has eleven entries: the three folders `a`, `a/b` and `a/b/c` with `None`, and the eight files with their bytes. The other tree is empty | H13, H14 | A |
| 39 | None | `p = pero_exe()`; `q = pero_exe()`; run `p` with `--version` | `p` is absolute, is a file and has the file name `pero`; `q` equals `p`; the run exits with 0 | H3 | A |
| 40 | A `std::os::unix::net::UnixListener` in a temporary folder and a thread that accepts one connection, reads the request up to the end of its body, writes `HTTP/1.1 418 I'm a teapot\r\nContent-Type: application/json\r\nX-Two: a\r\nX-Two: b\r\nContent-Length: 2\r\n\r\nhi` and closes | `a = http_request(socket, "PUT", "/x?y=1", &[("X-One", "1")], b"body")`; join the thread | `a.status` is 418; `a.header("content-type")` is `Some("application/json")`; `a.header("x-two")` is `Some("a")`; `a.header("nope")` is `None`; `a.body` is `hi`. The thread read a request whose first line is `PUT /x?y=1 HTTP/1.1`, whose headers, with the names compared without case, hold `host: pero`, `connection: close`, `content-length: 4` and `x-one: 1`, and whose body is `body` | H12 | A |
| 41 | `sb` | `sb.pero(&["--version"])` and `sb.pero(&["nope"])` | The first has text only in `stdout`, the second only in `stderr`; the codes are `Some(0)` and `Some(2)` | H6 | A |
| 43 | A `std::os::unix::net::UnixListener` in a temporary folder and a thread that accepts one connection, reads only until it has seen the empty line that ends the request header, writes `HTTP/1.1 404 Not Found\r\nContent-Length: 2\r\n\r\nnotail` and closes the connection at once, with the body of the request unread | `a = http_request(socket, "POST", "/x", &[], body)` with a `body` of 300 000 spaces; join the thread | `a.status` is 404 and `a.body` is the two bytes `no`, on Linux and on macOS alike. The call does not panic, although its write of the body fails when the thread closes, and although on Linux the connection ends with “connection reset”, which comes after the answer and is never read. The bytes `tail` are not part of the answer | H12 | A |

The next three cases are unit tests inside the harness library (see “Kinds”). `rec` is a list that the test shares with a sender that pushes the pair of target and signal to it and sends nothing. “A recording daemon of `command`” is a `Daemon` made by the private constructor of H15 from that command with this sender, started as `spawn_daemon_with` starts one. Cases 44 and 45 start `/bin/sh` and not `pero`, so they pass before the binary of this task exists: the acceptance test author runs these two by their names, with `cargo test -p pero-acceptance --lib <name>`, before the harness starts a daemon for anything else, and records the result in `notes.md`. Case 46 needs the daemon of this task and passes only after development.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 44 | `sb`; `d` is a recording daemon of the command `/bin/sh` with the arguments `-c` and `exit 0`, a process that ends by itself with the code 0 and never listens | `r = catch_unwind(AssertUnwindSafe(\|\| d.wait_ready()))`; then `out = d.terminate()` | `r` is `Err`: `wait_ready` found that the process had ended, collected it and panicked. `out.code` is `Some(0)`. `rec` is empty after `terminate` has returned, which includes the drop of `d`: for a child that is collected, neither `terminate` nor `Drop` sends anything | H7, H8, H9, H15 | A |
| 45 | As case 44 | `catch_unwind` of `d.wait_ready()` as in case 44; then `drop(d)` | `rec` is empty | H9, H15 | A |
| 46 | `sb`; `d` is a recording daemon of `sb.command(&["daemon"])`; `d.wait_ready()`; `pid = Pid::new(d.pid()).unwrap()`; `start = process_start(pid)`, which is `Ok(Some(_))` | `drop(d)` | `rec` holds exactly one pair, `(SignalTarget::Group(pid), Signal::Kill)`: a held daemon gets the signal for its group, built from the id that `std` gave. `process_start(pid)` is no longer `Ok(Some(s))` with `s` equal to `start`: the recorded signal was not sent, so it was the `Child::kill` of H9 that ended the daemon, and `Drop` has waited for it | H9, H11, H15 | A |

## Unit tests: kind U, written by the developer

Async tests use `#[tokio::test(flavor = "local")]`, a `ManualClock` at `T0` where a clock is needed, and temporary folders. The code is arranged so that these cases can be written without a second process where the case names none: the logger writes to a writer it is given, the settings are read through a function that a test replaces, the backend takes its source of randomness, its clock and its `Launcher` when it is built, and the start of the daemon from step 3 of D2 on is a function that is given the `shutdown` future. So no unit test installs a signal handler in the test process, where it would stay and swallow an interrupt of the test run.

In `pero-api`:

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 50 | A temporary folder | `Listener::bind` on a free path; on the path of a regular file; on the path of a listener that is alive | The first gives a socket file whose mode, masked with `0o777`, is `0o600`. The other two give `BindError::Bind` with that path; the regular file keeps its bytes and the live listener still accepts | T1 | U |
| 51 | `serve` with a `Dispatch` that records its calls | A `GET` of `/v1/run_start`; a `POST` of `/v1/nope` with a body | 405 with `allow: POST`, and 404; both with `content-type: application/json` and the body that `encode_error` of the `route` error gives; the `Dispatch` was not called | T2, T6 | U |
| 52 | The same, the `Dispatch` returning the status 418 and the body `xyz` | A `POST` of `/v1/run_start` with the body `abc` | The `Dispatch` was called once with the entry named `run_start`, `Caller::Local { uid: current_uid() }` and the body `abc`; the answer has the status 418, the body `xyz`, `content-type: application/json` and `content-length: 3`, and no header named `date` | T3, T5, T6 | U |
| 53 | The same | `Client::post("/v1/run_start", …)` with 1 048 577 bytes; then with 1 048 576 bytes | First: `Ok` with the status 413 and a body that reads as an `ErrorBody` with the code `too_large` and the message `the request of run_start has more than 1048576 bytes`; the `Dispatch` was not called. The client gets the answer and no error, because the server has read all 1 048 577 bytes before it answers. Second: the `Dispatch` got all 1 048 576 bytes | T4, K1 | U |
| 54 | A backend that implements `Handle<RunStartRequest>`, counts its calls and returns a fixed `RunResponse`, or a fixed `ApiError` | `answer::<RunStartRequest, _>` with a body that reads, for both results; with `{"space":` | For a body that reads: one call, and the result is `encode_response::<RunStartRequest>` of what the backend returned. For the other: the result is `encode_error` of the error of `decode_request`, and the backend was not called | T5 | U |
| 55 | `serve` with a `Dispatch` that waits for a release when the body is `wait` | Two requests on one connection; then a request `wait` on a first connection and, before the release, a request on a second connection | Both requests of the one connection are answered. The request on the second connection is answered while the first still waits; after the release the first is answered | T7 | U |
| 56 | `serve` running | Complete `shutdown` | `serve` returns `Ok(())`; the path of the socket does not exist | T8 | U |
| 57 | `serve` running | A connection that writes `this is not http\r\n\r\n` and closes; then a request on a new connection | `serve` has not returned; the request is answered | T9 | U |
| 58 | `serve` with the recording `Dispatch` of case 52; a second socket on which a listener of the test accepts one connection and closes it at once without an answer | `Client::post("/v1/run_start", b"abc".to_vec())`; `Client::post("/v1/a b", vec![])`, on the served socket and on a socket path where nothing listens; `Client::post("/v1/run_start", vec![])` on that path, and on the second socket | The first returns `(418, b"xyz")`, and the `Dispatch` saw the body `abc`. The target with a space gives `ClientError::Request` both times: the request is built before a connection is opened. The path where nothing listens gives `ClientError::Connect` with that path, and its `Display` text is `cannot connect to the daemon on the socket ` followed by the path. The second socket gives `ClientError::Transport` | K1, C4 | U |
| 59 | `serve` with a `Dispatch` that uses `answer` with the backend of case 54; one that answers 200 with `nonsense` | `Client::call(&request)` of a `RunStartRequest` | The fixed `RunResponse` comes back equal; the fixed `ApiError` comes back as `ClientError::Response(ResponseError::Api(e))` with `e` equal; `nonsense` gives `ClientError::Response(ResponseError::Malformed { .. })` | K2 | U |
| 60 | As case 59 | `cli::run` with `RunArgs` of `demo` and `hello` and a `Vec<u8>` as `out`; with the backend that fails; with a writer that fails | Success writes the run id of the response and a line feed and nothing else, and the backend got the space `demo`, the workflow `hello` and no parameters. The failing backend gives `CliError::Client` and writes nothing. The failing writer gives `CliError::Output` | C1 | U |
| 83 | `serve` with the recording `Dispatch` of case 52; one connection of a client that keeps it open, for example the HTTP/1 client of `hyper` used directly | On that one connection, one after the other: a `POST` of `/v1/nope` with a body of 100 000 bytes; a `POST` of `/v1/run_start` with the body `abc` | Both are answered on the same connection, with 404 and with 418. The `Dispatch` was called once, with the body `abc`: the body of the request that `route` refused was read and dropped before its answer, so the connection stayed open and the next request was read from its first byte | T2, T4, T7 | U |

In `pero-wrapper`:

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 61 | A temporary folder as the working directory; the document of a `StepStart` for the command `exit 0`, and one for `exit 3` | `run_wrapper` with each document as `input` | `Ok(())`. The result file reads as a `StepResult` with the run id, the step and the attempt of the `StepStart`, `started_at` and `ended_at` `T0`, `stop` `None`, and `exit` `Exited { code: 0 }` or `Exited { code: 3 }`. The folder of the result file holds no other file | W4, W5, W6 | U |
| 62 | The same, with the environment `PATH=/usr/bin:/bin` and `A=b`, and the command `pwd -P > where.txt; env > env.txt; echo $$ > pid.txt; ps -o pgid= -p $$ > pgid.txt` | `run_wrapper` | `where.txt` names the working directory. Every line of `env.txt` names `PATH`, `A` or a variable that the shell sets by itself (`PWD`, `OLDPWD`, `SHLVL`, `_`), and `PATH` and `A` have the given values. The number of `pgid.txt` equals the number of `pid.txt` | W4 | U |
| 63 | A working directory that does not exist | `run_wrapper` | `Ok(())`. The result has `exit` `NotStarted { error }` with a text that is not empty, and `ended_at` equal to `started_at` | W5 | U |
| 64 | None | `run_wrapper` with an empty `input`; with a document that has one more member; with a reader that fails | `WrapperError::Input`, `WrapperError::Input`, `WrapperError::Read`. No file is written and no process is started | W6 | U |
| 65 | A fixture script kept in the crate that writes its arguments, its environment and its standard input, read to the end, into the folder named by the directory part of `PERO_TEST_CLOCK`, writes its own process id there and exits with 7 | `Launcher::new(script, Some(<folder>/clock)).start(step)`, then `wait` | The arguments are exactly `wrapper`. The environment holds `PERO_TEST_CLOCK` with the given value and does not hold `CARGO_PKG_NAME`, which the test process has. The standard input is one JSON document, and `run_wrapper` with these bytes as `input` runs the command of the `StepStart`. `process()` is `Some` with the process id that the script wrote and a start text that is not empty: the start is read while the script still waits for the end of its input, so the result does not depend on how fast the script is. `wait` returns a status with the code 7 | W1, W3 | U |
| 66 | None | `Launcher::new` with a path that does not exist, then `start` | `StartError::Spawn` with that path | W2 | U |

In `pero-workflow`:

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 67 | The texts HELLO and `bad` | `parse` of each | HELLO gives a `Workflow` equal to `serde_saphyr::from_str::<Workflow>` of the text. `bad` gives `ParseError::Invalid`; its `Display` text is `the workflow file is not valid`, and the `Display` text of its source equals that of the error of `serde_saphyr::from_str` | P1 | U |

In `pero`:

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 68 | The logger with a `ManualClock` at `T0` and a buffer as its writer | Records of the levels `error`, `warn`, `info`, `debug` and `trace` with the message `listening on the socket /tmp/p.sock`; then the clock is set to `2026-12-25T03:00:01.500Z` and one more `info` record is written | Four lines: `2026-12-25T03:00:00.000Z ERROR listening on the socket /tmp/p.sock`, the same with `WARN`, the same with `INFO`, and `2026-12-25T03:00:01.500Z INFO listening on the socket /tmp/p.sock`. `debug` and `trace` wrote nothing | M7 | U |
| 69 | The top-level `clap` type | `try_parse_from` of `["pero", "wrapper"]`, `["pero", "daemon"]`, `["pero", "run", "demo", "hello"]`; of `["pero", "wrapper", "x"]` and `["pero", "run", "Demo", "hello"]` | The first three parse, the third with the two names. The last two are errors | M1, M3 | U |
| 70 | The settings read through a function that gives chosen values | The settings of the daemon with all five set; with each one missing in turn; with `apps_root` empty; with `data_root` set to `data`; with `socket` set to the one byte `0xff`; with two missing. The settings of `run` with only `socket` set | All set: the five values. Missing or empty: the message `the setting <name> is not set: set the environment variable <VARIABLE>`, for example `the setting apps_root is not set: set the environment variable PERO_DAEMON_APPS_ROOT`. Relative: `the setting data_root is not an absolute path: data`. The byte `0xff`: `the setting socket is not valid UTF-8`. With two missing, the message names the first in the order of the table of section 5.1. `run` succeeds with `socket` alone | D1, C2 | U |
| 71 | A temporary folder; a regular file at the socket path; a data root that does not exist | The start of the daemon from step 3 of D2 on, to its error | The chain of the error starts with `cannot listen on the socket `; the data root does not exist; the regular file keeps its bytes | D2 | U |
| 82 | A temporary folder; a free socket path; a regular file `f`, and the data root set to `f/data`, which cannot be created | The start of the daemon from step 3 of D2 on, to its error | The chain of the error starts with `cannot create the data root ` followed by that path; the socket path does not exist any more: the socket was bound and its file was removed again; `f` keeps its bytes | D2 | U |
| 72 | The `Dispatch` of the daemon | `dispatch` for every entry of `COMMANDS` except `run_start`, with the body `{}` | Each: the status 503 and a body that reads as an `ErrorBody` with the code `unavailable` and the message `the skeleton does not serve the command <name>` | E1 | U |
| 73 | A user id for which `user_by_uid` returns `Ok(None)`: the first such one of 2147483646, 2147483645 and 2147483644 | `handle` of a `run_start` request with `Caller::Local` of that id | `unauthenticated` with the message `no user has the user id <uid>`. Nothing is created | E2, E8 | U |
| 74 | A spaces root with `demo/pero/hello.yaml` holding HELLO with `name: other`, `demo/pero/raw.yaml` holding the two bytes `0xff 0xfe`, and no space `nope` | `handle` for `nope` and `hello`; for `demo` and `missing`; for `demo` and `hello`; for `demo` and `raw` | `not_found` with `no space nope is visible to the caller`; then three times `not_found` with `the workflow <workflow> has no accepted version in the space demo`. Nothing is created | E3, E4, E8 | U |
| 75 | Workflows that read by 011: HELLO with a second step; HELLO whose step has `workdir: x`; HELLO with a top-level `params` that declares `region`; HELLO without the line `timeout: 1m`; HELLO with `description: d` | `handle` for each | The first four: `unavailable` with `the skeleton cannot run the workflow <name>: it runs one step with id, run and timeout, and nothing else`, and nothing is created. The fifth is accepted | E5, E8 | U |
| 76 | HELLO | `handle` with `params` holding `region` and `zone` | `invalid` with `the workflow hello has no parameter region`. Nothing is created | E6, E8 | U |
| 77 | HELLO; the clock at `T0`; a source of randomness that gives 7; a `Launcher` on a path that does not exist | `handle`, and look at the data root before the task of the run is polled | `Ok` with `run` equal to `RunSummary::new` of the two documents below, so with the status `queued` and the run id `RunId::new(T0, 7)`. The files `workflow.yaml`, `context.json`, `run.json` and `steps/hello/state.json` exist at the paths of section 5.7 and nothing else exists below the data root; `workflow.yaml` has the bytes of the workflow file, and the other three read as the values of “The run at its creation” of section 7, with the name of the calling user | E7, R3 | U |
| 78 | As case 77, with a source of randomness that gives 7, 7, 9, and one that always gives 7 | Two requests with the first source; two requests with the second | First source: the second run has the id `RunId::new(T0, 9)`. Second source: the second request is answered `internal`, and the files of the first run are unchanged | E7, E9 | U |
| 79 | As case 77 | Let the task of the run finish | `run.json` has the status `failed` and `ended_at` `Some(T0)`. `state.json` has the status `failed`, the `invocation` of R1 with the apps root, the host name, `PATH` and `PERO_RUN_ID`, and one attempt: `number` 1, `started_at` `T0`, `ended_at` `Some(T0)`, no `process`, `reason` `start_failed`, and a `detail` that starts with `cannot start the wrapper ` | R1, R2 | U |
| 80 | As case 77, with a `Launcher` on a fixture script kept in the crate that reads its standard input to the end and exits with 0 without writing a file | Let the task of the run finish | `run.json` has the status `needs_attention` and no `ended_at`. `state.json` has the status `lost` and one attempt with a `process` whose `pid` is above 0, `reason` `lost`, a `detail` that is one line and not empty, and `ended_at` `Some(T0)`. The script lives until its input ends, so the start of its process is read and the step is handed over whatever the load of the machine is: the case cannot end in the row of a failed start | R1, R2, W3 | U |
| 81 | The code that ends an attempt (R2), called without starting a process | A usable result with `Exited { code: 0 }`; with `Exited { code: 3 }`; with `Signaled { signal: 9 }`; with `NotStarted { error: "no such folder" }`; a result with another attempt number; bytes that are not a step result; no result file | The first five rows of the table of R2: the last three inputs are “no usable result”. For each: the fields of the attempt, the status of the step and the status of the run that the row gives, and for the run also whether `ended_at` is there. For “no usable result” that is the step status `lost`, the run status `needs_attention` and no `ended_at`; for the four others `ended_at` is `Some(T0)` | R2 | U |

## Commands: kind C

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 90 | The task worktree | `scripts/check.sh` | It ends with `all checks passed` | X1 | C |
| 91 | The task worktree, after case 90 | `cargo test -p pero-acceptance --lib --test skeleton` | Every test passes, the unit tests of the harness (cases 44 to 46) among them, also when nothing else of the workspace was built before | H3, X1 | C |
| 92 | The task worktree | `git diff --name-only main...HEAD` | Every path is one that section 9 of the specification lists | X3 | C |
| 93 | The task worktree | `cargo tree -p pero -e normal -f '{p} {f}'` | The line of `tokio` names neither `rt-multi-thread` nor `full`; the line of `hyper` names `http1` and not `http2`; every package of the tree outside the workspace was in `Cargo.lock` of main or is a dependency of a crate that section 8 lists | X2 | C |

## Review: kind R

| # | What the reviewer reads | Expected | Checks | Kind |
| --- | --- | --- | --- | --- |
| 94 | `crates/pero/src/main.rs` | One runtime, built with `new_current_thread`, `enable_io`, `enable_time` and `build_local`; the three commands run in its `block_on`; the clock is created once, after the arguments are parsed and before anything else | M4, M6 | R |
| 95 | A search of the four crates for `send_signal`, `kill`, `kill_on_drop`, `println!`, `eprintln!`, `std::env::var`, `current_exe` and `std::thread` | No signal is sent and no thread is started. Only `pero` reads the environment, prints (through a writer) and calls `current_exe`, once | M8, D7, W7, W3 | R |
| 96 | `crates/pero/src/daemon.rs` | The log lines of D3 and D5 have exactly the texts of the statements; the warning is the first record. SIGINT is handled as SIGTERM. On either, the daemon exits with 0 without waiting for a run and without touching a wrapper | D3, D5 | R |
| 97 | `pero_api::server` | The caller is read once per connection; when it cannot be read, the answer is `unauthenticated` with the message of section 5.7. An accept error removes the socket file and ends `serve` with `ServeError::Accept`. When the mode of the socket file cannot be set, the file is removed and the result is `BindError::Permissions`. Every answer is sent only after the body was read as T4 says, on every path: a `route` error, a caller that cannot be read, a body that is too long, and `dispatch`; nothing is decided from `Content-Length` alone. The connection is built with `auto_date_header(false)` and without a timer. Nothing panics on input | T1, T3, T4, T6, T8, T9 | R |
| 98 | `crates/pero/src/backend.rs` and `engine.rs` | A failure of the daemon is answered `internal` with a message that names what failed, and so is an error of `user_by_uid`. The run is a task started with `spawn_local`; a failure in it is logged at the level `error` and ends only that task; an error of `StartedStep::wait` is logged at the level `warn` and treated as the end of the wrapper. A run whose step is lost is left in `needs_attention` and nothing is started for it. No marker, audit record or log file is written, and nothing looks at old runs at start | E2, E9, R1, R2, R4, R5 | R |
| 99 | Every place that writes a file | It goes through `pero_platform::write_atomic`. The daemon never writes a result file, and the wrapper writes nothing else | R3 | R |
| 100 | `tests/acceptance/src/` and `tests/acceptance/tests/skeleton/` | Real time is read and slept only in `wait_for`, which carries the `allow` with its reason. The harness keeps for every child whether it is held or collected, sets “collected” in the statement that calls `try_wait` or `wait`, for a status and for an error alike, and calls the two only at the places of the table of H15. A signal is sent only at the three places of H11, each after a look at that state and with no call in between that could collect the child. `send_signal` is named once, as the sender of a `Daemon` that `Sandbox` makes, and the target is built from `Child::id()` read at the spawn and from nothing else. The daemon is started with `process_group(0)` of `std`. No signal handler is installed and no disposition is changed. `wait_ready` counts only a whole HTTP answer as ready, never a connection alone. `http_request` reads one answer and nothing after it, and does not fail on an error of its write. No test signals anything, and none passes `Daemon::pid` to something that signals. `Sandbox::command` clears the environment before it sets the seven variables. The safety rules at the top of this file hold | H1, H5, H6 to H9, H11, H12, H15 | R |
| 101 | The acceptance tests of this task | No assertion about a duration; every compared time comes from the test clock | X4 | R |
| 102 | The public items of sections 5.2 to 5.6 and the stub modules of `pero` | The documentation comments of X5 are there, with the owner of each module | X5 | R |
| 103 | The manifests of the four crates and of the acceptance crate | They are what section 8 lists; a difference that section 8 allows has its reason in `notes.md`. The manifest of the acceptance crate differs from main by exactly the two changes of section 8 | X2 | R |
| 104 | `pero_wrapper` | A command that a signal ended is reported as `Exit::Signaled` with the number of the signal. No test of this task ends a process with a signal to show it: case 81 covers the mapping in the daemon with a constructed result, and 120 owes the test of the wrapper. `StartError::Encode` and `StartError::Handover` are returned as W2 says, and after a failed handover nothing is signalled. In `start`, `process_start` is called once, after the spawn and before the first write to the standard input of the wrapper | W2, W3, W5 | R |
| 105 | `crates/pero/src/daemon.rs` and `main.rs` | The start has the order of D2. Both handlers are installed with `tokio::signal::unix::signal` before `Listener::bind` is called, and the `shutdown` future that `serve` gets is built from those two, so a signal between the bind and the first accepted connection is not lost. The data root is created after the bind. `serve` is called last, and nothing accepts a connection before it. A step that fails after the bind removes the socket file before the daemon fails by M5, with the message of section 5.7 | D2, D5, D8 | R |

## Coverage

| Statement | Cases |
| --- | --- |
| M1 | 1, 69 |
| M2 | 2 |
| M3 | 3, 4, 5, 6, 69 |
| M4 | 7, 8, 31, 94 |
| M5 | 7, 9, 29 |
| M6 | 94 |
| M7 | 10, 68 |
| M8 | 95 |
| D1 | 70 |
| D2 | 8, 10, 11, 71, 82, 105 |
| D3 | 10, 96 |
| D4 | 30 |
| D5 | 11, 96, 105 |
| D6 | 32 |
| D7 | 95 |
| D8 | 10, 11, 105, and every case that uses `start_daemon` |
| T1 | 30, 50, 97 |
| T2 | 20, 21, 22, 51, 83 |
| T3 | 13, 20, 52, 97 |
| T4 | 24, 28, 53, 83, 97 |
| T5 | 20, 23, 52, 54 |
| T6 | 20, 21, 51, 52, 97 |
| T7 | 55, 83 |
| T8 | 11, 56, 97 |
| T9 | 42, 57, 97 |
| K1 | 53, 58 |
| K2 | 59 |
| C1 | 12, 19, 60 |
| C2 | 12, 70 |
| C3 | 29 |
| C4 | 9, 11, 58 |
| E1 | 20, 72 |
| E2 | 13, 73, 98 |
| E3 | 25, 74 |
| E4 | 26, 74 |
| E5 | 75 |
| E6 | 27, 76 |
| E7 | 12, 13, 14, 20, 31, 77, 78 |
| E8 | 23, 25, 26, 27, 73 to 76 |
| E9 | 78, 98 |
| R1 | 12, 14, 15, 18, 79, 80, 98 |
| R2 | 12, 14, 19, 79, 80, 81, 98 |
| R3 | 31, 77, 99 |
| R4 | 98 |
| R5 | 14, 98 |
| W1 | 17, 65 |
| W2 | 66, 104 |
| W3 | 14, 18, 65, 80, 95, 104 |
| W4 | 14, 15, 16, 17, 61, 62 |
| W5 | 14, 19, 61, 63, 104 |
| W6 | 61, 64 |
| W7 | 95 |
| W8 | 15 |
| P1 | 26, 67 |
| H1 | 36, 100 |
| H2 | 35 |
| H3 | 39, 91 |
| H4 | 37 |
| H5 | 15, 37, 100 |
| H6 | 7, 41, 100 |
| H7 | 10, 11, 44, 100 |
| H8 | 8, 11, 44, 100 |
| H9 | 33, 34, 44, 45, 46, 100 |
| H10 | 12 |
| H11 | 46, 100 |
| H12 | 40, 43, 100 |
| H13, H14 | 38 |
| H15 | 44, 45, 46, 100 |
| X1 | 90, 91 |
| X2 | 93, 103 |
| X3 | 92 |
| X4 | 101 |
| X5 | 102 |
| 013 S1 to S6, for `run_start` | 20 to 24, 28, 51 to 54. 150 owes them for every command |
| 013 B1, B2, B4 to B6, for `run_start` | 13, 20, 23, 25 to 27, 73 to 76. B3 is not kept (decision D6): 140 and 300 owe it |
