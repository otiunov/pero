# 160-dashboard-ui-command: specification

Design iteration 2. It closes the findings of `design-review-1.md`; `notes.md`, “Design 2”, says for each finding what was done and which blocks of this file are unchanged.

## 1. Scope

The line of the board: “`pero ui`: serves the embedded pages on localhost only, forwards API requests to the socket, prints the link with a one-time key; the embedding of the built pages.” Crate: `pero-dashboard`. It depends on 020 and 150, both merged.

In scope:

- The command of the crate: the `clap` arguments type `UiArgs` and the async function `ui` that runs it.
- The local server on `127.0.0.1`: the two keys, the checks of `Host`, `Origin` and the key, the pages, the forwarding of the read-only commands to the socket, the limits, the stop.
- The embedding: a build script that puts the built pages into the binary, the page that stands in when they are not built, and the two settings of Vite that the embedding needs.
- The helper of the acceptance harness that runs `ui` in the test process.
- One line of `scripts/check.sh`, which demands the built pages in the check (section 9). The main session, which owns the script, decided that the line is part of this task.

Out of scope:

- The pages themselves. The React project stays as it is today, one heading. The pages are 161-dashboard-pages.
- The `pero` binary. This task does not touch `crates/pero`: the command `pero ui`, its signals, its random bytes, its settings and its exit codes are wired by 162-dashboard-wire-ui, from section 5.7, and 300-assembly takes them over (decision D1).
- A remote daemon reached with a token, TLS, an address other than the loopback address: second wave. Section 12 says what stays open for it.
- The chat and the workflow editor: later waves.
- Opening a browser, compressing answers, caching.

## 2. What exists

- `crates/pero-dashboard`: a manifest without dependencies and a `src/lib.rs` of one documentation line. `ui/` holds the Vite project (React 19, Vite 8, Bun 1.5, Biome); `bun run check` there runs Biome, the type check and `vite build`. The build writes to `ui/dist` today, and nothing reads that folder.
- `scripts/check.sh` builds the dashboard first (`bun install --frozen-lockfile`, `bun run check`) and then runs the four cargo steps. Its comment already says why: “The dashboard goes first: the Rust build embeds its static files.” The two workflows of GitHub Actions run this script.
- `pero_api::client::Client` (020, kept by 150): `Client::new(socket)` and `post(target, body) -> Result<(u16, Vec<u8>), ClientError>`. Every call opens one new connection to the socket and sends `POST <target>` with the headers `Host: pero`, `Content-Type: application/json` and `Content-Length`. Until 300 its items are only added to (020, D2).
- `pero_contracts::api`: `route(method, target)`, `COMMANDS` with `CommandInfo { name, read_only, level, … }`, `ApiError::new`, `encode_error`, `ErrorCode`, `MAX_REQUEST_BYTES` (1 048 576), `API_PREFIX` (`/v1/`). Nine of the nineteen commands are read-only today: `run_list`, `run_show`, `run_log`, `workflow_list`, `workflow_show`, `workflow_schema`, `daemon_status`, `secret_names`, `space_vars`.
- The notes that earlier tasks left for this one:
  - 013, section 11: “`pero ui` forwards a request to the socket only when `route` finds the command and `read_only` is true, and answers `forbidden` itself otherwise.”
  - 016, section 11: nothing new; the dashboard cannot check, apply, delete, pause, resume or reload.
  - 150, section 12: “`pero ui` forwards a request by opening a connection of its own, so the daemon sees the user that runs `pero ui`, and nothing that the browser sends can name another one (I1). `serve` of this task is for a Unix socket only; the local port is a listener of your own.”
  - The launch of this task also names “section 12 of 013 for what 021 added”. No specification on this branch mentions a task 021, so there was nothing to take up (see `notes.md`).
- The acceptance harness (`tests/acceptance/src`): `Sandbox`, `Served` (a server of `pero_api::server` on a thread of the test), `http_request` (Unix socket only), `wait_for`, `WATCHDOG`, `t0`. A later task adds its helpers in a file of its own and touches `lib.rs` only by the lines that declare and export it.

## 3. Decisions

Each decision names what it follows from. A decision that the concept does not cover is an assumption: section 13 lists them, and so does `docs/open-questions.md`.

- **D1. The binary is not touched.** `ui` is a library function, tested in the test process. `CLAUDE.md`, “Roles and the loop”: “Work inside the crate your task owns”; 020, section 4: the other commands are added by 300 “as their crates deliver them”. Section 5.7 is what 162-dashboard-wire-ui and 300 call.
- **D2. The shape of the command** is the one of `CLAUDE.md`, “Commands”, and of `pero_api::cli::run` (020, D11): an arguments type and an async function that takes a client, and a writer for its output. The random value and the clock are passed in (`CLAUDE.md`, “Randomness” and “Clock”).
- **D3. The loopback address only.** The listener is bound to `127.0.0.1`, written as the constant `Ipv4Addr::LOCALHOST`; no name is looked up and no option names another address. The port is chosen by the system unless `--port` gives one. Concept, “UI”: “serves the embedded pages on localhost only”. Assumption A6.
- **D4. Two keys, both in the path.** The printed link carries the *link key*, which works once: the first `GET` of the link is answered with a redirect to an address that starts with the *session key*, and from then on the link is refused. Every later request carries the session key as its first path segment. Concept, “Access to spaces”: “The pero ui command prints a link with a one-time key. Without the key its local port serves nothing, so another user on the same machine cannot act through it.” Read literally, a key that works once cannot be the key of every request of a page, so the page gets a second key that never appears in the link. Assumptions A1 to A3.
  - Why the link key works once: a browser that is started with the link as an argument shows it in the process list, which every user of the machine can read. A key that is spent by the first request is worthless to whoever reads it there afterwards.
  - Why no cookie: a cookie belongs to a host name and not to a port, so a cookie of `127.0.0.1` is sent to every server on that address, whoever runs it, and any of them can set it. A key in the path has neither fault, and it makes a request carry its permission in its own address: a page of another site cannot make the browser add it.
- **D5. Without a key the port serves nothing**: the answer is the status 403 with a fixed text. There are three such texts, one for each check of the gate. Every request that fails the key check gets the same answer, whatever was wrong with its key (G6). The two other texts say which of `Host` and `Origin` was refused, which tells a requester nothing that they did not send themselves. No text names a page or a version, and no answer says anything about a key to somebody who does not hold it. Assumption A4.
- **D6. `Host` and `Origin` are checked before the key.** The `Host` check refuses a request that a browser makes for another name that was pointed at `127.0.0.1` (DNS rebinding). The `Origin` check refuses a request that a page of another origin makes, a page of another local server included. Both stand behind the key: an attacker needs the session key as well. They are there for the day a key leaks. The order has a reason of its own: `Host` and `Origin` depend only on what the requester sent, and they are decided before a key is compared. So a request that a page of another site makes, or a request for a name that was pointed at the address, is refused in the same way whether or not it carries a valid key, and nothing that such a page can measure depends on a key. Assumption A5.
- **D7. Read-only.** Only a command whose `read_only` is true is forwarded; every other command is answered with `forbidden` by `pero ui` itself, whatever level the caller has on the socket. Concept, “UI”: “read-only in the first version”; 013, section 11.
- **D8. Forwarding goes through `Client::post`.** One new connection to the socket for every request, with the target and the body and nothing else of the browser's request. So the caller that the daemon sees is the operating system user that runs `pero ui` (150, I1; 140, section 1), and the daemon decides what that user may read. `CLAUDE.md`, “HTTP”: the same three crates serve the socket, the clients and the local port.
- **D9. The daemon may be absent.** `ui` does not look for the daemon when it starts. A request that cannot be forwarded is answered with `unavailable`, and the next request tries again. Assumption A8.
- **D10. The server is the one of 150, smaller.** One request per connection, the body read before any answer, a limit on open connections, two time limits taken from the clock, no timer of `hyper`. `CLAUDE.md`, “Clock”; 150, N1, Q3, N6, T1 to T5. Assumption A9.
- **D11. A stop does not wait.** When `shutdown` completes, every connection is closed and `ui` returns. Concept, “UI”: “When it stops, the port is gone.” What is in flight is a read, and the daemon finishes a command that it has dispatched by itself (150, N3). Assumption A10.
- **D12. The answers say “do not keep, do not share”.** Every answer has `Cache-Control: no-store`, `X-Content-Type-Options: nosniff`, `Referrer-Policy: same-origin` and one `Content-Security-Policy`; none has a cookie or a CORS header. Assumption A11.
- **D13. The pages are embedded by a build script, with no new dependency.** The Vite build writes to `crates/pero-dashboard/pages/dist`; the build script lists that folder and generates a table of `include_bytes!`. When the folder holds no build, the table is one tracked page that says so, and the Rust build needs neither Bun nor the network. `CLAUDE.md`, “Lightness budget”: “a new dependency only when it clearly earns its place”; “Repository layout”: “built with Vite and Bun into static files that are embedded in the binary”. Assumptions A12 and A13.
  - Why the folder moves out of `ui/`: the build script must tell Cargo what to watch. The prototype showed that a watched path that does not exist makes Cargo run the script and recompile the crate on every build, and that a watched folder that exists is rescanned for the appearance of a new file. `ui/` itself cannot be watched, because it holds `node_modules`. `pages/` holds one tracked file and the build output, and nothing else.
- **D14. A page is an exact name.** A path that is not the path of an embedded file is 404: nothing is decoded, nothing is normalised, and no unknown path falls back to `index.html`. No file is opened at run time, so a path can reach nothing but the table. Assumption A14.
- **D15. The log holds no key.** No record holds a key, a request target, a header value or a byte of a body. `CLAUDE.md`, “Errors”: a message “never holds a secret value”.
- **D16. Tests.** `ui` runs in the test process, on a thread with its own runtime, with a `ManualClock`, with the random value fixed by the test, and with a stand-in for the daemon on a Unix socket in a temporary folder. “Tests do not use the network” (`CLAUDE.md`, “Code rules”) is kept in this form: a test opens TCP connections only to `127.0.0.1`, written as an address so that no name is looked up, and only to a port that the system chose for a listener of the same test. No test uses a fixed port. `test-cases.md` has the cases.
- **D17. The lightness budget.** The bytes of the pages cost file size and no memory in a process that does not serve them: the prototype measured the same resident memory with and without 2 MiB of embedded data, and 2 MiB more only after every byte had been read. The build refuses more than 2 MiB or 256 files of pages. `ui` starts no thread and holds no sleep while idle. The daemon never runs this code. What every `pero` process does pay is the table of the pages, about 12 KiB at the limit of 256 entries (L3). Assumption A13.

### What the key protects, and what it does not

The Unix socket tells the daemon who is calling. A TCP port on the loopback address tells nothing: every user of the machine can connect to it. The key is what stands in for the identity.

| Who | What they can do |
| --- | --- |
| The user who started `pero ui`, with the link | Read, with their own level in each space, what the nine read-only commands return. Nothing else: no state-changing command passes (D7). |
| Another user of the machine, without a key | Connect and get the 403 of D5. Keep up to 32 connections open for 30 seconds each, which keeps the dashboard of the first user from answering, and nothing of the daemon. |
| Another user who reads the link from the process list after it was opened | Nothing: the link key is spent. |
| Another user who reads the link from the process list before the browser has used it | Win the session. The browser of the first user is then refused with `KEY_TEXT`, which says that a link opens once, that someone else opened it before them and reads the dashboard with their rights, and that the running `pero ui` is to be stopped; at that moment the terminal shows the `warn` record of G5. Until the first user stops the command, the other user reads with the first user's rights. This is the limit of a key in a link (assumption A1, for the person). |
| A page of another site in the first user's browser | Nothing without the session key. With a leaked session key: a request to the API is a `POST`, which a browser sends with the `Origin` of that page, so it is refused; and the page can read no answer, because none has a CORS header. |
| Whoever holds the session key (the address bar, the history) | Read as the first user, until `pero ui` stops. The key dies with the process. |
| The user id 0 | Everything, as everywhere. |
| A reader of the terminal, or of a recording of its output | Open the link, for as long as nobody has opened it and the command runs: an unopened link does not expire (K4; assumption A3, for the person). Once the link was opened, nothing. |
| An earlier program on the same port | With `--port` the origin `http://127.0.0.1:<port>` is the same at every start. What an earlier program on that port left in the browser for that origin, a service worker above all, runs inside the dashboard and sees both keys, and no header of `pero ui` can prevent it. The port that the system chooses is the defence, and it is the default. |
| A program on `[::1]` with the same port number | Under the name `localhost`, which G2 accepts, a browser may reach it as the same origin, because `pero ui` binds `127.0.0.1` only. The printed link names the address and not the name. |
| A local server that sets large cookies for `127.0.0.1` | Keep the dashboard from opening in that browser profile: a browser sends every cookie of the address to every port, and above `MAX_HEAD_BYTES` `hyper` answers 431 (M1). Nothing is read through it. |

After a stop another program can bind the port. The keys are dead by then; a tab that is reloaded may be shown a page of that program.

## 4. The request in one picture

```
connection accepted
  └─ head read (hyper refuses what is no HTTP: M1)
       └─ body read, to its end or to the first byte beyond the limit (B1)
            ├─ target not in origin form, or Host not ours ........ 403, host text      (G1, G2)
            ├─ Origin of another origin ........................... 403, origin text    (G3)
            ├─ path is /<link key> ................................ 303 once, then 403  (G5)
            ├─ path starts with /<session key>/
            │    ├─ rest starts with api/ ......................... route, read-only, size, forward (F)
            │    └─ otherwise ..................................... a page, 404 or 405   (P)
            └─ anything else ...................................... 403, key text       (G4)
```

## 5. Interface

### 5.1 The crate `pero_dashboard`

All items are public and at the root of the crate.

```rust
use std::future::Future;
use pero_api::client::Client;
use pero_contracts::{Duration, SharedClock};

/// The arguments of `pero ui`.
#[derive(Debug, Clone, clap::Args)]
pub struct UiArgs {
    /// The port on 127.0.0.1 to serve on; 0 lets the system choose a free one, which is safer: a fixed port shares with the dashboard what earlier programs on it left in the browser.
    #[arg(long, default_value_t = 0, value_name = "PORT")]
    pub port: u16,
}

/// How many random bytes `ui` takes.
pub const ENTROPY_BYTES: usize = 32;
/// How many characters a key has.
pub const KEY_CHARS: usize = 32;

/// The two keys of one `ui`. It has no `PartialEq`: only the gate compares a key, in the way of K3.
#[derive(Clone)]
pub struct Keys { /* private */ }

impl Keys {
    /// The keys that these random bytes give.
    pub fn from_entropy(entropy: [u8; ENTROPY_BYTES]) -> Keys;
    /// The key of the printed link.
    pub fn link(&self) -> &str;
    /// The key that every request of the pages carries.
    pub fn session(&self) -> &str;
}

impl std::fmt::Debug for Keys { /* prints `Keys(..)`: no key */ }

/// The most connections that are open at one time.
pub const MAX_CONNECTIONS: usize = 32;
/// The most bytes of the head of a request: the request line and the headers.
pub const MAX_HEAD_BYTES: usize = 16_384;
/// How long a connection has for its request, from the moment it is accepted.
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
/// How long a client has to take an answer, from the moment the answer is ready.
pub const ANSWER_TIMEOUT: Duration = Duration::from_secs(30);
/// How long the server waits after an error of `accept`, unless a connection ends first.
pub const ACCEPT_PAUSE: Duration = Duration::from_secs(1);

/// The limits of one `ui`. A `max_connections` of 0 is taken as 1. A time limit of zero is a
/// limit that has passed when it starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiLimits {
    pub max_connections: usize,
    pub request_timeout: Duration,
    pub answer_timeout: Duration,
}

/// `MAX_CONNECTIONS`, `REQUEST_TIMEOUT` and `ANSWER_TIMEOUT`.
impl Default for UiLimits { /* … */ }

/// Serves the dashboard on 127.0.0.1 until `shutdown` completes.
pub async fn ui(
    args: UiArgs,
    client: &Client,
    clock: SharedClock,
    entropy: [u8; ENTROPY_BYTES],
    limits: UiLimits,
    shutdown: impl Future<Output = ()>,
    out: &mut dyn std::io::Write,
) -> Result<(), UiError>;

/// Why `ui` did not serve.
#[derive(Debug, thiserror::Error)]
pub enum UiError {
    /// The listener could not be bound.
    #[error("cannot listen on 127.0.0.1:{port}")]
    Bind { port: u16, #[source] source: std::io::Error },
    /// The link could not be written.
    #[error("cannot write the link of the dashboard")]
    Output(#[source] std::io::Error),
}

/// One embedded file of the pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageFile {
    /// The path below the folder of the pages, with `/` between its parts: `assets/app.js`.
    pub path: &'static str,
    /// The value of its `Content-Type`.
    pub content_type: &'static str,
    /// The bytes of the file.
    pub bytes: &'static [u8],
}

/// The most files of the pages.
pub const MAX_PAGE_FILES: usize = 256;
/// The most bytes of all files of the pages together.
pub const MAX_PAGES_BYTES: usize = 2_097_152;

/// Whether the built pages are in this binary. False: `page_files` is the one page that says so.
pub fn pages_built() -> bool;
/// The embedded files, sorted by `path`.
pub fn page_files() -> &'static [PageFile];
```

`UiArgs` has no other field and is not `#[non_exhaustive]`: a test builds it as `UiArgs { port }`.

### 5.2 The answers of the local server

The texts are bytes of ASCII. Each is one line and ends with one line feed.

| Name | Text |
| --- | --- |
| `HOST_TEXT` | `pero ui answers only requests for 127.0.0.1 or localhost` |
| `ORIGIN_TEXT` | `pero ui does not answer a request that another origin makes` |
| `KEY_TEXT` | `this link is not valid or was already opened: a link of pero ui opens once. If you are opening it for the first time, someone else opened it before you and reads the dashboard with your rights. Stop the running pero ui, then start it again for a new link` |
| `PAGE_TEXT` | `the dashboard has no such page` |
| `METHOD_TEXT` | `this address is read with GET` |

| Answer | Status | `Content-Type` | Body | One more header |
| --- | --- | --- | --- | --- |
| The entry (G5) | 303 | `text/plain; charset=utf-8` | Empty | `Location: /<session key>/` |
| Refused by `Host` or the form of the target (G1, G2) | 403 | `text/plain; charset=utf-8` | `HOST_TEXT` | |
| Refused by `Origin` (G3) | 403 | `text/plain; charset=utf-8` | `ORIGIN_TEXT` | |
| Refused by the key (G4, G5) | 403 | `text/plain; charset=utf-8` | `KEY_TEXT` | |
| No such page (P3) | 404 | `text/plain; charset=utf-8` | `PAGE_TEXT` | |
| A page or the entry with another method (P5, G5) | 405 | `text/plain; charset=utf-8` | `METHOD_TEXT` | `Allow: GET` |
| A page (P4) | 200 | The `content_type` of the file | The bytes of the file | |
| An error that `pero ui` finds for an API request (F2 to F4, F7, F8) | The status of its code | `application/json` | `encode_error` of the error | `Allow: POST` with the status 405 |
| A forwarded answer (F6) | The status of the daemon | `application/json` | The body of the daemon | |

Every row has the headers of H1 as well.

The messages of the errors that `pero ui` makes itself. `<name>` is the name of the command.

| Code | Message | When |
| --- | --- | --- |
| `unknown_command`, `method_not_allowed` | The message of `route` | F2 |
| `forbidden` | `the dashboard is read-only: it does not call <name>` | F3 |
| `too_large` | `the request of <name> has more than 1048576 bytes` | F4 |
| `internal` | `the daemon answered <name> with the status <status>, which is not from 200 to 599` | F7 |
| `unavailable` | The `Display` text of the `ClientError`, followed for each of its sources by `: ` and the `Display` text of the source | F8 |

`ApiError::new` cuts a message at 512 characters. With no socket file the `unavailable` message starts with `cannot connect to the daemon on the socket <socket>: `, and with a daemon that closes the connection without an answer it starts with `the daemon on the socket <socket> did not answer the request /v1/<name>`; what follows is the text of the system or of `hyper` and is not fixed. An answer whose status line `hyper` does not read, such as a status of four digits, gives the second of these messages.

### 5.3 Log records

Through the `log` facade.

| Level | Text | When |
| --- | --- | --- |
| `info` | `serving the dashboard on 127.0.0.1:<port> until this command is stopped; the link opens once, and it stays valid until it is opened or the command stops` | C3, after the link is written |
| `warn` | `the dashboard pages are not built into this binary: pero ui serves a page that says so` | C3, when `pages_built()` is false |
| `warn` | `the link of the dashboard on 127.0.0.1:<port> was asked for again after it was opened, and refused; if you opened it only once and your browser was refused, someone else has the dashboard: stop this command` | G5, for the first such request only |
| `warn` | `the limit of <n> open connections is reached, further connections wait` | N4 |
| `warn` | `cannot accept a connection on 127.0.0.1:<port>: <error of the system>` | X1 |
| `warn` | The `internal` message of section 5.2 | F7 |
| `debug` | Not fixed | A refused request, by the name of the check and nothing of the request; a connection that ended with an error or by a time limit; a forward that failed |

No record holds a key, a request target, a value of a header or a byte of a body (L4).

### 5.4 Files of the embedding

```
crates/pero-dashboard/
  build.rs                 the build script (E1 to E7)
  pages/
    not-built.html         tracked: the page that stands in (E8)
    dist/                  the output of `vite build`; ignored by git (the rule `dist` of .gitignore)
  ui/
    vite.config.ts         two settings change (E9)
```

`ui/vite.config.ts` after this task:

```ts
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

export default defineConfig({
  // Relative addresses: the pages are served below a path that starts with a key.
  base: "./",
  build: {
    // Outside the project: the Rust build reads the pages there.
    outDir: "../pages/dist",
    emptyOutDir: true,
  },
  plugins: [react()],
});
```

The content type of a file follows from the text after the last `.` of its last path segment, compared exactly:

| Extension | `content_type` |
| --- | --- |
| `html` | `text/html; charset=utf-8` |
| `js`, `mjs` | `text/javascript; charset=utf-8` |
| `css` | `text/css; charset=utf-8` |
| `json`, `map` | `application/json` |
| `svg` | `image/svg+xml` |
| `png` | `image/png` |
| `jpg`, `jpeg` | `image/jpeg` |
| `gif` | `image/gif` |
| `webp` | `image/webp` |
| `ico` | `image/x-icon` |
| `woff2` | `font/woff2` |
| `woff` | `font/woff` |
| `ttf` | `font/ttf` |
| `wasm` | `application/wasm` |
| `webmanifest` | `application/manifest+json` |
| `txt` | `text/plain; charset=utf-8` |
| Anything else, and a name without `.` | `application/octet-stream` |

### 5.5 The helper of the acceptance harness

Written by the acceptance test author in a new file `tests/acceptance/src/ui.rs`. `tests/acceptance/src/lib.rs` gets the two lines `mod ui;` and `pub use ui::{ServedUi, tcp_connect, tcp_request};`, and `tests/acceptance/Cargo.toml` gets `pero-dashboard = { workspace = true }` under `[dependencies]`. Nothing else of the harness changes.

```rust
/// `pero_dashboard::ui` on a thread of the test process.
pub struct ServedUi { /* private */ }

impl ServedUi {
    pub fn start(
        socket: &Path,
        port: u16,
        entropy: [u8; pero_dashboard::ENTROPY_BYTES],
        clock: ManualClock,
        limits: pero_dashboard::UiLimits,
    ) -> ServedUi;
    pub fn output(&self) -> String;
    pub fn link(&self) -> String;
    pub fn port(&self) -> u16;
    pub fn begin_stop(&self);
    pub fn ended(&self) -> Option<Result<(), String>>;
    pub fn stop(self) -> Result<(), String>;
    pub fn wait_end(self) -> Result<(), String>;
}

impl Drop for ServedUi { /* `begin_stop`, without waiting */ }

pub fn tcp_connect(port: u16) -> std::net::TcpStream;

pub fn tcp_request(
    port: u16,
    method: &str,
    target: &str,
    headers: &[(&str, &str)],
    body: &[u8],
) -> HttpAnswer;
```

- HU1. `start` starts a thread named `served-ui` with a Tokio `LocalRuntime` (current thread, the I/O driver on, the time driver off) and runs there `pero_dashboard::ui(UiArgs { port }, &Client::new(socket), Arc::new(clock), entropy, limits, shutdown, &mut out)`. `out` appends to a buffer that the test thread reads. `start` returns when the buffer holds a line feed or `ui` has returned, whichever comes first; it waits through `wait_for`. It does not panic when `ui` returned an error. A `ui` that used a timer of Tokio would panic on this runtime, which fails the test.
- HU2. `output` is everything written to `out` so far. It panics when that is not UTF-8.
- HU3. `link` is the text before the first line feed of `output`; it panics when there is none. `port` is the number between `http://127.0.0.1:` and the next `/` of `link`; it panics when the link has another form.
- HU4. `begin_stop` completes `shutdown`. It does not wait, and a second call does nothing.
- HU5. `ended` is `None` while `ui` has not returned. Afterwards it is `Some(Ok(()))`, or `Some(Err(text))` with the `Display` text of the `UiError` followed for each source by `: ` and its text. It panics when the thread ended with a panic.
- HU6. `stop` is `begin_stop`, then `wait_for` until `ended` is `Some`, then the join of the thread; it returns the result of `ended`. `wait_end` is the same without `begin_stop`.
- HU7. The `Drop` is `begin_stop` without waiting and without joining. It never blocks and never panics.
- HU8. `tcp_connect` is `TcpStream::connect((Ipv4Addr::LOCALHOST, port))` with a read timeout and a write timeout of `WATCHDOG`; it panics with a message when the connection fails.
- HU9. `tcp_request` takes a connection of `tcp_connect` and writes, with one `write_all` whose error it ignores: `<method> <target> HTTP/1.1\r\n`, every header of the caller as `<name>: <value>\r\n` in the caller's order, `Content-Length: <length of the body>\r\n`, `\r\n`, the body. It adds no `Host` and no other header. It then reads until the connection ends or a read fails with an error that is not the timeout; a timeout panics. It does not close its sending side before that. The bytes before the first empty line are the head: `status` from `HTTP/1.1 ` and three digits, `headers` with the names in lower case, in their order. Every byte after the empty line is `body`, whatever `content-length` says. It panics when no whole head came.
- HU10. The helper connects only to `127.0.0.1` and only to the port it is given. It looks up no name and binds nothing.

### 5.6 The exit of the command

`ui` returns `Ok(())` when `shutdown` has completed, and an `UiError` when it could not bind or could not write the link. It has no other end: it does not stop by itself, not after a time and not when the daemon is gone.

### 5.7 What 162 and 300 call

The call that 162-dashboard-wire-ui writes into `crates/pero/src/main.rs`, as a new variant of `Commands`, and that 300 keeps:

```rust
/// Serves the read-only dashboard on 127.0.0.1 and prints its link.
Ui(pero_dashboard::UiArgs),
```

```rust
let client = Client::new(socket);                       // the socket of the client settings, as for `run`
let mut entropy = [0_u8; pero_dashboard::ENTROPY_BYTES];
getrandom::fill(&mut entropy)?;                         // a failure is a failure of the command
pero_dashboard::ui(args, &client, clock, entropy, UiLimits::default(), shutdown, &mut out).await
```

`shutdown` completes at the termination signal and at the interrupt signal, as for the daemon; `out` is standard output. The exit codes are those of `CLAUDE.md`: 0 after a stop, 1 for an `UiError`, for a failure of the settings, of the clock or of `getrandom`, and 2 for a wrong usage. `pero ui` needs no other code. Standard output stays the one line of C3; the records of section 5.3 go to standard error through the logger of the binary, which writes `info` and above. No option opens a browser: the link would be an argument of a process (A7).

## 6. Behaviour

`K` is the link key and `S` the session key. A *whole* request is one whose head is read and whose body is read as B1 says.

### The command

- C1. `ui` binds one TCP listener to the address `127.0.0.1` and the port `args.port`. With the port 0 the system chooses a free port. It binds no other address, `::1` included, and looks up no name.
- C2. When the bind fails, `ui` returns `UiError::Bind` with `args.port` and the error of the system. It has written nothing to `out`.
- C3. After the bind `ui` writes exactly one line to `out` and flushes it: `http://127.0.0.1:<port>/<K>` and a line feed, with the port of the listener in decimal. The line is handed to `out` whole, with one call of `write_all`. It writes nothing else to `out`, ever. It then logs the `info` record of section 5.3 and, when the pages are not built, the `warn` record of the unbuilt pages.
- C4. When the write or the flush fails, `ui` closes the listener and returns `UiError::Output` with the error. No connection was accepted.
- C5. `ui` accepts no connection before the line is flushed. After that it serves until `shutdown` completes and returns `Ok(())` (Z2).
- C6. At its start `ui` opens no connection to the socket. It reads no file and no environment variable, starts no process, a browser included, and starts no thread.
- C7. `ui` uses `entropy` for `Keys::from_entropy` and for nothing else, and it asks for no other random value.
- C8. `UiArgs` parses `--port <PORT>` as a number from 0 to 65535, with the default 0. It has no other option and no positional argument.

### The keys

- K1. `Keys::from_entropy(e).link()` is the 32 lower-case hexadecimal digits of the bytes `e[0..16]`, and `session()` those of `e[16..32]`. For the bytes `0x00` to `0x1f` in order the link key is `000102030405060708090a0b0c0d0e0f` and the session key `101112131415161718191a1b1c1d1e1f`.
- K2. The `Debug` text of `Keys` holds neither key.
- K3. A key is compared with a path as bytes. Nothing is decoded and no case is folded: `%31` is not `1`, and `A` is not `a`. The comparison looks at every byte of the key, whatever the result so far. The code has that form: the lengths first, then one pass over all bytes that collects their differences, with no `==` of slices or of texts and no early return.
- K4. The link key is *unspent* when `ui` starts and is spent by G5; it is never unspent again. The session key is valid from the start of `ui` until `ui` returns, whether the link was opened or not. Neither key has a time limit. An unopened link stays valid for as long as `ui` runs, and `ui` reads no clock for a key (assumption A3).
- K5. The keys exist only in the memory of the process. The link key leaves it once, in the line of C3. The session key leaves it only in the `Location` header of G5. No key is written to a file, an environment variable, an argument of a process or a log record.

### The body of a request

- B1. Before the server sends any answer, it reads the body of the request: to its end, or until it has read more than `MAX_REQUEST_BYTES` bytes of it, whichever comes first. It does not answer earlier, also not when the head already decides the answer. A body may come with a `Content-Length` or chunked. The server keeps the bytes only of a request that F5 will forward; the bytes of every other body are dropped as they are read. Of a longer body the rest stays unread, and the connection is closed behind the answer.

### The gate

- G1. For a whole request the server makes the checks G2, G3 and G4 in this order and answers with the first that fails. A request whose target is not in origin form is refused like a wrong `Host`: the target of the request line must start with `/`, so `http://127.0.0.1/x`, `*` and the target of `CONNECT` are refused with `HOST_TEXT`.
- G2. The request has exactly one `Host` header, and its value is `127.0.0.1` or `localhost`, compared without regard to ASCII case, optionally followed by `:` and one to five ASCII digits. Every other request is answered with 403 and `HOST_TEXT`: no `Host`, two `Host` headers, another name, another address such as `[::1]` or `127.0.0.2`, a name with a dot at its end. The port is not compared with the port of the listener, so a browser that reaches the port through a forwarded port of another number is served.
- G3. The request has no `Origin` header, or exactly one whose value is `http://` followed by the value of its `Host` header, compared without regard to ASCII case. Every other request is answered with 403 and `ORIGIN_TEXT`: `null`, another scheme, another name, another port, two `Origin` headers.
- G4. The path of the target decides what the request is:
  - The path is `/` followed by `K`, and the target has no `?`: the *entry* (G5).
  - The path starts with `/`, `S` and `/`: the *session area*. `rest` is the path after these 34 bytes. The request is an API request when `rest` starts with `api/` (F1), and a page request otherwise (P1).
  - Anything else is answered with 403 and `KEY_TEXT`: `/`, `/favicon.ico`, `/<S>` without the second slash, `/<K>/`, `/<K>?x=1`, a key in upper case.
- G5. The entry:
  - While the link key is unspent, a request with the method `GET` spends it and is answered with 303, the header `Location: /<S>/` and an empty body. The location is this relative reference, with no scheme and no host.
  - While the link key is unspent, a request with another method is answered with 405, `Allow: GET` and `METHOD_TEXT`. The key stays unspent.
  - Once the link key is spent, every entry is answered with 403 and `KEY_TEXT`. The first such request is logged with the `warn` record of section 5.3, and no later one is.

  The key is spent when the server decides the answer of a whole request, whether or not the answer reaches the client. A request that never becomes whole spends nothing. Of any number of entries exactly one is answered with 303. A request that G2 or G3 refuses spends nothing.
- G6. The answer with `KEY_TEXT` does not depend on what was wrong with the key: no key, a wrong key, a key of another length, the spent link key, or the session key without its slash. Two requests that G4 or G5 refuses with `KEY_TEXT`, of the same HTTP version and neither with the method `HEAD`, get the same answer, byte for byte: the same status line, the same headers with the same values in the same order, and the same body. The answer to `HEAD` differs only as H3 says.

### Pages

- P1. A page request names the file of `page_files()` whose `path` equals `rest` byte for byte; an empty `rest` names `index.html`. Nothing is decoded and nothing is normalised: `index.html/`, `./index.html`, `%69ndex.html`, `INDEX.HTML` and a `rest` that starts with `/` name no file. No file is opened at run time.
- P2. A page request whose target has a `?` names no file.
- P3. A request that names no file is answered with 404 and `PAGE_TEXT`, whatever its method. There is no fallback to `index.html`.
- P4. A request with the method `GET` that names a file is answered with 200, the bytes of the file and its `content_type`.
- P5. A request with another method that names a file is answered with 405, `Allow: GET` and `METHOD_TEXT`. `HEAD` is such a method.
- P6. When the pages are not built, `page_files()` is the one file of E5, so `/<S>/` is the page that says so.

### Forwarding

- F1. For an API request, `target` is the target of the request, its path and its query, without its first 37 bytes `/<S>/api`. `/<S>/api/v1/run_list` gives `/v1/run_list`.
- F2. `route(method, target)` is called. An error is answered with `encode_error`; with the status 405 the answer has `Allow: POST`. The message of `route` quotes `target`, which holds no key.
- F3. When the command is not read-only, the answer is `forbidden` with the message of section 5.2. Nothing is sent to the daemon, and nothing is asked of it: the rule holds for every caller, whatever level the user of `pero ui` has.
- F4. When the body has more than `MAX_REQUEST_BYTES` bytes, the answer is `too_large` with the message of section 5.2, and nothing is sent to the daemon. A body of exactly `MAX_REQUEST_BYTES` bytes is forwarded whole.
- F5. Otherwise `client.post(target, body)` is called once. That is one new connection to the socket, and what the daemon receives is what `Client::post` sends: `POST`, the target, the three headers of the client and the body, byte for byte. Nothing else of the browser's request reaches the daemon: no `Host`, no `Origin`, no `Cookie`, no `Authorization`, no `Content-Type`, no `User-Agent`, and nothing that names the peer of the TCP connection.
- F6. An answer with a status from 200 to 599 is sent with that status and that body, unchanged, and with `Content-Type: application/json`. An error of the daemon passes like every other answer. The server does not read the body and does not limit its size.
- F7. An answer with any other status is not sent: the answer is `internal` with the message of section 5.2, which is logged at the level `warn`. Of such statuses `hyper` hands on those from 600 to 999; an answer whose status line it does not read is an error of F8.
- F8. When `post` returns an error, the answer is `unavailable` with the message of section 5.2. `ui` goes on. It keeps nothing about the daemon: the next request opens a new connection, nothing is tried twice and nothing is cached.
- F9. The order of F2, F3, F4 and F5 is the order in which a failure decides the answer: a state-changing command with too long a body is `forbidden`, and an unknown path with any method and any body is `unknown_command`.
- F10. The server looks at no header of a request other than `Host` and `Origin`. The `Content-Type` of a request is not checked.

### The headers of an answer

- H1. Every answer of section 5.2 has `Content-Type`, a `Content-Length` that is the length of its body, and exactly these four headers, once each:
  - `Cache-Control: no-store`
  - `X-Content-Type-Options: nosniff`
  - `Referrer-Policy: same-origin`
  - `Content-Security-Policy: default-src 'self'; img-src 'self' data:; font-src 'self' data:; style-src 'self' 'unsafe-inline'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'`
- H2. No answer has `Set-Cookie`, a header whose name starts with `Access-Control-`, `Date`, `ETag`, `Last-Modified` or `Server`, and only the entry has `Location`. A preflight request, `OPTIONS` with `Access-Control-Request-Method`, is a request like every other and gets what the rules above give it.
- H3. The answer to a request with the method `HEAD` has the headers of its answer and, as HTTP says, no body.
- H4. `hyper` gets no timer, so nothing in the server reads the system time.

### Requests that are not HTTP

- M1. What `hyper` does not read as an HTTP/1 request never reaches the gate: a broken request line, a head of more than `MAX_HEAD_BYTES` bytes or more than 100 headers, a `Content-Length` that is no number. `hyper` answers such bytes with a status of its own and an empty body, without the headers of H1, or closes the connection.
- M2. A body that ends before the length that its head gives is no request: the connection is closed without an answer, nothing is forwarded and no key is spent.
- M3. A connection that is closed without a byte is nothing: no answer, and no log record above `debug`.
- M4. No bytes that a peer sends make the server panic or end `ui`.

### Connections

- N1. A connection carries one request. The server writes one answer and closes the connection; the answer to an HTTP/1.1 request says so with `Connection: close`. Bytes that follow the request are not looked at.
- N2. Every connection is served by a task of its own on the runtime of `ui`. Connections do not wait for each other: while a call of `post` has not returned, other connections are accepted, read and answered.
- N3. When a client closes its connection, or only its sending side, before the answer is written, the connection ends without an answer, and a call of `post` that has not returned is dropped: `ui` closes its connection to the socket. So a client keeps its sending side open until it has the answer, as browsers do.
- N4. A connection is *open* from the moment it is accepted until it has ended. At most `limits.max_connections` connections are open, a limit of 0 being taken as 1. While that many are open, the server accepts none: further connections wait in the queue of the listener. When the number of open connections reaches the limit, the server logs the record of section 5.3; it does not log it again before the number has been at most half the limit, rounded down.
- N5. An open connection keeps at most the head of its request, at most `MAX_REQUEST_BYTES` bytes of its body and one answer.
- N6. The server never changes the protocol of a connection. A request with `Connection: Upgrade` and `Upgrade: websocket` is a request like every other, answered by the rules above, and no answer has the status 101.

### Time

- T1. When a connection is accepted, the server reads the clock once: `a`. Until the request of the connection is whole, it holds one sleep, `sleep_until(a + limits.request_timeout)`. When the sleep completes first, the connection is closed without an answer.
- T2. When the request is whole, the sleep of T1 is dropped, before `post` is called and before an answer is handed on.
- T3. While `post` runs, the server holds no sleep for the connection.
- T4. When the answer of a connection is ready, the server reads the clock once: `r`. Until the connection has ended, it holds one sleep, `sleep_until(r + limits.answer_timeout)`. When the sleep completes first, the connection is closed, whatever part of the answer was written.
- T5. So the sleeps that the server holds are exactly these: one for every connection whose request is not whole, one for every connection whose answer is ready and that has not ended, and the one of X2.

### Errors of accept

- X1. An error of `accept` does not end `ui`. The first error after a successful `accept`, or after the start, is logged with the record of section 5.3; further errors in a row are not logged.
- X2. After an error the server reads the clock once, `f`, and does not call `accept` again until one of its open connections has ended or the sleep `sleep_until(f + ACCEPT_PAUSE)` has completed, whichever comes first.

### The stop

- Z1. `ui` looks at `shutdown` before it accepts the first connection and before every wait. When `shutdown` is complete at the call, `ui` binds, writes the line of C3, accepts no connection and returns `Ok(())`.
- Z2. When `shutdown` completes, the server accepts nothing more, closes every connection at once, whatever it was doing, drops every call of `post` that has not returned, closes the listener and returns `Ok(())`. It waits for nothing.
- Z3. After `ui` has returned, it holds no task, no sleep and no connection, and the port is free: the system refuses a connection to it until another program binds it.

### Lightness and the log

- L1. A server with no open connection and no error of `accept` waiting holds no sleep of the clock and does no work: it is one task that waits for a connection or for `shutdown`.
- L2. The server starts no thread and no process, opens no file and looks up no name.
- L3. A process that never calls `ui` pays nothing for this crate at run time beyond the table of the pages: the bytes of the pages are constant data that nothing reads, and the crate has no value that is built before `ui` is called. The table has at most 256 entries, which hold addresses; a position-independent executable fills those in when the process starts, so they are memory of every `pero` process, about 12 KiB at the limit.
- L4. No log record holds a key, a request target, a value of a header or a byte of a body.

### The embedding

`pages` is the folder `crates/pero-dashboard/pages`.

- E1. `crates/pero-dashboard/build.rs` has no dependency. It asks Cargo to run it again when `build.rs`, the file of its rules or the folder `pages` changes, and for nothing else. It never starts Bun, never opens a network connection and never writes outside the output folder that Cargo gives it.
- E2. The pages are *built* when `pages/dist/index.html` is a regular file or a symbolic link to one, which is what `test -f` says and what the line of section 9 asks. E4 then refuses the link.
- E3. When the pages are built, `page_files()` has one entry for every regular file below `pages/dist`, at any depth, whose path has no part that starts with `.`: `path` is the path below `pages/dist` with `/` between its parts, `bytes` is the content of the file at build time, and `content_type` follows from section 5.4. The entries are sorted by the bytes of `path`, ascending. Folders give no entry. `pages_built()` is true.
- E4. When the pages are built, the build of the crate fails with one line that Cargo reports and that names the path below `pages`, when below `pages/dist` and outside the parts that start with `.`:
  - an entry is neither a regular file nor a folder; a symbolic link is such an entry and is not followed;
  - a name is not UTF-8;
  - a path holds a character other than an ASCII letter, an ASCII digit, `.`, `-`, `_` and the `/` between its parts;
  - the first part of a path is `api`;
  - there are more than `MAX_PAGE_FILES` files;
  - the files have more than `MAX_PAGES_BYTES` bytes together.

  The build script reports through Cargo and not on standard error. For the first fault that it finds it prints the one line `cargo::error=the dashboard pages cannot be embedded: <reason>` on its standard output and ends; Cargo then shows `error: pero-dashboard@<version>: the dashboard pages cannot be embedded: <reason>` and fails the build. The reason names the path below `pages`, or for the two limits the folder `dist` and the limit. A build script speaks to Cargo with `println!`, which the lints of the workspace accept in a build script, while they refuse `eprintln!` and `unwrap` there. A folder or a file that cannot be read fails the build in the same way, with the path and the error of the system.
- E5. When the pages are not built, `page_files()` has exactly one entry: the path `index.html`, the content type `text/html; charset=utf-8` and the bytes of `pages/not-built.html`. `pages_built()` is false. Whatever else `pages/dist` holds is ignored. The build needs neither Bun nor `node_modules`: `cargo build`, `cargo clippy` and `cargo test` of the workspace work in a checkout in which the dashboard was never built.
- E6. The rules of E2 to E5 are one function that the build script and the unit tests of the crate both call, with the folder as its argument.
- E7. `pages_built()` and `page_files()` return constants. `bytes` borrows from the constant data of the binary, and an answer with a page copies no byte of it.
- E8. `pages/not-built.html` is a whole HTML document of at most 2 048 bytes, in ASCII. It holds the sentence `The dashboard pages are not built into this binary.` and the two commands that build them, `bun install --frozen-lockfile` and `bun run build`, with the folder `crates/pero-dashboard/ui`. It has no `script` element, no `link` element, and no `src` or `href` attribute.
- E9. `ui/vite.config.ts` sets `base` to `./`, `build.outDir` to `../pages/dist` and `build.emptyOutDir` to `true`, as in section 5.4. So every address that the built `index.html` holds is relative and resolves below `/<S>/`. Nothing else of the UI project changes: not `package.json`, not `bun.lock`, not `index.html`, not `src/`.

## 7. Examples

With the entropy `0x00` to `0x1f` and the port 49200, which stands for whatever the system chose.

The line on `out`:

```
http://127.0.0.1:49200/000102030405060708090a0b0c0d0e0f
```

The entry. The order of the headers is not fixed.

```
GET /000102030405060708090a0b0c0d0e0f HTTP/1.1
Host: 127.0.0.1:49200

HTTP/1.1 303 See Other
location: /101112131415161718191a1b1c1d1e1f/
content-type: text/plain; charset=utf-8
content-length: 0
cache-control: no-store
x-content-type-options: nosniff
referrer-policy: same-origin
content-security-policy: default-src 'self'; img-src 'self' data:; font-src 'self' data:; style-src 'self' 'unsafe-inline'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'
connection: close
```

A request of the page to the API, and what the daemon receives for it:

```
POST /101112131415161718191a1b1c1d1e1f/api/v1/run_list HTTP/1.1
Host: 127.0.0.1:49200
Origin: http://127.0.0.1:49200
Content-Type: application/json
Content-Length: 16

{"space":"demo"}
```

```
POST /v1/run_list HTTP/1.1
host: pero
content-type: application/json
content-length: 16

{"space":"demo"}
```

A state-changing command:

```
POST /101112131415161718191a1b1c1d1e1f/api/v1/run_start HTTP/1.1
Host: 127.0.0.1:49200

HTTP/1.1 403 Forbidden
content-type: application/json
…
{"error":{"code":"forbidden","message":"the dashboard is read-only: it does not call run_start"}}
```

The same link a second time, and any address without a key:

```
HTTP/1.1 403 Forbidden
content-type: text/plain; charset=utf-8
…
this link is not valid or was already opened: a link of pero ui opens once. If you are opening it for the first time, someone else opened it before you and reads the dashboard with your rights. Stop the running pero ui, then start it again for a new link
```

## 8. Dependencies

`pero-dashboard` gets these, all from `[workspace.dependencies]`, so no new package enters the lock file:

| Crate | Features | Why |
| --- | --- | --- |
| `bytes` | | The body of an answer, with a page as static bytes |
| `clap` | | `UiArgs` |
| `http-body-util` | | The body of an answer and the reading of a request body |
| `hyper` | `server` | The local server (`CLAUDE.md`, “HTTP”) |
| `hyper-util` | | The Tokio adapter of a connection |
| `log` | | The records of section 5.3 |
| `pero-api` | | `client::Client` |
| `pero-contracts` | | `route`, the error format, the clock |
| `thiserror` | | `UiError` |
| `tokio` | `rt`, `net`, `macros`, and `sync` if the code uses it | The listener and the tasks |

Development dependencies: `tempfile`, for the folders of the unit tests. No build dependency: `build.rs` uses `std` only.

`tests/acceptance` gets `pero-dashboard` (section 5.5).

`Cargo.lock` changes only in the dependency lists of `pero-dashboard` and `pero-acceptance`.

## 9. Files this task may touch

The developer:

- `crates/pero-dashboard/Cargo.toml`, `crates/pero-dashboard/build.rs`, `crates/pero-dashboard/src/**`, `crates/pero-dashboard/pages/not-built.html`, `crates/pero-dashboard/ui/vite.config.ts`.
- `scripts/check.sh`: the one line below, and nothing else of it.
- `Cargo.lock`, as section 8 says.
- `tasks/160-dashboard-ui-command/notes.md`.

The acceptance test author:

- `tests/acceptance/src/ui.rs` (new), the two lines of `tests/acceptance/src/lib.rs`, the one line of `tests/acceptance/Cargo.toml`, and `tests/acceptance/tests/dashboard_ui/**` (new).

Nothing else. In particular not `crates/pero`, not `crates/pero-api`, not `crates/pero-contracts`, not `.github/`, not `.gitignore`, and nothing else of `crates/pero-dashboard/ui`.

So outside `crates/pero-dashboard` and `tests/acceptance` the pull request changes three things: the line of `scripts/check.sh`, the dependency lists of `Cargo.lock`, and the documents of the task, which are `tasks/160-dashboard-ui-command/` and its section of `docs/open-questions.md`. The line is the only change to a file of the setup of the loop.

### The line of `scripts/check.sh`

The main session owns the check command (`CLAUDE.md`, “Main session and the board”) and decided this for the task: the built pages are demanded in the check, by one line of the script; the line is part of this task's pull request; the developer commits it, and the code reviewer checks it (test case 86). The person may confirm or change the decision (`docs/open-questions.md`).

The line, byte for byte, without indentation:

```bash
test -f crates/pero-dashboard/pages/dist/index.html || { echo "scripts/check.sh: the dashboard build wrote no crates/pero-dashboard/pages/dist/index.html for the Rust build to embed" >&2; exit 1; }
```

Its place is the new line 23 of the script: directly below `(cd "$ui" && bun run check)`, which is line 22 today, and above the empty line that precedes `step "rust: formatting"`. That part of the script then reads:

```bash
step "dashboard: linter, types, tests and build"
(cd "$ui" && bun run check)
test -f crates/pero-dashboard/pages/dist/index.html || { … }

step "rust: formatting"
```

- SC1. When the dashboard build has left no `crates/pero-dashboard/pages/dist/index.html`, the script writes the one line `scripts/check.sh: the dashboard build wrote no crates/pero-dashboard/pages/dist/index.html for the Rust build to embed` to standard error and ends with the exit code 1, before any cargo step. Otherwise the line does nothing.
- SC2. No other line of the script changes. The script already works from the root of the repository, so the path needs no prefix.
- SC3. The line arrives in the same pull request as the settings of E9. With the old setting the build writes to `ui/dist`, and the line would stop every check.

Why it is needed: without the built pages the Rust build embeds the page of E5, and every test passes. The line is what makes a check red in which the dashboard build wrote somewhere else. With it the chain is closed: the dashboard build wrote where the Rust build reads (SC1), the build script embedded what is there (case 19 compares the table with the folder), and the cases looked at the built pages (cases 19 to 21).

### CI

Both workflows of GitHub Actions, `.github/workflows/check.yml` and `.github/workflows/check-macos.yml`, install Bun and then run `scripts/check.sh` as their last step. So the line runs there as a part of the script, and no workflow file changes. The cache of the Rust build that the workflows use keeps `target/` and not `pages/dist`: every run builds the pages anew, before the line.

### Outside the check

- `cargo build`, `cargo clippy` and `cargo test` of the workspace work in every checkout, with the dashboard built or not (E5). No test case is expected to fail in either state: the acceptance cases assert the state that they find (cases 19, 20 and 47).
- Every `vite build` rewrites the files of `pages/dist`, so every run of the check compiles `pero-dashboard` and what depends on it once more. Design review 1 measured about five seconds for that, nearly all of it the linking of the acceptance targets.
- `.gitignore` needs no change: its rule `dist` already ignores `pages/dist`, and `pages/not-built.html` is not ignored.

## 10. Size

One pull request. The estimate: about 1 100 lines of product code with the build script, 600 of unit tests, 250 of the harness helper and 1 800 of acceptance tests, which is the size of 150.

## 11. Split

None.

If a reviewer finds the task too large, the cut that costs least is the embedding: the statements E1 to E9 with their cases would become a task “`pero-dashboard`: embed the built pages”, which depends on this one, and this task would serve the one page of E5 only. The design does not propose it: the server and the table are tested together by the same cases.

Not a split: the wiring of the command into the binary is a task of its own on the board, 162-dashboard-wire-ui, in the crate `pero`. It depends on this task only, 161 does not wait for it, and 300 takes its result over. It adds the variant of section 5.7, and it is what lets a person, and a real browser, meet `pero ui` before 300.

## 12. Notes for other tasks

For 161-dashboard-pages:

- The build writes to `../pages/dist` with `base: "./"`. Every address in the pages must be relative. An address that starts with `/` lacks the key and is answered with 403.
- A view of the application lives in the fragment of the address (`#/runs/…`), not in the path: a path that is no embedded file is 404 (P3).
- The API is called with a relative address and `POST`: `fetch("api/v1/<name>", { method: "POST", body })`, in the default mode of `fetch`. Only the read-only commands pass.
- Three answers need a place in the pages: `unavailable` (the daemon is not there), `forbidden` (the level of the user, from the daemon), and a 403 with a text body and not JSON, which means that `pero ui` was restarted and this address is dead.
- The policy of H1 allows scripts, styles, images and fonts of the pages themselves, inline styles, and images and fonts as `data:`. It allows no inline script, no `eval`, no frame and nothing of another origin. A change of the policy is a change of this specification.
- A browser asks for `/favicon.ico` by itself and gets 403. An element `<link rel="icon" href="data:,">` keeps it from asking; test case 20 lets such an address pass.
- Nothing secret belongs into `localStorage`: it is kept per origin, and the next program on the same port reads it.
- The pages have at most 256 files and 2 MiB (E4).
- No test of this task uses a browser.
- No query on the address of a page either (P2): a view and its parameters live in the fragment.
- The names of the built files hold ASCII letters, digits, `.`, `-` and `_` only; a part that starts with `.` is not embedded; nothing at the top is named `api` (E3, E4). A name such as `logo@2x.png` fails the Rust build.
- A content type outside the table of section 5.4 is `application/octet-stream`. A new row is a change of this specification and of a frozen case.
- Every file is answered with `no-store` and the policy of H1, which also means: no WebAssembly, and no worker from a `blob:` address. Never add a report address to the policy: a report carries the address of the document, and with it the session key.
- Give up on a request that the page no longer needs: closing the connection frees it (N3), and a forward has no time limit of its own (T3). At most 32 connections are open for all tabs together, with one request each.
- Register no service worker and keep nothing in the storage of the browser: the origin is a port, and ports pass from program to program.
- Show log text as text. The page never puts its own address into anything that it sends or shows.
- To work on the pages with the development server of Vite against a running `pero ui`, the proxy of that server must drop the `Origin` header or set it to the address of `pero ui`: G3 refuses the origin of the development server. That needs `pero ui` as a command, which is 162.
- The cookies that other local servers set for `127.0.0.1` count against the 16 384 bytes of a request head (M1).
- No browser has met the gate yet: the checks of `Host` and `Origin` were tried with written requests only. The first look needs `pero ui` as a command, which is 162. What to look at is listed in `docs/open-questions.md`, section `160-dashboard-ui-command`, “One look in a browser”.

For 162-dashboard-wire-ui and 300-assembly: section 5.7. Also: `crates/pero/Cargo.toml` gets `pero-dashboard` and `getrandom`; the tests of the binary are the help text that lists `ui`, the line on standard output, the exit code 0 and the closed port after a termination signal, and the exit code 1 with one line on standard error when the port is taken. The logger of the binary writes `info` and above to standard error, so the records of section 5.3 appear next to the link; standard output stays the one line. No option opens a browser (A7). A binary for release is built after the dashboard and must not hold the page of E5: `pero_dashboard::pages_built()` lets a test of the release say so, and the line of section 9 says it for the check.

For 301-failure-and-budget-tests: the test of the idle memory runs against a binary that holds the built pages, and asserts that it does (`pages_built()`). On Linux it reads `/proc/<pid>/smaps` of the idle daemon and asserts that, of the read-only mapping of the executable, at least the size of the pages less a small margin is not resident. Without that assertion 2 MiB disappear in the slack of a budget of 30 MB, and the test shows nothing about the pages.

For the second wave:

- A remote daemon “with a token”: `ui` uses nothing of the client but `post`. A client of a network port is an addition to `pero-api`, and `ui` then takes either.
- The editor and the chat: the rule of F3 is one check on `read_only`. A wave that lets the dashboard change something replaces it by a rule per command.
- A listener on another address: `UiArgs` gets an option, and the `Host` check of G2 gets the names that the option allows.

For the contracts owner: nothing is asked. The read-only rule follows `CommandInfo::read_only`, so a new command needs no change here. One thing to know: `READ_ONLY = true` now also means “reachable through the dashboard by whoever holds a session key, with the level of the user who ran `pero ui`”. A command that reads something more sensitive than today's nine needs a thought here before it is marked.

## 13. Assumptions

The concept does not decide these. Each is also in `docs/open-questions.md`, section `160-dashboard-ui-command`.

- A1. “One-time key” is read literally: the link works once (D4, G5). For the person; the design reviewer leans to keeping it.
- A2. After the link, a request is allowed by a session key in its path, and not by a cookie (D4). For the person; the design reviewer leans to keeping it.
- A3. A key has 128 bits and is written as 32 hexadecimal digits; `ui` takes 32 random bytes. Neither key has a time limit: the link key lives until it is opened or `ui` returns, the session key until `ui` returns (K4). So a link that nobody opened does not expire while the command runs. For the person: whether it should.
- A4. “Serves nothing” is the status 403 with a fixed text: one text for each check of the gate, and one and the same answer for every failure of the key check (D5, G6).
- A5. The accepted `Host` names are `127.0.0.1` and `localhost` with any port, and the accepted `Origin` is none or `http://` and the `Host` (G2, G3). So a browser on another machine reaches the dashboard only through a forwarded port, such as `ssh -L`. For the person; the design reviewer leans to keeping it.
- A6. The port is chosen by the system unless `--port` names one; the address is the IPv4 loopback address only; the link names `127.0.0.1` (C1, C3).
- A7. `ui` opens no browser, and the link is the only thing on the output (C3, C6).
- A8. `ui` does not look for the daemon at its start and answers `unavailable` while the daemon is absent (F8).
- A9. One request per connection, 32 open connections, 30 seconds for a request and 30 seconds for taking an answer, no limit while the daemon works (N1, N4, T1 to T4).
- A10. A stop drops what is in flight (Z2).
- A11. The four headers of H1, and no `Date`.
- A12. The pages are embedded as they are, uncompressed, by a build script, from `pages/dist`; a binary built without them serves a page that says so, and the build does not fail (E1 to E5).
- A13. The pages have at most 256 files and 2 MiB (E4). For the person; the design reviewer leans to keeping it.
- A14. A page is an exact path, read with `GET` only; an unknown path is 404 (P1 to P5).
- A15. The content types of section 5.4.
- A16. `secret_names` and `space_vars` are read-only commands of the contracts, so they pass (D7). They return names and settings, never a secret value.
- A17. This task does not wire the command into the binary (D1). The main session has put the wiring on the board as 162-dashboard-wire-ui; the person may strike that task, and 300 then wires the command.
- A18. Withdrawn in iteration 2: no case fails by intent. That the pages are built is demanded by one line of `scripts/check.sh` (section 9), which is a decision of the main session. For the person to confirm or change.
