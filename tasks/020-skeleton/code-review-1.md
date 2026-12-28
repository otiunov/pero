Verdict: approved

# 020-skeleton: code review 1

Reviewed: the local diff `git diff main...HEAD` of the branch `task/020-skeleton` at `f932a45` (main at `7e5a6b6`), both parts: the developer's code in `crates/pero`, `crates/pero-api`, `crates/pero-wrapper` and `crates/pero-workflow`, and the acceptance test harness and tests frozen at `cf6f9ef`. Checked against `tasks/020-skeleton/spec.md`, `test-cases.md`, `docs/concept.md` and `CLAUDE.md`.

Open: 0 P0, 0 P1, 0 P2, 8 P3. The P3 findings do not block; they are listed for the backlog, each with its owner.

`scripts/check.sh` is green. The frozen tests are unchanged: `git diff --exit-code cf6f9efa3815a146eafe633f81bacc8a5dfe52c4 HEAD -- tests/acceptance/` prints nothing.

## Findings

### P0, P1, P2

None.

### P3 (backlog)

1. **P3, `crates/pero-api/src/server.rs:243`. T2, T9. Owner: developer of 150.** The target given to `route` is `request.uri().to_string()`, which is not the request line: `http::Uri` drops a fragment. `POST /v1/run_start#frag` is routed as `/v1/run_start` and starts a run (probe, status 200), while `route("POST", "/v1/run_start#frag")` of the contracts refuses it. A target with `#` is not a valid HTTP/1.1 request, so by T9 no rule is broken and no client of Pero is affected; the note in `notes.md` (“the path and the query as they were sent”) is not exact. A query, an absolute form, `//`, `%20` and `/./` reach `route` unchanged and give 404 (probe).

2. **P3, `crates/pero-api/src/server.rs:287-297`. T5; role file, “behaviour the specification does not ask for”. Owner: designer of 150.** A `Dispatch` that returns a number that is no HTTP status is answered 500 with an `internal` error. No statement asks for it and no test shows it. The developer recorded it in `notes.md`; the alternative would be a panic, which the code rules forbid, so the code is right to do something. The specification of the server should name it, or `Dispatch` should return a type that cannot hold such a number.

3. **P3, `crates/pero-api/src/server.rs:52-60`. T1; concept, “the identity is the operating system user on the socket”. Owner: designer of 150.** Between `UnixListener::bind` and `set_permissions` the socket file has the mode that the umask leaves. With a usual umask (022) nobody else can connect; with a umask that leaves the file writable for a group or for all, another user can connect in that moment, the connection waits in the queue and is served later, and the stub backend admits every caller (decision D6). T1 asks for exactly this order, so the code follows the specification. Task 150 owns the permissions of the socket and should close the window (a folder that only the user may enter, or the umask around the bind in the platform module).

4. **P3, `crates/pero/src/daemon.rs:144-145`. Section 5.7; `CLAUDE.md`, “Errors”. Owner: designer of 300 (or the platform module).** The chain for a host name that cannot be read is `cannot read the host name: cannot read the host name: <error of the system>`, because `pero_platform::HostNameError::Os` has the same text as the message of section 5.7. The code follows 5.7 as written; the developer noted it. Nothing tests the line.

5. **P3, `crates/pero/src/tests.rs:308` and `:326`, `crates/pero-api/src/tests.rs:474-476`. Test cases 71, 82 and 55; `CLAUDE.md`, “Tests”. Owner: developer.** Three unit tests hang, and do not fail, when the code under test is wrong. Cases 71 and 82 give `daemon::start` a `shutdown` that never completes and expect an error: when the start does not fail, `serve` runs for ever. Mutant Y (the data root is not created) made case 82 hang until I stopped the test process by its process id. Case 55 yields until the first request reaches the dispatch, and waits for an answer that a server that serves connections one after another never gives. The tests are right as they are for the code as it is; the flaw is how a regression shows: as a job that runs into the 30 minutes of `.github/workflows/check.yml`, with no message. For 71 and 82 a `shutdown` that is complete already turns the hang into a failed `unwrap_err`.

6. **P3, `crates/pero-wrapper/src/launcher.rs:44-50`, `crates/pero-wrapper/src/command.rs:46-49` and `:65`, `crates/pero-wrapper/src/tests.rs:177`. W1, W4, W5; test cases 61, 63 and 65. Owner: designer of 120.** Three statements of the wrapper are implemented and shown by no test; each mutant passed every unit test and every acceptance test:
   - W1, “without changing the process group of the wrapper process”: mutant P gave the wrapper a group of its own. H9 and point 2 of H11 rely on W1: the group kill of a dropped `Daemon` ends its wrappers only because they stay in its group.
   - W4, “standard output and standard error connected to `/dev/null`”: mutant R let the command inherit both.
   - W5, “`ended_at` the time of the clock after `sh` had ended”: mutant N wrote `started_at` as `ended_at`. Every clock of this task stands still during a run, so `assert_eq!(result.ended_at, result.started_at)` of case 63 holds for any implementation.

   The cases of `test-cases.md` do not ask for these, and the developer's tests show what the cases ask. Task 120 rewrites this code; its cases should cover the three, the last one with a clock that moves between two readings.

7. **P3, `tests/acceptance/src/daemon.rs:46`. H7, H9; design review 2, finding 18. Owner: acceptance test author, after a specification review.** Still open, not new: every `Daemon` leads its own process group, so an interrupt from the terminal, which goes to the group of the test run, does not reach the daemons, and neither does anything else that ends the test process alone, such as a time limit of the tool that runs it. Nothing ends a daemon whose test process is gone. H9 covers a panic, not a killed test process. Nothing in the repository says how such daemons are found (`pgrep -fl "pero daemon"`). No daemon was left by any run of this review.

8. **P3, `tests/acceptance/src/daemon.rs:64-79`. H7; design review 2, finding 16, the half of the harness. Owner: acceptance test author, after a specification review.** Still open, not new: that `wait_ready` takes only a whole answer as ready, and not a connection alone, is checked by reading (case 100) and by no test. I read it: `daemon.rs:75-77` returns `Some` only for `Ok` of `exchange`, which is `Ok` only for a whole answer (`http.rs:87-137`).

The other half of finding 16 and finding 17 of design review 2 are closed by the developer's tests `a_shutdown_that_is_complete_already_ends_the_start_cleanly` (`crates/pero/src/tests.rs:338`) and the two extra requests of case 51 (`crates/pero-api/src/tests.rs:352-364`).

## Commands

Each ran with a time limit of ten minutes, on macOS (aarch64); the outputs are under `target/cr1-020/`.

| What | Result |
| --- | --- |
| `scripts/check.sh` (case 90) | Passes, ends with `all checks passed`. Unit tests: `pero` 17, `pero-api` 13, `pero-wrapper` 6, `pero-workflow` 1, `pero-contracts` 143, `pero-platform` 31. Acceptance: library 3, `skeleton` 43, `contracts_api` 85, `contracts_foundation` 92, `contracts_state` 50, `contracts_step_log` 57, `contracts_workflow` 74, `platform` 64. None failed |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Passes, no warning. It was answered from the cache of the developer's run of the same sources |
| `cargo build --workspace --locked` | Passes, no warning |
| `cargo test --locked -p pero-acceptance --lib --test skeleton` in a fresh copy of the tree with an empty target folder (case 91) | Passes: 3 and 43. The nested build of H3 works when nothing was built before |
| The same, twenty more runs, four at a time, to load the machine | 3 and 43 passed in every run |
| `git diff --name-only main...HEAD` (case 92) | Every path is one of section 9: `Cargo.lock`, the four crates with their two fixtures, `docs/open-questions.md`, `tasks/020-skeleton/`, and `tests/acceptance/` (`Cargo.toml`, `src/`, `tests/skeleton/`) |
| `cargo tree --locked -p pero -e normal -f '{p} {f}'` (case 93) | `tokio`: `io-util, macros, net, process, rt, signal, sync, time` and their helpers; no `rt-multi-thread`, no `full`. `hyper`: `client, http1, server`; no `http2`. The 21 packages new in `Cargo.lock` are all brought in by dependencies of section 8; no line of the lock file of main was removed or changed in version |
| `git diff --exit-code cf6f9ef… HEAD -- tests/acceptance/` | Prints nothing |

## Review cases, kind R

| Case | What I did | Found |
| --- | --- | --- |
| 94 | Read `crates/pero/src/main.rs` | `Cli::parse()` first (`:83`), then the clock once (`:97`), the logger, one runtime with `new_current_thread`, `enable_io`, `enable_time`, `build_local` (`:102-106`), and the three commands inside its `block_on` (`:107`). Mutant L (clock before the usage check) fails case 6. Holds |
| 95 | Searched the four crates for `send_signal`, `kill`, `start_kill`, `kill_on_drop`, `println!`, `eprintln!`, `dbg!`, `std::env::var`, `current_exe`, `std::thread`, `spawn_blocking` | No signal, no thread, no print. `std::env::var_os` only in the closure of `main.rs:111`; `current_exe` once, `daemon.rs:53`. Holds |
| 96 | Read `daemon.rs`; started and stopped a daemon in a probe | The three log lines are exactly those of section 7, the warning first; SIGINT and SIGTERM share one future (`:64-70`); exit code 0. Stopped while a step of two seconds ran: the daemon exited with 0 at once, the wrapper went on and wrote its result. Holds |
| 97 | Read `server.rs` | Caller read once per connection (`:185-188`); `unauthenticated` with the text of 5.7 (`:252-257`); an accept error ends `serve` and the socket file is removed (`:141-152`); `Permissions` removes the file (`:57-60`); `read_body` runs before every answer, on all four paths (`:246`), and decides from the bytes read, never from `Content-Length`; `auto_date_header(false)` and no timer (`:196-198`); no `unwrap`, no index, nothing that panics on input. Mutants A, B, C, D, AA fail tests. Holds |
| 98 | Read `backend.rs` and `engine.rs` | `internal` with the chain of the failure, also for `user_by_uid` (`backend.rs:125`, `:302-309`); the run is a `spawn_local` task (`:253`); its failure is logged at `error` (`engine.rs:50`); an error of `wait` is logged at `warn` and the result file decides (`:108-115`); a lost step leaves the run in `needs_attention` without `ended_at` and nothing more is started (`:210-215`, `:235-239`); no marker, audit record or log file; nothing reads old runs at start. Mutants H and J fail tests. Holds |
| 99 | Searched for every call that writes | Files are written only by `store::write_bytes` (`store.rs:105`) and by `run_wrapper` (`command.rs:86`), both through `write_atomic`. The daemon never names `result.json` for writing; the wrapper writes nothing else. The other calls create folders, bind the socket or remove the socket file. Holds |
| 100 | Read `tests/acceptance/src/` and `tests/skeleton/` line by line; searched for `try_wait`, `wait`, `kill`, `send_signal`, `output()`, `Instant`, `sleep` | See “The harness, path by path”. Real time only in `wait_for`, with the `allow` and its reason (`wait.rs:14-17`). Holds |
| 101 | Read every assertion of the 43 tests | No duration is asserted. Every compared time is `t0()` or a time the test wrote to the clock file (case 31). Holds |
| 102 | Read the documentation comments | Every public item of 5.2 to 5.6 has its comment. The module comments name the owners: `server` 150, `client` 152 (with 153 and 160), `cli` 152, `pero_wrapper` 120 and 121, `pero_workflow` 100; the stubs `settings` 130, `store` 110, `engine` 200 and 203, `backend` 140, 151, 111, 221, 222, `daemon` and `logger` 300, each with “task 300 removes this module” where it is a stub. Holds |
| 103 | Compared the five manifests with section 8 | Equal. Every dependency is `workspace = true` with only the features of section 8. The acceptance manifest differs from main by the two changes of section 8. Holds |
| 104 | Read `launcher.rs` and `command.rs` | `Exit::Signaled` with the number of the signal (`command.rs:58-64`); `Encode` before anything is started (`launcher.rs:37-40`); `Handover` after a failed write, with the standard input closed and nothing signalled (`:74-87`); `process_start` once, after the spawn and before the first write (`:63-70`). Holds |
| 105 | Read `daemon.rs` and `main.rs`; mutants K, Y, Z | Step 1 `:53-54`, step 2 `:61-62`, the `shutdown` future from the two handlers `:64-70`, bind `:106`, data root `:109`, log and `serve` `:132-133`. The socket file is removed when the data root fails (`:110`) and by `serve` itself. Nothing accepts before `serve`. Holds |

## The seams and the stubs

The public items of `pero_api::server`, `pero_api::client`, `pero_api::cli`, `pero_wrapper` and `pero_workflow` are those of sections 5.2 to 5.6, with the same names, signatures, variants, fields and messages, and nothing else is public. The one addition is `#[derive(Debug)]` on `Listener`, which takes nothing from a later task. The document between the two ends of the wrapper is `pub(crate)` and reads with `deny_unknown_fields`.

The stubs of `pero` are private and thin: five settings from the environment and nothing of the file or the defaults (130); no level and no check of access (140); paths, a folder and atomic writes, no store interface (110); one step, once, no timeout, no stop, no retry (200); one arm of the `Dispatch` (151). `Backend` has one field under `#[cfg(test)]`, the task of the last run, which the developer recorded; it changes nothing that the binary does.

## Design rules and code rules

Read for each rule on the path, and searched where a search can show it:

- The daemon writes only below the data root, apart from the socket file; case 32 and the unit cases with “nothing is created” show it.
- One writer per state file, every write through `write_atomic`.
- The step runs through the wrapper, `/bin/sh -c`, in a new process group, with `env_clear()` and exactly the variables of the document, on both ends (mutants E, F, G fail tests). A step gets no file descriptor of the daemon (probe below).
- Nothing of a step is in the arguments of the wrapper: the one argument is `wrapper`.
- UTC and the run id form: `RunId::new(now, entropy)`, `now` read once.
- D2, D5, D8, D17, T2, T4, T7 as in cases 96 to 98 and 105.
- No `unwrap`, `expect` or `panic` outside `#[cfg(test)]`; no `unsafe`, no `cfg(target_os)`, no `#[allow]`; no `anyhow`, no `Box<dyn Error>`, no `async-trait`; no `Instant`, `SystemTime`, `tokio::time` or sleep; the only `Send` bound is that of the logger's writer, which `log::Log` requires; `async fn` in `Dispatch`, used through generics; routes through `pero_contracts::api::route`, `hyper` 1 with HTTP/1.
- Names of a request are checked by the contracts (`[a-z0-9][a-z0-9_-]*`), so no path below a root can leave it.

## The harness, path by path (H15)

No path sends a signal for an id that the harness does not hold.

| Path | What happens |
| --- | --- |
| `HeldChild::collect_if_ended` (`child.rs:63-77`) | Calls `try_wait` only while held, and assigns the state in the statement of the call; an error counts as collected |
| `HeldChild::kill_and_collect` (`child.rs:82-90`) | Only while held: `Child::kill`, then the state from `Child::wait` in the statement of the call. Nothing between the look and the kill can collect the child |
| `Sandbox::run`, the watchdog (`sandbox.rs:210-228`) | The panic of `wait_for` is caught, the child is still held, `kill_and_collect`, then the panic goes on. On return the child is collected. Nothing can panic between the spawn and the `catch_unwind` |
| `Daemon::wait_ready` (`daemon.rs:64-79`) | One `collect_if_ended` per poll; a daemon that has ended is collected before the panic. On the watchdog the `Daemon` is still held and its owner drops it |
| `Daemon::wait_exit` (`:87-90`) | Collects; sends nothing. On the watchdog `self` is dropped while held |
| `Daemon::terminate` (`:94-97`) | `signal` looks at the state first (`:104`), builds the target from the id read at the spawn (`:107`), and calls nothing in between. A daemon that ended by itself and was not collected is still the child, as a process that has ended, so the signal reaches nothing else |
| `Drop` (`:114-125`) | Nothing when collected. When held: the signal for the group through the sender, then `kill_and_collect`. No result is looked at, so nothing panics during an unwind |
| A panic in a test | Every test declares the daemon after the sandbox, or holds it in a field before the sandbox, so the daemon is dropped first |
| Before the group exists | `process_group(0)` of `std` is done before `spawn` returns. A group signal that came earlier would name a group id that no other group can have while the child is not collected |
| The sender | `send_signal` is named once (`daemon.rs:22`). Cases 44 to 46 use a sender that records; they pass |
| Other waits | `Command::output` only for the nested build (`exe.rs:23-32`). No `waitpid` for any child, no signal handler, no changed disposition |

No test signals anything, `Daemon::pid` is only compared and looked up, every command of a test workflow ends at once, and every test that starts a run waits for it.

## Tests

Every kind U case, 50 to 83, has the test that `notes.md` names, and each shows what its case asks; finding 6 is about what the cases do not ask. The unit tests wait for futures of their own process, never for time, use Unix sockets in temporary folders and no network.

The frozen acceptance tests are met without anything in the product that looks for a test. Read for races:

- **Readiness.** A test acts only after a whole answer (D8), so the handlers and the data root are there. Case 11 signals right after the first answer and is safe for that reason.
- **The end of a step.** `wait_finished` polls `run.json`, which is written last (R2), after the wrapper has written the result and the daemon the step state. Every look that follows reads final documents.
- **The start of the wrapper process.** Read before the first byte of the step is written, while the wrapper cannot have ended (W3); the two fixtures read their input to the end.
- **Run ids in one second.** Case 31 starts two runs at the same clock time; a taken id is drawn again (E7), so they differ in every run.
- **“Recorded before the answer.”** Case 20 looks at the data root after it has read the answer in another process. That look cannot fail for a daemon that records the run a moment later (mutant J passes case 20); the statement is shown by unit case 77. This is a limit of a test from outside, not a dependence on timing.

No assertion depends on how fast a process is. In the 20 loaded runs and in the acceptance runs of 18 mutants no test failed that the mutant did not explain.

## Mutants

Each is one change of product code in a copy of the tree under `target/cr1-020/ws`, followed by the unit tests of the four crates and by `cargo test -p pero-acceptance --lib --test skeleton`. No mutant touches the harness, and none sends a signal.

| Mutant | Caught by |
| --- | --- |
| A. A route error is answered before the body is read (`server.rs`) | Unit case 83 only |
| B. The limit off by one (`>=`) | Unit case 53, acceptance case 24 |
| C. `auto_date_header(false)` removed | Unit case 52 |
| D. `serve` does not remove the socket file | Unit case 56, `a_shutdown_that_is_complete_already_ends_the_start_cleanly`, acceptance case 11 |
| E. The wrapper inherits the environment of the daemon | Unit case 65 only |
| F. The command inherits the environment of the wrapper | Unit case 62, acceptance case 15 |
| G. The command without its own process group (unit tests only) | Unit case 62; by reading, acceptance case 16 too |
| H. A lost step fails the run | Unit cases 80 and 81 |
| I. A step without `timeout` is accepted | Unit case 75 |
| J. `run.json` is not written before the answer | Unit case 77 only |
| K. The socket file stays when the data root cannot be created | Unit case 82 |
| L. The clock is created before the usage is checked | Acceptance case 6 |
| M. The wrapper does not get `PERO_TEST_CLOCK` | Unit case 65, acceptance cases 14 and 19 |
| Y. The data root is not created at the start | Acceptance case 10, `a_shutdown_that_is_complete_already_ends_the_start_cleanly`; unit case 82 hung (finding 5) |
| Z. The data root is created before the bind | Unit case 71 |
| AA. The mode of the socket file is not set | Unit case 50 |
| N. `ended_at` of the result is `started_at` | Nothing (finding 6) |
| P. The wrapper gets a process group of its own | Nothing (finding 6) |
| R. The command inherits standard output and standard error | Nothing (finding 6) |

Not run, on purpose: any change of the held and collected checks of the harness (read instead, and cases 44 to 46); connections served one after another (it hangs case 55); the start of the process read after the handover, and the two last writes of a run in the other order (neither can fail a test in every run; both read as correct).

## Probes

Run through the harness in the copy of the tree, each in its own sandbox; every command ended by itself.

- Six request targets: only `/v1/run_start#frag` differs from `route` (finding 1).
- The standard error of a daemon that is started and stopped is the three lines of section 7.
- `ls /dev/fd` as the command of a step prints `0 1 2 3 4`, the same as `env -i /bin/sh -c 'ls /dev/fd'` outside Pero: a step gets no file descriptor of the daemon or of the wrapper beyond the three standard ones.
- A daemon stopped while a step ran: exit code 0; the wrapper wrote `Exited { code: 0 }`; `run.json` and the step state stay `running`, as R5 says.
- A run of `hello` finished while a slower run was still `running` (R4).
- A client that shuts down its sending side right after the request is still answered, for a routed and for a refused request.

## Linux: read, not run

Nothing of this branch has run on Linux; the first run is GitHub Actions at publish. The clippy run for the Linux target only compiles. By reading I expect no difference, for these reasons:

- **Socket paths.** The harness keeps them at 100 bytes or less; the unit tests bind in the temporary folder of the system, which is short on Linux.
- **`/bin/sh`.** The test commands and the two fixtures use only POSIX shell, programs at paths that exist on both systems, and `ps -o pgid=` and `ps -o args=`, which `procps` has. Case 62 allows `PWD`, `OLDPWD`, `SHLVL` and `_`, which covers `dash`.
- **Process groups.** `process_group(0)` of `std` and of Tokio on both spawns.
- **The start of a process.** Read right after the spawn; `/proc/<pid>/stat` is there from then on, also for a process that has ended and is not collected.
- **A closed connection.** No test sends more than `MAX_REQUEST_BYTES + 1` bytes, and the server reads every byte of such a body before it answers, so it never closes with unread bytes. `http_request` reads the answer and nothing after it. Case 43 and case 42 accept the reset that Linux gives; in case 43 the answer is in the queue of the client before the reset, and Linux gives queued bytes first.
- **The peer.** `peer_cred` of Tokio is `SO_PEERCRED` there.

Not verified by a run: all of the above, case 43 in particular; the mode `0600` of a socket file as `stat` shows it; the environment that `dash` exports in cases 15 and 62; the nested build of H3 inside the test run of the Linux runner.

## Leftover

Recorded in `notes.md`, section “Code review, iteration 1”. No process is left: `pgrep -fl "pero daemon"` and `pgrep -fl "pero wrapper"` find nothing. The tracked files are as committed.
