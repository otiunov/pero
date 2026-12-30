Verdict: changes requested

# 160-dashboard-ui-command: design review 1

Reviewed: `spec.md`, `test-cases.md` and `notes.md` of commit 986b077, and the section `160-dashboard-ui-command` of `docs/open-questions.md`. Read against: `CLAUDE.md`; the concept, “API and MCP”, “Access”, “Access to spaces”, “UI” and the build plan; `docs/later.md` for the network port, tokens, the chat and the editor; the specifications of 013 (section 11), 016 (section 11), 020, 140 and 150 (section 12); `crates/pero-api` (the client, the server), `pero_contracts::api` (`route`, `COMMANDS`, the codec), `crates/pero-dashboard` with `ui/`, `tests/acceptance/src`, `scripts/check.sh`, `.github/workflows/`.

The gate, the read-only rule and the forwarding are sound: I found no way through the local port that the design does not name, and no contradiction with the concept or with a rule of `CLAUDE.md`. Two findings block, both P2, and both are about what a person or a session is told at the wrong moment: a test run that is red by intent (finding 1), and a refusal text that misleads the one reader it is written for (finding 2). Each has an exact closing condition. Sixteen minor findings, all P3, follow for the backlog.

Names in this file: a letter with a number, such as F2, P2, M3 or E5, is always a statement of the specification; A1 to A18 are its assumptions. The findings of this review are “finding 1”, “finding 2” and “minor 1” to “minor 16”.

Section 8 says what I ran and what I could not run. Nothing here was run on Linux, with Bun or Vite, or in a browser.

## 1. Blocking findings

### Finding 1. P2. Two acceptance cases fail by intent wherever the dashboard was not built

References: `spec.md`, section 9 (“Two things follow from the design”, second point), E5, A18; `test-cases.md`, “Safety and waiting” (sixth point), cases 19, 20 and 85. `CLAUDE.md`, “Commands” (`cargo test --workspace` is a listed command) and “Tests” (“A failed integration test is a P0 or P1 finding”; “If a failure comes from already merged code of another task, a separate top-priority fix task is opened and the current task waits for it”).

What is wrong. `pages/dist` is ignored by git, so every new worktree of every later task starts without it, and there `cargo test --workspace` is red in a crate that the task does not own. The rules of the loop make a red test expensive: a session that follows them reports a finding or opens a fix task; a session that has learnt that these two are “by intent” has learnt to read past a red run, which is how the third failure is missed. The remedy that the failing line names needs Bun and its packages, which a role session may not have and may not be allowed to fetch (this review was not). The specification also contradicts itself: E5 says that `cargo test` of the workspace works in such a checkout, and section 9 says that two cases fail there.

The alternatives, weighed against the rule that a case which cannot run fails where it must run and does not pass silently:

- The designer's way keeps the rule by making the cases fail everywhere, also where they need not run. The built pages must be demanded in one place, the check, which builds them first, and nowhere else.
- A case that returns early when the pages are absent passes silently. Rejected, as the designer rejected it.
- Cases that assert, in either state, what the specification says of that state do not pass silently: the unbuilt state has statements of its own (E5, P6, E8), and today no automatic case holds them for the real checkout (case 85 is a one-time command that “no later role repeats”). What then remains is the question that the designer's cases really answer, “did the Vite build write where the Rust build reads”, and that question belongs to the check.

What closes it. All four:

1. No case of `test-cases.md` is expected to fail in a checkout in which E5 says the workspace builds. The second point of section 9, A18 with its entry in `docs/open-questions.md`, the sentence of “Safety and waiting” and case 85 go or say the new rule. E5 stays as it is.
2. Case 19 states one thing for both states: `pages_built()` is true exactly when `crates/pero-dashboard/pages/dist/index.html` is a regular file when the test runs (the rule of E2), and `page_files()` is what E3 or E5 gives for the folder as the test finds it: the files of `dist`, or the one entry `index.html` with the bytes of `pages/not-built.html`. The rest of the case (the order, the limits, the content types) holds in both states. So E5 and P6 get an acceptance case, and a build script that missed a change of the folder is caught in both directions.
3. Case 20 states for both states that every `src` or `href` value of `INDEX` is relative and served. The clauses “there is at least one value, and one ends with `.js`” hold when `pages_built()` is true. Of the page of E8 the statement holds with no value, which case 70 already says.
4. The specification says where the built state is demanded, and by what. My preference is one line in `scripts/check.sh`, after the dashboard build and before the first cargo step, that fails when `crates/pero-dashboard/pages/dist/index.html` is missing, with a message that names the folder. With point 2 that closes the chain: Vite wrote there, the build script embedded it, the cases looked at the built pages. The line has to arrive in the same pull request as the Vite setting, or the check is red in between; section 9 then lists `scripts/check.sh` for that one line, and who commits it is for the main session, which owns the check command. Equally acceptable: an environment variable that the script exports and that makes cases 19 and 20 fail when the pages are not built. If the main session wants no change of the script at all, the same demand can sit in the cases without it: where `crates/pero-dashboard/ui/node_modules` exists, which the check creates before every cargo step, the pages must be built, and the cases fail with the designer's line. I rank that third, because the tie to a folder name is implicit.

### Finding 2. P2. The refusal text does not tell the user whose link was taken what happened

References: `spec.md`, section 5.2 (`KEY_TEXT`), section 3 (“What the key protects”, fourth row), G5, C3, section 5.3, A1. The concept, “Access to spaces”: “Without the key its local port serves nothing, so another user on the same machine cannot act through it.”

What is wrong. The design names one way in that the key does not close: a user who reads the link from the process list before the browser has asked for it wins the session, and the browser of the rightful user, whose request arrives a moment later, gets the 403. That text is the only sign the rightful user ever gets: `ui` writes nothing more to its output (C3) and logs such a request at `debug` only. The text says “if you did not open the link yourself, stop the running pero ui first”. The reader it is meant for did open the link themselves, a second ago, so they read the condition as false and the instruction as not for them. The likely next step is a second `pero ui` in another terminal, with the first one left running for whoever took the session. The text is frozen by every case that names it, so correcting it later is a change of frozen tests.

What closes it. `KEY_TEXT`, with the example of section 7 and the fourth row of the table, is worded so that it (1) says that a link opens once, (2) tells a reader who is opening the link for the first time that somebody else opened it before them and reads the dashboard with their rights, and (3) gives the instruction to stop the running `pero ui` without a condition that this reader takes as false. It stays one fixed line of ASCII for every request that fails the key check. A wording that would do:

`this link is not valid or was already opened: a link of pero ui opens once. If you are opening it for the first time, someone else opened it before you and reads the dashboard with your rights. Stop the running pero ui, then start it again for a new link`

Minor 1 is the other half of the same matter and does not block.

## 2. Minor findings (P3, backlog)

- **Minor 1. The terminal says nothing when the spent link is asked for again** (G5, section 5.3, C3; the concept, “Access to spaces”). Only a holder of the link key can make that request, so it is either the user a second time or two parties, and it costs one record: a `warn`, written the first time only, that holds no key, for example `the link of the dashboard was asked for again after it was opened; if you opened it once, stop this command`. In the case of finding 2 it appears in the terminal at the moment the rightful user is refused. The `info` record of C3 could also say that the link opens once.
- **Minor 2. The link key never expires** (K4, A3; the concept, “Access to spaces”, “one-time key”). A link that was printed and never opened stays valid for as long as the command runs, in the scrollback and in whatever recorded the output. A limit needs no sleep: read the clock at the entry and refuse after, say, ten minutes, which keeps L1. For the person, with A1.
- **Minor 3. Two limits are missing from “What the key protects”** (section 3, G2, C8; the concept, “UI”, “on localhost only”). A fixed `--port` makes the origin predictable: what an earlier program on that port left in the browser for `http://127.0.0.1:<port>`, a service worker above all, runs inside the dashboard's origin and sees both keys, and no header of `pero ui` can prevent it. The port that the system chooses is the defence, and the help text of `--port` can say so. And `localhost` is accepted as a name while only `127.0.0.1` is bound, so under that name a browser may reach another program on `[::1]:<port>` as the same origin; the printed link names the address, which is right.
- **Minor 4. No case sends a WebSocket handshake** (G3, F2, F10). My probe (section 8) shows that `hyper`, with the settings of the specification, hands a `GET` with `Connection: Upgrade` and `Upgrade: websocket` to the service as a plain request and never answers 101, so G3 refuses it by its `Origin`, and on an API path `route` answers 405. One acceptance case would freeze that: a foreign `Origin` gives `ORIGIN_TEXT`, the own origin on `/<S>/api/v1/run_list` gives the 405 of `route`, and no answer starts with `HTTP/1.1 101`.
- **Minor 5. The table of content types is frozen with gaps** (section 5.4, cases 19 and 65; `CLAUDE.md`, “Tests”, the freeze). `jpg`, `jpeg`, `gif`, `webp`, `woff`, `ttf`, `wasm` and `webmanifest` are `application/octet-stream` today, and a new row after the freeze is a change of frozen tests for 161. Adding them now costs nothing.
- **Minor 6. Unit case 60 races for a port** (C4; `CLAUDE.md`, “Tests”, a flaky test). It looks for a free port, lets it go and expects `UiError::Output`, without the retries of case 2, and then binds the port itself. With the port 0 and a writer that keeps what it refuses, the test reads the port from the refused line and uses the “port is gone” convention; no race is left.
- **Minor 7. Case 82 expects that `ui/dist` does not exist** (E9; `CLAUDE.md`, “Cleanup”). In a checkout where the check ran before the Vite setting changed, the folder exists and nobody may remove it. Expect that the build wrote nothing there, or drop the clause.
- **Minor 8. E4 asks for “a line on standard error”, and the lints forbid the obvious way** (E4; `CLAUDE.md`, “Output and log”). Probe: with `print_stdout`, `print_stderr` and `unwrap_used` at `deny`, clippy accepts `println!` in a build script and rejects `eprintln!` and `unwrap`. The script can print `cargo::error=<text>` or write to `std::io::stderr()`; the statement could say “Cargo reports a line that names the path”.
- **Minor 9. L3 says that a process which never calls `ui` “pays nothing”** (L3, D17; `CLAUDE.md`, “Lightness budget”). The bytes of the pages cost nothing resident. The table of at most 256 entries holds addresses, and in a position-independent executable on Linux those are filled in when the process starts, so its few pages (about 12 KiB at the limit) are private memory of every `pero` process, the wrapper included. Say “nothing beyond the table”.
- **Minor 10. Two log statements have no case** (C3, section 5.3, M3). The `warn` record of unbuilt pages is only read (case 92); with finding 1 closed, case 47 can assert that it is there exactly when `pages_built()` is false. The clause of M3, “no log record above `debug`”, has no case at all; give it to case 92.
- **Minor 11. F7 is covered by a unit case only** (case 64). `upstream` of the conventions can answer `HTTP/1.1 600 X` in an acceptance case as well. The designer's kind is acceptable.
- **Minor 12. Case 41 leans on a Linux number that nobody measured** (T4; `CLAUDE.md`, “Tests”: the Linux check is the required one). The 16 MiB answer is far above what a loopback connection takes here (637 988 bytes) and above the Linux defaults as I know them (4 MiB to send, 6 MiB to receive). The case fails and does not pass if that is wrong, which is right; the first Linux run is the push.
- **Minor 13. D5 speaks of “one fixed text”, and there are three 403 texts** (D5, section 5.2). Say one text per check; section 3.1 says why three are harmless.
- **Minor 14. A forward has no time limit** (T3, N4), so a daemon that accepts and never answers holds one of the 32 connections for every request of the page until the page gives up. Nothing to change here; 161 gives up on a request it no longer needs, and N3 then frees the connection.
- **Minor 15. `MAX_HEAD_BYTES` and cookies** (M1, section 5.1). A browser sends every cookie of `127.0.0.1`, set by any local server on any port, with every request to `pero ui`. Above 16 384 bytes `hyper` answers 431, and the dashboard is dead for that browser profile. The limit is the usual one; a line in the notes for 161 is enough.
- **Minor 16. What case 91 accepts as a comparison** (K3). `Keys` derives `PartialEq`; the gate must not use it, nor `==` on slices. Case 91 could name the form it accepts: the lengths compared first, then an OR over the XOR of all bytes.

## 3. The questions of the launch

### 3.1 Security of the local server

Whoever gets a request through the port acts with the level of the user who ran `pero ui`. Attacker by attacker:

| Attacker | What stops it | Held by |
| --- | --- | --- |
| Another local user, no key | G4: 403. A key has 128 bits from `getrandom`; the comparison has no early exit (K3) | Cases 6, 7, 69, 91 |
| The same, holding connections | N4 and T1 bound it to 32 connections of 30 seconds. It keeps the first user's dashboard from answering and reaches nothing of the daemon | Cases 39, 42; a named limit (A9) |
| The same, reading the link from the process list after it was opened | G5: the link key is spent. The session key is never an argument of a process (K5) | Cases 8, 10, 91 |
| The same, before the browser has used it | Nothing. They win the session and read as the first user until `pero ui` is stopped | Finding 2, minor 1 |
| A page of another site, plain request, no key | G4. No answer has a CORS header (H2), so nothing can be read either | Cases 6, 18, 24 |
| The same with a leaked session key, `POST` | G3: a browser sends `Origin` with every cross-site `POST`, a form post included (`null` at the least) | Case 16 |
| A forged `Host` | A browser cannot forge it. A program that can is the local user of the first rows | Case 13 |
| DNS rebinding, and the address `0.0.0.0` | G2: the browser sends the name it was given | Case 13 (`example.com:<p>`, `127.0.0.1.example.com`, `0.0.0.0:<p>`) |
| An image or script tag | A `GET` without a key is 403. With a leaked session key it gets the static files, which are public, and never an answer of the API: a command answers `POST` only, and a `GET` there is the 405 of `route` | Cases 6, 21, 26 (a) and (g) |
| A WebSocket attempt | Handed to the gate as a plain `GET` with its `Origin` (probe); G3 refuses it, and no answer is 101 | Case 16 for the `Origin`; no case with the handshake headers (minor 4) |
| A preflight | A request like every other; no `Access-Control-` header | Case 18 |
| A frame around the dashboard | `frame-ancestors 'none'` on every answer | Case 24 |
| A reader of the terminal scrollback | The link key is spent once opened. Never opened, it stays valid (minor 2) | Case 8 |
| A reader of the browser history | The session key is there until `pero ui` stops, in the profile of the same user. Accepted with A2 | None; a named limit |

**The order of the checks** is right, and for a reason that the specification could state: `Host` and `Origin` depend only on what the requester sent, and they are decided before a key is compared. So a request that a page of another site or a rebound name makes is refused in the same way whether or not it carries a valid key, and nothing it can measure depends on a key. In the other order the status alone would tell a rebinding page whether a key is right. A request that G2 or G3 refuses spends nothing (G5, case 11), which is also right.

**The 403 texts.** There are three, one per check, and the text does say which check failed. That tells an attacker nothing they did not send themselves. Among the requests that reach the key check, every failure has the same status, headers and bytes: no key, a wrong key, the spent link key, the session key without its slash, the link key with a query (case 6 compares the bodies). The answers that differ, 405 for the unspent link with another method and 404 or 405 below the session key, need the right key first. By timing: the body is read before every answer (B1), the comparison looks at every byte (K3), and the three refusals differ by a few comparisons of what the requester sent.

**The keys.** 128 bits each, the two halves of 32 bytes that the caller takes from `getrandom` and passes in (C7, section 5.7): long enough, independent, and fixed by tests. That the comparison takes constant time cannot be tested without measuring time, so reading it (case 91) next to the unit case of its results (case 69) is the right pair.

**Where the session key can leak.**

- The address bar and the history: yes, by design (A2), to the same user's browser profile and to whoever can see the screen; neither is of use from another machine.
- A `Referer` to an outside link: no, with `Referrer-Policy: same-origin`. A browser's default policy would send the origin without the path, so the key would not travel even without the header; the header also keeps the port to itself.
- An error page: no. Every text is fixed, the message of `route` quotes a target that has lost its key (case 26 looks), no answer reflects a request into HTML, and an answer of the API is `application/json` with `nosniff` whatever the daemon says (case 27).
- A log line: no (L4, case 47). The daemon's side: no (F5; case 27 looks at the bytes on the socket).
- A report address: the policy of H1 names none, and none should be added: a violation report carries the address of the document.
- The `Location` of the entry: to whoever spent the link key, which is the point.

**`Referrer-Policy: same-origin`.** I agree with the designer's reading, from the Fetch standard as I remember it, not fetched and not run in a browser: for a request whose method is neither `GET` nor `HEAD` and whose mode is not `cors`, `no-referrer` makes the browser send `Origin: null`, and `same-origin` does that only for a cross-origin request. A `fetch` in its default mode is `cors`, where the policy plays no part, so the calls that 161 is told to make would work under either; `same-origin` also keeps a same-origin request of another mode working, and what it gives up is nothing: the full address goes as `Referer` only to `pero ui` itself, which looks at two headers and logs none. The choice is sound. That no browser has seen the gate is a risk of the whole design and not of this header: see 3.8.

**A1: whoever opens the link first has the session.** For the user whose link was taken it means: their browser shows the 403 text, and nothing else happens anywhere. Another user reads, with their level in every space, the run lists, the runs, the step logs (masked), the workflow files, the secret names and the space variables, and can change nothing (D7). It lasts until `pero ui` stops. They notice only if the text tells them, which today it does not (finding 2). So yes, the design should say so in what it prints: in the text of the refusal (finding 2) and in the terminal (minor 1). The standard output should stay the one line.

### 3.2 Read-only, whatever the caller's level

- The list comes from the contract and cannot drift: F2 and F3 use `route` and `CommandInfo::read_only`, and nothing in `pero-dashboard` names a command. Case 25 walks `COMMANDS` and also names today's ten state-changing commands, so a flag that flips in the contracts fails a frozen case of this task. The count is right: nine of the nineteen are read-only.
- A new command is refused unless it is marked: `Command::READ_ONLY` has no default, so every command states it. A new command that is marked passes without any change here; that is the rule of 013, and it is a note for the contracts owner (section 7).
- Nothing but a command is forwarded. `route` accepts exactly `/v1/<name>` of the table, byte for byte, and only with `POST`, so a query, a second slash, another version and another method all end in `pero ui` (case 26); the target that reaches `Client::post` is therefore one of nine fixed texts.
- No header passes: `Client::post` builds its own request with `Host: pero`, `Content-Type` and `Content-Length` (case 27 counts them), and the server of 150 looks at no header and takes the caller from the peer of the connection alone (150, I1 and Q3). Each forward is a new connection with a length that the client computes, so nothing of one request can run into another.
- A16, `secret_names` and `space_vars`: agrees with the concept (“Through MCP an agent sees only the list of secret names”; space variables “are visible in the UI”).

### 3.3 The rules of `CLAUDE.md`

All kept: `hyper` 1 with HTTP/1 and no framework (section 8, D10); one thread, a task per connection, no `Send` asked (N2, HU1); every limit a sleep of the clock, `hyper` without a timer, and a test runtime without a time driver, on which a Tokio timer would panic (H4, HU1); the random value passed in (C7); the `clap` type and the async function with a writer, and the exit codes left to the binary (sections 5.1 and 5.7); no printing; typed errors with their sources; a thin client that reads no file (C6); no new package (section 8; `hyper` with `server` and `client` is already built for `pero-api`). Nothing of a later wave is built, and section 12 leaves the token, the other address and the rule per command open without building them.

The line of `CLAUDE.md` about the dashboard stays true as it stands: the project still lives in `crates/pero-dashboard/ui/`, `bun run check` there still runs the linter, the type check and the build, and the static files are still embedded in the binary. It does not say where the build writes, so moving the output to `crates/pero-dashboard/pages/dist` and tracking `pages/not-built.html` contradict nothing and need no change of that file. A person who wants it spelled out can add the folder to that line in a setup pull request; it is not required.

### 3.4 The lightness budget

- The binary grows by the size of the pages, uncompressed: at most 2 MiB by E4, about 200 KB today by the designer's estimate, which nobody has built.
- The idle memory of a daemon that never runs `pero ui`: the bytes are constant data of the executable, which both systems map from the file and count as resident only once a page of it is touched. The designer measured that on macOS. On Linux it holds by reasoning, with two small exceptions: when a neighbouring constant is read, Linux may map file pages that are already cached around it, up to 64 KiB by default, so the edges of the data can be counted; and the table of addresses is filled in at the start (minor 9). Both are bounded by kilobytes and not by the size of the pages. Not run on Linux.
- The start time does not change: nothing reads the pages at the start.
- The test that would show it belongs to 301: the idle-memory test runs against a binary that has the built pages, and asserts that it has; and on Linux it reads `/proc/<pid>/smaps` of the idle daemon and asserts that of the read-only mapping of the executable at least the size of the pages, less a small margin, is not resident. Without that assertion 2 MiB disappear in the slack of a 30 MB budget, and the test shows nothing.

### 3.5 The build

**(a) The two cases that fail by intent: P2.** It is finding 1.

**(b) Every run of the check recompiles `pero-dashboard` and what depends on it: P3, nothing to change.** Measured in this worktree (Apple silicon, load average about 4), on the three cargo steps of the check that compile:

| State | clippy | build | test, compiling only |
| --- | --- | --- | --- |
| Nothing changed | 0.31 s | 0.18 s | 0.15 s |
| `pero-dashboard` and the harness library stale, as after this task | 0.98 s | 0.49 s | 3.52 s |
| The binary stale as well, as after 300 | 0.85 s | 0.72 s | 3.35 s |
| Everything from nothing, for comparison | 6.09 s | 8.38 s | 14.41 s |

So about five seconds a run, nearly all of it the linking of the 27 acceptance targets, each of which depends on the harness library and so on `pero-dashboard`; it grows with the number of targets. I made the units stale by refreshing the dates of three tracked files, which changes no content (section 8). The run of the build script and the embedding of the pages are not in the numbers; both are small.

The build script cannot compare contents instead of dates. Probe (`target/dr1-160/cmp`): a script that copies a page into its output folder only when the bytes differ. After a change of the date alone Cargo ran the script, because Cargo decides by dates before the script runs; the script wrote nothing; and Cargo compiled the crate again all the same, because a script that ran makes its crate stale. The designer's prototype behaves alike. Only stable dates would help, that is a step of the UI build that writes only the files that changed, and five seconds do not earn it.

### 3.6 The acceptance harness

- The addition cannot break a merged target. No target defines or imports `ServedUi`, `tcp_connect`, `tcp_request` or a module `ui`, and none imports the harness with `*`. The new dependency turns on no feature that `pero-api` has not already turned on. Nothing that exists changes its behaviour.
- It changes how every target is built: each now builds the build script of `pero-dashboard` and is linked again when the pages change (3.5), and each fails to build if that script fails. Acceptable, and loud when it happens.
- The freeze: the files of this task under `tests/acceptance/` are `src/ui.rs`, the two lines of `src/lib.rs`, the one line of `Cargo.toml` and `tests/dashboard_ui/**`, as section 9 lists them.
- “Tests do not use the network”: the designer's reading agrees with the rule. Its purpose is that a test depends on nothing outside the machine and reaches no other host; a TCP connection to `127.0.0.1`, written as an address so that nothing is looked up, to a port that the system chose for a listener of the same test, keeps that. This task is a listener on that address, and no acceptance test of it is possible otherwise. A sentence in `CLAUDE.md` that says so would help the next reviewer and is for the person.
- A fixed port: none. Cases 2, 3 and 60 use a port that the system has just given to the test. Case 3 holds the port and has no race; case 2 has one and retries; case 60 has one and does not (minor 6).
- A real wait: none beyond `wait_for` and blocking reads under `WATCHDOG`, as in the harness of 150. The network beyond the loopback address: nowhere.

### 3.7 The test cases

- Coverage: every statement of section 6 and of sections 5.1 to 5.6 has a case of a fitting kind, with the exceptions of minor 10, and of E5 and P6, which get an acceptance case with finding 1. The counts are right: 47, 11, 6, 8 and 2.
- Timing: I found no case that depends on it. Where two deadlines could coincide, the cases separate them: case 39 waits for no pending sleep before it opens the second connection, and case 42 shortens the answer limit so that `T(50)` and `T(60)` differ. Nothing is asserted as not having happened after a wait. Bodies stay at `MAX_REQUEST_BYTES + 1`, so that no answer is lost to a reset.
- A case that cannot run fails there: case 41 does. Cases 19 and 20 are finding 1.
- What the frozen cases fix for 161, all of it by intent and none of it something that 161 must be free to change: no file name but `index.html`; nothing of the page's content beyond “every `src` and `href` is relative, and one is a `.js`”, which is what Vite writes with `base: "./"`; a few names that must not be files (`nope`, `index.htm`, `api`, `apix`, `runs/1`, `assets`). They do fix, for every asset, `Cache-Control: no-store`, the policy of H1, `GET` only, no fallback to `index.html`, no query, the content types of section 5.4 and the two limits of the pages. Of these only the table of content types is likely to pinch (minor 5).

### 3.8 The split and the wiring

One pull request, of the size of 150. No split is needed; the embedding and the server are tested by the same cases, as the designer says.

The loop does not need the optional wiring task: 161 and an integration tester exercise `ui` through `ServedUi` in the test process, and the check does not start `pero ui`. What the task buys is the one thing that no session of this loop can do without it: put a real browser in front of the gate before 300. Everything that faces a browser in this design is a reading of standards, sound as far as I can judge and never run: the `Origin` of a same-origin `POST`, the policy against what Vite really writes, the relative base, the redirect. 161 will build its pages on top of it and freeze them, and work on the pages against a running `pero ui` needs the command as well. My leaning: put the task on the board, small, depending on 160 only, without making 161 wait for it; and ask the person for one look in a browser when it is merged (section 4).

### 3.9 What is for the person: my leaning

| Entry | Leaning | Holds the task? |
| --- | --- | --- |
| A1, the link opens once | Keep. It is the concept's word, and it makes the copy in the process list worthless after the first request. With finding 2 and minor 1. A stricter variant, in which a second request for the link ends the session, would cut a thief off within the second that the rightful user needs; it also lets anyone who can read the process list end the dashboard at will, and makes an innocent second click fatal. I would not take it | No |
| A2, the session key in the path, no cookie | Keep. The argument about cookies and ports is correct. The price is the key in the address bar and the history | No |
| A5, `Host` and `Origin`, another machine only through a forwarded port | Keep. Accepting `localhost` is a convenience with the small price of minor 3 | No |
| A13, 2 MiB and 256 files | Keep. Case 5 freezes the numbers, so raising them later is a change of frozen tests; 161 should stay well below | No |
| A17, the binary is wired by 300 | Add the small task (3.8) | No |
| A18, two cases fail without built pages | Not as designed: finding 1. What is left of it is for the main session: one line of `scripts/check.sh` | It is finding 1 |

None of them should hold the task until the person answers. The assumptions are all recorded in `docs/open-questions.md`, and none contradicts the concept.

## 4. For the person

- A1, A2, A5 and A13, as in 3.9; and minor 2, whether an unopened link should expire.
- One look in a browser, once `pero ui` can be started (3.8): the link opens and lands below the session key; the console shows no violation of the policy; a request to the API carries `Origin: http://127.0.0.1:<port>` and is forwarded; the link refuses a second time, with the new text; an address without a key is refused.
- Optional lines for `CLAUDE.md`: that a test may connect to `127.0.0.1` on a port that the system chose for a listener of the same test (3.6), and where the dashboard build writes (3.3). Neither is needed for this task.

## 5. For the main session

- Finding 1 needs a decision before design iteration 2: whether `scripts/check.sh` gets the one line, in this task's pull request, and who commits it. My ruling assumes yes. If not, tell the designer to take the third way of finding 1, point 4.
- The wiring task of 3.8: recommended, not required.
- The files of this task under `tests/acceptance/` for the freeze record are in 3.6.
- `CLAUDE.md` needs no change.
- This review refreshed the dates of three tracked files and left a full build in the worktree's `target/`; see section 8.

## 6. Notes for 161

Beyond section 12 of the specification, which stands:

- No query on the address of a page either (statement P2 of the specification): a view and its parameters live in the fragment.
- File names of the build: ASCII letters, digits, `.`, `-` and `_` only, no part that starts with `.`, nothing named `api` at the top (E4). A name such as `logo@2x.png` fails the Rust build.
- A content type outside the table of section 5.4 is `application/octet-stream`, and a new row is a change of this specification and of a frozen case (minor 5).
- Every asset is answered with `no-store` and the policy of H1: no inline script, no `eval`, no WebAssembly, no worker from a `blob:` address, nothing of another origin. Never add a report address to the policy.
- Call the API with `fetch` in its default mode. Give up on a request that the page no longer needs: closing the connection frees it (N3), and a forward has no time limit of its own (minor 14). At most 32 connections are open for all tabs together, one request each.
- Register no service worker and keep nothing in the browser's storage: the origin is a port, and ports pass from program to program (minor 3).
- Show log text as text. The referrer policy keeps the session key at home when an address in it becomes a link, but the page must still not put its own address into anything it sends or shows.
- To work on the pages with the Vite development server against a running `pero ui`, the proxy must drop the `Origin` header or set it to the address of `pero ui`: G3 refuses the origin of the development server. That needs `pero ui` as a command (3.8).
- Cookies of other local servers count against the 16 384 bytes of a request head (minor 15).
- 161 is the first task that can meet the gate with a browser; the list of section 4 is what to look at.

## 7. Notes for 300 and 301, and for the contracts owner

- 300: section 5.7 of the specification. The logger of the binary writes `info` and above to standard error, so the records of section 5.3 appear next to the link; keep the standard output to the one line. Do not add an option that opens a browser: the link would be an argument of a process (A7). A binary for release is built after the dashboard and must not hold the page of E5; `pages_built()` lets a test of the release say so, and the line of finding 1 covers the check.
- 301: the idle-memory test of 3.4, against a binary with the built pages.
- The contracts owner: `READ_ONLY = true` now also means “reachable through the dashboard by whoever holds a session key, with the level of the user who ran `pero ui`”. A command that reads something more sensitive than today's nine needs a thought here before it is marked.

## 8. What was run, what was not, and what is left

Run, all on this Mac (Darwin 27.3.0, Rust 1.101.0), offline, every run under an alarm, no signal sent, `pgrep` empty afterwards:

- The workspace build, the build of all tests and clippy, once from nothing, as the baseline for 3.5: all three passed.
- The timings of 3.5 (`target/dr1-160/time3.sh`). To make the units stale I ran `touch` on `crates/pero-dashboard/src/lib.rs`, `tests/acceptance/src/lib.rs` and `crates/pero/src/main.rs`. That changes their dates and no byte: `git status` is clean. I edited no source file.
- The designer's prototype `target/design1-160/embed`: a change of a page's date alone compiles the crate again.
- `target/dr1-160/cmp`, a crate without dependencies: the content-comparing build script of 3.5, and the lints of minor 8.
- `target/dr1-160/ws`, with `hyper` as in the lock file, bound to `127.0.0.1` with a port chosen by the system and talking only to itself: a WebSocket handshake reaches the service as a plain `GET` with its `Origin` and is answered without 101, with `connection: close`; the bytes of a TLS greeting get 400 from `hyper` and never reach the gate, so a browser that tries `https` first spends no link key; a request with both lengths is read as chunked; white space around a `Host` value is trimmed; a folded header line is refused with 400.
- I read the designer's `gate` prototype and its logs and did not run it again.

Not run, and not counted as passed: anything on Linux (3.4, minor 9, minor 12 and the second bind of case 3 are reasoning); Bun, Vite and the UI build (E9, the size of the pages, what the built `index.html` holds); any browser (G3 against a real `Origin`, the policy of H1, the referrer policy); `scripts/check.sh`; the acceptance cases, which do not exist yet.

Left under `target/`, ignored by git: `target/dr1-160/` with the logs, `time3.sh` and the sources of the two probes (`cmp/`, `ws/`). Their build output was cleared with `cargo clean` in each folder. The rest can only be removed with `rm`, so it stays. The worktree's own `target/debug` now holds a full build, which `cargo clean` of the worktree clears.
