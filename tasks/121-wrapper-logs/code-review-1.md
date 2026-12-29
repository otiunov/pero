Verdict: approved

# Code review 1 of 121-wrapper-logs

Reviewed: `git diff ffcec34 HEAD` at head 3d950a6 on `task/121-wrapper-logs`, against `spec.md`, `test-cases.md`, `design-review-2.md`, `docs/concept.md`, `CLAUDE.md` and sections 5, 6 and 10 of `tasks/120-wrapper-run/spec.md`. Everything ran on macOS (Darwin 27.3.0). Nothing ran on Linux.

No P0, P1 or P2 finding is open. Seven P3 findings go to the backlog.

## Findings

### P3

- **F1. P3. No test tells a real end of a pipe from a cut-off in the capture.** `crates/pero-wrapper/src/capture.rs:255`, `crates/pero-wrapper/src/tests/capture.rs`. Reference: O6, A15, LIM3, check 138. The code is right: `LogEncoder::end` is called only after a read that returned no bytes. But the seeded fault that calls `cut_off` there instead passes all 28 unit tests that start no process, and by reading it also passes `wrapper_logs`: no command of that target ends a stream inside a value or inside a character (`NOEND`, `BYTES`, `PARTS` and `TOKEN` all end outside both). The other direction, a forced end that writes the held bytes, is caught (faults e2, c4, c5). Proposed: case 85 once more with the pipes closed and the clock standing; the sink then holds `x tok-121-not` and U+FFFD.
- **F2. P3. The turn of the runtime between two passes is covered by reading only.** `crates/pero-wrapper/src/capture.rs:184`, `crates/pero-wrapper/src/tests/capture.rs:554`. Reference: O7, assumption D2, design review 2 F14. The test of F14 fires a scripted listener, which the next pass sees because every pass polls the wait for the shell first; it would pass without `yield_now` too. A listener of the system needs the turn of the driver that `yield_now` gives, and no test with a real listener can exist under 120 X2. I did not seed this fault, because the line decides when a signal is sent. I read it in the source of Tokio 1.55.1 instead (point 5 below).
- **F3. P3. One table of the mask is not cut to its length.** `crates/pero-wrapper/src/mask.rs:101`, `:117`, `:193`; the comment at `:133` says “each with exactly the length it needs”. Reference: M9, check 114. `depth` grows by `push` and is moved into the tables with the capacity of its growth, up to twice its length. The bound of M9 holds with that slack counted: 46.2 to 49.6 bytes for each byte of a value, measured with a counting allocator (point 3). One `shrink_to_fit`, or a table built with its capacity like the others, closes it.
- **F4. P3. The text of a document that cannot be read can quote a scalar of that document.** `crates/pero-wrapper/src/command.rs:60` and `:253`, printed with its source by `chain` in `crates/pero/src/main.rs:70`. Reference: I4, 120 S13. `serde_json` writes `invalid type: string "…", expected a sequence` when a member has the wrong JSON type, so a document whose `mask` is a bare string, or whose `env` is one, puts that string into the standard error of the wrapper. No document that the launcher writes can do this, because both ends are the same crate and `mask` is always a list; the path is the one of 120, which has it for `env`. Reporting only the category, the line and the column of the error would close it for good.
- **F5. P3. The mode of a log file is not defined.** `crates/pero-wrapper/src/logfile.rs:47`. Reference: G1, concept “State files”, design rule “The daemon acts only within the spaces the caller has access to”. `File::create` gives `0666` less the file mode mask of the daemon, so under the usual mask a log is readable by every user of the machine, as the state files of `write_atomic` are. The specification and the concept say nothing about it. This is a question for the person about the data root as a whole, not a change for this task.
- **F6. P3. `test-cases.md` is behind the tests.** `tasks/121-wrapper-logs/test-cases.md:255`. Reference: design review 2 F13 and F14. Row 89 still expects `Terminate→Group` alone, and there is no row for the stop-request test of F14. The unit tests are right (point 7). The file belongs to the designer.
- **F7. P3. A blank line is missing in front of a heading.** `docs/open-questions.md:421`. Reference: `CLAUDE.md`, “Source of truth”. The last entry of `## 121-wrapper-logs` is followed directly by `## 132-config-secrets`.

## The specification, statement by statement

| Statements | Result |
| --- | --- |
| B1 to B4, section 4.6 (builder, document) | Hold. `log_file` and `mask` are written only when given, the last call wins, unknown members are rejected, a document of the 120 form reads as a step without a log |
| O1 to O8 (capture) | Hold. Two pipes and `/dev/null` for a step with a log, three times `/dev/null` without one. At most one read of 65 536 bytes from each pipe in a pass, the clock read once per read, one `append` per read, nothing kept back |
| V1 to V12 (encoder) | Hold. Checked against a reference written from the statements: 180 896 divided streams that end and 93 538 that are cut off, no difference (point 3) |
| M1 to M10 (mask) | Hold. Checked against the definition: 40 000 streams, no difference (point 3). F3 is the one remark, on M9 |
| G1 to G10 (file) | Hold (point 4) |
| H1 to H8 (end of the capture) | Hold. The bound is found by the sleep when nothing is read and by the comparison after every read that returned bytes; a wait that failed calls neither `end` nor `cut_off` |
| J1 to J5 (failures) | Hold. J1 gives `not_started` with the path of the document and both times at the failure; J2 ignores a creation that fails; after J3 the sink is gone and the reading goes on |
| I1 to I5 (invisible) | Hold. F4 is the one remark, on I4 |
| Y1 to Y9 (discipline) | Hold (point 8) |
| XL1 to XL11 (process safety of the tests) | Hold (point 2) |

Nothing is built that the specification does not ask for.

## The eleven points

### 1. The signalling code

- `sequence.rs`, `signals.rs`, `launcher.rs` and `adopted.rs` have no changed line against ffcec34. `send_signal` is named once outside the tests, at `signals.rs:24`, as on main. `capture.rs`, `mask.rs`, `encoder.rs` and `logfile.rs` name no sender, no `Signal` and no `SignalTarget` (Y3).
- `shell.rs` changed in two places: `Stdio::piped()` for both outputs when the document names a log file, and `take_outputs`. Nothing around `SignalGate`, `try_collect` or `signal` changed.
- `command.rs`: input, listeners, `LogFile::create`, the mask, `started_at`, the shell, as G6 says. With a log the unchanged `supervise` future is handed to `capture::run`, which polls it first in every pass and never after it has completed. Without a log the path is the one of 120.
- **Can the capture delay a signal?** By one read of each pipe and the write of their entries in place, which is LIM8 and O7. It cannot prevent one: there is no inner loop over a pipe, and a pass that read something ends in a turn of the runtime and then polls `supervise` again.
- **A command that fills a pipe** is read at every pass, so it blocks only as long as the disk does (O8). **A command that closes its outputs early** ends the capture; the log is closed and the wrapper waits for the shell alone (`capture.rs:195`). **A process left behind that holds a pipe** is read for `LOG_DRAIN` after `ended_at` and then cut off. **A process that writes without end** cannot hold the capture past one read after the bound, because `at >= bound` is checked after every read that returned bytes (`capture.rs:261`).
- **The result and the exit.** `capture::run` drops the sleep and the writer, which closes the log, before it returns; then the result is written. The capture holds no thread and no task, so nothing outlives `run_with`.
- A read that fails with any error cuts its stream off, as O6 says. A read that is interrupted cannot happen on a pipe that does not block.

### 2. The unit tests of 120

- `tests/sequence.rs`: the script, the scripted shell and two helpers became `pub(super)`, and `Script::start` is divided into `Script::parts` and the start of the task. The file has 27 functions on main and at the head, 25 of them tests, and no test body changed.
- Functions per file, main and head: `adopted` 6 and 6, `document` 4 and 8, `listeners` 1 and 1, `real` 10 and 12, `sequence` 27 and 27, `stopping` 7 and 7, `types` 1 and 2, `support` 7 and 7. No test of 120 was removed.
- `tests/real.rs`, two new tests: case 96 runs `echo out; echo "err $TOKEN" >&2; if [ /dev/fd/0 -ef /dev/null ]; then echo null > stdin.txt; fi` with the mask `tok-121-not-real`, and case 97 uses a working directory that does not exist. Both end at once, with no timeout and no stop request, and leave nothing behind (X6, XL4). The `-ef` test is already in the test of 120 case 65.
- The capture tests that drive the stop sequence use the recorder over the fixed id 2 147 483 647 (X11). The two tests that call `run_with` outside `real` hold a recorder; on the committed code they start no shell, and on a wrong tree the most they could start is `echo ran > ran.txt`, which X6 allows.
- The new tests call no `send_signal` and run no `kill`, `pkill` or `killall`. The pure target names no `Launcher`, `launcher`, `start_daemon` or `pero_exe`. The one process outside the launcher is the child of case 134 (XL11). `request_stop` is called only in cases 66 and 69, on a stopper that the test holds.

### 3. Secrets

- **How the values arrive.** In the document on the standard input of the wrapper, written by the unchanged launcher. They are in no argument, not in the environment of the wrapper process and in no file that either end writes (I1).
- **`Debug`.** `Mask` shows the number of values, `MaskStream` the number of held bytes, `LogEncoder` nothing. `Document` is written by hand and `StepStart` derives over it: run, step, attempt, the three paths, the names of the variables, timeout, grace, the number of values. A unit test asserts that no value and no command is in the text.
- **The command left out of `Debug`.** Allowed, and the better choice. I2 says what the text may hold and does not ask for the command; 120 S13 and I4 forbid the command in a log line, so a later `{:?}` of a step cannot break them.
- **Log lines and errors.** Two new `log::warn!` lines, `capture.rs:276` and `:316`: the stream name, the step key, the path and the error of the system. Neither formats a document or a byte of the output. `LogFileError` holds a path and the error of the system. F4 is the one remark.
- **The mask against the definition.** A scratch program that uses only the public API of the committed crate compares `Mask` and `MaskStream` with references written from M2, M5 and M6: 40 000 generated streams (overlapping values, a value inside another, values of one byte, empty values, repeated bytes); 660 260 divisions in two against M2 and M4; 620 260 looks at `held()` and at what is settled after pushes of one byte; 660 260 cuts with `cut_off`, each followed by a new stream, and as many with `finish` in the middle. **No difference.** The count is larger than the 251 766 cuts of design review 2.
- **The encoder against V1 to V4, V7, V8 and V12.** 180 896 divided streams that end and 93 538 that are cut off, with U+FFFD as a value, values across a line feed and lines around byte 16 384 with characters of several bytes. **No difference**; every line decodes with `LogEntry::decode`.
- **Cost, measured in a release build with a counting allocator.**

  | Values | Prepared mask | Peak while preparing | Prepared in | Each stream | Encoder with mask |
  | --- | --- | --- | --- | --- | --- |
  | 100 of 100 bytes | 461 744 bytes, 46.2 per byte | 1 341 424 bytes | 1.0 ms | at most 2 048 bytes | 73 to 105 MiB/s |
  | 10 of 40 bytes | 19 552 bytes, 48.9 per byte | 48 928 bytes | 0.03 ms | 1 024 bytes | 115 to 145 MiB/s |
  | 1 of 32 768 bytes | 1 607 888 bytes, 49.1 per byte | 4 816 912 bytes | 1.0 ms | up to 1 048 576 bytes | 113 to 125 MiB/s |
  | 1 000 of 19 bytes | 467 189 bytes, 24.6 per byte | 1 317 541 bytes | 0.3 ms | 512 bytes | 89 to 184 MiB/s |
  | 1 of 4 096 times `a` | 202 960 bytes, 49.6 per byte | 602 128 bytes | 0.1 ms | 131 072 bytes | 131 to 202 MiB/s |
  | none | 0 | 0 | | 0 | 299 MiB/s |

  **Within the budget.** For 100 values of 100 bytes the wrapper of that one step holds under half a megabyte more and prepares it in a millisecond, before `started_at`. Every row is inside the 64 bytes per byte and 4 096 bytes of M9, and the stream of one repeated byte costs no more per byte than the others. A stream keeps 16 bytes for each held byte in a queue whose capacity is a power of two, which is the megabyte per stream for a value of 32 768 bytes; M9 allows “a number for each”.

### 4. The one writer and the file

- **One writer.** Only the wrapper process creates and appends; `lib.rs` says so (Y9, D17, check 137). The file is opened once, and the handle of `create` is the one that appends. There is no seek, no truncation of a log and no flush.
- **Line 56, `let _ = std::fs::remove_file(&temporary);`, branch by branch.**

  | Branch | What is removed |
  | --- | --- |
  | `path` has no file name | Nothing. `create` returns at line 36, before anything exists |
  | `File::create(&temporary)` fails: folder missing, not writable, a folder at that name, no space | Nothing. The `?` at line 47 returns |
  | The header cannot be written | `temporary`, which this call created or emptied a moment before |
  | The rename fails, for example a folder at `path` | `temporary`. `path` is untouched |
  | The rename succeeds | Nothing |

- **Can it be another path?** No. `temporary` is `path.with_file_name("." + name + ".tmp")`: the folder of `path` and a name that begins with `.` and ends with `.tmp`. It is never `path` itself and never a file outside that folder.
- **A link.** `remove_file` is `unlink`, which removes the name and never follows it, so a link at the temporary name is removed itself and its target stays. What a link there can do is earlier: `File::create` follows it and empties its target, and the rename then makes `path` that link. `pero_platform::write_atomic` behaves the same. There is no boundary to cross: only the daemon writes the data root, and a step runs as the user of the daemon.
- **Does the specification ask for the removal?** Yes, G3: “the temporary file is removed when it had been created; if that removal fails too, it stays behind and the error is still the first one”.
- **Mode.** F5.
- **Folder missing or not writable.** `Create` with the path that was given; the wrapper starts no command and writes `not_started` (J1). Frozen case 71 and unit case 92 cover it.
- **Disk full.** At `create`: as above, and the temporary file is removed. At an append: one `warn` line, the sink is dropped, both pipes are read to their end or to the bound, and the result is what it would have been (J3, J4).
- **Bytes dropped unencoded after a failed append.** Allowed. J4 says “drops the bytes”, nothing may be appended behind a torn write (G9), and encoding them would only cost time. The clock is still read after every read, which the bound needs.
- **`LogFileError::Append` produced by no test.** Accepted, as check 115 says. The path is one `write_all` of `std` with `map_err`; read: the error carries the path of `create` and the error of the system, and `write_all` continues a write that was taken in part. The handling in the capture is tested with a failing sink (case 87, and fault c3 is caught).

### 5. The readings

| Reading | Allowed | Why |
| --- | --- | --- |
| 1, D2: `yield_now` after every pass that read something | Yes | See below |
| 2, D3: `Debug` without the command | Yes | I2, I4, 120 S13 (point 3) |
| 3, D4: bytes dropped unencoded after a failed append | Yes | J3, J4 |
| 4, D1: a descriptor that the daemon inherited passes through | Yes | LIM17; stated as a limit in `lib.rs`; a question for the person |
| 5: J2 ignores a failed creation of the log | Yes | J2 “whether or not the log could be created”, G7 |
| 6: the text and the times of J1 | Yes | J1 word for word |
| 7: each stream that is cut off reads the clock once more | Yes | H3 “it reads the clock, calls `cut_off`”; Y2 |
| 8: both streams end while the shell runs | Yes | H1, H5 |
| 9: a pipe that the shell did not give is not read | Yes | Not reached; no panic (V11 in spirit) |
| 10: numbers of the mask are `usize` | Yes | M9 counts 48 bytes for numbers of 64 bits |
| 11: no append flag | Yes | G1 needs the emptying, check 115 needs the one handle; one writer |
| 12: `Debug` of a `Mask` shows the count only | Yes | I3 |
| 13: an entry that cannot be encoded is dropped | Yes | Not reached: every line of 274 434 generated streams decodes |

**`yield_now`.** Read in Tokio 1.55.1: it defers the waker of the task; `block_on`, with a deferred waker and nothing else to run, parks the driver with a timeout of zero and then wakes the deferred task. So each call gives the driver one turn for input, signals and time, and waits for nothing. It starts no thread and no task, so the one-thread rule and Y1 hold. The bound of H3 holds, because the comparison with the clock is inside the pass and the yield adds no wait. It cannot starve the stop sequence: that is polled first in the pass that follows. The cost is one system call without a wait for each read of up to 65 536 bytes.

### 6. Time

- The crate names no `SystemTime`, `Instant`, `tokio::time`, `std::time` or `thread::sleep`, in the product or in the tests. The capture reads `clock.now()` and waits with `clock.sleep_until` for the bound alone.
- **Unit tests** use `ManualClock` and wait for nothing: `until` and `settle` are loops of `yield_now` that give up after 100 000 turns, and the scripted sources have a limit of reads.
- **Acceptance tests** use the file clock and wait only for events of real processes with `wait_for`, under the watchdog of the harness. What takes real time is in the test commands: the gates that poll every tenth of a second, and the process of `SOON` (case 67) that holds the pipes for one second. No test asserts a duration. `HOLDER` (case 68) leaves a `sleep 20` that ends by itself, as XL3 allows.

### 7. The notes of design review 2

- **F13.** The unit test of case 89 asserts `[TERMINATE_GROUP, KILL_GROUP]`. That is right: a scripted shell that ends at the termination signal is swept (120 S6), which is list 1 of 120 S10. `test-cases.md` still has the old list (F6).
- **F14.** `a_pipe_that_is_always_readable_does_not_keep_a_stop_request_waiting` exists: 101 reads, `requested`, `signaled 15`, the two records. What it can and cannot show is F2.
- **F15.** D1 is in `docs/open-questions.md`, and `lib.rs:41` introduces the pass-through with “One limit is stated and not promised as behaviour”.
- **F18.** The head of `capture.rs` names the two places where neither `end` nor `cut_off` is called, and says with `lib.rs:37` that a process finds the pipe closed at its next write.
- **M6.** `finish_ends_the_run_and_the_next_stream_gets_its_own_replacement`: the mask of `ab`; `ab`, `finish`, `ab`, `finish` gives `******`; the same for `aa` over `aaa` and after `cut_off`. It fails under fault m3.

### 8. Code rules

- Outside the tests: no `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `unreachable!`, `assert!`, `println!`, `eprintln!` or `dbg!`. `mask.rs` indexes its tables with `[]`; the indexes are states and edges that `build` wrote, the lint does not forbid it, and the differential check never panicked.
- Errors are typed: `LogFileError` with `thiserror`, the path in the fields, the cause as `#[source]`, messages in lower case without a full stop.
- No `unsafe`, no `cfg(target_os)`, neither text `unsafe_code` nor `target_os` under `src`.
- No `std::thread`, `spawn_blocking`, `spawn_local` or `tokio::spawn` outside the tests. The async tests use `#[tokio::test(flavor = "local")]`.
- No new dependency and no new feature. `crates/pero-wrapper/Cargo.toml`, the root `Cargo.toml` and `Cargo.lock` are unchanged.
- The change stays in `crates/pero-wrapper/src/**` (17 files) and `docs/open-questions.md`.

### 9. The freeze

- `git diff --exit-code f04cfbee9bd0aed6fc164ef0657481178f0cbc0a HEAD -- tests/acceptance/tests/wrapper_logs_pure tests/acceptance/tests/wrapper_logs`: no difference.
- `git diff --exit-code 0f7ab0f HEAD -- tests/acceptance/tests/wrapper_run tests/acceptance/src/wrapper.rs`: no difference.
- `git diff --name-status ffcec34 HEAD -- tests/acceptance/`: the 12 new files and nothing else.
- Case 126, against ffcec34, with `crates/pero-contracts`, `crates/pero-platform` and both manifests added: no difference.

### 10. Runs on the committed tree

| Run | Result |
| --- | --- |
| `scripts/check.sh` | Green. 1 683 passed, 0 failed, 0 ignored: `pero-wrapper` 90, `wrapper_logs_pure` 49, `wrapper_logs` 25, `wrapper_run` 22, `skeleton` 43 |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Nothing found |
| `cargo build --workspace --locked` | Built |
| Case 127: `wrapper_logs` ten times in a row | Ten times 25 passed, 2.18 to 2.30 s each. No failure and no flaky case |
| Case 134, second round | Not taken: no line `case 134 takes its second round` in the run with `--show-output` |
| `wrapper_logs_pure` three times | 49 passed each time |
| Case 58 alone, three times | Passed in 2.22 s, 2.17 s and 2.16 s, far inside its budget of 23 s (F17) |
| `wrapper_run`, `skeleton`, `cargo test -p pero-wrapper` | 22, 43 and 90 passed |
| After the seeded faults, on the restored tree: `cargo test -p pero-wrapper`, then both new targets | 90, 49 and 25 passed |

**Seeded faults.** Nineteen, in `mask.rs`, `encoder.rs`, `logfile.rs` and the parts of `capture.rs` outside the stop sequence, one at a time, each taken back with `git checkout`. On a tree with a fault only the built test binaries ran, under an alarm: the unit tests of the four modules, with the two tests that call `run_with` skipped (28 tests), and for the first three files `wrapper_logs_pure`.

| Fault | Unit tests | `wrapper_logs_pure` |
| --- | --- | --- |
| m1: no value over a failure link | caught, 5 fail | caught, 8 fail |
| m2: a shorter value ends the cover | caught, 4 | caught, 8 |
| m3: the run survives the end of a stream | caught, 2 | caught, 1 |
| m4: the state survives the end | caught, 1 | caught, 1 |
| m5: `cut_off` keeps the held bytes | caught, 2 | caught, 3 |
| m6: no failure links | caught, 7 | caught, 11 |
| e1: `cut_off` keeps the open character | caught, 1 | passes |
| e2: `cut_off` writes the held bytes | caught, 4 | caught, 1 |
| e3: `continued` survives the end | caught, 1 | passes |
| e4: an entry cuts a character | caught, 3 | caught, 3 |
| e5: `end` drops the open character | passes | caught, 3 |
| e6: a broken character eats the next byte | passes | caught, 2 |
| l1: the temporary file stays after a failure | caught, 1 | caught, 1 |
| l2: no temporary file | caught, 1 | caught, 2 |
| c1: a real end is cut off | **passes** | not run |
| c2: a read at the bound is written | caught, 1 | not run |
| c3: appends go on after a failure | caught, 1 | not run |
| c4: a failed read is a real end | caught, 1 | not run |
| c5: the sleep at the bound writes nothing | caught, 1 | not run |

Eighteen of nineteen are caught by at least one of the two sets that `scripts/check.sh` runs together. The one that is not is F1.

### 11. Linux

Nothing of this task has run there; the pull request check is the first run. What may differ on `ubuntu-latest`:

- **The pipe size of LIM16.** An empty pipe takes 65 536 bytes, from `pipe(7)` and not measured. It matters only under a wrapper that does not read, and this one reads at every pass. A runner over its soft limit of pipe pages gives smaller pipes and changes nothing for a wrapper that reads.
- **`/bin/sh` is dash.** Every test command is POSIX: `printf` with a width and with an octal escape, `read`, `trap`, `wait`, `$((…))`, `>&$fd`. The `-ef` test is already in a test of 120 that passes on the runner. A shell may report on standard error a job that its `wait` found ended by a signal; case 64, the one case where that can happen, asserts the lines of standard output only. The cases that compare a whole log (63, 65, 69) use commands whose shell has nothing to report: it is replaced by `exec` or is killed.
- **The order of readiness of the two pipes.** The tests accept either order between the streams (O5) and assert the order inside a stream only.
- **The size of a read.** No test depends on how the system divides the output into reads; cases 54 and 58 wait for lines.
- **Descriptors that the test process holds.** Case 134 compares with a child that the test starts itself, so whatever `cargo` or the runner hands on appears on both sides. Linux creates a pipe that is closed in new programs in one call, so the race that the second round is for is less likely there than on macOS, where the one run that shows its output did not take it.
- **Load.** Case 58 used 2.2 s of its 23 s.

A failure on Linux is unlikely. If one comes, the first places to look are a line that dash writes to a stream of a case that compares a whole log, and a slow runner in case 58.

## What was not run

- Nothing on Linux.
- No fault in `sequence.rs`, `signals.rs`, `launcher.rs`, `adopted.rs`, `shell.rs`, `command.rs` or the `yield_now` line of `capture.rs`.
- On a tree with a fault: not `wrapper_logs`, `wrapper_run`, `skeleton`, `real::`, the two unit tests that call `run_with`, or `scripts/check.sh`.
- No `kill`, `pkill`, `killall` and no `rm`.

## Processes

`pgrep -fl "pero wrapper"`, `pgrep -fl "pero daemon"`, `pgrep -fl pero_wrapper-` and `pgrep -fl wrapper_logs-` found nothing after `scripts/check.sh`, after each of the 16 runs that started a process, after the seeded faults and after the two last runs.

## State of the tree

Before the last runs and before this file was written, `git status --porcelain` and `git diff --stat` were empty at 3d950a6: every source file is in its committed state.

## Left behind

Nothing in the source tree. Scratch that git ignores, 126 MB, which `cargo clean` removes with the build output: `/Users/otiun/Projects/20k_experiment/pero/.worktrees/121-wrapper-logs/target/cr1-121/`. It holds the logs of every run above, `runs.sh`, `mutants.pl` and `mutants/` with the diff and the output of every fault, and `diff/`, the scratch program of the differential checks and the cost measurement with its own `target/`.
