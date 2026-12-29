Verdict: approved

# Code review 1 of 150-api-server

Step 4, iteration 1. Reviewed: `git diff main...HEAD` at `f548c15` (main `657cad7`), the development commits `96b4c07`, `2e2057a` and `f548c15`. No P0, P1 or P2 finding is open. Nine P3 findings go to the backlog.

One rating to say plainly, because the main session set the rule “any way for this code to remove a file that is not a stale socket at the bind path is a P0”. I found no such way that the daemon takes by itself. Every way I found needs a second process that replaces the file at the bind path between two system calls of the daemon that follow each other, which is the class that F5 and A4 accept as a known limit until the guard of 300. They are listed under “The four removals” and rated P3 (findings 1 and 2). If the rule is meant to include these windows, findings 1 and 2 are the ones to raise.

## Findings

No P0, no P1, no P2.

### P3, for the backlog

1. **P3. The second look before the takeover has no test.** `crates/pero-api/src/server/socket.rs:155-162`. Design review 1, finding 3; F1 step 3; F5. The mutant that deletes the comparison of the device and inode numbers, and the mutant that deletes the whole second look, pass all 44 and 20 unit tests (mutants S06a and S06c); no frozen acceptance case can make the window. `remove_unused_socket` is private, so a test cannot call it: as `pub(crate)` it can be called with the numbers of another file, with a regular file at the path and with another socket at the path, asserting that each is still there.
2. **P3. Two of the four removals look at nothing before they remove, and the code says otherwise.** `crates/pero-api/src/server/socket.rs:110` (F1 step 5) and `crates/pero/src/daemon.rs:111` (F7, unchanged code of 020). Both do what the specification says, and both remove whatever the path names at that moment; the other two removals look at the type and the numbers first (Z5, finding 3). The comment at `socket.rs:4-6` and `notes.md` line 263 say that the server has two removals and that both remove only a socket file: it has three, and the one at line 110 is not checked. Taking the numbers right after step 4 and using one checked removal for step 5, and for the owner of a dropped `Listener`, would make the rule hold everywhere; the line in `daemon.rs` goes away when 300 creates the data root before it binds (section 12).
3. **P3. Step 5 follows a link.** `crates/pero-api/src/server/socket.rs:107-108`. F2, F3. `std::fs::set_permissions` changes the mode of what a link points to: a process that may write the folder of the socket and replaces the new socket file by a link between steps 4 and 5 gets a file of the daemon’s user set to `0600`, and with `SocketAccess::Everyone` to `0666`. Not reachable with `Everyone` through the binary of this task; a note for 140 and 300, which make `Everyone` reachable (a change of the mode that does not follow a link belongs to `pero-platform`).
4. **P3. The unit tests wait without a bound, so a regression hangs the test binary and does not fail it.** `crates/pero-api/src/tests.rs:210-214` (`until`, 24 uses in `tests/server.rs` and `tests/limits.rs`), `tests.rs:237-251` (`rest`) and `exchange`. CLAUDE.md, “Tests and time” (a watchdog ends a failing test; stated for real processes), and the role rule that tests cover the logic. 18 of the 112 mutants are found only by the time limit that I put around the test binary, among them the two that switch the check of the peer off (V02, V04); `cargo test` has no limit of its own and the job on GitHub has 30 minutes. A bound on the number of passes of `until`, with a panic that names what was waited for, needs no time. The same pattern is in one test of 020 on main, which is why this is not rated higher.
5. **P3. Unit case 63 never ends when the tests run as the user id 0.** `crates/pero-api/src/tests/server.rs:391-396` and `435-451`. I4, A16. `another_uid()` gives 1 for the user id 0, the listener then keeps 1 and admits the peer 0 as I4 says, so the connection that sends nothing is never closed and `rest` waits for ever (probe p14: no end within 25 s). The three tests that take a permission away skip for the user id 0 with a message (`tests/socket.rs:52-59`); this one neither skips nor fails. The runner of GitHub and the Mac are not root, so the required check is not touched.
6. **P3. The record of Z4 is logged for a command that has returned.** `crates/pero-api/src/server/serving.rs:327-334`. Z4, section 5.3. The list is taken first and each task is then ended and waited for; a command that returns while an earlier one is waited for is still logged as `stopping with the command <name> still running` (probe p1: `returned=["run_list"] dropped=["run_start"]`, and the record for both). A look at `task.is_finished()` before the record closes it. No command is dropped without its record.
7. **P3. Statements that no test holds.** The code is right in each place; a mutant that breaks it passes every test. Z4 and Z6, `serving.rs:333`: without the wait for the ended task of a command (V27), a call is dropped only after `serve` has returned. L3 and the lightness budget, `serving.rs:317`: without that arm (V35) ended connections are never collected and the set of tasks grows with every connection; the comment there, “no rule of the server hangs on it”, is too modest. Q3, `connection.rs:119` and `139`: with `keep` always true (C12, C13b) the bytes of a body that will not be passed on stay in memory. F1 steps 3 and 4, `socket.rs:91`, `99-102`, `156` and `171`: the arms for a path that is gone or was created in the meantime (S07, S08, S10, S11b), and step 5, `socket.rs:108-112` (S13); only a race or a fault of the system reaches these, so they need the seam of finding 1 or stay read by hand.
8. **P3. Three choices of the developer and the second look itself are in no document that decides.** `notes.md`, “Departures from the specification”, lines 350 to 352, and “Design review findings”, line 341. CLAUDE.md, “Source of truth”. A session that may write `docs/open-questions.md` should record under `## 150-api-server`, as assumptions: (a) F1 step 6 without the numbers of the file: the listener keeps none and the stop leaves the path alone, with the record “left the path … alone: it no longer names the socket file of this daemon”, whose text is then not what happened; (b) a failure of the second look of step 3 other than “not found” is `BindError::Stale`; (c) a failure of the look of Z5 other than “not found” is logged as “cannot remove the socket file …”; (d) the second look before the removal of step 3, which F1 does not state and which changes one result: a path that names something else by then is left, and step 4 answers `InUse`. The other three choices of that list (test cases 61 and 77, the counting source of cases 65 and 66) are shapes of tests and need no record.
9. **P3. Small things.** `crates/pero/src/daemon.rs:106-107`: “When this fails, nothing was created” is true, but a `bind` that fails at step 4 or 5 may have removed a socket file that nobody listened on (F4). `crates/pero/src/daemon.rs:108`: that `pero daemon` binds with `Owner` and serves with `Limits::default()` (K1) is held only by the frozen acceptance cases 1, 2, 35 and 36, not by a unit test of the crate (D01, D03); that is enough while the cases are frozen. `connection.rs:111-121`: the kept body grows by doubling, so a body of 1 MiB can hold up to about 2 MiB for a moment; L3 speaks of bytes kept, not of capacity.

## The four removals (point 1)

| Site | Path, and where it comes from | Looked at before | Window | A failure |
| --- | --- | --- | --- | --- |
| A. `socket.rs:163`, the takeover (F1 step 3) | The argument of `bind`; in the daemon `settings.socket` | Step 2: `symlink_metadata` says socket (a regular file, a folder and a link, whatever it points to, end as `NotASocket` before anything else). Step 3: one connection is refused. Then `symlink_metadata` again: still a socket, same device and inode as in step 2 | Between the second look and `unlink`, two calls that follow each other | `Stale`; “not found” is fine; nothing is retried |
| B. `socket.rs:110`, step 5 failed | The same path | Nothing. `UnixListener::bind` created the file a few calls earlier | From step 4 to this call, and only when changing the mode fails | Ignored; the result is `Permissions` |
| C. `socket.rs:200`, the stop (Z5) | `Door.socket`, the same path | `symlink_metadata`: a socket whose device and inode are the ones kept in step 6. The socket is still open (`drop(source)` comes after, `serving.rs:336-338`), so on Linux its inode cannot be given to another file meanwhile | Between the look and `unlink` | `warn`, the file stays, `serve` returns |
| D. `daemon.rs:111`, the data root cannot be created | `listener.socket()`, the same path | Nothing. The listener is alive, and `bind` returned a moment earlier | From `bind` to this call, and only when `create_dir_all` fails | Ignored; the result is `DataRoot` |

- The developer’s sentence “no inode numbers after bind means the stop leaves the path alone” is true for the stop, site C: `self.file == Some(..)` is false for `None`, and the path is left with the record of Z5. Line 111 of `daemon.rs` is not the stop. It is the start that fails after the socket was bound, it is unchanged from 020, F7 names it, and it has no check (finding 2).
- Can the stop remove the socket file of another daemon? Only when that file has the type socket and the device and inode numbers that this daemon kept. While this daemon’s socket is open, Linux keeps the inode of its file in use, and APFS gives no number twice, so another file does not carry the same numbers on the same device. The one sequence I found: two daemons start at the same moment (F5), the earlier one reaches steps 5 and 6 after the later one has replaced its file, and so sets the mode of the later one’s file and keeps its numbers; its stop, or its line 111, then removes that file. It needs the start at the same moment that F5 names, and it goes one step beyond what F5 describes: in the end neither daemon can be reached. The guard of 300 closes it with the rest of F5.
- What the window of site A allows: a process that replaces the socket file between the second look and the removal loses what it put there, a regular file as well. Where a file system gives the number of a removed inode to the next file, which ext4 often does, the comparison also passes for the socket that a second starting daemon has just bound; that is F5 again, and the comparison narrows it without closing it.
- On Linux a connection to a regular file is refused like one to a socket nobody listens on, so step 2 and the second look are what keep a regular file safe there; unit and acceptance tests cover step 2, nothing covers the second look (finding 1).
- The refusal tests do create what they name and look again afterwards: a regular file (content read back, `tests/socket.rs:79-95`), a folder, empty and with a file inside (`135-147`), links to a file, to nothing, to a socket file nobody listens on and to a living listener (each link read back with `read_link`, the targets checked, and nobody connected to the listener, `149-181`), a living listener (same inode, still accepts, `99-122`), a socket with the mode 000 (same inode, `243-264`), a socket file in a folder that may not be written (`332-369`), and at the stop a regular file, another socket and a folder at the path (`401-462`).

## Access (point 2)

No P0. After this task no user but the daemon’s own and the user id 0 reaches a command through `pero daemon`.

- `daemon.rs:108` passes the literal `SocketAccess::Owner`; `SocketAccess::Everyone` occurs nowhere in the product code of `crates/pero`.
- The mode is set by an explicit change after `bind` (step 5), `0600`, whatever the mode mask is.
- The peer is checked in the accept loop, right after `accept` returns and before the task of the connection exists (`serving.rs:282-291`): credentials are read once, a user id that is neither the kept one nor 0 gets the connection dropped unread, with the record of I4. This holds for a connection that waited in the queue since before the mode was set, because it is accepted by the same loop (F3, I4; unit case 63 makes such a connection). So the moment between `bind` and the change of the mode admits nobody on Linux or on macOS, by reading: both need the write permission on the socket file to connect, and whoever got in during that moment meets the check.
- Credentials that cannot be read: the connection is served and never dispatched (`unauthenticated` after the route, I2, `connection.rs:166-171`). On macOS that is every peer that has closed before `accept`; on Linux the credentials stay.
- The kept user id is the effective one (`pero_platform::current_uid()`), and the system gives the effective user id of the peer.
- The record of I4 is not bounded (design review finding 6, left as it was); with the mode `0600` only the moment before step 5 lets another user produce it.

## Section 6, statement by statement (point 3)

Read against the code; nothing contradicts a statement.

- Routes are matched by hand through `route` of the contracts on the method and the target as the request line has them (`connection.rs:135-137`); the fragment never reaches the server. Order of the failures: route, caller, body, stop, dispatch (`connection.rs:157-206`).
- Errors use `encode_error` of 013 with the messages of section 5.2; 405 carries `Allow: POST`; every answer has `Content-Type: application/json`, a `Content-Length`, `Connection: close` and no `Date`.
- What is no HTTP request is left to `hyper` (400, 414, 431 or a close); the head is limited by `max_buf_size(MAX_HEAD_BYTES)`; the body is read before any answer and cut beyond `MAX_REQUEST_BYTES`.
- One request per connection (`keep_alive(false)`), a client may close its sending side (`half_close(true)`).
- A dispatched command runs in a task of its own and is not cancelled by its client (N3); a panic is answered `internal` (N5; the workspace has no profile that aborts on a panic).
- The limits come from the clock that is passed in: `a` is read in the accept loop (`serving.rs:293`), the sleep of the request is dropped when the request is whole, there is none while `dispatch` runs, and the sleep of the answer starts when the answer is ready (`connection.rs:143-151`).
- At most `max(1, max_connections)` connections are open; the next one stays in the queue of the socket because `accept` is not called (`serving.rs:260`, `278`).
- An error of `accept` is logged once per row and pauses for `ACCEPT_PAUSE` or until a connection is no longer open (`serving.rs:304-314`, `276-277`).
- The stop: `shutdown` is looked at first in every pass, `unavailable` meanwhile, the drain sleep only while a connection is busy, then connections are closed, commands dropped, the file removed and the socket closed (`serving.rs:257-273`, `320-338`).
- `Commands<B: Backend>` has an arm for all 19 commands; the test `every_command_of_the_table_has_its_own_arm` fails when one is missing (K01), and a backend without one of the 19 `Handle` implementations does not compile (B03). The skeleton backend serves `workflow_schema` and answers the other 17 `unavailable` after decoding.

## Runtime and lightness (point 4)

- Only `tokio::task::spawn_local` and a `JoinSet` on the local runtime; no thread, no `spawn_blocking`, no process.
- No `tokio::time`, no `Instant`, no system time: every wait is a sleep of the clock.
- Nothing at idle: one task in one `select!`, with no sleep and no loop that polls.
- What blocks in place is small: `symlink_metadata`, `set_permissions` and `remove_file` at the start and at the stop. The look at a socket is one connection that does not wait.
- A client that connects and sends nothing, sends for ever, or never reads the answer is closed by the sleep of its request or of its answer; a client that half-closes gets its answer. So a connection holds one place of the 64 for at most the request time, the time its command runs and the answer time. The task and the descriptor go when the connection ends.
- Memory per connection: the buffer of the head, the body up to the limit, one answer.

## The six choices where the specification is silent (point 5)

None contradicts a statement or the concept. Three decide behaviour and belong in `docs/open-questions.md`, with the second look of finding 3 as a fourth: finding 8 lists them. Choice (a) is the careful one: without the numbers the server removes nothing.

## The tests of 020 that were changed or removed (point 6)

Each change in the table of `notes.md` is forced by the statement named there, and what the old test protected is still protected.

- Case 50: now `NotASocket` and `InUse` with the file and the listener checked afterwards (F1, F2).
- Case 55: its first half is replaced by `two_requests_on_one_connection_get_one_answer` (N1, Q7), its second half is kept as `connections_do_not_wait_for_each_other`.
- Case 83: its protection of Q3 is kept by `the_body_of_a_refused_request_is_read_before_the_answer`, which fails for the mutant that does not read such a body (C14).
- Case 72 of `pero`: replaced by the test of case 74 with a valid request for each of the 17 commands (K2).
- The frozen acceptance tests of 020 are unchanged against main and pass: `skeleton`, 43.

## Code rules (point 7)

- No `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `unreachable!`, `unsafe`, `cfg(target_os)`, `println!`, `eprintln!` or `dbg!` in the five server files, `daemon.rs` and `backend.rs`.
- The records are those of section 5.3, through `log`; none carries a byte of a request or of an answer; the `debug` record of a connection that ended with an error carries the text of `hyper`’s error, which holds no bytes of the request.
- `BindError` is a `thiserror` enum with the messages of section 5.1; `ServeError` is gone.
- The public surface is what section 5 lists: `Listener` (`bind`, `socket`, `access`), `BindError`, `SocketAccess`, `Limits`, `Dispatch`, `answer`, `serve`, `Commands` (`new`, `backend`), `workflow_schema_response` and the six constants. The seams of the tests are `pub(crate)`.
- The development commits touch only files of section 9. `Cargo.lock` differs from main by the one line of the acceptance crate. No new dependency: `pero-platform` moved to `[dependencies]` and the feature `sync` of `tokio`, as section 8 says. `user_by_uid` is called only in `backend.rs`, as K2 asks.

## Tests (point 8)

- Every case of kind U, 60 to 78, has the named test that `notes.md` lists.
- The three tests that skip for the user id 0 are not silent passes: they skip only as root, with a message, and run on the Linux runner and on the Mac, which are not root. The test that is wrong as root is another one (finding 5).
- Tests that can hang: finding 4.

### Mutation pass

112 mutants, each one text replacement, in a scratch copy under `target/cr-150/mut/`, judged by the unit tests of `pero-api` and `pero`, then, when the mutant is no removal code, by the in-process cases of `api_server`. A mutant of the removal code (`socket.rs`, the two modes in `mod.rs`, the call of the removal in `serving.rs`, `daemon.rs:111`) ran against the unit tests alone: against no daemon case, not against `skeleton`, and not against the in-process cases either.

| File | Mutants | Caught by a failing test | Only by the time limit | Not compiling | Passed |
| --- | --- | --- | --- | --- | --- |
| `socket.rs` | 28 | 17 | 1 | 0 | 10 |
| `mod.rs` | 4 | 4 | 0 | 0 | 0 |
| `serving.rs`, with the read of the clock in `connection.rs` | 42 | 20 | 15 | 0 | 7 |
| `connection.rs` | 28 | 20 | 2 | 0 | 6 |
| `commands.rs` | 3 | 3 | 0 | 0 | 0 |
| `daemon.rs` | 3 | 1 | 0 | 0 | 2 |
| `backend.rs` | 4 | 3 | 0 | 1 | 0 |
| All | 112 | 68 | 18 | 1 | 25 |

Of the 68, five are caught only by the frozen in-process acceptance cases 48, 51 and 53 (C06, C07, C08, C16, C16d). Only by the time limit: S16, V02, V04, V10, V16, V17, V18, V20, V21, V26, V38, V39, V40, V47, V49, V50, C01, C10.

The 15 passing mutants that are no removal code then ran against the whole frozen `api_server` binary, and the two of `daemon.rs` against `skeleton` as well. Six are caught there, nine pass everything.

| Mutant | What it changes | Judgment |
| --- | --- | --- |
| S06a, S06c | The second look before the takeover without the numbers, or without anything | A gap: finding 1 |
| S06b | The second look without the type | Equal in effect: the same numbers are the same file |
| S07, S08, S10 | “Not found” at the second look, at the removal, at the connection is an error | A gap that only a race reaches: finding 7 |
| S11b | “Address in use” at step 4 is `Bind` | The same |
| S13 | No removal when step 5 fails | Only a fault of the system reaches it: finding 7 |
| S14, S18 | Step 6 and Z5 without the look at the type | Equal in effect: the numbers decide |
| V07 | `a` of T1 read in the task of the connection | Caught by the frozen daemon case 36 |
| C02 | `half_close(false)` | Caught by the frozen daemon case 29 |
| C04 | No `max_buf_size` | Caught by the frozen daemon case 31 |
| C26 | The method in upper case | Caught by the frozen daemon case 25 |
| D01 | `SocketAccess::Everyone` in `daemon.rs` | Caught by the frozen daemon cases 1 and 2 |
| D03 | `max_connections: 1` in `daemon.rs` | Caught by the frozen daemon cases 35 and 36 |
| V20b | The drain sleep is made also when no connection is busy | Equal: the loop ends in the same pass and drops it |
| V27 | The ended task of a command is not waited for | A gap: finding 7 |
| V31 | The task of a command lets go of the place of its connection at once | No difference on a path I could find: the task of the connection holds the place until the answer comes |
| V33 | `shutdown` without `unconstrained` | No difference that I could reach: `shutdown` is the first thing every poll of the accepting task looks at, when the budget of the task is whole, and a future of the same thread cannot become complete in the middle of that poll |
| V34 | The `select!` without `biased` | Not seen from outside: `shutdown` is still found before the task of a new connection runs, and a connection that was accepted and ended looks like one that was never accepted |
| V35 | Ended connections are not collected | A gap, memory: finding 7 |
| C12, C13b | The bytes of a body that is not passed on are kept | A gap, memory: finding 7 |
| C21 | No `Content-Length` set by the server | Equal: `hyper` writes it for a body of known length |

## What ran

On this Mac (Darwin), on the unchanged tree, every test binary started directly under an alarm that ends it; outputs under `target/cr-150/`.

| Command | Result |
| --- | --- |
| `cargo test -p pero-api` | 44 passed |
| `cargo test -p pero` | 20 passed |
| `cargo test -p pero-acceptance --test api_server`, three times | 48 passed, each time |
| `cargo test -p pero-acceptance --test skeleton` | 43 passed |
| `scripts/check.sh` | Exit 0, “all checks passed”: 1012 tests passed, none failed |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Exit 0; answered from the build cache of the developer’s run of the same sources |
| `git diff --exit-code b9445eaa8c2fe119a0073bfcee8b9554406dce01 HEAD -- tests/acceptance/` | Empty |
| Mutation pass | 112 mutants, table above |
| Probes in a second scratch copy | p1: the record of Z4 for a returned command (finding 6). p2: a client that half-closes while its command waits gets the answer. p14: unit case 63 as the user id 0 does not end (finding 5). A connection to a socket that is bound and does not listen is refused on macOS |

After every batch `pgrep` showed no `pero daemon` and no test binary of mine. Nothing was signalled, and no `rm` ran.

## What the first run on Linux could break

Nothing of this task has run on Linux. By reading, I found nothing that must fail there.

- Peer credentials of a peer that has closed: Linux keeps them, macOS does not. No test depends on which.
- “Connection reset” after a close with unread bytes: the client reads what was sent first and then the error; the helpers of the unit tests and `raw.rest()` take the error as the end.
- A full listen queue: on Linux the look of step 3 gets “would block”, which is `Probe`; no test fills a queue.
- Socket modes and the mode mask: the mode is set by an explicit change; the tests of the modes do not depend on the mask of the runner.
- A connection to a socket file that nobody listens on: refused on both systems. A connection to a regular file is refused on Linux too; step 2 answers first, and the unit test of the refusals and the acceptance cases 6 to 8 would show a regression.
- No test asserts that a new socket file has another inode number than the removed one, which ext4 would not promise.
- The three tests that skip for the user id 0 run on the runner, which is not root: a folder with the mode `0555` refuses the removal there, and a socket with the mode 000 refuses the connection, as on macOS.
- The risk that remains is the one of finding 4: a difference on Linux in a test that waits shows as a job that runs into its 30 minutes, not as a failed assertion.

## Unverified

- Nothing ran on Linux.
- Nothing ran as the user id 0 or with a second user. The rule of I4 and the connection that waited in the queue are tested through the seam `Door` with a changed kept user id, not with a real other user; that the daemon admits only its own user and the user id 0 is read from the code, and the mode `0600` is asserted by the frozen cases 1 and 2.
- The windows of the four removals, the moment between `bind` and the mode, the reuse of inode numbers and the behaviour of a full queue are judged by reading; none can be produced by a test without a seam.
- The mutants of the removal code were judged by the unit tests alone.
- What `hyper` answers to bytes that are no request is known from the acceptance cases on macOS.
- Idle memory and CPU of the server were not measured here beyond what `scripts/check.sh` runs.
