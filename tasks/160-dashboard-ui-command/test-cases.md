# 160-dashboard-ui-command: test cases

Design iteration 2. The statement numbers refer to `spec.md`, section 6; “5.1” to “5.7” are sections of it, HU1 to HU10 are the statements of its section 5.5, and SC1 to SC3 those of its section 9. `notes.md`, “Design 2”, lists the cases that changed against iteration 1.

Kinds:

- **A**: acceptance test, written in `tests/acceptance/tests/dashboard_ui/` from the specification, before development, and frozen. The folder is one new test target, `dashboard_ui`, with a `main.rs` that lists its modules; Cargo finds it by its folder. Every case runs `pero_dashboard::ui` in the test process, through `ServedUi` (5.5). No case starts `pero`.
- **U**: unit test next to the code, written by the developer, in `crates/pero-dashboard/src/`.
- **C**: a command that changes no tracked file. The code reviewer runs it, unless the case names the developer or the developer who publishes the task.
- **R**: read by the code reviewer in the local diff between main and the task branch.
- **I**: what the integration tester runs in the task worktree.

Counts: 49 A, 11 U, 8 C, 8 R, 2 I.

The acceptance target is `dashboard_ui`: `cargo test -p pero-acceptance --test dashboard_ui`.

## Safety and waiting

- No test starts a process and no test sends a signal.
- No test uses the network beyond the loopback address. A test opens TCP connections only to `127.0.0.1`, given as an address so that no name is looked up, and only to a port that the system gave to a listener of the same test. No case uses a fixed port: every `ui` is started with the port 0, except in cases 2 and 3, which name a port that the system has just given to a listener of the test.
- No case depends on winning a port. Case 3 holds its port for as long as it runs. Case 2 is the one case that needs a port that is both named and free: it lets go of a port that the system gave it, and another program may take that port before `ui` binds it. A try that lost the port is seen as such, by the error of C2, and is repeated with a new port; no try passes without a `ui` that serves on the port it was given, and the case fails only when twenty tries in a row lost their port. Every other case, unit case 60 included, uses the port 0.
- The stand-in for the daemon is a Unix socket in the temporary folder of a `Sandbox`.
- No test sleeps and none measures time. Time is a `ManualClock` of the test. A test waits only through `wait_for`, or through a blocking read or write of a connection that has the timeouts of `WATCHDOG`.
- An assertion that something has *not* happened is made only at a moment at which the specification says it cannot happen any more, never after a wait that is meant to give it time.
- A case that cannot run on a system fails there. No case is skipped, and none ends early as passed. No case is expected to fail in a checkout in which the workspace builds: cases 19, 20 and 47 assert the state of the pages that they find, built or not, and each state has statements of its own. That the pages are built in the check is demanded by the line of `scripts/check.sh` (case 86).
- No test sends a request body of more than `MAX_REQUEST_BYTES + 1` bytes. The largest answer is 16 777 216 bytes, in case 41.
- Nothing of this task has run on Linux. The expectations that rest on the system are named in case 87, which the first run of the check on Linux proves.

## Conventions

- `sb` is `Sandbox::new()`. Only its socket path and its temporary folder are used. `SOCK` is the text of `sb.socket()`.
- `clock` is `ManualClock::new(t0())`. `T(n)` is `t0()` plus `n` seconds.
- `E(n)` is the entropy of 32 bytes whose byte `i` is `(n + 37 * i) mod 256`. In case `n`, `K` is `Keys::from_entropy(E(n)).link()` and `S` is `Keys::from_entropy(E(n)).session()`, so no two cases share a key.
- `ui` is `ServedUi::start(sb.socket(), 0, E(n), clock.clone(), UiLimits::default())`, unless the case gives another port or other limits. `p` is `ui.port()`, and `H` is the text `127.0.0.1:<p>`.
- `req(method, target, extra, body)` is `tcp_request(p, method, target, headers, body)` with the headers `("Host", H)` followed by `extra`. `get(target)` is `req("GET", target, &[], b"")`. `api(name, body)` is `req("POST", "/<S>/api/v1/<name>", &[], body)`.
- `plain(a, status, text)` means: `a.status` is `status`, the `content-type` of `a` is `text/plain; charset=utf-8`, and `a.body` is the bytes of `text` with its line feed. `refused(a, text)` is `plain(a, 403, text)`. The texts are those of 5.2.
- `fixed(a)` means: `a` has exactly one header of each of the four names of H1, with the value of H1; its `content-length` is the length of `a.body`, or for an answer to `HEAD` the length that the case names; its `connection` is `close`; and it has none of `set-cookie`, `date`, `etag`, `last-modified`, `server`, and no header whose name starts with `access-control-`.
- `err(code, message)` is `encode_error(&ApiError::new(code, message))`: a status and a body. “`a` is `err(…)`” means that `a.status` and `a.body` are that pair and the `content-type` of `a` is `application/json`. `route_err(method, target)` is `encode_error(&route(method, target).unwrap_err())`, used the same way.
- `daemon` is `Served::start(sb.socket(), SocketAccess::Owner, ManualClock::new(t0()), Limits::default(), …)` with the dispatch `Script`. Its clock is its own and is never moved, so `clock` counts the sleeps of `ui` alone. `me` is `Caller::Local { uid: pero_platform::current_uid() }`.
- `Script` is a `Dispatch` of the test that does not read a body as a request, as in the target `api_server`. It shares counters with the test thread. At the start of every call it records `(command.name, caller, body)` and adds one to `started`; `in_flight` is the number of calls that have started and neither returned nor been dropped; `finished` counts the calls that returned. What a call returns depends on the body:
  - `wait`: it waits until the test calls `script.open()`, then returns `(200, b"{}")`.
  - `big`: `(200, body)` with a body of 4 194 304 bytes `x`.
  - `big16`: `(200, body)` with a body of 16 777 216 bytes `x`.
  - `status <n>`: `(n, b"xyz")`.
  - Anything else: `(200, b"{}")`.
- `upstream` is a `std::os::unix::net::UnixListener` of the test, bound at `sb.socket()` and set to non-blocking, in place of `daemon`. `upstream.take()` waits with `wait_for` for one connection and gives it as a blocking stream with the timeouts of `WATCHDOG`. `c.read_request()` reads one request from it: the head up to the empty line and as many bytes of body as its `content-length` says; it returns the request line, the headers with their names in lower case, and the body. `c.closed()` makes one read that does not block: the end of the connection or an error that is not “would block” gives `Some(())`, “would block” gives `None`, and a byte fails the test. `upstream.idle()` means that one `accept` gives “would block”.
- `raw` is `tcp_connect(p)`.
  - `raw.send(bytes)` writes the bytes with one `write_all` and ignores an error of the write.
  - `raw.rest()` reads until the connection ends or a read fails with an error that is not the timeout, and returns the bytes read. A timeout fails the test.
  - “`raw.rest()` is one answer” means that the bytes are exactly one HTTP answer: a status line, headers, an empty line, and a body of as many bytes as `content-length` says, with nothing after it. The case names its status and its body.
  - “`raw.rest()` is empty” means that no byte came.
- A request written out as bytes uses `\r\n` line ends. `head(method, target, extra)` is `<method> <target> HTTP/1.1\r\nHost: <H>\r\n<extra>\r\n`, where `extra` is zero or more header lines, each with its `\r\n`. `wait_request` is `head("POST", "/<S>/api/v1/daemon_status", "Content-Length: 4\r\n")` followed by `wait`.
- `logs` is every record that the process has logged so far, as a level and a text. `main.rs` of the target installs one logger for the process, once, at the level `trace`, which keeps the records in memory. A case looks only for texts that hold a value of its own, such as the port of its `ui`; case 47 also looks for one text that no `ui` logs while the pages are built.
- “The port is gone” means: `TcpStream::connect((Ipv4Addr::LOCALHOST, p))` fails with “connection refused”; or it succeeds, because another program has bound the port since, and `GET /<S>/` on that connection is not answered with the status 200.
- `INDEX` is the entry of `page_files()` with the path `index.html`.

## Start and the link (A)

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 1 | `sb`; `ui`; nothing at `SOCK` | `o1 = ui.output()`; `a = get("/<S>/")`; `b = get("/")`; `c = get("/<K>")`; `o2 = ui.output()` | `o1` is exactly `http://127.0.0.1:<p>/<K>` and one line feed, where `<p>` is decimal digits without a leading zero and names a number from 1 to 65535; `ui.link()` is `o1` without the line feed. The statuses are 200, 403 and 303. `o2` equals `o1`: nothing else was written. `ui.ended()` is `None` | C1, C3, C5, K1, HU1, HU2, HU3 |
| 2 | `sb`. Up to 20 tries: a `TcpListener` of the test is bound to `127.0.0.1:0`, its port `q` is read and the listener is dropped; `u = ServedUi::start(sb.socket(), q, E(2), clock.clone(), UiLimits::default())`. A try whose `u.ended()` is `Some(Err(text))` with a `text` that starts with `cannot listen on 127.0.0.1:<q>: ` lost its port and goes on to the next; any other error fails the case, and so do twenty lost tries | `u.output()`; `get("/<S>/")` on the port `q` | The output is `http://127.0.0.1:<q>/<K>` and a line feed. The answer is 200 | C1, C3 |
| 3 | `sb`; `held` is a `std::net::TcpListener` bound to `127.0.0.1:0`, and `q` its port | `u = ServedUi::start(sb.socket(), q, E(3), clock.clone(), UiLimits::default())`; `o = u.output()`; `r = u.wait_end()` | `o` is empty. `r` is `Err(text)`, and `text` starts with `cannot listen on 127.0.0.1:<q>: `. `held`, set to non-blocking, gives “would block” on `accept` | C2, 5.1, HU5, HU6 |
| 4 | None | `k = Keys::from_entropy(e)` for `e` of the bytes `0x00` to `0x1f` in order; for `E(4)`; and for `E(4)` with its byte 0 changed | For the first: `k.link()` is `000102030405060708090a0b0c0d0e0f` and `k.session()` is `101112131415161718191a1b1c1d1e1f`. For every one: both keys have 32 characters, each of `0` to `9` and `a` to `f`, and `format!("{k:?}")` holds neither key. The second and the third differ in the link key and agree in the session key | K1, K2, 5.1 |
| 5 | None | The constants of 5.1 and `UiLimits::default()` | `ENTROPY_BYTES` is 32, `KEY_CHARS` 32, `MAX_CONNECTIONS` 32, `MAX_HEAD_BYTES` 16 384, `REQUEST_TIMEOUT` and `ANSWER_TIMEOUT` 30 seconds, `ACCEPT_PAUSE` 1 second, `MAX_PAGE_FILES` 256, `MAX_PAGES_BYTES` 2 097 152. The default limits are `MAX_CONNECTIONS`, `REQUEST_TIMEOUT` and `ANSWER_TIMEOUT` | 5.1 |

## Without a key (A)

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 6 | `sb`; `daemon`; `ui`. The case first asserts that `S` holds a letter | `get` of each of: `/`, `/favicon.ico`, `/index.html`, `/assets/x.js`, `/api/v1/daemon_status`, `/<S>`, `/<S>x/`, `/x/<S>/`, `/<S in upper case>/`, `/`, the percent-encoding of the first character of `S` (for `5` that is `%35`), the rest of `S` and `/`, `/<a text of 32 digits 0>/`, `/<K>/`, `/<K>?x=1`, `/<K>/index.html`, `/<K in upper case>`. Then `req("POST", "/v1/daemon_status", &[], b"{}")` and `req("POST", "/api/v1/daemon_status", &[], b"{}")`. Then `get("/<K>")` | Every answer but the last is `refused(a, KEY_TEXT)` and `fixed(a)`, and all of them are one and the same answer: the same status, the same headers with the same values in the same order, and the same body. The last is 303: none of the requests spent the link key. `started` is 0 | G4, G5, G6, K3, D5 |
| 7 | `sb`; `daemon`; `ui` | `a = req("POST", "/v1/daemon_status", &[], body)` and `b = req("POST", "/<S>x/api/v1/daemon_status", &[], body)`, each with a body of `MAX_REQUEST_BYTES + 1` spaces | Both are `refused(…, KEY_TEXT)`: the answer came although the body was beyond the limit, because it was read first. `started` is 0 | B1, G4 |

## The link works once (A)

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 8 | `sb`; `ui` | `z = get("/<S>/")`; `a = get("/<K>")`; `b = get("/<K>")`; `n = get("/")`; `c = get("/<S>/")` | `z` is 200: the session key is valid before the link is opened. `a` has the status 303, the `location` `/<S>/`, the `content-type` `text/plain; charset=utf-8` and an empty body, and `fixed(a)`. `b` is `refused(b, KEY_TEXT)`, and `b` and `n` are one and the same answer, in the status, the headers with their values and the body: the spent link is refused as an address without a key is. `c` is 200 with the bytes of `INDEX` | G5, G6, K4, 5.2 |
| 9 | `sb`; `ui` | (a) `req` of `/<K>` with each of the methods `POST`, `PUT`, `DELETE`, `OPTIONS` and `HEAD`. (b) `x = raw`; `x.send` of `head("GET", "/<K>", "Content-Length: 5\r\n")` followed by `ab`; `drop(x)`. (c) `get("/<K>")`. (d) `req("POST", "/<K>", &[], b"")` | (a) Each is 405 with `allow` `GET` and `fixed`; each but `HEAD` is `plain(…, 405, METHOD_TEXT)`, and the answer to `HEAD` has an empty body and the `content-length` of `METHOD_TEXT`. (c) is 303: neither another method nor a request that never became whole spent the key. (d) is `refused(…, KEY_TEXT)`: once the key is spent, the method no longer matters | G5, M2, H3 |
| 10 | `sb`; `ui` | Eight threads of the test, each `get("/<K>")`, started together and joined | Exactly one answer has the status 303, with the `location` `/<S>/`. The seven others are `refused(…, KEY_TEXT)` | G5 |
| 11 | `sb`; `ui` | (a) `tcp_request(p, "GET", "/<K>", &[("Host", "example.com")], b"")`. (b) `req("GET", "/<K>", &[("Origin", "http://example.com")], b"")`. (c) `tcp_request(p, "GET", "/<K>", &[("Host", "localhost:<p>")], b"")` | (a) is `refused(…, HOST_TEXT)`. (b) is `refused(…, ORIGIN_TEXT)`. (c) is 303, so neither refusal spent the key, and its `location` is exactly `/<S>/`: no scheme and no host | G1, G2, G3, G5 |

## `Host` and `Origin` (A)

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 12 | `sb`; `ui` | `tcp_request(p, "GET", "/<S>/", &[("Host", h)], b"")` for `h` of: `127.0.0.1:<p>`, `127.0.0.1`, `localhost:<p>`, `localhost`, `LOCALHOST:<p>`, `LocalHost`, `127.0.0.1:1`, `localhost:65535`, `127.0.0.1:99999` | Every answer is 200 with the bytes of `INDEX` | G2 |
| 13 | `sb`; `ui` | The same request for `h` of: `example.com`, `example.com:<p>`, `127.0.0.1.example.com`, `localhost.example.com:<p>`, `127.0.0.2:<p>`, `0.0.0.0:<p>`, `[::1]:<p>`, `[127.0.0.1]:<p>`, `localhost.`, `localhost.:<p>`, `127.0.0.1:`, `127.0.0.1:123456`, `127.0.0.1:80a`, `127.0.0.1:<p>:1`, `x@127.0.0.1:<p>`, `127.0.0.1 x`, and the empty value | Every answer is `refused(…, HOST_TEXT)` and `fixed` | G2 |
| 14 | `sb`; `ui` | Each on a `raw` of its own, followed by `raw.rest()`: (a) `GET /<S>/ HTTP/1.1\r\n\r\n`. (b) `GET /<S>/ HTTP/1.0\r\n\r\n`. (c) a request with two lines `Host: <H>`. (d) a request with `Host: <H>` and `Host: example.com`. (e) `GET http://<H>/<S>/ HTTP/1.1\r\nHost: <H>\r\n\r\n`. (f) `OPTIONS * HTTP/1.1\r\nHost: <H>\r\n\r\n`. (g) `CONNECT <H> HTTP/1.1\r\nHost: <H>\r\n\r\n` | (a), (c), (d), (e) and (f): `rest()` is one answer, 403 with `HOST_TEXT`. (b): the bytes start with `HTTP/1.0 403` or `HTTP/1.1 403` and end with `HOST_TEXT`. (g): the bytes start with `HTTP/1.1 403` | G1, G2 |
| 15 | `sb`; `daemon`; `ui` | `tcp_request(p, "POST", "/<S>/api/v1/daemon_status", headers, b"{}")` with: (a) `Host: <H>` and no `Origin`; (b) `Host: <H>`, `Origin: http://<H>`; (c) `Host: localhost:<p>`, `Origin: http://localhost:<p>`; (d) `Host: localhost:<p>`, `Origin: HTTP://LOCALHOST:<p>`; (e) `Host: 127.0.0.1`, `Origin: http://127.0.0.1`; (f) `Host: 127.0.0.1:9000`, `Origin: http://127.0.0.1:9000` | Every answer is 200 with `{}`. `started` is 6. (f) is a browser behind a forwarded port | G2, G3 |
| 16 | `sb`; `daemon`; `ui` | `req("POST", "/<S>/api/v1/daemon_status", &[("Origin", o)], b"{}")` for `o` of: `null`, `http://example.com`, `http://example.com:<p>`, `https://<H>`, `http://localhost:<p>`, `http://127.0.0.1:1`, `http://127.0.0.1`, `http://<H>/`, `http://<H>.example.com`, `<H>`, and the empty value. Then, on a `raw`, the same request with two lines `Origin: http://<H>`. Then `req("GET", "/<S>/", &[("Origin", "http://example.com")], b"")` | Every answer is `refused(…, ORIGIN_TEXT)` and `fixed`; the `raw` gives one answer, 403 with `ORIGIN_TEXT`. `started` is 0 | G3 |
| 17 | `sb`; `ui` | (a) `tcp_request(p, "GET", "/", &[("Host", "example.com"), ("Origin", "http://other.example")], b"")`. (b) `req("GET", "/", &[("Origin", "http://other.example")], b"")`. (c) `req("GET", "/", &[("Origin", "http://<H>")], b"")` | (a) `HOST_TEXT`, (b) `ORIGIN_TEXT`, (c) `KEY_TEXT`, each with 403: the first check that fails answers | G1 |
| 18 | `sb`; `daemon`; `ui` | (a) `req("OPTIONS", "/<S>/api/v1/daemon_status", &[("Origin", "http://example.com"), ("Access-Control-Request-Method", "POST"), ("Access-Control-Request-Headers", "content-type")], b"")`. (b) The same with `Origin: http://<H>` | (a) is `refused(…, ORIGIN_TEXT)`. (b) is `route_err("OPTIONS", "/v1/daemon_status")`, 405 with `allow` `POST`. Both are `fixed`, so neither has a header whose name starts with `access-control-`. `started` is 0 | H2, G3, F2 |

## Pages (A)

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 19 | None. `PAGES` is the folder `crates/pero-dashboard/pages`, found from the manifest folder of the acceptance crate. `built` says whether `PAGES/dist/index.html` is a regular file when the test runs, a symbolic link followed, as `Path::is_file` says | `pages_built()`; `page_files()`; the files below `PAGES` | `pages_built()` equals `built`. When `built`: the pairs of path and bytes of `page_files()` are exactly those of the regular files below `PAGES/dist` whose path has no part that starts with `.`, with `/` between the parts. When not `built`: `page_files()` is exactly one entry, with the path `index.html`, the content type `text/html; charset=utf-8` and the bytes of `PAGES/not-built.html`. In both states: the paths are strictly ascending by their bytes; one path is `index.html`; there are at most `MAX_PAGE_FILES` entries with at most `MAX_PAGES_BYTES` bytes together; every `content_type` is the one that the table of 5.4 gives for the path. The case asserts the state that it finds and is expected to fail in neither | E2, E3, E4, E5, E7, 5.4 |
| 20 | `sb`; `ui`. `V` is every value of an attribute `src="…"` or `href="…"` in the text of `INDEX`, other than a value that starts with `data:` or with `#` | For each `v` of `V`: `get("/<S>/" + v without its first two characters)`. Then `g = get("/<S>/")` | In both states of the pages: every `v` starts with `./`, and what follows is a path of `page_files()`; every answer is 200 with the bytes and the content type of that file; no `v` starts with `/` or holds `://`; `g` is 200 with the bytes of `INDEX`. When `pages_built()` is true: `V` has at least one value, and one ends with `.js`. When it is false: `V` is empty, and the text of `INDEX` holds the sentence of E8 | E9, E8, E5, P1, P4, P6 |
| 21 | `sb`; `ui` | For every `f` of `page_files()`: `a = get("/<S>/" + f.path)`. Then `b = get("/<S>/")` | Every `a` has the status 200, the body `f.bytes` and the `content-type` `f.content_type`, and `fixed(a)`. `b` has the body and the content type of `INDEX`. The case passes with the built pages and with the one page of E5 | P1, P4, P6, H1 |
| 22 | `sb`; `ui` | `get` of `/<S>/` followed by each of: `nope`, `index.htm`, `INDEX.HTML`, `index.html/`, `/`, `/index.html`, `./index.html`, `../<S>/index.html`, `%69ndex.html`, `index.html%00`, `?x=1`, `index.html?v=1`, `api`, `apix`, `runs/1`, `assets`, `assets/`. Then `req("POST", "/<S>/nope", &[], b"{}")` and `req("HEAD", "/<S>/nope", &[], b"")` | Every `get` and the `POST` are `plain(…, 404, PAGE_TEXT)` and `fixed`. The answer to `HEAD` is 404 with an empty body. If a path of the list is a path of `page_files()`, the case fails and names it | P1, P2, P3 |
| 23 | `sb`; `ui` | `req` with each of the methods `POST`, `PUT`, `DELETE`, `OPTIONS` and `HEAD`, for the targets `/<S>/` and `/<S>/index.html` | Each is 405 with `allow` `GET` and `fixed`; each but `HEAD` is `plain(…, 405, METHOD_TEXT)`, and the answer to `HEAD` has an empty body | P5, H3 |
| 24 | `sb`; `daemon`; `ui`. A second sandbox `sb2` with nothing at its socket, and `ui2` on it with the entropy `E(124)` | One answer of each kind, on `ui`: the entry; a wrong `Host`; a foreign `Origin`; no key; no such page; `POST /<S>/`; `GET /<S>/`; `api("daemon_status", b"{}")`; `api("daemon_status", b"status 404")`; `api("run_start", b"{}")`; `req("POST", "/<S>/api/v1/nope", &[], b"{}")`; `req("GET", "/<S>/api/v1/daemon_status", &[], b"")`; `api("daemon_status", body)` with `MAX_REQUEST_BYTES + 1` spaces. On `ui2`: `api("daemon_status", b"{}")` with its own session key | The statuses are 303, 403, 403, 403, 404, 405, 200, 200, 404, 403, 404, 405, 413 and 503. Every answer is `fixed`. Only the first has a `location`. The seven answers to API requests, the last seven of the list, have the `content-type` `application/json` | H1, H2, N1, 5.2 |

## Forwarding (A)

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 25 | `sb`; `daemon`; `ui` | For every `info` of `COMMANDS`, in order: `a = api(info.name, b"{\"case\":25}")` | When `info.read_only`: `a` is 200 with `{}`. Otherwise `a` is `err(Forbidden, "the dashboard is read-only: it does not call <name>")`. The record of the script holds exactly the read-only commands, in the order of `COMMANDS`, each as `(name, me, the bytes sent)`. Each of `run_start`, `run_rerun`, `run_resume`, `run_cancel`, `workflow_check`, `workflow_apply`, `workflow_delete`, `workflow_pause`, `workflow_resume` and `daemon_reload` was refused: the case names these ten | F3, F5, F6, D7, D8 |
| 26 | `sb`; `daemon`; `ui` | (a) `req("GET", "/<S>/api/v1/daemon_status", &[], b"")`. (b) `req("POST", "/<S>/api/v1/nope", &[], b"{}")`. (c) `req("POST", "/<S>/api/v1/daemon_status?x=1", &[], b"{}")`. (d) `req("POST", "/<S>/api/", &[], b"{}")`. (e) `req("POST", "/<S>/api/v2/daemon_status", &[], b"{}")`. (f) `req("POST", "/<S>/api//v1/daemon_status", &[], b"{}")`. (g) `req("GET", "/<S>/api/v1/run_start", &[], b"")`. (h) `req("PUT", "/<S>/api/v1/run_start", &[], b"{}")` | Each is `route_err` of its method and of its target without `/<S>/api`: (a) `("GET", "/v1/daemon_status")` with 405 and `allow` `POST`; (b) `("POST", "/v1/nope")`; (c) `("POST", "/v1/daemon_status?x=1")`; (d) `("POST", "/")`; (e) `("POST", "/v2/daemon_status")`; (f) `("POST", "//v1/daemon_status")`; (g) and (h) 405 for `run_start`: the route decides before the read-only rule. No body holds `S`. `started` is 0 | F1, F2, F9 |
| 27 | `sb`; `upstream`; `ui`. `B` is the bytes `{"space":"demo"}` followed by the bytes 0x00 and 0xFF | On a second thread: `a = req("POST", "/<S>/api/v1/run_list", extra, B)` with the extra headers `Origin: http://<H>`, `Cookie: a=b`, `Authorization: Bearer case27`, `X-Forwarded-For: 10.0.0.1`, `X-Pero-User: root`, `User-Agent: case27`, `Content-Type: text/plain`, `Referer: http://<H>/<S>/`. On the test thread: `c = upstream.take()`; `r = c.read_request()`; `c` writes `HTTP/1.1 200 OK\r\ncontent-type: text/html\r\ncontent-length: 7\r\n\r\n{"a":1}` and is dropped; the thread is joined | The request line of `r` is `POST /v1/run_list HTTP/1.1`. Its headers are exactly three: `host` with `pero`, `content-type` with `application/json`, and `content-length` with `18`. Its body is `B`. The bytes that `c` received hold none of the texts `S`, `K`, `case27`, `10.0.0.1`, `a=b` and `root`. `a` is 200 with the body `{"a":1}` and the `content-type` `application/json`. `upstream.idle()`: one connection was made | F1, F5, F6, F10, D8 |
| 28 | `sb`; `daemon`; `ui` | (a) `api("daemon_status", b"")`. (b) `api("daemon_status", body)` with `MAX_REQUEST_BYTES` spaces. (c) the same with `MAX_REQUEST_BYTES + 1` spaces. (d) `api("run_start", body)` with `MAX_REQUEST_BYTES + 1` spaces. (e) `req("POST", "/<S>/api/v1/nope", &[], body)` with `MAX_REQUEST_BYTES + 1` spaces. (f) On a `raw`: `head("POST", "/<S>/api/v1/daemon_status", "Transfer-Encoding: chunked\r\n")` followed by `5\r\nhello\r\n0\r\n\r\n`; `raw.rest()` | (a) and (b) are 200 with `{}`. (c) is `err(TooLarge, "the request of daemon_status has more than 1048576 bytes")`. (d) is `err(Forbidden, "the dashboard is read-only: it does not call run_start")`. (e) is `route_err("POST", "/v1/nope")`. (f) is one answer, 200 with `{}`. The record of the script holds, in this order, `daemon_status` with no bytes, `daemon_status` with `MAX_REQUEST_BYTES` spaces and `daemon_status` with `hello`, and nothing else | B1, F4, F9 |
| 29 | `sb`; `daemon`; `ui` | For `n` of 200, 201, 400, 401, 403, 404, 409, 422, 500, 503 and 599: `a = api("daemon_status", b"status <n>")` | Each `a` has the status `n`, the body `xyz` and the `content-type` `application/json` | F6 |
| 30 | `sb`; `ui`. The daemon is `Served` with `Commands::new(stub)`, where `stub` is a `pero_api::stub::Stub` over a seed that `Stub::new` accepts and in which the user id of the test is an administrator; the test keeps a clone. `before` is `stub.snapshot()` | For each of `daemon_status`, `workflow_list` and `run_list`: `d = http_request(sb.socket(), "POST", "/v1/<name>", &[], b"{}")` and `t = api(name, b"{}")`. Then `w = api("workflow_pause", b"{\"space\":\"demo\",\"workflow\":\"hello\"}")` | For each name `t.status` is `d.status` and `t.body` is `d.body`; for `daemon_status` the status is 200. `w` is `err(Forbidden, "the dashboard is read-only: it does not call workflow_pause")`, and `stub.snapshot()` equals `before` | F3, F5, F6, D8 |
| 31 | `sb`; `daemon`; `ui` | `a = api("daemon_status", b"big")` | `a.status` is 200, and `a.body` is 4 194 304 bytes `x` | F6 |
| 32 | `sb`; `ui`; nothing at `SOCK` | (a) `a = api("daemon_status", b"{}")`; `g = get("/<S>/")`; `f = api("run_start", b"{}")`. (b) `daemon` is started; `b = api("daemon_status", b"{}")`. (c) `daemon.stop()`; `c = api("daemon_status", b"{}")` | `a` and `c` have the status 503 and the `content-type` `application/json`; each body reads as an `ErrorBody` with the code `unavailable` and a message of at most 512 characters that starts with `cannot connect to the daemon on the socket <SOCK>: `. `g` is 200. `f` is `err(Forbidden, …)` for `run_start`: the read-only rule needs no daemon. `b` is 200 with `{}`. `ui.ended()` is `None` at the end | F8, F3, C6, D9 |
| 33 | `sb`; `upstream`; `ui` | (a) On a second thread `a = api("daemon_status", b"{}")`; `c = upstream.take()`; `c.read_request()`; `drop(c)`; join. (b) The same, and before the drop `c` writes `hello\r\n\r\n` | Both answers have the status 503 and the code `unavailable`, and a message that starts with `the daemon on the socket <SOCK> did not answer the request /v1/daemon_status`. Then `get("/<S>/")` is 200 | F8 |
| 34 | `sb`; `daemon`; `ui`; `x = raw`; `x.send(wait_request)`; `wait_for` `started == 1` | `y = api("daemon_status", b"{}")`; `g = get("/<S>/")`; `z = raw`; `z.send(wait_request)`; `wait_for` `started == 3` | `y` is 200 with `{}` and `g` is 200, while `x` waits. At `started == 3`, `in_flight` is 2. Then `script.open()`: `x.rest()` and `z.rest()` are each one answer, 200 with `{}` | N2 |
| 35 | `sb`; `upstream`; `ui` with `UiLimits { max_connections: 1, ..UiLimits::default() }`. `whole` is `head("POST", "/<S>/api/v1/daemon_status", "Content-Length: 2\r\n")` followed by `{}` | (a) `x = raw`; `x.send(whole)`; `c = upstream.take()`; `c.read_request()`; `drop(x)`; `wait_for` `c.closed()`; `g = get("/<S>/")`. (b) `x = raw`; `x.send(whole)`; `c = upstream.take()`; `c.read_request()`; the sending side of `x` is closed; `wait_for` `c.closed()`; `x.rest()`; `g = get("/<S>/")` | In both the wait ends: `ui` closed its connection to the socket when its client had gone. `g` is 200 in both: with a limit of one connection it is served only because the first is no longer open. In (b) `x.rest()` is empty | N3, N4 |

## Bytes that are no request (A)

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 36 | `sb`; `daemon`; `ui` | (a) `x = raw`; `x.send(b"hello\r\n\r\n")`; `x.rest()`. (b) `drop(raw)`. (c) `x = raw`; `x.send` of `head("GET", "/<S>/", "X-Fill: " + 20 000 letters a + "\r\n")`; `x.rest()`. (d) `x = raw`; `x.send` of `head("POST", "/<S>/api/v1/daemon_status", "Content-Length: 10\r\n")` followed by `abc`; the sending side of `x` is closed; `x.rest()`. Then `g = get("/<S>/")` | (a) and (c): the bytes do not start with `HTTP/1.1 200`; what `hyper` answers by itself, or no byte, is fine. (d): `x.rest()` is empty, and `started` is 0. `g` is 200 and `ui.ended()` is `None`: the server goes on | M1, M2, M3, M4 |
| 37 | `sb`; `ui` | (a) `x = raw`; `x.send` of `head("GET", "/<S>/", "")` twice, in one write; `x.rest()`. (b) `y = raw`; `y.send` of `GET /<S>/ HTTP/1.0\r\nHost: <H>\r\n\r\n`; `y.rest()` | (a) is one answer, 200 with the bytes of `INDEX` and `connection` `close`, and nothing after it. (b) is one answer with the status 200 and the bytes of `INDEX`; its status line starts with `HTTP/1.0` or `HTTP/1.1` | N1 |

## Time and limits (A)

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 38 | `sb`; `ui` | At once: `clock.pending_sleeps()`. Then `get("/<S>/")`; `wait_for` `clock.pending_sleeps() == 0` | The first count is 0: an idle server holds no sleep. The wait ends: a connection that has ended holds none | L1, T5 |
| 39 | `sb`; `ui`; `c = raw`, which sends nothing; `wait_for` `clock.next_deadline() == Some(T(30))` | `clock.advance(29 seconds)`; at this moment `clock.pending_sleeps()` is 1; `c.send(head("GET", "/<S>/", ""))`; `c.rest()`. Then `wait_for` `clock.pending_sleeps() == 0`; `d = raw`; `d.send` of `GET /<S>/ HTTP/1.1\r\nHost: 127`; `wait_for` `clock.next_deadline() == Some(T(59))`; `clock.advance(30 seconds)`; `d.rest()` | `c.rest()` is one answer, 200. `d.rest()` is empty: the request of `d` had until `T(59)` and was closed without an answer | T1, T2, T5 |
| 40 | `sb`; `daemon`; `ui`; `x = raw`; `x.send(wait_request)`; `wait_for` `started == 1` | At this moment `clock.pending_sleeps()`. Then `clock.advance(86 400 seconds)`; `script.open()`; `x.rest()`; `wait_for` `clock.pending_sleeps() == 0` | The count is 0: the sleep of the request is dropped before `post` is called, and a forward holds none. `x.rest()` is one answer, 200 with `{}`: a day on the clock closed nothing | T2, T3, T5 |
| 41 | `sb`; `daemon`; `ui` with `UiLimits { answer_timeout: 20 seconds, ..UiLimits::default() }`; `x = raw`; `x.send` of `head("POST", "/<S>/api/v1/daemon_status", "Content-Length: 5\r\n")` followed by `big16`; nothing is read; `wait_for` `clock.next_deadline() == Some(T(20))` | `clock.advance(20 seconds)`; `bytes = x.rest()`; `g = get("/<S>/")` | `bytes` has fewer than 16 777 216 bytes: the answer was cut. `finished` is 1. `g` is 200. The case rests on one fact of the system: a loopback connection without a reader takes less than 16 MiB. On macOS that was measured, 637 988 bytes. On Linux it was not: the expectation there is unverified until case 87 has run. Where the fact does not hold, the first wait does not end and the case fails; it cannot pass | T4 |
| 42 | `sb`; `daemon`; `ui` with `UiLimits { max_connections: 2, answer_timeout: 20 seconds, ..UiLimits::default() }`; `x1` and `x2`, each a `raw` that sends `wait_request`; `wait_for` `in_flight == 2`; at this moment `clock.pending_sleeps()` is 0; `x3 = raw`, which sends nothing | `clock.advance(30 seconds)`; `script.open()`; `x1.rest()`; `x2.rest()`; `wait_for` `clock.next_deadline() == Some(T(60))`; `x3.send(head("GET", "/<S>/", ""))`; `x3.rest()` | `x1.rest()` and `x2.rest()` are each one answer, 200 with `{}`. The wait ends: the third connection was accepted only after one of the two had ended, at `T(30)`, so its request has until `T(60)`. A server without the limit accepts it at `t0()` and closes it when the clock moves. `x3.rest()` is one answer, 200. `logs` holds a record of the level `warn` with the text `the limit of 2 open connections is reached, further connections wait`; no other case of the target uses a limit of 2 | N4, T1, 5.3 |
| 43 | `sb`; `ui` with `UiLimits { max_connections: 0, ..UiLimits::default() }` | `a = get("/<S>/")`; `b = get("/<S>/")` | Both are 200: a limit of 0 is taken as 1 | N4, 5.1 |

## The stop, the start and the log (A)

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 44 | `sb`; `ui`; `get("/<S>/")` is 200 | `o = ui.output()`; `r = ui.stop()` | `r` is `Ok(())`. The port is gone. `clock.pending_sleeps()` is 0. `o` is the one line of case 1 | Z2, Z3, C5, 5.6, HU4, HU6 |
| 45 | `sb`; `daemon`; `ui`; `x = raw`; `x.send(wait_request)`; `wait_for` `started == 1`; `h = raw`; `h.send` of `GET /<S>/ HTTP/1.1\r\nHost: 127`; `wait_for` `clock.pending_sleeps() == 1` | `ui.begin_stop()`; `wait_for` `ui.ended() == Some(Ok(()))`, with the clock not moved and the script not opened; `x.rest()`; `h.rest()`. Then `script.open()`; `wait_for` `finished == 1` | The first wait ends: the stop waits for nothing. `x.rest()` and `h.rest()` are empty. `clock.pending_sleeps()` is 0, and the port is gone. The last wait ends: the daemon finished its command by itself | Z2, Z3, D11 |
| 46 | `sb`; `upstream`; `ui` | `upstream.idle()` at once; then `get("/<S>/")`, `get("/")`, `get("/<K>")` and `api("run_start", b"{}")`; then `upstream.idle()` | Both times no connection waits at the socket: `ui` opens none at its start, and none for a page, a refusal, the entry or a command that it refuses itself | C6, F3 |
| 47 | `sb`; `daemon`; `ui`. A second sandbox with nothing at its socket and `ui2` on it, with the entropy `E(147)`, the keys `K2` and `S2` | On `ui`: `get("/<K>")`; `get("/<K>")`; `get("/wrong-47")`; `get("/<S>/")`; `get("/<S>/nope-47")`; `req("POST", "/<S>/api/v1/daemon_status", &[("X-Case", "header-47")], b"body-47")`; `api("run_start", b"body-47")`; `tcp_request(p, "GET", "/<S>/", &[("Host", "host-47.example")], b"")`; `req("GET", "/<S>/", &[("Origin", "http://origin-47.example")], b"")`. On `ui2`: `get("/<K2>")` and `api("daemon_status", b"body-47")` with `S2`. Then both are stopped | No record of `logs` holds `K`, `S`, `K2`, `S2`, `wrong-47`, `nope-47`, `header-47`, `body-47`, `host-47` or `origin-47`. `logs` holds a record of the level `info` with the text `serving the dashboard on 127.0.0.1:<p> until this command is stopped; the link opens once, and it stays valid until it is opened or the command stops`, and a record of the level `warn` with the text `the link of the dashboard on 127.0.0.1:<p> was asked for again after it was opened, and refused; if you opened it only once and your browser was refused, someone else has the dashboard: stop this command`. `logs` holds a record of the level `warn` with the text `the dashboard pages are not built into this binary: pero ui serves a page that says so` exactly when `pages_built()` is false | L4, K5, D15, G5, C3, E5, 5.3 |

## Added in iteration 2 (A)

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 48 | `sb`; `daemon`; `ui`. `WS` is the four headers `Connection: Upgrade`, `Upgrade: websocket`, `Sec-WebSocket-Version: 13` and `Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==` | (a) `req("GET", "/<S>/api/v1/run_list", WS and ("Origin", "http://example.com"), b"")`. (b) The same with `Origin: http://<H>`. (c) `req("GET", "/<S>/", WS and ("Origin", "http://<H>"), b"")`. (d) `req("GET", "/", WS, b"")` | (a) is `refused(…, ORIGIN_TEXT)`. (b) is `route_err("GET", "/v1/run_list")`, 405 with `allow` `POST`. (c) is 200 with the bytes of `INDEX`. (d) is `refused(…, KEY_TEXT)`. Every answer is `fixed`, so its `connection` is `close`; none has the status 101, and none has a header `upgrade`. `started` is 0 | N6, G3, F2 |
| 49 | `sb`; `upstream`; `ui` | Three times, each on a second thread that is joined: `a = api("daemon_status", b"{}")`; `c = upstream.take()`; `c.read_request()`; `c` writes one answer and is dropped. The answers: (a) `HTTP/1.1 642 X\r\ncontent-length: 2\r\n\r\n{}`; (b) the same with the status 999; (c) the same with the status line `HTTP/1.1 1000 X` | (a) is `err(Internal, "the daemon answered daemon_status with the status 642, which is not from 200 to 599")`, and (b) the same with 999. (c) has the status 503 and the code `unavailable`, and a message that starts with `the daemon on the socket <SOCK> did not answer the request /v1/daemon_status`. `logs` holds a record of the level `warn` with the message of (a); no other case of the target uses the status 642. Then `get("/<S>/")` is 200 | F7, F8, 5.2, 5.3 |

## Unit tests (U)

In `crates/pero-dashboard/src/`. A test that needs a port binds `127.0.0.1:0`; a test that needs a socket or a folder uses a `tempfile` folder; time is a `ManualClock`.

| # | Start | Action | Expected | Statements |
| --- | --- | --- | --- | --- |
| 60 | Two writers of the test. The first keeps the bytes of every call of `write` and returns an error from it. The second keeps the bytes and accepts them, and returns an error from `flush` | `ui(UiArgs { port: 0 }, …, &mut writer)` with a `shutdown` that never completes, for each writer | Each call returns `Err(UiError::Output(_))`, whose text with its source starts with `cannot write the link of the dashboard: `. The bytes that the writer kept are one line of the form of C3, handed over in one call. The port that this line names is gone, in the sense of the conventions: the listener was closed. No port is looked for beforehand, so nothing races | C3, C4 |
| 61 | A `clap` parser of the test that flattens `UiArgs` | The arguments: none; `--port 8123`; `--port=0`; `--port 65535`; `--port 65536`; `--port -1`; `--port x`; `8123`; `--address 0.0.0.0`; `--help` | The ports are 0, 8123, 0 and 65535. The next five are errors of `clap`. The help names `--port` and the default 0 | C8, 5.1 |
| 62 | A writer that collects | `ui(UiArgs { port: 0 }, …, std::future::ready(()), &mut out)` | It returns `Ok(())`. `out` is one line of the form of C3. The port of that line is gone, in the sense of the conventions | Z1 |
| 63 | The serving loop on a source of connections of the test that gives errors and connections in an order that the test sets; a `ManualClock` | Three errors in a row, then a connection; an error while one connection is open, which then ends | One `warn` record for the three errors, with the text of 5.3. After an error the clock holds one sleep with the deadline `f + ACCEPT_PAUSE`; `accept` is called again when the clock reaches it, and also at once when the open connection ends. The loop does not end | X1, X2, T5, 5.3 |
| 65 | None | The content type of: `index.html`, `a/b.js`, `x.mjs`, `s.css`, `m.json`, `app.js.map`, `i.svg`, `p.png`, `favicon.ico`, `f.woff2`, `robots.txt`, `photo.jpg`, `photo.jpeg`, `a.gif`, `a.webp`, `f.woff`, `f.ttf`, `m.wasm`, `site.webmanifest`, `LICENSE`, `a.JS`, `archive.tar.gz`, `x.` | The rows of 5.4; the last four are `application/octet-stream` | 5.4, E3 |
| 66 | Folders of the test, each a `pages` with `not-built.html`: (a) no `dist`; (b) an empty `dist`; (c) `dist` with `app.js` and no `index.html`; (d) `dist/index.html` is a folder | The rule function of E6 on each | Each is “not built” with exactly one entry: the path `index.html`, the content type `text/html; charset=utf-8`, and the file `not-built.html` as its source | E2, E5, E6 |
| 67 | A `pages` whose `dist` holds `index.html`, `assets/app-1.js`, `assets/app-1.css`, `assets/deep/x.svg`, `a-b.txt`, `a/b.txt`, an empty folder `empty`, a file `.DS_Store`, and a folder `.vite` with `manifest.json` | The rule function | “Built”, with the six files that are in no part that starts with `.`, in ascending order of the bytes of their paths, each with the content type of 5.4 | E3, E6 |
| 68 | A built `pages` as in case 67 and, one at a time: `dist/index.html` replaced by a symbolic link to a file; a symbolic link `dist/link.js` to a file; a symbolic link `dist/dir` to a folder; a file `dist/my file.js`; a file `dist/ü.js`; a file `dist/api`; a file `dist/api/x.js`; 257 files; two files of 2 097 153 bytes together. And the two limits met exactly: 256 files, and files of 2 097 152 bytes together. And the check of a name on the bytes 0x66 0xFF, which no test needs to create as a file | The rule function | Each of the nine is an error whose text names the path below `pages`, or for the two limits the folder `dist` and the limit, and holds no line feed; the line that the build script prints for it is `cargo::error=the dashboard pages cannot be embedded: ` followed by that text. The two exact limits are “built”. The name of the two bytes is refused as not UTF-8 | E2, E4, E6 |
| 69 | None | The comparison of a key with: itself; a text that differs in one byte, for each of the 32 positions; a shorter text; a longer text; the key in upper case; the empty text | True for the first, false for every other | K3 |
| 70 | The text of `pages/not-built.html` | Its length; its content | At most 2 048 bytes, all ASCII. It holds `<!DOCTYPE html>` or `<!doctype html>`, the sentence of E8, `bun install --frozen-lockfile`, `bun run build` and `crates/pero-dashboard/ui`. It holds none of `<script`, `<link`, `src=` and `href=` | E8 |
| 71 | The state of the link key that the gate uses, with the key spent by one `GET` | Three more entries: a `GET`, a `POST` and a `GET` | Each is refused. The first asks for the `warn` record of G5, with the port of the listener in its text, and the two others ask for none. Before the key was spent no entry asked for it | G5, 5.3 |

## Commands, reading and the integration (C, R, I)

| # | Kind | What | Expected | Statements |
| --- | --- | --- | --- | --- |
| 80 | C | `git diff main -- Cargo.lock` | No new `[[package]]` entry. Only the dependency lists of `pero-dashboard` and `pero-acceptance` changed | Section 8 |
| 81 | C | `git diff --stat main` | Only the files of section 9 of the specification | Section 9 |
| 82 | C | After `scripts/check.sh`: `find crates/pero-dashboard/pages/dist -type f` with the count and the sum of the sizes; `git status --short` | The count and the sum are written into the review; they are at most 256 and 2 097 152. No file is untracked and no tracked file changed. Whether a folder `ui/dist` exists says nothing: a check that ran before the setting of E9 may have left one, and nobody removes it | E9, E4, D17 |
| 83 | C | `grep -rn` over `crates/pero-dashboard/src` and `crates/pero-dashboard/build.rs` for `unsafe`, `SystemTime`, `Instant`, `tokio::time`, `println!`, `eprintln!`, `set_cookie`, `Set-Cookie`, `Access-Control` | No match outside a comment | H2, H4, `CLAUDE.md` |
| 84 | C | `cargo tree -p pero-dashboard -e normal --depth 1` and the same with `-e build` | The crates of section 8 and no other; no build dependency | Section 8, E1 |
| 85 | C, by the developer | Before the dashboard is built in the task worktree for the first time, where `pages/dist` does not exist: `cargo build --workspace`, `cargo test -p pero-dashboard`, and `cargo test -p pero-acceptance --test dashboard_ui` | All three pass, with every case of the acceptance target: cases 19, 20 and 47 then hold for the unbuilt pages, with `pages_built()` false. The result is written into `notes.md`. In this worktree the state cannot be reached again without removing files; every new worktree of a later task starts in it, and there the same cases run again | E5, E8, P6 |
| 86 | C | `git diff main -- scripts/check.sh`; `git diff --stat main -- .github`; and `(cd target && bash -c "$(sed -n '23p' ../scripts/check.sh)"; echo "exit $?")`, which runs the line in the folder `target` of the worktree, where its path names nothing | The diff adds exactly one line, the line of section 9 byte for byte, as line 23, directly below `(cd "$ui" && bun run check)`, and removes none. No workflow file changed. The last command prints the message of SC1 and then `exit 1`, and creates nothing | SC1, SC2, SC3 |
| 87 | C, by the developer who publishes the task | The job `check (ubuntu-latest)` of the pull request | Green, and its log shows the target `dashboard_ui` with every case passed. Until this run three expectations are unverified on Linux, because nothing of this task ran there: that a loopback connection without a reader takes less than the 16 MiB of case 41; that a second bind of a held port fails, in case 3; and that `hyper` hands on and refuses what the prototypes saw on macOS, in cases 14, 36, 37, 48 and 49. A red run is a finding, as `CLAUDE.md`, “Push once per task”, says; a number or a byte of a frozen case changes only through specification review | T4, C2, G1, M1, N1, N6, F7 |
| 90 | R | Where the listener is bound | One bind, to `Ipv4Addr::LOCALHOST` and `args.port`. No other bind and no lookup of a name anywhere in the crate | C1, D3 |
| 91 | R | Every use of the two keys | A key is compared, written into the line of C3 or into the `Location` of G5, and nothing else: it is in no log record, no error, no `Debug` text and no answer body. `Keys` has no `PartialEq`. The comparison has the form of K3: the lengths first, then one pass over all bytes that collects their differences, such as an OR over the XOR of each pair; no `==` of slices or of texts, and no early return | K2, K3, K5 |
| 92 | R | Every call of the `log` macros of the crate | The texts of 5.3. None takes a target, a header value, a body or a key. The record of a spent link is written once. A connection that is closed without a byte logs nothing above `debug` | L4, M3, G5, C3, 5.3 |
| 93 | R | The reading of a request body | It ends at the first byte beyond the limit. The bytes are kept only for a request that F5 will forward | B1, N5 |
| 94 | R | The table of the pages and the answer with a page | `page_files()` and `pages_built()` return constants. No value of the crate is built before `ui` is called. A page answer borrows the static bytes | L3, E7 |
| 95 | R | `build.rs` | No dependency; the three watched paths of E1 and no other; no process is started; nothing is written outside the output folder of Cargo; the rule function is the one that the unit tests call | E1, E6 |
| 96 | R | What `ui` touches | No thread, no process, no file, no environment variable, no random source, and no connection to the socket outside F5 | C6, C7, L2 |
| 97 | R | The serving loop | Every wait is a sleep of the clock; the look at `shutdown` comes before the first accept and before every wait; at the stop every task is ended before `ui` returns | Z1, Z2, Z3, T5, H4 |
| 98 | I | `scripts/check.sh` in the task worktree | Green. The end-to-end tests of 020 pass | `CLAUDE.md`, “Tests” |
| 99 | I | `cargo test -p pero-acceptance --test dashboard_ui`, three times in a row, and once more with `-- --test-threads=1` | Every run passes with the same result | D16 |

## Coverage

| Statements | Cases |
| --- | --- |
| C1 | 1, 2, 90 |
| C2 | 3, 87 |
| C3 | 1, 2, 47, 60, 92 |
| C4 | 60 |
| C5 | 1, 44 |
| C6 | 32, 46, 96 |
| C7 | 96; every case fixes the keys by the entropy alone |
| C8 | 61 |
| K1 | 1, 4 |
| K2 | 4, 91 |
| K3 | 6, 69, 91 |
| K4 | 8 |
| K5 | 47, 91 |
| B1 | 7, 28, 93 |
| G1 | 11, 14, 17, 87 |
| G2 | 11, 12, 13, 14, 15 |
| G3 | 11, 15, 16, 18, 48 |
| G4 | 6, 7 |
| G5 | 6, 8, 9, 10, 11, 47, 71, 92 |
| G6 | 6, 8 |
| P1 | 20, 21, 22 |
| P2 | 22 |
| P3 | 22 |
| P4 | 20, 21 |
| P5 | 23 |
| P6 | 20, 21, 85 |
| F1 | 26, 27 |
| F2 | 18, 26, 48 |
| F3 | 25, 30, 32, 46 |
| F4 | 28 |
| F5 | 25, 27, 30 |
| F6 | 25, 27, 29, 30, 31 |
| F7 | 49, 87 |
| F8 | 32, 33, 49 |
| F9 | 26, 28 |
| F10 | 27 |
| H1 | 21, 24 |
| H2 | 18, 24, 83 |
| H3 | 9, 23 |
| H4 | 83, 97; `ServedUi` runs without a timer of Tokio (HU1) |
| M1 | 36, 87 |
| M2 | 9, 36 |
| M3 | 36, 92 |
| M4 | 36 |
| N1 | 24, 37, 87 |
| N2 | 34 |
| N3 | 35 |
| N4 | 35, 42, 43 |
| N5 | 93 |
| N6 | 48, 87 |
| T1 | 39, 42 |
| T2 | 39, 40 |
| T3 | 40 |
| T4 | 41, 87 |
| T5 | 38, 39, 40, 63, 97 |
| X1, X2 | 63 |
| Z1 | 62, 97 |
| Z2 | 44, 45, 97 |
| Z3 | 44, 45, 97 |
| L1 | 38 |
| L2 | 96 |
| L3 | 94 |
| L4 | 47, 92 |
| E1 | 84, 95 |
| E2 | 19, 66, 68 |
| E3 | 19, 65, 67 |
| E4 | 19, 68, 82 |
| E5 | 19, 20, 47, 66, 85 |
| E6 | 66, 67, 68, 95 |
| E7 | 19, 94 |
| E8 | 20, 70, 85 |
| E9 | 20, 82 |
| HU1 to HU10 | Every case from 1 to 49 that starts `ui` uses them; 3 for HU5 and HU6 with an error |
| SC1, SC2, SC3 | 86 |
| 5.1 | 3, 4, 5, 43, 61 |
| 5.2 | 8, 24, 49, and every case that names a text |
| 5.3 | 42, 47, 49, 63, 71, 92 |
| 5.4 | 19, 65 |
| 5.6 | 44 |
| The expectations on Linux | 87 |
