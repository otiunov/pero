# 175-mcp-wire: test cases

Design iteration 1. The statements (MW, MH, MU, MC, ME, MO, MD, CV, WK) are those of section 6 of `spec.md`.

## Kinds

| Kind | What | Who writes it | Where |
| --- | --- | --- | --- |
| A | Acceptance test: a real `pero` process, started through the harness | Acceptance test author | `tests/acceptance/tests/mcp_wire/` |
| H | Unit test of the harness addition; starts `/bin/sh` and `/bin/cat`, never `pero` | Acceptance test author | `tests/acceptance/src/conversation.rs` |
| U | Unit test of the binary | Developer | `crates/pero/src/tests.rs` |
| R | Reading of the code | Code reviewer | |
| C | A command that is run, and what it must show | As the case says | |

The cases 1 to 27 are frozen after step 2a. The cases 28 to 33 are left to unit tests of the developer.

## Rules for every A case

1. Every process is started through the harness, with a command that `Sandbox::command` built: `sb.pero(args)`, `sb.run(command)`, `run_closed_stdout(command)`, `Conversation::start(command)`, `Conversation::start_unread(command)`, `sb.start_daemon()`. A case may give that command one more variable with `Command::env`. It builds no command of its own (WK5).
2. No case sleeps, reads a clock or depends on how long something takes. A case waits only inside the functions of the harness and through `wait_for`; the one other wait is that of a thread of a case on a channel whose other end the test holds, which ends when the test lets go or ends. Every `pero` process carries `PERO_TEST_CLOCK` from `Sandbox::command`.
3. A thread of a case that stands in for the daemon polls its listener through `wait_for`, sets the connection to blocking, and reads one whole request, the head up to the empty line and then as many bytes as its `content-length` names, before it does anything else (166, AD10).
4. A message is compared as a JSON value, never as bytes: the order of the members of an object is free (153, section 5.2). A cause that the system words, such as `Broken pipe (os error 32)`, is never compared: a case compares the start of a text. A text that only the stub engine or the skeleton gives is never a literal: the case asks the server itself with `direct`.
5. A case that starts a conversation ends it with `end()` and makes the check `ONLY`, unless it says otherwise. A case with a server of its own stops it at its end, so a server thread that ended with a panic fails the case.
6. No case uses the network. Every socket is a Unix socket below the temporary folder of a sandbox.

## Conventions

The helpers are in `tests/acceptance/tests/mcp_wire/support.rs`. The files of the target `mcp` are frozen and are not included: what is taken from them is written anew here.

With the meaning that `tasks/153-mcp/test-cases.md` gives them: `req`, `mreq`, `note`, `call`, `mcall`, `res`, `err`, `err0`, `M(x)`, `GOOD(body)`, `BAD(body)`, `FAIL(text)`, `ACK(id)`, `TOOLS`, `I`, `VERS`, `INFO`, `ONE`, `HELLO`, `BASE`, `Canned`, `nobody()`, `canned(c)`, `stub(seed)`, `direct(name, J)`, “Requests”, `P` and `S`. `E_PARSE` and `E_METHOD` are rows of section 5.2 of the specification of 153. `B(code)` is the body of `encode_error(&ApiError::new(code, "the request was refused"))`. `on` is what `nobody()`, `canned(c)` or `stub(seed)` returned, and `on.sb` is its sandbox.

New here:

- `LINE` and `USAGE` are the texts of section 5.1 of the specification.
- `INIT(id)` is `req(id, "initialize", {"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"case","version":"0"}})`. `INITIALIZED` is `{"protocolVersion":"2025-11-25","capabilities":{"tools":{}},"serverInfo":INFO,"instructions":I}`.
- `LISTED` is `{"tools":TOOLS}`. `LISTED_M` is `M({"tools":TOOLS,"ttlMs":300000,"cacheScope":"public"})`. `DISCOVERED` is `M({"supportedVersions":VERS,"capabilities":{"tools":{}},"instructions":I,"ttlMs":300000,"cacheScope":"public"})`.
- `GHOST` is `{"space":"team","workflow":"ghost"}`.
- `mcp(on)` is `Conversation::start(on.sb.command(&["mcp"]))`.
- `say(J)` is `send` with the text of the value `J` as `serde_json` writes it, which is one line.
- `hear()` is `line()`. The line holds no carriage return and reads as one JSON object whose member `jsonrpc` is the string `2.0`. The value is returned, and the line is kept in the list `heard` of the case.
- `ONLY(out, n)`: `heard` has `n` lines, and `out.stdout` is exactly those lines in their order, each followed by one line feed, and nothing else.
- `QUIET(out)`: `out.stderr` is empty.
- `LINE1(out, start)`: `out.stderr` is one line: it ends with a line feed, holds no other, and starts with `start`.
- `NO_CLOCK(command)` is the command with the variable `PERO_TEST_CLOCK` set to a path below the data root of the sandbox at which nothing is.
- `CANNOT` is `S("cannot connect to the daemon on the socket P: ")`.
- `FAILS(m, id, start)`: the result of the message `m` has `isError` true, no `structuredContent` and one entry in `content`; its text `t` starts with `start`; and `m` is `res(id, FAIL(t))`.
- `RESULT(d)` is `GOOD(the body of d)` when the status of `d` is 200, and `BAD(the body of d)` otherwise.

## The help and the wrong usages (A)

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 1 | A sandbox | `sb.pero(&["--help"])` | Code 0; `QUIET`. The standard output has a line whose first word is `mcp` and whose rest, without the spaces around it, is `LINE`. Among the first words of its lines, `prune`, `mcp` and `help` stand in this order. It does not hold `wrapper` | MH1, MH3 |
| 2 | `canned(Canned::new())` | For each of `["mcp","--help"]`, `["mcp","-h"]` and `["help","mcp"]`: `sb.run(NO_CLOCK(sb.command(args)))`. Then `["mcp","--help"]` once more through `Conversation::start`, and `end()` with the input left open | Each: code 0; `QUIET`; the first line of the standard output is `LINE`; the output has the line `USAGE` and does not hold `wrapper`. The process with the open input ends with the code 0 and the same standard output. Requests: none | MH2, MH3, MH4 |
| 3 | `canned(Canned::new())` | For each of `["mcp","extra"]`, `["mcp","--json"]`, `["mcp","--socket","x"]`, `["mcp","-x"]`, `["mcp","help"]`, `["mcp","--version"]` and `["mcp","--","x"]`: `sb.run(NO_CLOCK(sb.command(args)))`. Then `["mcp","extra"]` through `Conversation::start`, and `end()` with the input left open | Each: code 2; an empty standard output; the first line of the standard error is `error: unexpected argument '<a>' found`, with `extra`, `--json`, `--socket`, `-x`, `help`, `--version` and `x` for `<a>`; the standard error has the line `USAGE`; none of its lines starts with `pero: `. The process with the open input ends with the code 2 and an empty standard output. Requests: none | MU1, MU2 |
| 4 | A sandbox | `sb.pero(&["--config","a.toml","mcp","--config","b.toml"])` | Code 2; an empty standard output; the first line of the standard error is `error: the argument '--config <FILE>' cannot be used multiple times`; it has the line `USAGE` | MC3 |

`--config` once with `mcp` (MC2) has no A case: 300 lifts that refusal, and unit case 29 holds it.

## The end of the input, and lines (A)

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 5 | `nobody()` | (a) `sb.pero(&["mcp"])`, whose standard input is `/dev/null`. (b) `run_closed_stdout(sb.command(&["mcp"]))` | (a) Code 0; an empty standard output; `QUIET`. (b) Code 0; `QUIET`: nothing was to be written, so the output that nobody reads was not met | ME1, ME2, MO1, MD1 |
| 6 | `nobody()`, `c = mcp(on)` | `say(INIT(1))`, `hear()`; `say(note("notifications/initialized"))`; `say(req(2, "tools/list"))`, `hear()`; `say(req("p", "ping"))`, `hear()`; `close_input()`; `out = end()` | The three answers, each heard while the input was still open: `res(1, INITIALIZED)`, `res(2, LISTED)`, `res("p", {})`. Code 0; `ONLY(out, 3)`; `QUIET`. Nothing is at the path of the socket at the end | MD1, ME1, MO1, MO2, MO5 |
| 7 | `nobody()`, `c = mcp(on)` | `send_bytes` with the text of `req(1, "ping")` and no line feed; `close_input()`; `hear()`; `out = end()` | `res(1, {})`. Code 0; `ONLY(out, 1)`, so the answer ends with its line feed though the request had none; `QUIET` | ME1, MO1 (153, FR1) |
| 8 | `nobody()`, `c = mcp(on)` | `send("")`; `send("this is no message")`, `hear()`; `send_bytes(b"\xff\xfe\n")`, `hear()`; `say(req(1, "no/such"))`, `hear()`; `say(req(2, "ping"))`, `hear()`; `close_input()`; `out = end()` | `err0(E_PARSE)`, `err0(E_PARSE)`, `err(1, E_METHOD)`, `res(2, {})`: a line that is no message does not end the process. Code 0; `ONLY(out, 4)`; `QUIET` | ME5, MO1 (153, FR2, FR4, ER4) |

## Conversations (A)

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 9 | `stub(BASE)`. First `d1 = direct("daemon_status", {})`, whose status the case asserts to be 200, and `d2 = direct("run_start", GHOST)`, whose status it asserts not to be 200. `c = mcp(on)` | `say(INIT(1))`, `hear()`; `say(note("notifications/initialized"))`; `say(req(2, "tools/list"))`, `hear()`; `say(call(3, "daemon_status", {}))`, `hear()`; `say(call(4, "run_start", GHOST))`, `hear()`; `say(call(5, "workflow_apply", {"space":"sandbox","yaml":HELLO}))`, `hear()`; `say(req(6, "ping"))`, `hear()`; `close_input()`; `out = end()` | `res(1, INITIALIZED)`; `res(2, LISTED)`; `res(3, GOOD(the body of d1))`; `res(4, BAD(the body of d2))`; the fifth is `res(5, GOOD(t))` for its own text `t`, and `t` reads as a `WorkflowApplyResponse` in which `accepted.accepted_by` is `Actor::User { name: "tester" }` and `accepted.through` is `AcceptedThrough::Apply`; `res(6, {})`. Code 0; `ONLY(out, 6)`; `QUIET` | MW3, MO1, MO5, MD6, ME1 |
| 10 | As case 9 | `say(mreq(1, "server/discover"))`, `hear()`; `say(mreq(2, "tools/list"))`, `hear()`; `say(mcall(3, "daemon_status", {}))`, `hear()`; `say(mcall(4, "run_start", GHOST))`, `hear()`; `say(mreq(5, "subscriptions/listen"))`, `hear()`; `close_input()`; `out = end()` | `res(1, DISCOVERED)`; `res(2, LISTED_M)`; `res(3, M(GOOD(the body of d1)))`; `res(4, M(BAD(the body of d2)))`; `ACK(5)`. Code 0; `ONLY(out, 5)`; `QUIET` | MW3, MO1, MO5, ME1 |
| 11 | `canned(Canned::new().answer("daemon_status", 200, ONE).error("run_start", ErrorCode::NotFound, "the request was refused"))`, `c = mcp(on)` | `say(INIT(1))`, `hear()`; `say(req(2, "tools/list"))`, `hear()`; `say(req(3, "ping"))`, `hear()`; `say(call(4, "daemon_status"))`, `hear()`; `say(call(5, "run_start", {"space":"team","workflow":"hello"}))`, `hear()`; `say(note("tools/call", {"name":"daemon_status"}))`; `say(req(6, "ping"))`, `hear()`; `close_input()`; `out = end()` | `res(1, INITIALIZED)`, `res(2, LISTED)`, `res(3, {})`, `res(4, GOOD(ONE))`, `res(5, BAD(B(not_found)))`, `res(6, {})`. Code 0; `ONLY(out, 6)`; `QUIET`. Requests: exactly `[("daemon_status", {}), ("run_start", {"space":"team","workflow":"hello"})]` | MD1, MD6, MO1 |
| 12 | `BIG` is the JSON text of an object with the one member `names`, a list of the 60 000 strings `NAME_000000` to `NAME_059999`, as `serde_json` writes it: more than 800 000 bytes. `LONG` is 300 000 letters `x`. `canned(Canned::new().answer("secret_names", 200, BIG))`, `c = mcp(on)` | `say(call(1, "secret_names", {"space":"team"}))`, `hear()`; `say(call(2, "secret_names", {"space":LONG}))`, `hear()`; `close_input()`; `out = end()` | `res(1, GOOD(BIG))`, in a line of more than 1 000 000 bytes; `res(2, GOOD(BIG))`. Code 0; `ONLY(out, 2)`; `QUIET`. Requests: `[("secret_names", {"space":"team"}), ("secret_names", {"space":LONG})]`, so the long request passed whole | MO3, MD6 |

## No answer, a signal, and an output that nobody reads (A)

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 13 | `nobody()`, `c = mcp(on)` | `say(call(1, "daemon_status"))`, `hear()`; `say(req(2, "ping"))`, `hear()`; the case serves a `Canned` with `daemon_status` → 200 `ONE` on the socket; `say(call(3, "daemon_status"))`, `hear()`; the case stops that server; `say(call(4, "daemon_status"))`, `hear()`; `say(mcall(5, "daemon_status", {}))`, `hear()`; `say(req(6, "ping"))`, `hear()`; `close_input()`; `out = end()` | `FAILS(m, 1, CANNOT)`; `res(2, {})`; `res(3, GOOD(ONE))`; `FAILS(m, 4, CANNOT)`; the fifth is `res(5, M(FAIL(t)))` for its own one text `t`, which starts with `CANNOT`; `res(6, {})`. Code 0; `ONLY(out, 6)`; `QUIET` | MD2, MD3, ME1, ME5 |
| 14 (a) | `nobody()`. The case binds a `UnixListener` at the socket. A thread of the case, by rule 3, takes one connection and reads one whole request, hands what it read to the test through a channel, and then keeps the connection open until the test lets it go through a second channel. `c = mcp(on)` | `say(req(1, "ping"))`, `hear()`; `say(call(2, "daemon_status"))`; the test waits through `wait_for` for what the thread read; `c.terminate()`; `out = c.end()`. Then the thread is let go and joined | `res(1, {})`. `out.code` is `None`: the signal ended the process, and no exit code of its own. `ONLY(out, 1)`: nothing was written for the call. `QUIET`. What the thread read starts with `POST /v1/daemon_status HTTP/1.1` and a carriage return and line feed. No second connection waits at the listener | ME6, MD5 |
| 14 (b) | `nobody()`, `c = mcp(on)` | `say(req(1, "ping"))`, `hear()`; `c.terminate()`; `out = c.end()`, with the input left open | `res(1, {})`. `out.code` is `None`; `ONLY(out, 1)`; `QUIET` | ME6 |
| 15 (a) | `nobody()`, `c = Conversation::start_unread(on.sb.command(&["mcp"]))` | `say(req(1, "ping"))`; `out = c.end()`, with the input left open | Code 1, and not the end by a signal; an empty standard output; `LINE1(out, "pero: cannot write the output: ")` | ME2, MO5 |
| 15 (b) | As 15 (a) | `say(note("notifications/initialized"))`; `close_input()`; `out = c.end()` | Code 0; `QUIET`: the bridge had nothing to write | ME1, ME2 |

A daemon that takes a request and closes without an answer (MD4) has no case here: case 62 of 153 holds it, and the wiring adds nothing to it.

## The clock, the log level, and a daemon process (A)

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 16 | `nobody()`, `c = Conversation::start(NO_CLOCK(on.sb.command(&["mcp"])))` | `out = c.end()`, with nothing sent and the input left open | Code 1; an empty standard output; `LINE1(out, "pero: cannot read the test clock file ")`. The process ended without its input: the clock comes before the bridge | ME4, MW3 |
| 17 | `canned(Canned::new().answer("daemon_status", 200, ONE))`. The command is `on.sb.command(&["mcp"])` with the variable `PERO_DAEMON_LOG_LEVEL` set to `trace`; `c = Conversation::start` of it | `say(INIT(1))`, `hear()`; `say(req(2, "tools/list"))`, `hear()`; `say(call(3, "daemon_status"))`, `hear()`; `say(mcall(4, "daemon_status", {}))`, `hear()`; `close_input()`; `out = end()` | `res(1, INITIALIZED)`, `res(2, LISTED)`, `res(3, GOOD(ONE))`, `res(4, M(GOOD(ONE)))`. Code 0; `ONLY(out, 4)`. The standard error is not looked at | MO6, MO1, MO4 |
| 18 | `nobody()`, `daemon = on.sb.start_daemon()`. `d1 = direct("daemon_status", {})` and `d2 = direct("run_start", GHOST)`. The case asserts that neither is an error with the code `unknown_command` or `bad_request`. `c = mcp(on)` | `say(call(1, "daemon_status", {}))`, `hear()`; `say(call(2, "run_start", GHOST))`, `hear()`; `close_input()`; `out = end()`. Then `daemon.terminate()` | `res(1, RESULT(d1))` and `res(2, RESULT(d2))`. Code 0; `ONLY(out, 2)`; `QUIET`. The daemon ends with the code 0, and no line of its standard error starts with `pero: ` | MD7 |

Case 17 shows today what case 11 shows: the binary does not read the variable before 300 (specification, D12 and A1). It is frozen so that it holds on the day the variable is read.

Case 18 names two requests that any daemon answers the same twice: a read, and a start of a workflow that is not there (166, AD10). Against the skeleton both are errors, and against the daemon of 300 the first is a success; `RESULT` follows the daemon.

ME3, an input that cannot be read, has no A case: the harness gives a process no standard input whose read fails. Unit case 32 holds its line.

## The harness addition (H)

In `tests/acceptance/src/conversation.rs`, as unit tests of that file. `cat` is `Command::new("/bin/cat")`, and `sh(script)` is `/bin/sh -c <script>` with a script that uses only what the shell has built in. “The recording sender” pushes the pair it is given to a list and sends nothing, as in the unit tests of `daemon.rs`; a conversation gets it through the private constructor.

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 19 | `c = Conversation::start(cat)`. `L` is 300 000 letters | `send("one")`, `line()`; `send_bytes(b"two\nthr")`, `line()`; `send_bytes(b"ee\n")`, `line()`; `send(L)`, `line()`; `send_bytes(b"tail")`; `close_input()` twice; `out = end()` | The lines `one`, `two`, `three` and `L`. Code 0; `out.stdout` is `one\ntwo\nthree\n`, `L`, a line feed and `tail`: everything from the first byte, the lines that were returned among them; an empty standard error | CV1 to CV5, CV7 |
| 20 | `sh("read line; printf %s \"$MARK$1$line\"; echo e >&2; exit 3")` with the arguments `sh` and `a` behind the script and the variable `MARK` set to `m`; `c = Conversation::start` of it | `send("z")`; `out = end()` | Code 3; the standard output `maz`; the standard error `e` and a line feed: the variable and the argument of the command are as the test gave them | CV7, CV10 |
| 21 | (a) `Conversation::start_unread(sh("read line; echo x; echo after >&2"))`. (b) `Conversation::start_unread(sh("read line; echo \"$line\" >&2; exit 4"))`. (c) `Conversation::start_unread(cat)` | (a) and (b): `send("go")`; `out = end()`. (c): `line()` | (a) `out.code` is `None`, and both outputs are empty: the write met no reader, and the signal of the broken pipe ended the shell before its next command. (b) Code 4; the standard error `go` and a line feed; an empty standard output. (c) A panic | CV8 |
| 22 | A conversation of `cat` with the recording sender | `send("a")`, `line()`; `terminate()`; `send("b")`, `line()`; `close_input()`; `out = end()` | Behind `terminate` the list is exactly `[(SignalTarget::Process(pid), Signal::Terminate)]` for the process id of the child. Nothing was sent, so the process answers `b`. Code 0. Behind `end` the list still has that one entry | CV6 |
| 23 | `c = Conversation::start(cat)` | `send("a")`, `line()`; `terminate()`; `out = end()`, with the input left open | `out.code` is `None`; `out.stdout` is `a` and a line feed | CV6, CV7 |
| 24 | A command on the name `pero` with the argument `prune`, a cleared environment and a `PATH` that names a new empty temporary folder | `Conversation::start` of it; `Conversation::start_unread` of a second such command; then `Conversation::start(cat)`, `send("a")`, `line()`, `close_input()`, `end()` | Both panic with a text that starts with `the harness starts pero prune only through PruneSandbox: `, and nothing was started. The conversation behind them works: the line `a` and the code 0, so a panic during a start holds up no later start | CV1, CV11 |
| 25 | `c = Conversation::start(sh("printf 'a\\nb'"))`, a script that writes `a`, a line feed and `b` | `line()` twice | The first is `a`. The second is a panic whose text holds `"b"`, the bytes behind the last line | CV5 |
| 26 | A conversation of `cat` with the recording sender; `send("a")`, `line()`; the test reads the start of the process with `pero_platform::process_start` | The conversation is dropped | The list of the sender is empty. The process is gone: `process_start` no longer gives that start for its id | CV9 |
| 27 | `c = Conversation::start(cat)` | `close_input()`; `send("x")`; `out = end()` | The `send` is a panic. Code 0 and an empty standard output | CV3, CV4 |

## Unit tests of the binary (U)

In `crates/pero/src/tests.rs`, with the helpers that the file has (`parsed`, `answer`, `wrong_usage`, `help_text`, `has_line`). WK4 holds for each.

| # | Action | Expected | Statements |
| --- | --- | --- | --- |
| 28 | `parse` of `["pero","mcp"]` | `Ok`, with `config` `None` and the command `Commands::Mcp(_)` | MW1 |
| 29 | `reads_config(&Commands::Mcp(McpArgs {}))`. `parse` of `["pero","--config","/etc/pero.toml","mcp"]`, of `["pero","mcp","--config","/etc/pero.toml"]`, of `["pero","mcp","--config=/etc/pero.toml"]`, and of `["pero","--config","a","mcp","--config","b"]` | `false`. The first three are a wrong usage with the exit code 2, for standard error, whose first line is `error: the argument '--config <FILE>' cannot be used with the command 'mcp': the command reads no configuration file` and which has the line `USAGE`. The fourth has the first line `error: the argument '--config <FILE>' cannot be used multiple times` and the line `USAGE` | MC1, MC2, MC3 |
| 30 | `parse` of `["pero","mcp",a]` for `a` in `extra`, `--json`, `-x`, `help`, `--version`; of `["pero","mcp","--socket","x"]`; of `["pero","mcp","--","x"]` | Each is a wrong usage with the exit code 2, for standard error, whose first line is `error: unexpected argument '<a>' found` and which has the line `USAGE`. Its text is the text that `Cli::try_parse_from` gives for the same arguments | MU1, MU3 |
| 31 | The answers of `parse` to `["pero","--help"]`, `["pero","mcp","--help"]`, `["pero","mcp","-h"]` and `["pero","help","mcp"]` | Each has the exit code 0 and is for standard output, and none holds `wrapper`. The first has a line whose first word is `mcp` and whose rest, without the spaces around it, is `LINE`. The first line of the other three is `LINE`, and each has the line `USAGE` | MH1, MH2, MH3 |
| 32 | `error_line` of `CommandError::from(McpError::Input(std::io::Error::other("the pipe broke")))`, of `CommandError::from(McpError::Output(std::io::Error::other("nobody reads")))`, and of `CommandError::from(McpError::Output(std::io::Error::other("a\nb")))` | `pero: cannot read the input: the pipe broke` and a line feed; `pero: cannot write the output: nobody reads` and a line feed; `pero: cannot write the output: a\nb` and a line feed, where `\n` is the two characters and the line has one line feed, its last character | ME2, ME3, specification 5.2 |
| 33 | The list of unit case 37 of 166 | It has the line `mcp` behind `prune` and directly in front of `wrapper`, each name on a line of its own: on main as it is, `daemon`, `status`, `reload`, `secrets`, `vars`, `run`, `prune`, `mcp`, `wrapper`. The names of `Cli::command()` in their order are that list, and only `wrapper` is hidden | MW2 |

## Reading (R)

| # | What is read | Expected | Statements |
| --- | --- | --- | --- |
| 34 | The enum `Commands` and the module documentation of `main.rs` | The variant, its place and its doc comment are those of section 5.1. The documentation names `mcp` and says that its standard output belongs to the protocol | MW2, WK3 |
| 35 | The arms of `command` and of `reads_config` | The arm of `Mcp` is the four statements of section 5.3 and nothing else: no buffer, no task, no signal handler, no clock. `settings::client(` stands once in `main.rs`. `reads_config` names every variant, has no wildcard arm and answers `false` for `Mcp`. `tokio::signal` is named in `daemon.rs` alone | MW3, MW4, MC1, ME6 |
| 36 | Every use of a standard stream in `crates/pero/src`, and the lints of the workspace | The logger is built on `std::io::stderr()` in one place. `std::io::stdout()` is named only in the arms of `command` and in `prune.rs`. The text `"pero: ` stands once in `main.rs`. `println!`, `eprintln!` and `dbg!` are denied by lint in the crate | MO1, MO4, WK6 |
| 37 | The list of changed files, every `Cargo.toml`, `Cargo.lock` | The developer changed only the files of WK1. Nothing below `crates/pero-api/` changed. No dependency changed. `crates/pero/src/prune.rs` is untouched; no `.rs` file below `crates/pero` holds `use pero_ops` or `CARGO_BIN_EXE`; the crate has no library target | WK1, WK2 |
| 38 | `git grep -n -E 'pero_exe\|get_program\|get_envs\|current_exe\|Command::new' -- tests/acceptance/tests/mcp_wire`, and every `Command::new` of `conversation.rs` | The search finds nothing. `conversation.rs` builds commands only in its unit tests, on `/bin/sh`, on `/bin/cat` and, for case 24, on the name `pero`, which is never started | WK5 |
| 39 | The unit tests that the task adds to `crates/pero/src/tests.rs` | None reads `std::env`, starts a process, binds or connects a socket, or calls `command` with `Commands::Mcp` | WK4 |
| 40 | `tests/acceptance/src/conversation.rs` | Every wait is a `wait_for`. The write of `send_bytes` is made by a thread, so the watchdog can end the wait for it. The drop ends and collects a held child and joins nothing, so a panic of the watchdog leaves no process behind. The file does not name `send_signal`, `sleep` or `Child::kill`; it ends a child through `HeldChild` alone. The pipes are made and the child is started under the one lock, which a panic does not close for later starts. The module comment says how the rules of `lib.rs` are kept. `git diff main -- tests/acceptance/src/lib.rs` shows the two added lines and nothing else | CV3, CV9, CV10, CV11, CV12 |

## Commands (C)

| # | Who | Command | Expected | Statements |
| --- | --- | --- | --- | --- |
| 41 | Acceptance test author, developer, integration tester | `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first; then the targets `skeleton`, `api_server`, `cli`, `cli_wire`, `mcp`, `ops_wire_prune` and `ops_system_space`; then `git diff --exit-code main -- tests/acceptance/tests/skeleton tests/acceptance/tests/api_server tests/acceptance/tests/cli tests/acceptance/tests/cli_wire tests/acceptance/tests/mcp tests/acceptance/tests/ops_wire_prune tests/acceptance/tests/ops_system_space` | Case 67 passes. The seven targets pass with the product change: 42, 48, 54, 27, 93, 47 and 41 tests on main `18b3f04`. The diff is empty | WK2, CV12 |
| 42 | Acceptance test author | The whole acceptance crate before the change of the harness and after it, compared by the names of the tests | Every test that was there has the same result. The new names are those of the target `mcp_wire` and the nine of `conversation.rs`. The cases 19 to 27 pass at once, because they need nothing of the product. The author runs the target before development and lists in `notes.md` which of the cases 1 to 18 fail there and why: on main `mcp` is no command, so every `pero mcp` ends with the code 2 | CV12 |
| 43 | Developer, code reviewer, integration tester | `scripts/check.sh`, after case 67 alone | Green | WK1 |
| 44 | Code reviewer, in a scratch copy | The arm writes a line of its own to standard output before it calls `mcp` | Case 5 (a) and the cases 6 to 13 fail | MO1 |
| 45 | Code reviewer, in a scratch copy | The arm drops the error of `mcp` and returns `Ok` | Case 15 (a) fails; unit case 32 passes | ME2 |
| 46 | Code reviewer, in a scratch copy | `reads_config` answers `true` for `Mcp` | Unit case 29 fails, and no A case fails: only the unit case holds the refusal, as D3 says | MC1, MC2 |
| 47 | Code reviewer, in a scratch copy | The variant `Mcp` stands in front of `Prune` | Unit case 33 and case 1 fail | MW2, MH1 |
| 48 | Code reviewer, in a scratch copy | The arm installs a handler for the termination signal | Case 14 fails, by an exit code or by the watchdog | ME6 |
| 49 | Code reviewer, in a scratch copy | `start_unread` keeps the reading end of the output open | Case 21 (a) fails, and case 15 (a) fails by the watchdog | CV8 |
