Verdict: approved

# 150-api-server: design review 1

Reviewed: `spec.md`, `test-cases.md`, `notes.md` and the section `## 150-api-server` of `docs/open-questions.md` at commit aa57fd2 (main 657cad7).

Read against: the concept (“API and MCP”, “Access”, “Daemon supervision”, “Layout on disk and configuration”, the build plan), `CLAUDE.md`, the specifications of 013 (sections 7 and 11), 016 (sections 7 and 11, the kind B cases), 020 (whole, with section 10) and 130 (D8, D23, section 10), the code of `crates/pero-api/src/` and `crates/pero/src/`, the harness, the 43 frozen tests of `tests/acceptance/tests/skeleton/`, and the board (read only).

No P0, P1 or P2 finding is open. There are fourteen P3 findings for the backlog. Three of them (10, 12, 13) are cheapest to honour while the acceptance tests are written; the section “For the main session” says how.

## Result in short

- The mechanism of `serve` can be built as specified. I wrote a server from the specification alone (hyper 1.13, one thread, a `ManualClock`) and ran the protocol cases and the cases 40 to 53, 56 and 57 against it on macOS: all pass, with the values the test cases name.
- After this task no user other than the user of the daemon, and the user id 0, reaches any command through the binary. The moment between `bind` and the change of the mode is closed for `Owner` on both systems.
- The split is sound, and the skeleton still builds and passes by design.
- Nothing was run on Linux, by the designer or by me. No statement and no test case depends on a Linux behaviour that I could not derive, but the first Linux run is the check at publish. See “Linux”.

## Findings

All are P3.

1. **Credentials of a peer that has closed (I1, I2, I4; 013, S2).** On macOS the system gives no credentials for a connection whose peer has closed: `peer_cred()` fails with “socket is not connected” (os error 57), also when the peer wrote a whole request first. After a half close it still answers. Linux keeps the credentials. I4 does not say what `Owner` does with such a connection. I2 makes it safe: nothing is dispatched. Resolve with one sentence in I4 (a connection whose credentials cannot be read is never dispatched, with either access) and one in the note for 152 and 153: a client that writes a request and closes without reading has its command run on Linux, and refused on macOS when the close comes before the accept.
2. **The change of the mode follows a link (F1 steps 4 to 6, D12; the concept, “API and MCP”: file system permissions control access).** Step 5 sets the mode by path. In a folder that another user may write, without the sticky bit, that user can put a link at the path between steps 4 and 5; with `Everyone` the target of the link then gets the mode `0666`. Not reachable through the binary of this task (`Owner`, and a `0600` on a file of the daemon's user harms little). Resolve by stating the precondition in D12 and in the note for 133, 300 and 232 (the folder of the socket is writable by the user of the daemon alone, or has the sticky bit), or by failing when the path no longer names the socket of step 4 after step 5.
3. **The takeover of a socket file (F1 step 3, F5, assumption A4; `CLAUDE.md`, “the daemon writes only into the data root”; 130, D23).** Judged under point 3 below: acceptable for this task, the guard is 300's. Two small hardenings: compare the device and inode numbers of step 2 again just before the removal, and say in F5 that a bound socket that does not listen yet also refuses a connection, which is the same race.
4. **The takeover relies on no child holding the listening socket (F1 step 3; `CLAUDE.md`, “Steps survive a daemon restart”).** A step that outlives its daemon must not hold the listening socket: a connection to the socket file would then succeed, and every restart would end with `InUse` for as long as the step runs. `std` and Tokio open sockets close-on-exec, so it holds today; nothing states or tests it. Resolve with one sentence in F1 and a note for 301: its restart test uses the same socket path while a step of the old daemon is alive.
5. **The message of `Probe` for a failure of step 2 (F1 step 2, section 5.1; `CLAUDE.md`, “Errors”).** A failure of the first look at the path other than “not found” (a path below a regular file gives “not a directory”, verified; a folder that may not be searched; a link loop) is reported as “cannot find out whether a process is listening on it”, which is not what failed. The source says it, so this is wording only.
6. **The record of I4 has no bound (I4, section 5.3, D17).** Every refused connection writes one `warn` line; N6 and X1 bound theirs. Reachable only in the moment of F3 or when somebody widened the mode by hand. A client of another user sees a connection that closes without an answer, so the note for 152 should name that case next to the refused connection. Resolve by logging once per user id, or once until an admitted connection comes.
7. **Limits when `Everyone` is used (N6, L3, D8; the lightness budget).** Every admitted user can hold all 64 connections (idle, 30 seconds each, renewable), and on macOS fill the queue behind them so that clients are refused. 64 routed requests of 1 MiB are 64 MiB of bodies at one moment. None of it is reachable through the binary of this task. Resolve in the note for 133 and 300, before `Everyone` is first used: a share per user id, or a reserve for the user of the daemon.
8. **The limits follow the wall clock (D7, T1 to T4, Z3; `CLAUDE.md`, “Clock”).** `Clock::sleep` is `sleep_until(now + d)`, and the system clock re-reads the time. A step back of the system time stretches the request limit, the answer limit and the drain by the step; a step forward cuts requests that are being sent. This is a property of the clock of 010, not of this design. For the contracts owner's backlog.
9. **A socket file that is removed while the daemon runs (assumption A17, Z5).** The daemon stays up and cannot be reached, and the supervisor sees a healthy process. Resolve in the note for 300 and 222: the periodic check of file dates also compares the socket path with the kept device and inode numbers and logs an error.
10. **`Served`: two statements disagree (section 5.5, HS1, HS3, HS4; 020, section 10).** HS1 lets `start` return only after `bind` has returned on the other thread, and HS4 says that `stop` and nothing else waits. `start` must wait, and it should wait through `wait_for`, so that a `bind` that hangs fails one test and not the test binary (the same class as finding F2 of 120, design review 1). Section 5.5 says `stopped` is true when `serve` has returned and the thread has ended; HS3 says only “once `serve` has returned”. The first is the one to keep: cases 42 and 43 read `dropped` and `pending_sleeps` right after `stopped`.
11. **Unit cases of 020 are named wrongly (test case 71, 73; spec, section 2).** Case 71 says “50 to 54 and 56” and lists the names of the cases 51, 52, 53, 54, 56 and 57. Unit case 50 of 020 (`bind_creates_a_socket_…`) is not listed although its expectations change: a regular file is `NotASocket` and a living listener `InUse`, no longer `Bind`. Unit case 56 expected `Ok(())`.
12. **Case 37 depends on the user (test case 37; `CLAUDE.md`, “Tests”).** `curl` reads `~/.curlrc` and its environment unless `--disable` is its first argument, so a setting of the person who runs the tests can change the result. Resolve with `--disable` first and a cleared environment.
13. **Cases 35 and 36 hold 65 descriptors each (test cases 35, 36; `CLAUDE.md`, “Tests”).** The tests of a target run side by side, and the default limit of macOS is 256 descriptors per process (`launchctl limit maxfiles` here: 256). On a machine with many cores and that limit the target can run out. Resolve by one lock that the two cases share. Next to it, harmless but worth a line: case 36 reads the `warn` line as proof that all 64 connections of the test were accepted at `t0()`, which assumes that the last connection of `wait_ready` has ended on the side of the daemon.
14. **The reading list of case 94 does not name I4 (test cases 63, 94; I4, F3).** I4 and F3 are the security statements of this task and have one unit test through a private seam, which the developer writes. Case 94 should ask the code reviewer to confirm that the check is made for every accepted connection before a byte is read, also for one that waited in the queue since before the change of the mode.

## The ten points

**1. The split and the border: sound.** “The server alone” is a fair reading of the board line once it is split: the concept's build plan names “server on the socket … first against a stub engine”, and the stub engine stays, as 154 and 155 and the run part of 151. The estimate of about 3 700 lines is at the upper edge of one pull request, the size of 020. The 31 kind B cases of 016 are tests of a backend: they need callers other than the test user, seeded records of earlier times and a seeded order of files. None can be a test of this task, and none can run over a socket, because the server passes the user id of the peer. 155 owes all 31; 222 owes them again for the real reload. This task alone leaves the skeleton whole: K1 to K4, with case 90 as the gate. The dependency lines are under “For the board”.

**2. Security of the socket: sound, findings 1, 2, 6, 7.** No P0: after this task there is no state in which a user other than the user of the daemon reaches a command that changes something.
- The binary binds with `Owner` (K1). The mode `0600` keeps other users out at `connect` (macOS verified: a mode without write permission gives “permission denied”; Linux asks for write permission on the socket file too).
- Between `bind` and the change of the mode the file has the mode that the mode mask leaves (`0755` in my probe, which still admits nobody else; a mask of 000 or 002 would). A connection made then waits in the queue, and I4 closes it at the accept, on both systems. So the design closes finding 3 of 020, code review 1, for `Owner`. For `Everyone` there is nothing to close.
- A peer whose credentials cannot be read is never dispatched (I2).
- The user id 0 is admitted (A16). The mode does not keep it out either, so I4 admits nobody whom the mode would keep out.
- `Everyone` has no level check in the server, and no binary uses it before 300. Case 54 uses it for a dispatch of the test that changes nothing. The folder of a sandbox has the mode that the mode mask leaves, so on a shared Linux machine another user could reach that socket while the case runs; it would get `{}`.
- The check of I4 is the mode of the socket seen from the other side. It is not a permission check in the sense of the design rule on the authentication and authorization interfaces, which 140 defines and a backend calls.
- With the default configuration of 130 the socket lies in the data root, and with `Owner` only the user of the daemon and the user id 0 connect.

**3. The takeover of a stale socket: acceptable for this task, findings 3 and 4, and a line for the person.**
- Without it a daemon that crashed cannot be restarted by its supervisor, which the concept expects (“Daemon supervision”). 020 had exactly that fault.
- What is removed is only a path that names a socket (looked at without following links) and that refuses a stream connection. A regular file, a folder and a link are never touched. A socket that the daemon may not connect to gives “permission denied” and so `Probe`. A living datagram socket gives “protocol wrong type” and so `Probe`. Both verified on macOS.
- A dead socket of another program at the configured path is removed. It is garbage at a path that the configuration gave to the daemon.
- The socket is the one file the daemon creates outside the data root, and only when the setting says so (130, D23). Removing a dead socket file at that path is the same write as creating it. The rule is bent by 130's decision, not further by this one. The person should see it once.
- The two cases of F5 are real. I verified the second: on macOS a listener of Tokio that accepts nothing takes 128 connections, and the next one is refused exactly as on a dead socket. Both need a second start of a daemon while the first lives, and both end with two daemons on one data root. That hazard exists without this task (two socket paths, one data root), and the lock of 300 on the data root, taken before the socket is touched, closes it. On Linux a full queue gives “would block” and so `Probe`: the start is refused, which is the safe side.
- 150 need not refuse to remove anything. 300 must not release a binary without the lock.

**4. Protocol behaviour: sound.**
- The status of every code is the one of 013. The order of Q1 keeps 020, T2 to T5. Reading the body before any answer agrees with 013, S1 (“not further than it must”): 020, D15 showed that it must.
- What `hyper` answers by itself (M1, A10) is outside the error format of 013. That was already so in 020, T9, no client of Pero provokes it, and a second parser next to `hyper` would cost more than it gives.
- A fragment is no part of a valid request target, so D13 and A9 do not contradict 013, S1 in substance. The contracts owner should still word S1 (see “For the main session”).
- Verified against my reference server: methods and targets (cases 25 and 26), chunked bodies, a cut body and a broken chunk, a half close, bytes that are no HTTP, the head limits (16 384 bytes pass and 16 385 give 431; 100 headers pass and 101 give 431), `Expect: 100-continue` (exactly 25 bytes), `HEAD`, two requests in one write (one answer), an HTTP/1.0 request, and `CONNECT pero:80` and `OPTIONS *` (404 in the error format).
- Limits by the clock can be seen without a sleep. In process, with `ManualClock`: verified (cases 42, 46, 51 and 53, and the mechanism of 35 and 36). With a real `pero` process: the file clock is read again every 10 ms by every pending sleep, so cases 33, 34 and 36 work as written. That part is read from the code of `pero-platform`, not run, because the server does not exist yet.

**5. Concurrency and lightness: sound, findings 7 and 8.**
- One thread, one task per connection, one more per command, no thread. An idle server holds no sleep (verified: `pending_sleeps()` is 0) and wakes for nothing.
- A command that never ends holds one of 64 connections for ever. 64 of them make the API unreachable, but not the stop, which comes by signal. The bound is the backend's: no command waits for an event (the note for 151), and a probe of `workflow_check` has its own limit (220).
- The start adds a handful of system calls.
- The stop cuts only futures of `dispatch`. A step is a process of the wrapper, and a run is a task of the engine; neither is touched, so “steps survive a daemon restart” holds. A command that is dropped at the end of the drain does not keep B6 of 013. That is the state of a crash at the same place, which the state files must survive anyway. The note for 220 should go to every backend task: a command that is dropped at an `await` leaves a state that the next start can read.

**6. Interface changes of existing code: sound, finding 11.**
- 020, decision D2 allows a change of the seam together with its call site in `crates/pero/src/`, when the specification lists the files. Section 9 lists `daemon.rs`, `backend.rs` and `tests.rs`.
- None of the 43 frozen tests of 020 changes what it asserts. None sends two requests on one connection, none expects `unavailable` for a command, and none looks at a `connection` header. Case 30 of 020 (a second daemon on the same socket) asks for one `pero: ` line that holds the socket path, which `InUse` gives. The mode stays `0600`.

**7. The harness: sound, finding 10.**
- `Served` in a file of its own, with two lines in `lib.rs`, is the rule of 020, section 10, and what 120 did. It starts no process and sends no signal, so H11 and H15 are not touched. Helpers for other test targets (154, 155, 152, 153) belong in the library, so a module of the `api_server` target would be the wrong place.
- Between step 2a and the end of development the library of the acceptance crate does not build on this branch, so no acceptance target does, the skeleton included. That is acceptable: it is the state every earlier task had for its own target, widened to the crate, it is confined to this branch, and the developer ends it with the first commit that gives `pero_api::server` the signatures of section 5.1. No other order of work is needed.

**8. The notes passed on to 150: each is answered.**
- The arm for every entry of `COMMANDS`: cases 20 (through the binary) and 60, with C3 for a missing arm. Both walk the table, so a command that a later contracts task adds fails them.
- The workflow schema: D15, C5, K2, cases 21 and 22.
- The three findings of 020, code review 1: the fragment (D13, case 26), the status without a rule (R3, case 48), the mode between `bind` and the change (D12, F3, I4, case 63).
- The version of a returning workflow and the note of 110 are passed on, to 154 and 155 and to 151. That is right: this task has no stub and no run command.
- The notes of 130: the order of the start stays with 300 (K3), and the slash at the end is F1 step 1 with case 9.

**9. Test cases: sound, findings 11 to 14.**
- Expected values are exact. Every statement has a case; F5, I3, I5 and L2 are read by the code reviewer, which is right for them.
- No case sleeps or measures time. The cases that need a second user (I4) or the user id 0 are unit cases through a seam, or are skipped for the user id 0 with a message (67, 78).
- Checked against the code: the message of case 20 is the one of `decode_request`; an empty body and ` {} ` read as an object; the logger writes `INFO` and `WARN` lines at the fixed level; every harness function that the cases name exists.

**10. The assumptions A1 to A17: none contradicts the concept or an approved specification.**
- A2 removes the first sentence of 020, T7, and A7 the second sentence of its statement D5. Both are statements of the seam that this task owns, and no frozen test relies on either.
- A15 replaces 020, E1.
- The person must see A1, A3 and A4, which are marked, and should also see A7 and A16. See “For the person”.

## What I ran

Everything is under `target/review-150/` in the task worktree, a workspace of its own. Each run had a time limit, and `pgrep` after each showed no process of mine. Nothing sent a signal, and no program of mine removed a file.

- **A reference server**, written from the specification alone (Q1 to Q4, R1 to R3, N1 to N6, T1 to T5, Z1 to Z4; no removal of files, so not F1 step 3 and not Z5), with a `Served` on a thread and a `Script` dispatch as the test cases define them. 20 scenarios, all pass on macOS: the protocol cases 23 to 32 and 77, the cases 40 to 53, 56 and 57, the stop of case 12, the limit of cases 35 and 36 in process, and a client that leaves while its command waits.
- **Values seen.**
  - Answers carry `content-type`, `content-length` and `connection: close`, and no `date`.
  - The 405 body of `daemon_status` has 115 bytes, which gives the 111 of section 7 for `run_start`, and the 503 body of the stop has 67.
  - The answer of T4 was cut at 16 384 of 4 194 304 bytes.
  - A panic in `dispatch` became `internal`, and the server went on.
  - A command whose client left ran to its end (`finished` 1, `dropped` 0).
  - The drain dropped the command after `advance(10 s)`.
- **A probe of the socket file** (macOS, mode mask 022).
  - Nothing at the path: “not found”.
  - A regular file and a folder: “socket operation on non-socket”.
  - A socket that nobody listens on: “connection refused”, and a second `bind` gives “address in use”.
  - A new socket file has the mode 755.
  - `connect` follows a link, and `bind` through a link to nothing creates the target, so the look of step 2 without following links is needed.
  - The mode 000 on a living socket: “permission denied”.
  - 128 connections wait behind a listener that accepts nothing, and the 129th is refused.
  - A living datagram socket: “protocol wrong type”. A dead one: “connection refused”.
  - `bind` on a name of 200 bytes: “path must be shorter than SUN_LEN”. In a missing folder: “not found”.
  - Peer credentials: readable for a living and for a half-closed peer, “socket is not connected” for a peer that has closed.
- **Not run.** Anything on Linux (a container tool is installed, but its service was not running, and I did not start it). The cases 1 to 37, which need the binary. The takeover and Z5, which remove a file. I4 with a second user.

## Linux

What is most likely to differ, and whether the design depends on it:

- **`connect` to a regular file** is “connection refused” on Linux and “not a socket” on macOS. Without step 2 a Linux daemon would remove a regular file. Step 2 prevents it, and cases 6 to 8 freeze it. This is the difference that matters most.
- **A full queue**: Linux gives “would block” to a connection that does not wait (`Probe`, the start is refused); macOS refuses (the takeover of F5). The specification states both.
- **Peer credentials**: Linux keeps them after the peer has closed, macOS does not (finding 1). No test depends on it.
- **A close with unread bytes** ends the client's read with “connection reset” on Linux, after the bytes that were sent. The definition of `raw.rest()` allows for it (cases 12, 24, 28, 30, 31).
- **Socket buffers** are about 200 KB on Linux and 8 KB on macOS. Case 51 only needs less than 4 MiB.
- **Modes**: both systems ask for write permission on the socket file. The mode after `bind` depends on the mode mask on both; F2 sets it by an explicit change.
- **The longest path** is 108 bytes on Linux and 104 on macOS. The harness keeps the socket path at 100 bytes or less, and case 11 uses 200.
- **Accepted sockets** inherit the non-blocking flag on macOS and not on Linux. Case 4 reads a connection that has already ended, so it does not matter.
- **Abstract sockets** cannot be reached: a path of the configuration is absolute and holds no control character, and an environment value holds no zero byte.

I found no statement that is wrong for Linux. The risk that remains is the one of every hand-derived behaviour: it shows first in the check on GitHub.

## For the board

Dependency lines:

| Task | Depends on | Remark |
| --- | --- | --- |
| 150-api-server | 020, 014, 016 | Unchanged. The scope text loses “the stub engine, the workflow and daemon command groups” and gains “the socket file, the limits, the stop, the dispatch of every command” |
| 154-api-stub | 150, 016 | As proposed |
| 155-api-stub-reload | 154 | As proposed. Owes the kind B cases 174 to 204 of 016 |
| 151-api-runs | 154, 114 | In place of 150, 114 |
| 152-cli | 151, 155 | 155 for the tests of `pero reload` |
| 153-mcp | 152 | Unchanged |
| 160-dashboard-ui-command | 020, 150 | Recommended; today 020 |
| 161-dashboard-pages | 160, 016 | Unchanged |
| 300-assembly | 122, 133, 153, 161, 203, 212, 222, 232 | Unchanged; 155 is reached through 152 and 153 |

- **160.** By content 020 is enough to start it. Three reasons to wait for 150: one request per connection (N1) changes what a forwarder may assume; `workflow_schema` is the first read-only command that the binary serves; and `Served` gives its tests a server whose answers the test sets. If 160 starts before 150 is merged, give its designer N1, I1 and the note of section 12 first.
- **151 and 155** both extend the stub engine of 154. Note for 154: tests build the seed through functions, not through a literal that names every field, so that a field added by the later task does not break the frozen tests of the earlier one.
- **161.** Whether the pages need a stub daemon as a process is for its design (A1 gives none).

## For the main session

- **Before step 2a**, bring main into this branch if 120 or 100 has been merged by then. Both changed `tests/acceptance/Cargo.toml` and the list of `pero-acceptance` in `Cargo.lock` (100 by the record of the board, 120 by its new dependency), and 120 also changed `tests/acceptance/src/lib.rs`. If the two lines of this task are added on top of theirs, no frozen file conflicts later, and the freeze check does not show the lines of 120 as a difference.
- **Step 2a.** The acceptance crate cannot be built against the present `pero-api`. Ask the author to check `served.rs` and the target `api_server` against a stand-in under `target/` that only has the signatures of section 5.1, as the author of 130 did, and not to commit it.
- **Findings 10, 12 and 13** agree with the approved specification and can be honoured by the acceptance test author without a change of it: `Served::start` waits for the bind through `wait_for`, and `stopped` means that the thread has ended; `curl` gets `--disable` as its first argument and a cleared environment; cases 35 and 36 share one lock.
- **The freeze** will hold `tests/acceptance/src/served.rs`, `tests/acceptance/src/lib.rs` (two lines), `tests/acceptance/Cargo.toml` and `tests/acceptance/tests/api_server/`; `Cargo.lock` changes by one line.
- **Development.** The first commit gives `pero_api::server` the signatures of section 5.1, so that the skeleton target builds again; until then `scripts/check.sh` is red on this branch only.
- **Notes to pass on**, besides section 12 of the specification:
  - Contracts owner: the wording of 013, S1 for a fragment; a largest answer (A11); a sleep of the clock that does not follow steps of the system time (finding 8).
  - 133, 300 and 232: findings 2, 7 and 9, and the lock on the data root before the socket is touched (F5).
  - 301: finding 4.
  - 152: findings 1 and 6.
  - Every backend task: the last sentence of point 5.

## For the person

- **A1.** The stub engine is a value of the library and is served only in tests. No command of the binary starts a stub daemon, so before 300 nobody can try the CLI or the dashboard against a daemon by hand.
- **A3.** The socket file has the mode `0600` or `0666` and nothing else. There is no setting for a mode or a group. For a daemon with several users the folder of the socket decides who can connect.
- **A4.** A daemon that starts removes a socket file that nobody listens on, also at a configured path outside the data root. In two rare cases (two starts at the same moment; on macOS a living daemon with 64 open connections and 128 more waiting) it takes the socket of a living daemon. The guard, a lock on the data root, is planned for 300. I find that acceptable for this task, because the binary is a skeleton until 300.
- **A16.** With the mode `0600` the user id 0 is admitted next to the user of the daemon.
- **A7.** A stop waits up to 10 seconds for commands in flight and then drops them.
- **Linux.** The design was checked on macOS only, by the designer and by me. The required check runs on Linux, and it will be the first Linux run of this code.

## Leftovers

Mine, none of them tracked; also listed in `notes.md`:

- `target/review-150/` in the task worktree: the two prototypes and their build output. It goes with `cargo clean` in the worktree, or with the worktree.
- `/private/tmp/claude-502/s/192299795534/scratchpad/r150/`: 23 folders of the runs, with socket files and a few small files. They can only be removed by hand.
