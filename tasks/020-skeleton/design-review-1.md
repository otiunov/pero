Verdict: changes requested

# 020-skeleton: design review 1

Reviewed at a50c2a5: `spec.md`, `test-cases.md`, `notes.md` and the section `## 020-skeleton` of `docs/open-questions.md`, against `docs/concept.md`, `CLAUDE.md`, the specifications of 010, 012, 013 and 014, and the code of `pero-contracts` and `pero-platform` on main.

Open: 1 P0, 1 P1, 3 P2, 10 P3.

The shape of the design holds: the seams, the stubs private to `pero`, the harness and the way it finds the binary. The blocking findings are about single statements. Each is resolved by a sentence or two in the specification and a changed test case; none asks for a new decision or a split.

## Findings

### 1. P0: the harness can kill a process group after it has collected the daemon

- **Where:** H7, H8, H9, H11; test case 100. Concept, “Process tracking” (“PIDs are reused by the operating system”).
- **What is wrong:** H9 kills the process group of every `Daemon` “that was not consumed by `wait_exit` or `terminate`”. H7 lets `wait_ready` find that the daemon “has exited” and panic. The only way `std` gives to see an exit is `Child::try_wait`, which collects the child, and from that moment its id is free. The panic then drops the `Daemon`, and H9 sends the kill signal to the group with that id. H11 forbids exactly this (“has not yet waited for”), so H9 and H11 contradict each other, and no statement says how `Drop` knows. The same path opens when anything panics in `wait_exit` or `terminate` after `wait_for` saw the exit. `Child::kill` of `std` sends nothing after a wait, for this reason; `pero_platform::send_signal` has no such guard. This is the common path during development: every test whose daemon fails to start takes it. A reuse of the id within that moment is unlikely, but the signal is a kill of a whole group, and the group can then belong to anything of the user’s account.
- **What resolves it:** state in H7 to H9 that a `Daemon` records that its child is collected at the moment `try_wait` or `wait` returns a status, in `wait_ready`, `wait_exit` and `terminate` alike, and that a `Daemon` in that state sends no signal, in `terminate` and in `Drop`. If the group of a daemon that died by itself should still be killed, `wait_ready` must see the exit without collecting (`pero_platform::process_start` gives `Ok(None)` for a process that waits to be collected), signal, and only then wait. Add the state to what case 100 checks.

Checked and sound in the same area: the id is `Child::id()` of an own child and is never read from a file; `process_group(0)` is applied before `spawn` returns, so the group exists when the first signal can be sent; a group with the id of a child that is not collected can only be that child’s group; `Child::kill` in H6 is guarded by `std`; no product code signals (D7, D9).

### 2. P1: a lost step ends its run as `failed`, against the concept, and nothing records it

- **Where:** R2, the row “No usable result”; test cases 80 and 81. Concept, “State files” (“Needs attention”) and “Process tracking”; `CLAUDE.md`, “Source of truth”.
- **What is wrong:** the concept gives a run whose lost step is not safe to restart the status “needs attention”, and a step without `safe_to_restart` is not safe to restart (011, A14). The stub writes `failed`. Every other departure of the stub has an assumption and an owner; this one is in neither section 11 nor `docs/open-questions.md`.
- **What resolves it:** an assumption with the owner 203 (until then a lost step fails its run, because no command could resume or cancel it), or the status `needs_attention` in that row. One line either way.

### 3. P2: “ready” is reached before the daemon is ready

- **Where:** H7, D2, D5; test cases 10, 11 and 21 to 27. `CLAUDE.md`, “Tests and time” (a test never depends on how long something takes) and “Tests” (the skeleton test passes after every task).
- **What is wrong:** `wait_ready` returns when a connection succeeds. That is true from `bind` on, because the system queues the connection; D2 creates the data root only after that, and no statement says when the handlers of D5 are installed. Three results:
  - Case 10 asserts at once that the data root is a folder. It can run between `bind` and the creation.
  - Case 11 sends SIGTERM at once. If the handlers are registered when the `shutdown` future is first polled, which is the natural way to write it with `tokio::signal`, the signal ends the daemon without an exit code and the socket file stays. With a poll every 5 ms the window is hit, by estimate, in the order of one run in a hundred.
  - Later tasks put start work between `bind` and `serve`: accepting the workflows of the spaces (222), the system space (231), recovery (212). Cases 21 to 27 compare trees of the data root taken right after “ready”, and every case that starts a run needs its workflow accepted by then.
- **What resolves it:** in D2 and D5, the handlers of both signals are installed before the socket is bound, and the daemon answers no request before its start work is done. In H7, ready means that an HTTP request was answered, with any status, not that a connection was taken. A note for 150, 212, 222 and 231 that the frozen tests rely on this.

### 4. P2: when the process start is read is left open, and two outcomes depend on the scheduler

- **Where:** W3, R1 step 3; test cases 14 and 18 (kind A), 65 and 80 (kind U). 014, statement PS5.
- **What is wrong:** W3 reads the start of the wrapper process “once in `start`”, without saying when. Read after the document is handed over, a wrapper that has already ended gives `None` (PS5: a process that waits to be collected is not running), and cases 14 and 18 require `Some`. On a loaded runner that is a matter of one lost time slice. Case 80 depends on it by construction: `sh wrapper` exits within a millisecond without reading its input, so the write of the document can fail with a broken pipe, which is `StartError::Handover` and the `start_failed` row, or the start can be read from a process that has ended, which gives no `process`. Both differ from the `lost` row with a `process` that the case expects.
- **What resolves it:** W3 says that the start is read right after the process is started and before the document is written; a wrapper cannot end normally before its input ends. Case 80 uses a fixture script that reads its standard input to the end and exits without a result, as case 65 already uses one.

### 5. P2: an answer that comes before the request is read ends with a reset on Linux, and H12 does not say what that gives

- **Where:** H12, T2, T4; test cases 22 and 24. 013, statements S1 and S3; `CLAUDE.md`, “Push once per task” (the Linux run happens only after the push).
- **What is wrong:** T2 answers a route error without reading the body, and 013 S3 lets a server answer `too_large` from `Content-Length` alone, which T4 does not exclude. `hyper` then tries one read of the rest and closes (`poll_drain_or_close_read`, read in `hyper` 1.13.1). On Linux a Unix stream socket whose peer closed with unread data fails the next read with “connection reset” once the buffered answer is taken (`unix_release_sock` sets the error; taken from the kernel source, not run here). On the Mac of the loop the same exchange ends cleanly: probed with a short and a long body, the reader gets the whole answer and then the end. H12 reads “to the end of the connection” and does not say what a failed read after a complete answer gives. So `http_request` can panic on Linux only: in case 24 when the server uses the header, and in case 22 whenever the body arrives after the server’s one read.
- **What resolves it:** in H12, the answer is complete when the header and `Content-Length` bytes of body are read; an end or an error after that is ignored, an error before it panics; the header and a short body go out in one write. In T4, one sentence on whether the server may answer from the header alone. A note for 150 and 152: the client of `pero_api` meets the same reset with a large body.

### 6. P3: two assumptions misstate the concept

- **Where:** A6 and A9, in section 11 and in `docs/open-questions.md`. Concept, “Example workflow” (the table “What every step receives”) and “Intervals and memory between runs”.
- **What is wrong:** A6 says the concept names no variable and that `PERO_RUN_ID` is not in it. The concept lists five that every step receives (`PERO_RUN_ID`, `PERO_OUTPUT_DIR`, `PERO_INPUTS_DIR`, `PERO_INTERVAL_START`, `PERO_INTERVAL_END`) and `PERO_CONTEXT_FILE`; it writes them with escaped underscores, so a search for the plain name finds nothing. A9 speaks of every manual run, and the concept defines the interval of a manual run of a workflow with a schedule.
- **What resolves it:** A6 records that the skeleton passes one of the six and that 200 owns the rest. A9 is limited to a workflow without a schedule, which is all the stub runs (E5).

### 7. P3: `exit 3` and `exit 0` may not pass the preflight check that later guards these workflows

- **Where:** the workflows `fail` and `noop` of `test-cases.md`; decision D5. Concept, “Preflight check”, layer 2 (“the program of every command … is found in the PATH”).
- **What is wrong:** `exit` is a shell builtin and no program of `/usr/bin:/bin`. If 220 checks the first word, the gate does not accept the two files and frozen cases 19 and 32 answer `not_found`.
- **What resolves it:** `sh -c 'exit 3'` and `true`, or a note for 220.

### 8. P3: frozen texts and cases that the notes do not name

- **Where:** test cases 9 and 11; section 10, the notes for 150 and 152; decision D5.
- **What is wrong:** cases 9 and 11 freeze the text `cannot connect to the daemon on the socket`, which no assumption names. The note for 150 lists cases 20 to 28 and leaves out 11 (exit code 0 and the socket file removed), 30 and 42; the note for 152 leaves out the text of case 9.
- **What resolves it:** loosen case 9 to the prefix `pero: ` and the socket path, or name the text in A11; complete the two notes.

### 9. P3: D2 covers only the call site in `crates/pero/src/`

- **Where:** decision D2; section 4 (“`client` … used by 153 and 160”).
- **What is wrong:** 160 starts right after this task and calls `pero_api::client::Client` from `pero-dashboard`. 152, which owns the client, comes later and would have to change a crate it does not own.
- **What resolves it:** D2 says that the items of section 5.3 are only added to.

### 10. P3: a step without `timeout`

- **Where:** D8 against E5; test case 75. Concept, “Reliability” (“Timeout for every step, required”).
- **What is wrong:** D8 says the stub runs a step “with `id`, `run` and `timeout`”. E5 refuses only a step with another member, so a step without `timeout` runs, and the product will not accept it.
- **What resolves it:** E5 names the case, and case 75 gets it.

### 11. P3: `hyper` writes the system time into every answer

- **Where:** T6. `CLAUDE.md`, “Tests and time” (a process on the test clock takes its time only from the file).
- **What is wrong:** the HTTP/1 server of `hyper` adds a `Date` header from the system clock unless `auto_date_header(false)` is set. No lint sees it.
- **What resolves it:** T6 says that an answer has no `Date` header and that the server sets no `hyper` timer.

### 12. P3: the socket file is open for a moment under a wide mode mask

- **Where:** T1, D6, A7.
- **What is wrong:** between `bind` and the change to `0600` the file has the mode that the mask leaves. With a mask that lets group or others write, a caller that connects in that moment is let in by D6.
- **What resolves it:** a note for 150, which owns the permissions; for the skeleton a sentence in A7 is enough.

### 13. P3: statements without a case, and failures without a rule

- **Where:** D1, D2, K1, T1, E2; test cases 50, 58, 70, 73.
- **What is wrong:** no case covers the setting that is not valid UTF-8, `ClientError::Request` and `Transport`, `BindError::Permissions`, or the `internal` arm of E2. D2 does not say what a failure of `current_exe`, of `host_name`, of creating the data root or of `serve` gives, nor whether the socket file is removed when the data root cannot be created.
- **What resolves it:** one more line in case 70; kind R for the rest; one sentence in D2.

### 14. P3: seven parallel tasks will extend one frozen library

- **Where:** section 10, “All tasks that use the harness”; section 5.8. `CLAUDE.md`, “Tests” (the freeze check).
- **What is wrong:** every part task changes `tests/acceptance/src/` through its acceptance test author. With everything in a few shared files, each of those branches conflicts with the others, and the freeze check must be read by hand as it is for `Cargo.toml` today.
- **What resolves it:** the note asks a later task to add its helpers in a file of its own and to touch `lib.rs` by one line.

### 15. P3: `Sandbox::new()` fails the linter as written

- **Where:** section 5.8. `scripts/check.sh` (`-D warnings`).
- **What is wrong:** a public `new()` without arguments on a type without `Default` is `clippy::new_without_default`.
- **What resolves it:** list `impl Default for Sandbox`, or name the `allow`.

## The points the main session asked about

- **Seams.** `Dispatch` with `answer` and `serve`, `Client`, `RunArgs` with `run`, `Launcher` with `StepStart` and `StartedStep`, and `parse` each grow by addition for what their owners must add (the full `Dispatch`, options of `run`, the timeout and the log file of a step, validation). None contradicts a Technical decision: one `LocalRuntime` (`build_local` is stable in Tokio 1.55.1, checked in its source), `Rc<D>` and no `Send` bound, `async fn` in a trait used through generics, arguments type plus async function, output through a writer, the wrapper through `current_exe`, the step on standard input and nothing in the arguments. The stubs private to `pero` are honest stubs. The board lines of 120, 150 and 152 describe some work that this task does in minimal form (the socket server, `sh` in a process group with the result file, the client); section 4 says what stays with each owner.
- **Design rules on the one path.** One writer per file and `write_atomic` for every file (R3); the step in its own group with exactly the given environment (W4; `std` resets SIGPIPE and the signal mask for the child); UTC and the run id form; nothing written outside the data root but the socket file. Reading the workflow from the space folder is a stub that says so (D7, A8), and the layout is marked as provisional and owned by 110 (5.7, A15); no acceptance case knows a path below the data root.
- **Access before 140.** As 013 advises, with B1 and half of B2 kept and B3 not; safe with the mode `0600`, apart from finding 12.
- **The nested build.** Sound, and no simpler standard way exists: `CARGO_BIN_EXE_pero` is set only for the tests of the package `pero`, artifact dependencies are unstable, and a path computed from the test executable can name a stale binary. Checked in “Experiments”. The cross-target lint runs no test, so it never starts the build. The socket path is handled (at most 100 bytes, else a folder in `/tmp`; the limits are 104 on macOS and 108 on Linux).
- **Flakiness.** Findings 3, 4 and 5. The other cases wait for an event, compare times of the test clock only, and survive a second run id in the same second (E7 draws again).
- **Frozen things.** The syntax and output of `pero run` (A1), the exit codes (`CLAUDE.md`, A11), the five variable names (A2; the concept names one), `PERO_RUN_ID` (the concept, see finding 6). Finding 8 lists what is frozen without a record.
- **Size.** One pull request. The estimate of 3 300 lines looks low to me, 4 000 to 4 500 is more likely, and that is still below the earlier pull requests. A split at the wrapper would only delay the end-to-end test.
- **Assumptions.** A1 to A5, A7, A8 and A10 to A18 are each the simplest decision that does not contradict the concept. A6 and A9: finding 6. Decided silently: finding 2.

## Experiments

- The probe that `notes.md` describes ran `build --offline -p app --bin app` on a crate without dependencies, which is not the command of H3, so it was run again in that form. A throwaway workspace in `target/review-020/probe/`, with Cargo 1.101.0 on macOS: a binary crate that uses `env!("CARGO_PKG_NAME")`, a library with a feature that only a dev-dependency of the test crate turns on, and a test that runs `cargo build --workspace --bin app --message-format=json`. After `cargo build --workspace --locked`, the nested build inside `cargo test --workspace --locked` took 36 ms, reported every artifact as fresh and did not wait for the build lock; the binary kept the feature set of the plain build; a second `cargo build --workspace` was fresh again. From a clean target, `cargo test -p acc` built the binary inside the test, and a second test that asked at the same moment waited for the lock and got the same path. Test executables are in `target/debug/build/<package>/<hash>/out/`, as `notes.md` says.
- A Python script with a Unix socket pair, for finding 5: on macOS the reader gets the whole answer and a clean end in all four variants. Linux was not run.
- No process was left running: the probes started only `cargo` and `python3`, which ended by themselves.
