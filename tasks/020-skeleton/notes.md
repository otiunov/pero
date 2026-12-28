# 020-skeleton: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 020-skeleton` of `docs/open-questions.md` with the assumptions A1 to A18.

### Probes

Run in a throwaway Cargo workspace under `target/design-020/bindep-probe/`, with Cargo 1.101.0 on macOS, to settle how an acceptance test finds the `pero` executable (decision D12):

- A dependency with `artifact = "bin"` is refused: it needs the unstable `-Z bindeps`.
- A test executable of the acceptance package is at `target/debug/build/<package>/<hash>/out/<name>-<hash>`, so the binary of another package is not at a fixed place relative to it, and `cargo test -p <acceptance package>` alone does not build that binary.
- A nested `cargo build --message-format=json` started by a running test works: it does not block on the build lock, takes about 30 ms when the binary is fresh, builds it when it is not, and names the executable in a `compiler-artifact` message. `cargo build --workspace --bin <name>` builds only that binary.
- At run time a test has `CARGO` and `CARGO_MANIFEST_DIR` in its environment.

Nothing else was prototyped. The other seams rest on documented behaviour of the crates of `[workspace.dependencies]`: `hyper` 1 HTTP/1 connections need no `Send` and run under `spawn_local`; `tokio::net::UnixStream::peer_cred` gives the user id of the peer on Linux and macOS; `tokio::process::Command::process_group(0)`; `tokio::runtime::Builder::build_local` is stable in Tokio 1.55 and `enable_time` needs the feature `time`.

### Leftover

- `target/design-020/` in the task worktree: nine small source files of the probe, 32 KB, under the ignored `target/` folder. Its own build output was removed with `cargo clean`. The files go away with the next `cargo clean` of the worktree or with the worktree itself; no `rm` was run.

No process was left running: the probes started only `cargo`, which ended by itself.

## Design review, iteration 1

Written: `design-review-1.md`. What was run is in its section “Experiments”.

### Leftover

- `target/review-020/probe/` in the task worktree: ten small source files of the nested build probe, 40 KB, under the ignored `target/` folder. Its own build output was removed with `cargo clean`. The files go away with the next `cargo clean` of the worktree or with the worktree itself; no `rm` was run.
- `/private/tmp/claude-502/s/192299795534/scratchpad/sock/reset_probe.py`: one Python script in the temp folder of the review session, outside the repository.

No process was left running: the probes started only `cargo` and `python3`, which ended by themselves.

## Design, iteration 2

Revised after `design-review-1.md`: `spec.md`, `test-cases.md`, and the section `## 020-skeleton` of `docs/open-questions.md`. All fifteen findings were taken; none is left for the backlog.

### Findings

1. P0, the kill after the child is collected. Changed. A child of the harness is held or collected, and a signal is sent only while it is held: new statement H15, with a table that says for every function of the harness what it calls and what state it leaves, and with the sender that a unit test replaces. H6 to H9 and H11 are rewritten on it; H11 says which id is signalled, whose it is, what holds before the group exists and after the child is collected, and what that rests on. Decision D16, D9, assumption A18. New cases 44 to 46 (kind A, unit tests of the harness with a sender that only records, so no signal is sent to anything that could be foreign), case 100 (kind R) extended. A daemon that ended by itself and was collected is not signalled; the wrappers it may have left end by themselves.
2. P1, the lost step. Changed, following the concept: the row “No usable result” of R2 gives the step `lost` and the run `needs_attention`, without `ended_at`, and the run stays there. Decision D17, assumption A19 (in `docs/open-questions.md` too), note for 203, cases 80, 81 and 98.
3. P2, readiness. Changed. D2 is now a fixed order of five steps (the signal handlers before the bind, the data root after it, the first accepted connection last), D5 says what a signal at each moment does, new statement D8 says that nothing is answered before the start is done and that an idle daemon writes nothing by itself. H7: ready is a whole HTTP answer to a `GET /` probe, not a connection. Decision D14, assumption A21, notes for 150, 212, 222, 231 and 300, cases 10 and 11 reworded, new cases 82 (kind U) and 105 (kind R).
4. P2, the moment of the process start. Changed. W1 and W3: `process_start` is called once, right after the spawn and before the first byte of the document is written, and W3 says why a working wrapper cannot have ended by then. Case 80 uses a fixture script that reads its input to the end, case 65 says the same of its script, case 104 (kind R) checks the order, and a safety rule of `test-cases.md` asks it of every fixture script. Note for 120 and 121.
5. P2, the answer before the request is read. Changed on both sides. The server reads the body, up to the first byte beyond the limit, before any answer and never answers from `Content-Length` alone (T2, T4, T7, decision D15, assumption A20). The harness writes the request in one write, ignores an error of that write, reads exactly one answer by its `Content-Length` and nothing after it (H12); the client counts an answer as whole in the same way (K1). New case 43 (kind A: a listener that answers with the body unread, the path that resets on Linux), new case 83 (kind U: a connection is reused after a refused request with a body), cases 53, 58 and 97 changed. A safety rule: no test sends a body of more than `MAX_REQUEST_BYTES + 1` bytes. Notes for 150 and 152.
6. P3, A6 and A9. Changed: A6 names the five variables and `PERO_CONTEXT_FILE` of the concept and says that the skeleton passes the first; A9 is limited to a workflow without a schedule. In section 11, in `docs/open-questions.md` and in the notes for 200 and 210.
7. P3, `exit 3` and `exit 0`. Changed: the workflow `fail` runs `sh -c 'exit 3'` and `noop` runs `"true"`; note for 220.
8. P3, frozen texts. Changed: cases 9 and 11 freeze only the prefix `pero: ` and the path of the socket; the full text of C4 is checked by unit case 58. The notes for 150 and 152 list every frozen case.
9. P3, the client seam. Changed: D2 says that the items of section 5.3 are only added to until 300; note for 152.
10. P3, a step without `timeout`. Changed: E5 refuses it, and case 75 has the workflow.
11. P3, the `Date` header. Changed: T6 (no `Date` header, `auto_date_header(false)`, no `hyper` timer), cases 52 and 97, note for 150.
12. P3, the mode mask. Changed: one sentence in A7 and the note for 150, which owns the permissions.
13. P3, statements without a case. Changed: D2 says what a failed step of the start gives and that the socket file is removed; section 5.7 has the messages; case 70 has the setting that is not UTF-8, case 58 has `ClientError::Request` and `Transport`, new case 82 the data root that cannot be created; `BindError::Permissions` and the `internal` arm of E2 are kind R, in cases 97 and 98.
14. P3, one frozen library for many tasks. Changed: the note “All tasks that use the harness” asks for a file of its own per task in `tests/acceptance/src/` and only the declaring lines in `lib.rs`.
15. P3, `new_without_default`. Changed: `impl Default for Sandbox` in section 5.8.

### Numbers

No statement, assumption or case changed its number or was removed. New: decisions D14 to D17; statements D8 and H15; assumptions A19 to A21; cases 43 to 46 (kind A), 82 and 83 (kind U), 105 (kind R). The header of `test-cases.md` lists the cases whose expectation changed.

### What was checked, and how

- Read in the source, not run: `std` 1.101 (`Child::kill` sends nothing once a status is stored; `try_wait` and `wait` store the status only on success, which is why H15 also counts an error; `process_group` is applied in the child before the program is executed, on both spawn paths); Tokio 1.55.1 (`tokio::signal::unix::signal` installs the handler when it is called); `hyper` 1.13.1 (`auto_date_header`, the one read before the close, the header timeout that needs a timer).
- Linux was not run: the Docker daemon of this machine was not running, and it was not started. What statements T4, H12 and decision D15 say about Linux comes from `net/unix/af_unix.c` of Linux 6.12, downloaded with `curl` and read: a socket closed with unread bytes sets “connection reset” on its peer, and a read returns the bytes that are queued before it reports that error. So a reader that takes exactly the answer never meets it. Case 43 is the test of this on Linux, and it first runs there in GitHub Actions.
- One probe was run, on macOS only: a Python script with a Unix listener in a thread of the same process, which answers with the request body unread, for bodies of 0, 35, 300 000 and 1 048 577 bytes. The write of the two long bodies failed with “broken pipe”; in all four the answer was whole when read by its length. That is what case 43 expects on macOS. The script started no other process and signalled nothing; it removed its own socket file and its own temporary folder when it ended.
- No `cargo` command was run in this iteration.

### Leftover

Outside the repository, in the temp folder of the session; no `rm` was run:

- `/private/tmp/claude-502/s/192299795534/scratchpad/kernel/af_unix.c`: the kernel source file, 91 KB.
- `/private/tmp/claude-502/s/192299795534/scratchpad/probe/early_answer.py`: the probe script, 2 KB.

No process was left running: this iteration started only `python3` and `curl`, which ended by themselves.

## Design review, iteration 2

Written: `design-review-2.md`, approved, with three new P3 findings (16 to 18) for the backlog.

Nothing was built and no probe was run. The review read the sources of `std` 1.101.0, Tokio 1.55.1 and `hyper` 1.13.1, and the copy of `af_unix.c` that the design session left in its temp folder. Linux was not run: `docker info` reported that no Docker daemon is running, and it was not started.

### Leftover

None from this session: no file was written outside `tasks/020-skeleton/`, and no process was left running.
