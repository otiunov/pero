# 121-wrapper-logs: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, this file, and the section `## 121-wrapper-logs` of `docs/open-questions.md` (assumptions A1 to A16). No code, no test, no contract and no other document was changed.

### For the main session

- **The task is split.** 121 keeps the capture, the log file and the masking. Proposed new task for the board: **123-wrapper-log-cap**, crate `pero-wrapper`, depends on 121, “The size cap of a step log: past the cap the head and the tail are kept and the middle is dropped through a replacement file, with the note of 015.” 300-assembly should depend on it, as it depends on 122. 200 does not need it. Section 11 of the specification holds the design proposed for it and what 121 leaves ready.
- **Until 123 is merged a log has no cap.** It is marked as an interim in the specification (limit LIM1), and no frozen test of 121 asserts it (XL6): no acceptance case writes more than 1 MiB into a log.
- **Nothing frozen changes.** No line of `tests/acceptance/src/**`, `tests/acceptance/tests/wrapper_run/**` or `tests/acceptance/Cargo.toml` is touched, and no frozen case has to change. Section 8.5 of the specification says why the tests of 120 keep passing: a step that names no log file runs exactly as in 120. The new acceptance tests are two new folders, `tests/acceptance/tests/wrapper_logs_pure/` and `tests/acceptance/tests/wrapper_logs/`.
- **No other task is needed first.** No platform task, no contracts task, no new dependency, no change of a manifest or of `Cargo.lock`. `crates/pero` is not touched.
- **Notes to pass on** are in section 10 of the specification: for 112, 122, 200 to 203, 132, 220, 152 and 161, 212, 230, 300, and for whoever writes the documentation of workflows.
- **Six assumptions carry a question for the person:** A4 (a line without its end is not written on a pause), A5 (one second of reading after the end; a process left behind finds its output closed), A9 (every value that is not empty is masked), A11 (no log, no start; a failed write gives the log up and the step goes on), A13 (the result says nothing about the log), A14 (the split, and the 50 MiB with a quarter each for head and tail proposed for 123).

### What was read

`CLAUDE.md`, `.claude/agents/designer.md`, `docs/concept.md` (Logs, Secrets, Run folder, Investigation commands, Process tracking, Reliability, the build plan), `docs/later.md` by search only. The specifications of 120 (whole, with its two design reviews and two code reviews), 015 (whole, with design review 2), 110 (layout, section 12), 012 (the step result), 013 (B12 to B20 and design review 2, finding 22), 130 (D21). The code of `crates/pero-wrapper/src`, `crates/pero-contracts/src/step_log`, `crates/pero-platform/src` (`fs.rs`, the clocks, the public surface), `crates/pero/src/engine.rs` and `main.rs`, and the acceptance harness with the frozen tests of 120.

### The decisions in short, and what was weighed

- **Pipes only with a log file** (D1). `StepStart::new` cannot gain an argument without changing the frozen tests of 120, so the log is a builder call, and a step without it is the step of 120.
- **The end of the capture** (D6) was the hardest point. Three ways were weighed. (1) Read until a read finds nothing: rejected, because Tokio answers that from a readiness it keeps, so the tail of an ordinary command could be lost, and a real “would block” needs the platform crate. (2) Wait for the end of the pipes without a bound: forbidden by 120, section 10.1. (3) Wait for the end of the pipes, at most one second on the clock after the shell is collected: taken. In the usual case the pipes end at once and nothing is lost; the bound costs one second only for a step that leaves a process on its output.
- **One future, no thread** (D5), because code review 2 of 120 (finding 6) rests the first look for a stop request on a wrapper that is the only task of its runtime and has one thread.
- **Text, mask, cut** (D2). With the mask in front of the conversion, a value that holds U+FFFD could appear in the log without having been in the output byte for byte.
- **The union of occurrences** (D9) answers the open points of 015’s design review 2, finding 3: overlapping values, a value inside another, empty and very short values (D10), bytes held back at a prompt (limit LIM2), the end of a stream without an end of file (H3, A15), syncing before a rename (D14).
- **The log is created after the listeners** (G6), so the sentence of 120, section 4.5, stays true: a wrapper that SIGTERM ended has written nothing.
- **Errors** (D13): the concept is silent; both halves are assumptions for the person.

### What was run

Everything under `target/design-121/` of this worktree. No `pero` process was started, no signal was sent, no `kill`, `pkill` or `killall` was run, no test of the workspace and no `cargo` command was run, and nothing was removed.

- **A prototype of pure functions**, `target/design-121/proto.rs`, built with `rustc -O --edition 2024` (toolchain 1.101.0) into `target/design-121/proto`. It holds the conversion to text, the mask, the cut and a plain reference for each, and it starts no process and opens no file. Its output is `target/design-121/proto.out`:
  - the streamed conversion equals `String::from_utf8_lossy` of the whole stream in 601 846 cases, every stream divided at every pair of positions;
  - the streamed mask equals the definition of M2 in 947 904 cases: every stream divided at every position, and in random pieces;
  - the whole chain equals the reference in 40 000 cases with random pieces and a small entry limit;
  - the table of M3, and the push sequences of test cases 5, 6, 15 and 31, came out as written there;
  - a line of exactly 16 384 bytes is one entry; 16 385 bytes are 16 384 and 1; a wide character is not cut; a value across byte 16 384 is masked; a stream that ends inside a value leaves the beginning of the value;
  - cost on this Mac, one core, 64 MiB of ordinary log lines: about 300 MiB per second with no value, with one, with 50 and with 1 000 values that share their beginnings; 46 MiB per second with 1 000 values of 40 random letters, where almost every byte of the output begins some value; the automaton of those 1 000 values takes 2.8 MB in the prototype, 71 bytes per byte of a value, because it keeps a list per state. 16 MiB of one repeated byte under a value of 4 096 such bytes took 77 ms.
- **The test commands under both shells.** `printf '%020000d\n' 0` gives 20 001 bytes and `printf 'a\377b\n'` the bytes `61 ff 62 0a` under `/bin/sh` and under `/bin/dash` of macOS. The loop form of COUNT ran under `/bin/dash` with 3 rounds. A loop of 5 000 `echo` of about 60 bytes each, as BIG has them, ran under both: about a second under `/bin/sh`, less under `/bin/dash`, 318 890 bytes. The commands COUNT, STEPS and BIG themselves, as `test-cases.md` writes them, were not run. Every child ended by itself at once.
- **A rename of a file over a folder** fails on macOS with “Is a directory” (case 43), tried with `python3` and `os.rename`.
- A look with `pgrep -fl "pero wrapper"` and `pgrep -fl design-121` at the end found nothing.

Not run: anything with a real wrapper, anything on Linux, and the three commands that are stopped (section 14 of the specification, U1 to U6).

### How the mask of the prototype works

For the developer, as a description and not as code to copy; the prototype uses `unwrap` and is not written to the code rules.

- The values form a trie of bytes with a failure link per state (Aho and Corasick). A state knows its depth, which is the length of the longest end of the stream that is a beginning of a value, and the length of the longest value that ends in it, its own or one inherited over the failure link.
- A stream keeps the bytes that are not settled yet in a queue, each with one number: the end of the longest match that starts at that byte, or 0. It also keeps the position up to which bytes are covered and whether a run is open.
- For every byte: put it into the queue; step the automaton; when a value ends in the new state, write the current position into the queue entry at which the longest such value starts, which is one write however long the value is; then settle every byte in front of `position − depth`. Settling a byte takes it from the queue, raises the covered position to its number, and either writes the replacement once at the start of a run or writes the byte.
- `finish` settles the whole queue.
- So `held()` is the length of the queue, which is the depth of the state, and a covered byte is never looked at twice.

### Left behind

Scratch under `target/`, which git ignores; `cargo clean` removes it with the build output. Nothing was written into the source tree and nothing is left to delete by hand.

- `/Users/otiun/Projects/20k_experiment/pero/.worktrees/121-wrapper-logs/target/design-121/proto.rs`, `proto` and `proto.out`, `build.out`
- in the same folder, the outputs of the shell commands: `long.out`, `long.err`, `long-dash.out`, `long-dash.err`, `bin.out`, `bin.err`, `bin-dash.out`, `bin-dash.err`, `ml.out`, `tok.out`, `tok.err`, `nn.out`, `loop.out`, `loop.err`, `big.out`, `big.err`
- in the same folder, from the rename check: the file `rename-src.tmp` and the empty folder `rename-target-dir`

No process is left.

### For the design reviewer

Points that deserve a hard look:

- D6 and H3: the bound of one second, that it is on the clock, and that test case 68 moves the clock at every look because it cannot see the collection of the shell.
- D1 and section 8.5: that keeping `/dev/null` for a step without a log file is the right way to leave the frozen tests of 120 alone.
- D13: both halves of the error rule are assumptions.
- M5: `held()` is frozen as an exact number, the length of the longest end of the stream that is a beginning of a value. It makes the promise “no byte is held back longer than needed” testable, and it fixes the kind of algorithm.
- G1: a log is created through a rename, which is stricter than 015 F7.1 asks.
- The split, and whether what section 11 proposes for 123 fits the interface that this task freezes.

### For the acceptance test author

- Two new targets, each a folder with its own `main.rs` and `support.rs`: `tests/acceptance/tests/wrapper_logs_pure/` (cases 1 to 45, no process, never names `Launcher`, `launcher`, `Sandbox::start_daemon` or `pero_exe`) and `tests/acceptance/tests/wrapper_logs/` (cases 51 to 74, through `pero_acceptance::launcher`).
- No frozen file changes, and `tests/acceptance/Cargo.toml` needs no line. Do not include `wrapper_run/support.rs`: copy what is needed, because an unused function of an included file fails the linter.
- The public items to compile against are in section 4 of the specification, all exported from the root of `pero_wrapper`: `StepStart::log_file`, `StepStart::mask`, `MASK_TEXT`, `LOG_DRAIN`, `Mask`, `MaskStream`, `LogEncoder`, `LogFile`, `LogFileError`.
- The safety rules are in section 7 of the specification and at the top of `test-cases.md`; section 6 of the 120 specification binds too.

### For the developer

- The order of XL2 holds for the whole development: `cargo test -p pero-wrapper --lib -- --skip real::` and `cargo test -p pero-acceptance --test wrapper_logs_pure` first, everything else only when the first is green.
- Run acceptance cases 51, 54 and 68 before the rest (U1, U3), and cases 66 and 20 of 120 (U2).
- Send the output of test runs to files, and look for leftovers as case 125 says.
- No manifest changes: Tokio already has `process`, `io-util` and `macros`.

## Design, iteration 2

### Work in progress

**Paused on request of the person, before any edit of the design. Not ready for review.** `spec.md` and `test-cases.md` are exactly as design review 1 read them (commit d04f84f); both still say “Design iteration 1”. Nothing in them is half-edited.

Done so far:

- Main 3423232 is merged into the task branch, as its own commit bc89852, without a conflict.
- Read: `design-review-1.md` in full; `spec.md`, `test-cases.md` and this file; section 6, the sections 7.1 to 7.4, 10 and 11 of the 120 specification; F4, F6, F7, F8 and the notes for 121 of the 015 specification; sections 6 to 11 of the 132 specification, from `task/132-config-secrets`.
- Nothing was run but `git` and one look with `pgrep -fl pero`, which found nothing. No prototype, no measurement, no child process.

Findings: **none of F1 to F12 is closed in the two files yet.** What was decided or leaned towards for each, so that the work can go on from here:

- **F1 (P2), decided: the first answer, no exception to the safety rule.** BIG keeps its name and case 58 its number, and the command changes its shape so that no write of it can block:
  - It writes in 16 rounds, the first 8 to standard error and the last 8 to standard output. A round is 200 lines `e <round> <i> ` or `o <round> <i> ` with 48 dots, at most 11 290 bytes, so more than a pipe holds goes to each stream in all (about 90 KB), and no single block is more than an empty pipe takes.
  - After every round it waits for a file `go-<round>.txt`, with one budget of 200 rounds of a tenth of a second for all its gates together (23 s as measured in 120), and it leaves with `exit 9` when the file does not come. The test writes that file only after it has seen all lines of the round in the log, which proves that the wrapper has read them and that the pipe is empty.
  - So with a wrapper that does not read, reads one pipe to its end first, reads the two in turn, or reads only after the end, the test fails on the watchdog of `wait_for` and the command ends by itself. Several rounds in a row on one stream while the other is silent is what finds a wrapper that reads the two pipes in turn; case 54 finds the other orders.
  - The draft of the command, not run yet: `n=0; r=0; while [ $r -lt 16 ]; do i=0; while [ $i -lt 200 ]; do if [ $r -lt 8 ]; then echo "e $r $i <48 dots>" >&2; else echo "o $r $i <48 dots>"; fi; i=$((i+1)); done; while [ ! -f go-$r.txt ] && [ $n -lt 200 ]; do sleep 0.1; n=$((n+1)); done; [ -f go-$r.txt ] || exit 9; r=$((r+1)); done`.
  - What the gates take away, the writer that is really slowed down by a full pipe (O8), moves to a new unit case over pipes in memory with a small buffer, with writers that fail and do not hang (F8). Case 58 then checks O3 and O5, not O8.
  - Still to state in XL3, in the safety point and in the commands table: no command writes more to a stream than an empty pipe takes before the test has seen it in the log. LONG writes 20 001 bytes at once and every other command less than 2 KiB. To state as a limit, not as an exception: where a system gives a pipe smaller than that (Linux above the user’s limit for pipe pages, macOS when the pipe memory of the system is used up), a blocked shell lives as long as the hung wrapper of K-L13. XL7 gets the look `pgrep -P <id of the wrapper>`, and the order for the developer puts case 58 behind the green unit cases.
  - Still to measure, in the process and without a child: how many bytes an empty pipe of macOS takes, in one write of 20 001 bytes and in small writes, with writes that do not block. For Linux the number is the 65 536 bytes of `pipe(7)`, to be marked as not measured. Still to check: the syntax of the new command with `sh -n` and `dash -n`, and one run with every `go` file already there and the output sent to files.
- **F2 (P2), decided.** H3 and H7 get the sentence that the bound holds against a pipe that is always readable: the clock is looked at on every pass of the loop, also when a read is ready. One new unit case next to 89 (the shell reported as collected, a source that is always readable, the clock moved by `LOG_DRAIN`: the capture ends and the sink gets nothing more), and checks 111 and 113 name it. New cases get numbers from 130 on.
- **F4, decided as the main session asked; the interface is open.** At the forced end of H3 the bytes that the mask held back are dropped; at a real end of a stream they are written, as today. To change: M6, H3, A15, LIM3, unit case 85 and the entry in `docs/open-questions.md`, as a decision that the main session took in place of the person. Open: how the encoder is told. The lean is a second way to end a stream beside `LogEncoder::end` and `MaskStream::finish`, which writes the unfinished line up to the first held byte and drops the rest, so that no existing kind A case changes; and whether a character that is not complete is dropped with the held bytes.
- **F3, decided.** J1 stays. Section 10 proposes `019-contracts-step-log-state`, an optional member of `StepResult` that the wrapper sets when it gave up the log, to be set by 123. A11 and A13 stay for the person.
- **F5, decided.** One sentence for the documentation note (most programs buffer their output in blocks when it goes to a pipe), and that a flush after a pause on the clock can be added later without touching a frozen case.
- **F6, decided in outline.** Case 33: half of the rounds in pieces of 1 to 7 bytes, fewer long rounds, a fixed seed written into the case; one new fixed case of a value with characters of several bytes cut inside a character, through `LogEncoder`.
- **F7, decided.** One new acceptance case with the loop over the descriptors 3 to 9 of the review; the final log is the header alone.
- **F8, decided.** The fake sources of cases 87 and 89, and of the new case of F2, get a bound on their passes and panic with what was waited for.
- **F9, F10, F11, F12: open, nothing decided beyond the review’s text.** For F10 the note for 200 and 132 has to agree with section 10 of the 132 specification: `SecretValue` has `expose()` alone, and a value is one line, not empty, at most 32 768 bytes, without a control character. So the points of the review about a secret that ends with a line feed and about one of several lines do not arise for the provider of the first version.
- The estimate of the acceptance tests in section 11 becomes 1 500 to 2 000 lines.

### Left behind

- `/private/tmp/claude-502/s/192299795534/scratchpad/132-spec.md`: a copy of the 132 specification, written by `git show` for reading. It is outside the repository.
- Nothing under `target/design2-121/`: that folder was not created.
- No process: `pgrep -fl pero` found nothing, and this session started none.
