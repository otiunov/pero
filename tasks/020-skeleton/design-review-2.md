Verdict: approved

# 020-skeleton: design review 2

Reviewed at 90e4420: what changed since 71377f8 in `spec.md`, `test-cases.md`, `notes.md` and the section `## 020-skeleton` of `docs/open-questions.md`, against `docs/concept.md`, `CLAUDE.md`, the specifications of 012 and 013, the code of `pero-contracts` and `pero-platform` on main, and the sources of `std` 1.101.0, Tokio 1.55.1 and `hyper` 1.13.1.

Open: 0 P0, 0 P1, 0 P2, 3 P3. All fifteen findings of review 1 are closed. The three P3 findings are new; they are numbered 16 to 18 and listed in the backlog table at the end.

## The blocking findings of review 1

### Finding 1 (P0), a signal to a reused id: closed

H15 with H6 to H9 and H11, decision D16, assumption A18, cases 44 to 46 and 100. I found no path on which a signal goes to an id that is not a process or a group the test started and still holds.

| Path | What the harness does | Why it is safe |
| --- | --- | --- |
| `Sandbox::run`, the child ends | `try_wait` returns the status; collected in the same statement; nothing is sent afterwards | No signal |
| `Sandbox::run`, the watchdog | The last `try_wait` returned “not ended”; `Child::kill`, then `wait` | Nothing collects between the two; a child that ended in that moment is still not collected, so the id is still its own. Only the process is signalled, never a group: this child leads none |
| `try_wait` returns an error | Collected, by H15 | `std` stores no status on an error (read in `Process::try_wait` and `wait`), so its own guard in `kill` would not hold here; the wider rule of H15 is the one that is needed |
| `wait_ready` finds that the daemon has ended (the path of review 1) | Collected, then the panic; the unwinding drops the `Daemon`; `Drop` sends nothing | Cases 44 and 45, with a sender that only records |
| A watchdog panic in `wait_ready`, `wait_exit` or `terminate` | The child is held; `Drop` sends the kill for the group, calls `Child::kill`, waits | Not collected, so the id and the group are the child’s |
| The daemon exits by itself between two calls, then `terminate` | Still held: the signal goes to the process id of a child that has ended and is not collected; then `wait_exit` collects it | The system keeps the id until the parent waits |
| The same, then the `Daemon` is dropped; wrappers of the daemon still run | The kill for the group reaches the wrappers | The leader is not collected, so the group id cannot be anything else; the members are the daemon and its wrappers (W1), never a step (W4) |
| The daemon is collected while wrappers of it still run | Nothing is sent | Right: from then on the number is taken only while a wrapper lives, and the harness cannot see when the last one ends |
| The moment before the group exists | None exists for the caller | `std` either passes `POSIX_SPAWN_SETPGROUP` or calls `setpgid(0, 0)` in the child before `execvp`, and `spawn` returns only when the pipe to the child closes at the exec; a failed `setpgid` makes `spawn` return an error, so there is no `Daemon`. And POSIX gives a new process no id that is an active process group id, so no foreign group with the number of the child can exist |
| Two daemons in one test (case 30) | Each `Daemon` signals only the number of its own `Child` | Both are uncollected at the same time, or the earlier one is collected and sends nothing; a number that a later daemon got by reuse is then signalled only by its new owner |
| A panic in the middle of a harness function | The state is written in the statement that waits; a probe never panics; `Drop` never panics | The state that `Drop` sees is always the true one |
| The test process is killed, or panics before the `Daemon` value exists | Nothing is sent | A leak, not a wrong signal (A18; finding 18) |
| A test process that ignores SIGCHLD | Waits of `std` end with an error; H15 counts that as collected | H11, point 5. In such a process the nested build of H3 fails in `Command::output` too, so no `pero` child is ever held |

The two questions about a group whose leader has ended:

- **Is the group kill still safe?** While the leader is not collected, yes, by the rows above. After it is collected the harness sends nothing, which is the only safe choice.
- **Is it still wanted, so that no step is left behind?** It never was what keeps steps from staying: a step has its own group (W4), and no signal of the harness reaches it. Steps and the wrappers of a collected daemon end by themselves: every command of a test workflow ends at once, a wrapper only waits for its `sh`, and a wrapper that has not been given its step sees the end of its input when the daemon is gone. The group kill serves a failing test only, where it ends the wrappers of a daemon that is still held. That is consistent, and A18 says it.

The rule can be implemented with `Command::process_group`, `Child::id`, `try_wait`, `wait` and `kill` of `std` and with `Pid::new`, `SignalTarget`, `Signal` and `send_signal` of `pero_platform`. No `unsafe` is needed; the acceptance crate forbids it. Read in `std` 1.101.0: `kill` sends nothing once a status is stored; `try_wait` and `wait` wait for the child’s own id only, never for “any child”, so no other child of the test process is collected by accident.

### Finding 2 (P1), the lost step: closed

R2, D17, A19, cases 80, 81 and 98. The row “No usable result” gives the step `lost` and the run `needs_attention` without `ended_at`. That is the concept (“State files”, “Process tracking”): a step that the stub accepts has no `safe_to_restart` (E5), which means not safe. It agrees with the 012 types on main: `RunStatus::NeedsAttention` is not finished, `RunState::ended_at` is “when the run reached a finished status”, and `Attempt::ended_at` of a lost attempt is “when the daemon found it lost”. The failure hook that the concept fires on entering the status cannot exist here, because E5 refuses a workflow with hooks. No acceptance case produces a lost step; `wait_finished` would not return for one, which only ends a failing test.

### Finding 3 (P2), readiness: closed

D2, D5, D8, D14, A21, H7, cases 10, 11, 82 and 105.

- The handlers are installed in step 2, before the bind. `tokio::signal::unix::signal` registers the handler and the listener when it is called (`signal_enable`, then `register_listener`, read in Tokio 1.55.1), so a signal between step 2 and step 5 is delivered to the `shutdown` future and not lost.
- The data root is created after the bind and before `serve`; nothing accepts before `serve`. An answer needs an accepted connection, so an answer cannot be seen before step 5.
- H7 counts a whole HTTP answer and nothing less. A probe that connected between `bind` and `serve` waits in the queue of the socket and is answered after step 5; a daemon that fails in step 3 or 4 closes the socket, the probe fails, and the next poll collects the child.
- Later tasks: `Listener::bind` and `serve` are two calls, so 150, 212, 222, 231 and 300 can put start work before the bind or between the two, and section 10 tells each of them. A long start only makes the probe wait. The rule they must also keep is the last sentence of D8, that an idle daemon writes nothing while the test clock stands still; the notes for 212, 222 and 231 say it.

Finding 16 is about how these two rules are tested.

### Finding 4 (P2), the moment of the process start: closed

W1, W3, cases 65, 80 and 104, and the safety rule for fixture scripts. The start is read after the spawn and before the first byte of the document. For a wrapper that works no race is left: the process exists when `spawn` returns; `pero wrapper` reads its input to the end before it can end, and `start` closes that input only after the read; and the start text of a process does not change at the exec (014). Case 80 is now deterministic: the fixture lives until its input ends, so the handover cannot fail and the result is the `lost` row.

What remains is said in W3 and is not reachable in the tests: a wrapper that fails before it reads its input, which here could only be a clock that cannot be created, and the harness replaces the clock file by a rename (H2).

### Finding 5 (P2), an answer before the request is read: closed

T2, T4, T7, D15, A20, H12, K1, cases 24, 43, 53, 58, 83 and 97.

- **Every case that talks to the daemon is the same on both systems by construction.** No test body is longer than `MAX_REQUEST_BYTES + 1` bytes (safety rule), the server takes every byte of such a body before it answers (T4), and the harness sends one request per connection and nothing after it (H12). So the daemon never closes a connection with unread bytes, and the Linux reset is never set. This does not depend on the reading of the kernel source. Read in `hyper` 1.13.1: a body with a `Content-Length` is known to be complete with its last byte (`poll_read_body` goes to `KeepAlive` when the decoder is at its end), so a body of exactly one byte beyond the limit leaves nothing unread and the read side is not closed.
- **Case 43, and the promise of H12 for a peer that does answer early, do depend on it.** I read the same file, `net/unix/af_unix.c` of Linux 6.12, and it says what the specification says: `unix_release_sock` sets “connection reset” on the peer when its own receive queue is not empty; `unix_stream_read_generic` looks at that error only when the queue of the reader is empty (“POSIX 1003.1g mandates this order”), so the bytes of the answer come first; a write after the close fails, with “broken pipe” or with the pending error itself, and H12 ignores an error of the write. A reader that takes exactly the answer therefore gets it whole.
- **Not run on Linux.** The Docker daemon of this machine is not running and I did not start it; no other Linux system is at hand.
- **The risk at publish:** if that reading were wrong, case 43 alone would fail on Linux in GitHub Actions. It is a frozen test of the harness, so the repair is a test change through specification review and one more push. Nothing in the product and no case that talks to the daemon depends on it. I rate the risk as low.

T4 reads one byte, or one frame, beyond the limit to learn that a body is longer, where 013 S3 says “reads at most”; T4 keeps at most the limit, which is the only reading that works for a body without a length. D15 and A20 record the difference to 013 S1 and S3, and 150 owns the server.

## The P3 findings of review 1

All ten are closed: A6 and A9 (6); `sh -c 'exit 3'` and `"true"`, with the note for 220 (7); cases 9 and 11 freeze only the prefix and the socket path, and the notes for 150 and 152 list every frozen case (8); section 5.3 is only added to (9); E5 and case 75 refuse a step without `timeout` (10); T6 and case 52 forbid the `Date` header, and `hyper` without a timer applies no default timeout and does not panic (11); A7 names the moment under the mode mask (12); D2, section 5.7 and cases 58, 70, 82, 97 and 98 (13); one file per task in the harness (14); `impl Default for Sandbox` (15).

## New findings

### 16. P3: the two rules that close finding 3 are checked by reading only

- **Where:** H7 and D5; cases 100 and 105. `CLAUDE.md`, “Tests” (the harness is frozen, and the skeleton test must pass after every task).
- **What is wrong:** that `wait_ready` needs a whole answer, and that a stop asked for before step 5 ends the daemon cleanly, are kind R. Cases 10 and 11 pass in nearly every run also with a harness that takes a connection as ready, so a slip there would show only as a rare failure in later tasks.
- **What resolves it:** a unit case of the harness with a recording daemon of a command that lives a few seconds and a listener of the test at the socket path that closes its first connection without an answer and answers the second: `wait_ready` returns only after the second. And a U case in `pero` that runs the start from step 3 with a `shutdown` that is already complete: the result is success, the data root exists and the socket path does not.

### 17. P3: a route error with a body that is too long has no case

- **Where:** T2 and T4; cases 51, 83 and 97. 013, statements S1 and S3.
- **What is wrong:** T2 says the route error decides before the body does, and T4 says the body is still read up to the limit. No automated case sends both failures at once, so a server that answers 413 for `POST /v1/nope` with 1 048 577 bytes passes everything but the reading of case 97.
- **What resolves it:** one more request in case 51 or 83, with the expected status 404.

### 18. P3: nothing says how daemons that a killed test run left behind are found

- **Where:** A18, H7 (`process_group(0)`), section 10, the note “All tasks that use the harness”. `CLAUDE.md`, “Cleanup” (what cannot be removed is recorded).
- **What is wrong:** a daemon of the harness leads its own process group, so a time limit that kills a test run together with its group does not reach it, and A18 says only that it then stays. The sessions of this loop run the tests under time limits, so idle daemons can pile up on the person’s machine with no record.
- **What resolves it:** one sentence in that note or in A18: after a test run that was killed, the session lists the processes whose command line ends with `pero daemon` and records them in `notes.md`, and stops by process id only those it can show to be its own.

## Also checked

- **New decisions and statements against unchanged parts.** D14 to D17, D8 and H15, A19 to A21, cases 43 to 46, 82, 83 and 105: no contradiction found with the unchanged statements, with section 5.8, or with the coverage table; every new statement has a case, of kind R where no test can show it (an error of `try_wait`, an answer from `Content-Length` alone). The section in `docs/open-questions.md` has A19 to A21 and the reworded A6, A7, A9 and A18; none contradicts the concept, and the concept gives no order for the start.
- **Cases 44 to 46** can be written as specified: `Signal` and `SignalTarget` compare for equality, `catch_unwind` leaves the `Daemon` in the collected state, and in case 46 the recorded kill for the group is not sent, so it is `Child::kill` that ends the daemon. Cases 44 and 45 start `/bin/sh` and need no `pero`, so they can run before any daemon is started.
- **What review 1 confirmed** (the seams, the stubs private to `pero`, access before 140, the socket path length, no split, the nested build) stands; I found no concrete defect in it. E5 holds against the 011 types on main: a workflow with one plain step writes exactly `format`, `name` and `steps` with `id`, `run` and `timeout`.

## What was run

Nothing was built and no probe was run. I read sources and ran `docker info` once, which reported that no daemon is running. No process was started that outlived its command, no signal was sent, and no file was written outside this review and `notes.md`.

## Backlog: the P3 findings that remain open

| # | Where | What to do |
| --- | --- | --- |
| 16 | H7, D5; cases 100, 105 | Add a harness unit case that shows `wait_ready` does not take a connection without an answer as ready, and a U case in `pero` for a start whose `shutdown` is already complete |
| 17 | T2, T4; cases 51, 83 | Add a request with an unknown route and a body of 1 048 577 bytes; expected status 404 |
| 18 | A18; section 10, “All tasks that use the harness” | Say how daemons left by a killed test run are found and recorded |
