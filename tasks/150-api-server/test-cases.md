# 150-api-server: test cases

Design iteration 1. The statement numbers refer to `spec.md`, section 6; “5.1” to “5.5” are sections of it. “020, case 30” is a test case of 020.

Kinds:

- **A**: acceptance test, written in `tests/acceptance/tests/api_server/` from the specification, before development. The folder is one test target, `api_server`, with a `main.rs` that lists its modules. Cases 1 to 37 start `pero daemon` through `Sandbox`. Cases 40 to 57 serve a dispatch of the test in the test process, through `Served` (5.5), and start no `pero`.
- **U**: unit test next to the code, written by the developer, in `crates/pero-api/src/` or, where the case says so, in `crates/pero/src/tests.rs`.
- **I**: the end-to-end tests that must pass after every task, run by the integration tester.
- **C**: a command that the integration tester runs in the task worktree; it changes no tracked file.
- **R**: read by the code reviewer in the local diff between main and the task branch.

Counts: 48 A, 19 U, 1 I, 3 C, 1 R.

## Safety and waiting

The rules of 020 hold for every acceptance test (its `tests/skeleton/main.rs` lists them):

- No test sends a signal, and no test passes a process id to anything that signals. A daemon ends by `Daemon::terminate`, by `Daemon::wait_exit` or when its `Daemon` is dropped.
- `pero` is started only through `Sandbox`. Case 37 starts `/usr/bin/curl` through `Sandbox::run`.
- A test waits only through `wait_for`, or through a blocking read or write of a connection that has the timeouts of `WATCHDOG`. No test sleeps and none measures time. Time is the test clock of the sandbox (cases 1 to 37) or a `ManualClock` of the test (cases 40 to 57).
- No test sends a request body of more than `MAX_REQUEST_BYTES + 1` bytes.
- An assertion that something has *not* happened is made only at a moment at which the specification says it cannot have happened yet, never after a wait that is meant to give it time.

## Conventions

- `sb` is `Sandbox::new()`. “With `hello`” means that the workflow file HELLO of 020 is written into the space `demo` before the daemon starts. `daemon` is `sb.start_daemon()`. `S` is the text of `sb.socket()`.
- `post(name, body)` is `http_request(sb.socket(), "POST", &command_path(name), &[], body)`.
- `err(code, message)` is `encode_error(&ApiError::new(code, message))`: a status and a body. “`a` is `err(…)`” means that `a.status` and `a.body` are that pair.
- `route_err(method, target)` is `encode_error(&route(method, target).unwrap_err())`.
- `SCHEMA` is `pero_contracts::workflow::workflow_schema()`. “`a` is the schema” means: `a.status` is 200, and `decode_response::<WorkflowSchemaRequest>(200, &a.body)` gives a value whose `schema` equals `SCHEMA`.
- `REQ` is `{"space":"demo","workflow":"hello"}`, 35 bytes, as in 020.
- `data(sb)` is `tree(sb.data_root())`. “Nothing is created” means that the tree taken before the action equals the one taken after it.
- “The daemon still serves” means that `post("workflow_schema", b"")` is the schema.
- `T(n)` is `t0()` plus `n` seconds. The test clock of a sandbox and a new `ManualClock` stand at `t0()`.
- `raw` is a new blocking `std::os::unix::net::UnixStream` to the socket, with a read timeout and a write timeout of `WATCHDOG`, as in 020, case 42.
  - `raw.send(bytes)` writes the bytes with one `write_all` and ignores an error of the write.
  - `raw.rest()` reads until the connection ends or a read fails with an error that is not the timeout, and returns the bytes read. A timeout fails the test. On Linux a connection that the peer closed with unread bytes ends with “connection reset” after the bytes that were sent; `rest()` returns those bytes.
  - “`raw.rest()` is one answer” means that the bytes are exactly one HTTP/1.1 answer: a status line, headers, an empty line, and a body of as many bytes as `content-length` says, with nothing after it. The case then names its status and its body.
  - “`raw.rest()` is empty” means that no byte came: the connection was closed without an answer.
  - “`raw.rest()` is a refusal of `hyper`” means that the bytes are one status line with the status 400, 414 or 431, header lines and an empty line, and that what follows is no byte, or as many bytes as a `content-length` of the head says. It is the answer that `hyper` gives by itself (M1) and is not in the error format.
  - `raw.closed()` makes one read that does not block: the end of the connection or an error that is not “would block” gives `Some(())`, “would block” gives `None`, and a byte fails the test.
- A request written out as bytes uses `\r\n` line ends; `head(target, extra)` is `POST <target> HTTP/1.1\r\nHost: pero\r\n<extra>\r\n`, where `extra` is zero or more header lines, each with its `\r\n`.
- In the cases 40 to 57: `clock` is `ManualClock::new(t0())`; `served` is `Served::start(sb.socket(), SocketAccess::Owner, clock.clone(), Limits::default(), …)` with the dispatch `Script`, unless the case gives other limits or another access; `sb` only gives the socket path and the temporary folder. Requests go to `/v1/daemon_status` unless the case names another path; `get(body)` is `http_request(sb.socket(), "POST", "/v1/daemon_status", &[], body)`. `me` is `Caller::Local { uid: pero_platform::current_uid() }`.
- `Script` is a `Dispatch` of the test that does not read a body as a request. It shares counters with the test thread. At the start of every call it records `(command.name, caller, body)` and adds one to `started`; `in_flight` is the number of calls that have started and neither returned nor been dropped; `finished` counts the calls that returned, and `dropped` the calls whose future was dropped before it returned. What a call returns depends on the body:
  - `wait`: it waits until the test calls `script.open()`, then returns `(200, b"{}")`. After `open()`, every such call returns at once.
  - `big`: `(200, body)` with a body of 4 194 304 bytes `x`.
  - `panic`: it panics.
  - `status <n>`, such as `status 599`: `(n, b"xyz")`.
  - Anything else: `(200, b"{}")`.

## The socket file (A, with the daemon)

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 1 | `sb`; `daemon` | None | `sb.socket()` names a socket, and its permission bits (`mode & 0o7777`) are exactly `0o600` | F1, F2, K1 |
| 2 | `sb`; `d1 = sb.start_daemon()`; `drop(d1)`, which kills it. The path `S` still names a socket | `d2 = sb.start_daemon()` | `d2` starts: the daemon still serves. `d2.stderr()` has a line that holds `INFO` and `removed the socket file S, which no process was listening on`. The permission bits of the socket are `0o600`. Then `d2.terminate()` has the code 0, and `S` does not exist | F1 step 3, F2, Z5, K4 |
| 3 | `sb`; a `std::os::unix::net::UnixListener` is bound at `S` and dropped, so the socket file stays and nobody listens | `sb.start_daemon()` | The daemon still serves, and its standard error has the `INFO` line of case 2 | F1 step 3 |
| 4 | `sb`; `l`, a `std::os::unix::net::UnixListener` bound at `S`, is kept and accepts nothing; `ino` is the inode number of `S` | `out = sb.spawn_daemon().wait_exit()` | `out.code` is 1. Exactly one line of `out.stderr` starts with `pero: `; it is the last line and is `pero: cannot listen on the socket S: another process is listening on it`. The inode number of `S` is `ino`. With `l` set to non-blocking: the first `l.accept()` gives a connection, and a read of it gives the end of the connection with no byte; the second `l.accept()` gives “would block”: the daemon connected once and sent nothing | F1 step 3, M4 |
| 5 | `sb`; `d1 = sb.start_daemon()`; `ino` is the inode number of `S` | `out = sb.spawn_daemon().wait_exit()` | `out.code` is 1; the last line of `out.stderr` is the line of case 4, and it is the only one that starts with `pero: `. The inode number of `S` is `ino`. The first daemon still serves | F1 step 3 |
| 6 | `sb`; a regular file with the bytes `keep` at `S` | `out = sb.spawn_daemon().wait_exit()` | `out.code` is 1; the last line of `out.stderr` is `pero: cannot listen on the socket S: the path exists and is not a socket`, the only one that starts with `pero: `. The file still holds `keep` | F1 step 2 |
| 7 | `sb`; an empty folder at `S` | As case 6 | As case 6, and `S` is still an empty folder | F1 step 2 |
| 8 | Three starts, each with a symbolic link at `S`: (a) to a regular file of the sandbox; (b) to a path that names nothing; (c) to the socket file of a listener `l2` that the test holds, bound at the socket path of a second `Sandbox` | As case 6, for each | For each: `out.code` is 1 and the last line is the line of case 6; `std::fs::read_link(S)` gives the same target as before. In (c), `l2`, set to non-blocking, gives “would block” on `accept`: the daemon did not follow the link | F1 step 2 |
| 9 | `sb`; `P` is `S` followed by `/`. Two starts: (a) nothing at `S`; (b) an empty folder at `S` | `c = sb.command(&["daemon"])` with `PERO_DAEMON_SOCKET` set to `P`; `out = sb.spawn_daemon_with(c).wait_exit()` | `out.code` is 1; the last line of `out.stderr` is `pero: cannot listen on the socket P: a path that ends with a slash names a folder`. In (a) nothing exists at `S`; in (b) `S` is still an empty folder | F1 step 1 |
| 10 | `sb`; `P` is the folder of `S` joined with `no/s`; the folder `no` does not exist | As case 9, with `P` | `out.code` is 1. Exactly one line of `out.stderr` starts with `pero: `, and it starts with `pero: cannot listen on the socket P: `. The folder `no` does not exist | F1 step 4 |
| 11 | `sb`; `P` is the folder of `S` joined with a name of 200 letters `l` | As case 9, with `P` | `out.code` is 1; the one line that starts with `pero: ` starts with `pero: cannot listen on the socket P: `. Nothing exists at `P` | F1 step 4 |
| 12 | `sb`; `daemon`; three connections: `c1 = raw`, which sends nothing; `c2 = raw`, which sends `POST /v1/workflow_schema HTTP/1.1\r\nHost: pero\r\nContent-Le`; `c3 = raw`, which sends `head("/v1/workflow_schema", "Content-Length: 10\r\n")` and the two bytes `{}` | `out = daemon.terminate()` | `out.code` is 0, and `S` does not exist. `c1.rest()`, `c2.rest()` and `c3.rest()` are empty: a connection without a command does not hold the stop and gets no answer | Z3, Z4, Z5, K4 |

## The protocol (A, with the daemon)

Start of every case: `sb` with `hello`, and `daemon`.

| # | Action | Expected | Statements |
| --- | --- | --- | --- |
| 20 | For every `info` of `COMMANDS`: `a = post(info.name, b"[]")` | For every one of the nineteen: `a` is `err(BadRequest, "the request of <info.name> is not valid: expected a JSON object")`. Nothing is created. The message carries `C::NAME` of the request type that read the body, so each command has an arm, the arm has the request type of that command, and the request is read before anything else is done | C1, C2, K1, K2 |
| 21 | `post("workflow_schema", b"")`; `post("workflow_schema", b"{}")`; `post("workflow_schema", b" {} ")` | Each is the schema, with the header `content-type` `application/json`, and each body is `serde_json::to_vec(&WorkflowSchemaResponse { schema: SCHEMA })`. Nothing is created | C5, K2 |
| 22 | `body = br#"{"space":"demo"}"#`; `a = post("workflow_schema", body)` | `a` is `encode_error(&decode_request::<WorkflowSchemaRequest>(body).unwrap_err())`, with the status 400 | C2 |
| 23 | Four answers: `post("workflow_schema", b"")`; `post("nope", b"{}")`; `http_request(sb.socket(), "GET", "/v1/workflow_schema", &[], b"")`; `post("workflow_schema", b"[]")` | The statuses are 200, 404, 405 and 400. Every answer has `content-type` `application/json`, a `content-length` that is the length of its body, and `connection` `close`. None has a header `date`. The third has `allow` `POST`; the others have no header `allow` | R1, R2 |
| 24 | `raw.send` of two requests in one write: `head("/v1/a", "Content-Length: 0\r\n")` followed by `head("/v1/b", "Content-Length: 0\r\n")` | `raw.rest()` is one answer: the status 404 and the body of `route_err("POST", "/v1/a")`. The second request is not answered. The daemon still serves | N1, Q7, R2 |
| 25 | For each method of `post`, `FROB`, `DELETE`, `PATCH`: `a = http_request(sb.socket(), method, "/v1/workflow_schema", &[], b"")` and `b = http_request(sb.socket(), method, "/v1/nope", &[], b"")` | `a` is `route_err(method, "/v1/workflow_schema")`, with the status 405 and the header `allow` `POST`. `b` is `route_err(method, "/v1/nope")`, with the status 404 | Q1, Q2 |
| 26 | `http_request` with the method `POST`, an empty body and the targets (a) `/v1/workflow_schema#x`; (b) `/v1/nope#x`; (c) `/v1/workflow_schema?x=1#y`; (d) `http://pero/v1/workflow_schema`; (e) `/v1/workflow%5Fschema`. And (f) the method `OPTIONS` with the target `*` | (a) is the schema: the fragment did not reach the server. (b) is `route_err("POST", "/v1/nope")`. (c) is `route_err("POST", "/v1/workflow_schema?x=1")`. (d) and (e) are `route_err("POST", target)` with the target as sent. (f) is `route_err("OPTIONS", "*")`. (b) to (f) have the status 404 | Q2 |
| 27 | (a) `raw.send` of `head("/v1/workflow_schema", "Transfer-Encoding: chunked\r\n")` followed by `2\r\n{}\r\n0\r\n\r\n`. (b) The same with the chunk `2\r\n[]\r\n` | (a) `raw.rest()` is one answer, the schema. (b) `raw.rest()` is one answer, `err(BadRequest, "the request of workflow_schema is not valid: expected a JSON object")`: the body was read from its chunks | Q3 |
| 28 | (a) `raw.send` of `head("/v1/run_start", "Content-Length: 40\r\n")` and `REQ`, then the sending side is closed (`shutdown(Write)`). (b) `raw.send` of `head("/v1/run_start", "Transfer-Encoding: chunked\r\n")` followed by `zz\r\n` and `REQ` | In both, `raw.rest()` is empty. Nothing is created: no run was started. The daemon still serves | M2 |
| 29 | `raw.send` of `head("/v1/workflow_schema", "Content-Length: 2\r\n")` and `{}`; the sending side is closed; then `raw.rest()` | One answer, the schema | M3 |
| 30 | One `raw` for each of these bytes, sent and followed by `raw.rest()`: (a) `this is not http\r\n\r\n`; (b) `POST v1/run_start HTTP/1.1\r\nHost: pero\r\nContent-Length: 35\r\n\r\n` and `REQ`; (c) `head("/v1/run_start", "Content-Length: abc\r\n")`; (d) `head("/v1/run_start", "Content-Length: 35\r\nContent-Length: 36\r\n")` and `REQ`; (e) `PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n` | For each: `raw.rest()` is empty, or it is a refusal of `hyper`. Nothing is created. The daemon still serves | M1, M5 |
| 31 | (a) `raw.send` of a request to `/v1/workflow_schema` whose head has exactly 8 000 bytes, filled up by one header `X-Pad`, with `Content-Length: 2` and the body `{}`. (b) The same path and body with 50 headers in all, in a head of at most 8 000 bytes. (c) A request to `/v1/run_start` with the body `REQ` whose head has 20 000 bytes, filled up by one header. (d) The same with 100 000 bytes. (e) The same path and body with 150 headers in a head of at most 8 000 bytes | (a) and (b): `raw.rest()` is one answer, the schema. (c), (d) and (e): `raw.rest()` is empty, or it is a refusal of `hyper`; nothing is created. The daemon still serves | Q5, M1 |
| 32 | `raw.send` of `head("/v1/workflow_schema", "Expect: 100-continue\r\nContent-Length: 2\r\n")`; read exactly 25 bytes; `raw.send` of `{}`; `raw.rest()` | The 25 bytes are `HTTP/1.1 100 Continue\r\n\r\n`. `raw.rest()` is one answer, the schema | Q6 |
| 33 | As case 32 up to the 25 bytes, which show that the daemon accepted the connection while its clock stood at `t0()`. Then `sb.clock().set(T(29))`; `raw.send` of `{}`; `raw.rest()` | One answer, the schema: 29 seconds are within the limit | T1, T2 |
| 34 | (a) `raw.send` of `head("/v1/run_start", "Expect: 100-continue\r\nContent-Length: 35\r\n")`; read the 25 bytes; `sb.clock().set(T(30))`; `raw.rest()`. (b) `raw`, which sends nothing; then `wait_for` with a probe that moves the clock of the sandbox on by 30 seconds and returns `raw.closed()`. (c) As (b), after `raw.send` of `POST /v1/run_start HTTP/1.1\r\nHost: pe` | (a) `raw.rest()` is empty, and nothing is created. (b) and (c): the wait ends, so the daemon closed the connection; the probe moves the clock at every poll because the test cannot know at which time the daemon accepted the connection. After each: the daemon still serves | T1 |
| 35 | 64 connections `raw`, which send nothing; `wait_for` a line of `daemon.stderr()` that holds `WARN` and `the limit of 64 open connections is reached, further connections wait`; `late = raw`; `late.send` of `head("/v1/nope", "Content-Length: 0\r\n")`; then one of the 64 is dropped; `late.rest()` | `late.rest()` is one answer, `route_err("POST", "/v1/nope")`. After the other 63 are dropped, the daemon still serves | N6 |
| 36 | As case 35 up to `late.send`. The line shows that the daemon accepted all 64 while its clock stood at `t0()`. Then `sb.clock().set(T(30))`; `late.rest()` | `late.rest()` is one answer, `route_err("POST", "/v1/nope")`: the time limit closed the 64 and made room. `rest()` of each of the 64 is empty | T1, N6 |
| 37 | `sb.run` of `/usr/bin/curl --silent --show-error --max-time 60 --unix-socket S --data {} http://pero/v1/workflow_schema` | The exit code is 0, and the standard output reads as a `WorkflowSchemaResponse` whose `schema` is `SCHEMA`. `curl` sends a `Content-Type` that is not JSON, which the server does not look at. Linux and macOS both have `/usr/bin/curl`; without it the test fails and says so. The `--max-time` is a watchdog only | Q1, Q3, R1; the concept, “API and MCP” (“the API can be called with curl”) |

## The server in the test process (A, with `Served`)

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 40 | `served`; `x = raw`; `x.send` of a request with the body `wait`; `wait_for` `started == 1` | `served.begin_stop()`; `y = get(b"{}")` | `y` is `err(Unavailable, "the daemon is stopping")`, and `started` is still 1. At this moment `served.stopped()` is false and `S` exists: a command is in flight. Then `script.open()`: `x.rest()` is one answer, 200 with `{}`; `wait_for` `served.stopped()`; `S` does not exist; `finished` is 1 and `dropped` is 0 | Z2, Z3, Z5, Z6, N3 |
| 41 | As case 40 up to `begin_stop()` | `http_request(sb.socket(), "POST", "/v1/nope", &[], b"{}")`; `http_request(sb.socket(), "GET", "/v1/daemon_status", &[], b"")` | `route_err("POST", "/v1/nope")` with 404, and `route_err("GET", "/v1/daemon_status")` with 405 and `allow` `POST`: while the server stops, the earlier steps answer as always. `started` is still 1. Then `script.open()` and `served.stop()` | Z2, Q1 |
| 42 | `served`; `x = raw`; `x.send` of a request with the body `wait`; `wait_for` `started == 1`; `served.begin_stop()`; `wait_for` `clock.next_deadline() == Some(T(10))`; at this moment `clock.pending_sleeps()` is 1 and `served.stopped()` is false | `clock.advance(10 seconds)` | `wait_for` `served.stopped()`. `x.rest()` is empty. `started` is 1, `finished` is 0 and `dropped` is 1: the command was dropped where it waited. `S` does not exist | Z3, Z4, Z5, T3 |
| 43 | `served`; `c = raw`; `c.send` of `POST /v1/daemon_status HTTP/1.1\r\nHost: pe`; `wait_for` `clock.pending_sleeps() == 1` | `served.begin_stop()` | `wait_for` `served.stopped()`, with the clock not moved: nothing is busy. `c.rest()` is empty. `clock.pending_sleeps()` is 0. `started` is 0. `S` does not exist | Z3, Z4, Z6 |
| 44 | `served`; `x = raw`; `x.send` of a request with the body `wait`; `wait_for` `started == 1` | `drop(x)`; `script.open()` | `wait_for` `finished == 1`; `dropped` is 0: the command ran to its end without its client. `get(b"{}")` is 200 with `{}` | N3 |
| 45 | `served`; `x = raw`; `x.send` of a request with the body `wait`; `wait_for` `started == 1` | `y = get(b"{}")`; then `z = raw`; `z.send` of a request with the body `wait`; `wait_for` `started == 3` | `y` is 200 with `{}`, while `x` waits. At `started == 3`, `in_flight` is 2: `dispatch` was called while an earlier call had not returned. Then `script.open()`: `x.rest()` and `z.rest()` are each one answer, 200 with `{}` | N2, N4 |
| 46 | `served`; `c = raw`, which sends nothing; `wait_for` `clock.next_deadline() == Some(T(30))` | `clock.advance(29 seconds)`; at this moment `clock.pending_sleeps()` is 1; `c.send` of a whole request with the body `{}`; `c.rest()`. Then `wait_for` `clock.pending_sleeps() == 0`; `d = raw`, which sends nothing; `wait_for` `clock.next_deadline() == Some(T(59))`; `clock.advance(30 seconds)`; `d.rest()` | `c.rest()` is one answer, 200 with `{}`. `d.rest()` is empty. `started` is 1: the request of `d` never came, and nothing was dispatched for it | T1, T2, T5 |
| 47 | `served` | At once: `clock.pending_sleeps()`. Then `x = raw`; `x.send` of a request with the body `wait`; `wait_for` `started == 1`; at this moment `clock.pending_sleeps()`. Then `script.open()`; `x.rest()`; `wait_for` `clock.pending_sleeps() == 0` | The first count is 0: an idle server holds no sleep. The second is 0: the sleep of the request is dropped before `dispatch` is called, and a running command holds none. `x.rest()` is one answer, and the last wait ends: a connection that has ended holds no sleep | T2, T3, T5, L1 |
| 48 | `served` | For `n` of 200, 201, 418 and 599: `a = get(b"status <n>")`. For `n` of 0, 99, 100, 199, 600, 999, 1000 and 65535: `b = get(b"status <n>")` | Each `a` has the status `n`, the body `xyz` and the `content-type` `application/json`. Each `b` is `err(Internal, "the dispatch answered daemon_status with the status <n>, which is not from 200 to 599")`. `started` is 12 | R3 |
| 49 | `served` | `a = get(b"panic")`; `b = get(b"{}")` | `a` is `err(Internal, "the command daemon_status failed inside the daemon")`. `b` is 200 with `{}`, and `served.stopped()` is false | N5 |
| 50 | `served` | (a) `http_request(sb.socket(), "POST", "/v1/workflow_list", &[("Content-Type", "text/plain"), ("X-Pero-User", "root")], body)` with a body of the bytes `any`, 0x00 and 0xFF. (b) `http_request(sb.socket(), "POST", "/v1/run_start", &[], b"")`. (c) The path `/v1/daemon_status` with a body of `MAX_REQUEST_BYTES` spaces. (d) The same with `MAX_REQUEST_BYTES + 1` spaces | (a), (b) and (c) are 200 with `{}`. The record of the script holds, in this order, `("workflow_list", me, the five bytes)`, `("run_start", me, no bytes)` and `("daemon_status", me, MAX_REQUEST_BYTES spaces)`, and nothing else. (d) is `err(TooLarge, "the request of daemon_status has more than 1048576 bytes")`. The caller is the user of the test in every record, whatever the request said | I1, Q1, Q3, Q4 |
| 51 | `served` with `Limits { answer_timeout: 20 seconds, ..Limits::default() }`; `x = raw`; `x.send` of a request with the body `big`; nothing is read; `wait_for` `clock.next_deadline() == Some(T(20))` | `clock.advance(20 seconds)`; `bytes = x.rest()` | `bytes` has fewer than 4 194 304 bytes: the answer was cut. `finished` is 1. `get(b"{}")` is 200 with `{}` | T4 |
| 52 | `served` | `a = get(b"big")` | `a.status` is 200, and `a.body` is 4 194 304 bytes `x` | R4 |
| 53 | `served` with `Limits { max_connections: 2, answer_timeout: 20 seconds, ..Limits::default() }`; `x1` and `x2`, each a `raw` that sends a request with the body `wait`; `wait_for` `in_flight == 2`; at this moment `clock.pending_sleeps()` is 0; `x3 = raw`, which sends nothing | `clock.advance(30 seconds)`; `script.open()`; `x1.rest()`; `x2.rest()`; `wait_for` `clock.next_deadline() == Some(T(60))`; `x3.send` of a whole request with the body `{}`; `x3.rest()` | `x1.rest()` and `x2.rest()` are each one answer, 200 with `{}`. The wait ends: the third connection was accepted only after one of the two was no longer open, at `T(30)`, so its request has until `T(60)`. A server without the limit accepts it at `t0()` and closes it when the clock moves. `x3.rest()` is one answer, 200 with `{}` | N6, T1 |
| 54 | Two servers, one after the other, on the socket of a `Sandbox` each: `Served::start` with `SocketAccess::Everyone`, and with `SocketAccess::Owner` | For each: the permission bits of the socket file; `get(b"{}")` | The bits are exactly `0o666` and `0o600`. Both answer 200 with `{}` | F2 |
| 55 | (a) `served`; the socket file is renamed to a sibling path, and a regular file with the bytes `keep` is written at `S`. (b) `served`; the socket file is removed | `served.stop()` | (a) `stop` returns; `S` still holds `keep`, and the sibling path still names a socket: the server removes only the file that it created, at its own path. (b) `stop` returns | Z5 |
| 56 | `served` | `drop(raw)`; `c = raw`; the sending side of `c` is closed; `c.rest()`; `get(b"{}")` | `c.rest()` is empty. The last answer is 200 with `{}`, and `started` is 1: a connection without a byte is nothing | M4 |
| 57 | `served` | `a = http_request(sb.socket(), "GET", "/v1/daemon_status", &[], body)` and `b = http_request(sb.socket(), "POST", "/v1/nope", &[], body)`, each with a body of `MAX_REQUEST_BYTES + 1` spaces | `a` is `route_err("GET", "/v1/daemon_status")` with 405, and `b` is `route_err("POST", "/v1/nope")` with 404: the route decides before the body does, and both answers came although the body was beyond the limit, because it was read first. `started` is 0 | Q1, Q3 |

## Unit tests (U)

In `crates/pero-api/src/`, unless the case names the crate `pero`. They may use private seams; the acceptance tests cannot.

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 60 | A backend of the test with nineteen `Handle` implementations; each records its `C::NAME` and returns `Err(ApiError::new(Conflict, "<C::NAME> was called"))`. `Commands::new` of it | For every `info` of `COMMANDS`: `dispatch(info, &caller, body)` with a body that is a valid request of that command | For every one: the status 409, the message `<info.name> was called`, and the record holds that one name and no other. The loop runs `COMMANDS.len()` times, so a command that is added to the table without an arm fails this test | C1, C2 |
| 61 | `Commands::new` of the backend of case 60; a `CommandInfo` of a request type of the test with the name `nope` | `dispatch(&info, &caller, b"{}")` | `err(Internal, "the server has no handler for the command nope")`; the backend recorded nothing | C3 |
| 62 | None | The constants of 5.1; `Limits::default()`; `SocketAccess::Owner.mode()` and `Everyone.mode()`; `Commands::new(b).backend()` | 64, 16 384, 30 s, 30 s, 10 s and 1 s; a `Limits` of the four constants; `0o600` and `0o666`; the backend that was given | 5.1, F2 |
| 63 | A server whose listener holds, through a private seam, a user id that is not the one of the test, with `SocketAccess::Owner` | A whole request on a connection of the test | The connection is closed without an answer, and `dispatch` is not called. With the user id of the test, and with `SocketAccess::Everyone` and any kept user id, the request is answered. The rule itself, as a function of the access, the kept user id and the user id of the peer: with `Owner`, the kept user id and 0 are admitted and every other is not | I4, F3 |
| 64 | A connection whose credentials cannot be read, through a private seam | A request that `route` accepts, and one that it refuses | `err(Unauthenticated, "cannot read the user id of the peer of the connection")` for the first, with `dispatch` not called; the error of `route` for the second | I2, Q1 |
| 65 | A server over a source of connections of the test (a private seam) that fails twice and then gives connections; a `ManualClock` | Run the server; then `clock.advance(ACCEPT_PAUSE)`; and, in a second run, end an open connection instead | `serve` does not return. After the first failure the clock has one pending sleep, with the deadline of the failure plus one second, and the source is not asked again before the clock is moved or a connection is no longer open. A request that comes after the failures is answered | X1, X2 |
| 66 | A server over the source of case 65 with `max_connections` 2, and a second run with 0 | Two connections whose dispatch waits; a third | The source is not asked for a third connection while two are open, and is asked when one is no longer open. With 0 the limit is 1. The warning of N6 is logged once when the limit is reached, and again only after the number of open connections has been at most half the limit | N6, 5.1 |
| 67 | Temporary folders; the test does not run as the user id 0, or the case is skipped with a message | `Listener::bind` on: a socket file that nobody listens on, in a folder that may not be written; a socket file of a listener of the test whose mode is `0o000`; a path in a folder that does not exist; a path of 200 bytes | `BindError::Stale`, with the file still there; `BindError::Probe`, with the file still there; `BindError::Bind` twice, with nothing created | F1, F4 |
| 68 | A temporary folder | `Listener::bind(path, SocketAccess::Everyone).await`; `socket()`; `access()`; drop it | The path and the access as given. After the drop the socket file is still there | F6, F7 |
| 69 | A bound `Listener`; a connection of the test that was made before `serve` is called; a `shutdown` that is complete | `serve(…).await` | It returns. `dispatch` was not called, the connection of the test gets no answer, the socket file is gone, and the clock has no pending sleep | Z1, Z6 |
| 70 | None | `workflow_schema_response()` | A value whose `schema` equals `pero_contracts::workflow::workflow_schema()` | C5 |
| 71 | The unit cases 50 to 54 and 56 of 020 (`a_request_that_route_refuses_…`, `a_routed_request_is_dispatched_once_…`, `a_body_beyond_the_limit_…`, `answer_reads_the_request_…`, `serve_returns_and_removes_the_socket_file_…`, `bytes_that_are_not_http_…`) | Adapted to the new signatures of `bind` and `serve` | They pass with their expectations unchanged | Q1, Q3, Q4, M5 |
| 72 | A server with `Limits { drain_timeout: Duration::ZERO, ..Limits::default() }` and a dispatch that waits | A request; when it is dispatched, complete `shutdown` | `serve` returns without the clock being moved, and the call of `dispatch` is dropped | Z3, Z4, 5.1 |
| 73 | The unit cases 55 and 83 of 020, which sent two requests on one connection | Replaced by one case: two requests written on one connection | The first is answered, the connection ends, and `dispatch` was called once | N1, Q7 |
| 74 | Crate `pero`. The skeleton backend | For each of the seventeen commands other than `run_start` and `workflow_schema`: `Commands::new(backend).dispatch(info, &caller, body)` with a body that is a valid request of the command, and with the body `[]` | With the valid body: `err(Unavailable, "the skeleton does not serve the command <name>")`, and nothing is created in the data root. With `[]`: the `bad_request` of case 20. This replaces unit case 72 of 020 | K2 |
| 75 | Crate `pero`. The skeleton backend; a caller whose user id has no user | `handle` of `WorkflowSchemaRequest {}`; and of a caller that has a user | `unauthenticated` with `no user has the user id <uid>`; and `workflow_schema_response()` | K2 |
| 76 | Crate `pero`. The unit cases 71 and 82 of 020 and `a_shutdown_that_is_complete_already_ends_the_start_cleanly` | Not changed | They pass: a regular file at the socket path still ends the start with a chain that starts with `cannot listen on the socket <socket>: `, and the order of the start is the one of 020 | K3, F1 step 2 |
| 77 | A server with a recording dispatch | A request with the method `HEAD` to a command path, read from the connection byte by byte | A head with the status 405, `allow: POST`, `content-type: application/json` and a `content-length`, and no body after it | Q1, Q2, R1 |
| 78 | A bound `Listener` whose socket file the test replaces by another file before `serve` returns; and one whose folder may not be written when `serve` returns (skipped for the user id 0) | Complete `shutdown` | `serve` returns in both; the other file is left, and the socket file that could not be removed is still there | Z5 |

## The end-to-end tests, commands and reading (I, C, R)

| # | Kind | What | Expected | Statements |
| --- | --- | --- | --- | --- |
| 90 | I | `cargo test -p pero-acceptance --test skeleton`, with the files of that target and the harness files of 020 unchanged: `git diff --exit-code main -- tests/acceptance/tests/skeleton tests/acceptance/src/child.rs tests/acceptance/src/clock.rs tests/acceptance/src/daemon.rs tests/acceptance/src/exe.rs tests/acceptance/src/http.rs tests/acceptance/src/sandbox.rs tests/acceptance/src/state.rs tests/acceptance/src/wait.rs` | Every test passes, and the diff is empty. Cases 11, 20 to 28, 30 and 42 of 020 are the ones that this task could break | K1 to K4 |
| 91 | C | `scripts/check.sh` | Green | All |
| 92 | C | `cargo test -p pero-acceptance --test api_server`, three times in a row; after each run `pgrep -fl "pero daemon"` | Every test passes every time. After each run `pgrep` shows no `pero daemon` of a sandbox of this worktree. A leftover is reported and not signalled | All A cases; 020, H9 |
| 93 | C | `git diff main -- Cargo.lock` | The only change is one added line, `"pero-api",` in the list of `pero-acceptance`: no package is added to the lock file | Section 8 |
| 94 | R | The diff of `crates/pero-api/src/server*`, of the three files of `crates/pero/src/` and of the manifests | No `unsafe`; no call of `tokio::time`, no `std::thread`, no `spawn_blocking`, no `user_by_uid` in the server; `hyper` is built without a timer and with `auto_date_header(false)`; the manifest of `pero-api` turns on none of the Tokio features `time`, `rt-multi-thread` and `full`; the records of section 5.3 are logged where the statements say, and none holds a byte of a request or of an answer; `Commands` calls nothing but `answer`; `client.rs` and `cli.rs` are untouched; of the crate `pero` only `daemon.rs`, `backend.rs` and `tests.rs` changed | L1 to L3, I3, I5, C4, R1, 5.3, 5.4, F5 |

## Coverage

| Statements | Cases |
| --- | --- |
| F1 | 2 to 11, 67, 76 |
| F2 | 1, 2, 54, 62 |
| F3 | 63 |
| F4 | 67 |
| F5 | 94: a known limit, which no test can show |
| F6, F7 | 68 |
| I1 | 50 |
| I2 | 64 |
| I3, I5 | 94 |
| I4 | 63 |
| Q1 | 25, 41, 50, 57, 64, 71, 77 |
| Q2 | 25, 26, 77 |
| Q3 | 27, 50, 57, 71 |
| Q4 | 50, 71; 020, case 24 |
| Q5 | 31 |
| Q6 | 32 |
| Q7 | 24, 73 |
| M1 | 30, 31 |
| M2 | 28 |
| M3 | 29 |
| M4 | 4, 56 |
| M5 | 30, 71; 020, case 42 |
| R1 | 23, 37, 77; 020, cases 20 and 21 |
| R2 | 23, 24 |
| R3 | 48 |
| R4 | 52 |
| C1, C2 | 20, 22, 60 |
| C3 | 61 |
| C4 | 94 |
| C5 | 21, 70 |
| N1 | 24, 73 |
| N2, N4 | 45 |
| N3 | 40, 44 |
| N5 | 49 |
| N6 | 35, 36, 53, 66 |
| T1 | 33, 34, 36, 46, 53 |
| T2 | 33, 46, 47 |
| T3 | 42, 47 |
| T4 | 51 |
| T5 | 46, 47 |
| X1, X2 | 65 |
| Z1 | 69 |
| Z2 | 40, 41 |
| Z3 | 12, 40, 42, 43, 72 |
| Z4 | 12, 42, 43, 72 |
| Z5 | 2, 12, 40, 55, 78 |
| Z6 | 43, 69 |
| L1 | 47, 94 |
| L2, L3 | 94 |
| K1 | 1, 20, 90 |
| K2 | 20, 21, 74, 75 |
| K3 | 76, 90 |
| K4 | 2, 12; 020, case 11 |
| HS1 to HS6 | Every case from 40 to 57 uses them; 94 reads the helper |
